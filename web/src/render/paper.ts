import { paperTile, type Paper } from "../../assets/world/materials";
import type { MaterialView } from "../core/types";
import { randomFor } from "./canvas";

const modulo = (value: number, period: number) => (value % period + period) % period;

function edgeOffsets(seed: number) {
  const random = randomFor(18348 + seed);
  return Array.from({ length: 34 }, (_unused, i) => 9 * Math.sin(i * .33) + 3 * Math.sin(i * 1.9) + (random() - .5) * 6);
}

export function createPaperPainter(ctx: CanvasRenderingContext2D) {
  const textures = new Map<Paper, OffscreenCanvas | HTMLCanvasElement | ImageBitmap>();
  let ratio = 1, w = 0, h = 0;
  let margin = new Path2D();
  let band = -1;
  let offsets = edgeOffsets(0);

  function fill(paper: Paper, scrollX: number, scrollY: number) {
    let tile = textures.get(paper);
    if (!tile) {
      const surface = paperTile(paper, ratio);
      tile = "transferToImageBitmap" in surface ? surface.transferToImageBitmap() : surface;
      if (textures.size === 4) {
        const oldest = textures.entries().next();
        if (!oldest.done) {
          const [material, texture] = oldest.value;
          if ("close" in texture) texture.close();
          textures.delete(material);
        }
      }
      textures.set(paper, tile);
    }
    const size = tile.width;
    const x = -modulo(-Math.round(scrollX * ratio), size);
    const y = -modulo(-Math.round(scrollY * ratio), size);
    // Copiar texturas alineadas al píxel evita remuestrear la hoja con cada movimiento de cámara.
    ctx.save();
    ctx.resetTransform();
    for (let top = y; top < ctx.canvas.height; top += size) {
      for (let left = x; left < ctx.canvas.width; left += size) ctx.drawImage(tile, left, top);
    }
    ctx.restore();
  }

  function drawEdge(y: number) {
    ctx.beginPath();
    for (let i = 0; i < offsets.length; i++) {
      const x = i * w / (offsets.length - 1);
      const point = y + offsets[i];
      if (i) ctx.lineTo(x, point);
      else ctx.moveTo(x, point);
    }
  }

  return {
    resize(width: number, height: number, dpr: number) {
      if (dpr !== ratio) {
        for (const texture of textures.values()) {
          if ("close" in texture) texture.close();
        }
        textures.clear();
      }
      w = width;
      h = height;
      ratio = dpr;
      margin = new Path2D();
      for (const x of [12, w - 12]) {
        margin.moveTo(x, 0);
        margin.lineTo(x, h);
        for (let y = 24; y < h; y += 28) {
          const direction = x < w / 2 ? 1 : -1;
          margin.moveTo(x, y + .5);
          margin.lineTo(x + direction * (y % 3 ? 4 : 7), y);
        }
      }
    },
    draw(material: MaterialView | undefined, scrollX: number, scrollY: number, changed: number) {
      if (!material) {
        fill("Neutral", 0, 0);
        return;
      }
      const { current, next, progress } = material;
      const preview = Math.max(0, Math.min(1, (progress - .60) / .40));
      fill(current, scrollX, scrollY);
      if (band !== material.band) {
        band = material.band;
        offsets = edgeOffsets(band);
      }
      if (current !== next && preview > 0) {
        const y = preview * (h + 36) - 18;
        ctx.save();
        drawEdge(y);
        ctx.lineTo(w, 0);
        ctx.lineTo(0, 0);
        ctx.closePath();
        ctx.clip();
        fill(next, scrollX, scrollY);
        ctx.restore();
        drawEdge(y);
        ctx.lineWidth = 6;
        ctx.strokeStyle = "rgba(85,52,33,.10)";
        ctx.stroke();
        ctx.lineWidth = 2.5;
        ctx.strokeStyle = "rgba(255,248,225,.81)";
        ctx.stroke();
      } else if (changed > 0) {
        drawEdge(h - 18);
        ctx.lineWidth = 2;
        ctx.strokeStyle = `rgba(255,248,225,${changed * .7})`;
        ctx.stroke();
      }
      ctx.lineWidth = 1;
      ctx.strokeStyle = "rgba(103,72,53,.22)";
      ctx.stroke(margin);
    },
  };
}
