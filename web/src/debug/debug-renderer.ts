// Renderer de DEPURACIÓN (formas simples). Respaldo propio del equipo de lógica para
// que el juego sea jugable sin el arte final. Usar con ?renderer=debug.
import type { CreateRenderer } from "../app/contracts";
import { screenMap } from "../app/camera";
import type { Grade } from "../core/types";

const GRADE_COLOR: Record<Grade, string> = { Perfect: "#6b7a4b", Excellent: "#a3a85a", Good: "#d8c79a", Poor: "#c99a96" };

export const createDebugRenderer: CreateRenderer = (canvas) => {
  const ctx = canvas.getContext("2d")!;
  let w = 0, h = 0, dpr = 1;
  const floaters: { x: number; y: number; text: string; t: number; color: string }[] = [];
  return {
    resize(width, height, ratio) {
      w = width; h = height; dpr = ratio;
      canvas.width = Math.round(w * dpr); canvas.height = Math.round(h * dpr);
    },
    render(snap, events) {
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.fillStyle = "#f7f2e7"; ctx.fillRect(0, 0, w, h);
      const run = snap.run;
      if (!run) return;
      const m = screenMap(run.camera, w, h);
      // líneas de cuaderno
      ctx.strokeStyle = "#e6dccb"; ctx.lineWidth = 1;
      const step = 1;
      for (let y = Math.floor(run.camera.y); y < run.camera.y + run.camera.height + 1; y += step) {
        const s = m.toScreen({ x: 0, y }); ctx.beginPath(); ctx.moveTo(0, s.y); ctx.lineTo(w, s.y); ctx.stroke();
      }
      for (const wall of run.walls) {
        const a = m.toScreen(wall.a), b = m.toScreen(wall.b);
        ctx.strokeStyle = "#6e5f52"; ctx.lineCap = "round"; ctx.lineWidth = Math.max(2, wall.halfThickness * 2 * m.scale);
        ctx.beginPath(); ctx.moveTo(a.x, a.y); ctx.lineTo(b.x, b.y); ctx.stroke();
      }
      for (const p of run.portals) {
        const c = m.toScreen(p.pos);
        ctx.strokeStyle = p.kind === "Clone" ? "#6b7a4b" : "#7a4b78"; ctx.lineWidth = 3;
        ctx.beginPath(); ctx.arc(c.x, c.y, p.radius * m.scale, 0, Math.PI * 2); ctx.stroke();
        ctx.fillStyle = ctx.strokeStyle; ctx.font = "bold 14px system-ui"; ctx.textAlign = "center"; ctx.textBaseline = "middle";
        ctx.fillText(p.kind === "Clone" ? `×${p.amount}` : `+${p.amount}`, c.x, c.y);
      }
      for (const o of run.onions) {
        const c = m.toScreen(o.pos);
        const r = o.radius * m.scale;
        for (let i = o.layers; i >= 0; i--) {
          ctx.fillStyle = i === 0 ? "#e7c6e4" : i % 2 ? "#9b5a97" : "#c48bbf";
          ctx.beginPath(); ctx.arc(c.x, c.y, r * (0.45 + 0.55 * (i / Math.max(1, o.maxLayers))), 0, Math.PI * 2); ctx.fill();
        }
        if (o.state === "Stuck") { ctx.strokeStyle = "#2f2a26"; ctx.lineWidth = 1; ctx.beginPath(); ctx.arc(c.x, c.y, r + 2, 0, Math.PI * 2); ctx.stroke(); }
      }
      if (run.aim && run.aim.valid) {
        for (const o of run.onions) {
          if (o.state !== "Stuck") continue;
          const c = m.toScreen(o.pos);
          ctx.strokeStyle = GRADE_COLOR[run.aim.grade]; ctx.lineWidth = 3; ctx.setLineDash([6, 6]);
          ctx.beginPath(); ctx.moveTo(c.x, c.y); ctx.lineTo(c.x + run.aim.dir.x * 60, c.y - run.aim.dir.y * 60); ctx.stroke(); ctx.setLineDash([]);
        }
      }
      for (const e of events) {
        if (e.type === "Impact") { const s = m.toScreen(e.pos); floaters.push({ x: s.x, y: s.y, text: `+${Math.round(e.points)}`, t: 0, color: GRADE_COLOR[e.grade] }); }
        if (e.type === "LayerLost") { const s = m.toScreen(e.pos); floaters.push({ x: s.x, y: s.y + 16, text: "-capa", t: 0, color: "#a0524c" }); }
      }
      for (let i = floaters.length - 1; i >= 0; i--) {
        const f = floaters[i]; f.t += 1 / 60;
        if (f.t > 1) { floaters.splice(i, 1); continue; }
        ctx.globalAlpha = 1 - f.t; ctx.fillStyle = f.color; ctx.font = "bold 16px system-ui"; ctx.fillText(f.text, f.x, f.y - f.t * 40); ctx.globalAlpha = 1;
      }
    },
  };
};
