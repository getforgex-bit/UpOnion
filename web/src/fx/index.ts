import type { GameEvent, Snapshot } from "../core/types";
import { chooseCue, cueOrder, precision, voicesFor } from "./sounds";
import { Synth } from "./synthesis";
import "./motion.css";

export interface FxModule {
  handle(events: GameEvent[], snap: Snapshot): void;
}

const haptics = [
  0,
  12,
  22,
  [20, 25, 18],
];
const hapticCooldownMs = 120;
const impactCooldownMs = 65;
const shakeCooldownMs = 260;

export function createFx(): FxModule {
  const Audio = window.AudioContext
    ?? (window as Window & { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
  let synth: Synth | undefined;
  let audioAvailable = Boolean(Audio);
  let sound = false;
  let activated = false;
  let pendingOffline: GameEvent | undefined;
  let lastImpact = -Infinity;
  let lastImpactPrecision = -1;
  let vibration = false;
  let lastVibration = -Infinity;
  let lastHaptic = 0;
  let lastShake = -Infinity;
  const frameCues = new Map<GameEvent["type"], GameEvent>();
  const canvas = document.getElementById("world");

  function unlock(event: Event) {
    if (!event.isTrusted) return;
    if (event.type === "pointerdown" && (event as PointerEvent).pointerType !== "mouse") return;
    activated = true;
    if (!audioAvailable || synth?.running) return;

    try {
      if (!synth) {
        synth = new Synth(new Audio());
        synth.setEnabled(sound);
      }
      if (!synth.running) void synth.resume().catch(() => {});
    } catch {
      audioAvailable = false;
      pendingOffline = undefined;
    }
  }

  // On a touchscreen, release is the event that grants browser activation.
  for (const gesture of ["pointerdown", "pointerup", "touchend", "keydown", "click"]) {
    window.addEventListener(gesture, unlock, { capture: true, passive: true });
  }

  function vibrate(pattern: VibratePattern): boolean {
    try {
      return navigator.vibrate?.(pattern) ?? false;
    } catch {
      return false;
    }
  }

  function shake(now: number) {
    if (!canvas || now - lastShake < shakeCooldownMs || window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) return;
    lastShake = now;
    canvas.classList.add("fx-onion-lost");
    window.setTimeout(() => canvas.classList.remove("fx-onion-lost"), 170);
  }

  return {
    handle(events, snap) {
      if (sound !== snap.settings.sound) {
        sound = snap.settings.sound;
        synth?.setEnabled(sound);
        if (!sound) pendingOffline = undefined;
      }

      if (vibration !== snap.settings.vibration) {
        vibration = snap.settings.vibration;
        if (!vibration && lastHaptic && performance.now() - lastVibration < hapticCooldownMs) {
          vibrate(0);
          lastVibration = -Infinity;
          lastHaptic = 0;
        }
      }

      if (!events.length && (!pendingOffline || !synth?.running)) return;
      if (document.visibilityState === "hidden") return;
      frameCues.clear();
      for (const event of events) {
        frameCues.set(event.type, chooseCue(frameCues.get(event.type), event));
      }

      const offline = frameCues.get("OfflineGains");
      if (offline && sound && audioAvailable) pendingOffline = offline;
      if (pendingOffline) frameCues.set("OfflineGains", pendingOffline);

      const impact = frameCues.get("Impact");
      const perfect = impact?.type === "Impact" && impact.grade === "Perfect";
      const lostOnion = frameCues.has("OnionLost");
      const now = performance.now();
      if (lostOnion) shake(now);
      const haptic = lostOnion ? 3 : frameCues.has("LayerLost") ? 2 : perfect ? 1 : 0;
      if (activated && vibration && haptic && (haptic > lastHaptic || now - lastVibration >= hapticCooldownMs)) {
        if (vibrate(haptics[haptic])) {
          lastVibration = now;
          lastHaptic = haptic;
        }
      }

      if (!sound || !synth?.running) return;
      const material = snap.run?.material.current ?? "WhitePaper";
      for (const type of cueOrder) {
        const event = frameCues.get(type);
        if (!event) continue;
        if (event.type === "Impact" && now - lastImpact < impactCooldownMs && precision[event.grade] <= lastImpactPrecision) continue;
        if (!synth.play(voicesFor(event, material))) continue;
        if (event.type === "OfflineGains") pendingOffline = undefined;
        if (event.type === "Impact") {
          lastImpact = now;
          lastImpactPrecision = precision[event.grade];
        }
      }
    },
  };
}
