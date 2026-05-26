#!/usr/bin/env bash
set -euo pipefail

usage() {
  cat <<'EOF'
Usage: scripts/capture-bench-env.sh [output-path]

Capture local benchmark environment state for RFC 4.1 reporting:
- CPU affinity (`taskset -p`)
- governor/boost state
- SMT sibling topology
- AC power status (when readable)
- kernel/cpu metadata

Environment:
  RUSTERIX_BENCH_CORE   Pinned benchmark core id (default: 6)
EOF
}

if [[ "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
  usage
  exit 0
fi

bench_core="${RUSTERIX_BENCH_CORE:-6}"
timestamp_utc="$(date -u +%Y%m%dT%H%M%SZ)"
output_path="${1:-docs/benchmarks/artifacts/bench-env-${timestamp_utc}.txt}"
mkdir -p "$(dirname "${output_path}")"

{
  echo "timestamp_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "bench_core=${bench_core}"
  echo "hostname=$(hostname 2>/dev/null || echo unknown)"
  echo "kernel=$(uname -srmo)"
  echo
  echo "## taskset -p $$"
  taskset -p $$ 2>&1 || true
  echo
  echo "## lscpu"
  lscpu 2>&1 || true
  echo
  echo "## governor(core=${bench_core})"
  if [[ -r "/sys/devices/system/cpu/cpu${bench_core}/cpufreq/scaling_governor" ]]; then
    cat "/sys/devices/system/cpu/cpu${bench_core}/cpufreq/scaling_governor"
  else
    echo "unavailable"
  fi
  echo
  echo "## boost_policy"
  if [[ -r "/sys/devices/system/cpu/cpufreq/boost" ]]; then
    printf "cpufreq.boost="
    cat "/sys/devices/system/cpu/cpufreq/boost"
  elif [[ -r "/sys/devices/system/cpu/intel_pstate/no_turbo" ]]; then
    printf "intel_pstate.no_turbo="
    cat "/sys/devices/system/cpu/intel_pstate/no_turbo"
  elif [[ -r "/sys/devices/system/cpu/amd_pstate/cpb_boost" ]]; then
    printf "amd_pstate.cpb_boost="
    cat "/sys/devices/system/cpu/amd_pstate/cpb_boost"
  else
    echo "unavailable"
  fi
  echo
  echo "## cpupower frequency-info"
  if command -v cpupower >/dev/null 2>&1; then
    cpupower frequency-info 2>&1 || true
  else
    echo "cpupower not installed"
  fi
  echo
  echo "## thread_siblings_list(core=${bench_core})"
  if [[ -r "/sys/devices/system/cpu/cpu${bench_core}/topology/thread_siblings_list" ]]; then
    cat "/sys/devices/system/cpu/cpu${bench_core}/topology/thread_siblings_list"
  else
    echo "unavailable"
  fi
  echo
  echo "## AC power status"
  if compgen -G "/sys/class/power_supply/AC*/online" >/dev/null; then
    for ac_online in /sys/class/power_supply/AC*/online; do
      printf "%s=" "${ac_online}"
      cat "${ac_online}" 2>/dev/null || true
    done
  elif compgen -G "/sys/class/power_supply/Mains*/online" >/dev/null; then
    for ac_online in /sys/class/power_supply/Mains*/online; do
      printf "%s=" "${ac_online}"
      cat "${ac_online}" 2>/dev/null || true
    done
  else
    echo "unavailable"
  fi
} > "${output_path}"

echo "capture-bench-env: wrote ${output_path}"
