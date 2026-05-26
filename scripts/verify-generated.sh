#!/usr/bin/env bash
set -euo pipefail

# Reproducibility entrypoint for generated sources.
#
# Contract:
# 1) Run the all-category codegen invocation.
# 2) Fail with non-zero exit when generated sources are not clean after codegen.
#
# Preconditions:
# - Run inside this git repo (script auto-cds to repo root).
# - `crates/rusterix-generated/src` exists.
# - `specs/` contains at least one parseable category target.
# - Either:
#   a) `RUSTERIX_CODEGEN_CMD` is set to the exact codegen command, or
#   b) `scripts/codegen-all-categories.sh` exists and is executable.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
GENERATED_ROOT="crates/rusterix-generated/src"
SPECS_ROOT="specs"

cd "${REPO_ROOT}"

if ! git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "verify-generated: must run inside a git work tree." >&2
  exit 2
fi

for path in "${GENERATED_ROOT}" "${SPECS_ROOT}"; do
  if [[ ! -d "${path}" ]]; then
    echo "verify-generated: precondition not met: missing ${path}." >&2
    exit 2
  fi
done

if [[ -n "${RUSTERIX_CODEGEN_CMD:-}" ]]; then
  echo "verify-generated: running codegen via RUSTERIX_CODEGEN_CMD"
  bash -lc "${RUSTERIX_CODEGEN_CMD}"
elif [[ -x "scripts/codegen-all-categories.sh" ]]; then
  echo "verify-generated: running scripts/codegen-all-categories.sh"
  scripts/codegen-all-categories.sh
else
  cat >&2 <<'EOF'
verify-generated: precondition not met: no codegen command configured.
Set RUSTERIX_CODEGEN_CMD to the exact all-category invocation, or add
scripts/codegen-all-categories.sh as the default codegen entrypoint.
EOF
  exit 2
fi

changes="$(git status --porcelain --untracked-files=all -- "${GENERATED_ROOT}")"
if [[ -n "${changes}" ]]; then
  echo "verify-generated: non-zero: generated output changed after codegen." >&2
  printf '%s\n' "${changes}" >&2
  echo "verify-generated: inspect diff with: git diff -- ${GENERATED_ROOT}" >&2
  exit 1
fi

echo "verify-generated: generated output is clean."
