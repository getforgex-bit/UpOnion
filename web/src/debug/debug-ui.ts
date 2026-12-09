// UI de DEPURACIÓN: funcional y fea a propósito. La UI final es de Codex (src/ui).
import type { CreateUI } from "../app/contracts";
import type { Snapshot, UpgradeId } from "../core/types";

type Screen = "ascent" | "gym" | "onions" | "shop" | "settings";
const fmt = (n: number) => (n >= 1e6 ? n.toExponential(2) : n >= 100 ? Math.floor(n).toString() : n.toFixed(1));
const UPG: Record<UpgradeId, string> = { Power: "Potencia", Reach: "Alcance", StartImpulse: "Impulso inicial", Resistance: "Resistencia" };

export const createDebugUI: CreateUI = ({ core, root, setWorldVisible }) => {
  let screen: Screen = "ascent";
  root.innerHTML = `
    <div class="dbg-top"><span data-k="pts"></span><span data-k="lp"></span><span data-k="mult"></span></div>
    <div class="dbg-run"><span data-k="run"></span></div>
    <div class="dbg-bar"><div class="z g"></div><div class="z e"></div><div class="z p"></div><div class="ind"></div></div>
    <div class="dbg-panel" data-k="panel"></div>
    <nav class="dbg-nav">${(["ascent", "gym", "onions", "shop", "settings"] as Screen[]).map((s) => `<button data-nav="${s}">${s}</button>`).join("")}</nav>`;
  const q = (k: string) => root.querySelector<HTMLElement>(`[data-k="${k}"]`)!;
  const bar = root.querySelector<HTMLElement>(".dbg-bar")!;
  const ind = root.querySelector<HTMLElement>(".ind")!;
  root.querySelectorAll<HTMLButtonElement>("[data-nav]").forEach((b) =>
    b.addEventListener("click", () => { screen = b.dataset.nav as Screen; setWorldVisible(screen === "ascent"); }));
  const panel = q("panel");
  panel.addEventListener("click", (ev) => {
    const a = (ev.target as HTMLElement).closest<HTMLElement>("[data-act]")?.dataset.act;
    if (!a) return;
    if (a === "start") core.startRun();
    else if (a === "end") core.endRun();
    else if (a === "layer") core.buyLayer();
    else if (a === "orebirth") core.onionRebirth();
    else if (a === "lvl") core.jumpLevelUp();
    else if (a === "jrebirth") core.jumpRebirth();
    else if (a.startsWith("up:")) core.buyUpgrade(a.slice(3) as UpgradeId);
    else if (a.startsWith("c:")) core.jumpTapCircle(Number(a.slice(2)));
    else if (a === "reset" && confirm("¿Borrar todo el progreso?")) core.resetProgress();
  });
  let lastHtml = "";
  const btn = (act: string, label: string, on = true) => `<button data-act="${act}" ${on ? "" : "disabled"}>${label}</button>`;
  function panelHtml(s: Snapshot): string {
    switch (screen) {
      case "ascent":
        if (!s.run) return btn("start", "▶ Ascender");
        if (s.run.status === "GameOver") return `<b>Fin</b> ${fmt(s.run.score)} pts · ${s.run.maxHeight.toFixed(0)} m ${btn("start", "Otra vez")} ${btn("end", "Salir")}`;
        return btn("end", "Abandonar");
      case "gym": {
        const j = s.jump;
        return `<b>Máquina de saltos</b> nivel ${j.level}/${j.levelCap} · XP ${fmt(j.xp)}/${fmt(j.xpToNext)} · ×${j.multiplier.toFixed(2)} (N=${j.exponent})
          ${btn("lvl", `Mejorar (${j.levelsReady})`, j.canLevelUp)} ${btn("jrebirth", "Renacer", j.canRebirth)}
          <div>${j.circles.map((c) => btn(`c:${c.id}`, `${c.kind === "Golden" ? "★" : "●"} ${(c.scale * 100).toFixed(0)}%`)).join(" ")}</div>
          <b>Cañón</b> +${s.cannon.pointsPerShot}/${s.cannon.intervalS}s`;
      }
      case "onions": {
        const o = s.onion;
        return `<b>Cebollas</b> capas ${o.maxLayers}/${o.layerCap} · etapa ${o.stage} · reservas ${o.reserves}
          ${btn("layer", `+1 capa (${o.nextLayerCost === null ? "máx" : fmt(o.nextLayerCost)})`, o.canBuyLayer)} ${btn("orebirth", "Renacer", o.canRebirth)}`;
      }
      case "shop":
        return s.shop.map((i) => `${UPG[i.id]} nv ${i.level}/${i.maxLevel} (${i.effect.toFixed(2)}) ${btn(`up:${i.id}`, i.cost === null ? "máx" : fmt(i.cost), i.affordable)}`).join("<br>");
      case "settings":
        return `Mejor altura ${s.stats.bestHeight.toFixed(0)} m · partidas ${s.stats.runs} ${btn("reset", "Borrar progreso")}`;
    }
  }
  return {
    update(s) {
      q("pts").textContent = `Ascenso ${fmt(s.wallet.ascentPoints)}`;
      q("lp").textContent = `Lanzamiento ${fmt(s.wallet.launchPoints)}`;
      q("mult").textContent = `×${s.jump.multiplier.toFixed(2)}`;
      const r = s.run;
      q("run").textContent = r && screen === "ascent"
        ? `${r.height.toFixed(1)} m · activas ${r.activeCount} · reservas ${r.reserves} · ${r.material.current} · ${fmt(r.score)} pts`
        : "";
      bar.style.display = r && screen === "ascent" ? "" : "none";
      ind.style.left = `${s.timing.phase * 100}%`;
      ind.style.background = s.timing.locked ? "#7a4b78" : "#2f2a26";
      (bar.querySelector(".p") as HTMLElement).style.cssText = `left:${(0.5 - s.timing.perfect) * 100}%;width:${s.timing.perfect * 200}%`;
      (bar.querySelector(".e") as HTMLElement).style.cssText = `left:${(0.5 - s.timing.excellent) * 100}%;width:${s.timing.excellent * 200}%`;
      (bar.querySelector(".g") as HTMLElement).style.cssText = `left:${(0.5 - s.timing.good) * 100}%;width:${s.timing.good * 200}%`;
      const html = panelHtml(s);
      if (html !== lastHtml) { panel.innerHTML = html; lastHtml = html; }
    },
  };
};
