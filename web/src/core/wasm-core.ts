// Adaptador Rust→WASM. Lo implementa el equipo de lógica (Sonnet C) cuando exista
// crates/cebolla-wasm. Mientras tanto lanza un error y se usa el mock.
import type { CoreApi, CoreInit } from "./api";

export async function createWasmCore(_init: CoreInit): Promise<CoreApi> {
  throw new Error("cebolla-wasm todavía no está compilado");
}
