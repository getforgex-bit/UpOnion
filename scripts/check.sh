#!/usr/bin/env bash
# Verificacion completa: Rust (fmt, clippy, tests), build wasm, build web y e2e.
# Falla en el primer error indicando que paso fallo.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

STEP="(inicio)"
trap 'rc=$?; if [ "$rc" -ne 0 ]; then echo "FALLO en el paso: $STEP" >&2; fi' EXIT

step() {
  STEP="$1"
  shift
  echo "==> $STEP"
  "$@"
}

step "cargo fmt --check" cargo fmt --all --check
step "cargo clippy" cargo clippy --workspace --all-targets -- -D warnings
step "cargo test" cargo test --workspace
step "build wasm" bash "$ROOT/scripts/build-wasm.sh"
step "npm ci" npm --prefix "$ROOT/web" ci
step "npm run build" npm --prefix "$ROOT/web" run build
step "e2e (Playwright)" npm --prefix "$ROOT/web" run e2e

STEP="(terminado)"
echo "Todo en verde."
