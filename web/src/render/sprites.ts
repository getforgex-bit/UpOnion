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
  ctx.bezierCurveTo(.11 * radius, -.80 * radius, .39 * radius, -.71 * radius, .58 * radius, -.52 * radius);
  ctx.bezierCurveTo(.81 * radius, -.33 * radius, .99 * radius, -.30 * radius, .97 * radius, .17 * radius);
  ctx.bezierCurveTo(.96 * radius, .57 * radius, .65 * radius, .86 * radius, .23 * radius, .87 * radius);
  ctx.bezierCurveTo(-.08 * radius, .94 * radius, -.49 * radius, .85 * radius, -.72 * radius, .66 * radius);
  ctx.bezierCurveTo(-.99 * radius, .44 * radius, -1.06 * radius, .08 * radius, -.86 * radius, -.24 * radius);
  ctx.bezierCurveTo(-.75 * radius, -.45 * radius, -.56 * radius, -.53 * radius, -.36 * radius, -.66 * radius);
  ctx.bezierCurveTo(-.20 * radius, -.75 * radius, (sway - .04) * radius, -.87 * radius, sway * radius, -radius);
  ctx.closePath();
}

function sketchRing(ctx: DrawingContext, radius: number, wobble: number, ink: string, fill: string, line: number, random: () => number) {
  onionOutline(ctx, radius, wobble);
  const wash = ctx.createLinearGradient(-.72 * radius, -.68 * radius, .80 * radius, .81 * radius);
  wash.addColorStop(0, "#ffe8ce");
  wash.addColorStop(.42, fill);
  wash.addColorStop(1, fill);
  ctx.fillStyle = wash;
  ctx.fill();
  ctx.strokeStyle = ink;
  ctx.lineWidth = line;
  ctx.stroke();

  // Presión desigual del lápiz y rayado corto, recortado a esta capa.
  ctx.save();
  ctx.clip();
  ctx.globalAlpha = .32;
  ctx.lineWidth = .012;
  ctx.beginPath();
  for (let i = 0; i < Math.ceil(radius * 24); i++) {
    const t = random() * 2 * Math.PI;
    const x = Math.cos(t) * radius * (.78 + .14 * random());
    const y = Math.sin(t) * radius * (.72 + .16 * random());
    ctx.moveTo(x, y);
    ctx.lineTo(x + .04 + .07 * random(), y - .03 - .07 * random());
  }
  ctx.stroke();
  ctx.restore();
}

function onionSprite(size: number, ratio: number, layers: number, maxLayers: number, identity: number) {
  const side = Math.max(48, Math.round(size * ratio));
  const body = makeSurface(side, side);
  const ctx = drawingContext(body);
  const [ink, skin, inner] = themes[identity % themes.length];
  const innerRadius = .52;
  const denominator = Math.max(1, layers, maxLayers);
  const outline = innerRadius + (1 - innerRadius) * layers / denominator;
  // Variar el trazo por identidad, sin cambiarlo al perder una capa.
  ctx.translate(side / 2, side / 2);
  ctx.scale(side / 2.5, side / 2.5);
  ctx.lineJoin = "round";
  ctx.lineCap = "round";

  ctx.save();
  ctx.translate(.037, .071);
  onionOutline(ctx, outline, .10);
  ctx.fillStyle = "rgba(69,42,39,.19)";
  ctx.fill();
  ctx.restore();

  for (let ring = layers; ring >= 0; ring--) {
    const radius = innerRadius + (1 - innerRadius) * ring / denominator;
    const random = randomFor(1483 + ring * 79 + identity * 307);
    const sway = .09 + (random() - .5) * .126;
    sketchRing(ctx, radius, sway, ink, ring === 0 ? "#f9ddcc" : ring % 2 ? inner : skin,
      ring === layers ? .056 : Math.min(.025, .25 / denominator), random);
  }

  ctx.strokeStyle = "rgba(255,246,224,.76)";
  ctx.lineWidth = .028;
  ctx.beginPath();
  ctx.moveTo(-outline * .58, -outline * .35);
  ctx.bezierCurveTo(-outline * .79, -outline * .18, -outline * .88, .02 * outline, -outline * .86, .15 * outline);
  ctx.stroke();

  // Pelusa de la raíz y una marca de tinta por cada familia de color.
  const badge = Math.floor(identity / themes.length) % 4;
  ctx.strokeStyle = ink;
  ctx.lineWidth = .029;
  ctx.beginPath();
  ctx.moveTo(-outline * .12, outline * .85);
  ctx.quadraticCurveTo(-outline * .19, outline * .99, -outline * .30, outline * 1.01);
  ctx.moveTo(outline * .02, outline * .87);
  ctx.quadraticCurveTo(outline * .04, outline * 1.01, -outline * .016, outline * 1.07);
  ctx.moveTo(outline * .18, outline * .86);
  ctx.quadraticCurveTo(outline * .21, outline * .96, outline * .29, outline);
  for (let mark = 0; mark <= badge; mark++) {
    const x = outline * (.26 + mark * .078);
    const y = outline * (.50 + mark * .012);
    ctx.moveTo(x, y);
    ctx.lineTo(x + outline * .036, y - outline * .071);
  }
  ctx.stroke();
  return body;
}

function onionFace() {
  const side = 96;
  const face = makeSurface(side, side);
  const ctx = drawingContext(face);
  ctx.translate(side / 2, side / 2);
  ctx.scale(side / 2.5, side / 2.5);
  ctx.lineCap = "round";
  ctx.lineJoin = "round";
  ctx.strokeStyle = "#412830";
  for (const [x, y, tilt] of [[-.145, -.024, -.15], [.146, -.041, .09]]) {
    ctx.beginPath();
    ctx.ellipse(x, y, .124, .159, tilt, 0, Math.PI * 2);
    ctx.fillStyle = "#fff6df";
    ctx.fill();
    ctx.lineWidth = .032;
    ctx.stroke();
    ctx.beginPath();
    ctx.ellipse(x + .015, y + .010, .080, .107, tilt, 0, Math.PI * 2);
    ctx.fillStyle = "#3b272d";
    ctx.fill();
    ctx.beginPath();
    ctx.ellipse(x - .012, y - .031, .024, .030, tilt, 0, Math.PI * 2);
    ctx.fillStyle = "#fff7e7";
    ctx.fill();
  }
  ctx.fillStyle = "rgba(182,85,99,.27)";
  ctx.beginPath();
  ctx.ellipse(-.235, .130, .049, .022, .1, 0, Math.PI * 2);
  ctx.ellipse(.220, .112, .050, .022, -.1, 0, Math.PI * 2);
  ctx.fill();
  ctx.strokeStyle = "#8e494e";
  ctx.lineWidth = .033;
  ctx.beginPath();
  ctx.moveTo(-.063, .182);
  ctx.quadraticCurveTo(.007, .247, .082, .164);
  ctx.stroke();
  return face;
}

function onionPose(onion: OnionView, map: ScreenMap) {
  const position = map.toScreen(onion.pos);
  const bodyRadius = Math.min(36, Math.max(23, map.scale * onion.radius * 1.55));
  const collisionRadius = map.scale * onion.radius;
  const layerFraction = onion.layers / Math.max(1, onion.layers, onion.maxLayers);
  const silhouetteRadius = bodyRadius * (.52 + .48 * layerFraction);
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
  const face = onionFace();
  return {
    clear: () => cache.clear(),
    draw(ctx: CanvasRenderingContext2D, onion: OnionView, identity: number, map: ScreenMap, ratio: number, reduced: boolean) {
      const { x, y, bodyRadius } = onionPose(onion, map);
      const size = Math.round(bodyRadius * 2.5 / 4) * 4;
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
      const half = bodyRadius * 1.25;
      ctx.drawImage(image, -half, -half, half * 2, half * 2);
      ctx.restore();
      // La cara se mantiene derecha cuando el bulbo gira con la pared o el vuelo.
      ctx.drawImage(face, x - half, y - half, half * 2, half * 2);
    },
  };
}

interface WallArt { outline: Path2D; strokes: Path2D; length: number; seed: number; thickness: number; material: WallView["material"] }

function wallArt(wall: WallView, length: number): WallArt {
  const random = randomFor(wall.styleSeed);
  const outline = new Path2D(), strokes = new Path2D();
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
    const end = x + jitter + ink.slant;
    strokes.quadraticCurveTo((x + jitter + end) / 2 + .03, thickness * .03, end, thickness * (.28 + random() * .3));
    strokes.moveTo(end + .04, thickness * .44);
    strokes.lineTo(end + .01, thickness * .14);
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
