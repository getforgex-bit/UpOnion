import type { CoreApi, CoreInit, CoreKind } from "./api";

export type { CoreApi, CoreInit, CoreKind } from "./api";
export * from "./types";

/** Motivo por el que se pidió el core WASM y se usó el mock (null si no hubo caída). */
export let coreFallbackReason: string | null = null;

/** Crea el core. `?core=mock` en la URL fuerza el simulado. */
export async function createCore(kind: CoreKind, init: CoreInit): Promise<CoreApi> {
  if (kind === "wasm") {
    try {
      const mod = await import("./wasm-core");
      return await mod.createWasmCore(init);
    } catch (err) {
      console.warn("[core] WASM no disponible, usando mock:", err);
      coreFallbackReason = err instanceof Error ? err.message : String(err);
    }
  }
  const mod = await import("./mock-core");
  return mod.createMockCore(init);
}
