import type { GameEvent, Grade, MaterialId } from "../core/types";
import type { Texture, Voice } from "./synthesis";

type Cue = GameEvent["type"];

const tone = (from: number, to: number, ms: number, gain: number, delay = 0, wave: "sine" | "triangle" = "sine"): Voice =>
  ({ source: { wave, from, to }, length: ms / 1000, gain, delay: delay / 1000 });
const rustle = (band: number, q: number, ms: number, gain: number, delay = 0): Voice =>
  ({ source: { band, q }, length: ms / 1000, gain, delay: delay / 1000 });
const onTexture = (texture: Texture, ms: number, gain: number): Voice =>
  rustle(texture.band, texture.q, ms, gain);

const paper = { band: 1750, q: 0.85 };
const cardboard = { band: 830, q: 1.25 };
const materialTimbre: Record<MaterialId, Texture> = {
  ToiletPaper: paper,
  WhitePaper: paper,
  RuledPaper: paper,
  DoubleRuled: paper,
  GridPaper: paper,
  GraphPaper: paper,
  Kraft: paper,
  Corrugated: cardboard,
  Cardstock: cardboard,
  Watercolor: paper,
  Cork: { band: 530, q: 1.65 },
  Canvas: { band: 1250, q: 0.62 },
  Wood: { band: 1030, q: 3.1 },
};

export const precision: Record<Grade, number> = { Poor: 0, Good: 1, Excellent: 2, Perfect: 3 };

const launchPitch: Record<Grade, number> = { Poor: 190, Good: 247, Excellent: 294, Perfect: 392 };
const impactPitch: Record<Grade, number> = { Poor: 123, Good: 145, Excellent: 173, Perfect: 196 };

const cues = {
  LayerLost: [rustle(2420, 0.95, 91, 0.19), rustle(1480, 1.1, 62, 0.10, 24)],
  OnionLost: [tone(144, 58, 148, 0.12, 0, "triangle"), rustle(710, 0.85, 99, 0.145)],
  LayersPortal: [tone(392, 395, 82, 0.073), tone(587, 590, 104, 0.061, 36)],
  Cloned: [tone(330, 340, 63, 0.09), tone(440, 450, 78, 0.074, 38), tone(660, 663, 100, 0.056, 72)],
  ReserveUsed: [tone(247, 294, 98, 0.09, 0, "triangle"), tone(392, 392, 114, 0.065, 55)],
  StartCannonFired: [rustle(570, 0.9, 130, 0.16), tone(104, 218, 146, 0.105, 0, "triangle")],
  RunEnded: [tone(330, 306, 116, 0.074), tone(247, 219, 148, 0.078, 80)],
  CircleHit: [tone(520, 390, 75, 0.093, 0, "triangle")],
  JumpReady: [tone(428, 440, 82, 0.072)],
  JumpLevelUp: [tone(330, 330, 83, 0.067), tone(495, 498, 107, 0.071, 48)],
  JumpRebirth: [tone(330, 330, 120, 0.071), tone(494, 494, 129, 0.062, 54), tone(659, 659, 150, 0.057, 105)],
  UpgradeBought: [rustle(1340, 2.4, 33, 0.115), tone(277, 304, 82, 0.085, 17, "triangle")],
  LayerBought: [rustle(2110, 0.9, 53, 0.13), tone(440, 450, 88, 0.067, 25)],
  OnionRebirth: [tone(262, 262, 141, 0.081, 0, "triangle"), tone(392, 392, 133, 0.058, 54), tone(523, 523, 150, 0.055, 108)],
  OfflineGains: [tone(349, 349, 100, 0.065), tone(523, 523, 127, 0.057, 63)],
} as const;

const golden = [tone(659, 659, 115, 0.077), tone(988, 990, 140, 0.057, 30)];

export const cueOrder: readonly Cue[] = [
  "OnionLost", "LayerLost", "Impact", "Launched", "Cloned", "ReserveUsed", "LayersPortal",
  "CircleHit", "OnionRebirth", "JumpRebirth", "JumpLevelUp", "UpgradeBought", "LayerBought",
  "StartCannonFired", "RunEnded", "MaterialChanged", "JumpReady", "OfflineGains",
];

export function chooseCue(current: GameEvent | undefined, event: GameEvent): GameEvent {
  if (current?.type === "Impact" && event.type === "Impact") {
    return precision[event.grade] > precision[current.grade] ? event : current;
  }
  if (current?.type === "CircleHit" && event.type === "CircleHit" && event.golden) return event;
  return current ?? event;
}

export function voicesFor(event: GameEvent, material: MaterialId): readonly Voice[] {
  const texture = materialTimbre[material];

  switch (event.type) {
    case "RunStarted":
    case "StartRewardCredited":
      return [];
    case "Launched":
      return [onTexture(texture, 107, 0.20), tone(launchPitch[event.grade] * 0.64, launchPitch[event.grade], 96, 0.083)];
    case "Impact":
      return event.grade === "Perfect"
        ? [onTexture(texture, 49, 0.12), tone(196, 119, 65, 0.108, 0, "triangle"),
          tone(523, 523, 103, 0.070), tone(784, 784, 106, 0.055, 10)]
        : [onTexture(texture, 51, 0.14), tone(impactPitch[event.grade], 83, 73, 0.11, 0, "triangle")];
    case "MaterialChanged": {
      const next = materialTimbre[event.material];
      return [onTexture(next, 159, 0.19), tone(next.band * 0.24, next.band * 0.18, 122, 0.079, 22, "triangle")];
    }
    case "CircleHit":
      return event.golden ? golden : cues.CircleHit;
    default:
      return cues[event.type];
  }
}
