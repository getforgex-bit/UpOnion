export type DrawingContext = CanvasRenderingContext2D | OffscreenCanvasRenderingContext2D;
type DrawingSurface = OffscreenCanvas | HTMLCanvasElement;

export function makeSurface(width: number, height: number): DrawingSurface {
  if (typeof OffscreenCanvas !== "undefined") return new OffscreenCanvas(width, height);
  const surface = document.createElement("canvas");
  surface.width = width;
  surface.height = height;
  return surface;
}

export function drawingContext(surface: DrawingSurface): DrawingContext {
  return surface.getContext("2d")!;
}

export function randomFor(seed: number) {
  let state = seed >>> 0;
  return () => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return state / 4294967296;
  };
}

export function cacheEntry<Key, Value>(cache: Map<Key, Value>, key: Key, value: Value, limit: number): Value {
  if (cache.size >= limit) {
    const oldest = cache.keys().next();
    if (!oldest.done) cache.delete(oldest.value);
  }
  cache.set(key, value);
  return value;
}
