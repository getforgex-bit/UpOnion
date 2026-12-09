// Arranque y bucle de juego (equipo de lógica). Conecta core ↔ renderer ↔ UI ↔ fx.
// Parámetros de URL: ?core=mock|wasm · ?renderer=debug · ?ui=debug · ?scene=… (solo mock)
import "./app/tokens.css";
import "./style.css";
import { coreFallbackReason, createCore, type CoreKind } from "./core";
import type { CreateRenderer, CreateUI } from "./app/contracts";
import { createRenderer as createArtRenderer } from "./render";
import { createUI as createFinalUI } from "./ui";
import { createDebugRenderer } from "./debug/debug-renderer";
import { createDebugUI } from "./debug/debug-ui";
import { createFx } from "./fx";
import { registerServiceWorker } from "./app/pwa";

const SAVE_KEY = "cebolla.save.v1";
const AUTOSAVE_MS = 5000;

/** localStorage puede no existir o lanzar (iframes aislados, modo privado): se juega sin guardado. */
function readSave(): string | null {
  try { return localStorage.getItem(SAVE_KEY); } catch (e) { console.warn("[save]", e); return null; }
}

/** Aviso visible y discreto en la parte inferior (no captura toques). */
function showNotice(text: string) {
  const el = document.createElement("div");
  el.setAttribute("role", "status");
  el.textContent = text;
  el.style.cssText =
    "position:fixed;left:8px;right:8px;bottom:calc(8px + env(safe-area-inset-bottom));z-index:9999;" +
    "padding:8px 12px;border-radius:10px;background:#2b1d33;color:#fff;font:13px/1.35 system-ui,sans-serif;" +
    "pointer-events:none;opacity:.92";
  document.body.appendChild(el);
}

async function main() {
  const params = new URLSearchParams(location.search);
  const kind = (params.get("core") as CoreKind) ?? "wasm";
  const pickRenderer: CreateRenderer = params.get("renderer") === "debug" ? createDebugRenderer : createArtRenderer;
  const pickUI: CreateUI = params.get("ui") === "debug" ? createDebugUI : createFinalUI;

  const core = await createCore(kind, {
    save: readSave(),
    nowMs: Date.now(),
    seed: (Math.random() * 2 ** 31) >>> 0,
  });
  if (kind === "wasm" && coreFallbackReason) {
    showNotice(`Modo demostración: el motor del juego no pudo cargar (${coreFallbackReason.slice(0, 120)}).`);
  }
  const saveNow = () => {
    try { localStorage.setItem(SAVE_KEY, core.saveJson(Date.now())); } catch (e) { console.warn("[save]", e); }
  };

  const canvas = document.getElementById("world") as HTMLCanvasElement;
  const uiRoot = document.getElementById("ui") as HTMLElement;
  const renderer = pickRenderer(canvas);
  const ui = pickUI({ core, root: uiRoot, saveNow, setWorldVisible: (v) => { canvas.style.visibility = v ? "visible" : "hidden"; } });
  const fx = createFx();

  const resize = () => {
    const r = canvas.getBoundingClientRect();
    renderer.resize(r.width, r.height, Math.min(window.devicePixelRatio || 1, 3));
    core.setViewport(r.width, r.height);
  };
  new ResizeObserver(resize).observe(canvas);
  resize();

  // Entrada: un dedo. La precisión se captura en pointerdown (GDD §02).
  let activePointer: number | null = null;
  const local = (e: PointerEvent) => { const r = canvas.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top] as const; };
  canvas.addEventListener("pointerdown", (e) => {
    if (activePointer !== null) return;
    activePointer = e.pointerId;
    canvas.setPointerCapture(e.pointerId);
    core.pointerDown(...local(e));
  });
  canvas.addEventListener("pointermove", (e) => { if (e.pointerId === activePointer) core.pointerMove(...local(e)); });
  canvas.addEventListener("pointerup", (e) => { if (e.pointerId === activePointer) { core.pointerUp(...local(e)); activePointer = null; } });
  canvas.addEventListener("pointercancel", (e) => { if (e.pointerId === activePointer) { core.pointerCancel(); activePointer = null; } });

  let last = performance.now();
  let lastSave = last;
  const frame = (now: number) => {
    const dt = Math.min(now - last, 100);
    last = now;
    core.tick(dt);
    const events = core.drainEvents();
    const snap = core.snapshot();
    renderer.render(snap, events, dt);
    ui.update(snap, events);
    fx.handle(events, snap);
    if (now - lastSave > AUTOSAVE_MS) { lastSave = now; saveNow(); }
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
  document.addEventListener("visibilitychange", () => { if (document.visibilityState === "hidden") saveNow(); });
  window.addEventListener("pagehide", saveNow);
  // Ganchos para pruebas automatizadas (Playwright).
  (window as unknown as { __cebolla: unknown }).__cebolla = { core, kind };
}

registerServiceWorker();
main().catch((err) => {
  console.error("[main]", err);
  showNotice(`No se pudo iniciar el juego: ${err instanceof Error ? err.message : String(err)}`);
});
