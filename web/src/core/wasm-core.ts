// Adaptador Rust→WASM: envuelve `WasmGame` (crates/cebolla-wasm) en `CoreApi`.
// El glue se genera con `npm run wasm` en web/public/wasm y se carga en tiempo de
// ejecución (import dinámico por URL) para que tsc/vite funcionen aunque no exista.
import type { CoreApi, CoreInit } from "./api";
import type { GameEvent, Snapshot, UpgradeId } from "./types";

/** Interfaz mínima de `WasmGame` (sin depender de .d.ts generados). */
interface WasmGameLike {
  tick(dtMs: number): void;
  setViewport(w: number, h: number): void;
  pointerDown(x: number, y: number): void;
  pointerMove(x: number, y: number): void;
  pointerUp(x: number, y: number): void;
  pointerCancel(): void;
  startRun(): boolean;
  endRun(): void;
  snapshotJson(): string;
  drainEventsJson(): string;
  buyLayer(): boolean;
  onionRebirth(): boolean;
  buyUpgrade(id: string): boolean;
  jumpTapCircle(id: number): boolean;
  jumpLevelUp(): boolean;
  jumpRebirth(): boolean;
  setSettings(sound: boolean, vibration: boolean): void;
  saveJson(nowMs: number): string;
  resetProgress(): void;
}

interface WasmGlue {
  default(input?: unknown): Promise<unknown>;
  WasmGame: new (save: string | undefined, nowMs: number, seed: number) => WasmGameLike;
}

export type WasmCoreApi = CoreApi & { readonly kind: "wasm" };

export async function createWasmCore(init: CoreInit): Promise<WasmCoreApi> {
  const url = new URL("wasm/cebolla_wasm.js", document.baseURI).href;
  const glue = (await import(/* @vite-ignore */ url)) as WasmGlue;
  await glue.default();
  const g = new glue.WasmGame(init.save ?? undefined, init.nowMs, init.seed >>> 0);

  return {
    kind: "wasm",
    tick: (dt) => g.tick(dt),
    setViewport: (w, h) => g.setViewport(w, h),
    pointerDown: (x, y) => g.pointerDown(x, y),
    pointerMove: (x, y) => g.pointerMove(x, y),
    pointerUp: (x, y) => g.pointerUp(x, y),
    pointerCancel: () => g.pointerCancel(),
    startRun: () => g.startRun(),
    endRun: () => g.endRun(),
    snapshot: () => JSON.parse(g.snapshotJson()) as Snapshot,
    drainEvents: () => JSON.parse(g.drainEventsJson()) as GameEvent[],
    buyLayer: () => g.buyLayer(),
    onionRebirth: () => g.onionRebirth(),
    buyUpgrade: (id: UpgradeId) => g.buyUpgrade(id),
    jumpTapCircle: (id) => g.jumpTapCircle(id),
    jumpLevelUp: () => g.jumpLevelUp(),
    jumpRebirth: () => g.jumpRebirth(),
    setSettings: (s, v) => g.setSettings(s, v),
    saveJson: (now) => g.saveJson(now),
    resetProgress: () => g.resetProgress(),
  };
}
