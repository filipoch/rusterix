#!/usr/bin/env bash
set -euo pipefail

# Local verification entrypoint for release-gating checks.
#
# RFC gate mapping (expanded as implementation lands):
# - Boundary checks: dependency policy / no serde in runtime (RFC 1.1/1.2)
# - Reproducibility: codegen -> clean generated tree (RFC 1.2/1.3)
# - Correctness/safety tests: panic-free malformed-path guarantees (RFC 4.3)
# - Benchmark gates: throughput/sample checks + lookup audit; allocation evidence is captured in artifacts (RFC 4.1/4.2)
#
# Overrides:
# - RUSTERIX_VERIFY_BOUNDARY_CMD
# - RUSTERIX_VERIFY_FMT_CMD
# - RUSTERIX_VERIFY_CLIPPY_CMD
# - RUSTERIX_VERIFY_TEST_CMD
# - RUSTERIX_VERIFY_BENCH_CMD
# - RUSTERIX_VERIFY_BENCH_ARTIFACT_DIR
# - RUSTERIX_VERIFY_BENCH_REPORT_DIR
# - RUSTERIX_VERIFY_MIN_COUNTERS_THROUGHPUT_MIB (default: 600)
# - RUSTERIX_VERIFY_MIN_ENCODE_INTO_THROUGHPUT_MIB (default: 0, disabled)
# - RUSTERIX_VERIFY_MIN_BENCH_SAMPLES (default: 20)
# - RUSTERIX_VERIFY_SKIP_BENCH=1

usage() {
  cat <<'EOF'
Usage: scripts/verify-local.sh [--skip-bench]

Runs local verification workflow:
1) Boundary command
2) Generated reproducibility check
3) Formatting check
4) Clippy check
5) Test command
6) Benchmark workflow (unless skipped)

Environment overrides:
  RUSTERIX_VERIFY_BOUNDARY_CMD
  RUSTERIX_VERIFY_FMT_CMD
  RUSTERIX_VERIFY_CLIPPY_CMD
  RUSTERIX_VERIFY_TEST_CMD
  RUSTERIX_VERIFY_BENCH_CMD
  RUSTERIX_VERIFY_BENCH_ARTIFACT_DIR
  RUSTERIX_VERIFY_BENCH_REPORT_DIR
  RUSTERIX_VERIFY_MIN_COUNTERS_THROUGHPUT_MIB
  RUSTERIX_VERIFY_MIN_ENCODE_INTO_THROUGHPUT_MIB
  RUSTERIX_VERIFY_MIN_BENCH_SAMPLES
  RUSTERIX_BENCH_CORE
  RUSTERIX_VERIFY_SKIP_BENCH=1
EOF
}

skip_bench="${RUSTERIX_VERIFY_SKIP_BENCH:-0}"
while (($# > 0)); do
  case "$1" in
    --skip-bench)
      skip_bench=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "verify-local: unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "${REPO_ROOT}"

require_file() {
  local path="$1"
  local reason="$2"
  if [[ ! -f "${path}" ]]; then
    echo "verify-local: precondition not met: ${reason}" >&2
    exit 2
  fi
}

require_executable() {
  local path="$1"
  local reason="$2"
  if [[ ! -x "${path}" ]]; then
    echo "verify-local: precondition not met: ${reason}" >&2
    exit 2
  fi
}

require_file "Cargo.toml" "missing Cargo.toml workspace root."
require_executable "scripts/verify-generated.sh" "scripts/verify-generated.sh must be executable."

run_step() {
  local label="$1"
  local cmd="$2"
  echo "verify-local: [${label}] ${cmd}"
  bash -lc "${cmd}"
}

extract_profile_throughput_mib() {
  local artifact="$1"
  local profile_path="$2"
  local line
  local value
  local unit

  line="$(
    awk -v profile="${profile_path}" '
      $0 ~ profile { in_profile=1; next }
      in_profile && $0 ~ /thrpt:/ { print; exit }
    ' "${artifact}"
  )"
  if [[ -z "${line}" ]]; then
    echo "verify-local: benchmark artifact missing throughput line for ${profile_path}" >&2
    return 1
  fi

  value="$(echo "${line}" | sed -nE 's/.*\[([0-9]+([.][0-9]+)?) ([MG]iB)\/s.*/\1/p')"
  unit="$(echo "${line}" | sed -nE 's/.*\[([0-9]+([.][0-9]+)?) ([MG]iB)\/s.*/\3/p')"
  if [[ -z "${value}" || -z "${unit}" ]]; then
    echo "verify-local: unable to parse throughput line for ${profile_path}: ${line}" >&2
    return 1
  fi

  if [[ "${unit}" == "GiB" ]]; then
    awk -v v="${value}" 'BEGIN { printf "%.6f", v * 1024.0 }'
    return 0
  fi

  awk -v v="${value}" 'BEGIN { printf "%.6f", v }'
}

enforce_runtime_lookup_gate() {
  local matches
  matches="$(rg -n "HashMap|BTreeMap|IndexMap|serde_json|serde::Value" crates/rusterix-runtime/src || true)"
  if [[ -n "${matches}" ]]; then
    echo "verify-local: branch/lookup gate failed: runtime sources contain forbidden lookup/schema patterns." >&2
    printf '%s\n' "${matches}" >&2
    return 1
  fi
}

enforce_benchmark_gates() {
  local bench_artifact="$1"
  local required_mib="${RUSTERIX_VERIFY_MIN_COUNTERS_THROUGHPUT_MIB:-600}"
  local required_encode_mib="${RUSTERIX_VERIFY_MIN_ENCODE_INTO_THROUGHPUT_MIB:-0}"
  local required_samples="${RUSTERIX_VERIFY_MIN_BENCH_SAMPLES:-20}"
  local counts
  local min_samples
  local counters_mib
  local encode_into_mib
  local profile
  local marker
  local -a required_profiles=(
    "fast_core/decode_events_full"
    "fast_core/decode_events_counters"
    "fast_core/decode_events_items_only"
    "fast_core/decode_view_full"
    "fast_core/decode_view_counters"
    "fast_core/decode_view_items_only"
    "encode_core/encode_cat048_new_vec_dense"
    "encode_core/encode_cat048_into_reuse_dense"
    "encode_core/encode_cat001_into_reuse_sparse_high_frn"
  )
  local -a required_markers=(
    "criterion-fast-core: expected checksum validated:"
    "criterion-fast-core: typed_variation_coverage workload="
    "criterion-fast-core-view: view_baseline checksum="
    "criterion-encode-core: baseline dense_bytes="
    "criterion-encode-core: allocation_probe dense_new_vec_alloc_calls="
  )

  for profile in "${required_profiles[@]}"; do
    if ! grep -Fq "${profile}" "${bench_artifact}"; then
      echo "verify-local: benchmark gate failed: missing profile ${profile}." >&2
      return 1
    fi
  done

  for marker in "${required_markers[@]}"; do
    if ! grep -Fq "${marker}" "${bench_artifact}"; then
      echo "verify-local: benchmark gate failed: missing benchmark marker '${marker}'." >&2
      return 1
    fi
  done

  counts="$(grep -Eo 'Collecting [0-9]+ samples' "${bench_artifact}" | awk '{print $2}' || true)"
  if [[ -z "${counts}" ]]; then
    echo "verify-local: benchmark gate failed: unable to read measured sample counts from Criterion output." >&2
    return 1
  fi
  min_samples="$(printf '%s\n' "${counts}" | sort -n | head -n 1)"
  if [[ -z "${min_samples}" ]]; then
    echo "verify-local: benchmark gate failed: empty sample count parse result." >&2
    return 1
  fi
  if (( min_samples < required_samples )); then
    echo "verify-local: benchmark gate failed: measured samples ${min_samples} < required ${required_samples}." >&2
    return 1
  fi

  counters_mib="$(extract_profile_throughput_mib "${bench_artifact}" "fast_core/decode_events_counters")"
  if awk -v v="${counters_mib}" -v min="${required_mib}" 'BEGIN { exit (v + 0.0 < min + 0.0) ? 0 : 1 }'; then
    echo "verify-local: benchmark gate failed: decode_events_counters throughput ${counters_mib} MiB/s < required ${required_mib} MiB/s." >&2
    return 1
  fi

  encode_into_mib="$(extract_profile_throughput_mib "${bench_artifact}" "encode_core/encode_cat048_into_reuse_dense")"
  if awk -v min="${required_encode_mib}" 'BEGIN { exit (min + 0.0 > 0.0) ? 0 : 1 }'; then
    if awk -v v="${encode_into_mib}" -v min="${required_encode_mib}" 'BEGIN { exit (v + 0.0 < min + 0.0) ? 0 : 1 }'; then
      echo "verify-local: benchmark gate failed: encode_cat048_into_reuse_dense throughput ${encode_into_mib} MiB/s < required ${required_encode_mib} MiB/s." >&2
      return 1
    fi
  fi

  echo "verify-local: benchmark gates passed: decode_events_counters=${counters_mib} MiB/s, encode_cat048_into_reuse_dense=${encode_into_mib} MiB/s, min_samples=${min_samples}."
}

run_benchmark() {
  local bench_core="$1"
  local bench_name="$2"
  local bench_artifact="$3"
  local tee_mode="$4"
  local dataset_abs="${5:-}"
  local expected_checksum="${6:-}"
  local tee_label="tee"
  local -a bench_env=(CARGO_TERM_COLOR=never)
  local -a tee_args=("${bench_artifact}")

  if [[ "${tee_mode}" == "append" ]]; then
    tee_label="tee -a"
    tee_args=(-a "${bench_artifact}")
  fi
  if [[ -n "${dataset_abs}" ]]; then
    bench_env+=(
      RUSTERIX_BENCH_DATASET="${dataset_abs}"
      RUSTERIX_BENCH_EXPECTED_CHECKSUM="${expected_checksum}"
    )
  fi

  echo "verify-local: [benchmarks] taskset -c ${bench_core} cargo bench -p rusterix-bench --bench ${bench_name} | ${tee_label} ${bench_artifact}"
  taskset -c "${bench_core}" \
    env "${bench_env[@]}" \
      cargo bench -p rusterix-bench --bench "${bench_name}" \
    2>&1 | tee "${tee_args[@]}"
}

run_optional_perf() {
  local bench_core="$1"
  local dataset_abs="$2"
  local expected_checksum="$3"
  local perf_artifact="$4"
  local perf_status

  if ! command -v perf >/dev/null 2>&1; then
    echo "verify-local: perf not installed; optional counters skipped." | tee "${perf_artifact}"
    return 0
  fi

  echo "verify-local: [bench-perf] taskset -c ${bench_core} perf stat ... | tee ${perf_artifact}"
  set +e
  taskset -c "${bench_core}" perf stat -e cycles,instructions,branches,branch-misses \
    env CARGO_TERM_COLOR=never \
      RUSTERIX_BENCH_DATASET="${dataset_abs}" \
      RUSTERIX_BENCH_EXPECTED_CHECKSUM="${expected_checksum}" \
      cargo bench -p rusterix-bench --bench fast_core \
    2>&1 | tee "${perf_artifact}"
  perf_status=$?
  set -e
  if (( perf_status != 0 )); then
    echo "verify-local: perf stat failed (exit=${perf_status}); counters are optional, see artifact for details." \
      | tee -a "${perf_artifact}"
  fi
}

write_benchmark_report() {
  local report_artifact="$1"
  local timestamp_utc="$2"
  local bench_core="$3"
  local dataset_path="$4"
  local expected_checksum="$5"
  local env_artifact="$6"
  local bench_artifact="$7"
  local perf_artifact="$8"

  cat >"${report_artifact}" <<EOF
# verify-local benchmark run (${timestamp_utc})

- bench_core: ${bench_core}
- dataset_path: ${dataset_path}
- expected_checksum: ${expected_checksum}
- environment_artifact: ${env_artifact}
- benchmark_artifact: ${bench_artifact}
- perf_artifact: ${perf_artifact}
EOF
}

run_default_bench_flow() {
  local bench_core="${RUSTERIX_BENCH_CORE:-6}"
  local artifact_dir="${RUSTERIX_VERIFY_BENCH_ARTIFACT_DIR:-docs/benchmarks/artifacts}"
  local report_dir="${RUSTERIX_VERIFY_BENCH_REPORT_DIR:-docs/benchmarks/reports}"
  local expectations_file="sample-data/cat048_bench_expectations.env"
  local timestamp_utc
  timestamp_utc="$(date -u +%Y%m%dT%H%M%SZ)"

  require_executable "scripts/capture-bench-env.sh" "scripts/capture-bench-env.sh must be executable."
  require_file "${expectations_file}" "missing ${expectations_file}."

  # shellcheck disable=SC1090
  source "${expectations_file}"
  if [[ -z "${DATASET_PATH:-}" || -z "${EXPECTED_CHECKSUM_HEX:-}" ]]; then
    echo "verify-local: benchmark expectations file is missing DATASET_PATH or EXPECTED_CHECKSUM_HEX." >&2
    exit 2
  fi

  local dataset_abs="${REPO_ROOT}/${DATASET_PATH}"
  require_file "${dataset_abs}" "benchmark dataset missing: ${dataset_abs}"

  mkdir -p "${artifact_dir}" "${report_dir}"

  local env_artifact="${artifact_dir}/verify-local-env-${timestamp_utc}.txt"
  local bench_artifact="${artifact_dir}/verify-local-bench-${timestamp_utc}.txt"
  local perf_artifact="${artifact_dir}/verify-local-perf-${timestamp_utc}.txt"
  local report_artifact="${report_dir}/verify-local-${timestamp_utc}.md"

  echo "verify-local: [bench-env] RUSTERIX_BENCH_CORE=${bench_core} scripts/capture-bench-env.sh ${env_artifact}"
  RUSTERIX_BENCH_CORE="${bench_core}" scripts/capture-bench-env.sh "${env_artifact}"

  run_benchmark "${bench_core}" "fast_core" "${bench_artifact}" "write" "${dataset_abs}" "${EXPECTED_CHECKSUM_HEX}"
  run_benchmark "${bench_core}" "fast_core_view" "${bench_artifact}" "append" "${dataset_abs}" "${EXPECTED_CHECKSUM_HEX}"
  run_benchmark "${bench_core}" "encode_core" "${bench_artifact}" "append"
  run_optional_perf "${bench_core}" "${dataset_abs}" "${EXPECTED_CHECKSUM_HEX}" "${perf_artifact}"

  if [[ ! -s "${env_artifact}" || ! -s "${bench_artifact}" || ! -s "${perf_artifact}" ]]; then
    echo "verify-local: benchmark artifact generation failed." >&2
    exit 1
  fi

  enforce_runtime_lookup_gate
  enforce_benchmark_gates "${bench_artifact}"

  write_benchmark_report \
    "${report_artifact}" \
    "${timestamp_utc}" \
    "${bench_core}" \
    "${DATASET_PATH}" \
    "${EXPECTED_CHECKSUM_HEX}" \
    "${env_artifact}" \
    "${bench_artifact}" \
    "${perf_artifact}"

  echo "verify-local: benchmark artifacts recorded:"
  echo "verify-local:   ${env_artifact}"
  echo "verify-local:   ${bench_artifact}"
  echo "verify-local:   ${perf_artifact}"
  echo "verify-local: benchmark summary: ${report_artifact}"
}

boundary_cmd="${RUSTERIX_VERIFY_BOUNDARY_CMD:-cargo deny --manifest-path crates/rusterix-runtime/Cargo.toml check bans}"
fmt_cmd="${RUSTERIX_VERIFY_FMT_CMD:-cargo fmt --all -- --check}"
clippy_cmd="${RUSTERIX_VERIFY_CLIPPY_CMD:-cargo clippy --workspace --all-targets -- -D warnings}"
test_cmd="${RUSTERIX_VERIFY_TEST_CMD:-cargo test --workspace}"
bench_cmd="${RUSTERIX_VERIFY_BENCH_CMD:-}"

run_step "boundary" "${boundary_cmd}"
run_step "generated" "scripts/verify-generated.sh"
run_step "fmt" "${fmt_cmd}"
run_step "clippy" "${clippy_cmd}"
run_step "tests" "${test_cmd}"

if [[ "${skip_bench}" != "1" ]]; then
  if [[ -n "${bench_cmd}" ]]; then
    run_step "benchmarks" "${bench_cmd}"
  else
    run_default_bench_flow
  fi
fi

echo "verify-local: all requested checks passed."
