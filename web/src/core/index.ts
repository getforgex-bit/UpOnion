import type { CoreApi, CoreInit, CoreKind } from "./api";

export type { CoreApi, CoreInit, CoreKind } from "./api";
export * from "./types";

/** Crea el core. `?core=mock` en la URL fuerza el simulado. */
export async function createCore(kind: CoreKind, init: CoreInit): Promise<CoreApi> {
  if (kind === "wasm") {
    try {
      const mod = await import("./wasm-core");
      return await mod.createWasmCore(init);
    } catch (err) {
      console.warn("[core] WASM no disponible, usando mock:", err);
    }
  }
  const mod = await import("./mock-core");
  return mod.createMockCore(init);
}
