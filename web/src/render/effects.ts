import type { ScreenMap } from "../app/camera";
import { palette } from "../app/tokens";
import type { GameEvent, Grade, Vec2 } from "../core/types";
import { drawSticker } from "./sprites";

export const preciseInk: Record<Grade, string> = {
  Perfect: "#465826",
  Excellent: "#6c6925",
  Good: "#805626",
  Poor: "#8b464a",
};

type Mark = { pos: Vec2; age: number; life: number; color: string; stamp: number } & (
  { kind: "peel" } | { kind: "caption" | "burst" | "halo" | "loss"; text: string }
);

const pointFormatter = new Intl.NumberFormat("es", { maximumFractionDigits: 1 });

function markFor(event: GameEvent): Mark | undefined {
  switch (event.type) {
    case "Impact":
      return { kind: "caption", text: `+${pointFormatter.format(event.points)}`,
        pos: event.pos, age: 0, life: 690, color: preciseInk[event.grade], stamp: event.onionId };
    case "LayerLost":
      return { kind: "peel", pos: event.pos, age: 0, life: 540, color: "#8b464a", stamp: event.onionId };
    case "OnionLost":
      return { kind: "loss", text: "Perdida", pos: event.pos, age: 0, life: 760, color: "#8b464a", stamp: event.onionId };
    case "LayersPortal":
      return { kind: "burst", text: `+${event.gained} ${event.gained === 1 ? "capa" : "capas"}`,
        pos: event.pos, age: 0, life: 840, color: "#732e64", stamp: event.onionId };
    case "Cloned":
      return { kind: "burst", text: `+${event.newIds.length} ${event.newIds.length === 1 ? "clon" : "clones"}`,
        pos: event.pos, age: 0, life: 840, color: "#40582e", stamp: event.sourceId };
    case "ReserveUsed":
      return { kind: "halo", text: "Reserva", pos: event.pos, age: 0, life: 800, color: "#77501d", stamp: event.reservesLeft };
    default:
      return undefined;
  }
}

function drawMark(ctx: CanvasRenderingContext2D, mark: Mark, map: ScreenMap, reduced: boolean, peel: HTMLImageElement) {
  const p = map.toScreen(mark.pos);
  const t = mark.age / mark.life;
  const drift = reduced ? 0 : t;
  ctx.globalAlpha = Math.min(1, (1 - t) * 2.35);
  ctx.strokeStyle = mark.color;
  ctx.fillStyle = mark.color;
  ctx.lineCap = "round";
  ctx.lineJoin = "round";
  if (mark.kind === "peel") {
    const sign = mark.stamp % 2 ? -1 : 1;
    const radius = Math.min(29, Math.max(21, map.scale * .52));
    ctx.save();
    ctx.translate(p.x + sign * (radius + 35 * drift), p.y - 5 + 34 * drift * drift);
    ctx.rotate(sign * (.22 + drift * 1.8));
    drawSticker(ctx, peel, -radius, -radius * .65, radius * 2, radius * 1.3);
    ctx.restore();
    return;
  }
  if (mark.kind === "halo") {
    ctx.lineWidth = 1.8;
    ctx.setLineDash([4, 4]);
    ctx.beginPath(); ctx.arc(p.x, p.y, 19 + 16 * drift, 0, 2 * Math.PI); ctx.stroke();
    ctx.setLineDash([]);
  }
  if (mark.kind === "loss" || mark.kind === "burst") {
    ctx.lineWidth = 1.6;
    ctx.beginPath();
    for (const angle of [0, 1.04, 2.13, 3.14, 4.16, 5.18]) {
      const x = Math.cos(angle), y = Math.sin(angle);
      const spread = 13 + 18 * drift;
      ctx.moveTo(p.x + x * spread, p.y + y * spread);
      ctx.lineTo(p.x + x * (spread + 6), p.y + y * (spread + 6));
    }
    ctx.stroke();
  }
  const x = p.x + (mark.stamp % 3 - 1) * 6;
  const y = p.y - 31 - drift * 23;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.font = mark.kind === "caption" ? "bold 15px Georgia, serif" : "700 12px system-ui, sans-serif";
  ctx.strokeStyle = palette.paper;
  ctx.lineWidth = 3.5;
  ctx.strokeText(mark.text, x, y);
  ctx.fillText(mark.text, x, y);
}

export function createEventsPainter() {
  const marks: Mark[] = [];
  return {
    clear() { marks.length = 0; },
    draw(ctx: CanvasRenderingContext2D, events: GameEvent[], dt: number, map: ScreenMap, reduced: boolean, peel: HTMLImageElement) {
      for (const event of events) {
        const mark = markFor(event);
        if (!mark) continue;
        if (reduced) mark.life = 440;
        if (marks.length === 48) marks.shift();
        marks.push(mark);
      }
      if (!marks.length) return;
      ctx.save();
      let active = 0;
      for (const mark of marks) {
        mark.age += dt;
        if (mark.age >= mark.life) continue;
        drawMark(ctx, mark, map, reduced, peel);
        marks[active++] = mark;
      }
      marks.length = active;
      ctx.restore();
    },
  };
}
