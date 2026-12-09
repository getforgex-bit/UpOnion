// [CODEX] Juice: sonido (WebAudio sintetizado), vibración y efectos. Se conecta en CX-04.
import type { GameEvent, Snapshot } from "../core/types";

export interface FxModule {
  handle(events: GameEvent[], snap: Snapshot): void;
}

export function createFx(): FxModule {
  return { handle() {} };
}
