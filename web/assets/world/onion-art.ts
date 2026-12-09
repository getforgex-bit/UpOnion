import { randomFor, type DrawingContext } from "../../src/render/canvas";

export type OnionPalette = readonly [ink: string, skin: string, flesh: string];
export const portraitPalette: OnionPalette = ["#542a46", "#ad638a", "#e5a6b5"];
export const onionCenter = { x: 105, y: 102 };
export const onionArtSide = 216;

// Las mismas curvas dibujan el retrato de portada y todos los bulbos del juego.
const portraitShadow = new Path2D("M22 158c42 15 123 13 166-1-31 21-133 27-166 1Z");
const shadowPencil = new Path2D("M35 168c31 10 88 11 123 3m-115 5c13 3 48 5 67 3");
const leaves = new Path2D("M102 26c-5-11-9-16-20-19 7 8 8 16 12 23m11-4c2-9 9-16 22-17-10 6-14 15-16 22");
const leafTip = new Path2D("M104 26c-2-8-1-15 4-22 5 10 2 18-1 25");
const outerShell = new Path2D("M104 22c1 13 16 21 33 29 15 7 33 19 40 35 8 18 9 34-2 48-14 18-36 24-60 26-28 2-49-3-68-13-19-10-26-26-24-43 2-22 18-40 41-54 16-10 33-12 40-28Z");
const middleShell = new Path2D("M104 36c9 14 20 15 39 27 19 11 32 25 32 45 1 28-25 41-60 44-32 3-64-6-76-24-16-24-1-48 22-63 17-11 32-14 43-29Z");
const innerShell = new Path2D("M107 51c14 16 33 19 47 36 18 20 11 40-11 51-25 12-67 10-88-7-13-11-12-31 0-47 13-16 40-22 52-33Z");
const thinShell = new Path2D("M109 64c10 9 26 16 36 28 17 18 7 36-12 43-26 9-55 6-70-9-11-11-7-26 3-37 10-11 33-15 43-25Z");
const heart = new Path2D("M111 74c13 10 25 16 31 26 9 14-2 31-21 35-24 4-43-3-51-14-9-13-4-26 10-34 9-6 22-7 31-13Z");
const outerPencil = new Path2D("M98 35c-13 14-30 20-43 31-13 10-23 27-24 38m2 17c5 15 21 27 39 32M119 34c22 18 47 19 61 44 7 14 8 24 5 35m-6 14c-6 13-14 20-28 26");
const gleam = new Path2D("M45 93c5-12 12-20 23-26m-27 34 2-5m97-27c10 6 17 13 21 21m-6 45c-9 5-18 8-32 10m-70-22c4 8 10 13 19 17");
const hatch = new Path2D("M39 124l5-6m-1 14 6-7m0 13 6-6m-1 11 6-5m102-43 7-5m-5 12 8-4m-7 12 9-4m-11 12 9-4M77 147l3-5m6 7 2-4");
const roots = new Path2D("M86 159c-2 7-7 11-12 13m26-11c-3 6-4 11-3 17m12-17c1 6 4 10 9 13m3-14c4 4 10 7 15 6");
const rootFibres = new Path2D("M84 160q-4 6-16 7m24-7q0 11-6 14m17-13-2 16m12-15 10 9m2-11 14 2");
const eyes = new Path2D("M78 109c-3-9 2-20 10-22 9-3 16 4 16 14 0 9-4 15-12 16-6 1-12-2-14-8Zm31-9c0-10 6-17 14-17 9 0 14 8 14 17s-5 15-13 16c-9 1-15-6-15-16Z");
const pupils = new Path2D("M84 105c-1-7 2-12 7-13 5-1 10 4 10 11s-3 11-8 12c-5 0-8-4-9-10Zm31-5c0-6 3-11 8-11 6 0 9 5 9 12 0 6-3 11-8 11s-9-5-9-12Z");
const eyeGlints = new Path2D("M90 96c2-2 4-1 4 2s-4 5-5 3-1-4 1-5Zm31-4c3-1 4 1 3 4s-4 4-5 2 0-5 2-6Z");
const smile = new Path2D("M83 118c-2 0-4 2-6 3m60-5 4 1m-39 5c3 5 7 6 12 0");

const shells = [
  { path: thinShell, scale: .64 },
  { path: innerShell, scale: .76 },
  { path: middleShell, scale: .90 },
  { path: outerShell, scale: 1 },
];

function fill(ctx: DrawingContext, path: Path2D, color: string) {
  ctx.fillStyle = color;
  ctx.fill(path);
}

function stroke(ctx: DrawingContext, path: Path2D, color: string, width: number) {
  ctx.strokeStyle = color;
  ctx.lineWidth = width;
  ctx.stroke(path);
}

function scaleContour(ctx: DrawingContext, amount: number) {
  ctx.translate(onionCenter.x, onionCenter.y);
  ctx.scale(amount, amount);
  ctx.translate(-onionCenter.x, -onionCenter.y);
}

function pencilShading(ctx: DrawingContext, ink: string, seed: number) {
  const random = randomFor(seed);
  ctx.strokeStyle = ink;
  ctx.lineWidth = .74;
  ctx.globalAlpha = .35;
  ctx.beginPath();
  for (let mark = 0; mark < 215; mark++) {
    const y = 32 + random() * 129;
    const x = 22 + random() * 158;
    if (x > 63 && x < 151 && y < 136 && random() < .79) continue;
    ctx.moveTo(x, y);
    ctx.lineTo(x + 1.6 + random() * 5.9, y - 1.8 - random() * 4);
  }
  ctx.stroke();
  ctx.globalAlpha = 1;
}

export function onionOutlineScale(layers: number, maxLayers: number) {
  return .52 + .48 * layers / Math.max(1, layers, maxLayers);
}

export function paintOnionBody(
  ctx: DrawingContext, layers: number, maxLayers: number, colors: OnionPalette, identity = 0,
) {
  const [ink, skin, flesh] = colors;
  const outerScale = onionOutlineScale(layers, maxLayers);
  ctx.lineJoin = "round";
  ctx.lineCap = "round";

  ctx.save();
  scaleContour(ctx, outerScale);
  ctx.translate(2.4, 4.6);
  fill(ctx, outerShell, "#57394936");
  ctx.restore();

  ctx.save();
  scaleContour(ctx, outerScale);
  ctx.save();
  if (!layers) ctx.translate(0, 22);
  fill(ctx, leaves, "#a0a372");
  stroke(ctx, leaves, "#566048", 2.15);
  fill(ctx, leafTip, "#c4bb79");
  stroke(ctx, leafTip, "#566048", 1.96);
  ctx.restore();
  stroke(ctx, roots, "#6d463c", 2.65);
  stroke(ctx, rootFibres, "#9b6a49", 1.3);
  ctx.restore();

  for (let ring = layers; ring > 0; ring--) {
    const ringScale = onionOutlineScale(ring, maxLayers);
    const index = Math.max(0, Math.round((ringScale - .52) / .12) - 1);
    const shell = shells[ring === layers ? shells.length - 1 : index];
    const scale = ringScale / shell.scale;
    ctx.save();
    scaleContour(ctx, scale);
    ctx.fillStyle = ring % 2 === 0 ? skin : flesh;
    ctx.fill(shell.path);
    stroke(ctx, shell.path, ink, (ring === layers ? 3.8 : Math.min(2.25, 19 / Math.max(layers, maxLayers))) / scale);
    ctx.restore();
  }

  fill(ctx, heart, "#f7dec4");
  stroke(ctx, heart, "#946474", 2.05);

  ctx.save();
  ctx.save();
  if (layers > 0) scaleContour(ctx, outerScale);
  ctx.clip(layers > 0 ? outerShell : heart);
  pencilShading(ctx, ink, 9231 + identity % 8 * 283);
  ctx.restore();
  scaleContour(ctx, outerScale);
  if (layers > 0) {
    stroke(ctx, outerPencil, ink, 1.35);
    stroke(ctx, gleam, "#fff0d9c7", 2.35);
    stroke(ctx, hatch, ink, 1.1);
  }
  // Hasta tres puntadas distinguen cuatro variantes de la misma tinta.
  if (identity >= 8) {
    ctx.beginPath();
    for (let mark = 0; mark < Math.floor(identity / 8) % 4; mark++) {
      ctx.moveTo(132 + mark * 6, 146 - mark * 2);
      ctx.lineTo(135 + mark * 6, 138 - mark * 2);
    }
    ctx.strokeStyle = ink;
    ctx.stroke();
  }
  ctx.restore();
}

export function paintOnionFace(ctx: DrawingContext) {
  ctx.lineJoin = "round";
  ctx.lineCap = "round";
  fill(ctx, eyes, "#fff4df");
  stroke(ctx, eyes, "#4d263c", 2.62);
  fill(ctx, pupils, "#3d2338");
  fill(ctx, eyeGlints, "#fff8e9");
  stroke(ctx, smile, "#a94f65", 2.25);
}

export function onionPortraitDataUrl() {
  const canvas = document.createElement("canvas");
  canvas.width = 424;
  canvas.height = 372;
  const ctx = canvas.getContext("2d")!;
  ctx.scale(2, 2);
  fill(ctx, portraitShadow, "#875d703b");
  stroke(ctx, shadowPencil, "#82596f9c", 1.34);
  paintOnionBody(ctx, 4, 4, portraitPalette);
  paintOnionFace(ctx);
  return canvas.toDataURL();
}
