// Conversión mundo ↔ pantalla compartida por todos los renderers.
// Mundo: y hacia arriba, metros. Pantalla: px CSS, y hacia abajo.
import type { CameraView, Vec2 } from "../core/types";

export interface ScreenMap {
  /** px CSS por metro. */
  scale: number;
  toScreen(p: Vec2): { x: number; y: number };
  toWorld(x: number, y: number): Vec2;
}

export function screenMap(cam: CameraView, widthPx: number, heightPx: number): ScreenMap {
  const scale = widthPx / cam.width;
  return {
    scale,
    toScreen: (p) => ({ x: (p.x - cam.x) * scale, y: heightPx - (p.y - cam.y) * scale }),
    toWorld: (x, y) => ({ x: cam.x + x / scale, y: cam.y + (heightPx - y) / scale }),
  };
}
