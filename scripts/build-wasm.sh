#!/usr/bin/env bash
# Compila cebolla-wasm y genera el glue en web/public/wasm (versionado en git).
# Requiere: rustup target add wasm32-unknown-unknown
#           cargo install wasm-bindgen-cli --version 0.2.130 --locked
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

cargo build --release --target wasm32-unknown-unknown -p cebolla-wasm
OUT="$ROOT/web/public/wasm"
mkdir -p "$OUT"
wasm-bindgen --target web --no-typescript --out-dir "$OUT" \
  "$ROOT/target/wasm32-unknown-unknown/release/cebolla_wasm.wasm"

if command -v wasm-opt >/dev/null 2>&1; then
  wasm-opt -Oz "$OUT/cebolla_wasm_bg.wasm" -o "$OUT/cebolla_wasm_bg.wasm"
else
  echo "wasm-opt no encontrado: se omite la optimizacion extra" >&2
fi
ls -l "$OUT"
