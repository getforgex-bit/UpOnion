// Puntos de enchufe del frontend. Codex implementa createRenderer (src/render) y
// createUI (src/ui) con ESTAS firmas; main.ts los conecta al bucle de juego.
import type { CoreApi } from "../core/api";
import type { GameEvent, Snapshot } from "../core/types";

/** Dibuja el mundo del ascenso en el canvas. */
export interface WorldRenderer {
  /** Tamaño del canvas en px CSS y devicePixelRatio. */
  resize(widthPx: number, heightPx: number, dpr: number): void;
  /** Un frame. `events` son los eventos drenados en este frame. */
  render(snap: Snapshot, events: GameEvent[], dtMs: number): void;
  destroy?(): void;
}
export type CreateRenderer = (canvas: HTMLCanvasElement) => WorldRenderer;

/** Pantallas: navegación, HUD, gimnasio, panel de cebollas, tienda y ajustes. */
export interface UIModule {
  update(snap: Snapshot, events: GameEvent[]): void;
  destroy?(): void;
}

export interface UIContext {
  /** Acciones: startRun, buyLayer, jumpLevelUp… (leer estado SOLO desde el snapshot). */
  core: CoreApi;
  /** Capa DOM sobre el canvas. Tiene pointer-events:none; activar en elementos interactivos. */
  root: HTMLElement;
  /** Guarda el progreso ya (además del autoguardado). */
  saveNow(): void;
  /** Muestra u oculta el canvas del mundo (p. ej. fuera del ascenso). */
  setWorldVisible(visible: boolean): void;
}
export type CreateUI = (ctx: UIContext) => UIModule;
