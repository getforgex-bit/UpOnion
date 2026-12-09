import cannonUrl from "../../assets/world/cannon.svg?url";
import cloneUrl from "../../assets/world/clone.svg?url";
import layersUrl from "../../assets/world/layers.svg?url";
import peelUrl from "../../assets/world/peel.svg?url";
import { wallInk } from "../../assets/world/materials";
import { onionArtSide, onionCenter, onionOutlineScale, paintOnionBody, paintOnionFace, portraitPalette } from "../../assets/world/onion-art";
import type { ScreenMap } from "../app/camera";
import { palette } from "../app/tokens";
import type { OnionView, PortalView, RunView, WallView } from "../core/types";
import { cacheEntry, drawingContext, makeSurface, randomFor } from "./canvas";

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
  portraitPalette,
  ["#703936", "#b76e61", "#ecc095"],
  ["#3b5543", "#718c65", "#c9d4a4"],
  ["#3f4f65", "#7088a4", "#bbd0db"],
  ["#674523", "#a37432", "#efcb80"],
  ["#643a5e", "#8f729f", "#d7bce4"],
  ["#682b42", "#bb6178", "#edb0b5"],
  ["#295658", "#5f9390", "#b7d4c6"],
] as const;

function onionSprite(size: number, body?: { layers: number; maxLayers: number; identity: number }) {
  const sprite = makeSurface(size, size);
  const ctx = drawingContext(sprite);
  const scale = size / onionArtSide;
  ctx.translate(size / 2, size / 2);
  ctx.scale(scale, scale);
  ctx.translate(-onionCenter.x, -onionCenter.y);
  if (body) {
    const { layers, maxLayers, identity } = body;
    paintOnionBody(ctx, layers, maxLayers, themes[identity % themes.length], identity);
  } else {
    paintOnionFace(ctx);
  }
  return sprite;
}

function onionPose(onion: OnionView, map: ScreenMap) {
  const position = map.toScreen(onion.pos);
  const bodyRadius = Math.min(36, Math.max(23, map.scale * onion.radius * 1.55));
  const collisionRadius = map.scale * onion.radius;
  const silhouetteRadius = bodyRadius * onionOutlineScale(onion.layers, onion.maxLayers);
  const lift = onion.state === "Stuck" ? Math.max(0, silhouetteRadius - collisionRadius) : 0;
  return {
    x: position.x + onion.normal.x * lift,
    y: position.y - onion.normal.y * lift,
    bodyRadius,
    silhouetteRadius,
  };
}

export function createOnionPainter() {
  const cache = new Map<string, ReturnType<typeof onionSprite>>();
  const face = onionSprite(160);
  return {
    clear: () => cache.clear(),
    draw(ctx: CanvasRenderingContext2D, onion: OnionView, identity: number, map: ScreenMap, ratio: number, reduced: boolean) {
      const { x, y, bodyRadius } = onionPose(onion, map);
      const size = Math.round(bodyRadius * 2.5 / 4) * 4;
      const key = `${onion.layers}/${onion.maxLayers}/${identity}/${size}`;
      const image = cache.get(key) ?? cacheEntry(cache, key, onionSprite(Math.max(80, Math.round(size * ratio)), { layers: onion.layers, maxLayers: onion.maxLayers, identity }), 128);
      const direction = onion.state === "Stuck" ? onion.normal : onion.vel;
      const rotates = onion.state === "Stuck" || (!reduced && onion.state === "Flying");
      const angle = rotates && (direction.x || direction.y)
        ? Math.atan2(-direction.y, direction.x) + Math.PI / 2
        : 0;
      ctx.save();
      ctx.translate(x, y);
      ctx.rotate(angle);
      if (!reduced && onion.state === "Flying") {
        const trail = Math.min(19, Math.hypot(direction.x, direction.y) * map.scale * .023);
        const tail = bodyRadius * onionOutlineScale(onion.layers, onion.maxLayers) * .72;
        if (trail > 4) {
          ctx.lineWidth = 1.1;
          ctx.lineCap = "round";
          ctx.globalAlpha = .27;
          ctx.strokeStyle = themes[identity % themes.length][0];
          ctx.beginPath();
          ctx.moveTo(-bodyRadius * .25, tail);
          ctx.quadraticCurveTo(-bodyRadius * .27, tail + trail * .54, -bodyRadius * .35, tail + trail);
          ctx.moveTo(bodyRadius * .14, tail + 1);
          ctx.quadraticCurveTo(bodyRadius * .17, tail + trail * .42, bodyRadius * .25, tail + trail * .72);
          ctx.stroke();
          ctx.globalAlpha = 1;
        }
      }
      const half = bodyRadius * (onionArtSide / 160);
      ctx.drawImage(image, -half, -half, half * 2, half * 2);
      ctx.restore();
      // La cara se mantiene derecha cuando el bulbo gira con la pared o el vuelo.
      ctx.drawImage(face, x - half, y - half, half * 2, half * 2);
    },
  };
}

interface WallArt {
  outline: Path2D;
  strokes: Path2D;
  grain: Path2D;
  length: number;
  seed: number;
  thickness: number;
  material: WallView["material"];
}

function wallArt(wall: WallView, length: number): WallArt {
  const random = randomFor(wall.styleSeed);
  const outline = new Path2D(), strokes = new Path2D(), grain = new Path2D();
  const thickness = wall.halfThickness;
  const points = Math.max(4, Math.min(70, Math.ceil(length / .10)));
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
    const end = Math.min(length - .015, x + jitter + ink.slant);
    strokes.quadraticCurveTo((x + jitter + end) / 2 + .03, thickness * .03, end, thickness * (.28 + random() * .3));
    strokes.moveTo(Math.min(length, end + .04), thickness * .44);
    strokes.lineTo(end + .01, thickness * .14);
  }
  for (let x = .035; x < length - .04; x += .029 + random() * .052) {
    const y = thickness * (.34 + random() * .36);
    grain.moveTo(x, y);
    grain.lineTo(Math.min(length - .018, x + .024 + random() * .13), y - thickness * (.22 + random() * .71));
    if (random() > .55) {
      grain.moveTo(x, -thickness * (.49 + .20 * random()));
      grain.lineTo(Math.min(length - .018, x + .044 + random() * .11), -thickness * (.31 + .25 * random()));
    }
  }
  return { outline, strokes, grain, length, seed: wall.styleSeed, thickness, material: wall.material };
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
    ctx.strokeStyle = ink.edge;
    ctx.globalAlpha = .70;
    ctx.lineWidth = .83 / map.scale;
    ctx.stroke(art.grain);
    ctx.strokeStyle = ink.mark;
    ctx.globalAlpha = .76;
    ctx.lineWidth = .9 / map.scale;
    ctx.stroke(art.strokes);
    ctx.restore();
  };
}

export function drawPortal(ctx: CanvasRenderingContext2D, portal: PortalView, map: ScreenMap, stickers: ReturnType<typeof loadStickers>) {
  const p = map.toScreen(portal.pos);
  const r = Math.min(38, Math.max(26, portal.radius * map.scale * 1.48));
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
  const width = Math.min(202, Math.max(114, map.scale * 3.23));
  const height = width * 124 / 152;
  drawSticker(ctx, image, p.x - width / 2, p.y - height, width, height);
  return p.y - height * .77;
}

export function drawAim(ctx: CanvasRenderingContext2D, onion: OnionView, map: ScreenMap, aim: NonNullable<RunView["aim"]>, color: string) {
  const pose = onionPose(onion, map);
  const x = aim.dir.x, y = -aim.dir.y;
  const start = pose.silhouetteRadius + 6;
  const end = start + Math.min(70, map.scale * 1.6);
  ctx.save();
  ctx.translate(pose.x, pose.y);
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
