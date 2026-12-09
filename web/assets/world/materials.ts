import { materials, palette } from "../../src/app/tokens";
import type { MaterialId } from "../../src/core/types";
import { drawingContext, makeSurface, randomFor, type DrawingContext } from "../../src/render/canvas";

export type Paper = MaterialId | "Neutral";
export const tileSize = 240;

// Tintas de las paredes: color, sección cortada y marca interior del soporte.
export const wallInk: Record<MaterialId, { edge: string; fill: string; mark: string; spacing: number; slant: number }> = {
  ToiletPaper: { edge: "#6d504d", fill: "#bd9d89", mark: "#f7e6d9", spacing: .20, slant: .02 },
  WhitePaper: { edge: "#59514a", fill: "#e0d7c6", mark: "#a19688", spacing: .26, slant: .04 },
  RuledPaper: { edge: "#43566b", fill: "#b7c4d0", mark: "#f7eee3", spacing: .17, slant: .05 },
  DoubleRuled: { edge: "#784851", fill: "#cda8a9", mark: "#fae4d5", spacing: .12, slant: .08 },
  GridPaper: { edge: "#465b58", fill: "#aebeb0", mark: "#e4eee0", spacing: .14, slant: .00 },
  GraphPaper: { edge: "#38564a", fill: "#9cb0a1", mark: "#eff0da", spacing: .09, slant: .00 },
  Kraft: { edge: "#614126", fill: "#b58353", mark: "#eed4a3", spacing: .18, slant: .15 },
  Corrugated: { edge: "#553720", fill: "#986542", mark: "#efc89f", spacing: .09, slant: .02 },
  Cardstock: { edge: "#6f3d60", fill: "#b784a4", mark: "#f3d8e1", spacing: .23, slant: .12 },
  Watercolor: { edge: "#65534f", fill: "#b093a3", mark: "#f4e2d7", spacing: .21, slant: .09 },
  Cork: { edge: "#5a4934", fill: "#a98359", mark: "#e1bc90", spacing: .13, slant: .07 },
  Canvas: { edge: "#4d5240", fill: "#a1a184", mark: "#ede0bd", spacing: .095, slant: .05 },
  Wood: { edge: "#513520", fill: "#a97b56", mark: "#edd1a0", spacing: .19, slant: .16 },
};

function fibres(ctx: DrawingContext, random: () => number, count: number, color: string, length: number) {
  ctx.strokeStyle = color;
  ctx.lineWidth = .7;
  ctx.beginPath();
  for (let i = 0; i < count; i++) {
    const x = 2 + random() * (tileSize - length - 4);
    const y = 2 + random() * (tileSize - 4);
    ctx.moveTo(x, y);
    ctx.lineTo(x + .3 + random() * length, y + (random() - .5) * 3);
  }
  ctx.stroke();
}

function rules(ctx: DrawingContext, step: number, color: string, vertical = false, offset = 0) {
  ctx.strokeStyle = color;
  ctx.lineWidth = 1;
  ctx.beginPath();
  for (let i = offset + .5; i < tileSize; i += step) {
    ctx.moveTo(vertical ? i : 0, vertical ? 0 : i);
    ctx.lineTo(vertical ? i : tileSize, vertical ? tileSize : i);
  }
  ctx.stroke();
}

export function paperTile(paper: Paper, ratio: number) {
  const side = Math.round(tileSize * ratio);
  const surface = makeSurface(side, side);
  const ctx = drawingContext(surface);
  const random = randomFor(paper === "Neutral" ? 34 : Object.keys(materials).indexOf(paper) * 179 + 303);
  ctx.scale(side / tileSize, side / tileSize);
  ctx.fillStyle = paper === "Neutral" ? palette.paper : materials[paper].base;
  ctx.fillRect(0, 0, tileSize, tileSize);
  fibres(ctx, random, 740, "rgba(77,47,33,.10)", 2.8);
  fibres(ctx, random, 400, "rgba(255,255,249,.45)", 3.3);

  switch (paper) {
    case "ToiletPaper":
      ctx.lineWidth = .8;
      for (let y = 10; y < tileSize; y += 20) {
        for (let x = 10; x < tileSize; x += 20) {
          const rx = x + (random() - .5) * 1.7;
          const ry = y + (random() - .5) * 1.7;
          ctx.beginPath();
          ctx.ellipse(rx, ry, 2, 1.2, Math.PI / 5, 0, 2 * Math.PI);
          ctx.strokeStyle = "rgba(120,87,70,.12)";
          ctx.stroke();
          ctx.beginPath();
          ctx.ellipse(rx - .5, ry - .5, 2, 1.2, Math.PI / 5, 0, 2 * Math.PI);
          ctx.strokeStyle = "rgba(255,253,244,.53)";
          ctx.stroke();
        }
      }
      ctx.setLineDash([3, 5]);
      rules(ctx, 120, "rgba(104,77,66,.15)", false, 110);
      break;
    case "WhitePaper":
      fibres(ctx, random, 200, "rgba(121,107,98,.09)", 9);
      break;
    case "RuledPaper":
      rules(ctx, 30, "rgba(77,112,146,.25)", false, 12);
      break;
    case "DoubleRuled":
      rules(ctx, 40, "rgba(155,79,93,.22)", false, 7);
      rules(ctx, 40, "rgba(155,79,93,.16)", false, 16);
      break;
    case "GridPaper":
      rules(ctx, 24, "rgba(74,107,103,.20)", false, 8);
      rules(ctx, 24, "rgba(74,107,103,.20)", true, 8);
      break;
    case "GraphPaper":
      for (const vertical of [false, true]) {
        rules(ctx, 8, "rgba(76,113,95,.14)", vertical);
        rules(ctx, 40, "rgba(76,113,95,.20)", vertical);
      }
      break;
    case "Kraft":
      fibres(ctx, random, 460, "rgba(110,67,34,.22)", 14);
      fibres(ctx, random, 110, "rgba(246,212,159,.46)", 12);
      break;
    case "Corrugated":
      for (let x = 0; x < tileSize; x += 12) {
        const hinge = ctx.createLinearGradient(x, 0, x + 12, 0);
        hinge.addColorStop(0, "rgba(93,45,18,.10)");
        hinge.addColorStop(.28, "rgba(93,45,18,.20)");
        hinge.addColorStop(.74, "rgba(255,208,151,.26)");
        hinge.addColorStop(1, "rgba(93,45,18,.10)");
        ctx.fillStyle = hinge;
        ctx.fillRect(x, 0, 12, tileSize);
      }
      break;
    case "Cardstock":
      fibres(ctx, random, 520, "rgba(104,53,100,.15)", 4.9);
      fibres(ctx, random, 140, "rgba(255,241,218,.45)", 8);
      break;
    case "Watercolor":
      for (const [x, y, radius, color] of [[58, 56, 52, "133,92,135"], [182, 158, 56, "128,147,116"]] as const) {
        const wash = ctx.createRadialGradient(x, y, 4, x, y, radius);
        wash.addColorStop(0, `rgba(${color},.21)`);
        wash.addColorStop(.63, `rgba(${color},.16)`);
        wash.addColorStop(.85, `rgba(${color},.13)`);
        wash.addColorStop(1, `rgba(${color},0)`);
        ctx.fillStyle = wash;
        ctx.fillRect(x - radius, y - radius, 2 * radius, 2 * radius);
      }
      break;
    case "Cork":
      for (let i = 0; i < 310; i++) {
        const x = 5 + random() * (tileSize - 10), y = 5 + random() * (tileSize - 10);
        const radius = 1 + random() * 3.8;
        ctx.fillStyle = i % 3 ? "rgba(102,62,34,.17)" : "rgba(255,216,169,.26)";
        ctx.beginPath();
        ctx.moveTo(x - radius, y);
        ctx.lineTo(x - radius * .35, y - radius * .8);
        ctx.lineTo(x + radius, y - radius * .3);
        ctx.lineTo(x + radius * .8, y + radius * .6);
        ctx.lineTo(x - radius * .3, y + radius * .8);
        ctx.fill();
      }
      break;
    case "Canvas":
      rules(ctx, 4, "rgba(94,84,59,.12)", true);
      rules(ctx, 4, "rgba(255,249,225,.54)", false, 2);
      for (let i = 0; i < 7; i++) {
        const x = 32 + random() * 130, y = 42 + random() * 140;
        ctx.lineWidth = 2.8;
        ctx.strokeStyle = i % 2 ? "rgba(113,108,128,.13)" : "rgba(101,118,73,.14)";
        ctx.beginPath(); ctx.moveTo(x, y); ctx.quadraticCurveTo(x + 13, y - 8, x + 41, y - 13); ctx.stroke();
      }
      break;
    case "Wood":
      ctx.lineWidth = 1;
      for (let y = 4; y < tileSize; y += 7) {
        const bend = 2 + random() * 6;
        ctx.strokeStyle = y % 3 ? "rgba(92,51,24,.28)" : "rgba(251,208,147,.24)";
        ctx.beginPath();
        ctx.moveTo(0, y);
        ctx.bezierCurveTo(52, y, 88, y + bend, 120, y);
        ctx.bezierCurveTo(152, y - bend, 204, y, tileSize, y);
        ctx.stroke();
      }
      ctx.strokeStyle = "rgba(91,51,31,.14)";
      for (let i = 1; i <= 3; i++) {
        ctx.beginPath(); ctx.ellipse(104, 119, i * 7, i * 2, .08, 0, Math.PI * 2); ctx.stroke();
      }
      break;
    case "Neutral":
      break;
  }
  return surface;
}
