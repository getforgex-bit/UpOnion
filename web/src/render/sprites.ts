import cannonUrl from "../../assets/world/cannon.svg?url";
import cloneUrl from "../../assets/world/clone.svg?url";
import layersUrl from "../../assets/world/layers.svg?url";
import peelUrl from "../../assets/world/peel.svg?url";
import { wallInk } from "../../assets/world/materials";
import type { ScreenMap } from "../app/camera";
import { palette } from "../app/tokens";
import type { OnionView, PortalView, RunView, WallView } from "../core/types";
import { cacheEntry, drawingContext, makeSurface, randomFor, type DrawingContext } from "./canvas";

function loadArt(url: string) {
  const image = new Image();
  image.src = url;
  return image;
}

export function loadStickers() {
  return { cannon: loadArt(cannonUrl), clone: loadArt(cloneUrl), layers: loadArt(layersUrl), peel: loadArt(peelUrl) };
}

export function drawSticker(ctx: CanvasRenderingContext2D, image: HTMLImageElement, x: number, y: number, w: number, h: number) {
  if (image.naturalWidth) ctx.drawImage(image, x, y, w, h);
}

const themes = [
  ["#593252", "#a25c96", "#dfa9d1"],
  ["#703936", "#b76e61", "#ecc095"],
  ["#3b5543", "#718c65", "#c9d4a4"],
  ["#3f4f65", "#7088a4", "#bbd0db"],
  ["#674523", "#a37432", "#efcb80"],
  ["#643a5e", "#8f729f", "#d7bce4"],
  ["#682b42", "#bb6178", "#edb0b5"],
  ["#295658", "#5f9390", "#b7d4c6"],
] as const;

function onionOutline(ctx: DrawingContext, radius: number, sway: number) {
  ctx.beginPath();
  ctx.moveTo(sway * radius, -radius);
  ctx.bezierCurveTo(.20 * radius, -.62 * radius, .97 * radius, -.38 * radius, .95 * radius, .15 * radius);
  ctx.bezierCurveTo(.99 * radius, .58 * radius, .56 * radius, .90 * radius, .03 * radius, .90 * radius);
  ctx.bezierCurveTo(-.48 * radius, .89 * radius, -.96 * radius, .62 * radius, -.95 * radius, .15 * radius);
  ctx.bezierCurveTo(-.94 * radius, -.39 * radius, -.24 * radius, -.65 * radius, sway * radius, -radius);
  ctx.closePath();
}

function onionSprite(size: number, ratio: number, layers: number, maxLayers: number, identity: number) {
  const side = Math.max(32, Math.round(size * ratio));
  const image = makeSurface(side, side);
  const ctx = drawingContext(image);
  const [ink, skin, inner] = themes[identity % themes.length];
  const badge = Math.floor(identity / themes.length) % 4;
  const innerRadius = .40;
  const denominator = Math.max(1, layers, maxLayers);
  const outline = innerRadius + (1 - innerRadius) * layers / denominator;
  ctx.translate(side / 2, side / 2);
  ctx.scale(side / 2.5, side / 2.5);
  ctx.lineJoin = "round";

  ctx.save();
  ctx.translate(.035, .10);
  onionOutline(ctx, outline + .025, .04);
  ctx.fillStyle = "rgba(47,31,32,.22)";
  ctx.fill();
  ctx.restore();

  for (let ring = layers; ring >= 0; ring--) {
    const radius = innerRadius + (1 - innerRadius) * ring / denominator;
    onionOutline(ctx, radius, ring % 2 ? .06 : -.025);
    ctx.fillStyle = ring === 0 ? "#fbdfd7" : (layers - ring) % 2 ? inner : skin;
    ctx.fill();
    ctx.strokeStyle = ink;
    ctx.lineWidth = ring === layers ? .048 : Math.min(.020, .21 / denominator);
    ctx.stroke();
  }

  ctx.strokeStyle = "rgba(255,246,230,.76)";
  ctx.lineWidth = .032;
  ctx.lineCap = "round";
  ctx.beginPath();
  ctx.moveTo(-outline * .69, -outline * .19);
  ctx.quadraticCurveTo(-outline * .83, .05 * outline, -outline * .73, .27 * outline);
  ctx.stroke();

  // Ocho tintas por cuatro marcas permiten seguir hasta 32 cuerpos activos.
  ctx.strokeStyle = ink;
  ctx.fillStyle = ink;
  ctx.lineWidth = .069;
  ctx.beginPath();
  if (badge === 0) {
    ctx.arc(.02, .06, .036, 0, 2 * Math.PI);
    ctx.fill();
  } else {
    ctx.moveTo(-.055, .065); ctx.lineTo(.075, .065);
    if (badge === 2) { ctx.moveTo(.01, 0); ctx.lineTo(.01, .13); }
    if (badge === 3) { ctx.moveTo(-.055, -.015); ctx.lineTo(.075, -.015); }
    ctx.stroke();
  }
  return image;
}

export function createOnionPainter() {
  const cache = new Map<string, ReturnType<typeof onionSprite>>();
  return {
    clear: () => cache.clear(),
    draw(ctx: CanvasRenderingContext2D, onion: OnionView, identity: number, map: ScreenMap, ratio: number, reduced: boolean) {
      const { x, y } = map.toScreen(onion.pos);
      const radius = map.scale * onion.radius;
      const size = Math.round(Math.max(8, radius * 2.5) / 4) * 4;
      const key = `${onion.layers}/${onion.maxLayers}/${identity}/${size}`;
      const image = cache.get(key) ?? cacheEntry(cache, key, onionSprite(size, ratio, onion.layers, onion.maxLayers, identity), 128);
      const direction = onion.state === "Stuck" ? onion.normal : onion.vel;
      const rotates = onion.state === "Stuck" || (!reduced && onion.state === "Flying");
      const angle = rotates && (direction.x || direction.y)
        ? Math.atan2(-direction.y, direction.x) + Math.PI / 2
        : 0;
      ctx.save();
      ctx.translate(x, y);
      ctx.rotate(angle);
      ctx.drawImage(image, -radius * 1.25, -radius * 1.25, radius * 2.5, radius * 2.5);
      ctx.restore();
    },
  };
}

interface WallArt { outline: Path2D; strokes: Path2D; length: number; seed: number; thickness: number; material: WallView["material"] }

function wallArt(wall: WallView, length: number): WallArt {
  const random = randomFor(wall.styleSeed);
  const outline = new Path2D(), strokes = new Path2D();
  const thickness = wall.halfThickness;
  const points = Math.max(3, Math.min(56, Math.ceil(length / .16)));
  outline.moveTo(-thickness * .45, 0);
  for (let i = 0; i <= points; i++) {
    outline.lineTo(i * length / points, -thickness * (.79 + random() * .26));
  }
  outline.lineTo(length + thickness * .45, 0);
  for (let i = points; i >= 0; i--) {
    outline.lineTo(i * length / points, thickness * (.79 + random() * .26));
  }
  outline.closePath();
  const ink = wallInk[wall.material];
  for (let x = ink.spacing * .58; x < length - ink.slant; x += ink.spacing) {
    const jitter = random() * ink.spacing * .22;
    strokes.moveTo(x + jitter, -thickness * (.40 + random() * .23));
    strokes.lineTo(x + jitter + ink.slant, thickness * (.28 + random() * .3));
  }
  return { outline, strokes, length, seed: wall.styleSeed, thickness, material: wall.material };
}

export function createWallPainter() {
  const cache = new Map<number, WallArt>();
  return (ctx: CanvasRenderingContext2D, wall: WallView, map: ScreenMap, w: number, h: number) => {
    const a = map.toScreen(wall.a), b = map.toScreen(wall.b);
    const padding = wall.halfThickness * map.scale + 5;
    if (Math.max(a.x, b.x) < -padding || Math.min(a.x, b.x) > w + padding ||
        Math.max(a.y, b.y) < -padding || Math.min(a.y, b.y) > h + padding) return;
    const dx = b.x - a.x, dy = b.y - a.y;
    const length = Math.hypot(wall.b.x - wall.a.x, wall.b.y - wall.a.y);
    const saved = cache.get(wall.id);
    const art = saved?.seed === wall.styleSeed && saved.length === length && saved.thickness === wall.halfThickness && saved.material === wall.material
      ? saved : cacheEntry(cache, wall.id, wallArt(wall, length), 256);
    const ink = wallInk[wall.material];
    ctx.save();
    ctx.translate(a.x, a.y);
    ctx.rotate(Math.atan2(dy, dx));
    ctx.scale(map.scale, map.scale);
    ctx.lineJoin = "round";
    ctx.save();
    ctx.translate(.046, .050);
    ctx.fillStyle = "rgba(73,47,28,.19)";
    ctx.fill(art.outline);
    ctx.restore();
    ctx.fillStyle = ink.fill;
    ctx.fill(art.outline);
    ctx.strokeStyle = ink.edge;
    ctx.lineWidth = 1.35 / map.scale;
    ctx.stroke(art.outline);
    ctx.strokeStyle = ink.mark;
    ctx.lineWidth = 1.05 / map.scale;
    ctx.stroke(art.strokes);
    ctx.restore();
  };
}

export function drawPortal(ctx: CanvasRenderingContext2D, portal: PortalView, map: ScreenMap, stickers: ReturnType<typeof loadStickers>) {
  const p = map.toScreen(portal.pos);
  const r = Math.max(14, portal.radius * map.scale);
  const clone = portal.kind === "Clone";
  drawSticker(ctx, clone ? stickers.clone : stickers.layers, p.x - r, p.y - r, r * 2, r * 2);
  ctx.fillStyle = clone ? "#344521" : "#622b5c";
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.font = `700 ${Math.max(9, Math.round(r * .68))}px system-ui, sans-serif`;
  ctx.fillText(`${clone ? "×" : "+"}${portal.amount}`, p.x + r * .255, p.y + r * .015, r * 1.03);
}

export function drawCannon(ctx: CanvasRenderingContext2D, map: ScreenMap, worldWidth: number, image: HTMLImageElement) {
  const p = map.toScreen({ x: worldWidth / 2, y: 0 });
  const width = map.scale * 2.65;
  const height = width * 124 / 152;
  drawSticker(ctx, image, p.x - width / 2, p.y - height, width, height);
  return p.y - height * .77;
}

export function drawAim(ctx: CanvasRenderingContext2D, onion: OnionView, map: ScreenMap, aim: NonNullable<RunView["aim"]>, color: string) {
  const p = map.toScreen(onion.pos);
  const x = aim.dir.x, y = -aim.dir.y;
  const start = map.scale * onion.radius + 6;
  const end = start + Math.min(70, map.scale * 1.6);
  ctx.save();
  ctx.translate(p.x, p.y);
  ctx.rotate(Math.atan2(y, x));
  ctx.lineCap = "round";
  ctx.lineWidth = 3.8;
  ctx.strokeStyle = palette.paper;
  ctx.beginPath(); ctx.moveTo(start, 0); ctx.lineTo(end, 0); ctx.stroke();
  ctx.strokeStyle = color;
  ctx.lineWidth = 1.8;
  ctx.setLineDash([3, 4]);
  ctx.stroke();
  ctx.setLineDash([]);
  ctx.beginPath();
  ctx.moveTo(end - 7, -4); ctx.lineTo(end, 0); ctx.lineTo(end - 7, 4);
  ctx.stroke();
  ctx.restore();
}
