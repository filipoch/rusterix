#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

cd "${REPO_ROOT}"

cmd=(
  cargo run -p rusterix-codegen --
  --all-categories
)

if [[ -n "${RUSTERIX_ASPEC_UPSTREAM_REV:-}" ]]; then
  cmd+=(--upstream-rev "${RUSTERIX_ASPEC_UPSTREAM_REV}")
fi

"${cmd[@]}"

# Keep generated sources in rustfmt-normalized form checked into git.
cargo fmt --all
