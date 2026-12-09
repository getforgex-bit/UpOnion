// CONTRATO frontend ↔ core. La implementación real es Rust→WASM (wasm-core.ts);
// mock-core.ts implementa la misma interfaz para diseñar sin depender del core.
// Coordenadas de puntero: px CSS relativos al canvas, y hacia ABAJO (las del DOM).
import type { GameEvent, Snapshot, UpgradeId } from "./types";

export interface CoreApi {
  /** Avanza la simulación (gimnasio siempre; ascenso si hay partida). */
  tick(dtMs: number): void;
  /** Tamaño del canvas del mundo en px CSS (el core ajusta el alto visible de la cámara). */
  setViewport(widthPx: number, heightPx: number): void;

  // Gesto de lanzamiento (GDD §02): la precisión se captura al apoyar el dedo,
  // la dirección es el deslizamiento y se lanza al soltar.
  pointerDown(x: number, y: number): void;
  pointerMove(x: number, y: number): void;
  pointerUp(x: number, y: number): void;
  pointerCancel(): void;

  /** Inicia una partida (cañón de inicio). false si ya hay una en curso. */
  startRun(): boolean;
  /** Termina/abandona la partida actual y vuelve a menús. */
  endRun(): void;

  snapshot(): Snapshot;
  /** Eventos ocurridos desde la última llamada (vacía la cola). */
  drainEvents(): GameEvent[];

  // Progreso de cebollas
  buyLayer(): boolean;
  onionRebirth(): boolean;
  // Tienda de lanzamiento
  buyUpgrade(id: UpgradeId): boolean;
  // Máquina de saltos
  jumpTapCircle(id: number): boolean;
  jumpLevelUp(): boolean;
  jumpRebirth(): boolean;

  setSettings(sound: boolean, vibration: boolean): void;
  /** Serializa el progreso persistente (no la partida en curso). */
  saveJson(nowMs: number): string;
  /** Borra todo el progreso. */
  resetProgress(): void;
}

export type CoreKind = "wasm" | "mock";

export interface CoreInit {
  /** JSON guardado previamente o null para partida nueva. */
  save: string | null;
  /** Date.now() al arrancar: el core calcula la producción offline (emite OfflineGains). */
  nowMs: number;
  seed: number;
}
