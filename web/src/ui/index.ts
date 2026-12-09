import type { CreateUI } from "../app/contracts";
import type { GameEvent, Grade, MaterialId, Snapshot, TimingView, UpgradeId } from "../core/types";
import { screens, uiMarkup, upgrades } from "./markup";
import "./notebook.css";

type Screen = keyof typeof screens;

const materials: Record<MaterialId, string> = {
  ToiletPaper: "Papel higiénico",
  WhitePaper: "Papel blanco",
  RuledPaper: "Papel rayado",
  DoubleRuled: "Doble raya",
  GridPaper: "Cuadriculado",
  GraphPaper: "Milimetrado",
  Kraft: "Papel kraft",
  Corrugated: "Cartón corrugado",
  Cardstock: "Cartulina",
  Watercolor: "Papel de acuarela",
  Cork: "Corcho",
  Canvas: "Lienzo",
  Wood: "Madera",
};

const grades: Record<Grade, string> = {
  Perfect: "Perfecto",
  Excellent: "Excelente",
  Good: "Bueno",
  Poor: "Deficiente",
};

const number = new Intl.NumberFormat("es-ES", { maximumFractionDigits: 1 });
const exact = new Intl.NumberFormat("es-ES", { maximumFractionDigits: 2 });
const compact = new Intl.NumberFormat("es-ES", { notation: "compact", maximumFractionDigits: 1 });
const percent = new Intl.NumberFormat("es-ES", { style: "percent", maximumFractionDigits: 1 });
const amount = (value: number) => value >= 1e6 ? compact.format(value) : number.format(value);
const multiplier = (value: number) => `×${value >= 1e6 ? compact.format(value) : exact.format(value)}`;
const meters = (value: number) => `${amount(value)} m`;

function setText(element: Element, value: string) {
  if (element.textContent !== value) element.textContent = value;
}

function setAttr(element: Element, name: string, value: string) {
  if (element.getAttribute(name) !== value) element.setAttribute(name, value);
}

function setVisible(element: HTMLElement, visible: boolean) {
  if (element.hidden === visible) element.hidden = !visible;
}

function setEnabled(button: HTMLButtonElement, enabled: boolean) {
  if (button.disabled === enabled) button.disabled = !enabled;
}

function setStyle(element: HTMLElement, name: string, value: string) {
  if (element.style.getPropertyValue(name) !== value) element.style.setProperty(name, value);
}

function setMeter(element: HTMLElement, value: number, max: number) {
  const measured = Math.max(0, Math.min(value, max));
  setAttr(element, "aria-valuemax", String(max));
  setAttr(element, "aria-valuenow", String(measured));
  setStyle(element, "--fill", `${max > 0 ? 100 * measured / max : 0}%`);
}

function formatEffect(id: UpgradeId, value: number) {
  if (id === "StartImpulse") return meters(value);
  if (id === "Resistance") return percent.format(value);
  return multiplier(value);
}

export const createUI: CreateUI = ({ core, root, saveNow, setWorldVisible }) => {
  root.innerHTML = uiMarkup;
  const ui = root.querySelector<HTMLElement>(".notebook")!;
  const collect = <T extends HTMLElement>(key: string) => new Map(
    [...ui.querySelectorAll<T>(`[data-${key}]`)].map(element => [element.getAttribute(`data-${key}`)!, element]),
  );
  const values = collect("value");
  const views = collect("view");
  const pages = collect("screen");
  const nav = collect<HTMLButtonElement>("go");
  const controls = collect<HTMLButtonElement>("action");
  const upgradeCards = collect("upgrade");
  const zones = collect("zone");
  const circleButtons = new Map<number, HTMLButtonElement>();
  const dialog = ui.querySelector<HTMLDialogElement>("dialog")!;
  const dialogTitle = dialog.querySelector("h2")!;
  const dialogDescription = dialog.querySelector("p")!;
  const toast = views.get("toast")!;

  let screen: Screen = "ascent";
  let worldVisible: boolean | undefined;
  let shownPhase: number | undefined;
  let lastSettings: Snapshot["settings"] | undefined;
  let confirmAction: (() => void) | undefined;
  let toastTimer: number | undefined;

  const view = (name: string) => views.get(name)!;
  const write = (key: string, value: string) => setText(values.get(key)!, value);
  const control = (name: string) => controls.get(name)!;
  const enable = (name: string, enabled: boolean) => setEnabled(control(name), enabled);

  function notify(message: string) {
    setText(toast, message);
    window.clearTimeout(toastTimer);
    toastTimer = window.setTimeout(() => setText(toast, ""), 3100);
  }

  function showDialog(title: string, description: string, label: string, action?: () => void) {
    setText(dialogTitle, title);
    setText(dialogDescription, description);
    setText(control("confirm"), label);
    setText(control("cancel"), title === "¿Abandonar el ascenso?" ? "Seguir jugando" : "Cancelar");
    setVisible(control("cancel"), Boolean(action));
    confirmAction = action;
    if (!dialog.open) dialog.showModal();
  }

  function saveAccepted(action: () => boolean) {
    if (action()) saveNow();
  }

  const actions: Record<string, () => void> = {
    start: () => saveAccepted(() => core.startRun()),
    exit: () => {
      core.endRun();
      saveNow();
    },
    abandon: () => showDialog(
      "¿Abandonar el ascenso?",
      "Volverás al cuaderno y conservarás los puntos que ya ganaste.",
      "Abandonar",
      () => {
        core.endRun();
        saveNow();
      },
    ),
    "buy-layer": () => saveAccepted(() => core.buyLayer()),
    "onion-rebirth": () => saveAccepted(() => core.onionRebirth()),
    "jump-level": () => saveAccepted(() => core.jumpLevelUp()),
    "jump-rebirth": () => saveAccepted(() => core.jumpRebirth()),
    sound: () => {
      if (!lastSettings) return;
      core.setSettings(!lastSettings.sound, lastSettings.vibration);
      saveNow();
    },
    vibration: () => {
      if (!lastSettings) return;
      core.setSettings(lastSettings.sound, !lastSettings.vibration);
      saveNow();
    },
    reset: () => showDialog(
      "¿Borrar todo el progreso?",
      "Se borrarán tus récords, capas y mejoras. Esta acción es permanente.",
      "Borrar",
      () => {
        core.resetProgress();
        saveNow();
        notify("Progreso borrado.");
      },
    ),
    cancel: () => dialog.close(),
    confirm: () => {
      const action = confirmAction;
      dialog.close();
      action?.();
    },
  };

  for (const id of Object.keys(upgrades) as UpgradeId[]) {
    actions[`upgrade-${id}`] = () => saveAccepted(() => core.buyUpgrade(id));
  }

  ui.addEventListener("click", event => {
    if (!(event.target instanceof Element)) return;
    const button = event.target.closest<HTMLButtonElement>("button");
    if (!button || button.disabled) return;
    if (button.dataset.go) screen = button.dataset.go as Screen;
    else if (button.dataset.circle) saveAccepted(() => core.jumpTapCircle(Number(button.dataset.circle)));
    else if (button.dataset.action) actions[button.dataset.action]?.();
  });

  function updateFrame(snap: Snapshot) {
    const run = screen === "ascent" ? snap.run : null;
    const active = run !== null && run.status !== "GameOver";
    const result = run?.status === "GameOver";
    const showWorld = run !== null;
    if (showWorld !== worldVisible) {
      setWorldVisible(showWorld);
      worldVisible = showWorld;
    }
    setVisible(view("pages"), !showWorld);
    setVisible(view("hud"), active);
    setVisible(view("result"), result);
    for (const [name, page] of pages) {
      setVisible(page, screen === name);
      setAttr(nav.get(name)!, "aria-current", screen === name ? "page" : "false");
    }
  }

  function updateTiming(timing: TimingView) {
    for (const [zone, halfWidth] of [
      ["good", timing.good],
      ["excellent", timing.excellent],
      ["perfect", timing.perfect],
    ] as const) {
      setStyle(zones.get(zone)!, "--zone", `${halfWidth * 200}%`);
    }
    if (timing.locked === null || shownPhase === undefined) shownPhase = timing.phase;
    setStyle(view("needle"), "--phase", `${shownPhase * 100}%`);
    setAttr(view("timing"), "data-locked", timing.locked ?? "");
    write("timing-label", timing.locked ? grades[timing.locked] : "Centro perfecto");
  }

  function updateAscent(snap: Snapshot) {
    const run = snap.run;
    if (!run || run.status !== "Playing") shownPhase = undefined;
    if (!run) {
      write("record", meters(snap.stats.bestHeight));
      return;
    }
    if (run.status === "GameOver") {
      write("result-score", amount(run.score));
      write("result-height", meters(run.maxHeight));
      return;
    }
    const leader = run.onions.reduce<(typeof run.onions)[number] | undefined>(
      (highest, onion) => !highest || onion.pos.y > highest.pos.y ? onion : highest,
      undefined,
    );
    write("run-score", amount(run.score));
    write("run-height", meters(run.height));
    write("run-mult", multiplier(run.multiplier));
    write("run-active", amount(run.activeCount));
    write("run-reserves", amount(run.reserves));
    write("run-layers", leader ? `${leader.layers}/${leader.maxLayers}` : "—");
    const { current, band, progress } = run.material;
    write("run-stage", `Nivel ${amount(band + 1)}`);
    write("run-material", materials[current]);
    setMeter(view("run-stage-meter"), Math.floor(progress * 100), 100);
    const starting = run.status === "StartCannon";
    setVisible(view("starting"), starting);
    setVisible(view("timing"), !starting);
    if (!starting) updateTiming(snap.timing);
  }

  function updateGym({ jump, cannon, wallet }: Snapshot) {
    write("gym-coins", amount(wallet.launchPoints));
    write("gym-multiplier", multiplier(jump.multiplier));
    write("gym-level", `Nivel ${jump.level}/${jump.levelCap}`);
    write("gym-xp", `${amount(jump.xp)}/${amount(jump.xpToNext)} XP`);
    write("gym-level-action", jump.levelsReady ? `Mejorar (${jump.levelsReady})` : "Mejorar");
    enable("jump-level", jump.canLevelUp);
    enable("jump-rebirth", jump.canRebirth);
    setMeter(view("xp-meter"), jump.xp, jump.xpToNext);
    setStyle(view("jumper"), "--jump-y", `${-42 * Math.sin(jump.jumpPhase * Math.PI)}px`);
    setStyle(view("cannon-shot"), "--shot-x", `${cannon.shotPhase < 0.75 ? cannon.shotPhase / 0.75 * 45 : (1 - cannon.shotPhase) / 0.25 * 45}px`);
    write("cannon-production", `+${amount(cannon.pointsPerShot)} pts cada ${amount(cannon.intervalS)} s`);

    const liveIds = new Set<number>();
    for (const circle of jump.circles) {
      liveIds.add(circle.id);
      let button = circleButtons.get(circle.id);
      if (!button) {
        button = document.createElement("button");
        button.type = "button";
        button.className = "notebook-circle";
        button.dataset.circle = String(circle.id);
        const golden = circle.kind === "Golden";
        button.classList.toggle("is-golden", golden);
        button.setAttribute("aria-label", golden ? "Círculo dorado de experiencia" : "Círculo de experiencia");
        const mark = document.createElement("span");
        mark.textContent = golden ? "✦" : "+";
        mark.setAttribute("aria-hidden", "true");
        button.append(mark);
        view("circles").append(button);
        circleButtons.set(circle.id, button);
      }
      setStyle(button, "--circle-x", `${circle.x * 100}%`);
      setStyle(button, "--circle-y", `${circle.y * 100}%`);
      setStyle(button, "--circle-scale", String(circle.scale));
    }
    for (const [id, button] of circleButtons) {
      if (liveIds.has(id)) continue;
      button.remove();
      circleButtons.delete(id);
    }
  }

  function updateOnions({ onion, wallet }: Snapshot) {
    write("onion-coins", amount(wallet.ascentPoints));
    write("onion-stage", `Etapa ${onion.stage + 1}`);
    write("onion-reserves", `${onion.reserves} ${onion.reserves === 1 ? "reserva" : "reservas"}`);
    write("onion-layers", `${onion.maxLayers}/${onion.layerCap}`);
    write("onion-buy", onion.nextLayerCost === null ? "Límite de capas alcanzado" : `Comprar capa · ${exact.format(onion.nextLayerCost)} pts`);
    setMeter(view("onion-meter"), onion.maxLayers, onion.layerCap);
    enable("buy-layer", onion.canBuyLayer);
    enable("onion-rebirth", onion.canRebirth);
  }

  function updateShop({ shop, wallet }: Snapshot) {
    write("shop-coins", amount(wallet.launchPoints));
    const present = new Set(shop.map(item => item.id));
    for (const [id, card] of upgradeCards) setVisible(card, present.has(id as UpgradeId));
    for (const item of shop) {
      const { id, effect, nextEffect, cost } = item;
      const price = cost === null ? "Máximo" : `${exact.format(cost)} pts`;
      const current = formatEffect(id, effect);
      write(`${id}-level`, `Nv. ${item.level}/${item.maxLevel}`);
      write(`${id}-effect`, nextEffect === null ? current : `${current} → ${formatEffect(id, nextEffect)}`);
      write(`${id}-cost`, price);
      setAttr(control(`upgrade-${id}`), "aria-label", cost === null
        ? `${upgrades[id].title}: nivel máximo`
        : `Mejorar ${upgrades[id].title} por ${price}`);
      enable(`upgrade-${id}`, item.affordable && cost !== null);
    }
  }

  function updateSettings({ settings, stats }: Snapshot) {
    setAttr(control("sound"), "aria-checked", String(settings.sound));
    setAttr(control("vibration"), "aria-checked", String(settings.vibration));
    write("settings-record", meters(stats.bestHeight));
    write("settings-score", amount(stats.bestScore));
    write("settings-runs", amount(stats.runs));
  }

  function feedback(event: GameEvent, snap: Snapshot) {
    switch (event.type) {
      case "OfflineGains":
        showDialog("Mientras no estabas…", `El gimnasio ganó ${amount(event.xp)} XP y ${amount(event.launchPoints)} puntos de lanzamiento.`, "Continuar");
        break;
      case "JumpReady": notify("Hay una mejora disponible en el gimnasio."); break;
      case "LayerBought": notify(`Capa comprada. Ahora tienes ${event.maxLayers} capas máximas.`); break;
      case "OnionRebirth": notify(`Has renacido. Tus reservas suben a ${event.reserves} y el límite a ${event.layerCap} capas.`); break;
      case "JumpLevelUp": notify(`Nivel ${event.level}. Multiplicador ${multiplier(event.multiplier)}.`); break;
      case "JumpRebirth": notify(`Has renacido. Límite de nivel ${event.levelCap} y ${amount(event.xpPerJump)} XP por salto.`); break;
      case "UpgradeBought": notify(`${upgrades[event.id].title} llega al nivel ${event.level}.`); break;
      case "RunEnded":
        if (!snap.run) notify(`Ascenso terminado: ${amount(event.score)} pts · ${meters(event.maxHeight)}.`);
        if (dialog.open && dialogTitle.textContent === "¿Abandonar el ascenso?") dialog.close();
        break;
    }
  }

  const updateScreen: Record<Screen, (snap: Snapshot) => void> = {
    ascent: updateAscent,
    gym: updateGym,
    onions: updateOnions,
    shop: updateShop,
    settings: updateSettings,
  };

  return {
    update(snap, events) {
      lastSettings = snap.settings;
      updateFrame(snap);
      updateScreen[screen](snap);
      for (const event of events) feedback(event, snap);
    },
    destroy() {
      window.clearTimeout(toastTimer);
      ui.remove();
      setWorldVisible(true);
    },
  };
};
