// Core SIMULADO en TypeScript: misma interfaz que el core Rust/WASM.
// Sirve para diseñar UI/arte sin esperar al core real. NO es la fuente de verdad
// de reglas ni balance (eso vive en Rust + assets/balance.toml).
//
// Escenas para revisar estados concretos: ?core=mock&scene=<nombre>
//   menu (defecto) · ascent · clones · lowlayers · gameover · gym · rich · late
import type { CoreApi, CoreInit } from "./api";
import type {
  CircleView, GameEvent, Grade, MaterialId, OnionView, PortalView, RunView,
  ShopItemView, Snapshot, UpgradeId, Vec2, WallView,
} from "./types";

const W = 10;
const G = 22;
const SPEED = 13;
const DRAG = 0.35;
const R = 0.35;
const HT = 0.12;
const PERIOD = 1.2;
const ZONES = { perfect: 0.05, excellent: 0.15, good: 0.3 };
const POINTS: Record<Grade, number> = { Perfect: 3, Excellent: 2, Good: 1, Poor: 0.5 };
const KEEP: Record<Grade, number> = { Perfect: 1, Excellent: 0.75, Good: 0.25, Poor: 0 };
const MATERIALS: MaterialId[] = [
  "ToiletPaper", "WhitePaper", "RuledPaper", "DoubleRuled", "GridPaper", "GraphPaper",
  "Kraft", "Corrugated", "Cardstock", "Watercolor", "Cork", "Canvas", "Wood",
];
const BAND = 250;
const UPGRADES: UpgradeId[] = ["Power", "Reach", "StartImpulse", "Resistance"];

type MOnion = OnionView & { lastWall: number | null; lastPortal: number | null };

interface MRun {
  status: RunView["status"];
  onions: MOnion[];
  walls: WallView[];
  portals: PortalView[];
  reserves: number;
  score: number;
  maxHeight: number;
  camY: number;
  band: number;
  safeWall: number | null;
  startT: number;
  rewarded: boolean;
}

function rng(seed: number) {
  let s = seed >>> 0 || 1;
  return () => {
    s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0;
    return s / 4294967296;
  };
}

const v = (x: number, y: number): Vec2 => ({ x, y });

function closest(p: Vec2, a: Vec2, b: Vec2): Vec2 {
  const abx = b.x - a.x, aby = b.y - a.y;
  const l2 = abx * abx + aby * aby || 1e-9;
  const t = Math.max(0, Math.min(1, ((p.x - a.x) * abx + (p.y - a.y) * aby) / l2));
  return v(a.x + abx * t, a.y + aby * t);
}

function materialForBand(band: number): MaterialId {
  if (band < MATERIALS.length) return MATERIALS[band];
  return MATERIALS[Math.floor(rng(band * 7919)() * MATERIALS.length)];
}

export function createMockCore(init: CoreInit): CoreApi {
  const rand = rng(init.seed);
  const scene = new URLSearchParams(location.search).get("scene") ?? "menu";
  let time = 0;
  let aspect = 0.5;
  let events: GameEvent[] = [];
  const wallet = { ascentPoints: 120, launchPoints: 14 };
  const onion = { maxLayers: 3, startLayers: 3, stage: 0, reserves: 1 };
  const jump = { level: 15, xp: 30, rebirths: 0, exponent: 15, circles: [] as CircleView[], nextCircle: 2, circleId: 1 };
  const shop: Record<UpgradeId, number> = { Power: 2, Reach: 1, StartImpulse: 0, Resistance: 3 };
  const settings = { sound: true, vibration: true };
  const stats = { bestHeight: 87, bestScore: 1450, runs: 6 };
  let run: MRun | null = null;
  let pointer: { x0: number; y0: number; x: number; y: number; grade: Grade } | null = null;
  let nextId = 1;
  let lastBandSeen = 0;

  if (init.save) {
    try { Object.assign(wallet, JSON.parse(init.save).wallet ?? {}); } catch { /* mock: ignorar */ }
  }

  const layerCap = () => 10 + 5 * onion.stage;
  const layerCost = () => 50 * Math.pow(1.5, onion.maxLayers - onion.startLayers);
  const xpToNext = () => 5 * Math.pow(jump.level + 1, 1.5);
  const levelCap = () => 100 + 100 * jump.rebirths;
  const xpPerJump = () => 2 * Math.pow(2, jump.rebirths);
  const multiplier = () => Math.pow(1.01, jump.exponent);
  const upgradeCost = (id: UpgradeId) => 10 * Math.pow(1.35, shop[id]);
  const phase = () => { const u = (time / PERIOD) % 1; return u < 0.5 ? u * 2 : 2 - u * 2; };
  const gradeOf = (p: number): Grade => {
    const d = Math.abs(p - 0.5);
    return d <= ZONES.perfect ? "Perfect" : d <= ZONES.excellent ? "Excellent" : d <= ZONES.good ? "Good" : "Poor";
  };
  const viewH = () => W / aspect;

  function genWorld(r: MRun, upTo: number) {
    let top = r.walls.length ? Math.max(...r.walls.map((w) => Math.max(w.a.y, w.b.y))) : 0;
    let i = r.walls.length;
    while (top < upTo) {
      const y = 3 + i * 2.6 + rand() * 0.8;
      const left = i % 2 === 0;
      const cx = left ? 1.6 + rand() * 1.6 : 8.4 - rand() * 1.6;
      const len = 1.4 + rand() * 1.6;
      const tilt = (rand() - 0.5) * 0.8;
      const a = v(cx - Math.sin(tilt) * len / 2, y - Math.cos(tilt) * len / 2);
      const b = v(cx + Math.sin(tilt) * len / 2, y + Math.cos(tilt) * len / 2);
      r.walls.push({ id: nextId++, a, b, halfThickness: HT, material: materialForBand(Math.floor(y / BAND)), styleSeed: Math.floor(rand() * 1e9) });
      if (i % 6 === 3 || i % 11 === 7) {
        r.portals.push({ id: nextId++, kind: i % 11 === 7 ? "Clone" : "Layers", amount: i % 11 === 7 ? 2 : 1, pos: v(5 + (rand() - 0.5) * 2, y + 1.3), radius: 0.45 });
      }
      top = b.y; i++;
    }
  }

  function stickTo(o: MOnion, w: WallView) {
    const c = closest(o.pos, w.a, w.b);
    let nx = o.pos.x - c.x, ny = o.pos.y - c.y;
    const l = Math.hypot(nx, ny) || 1;
    nx /= l; ny /= l;
    o.pos = v(c.x + nx * (R + HT), c.y + ny * (R + HT));
    o.vel = v(0, 0); o.state = "Stuck"; o.wallId = w.id; o.normal = v(nx, ny); o.lastWall = w.id;
  }

  function newOnion(pos: Vec2, layers: number): MOnion {
    return { id: nextId++, pos, vel: v(0, 0), radius: R, layers, maxLayers: onion.maxLayers, state: "Stuck", wallId: null, normal: v(0, 0), lastWall: null, lastPortal: null };
  }

  function startRun(): boolean {
    if (run && run.status !== "GameOver") return false;
    run = { status: "StartCannon", onions: [], walls: [], portals: [], reserves: onion.reserves, score: 0, maxHeight: 0, camY: 0, band: 0, safeWall: null, startT: time, rewarded: false };
    genWorld(run, 40);
    const o = newOnion(v(W / 2, 0.5), onion.maxLayers);
    o.state = "Starting";
    run.onions.push(o);
    lastBandSeen = 0;
    events.push({ type: "RunStarted" }, { type: "StartCannonFired", targetHeight: 4 + 6 * shop.StartImpulse });
    stats.runs++;
    return true;
  }

  function applyScene() {
    switch (scene) {
      case "ascent": startRun(); break;
      case "clones": case "lowlayers": case "gameover": case "late": {
        startRun();
        const r = run!;
        if (scene === "late") { genWorld(r, 3300); r.camY = 3150; }
        const base = scene === "late" ? r.walls.findIndex((w) => w.a.y > 3160) : 2;
        r.status = scene === "gameover" ? "GameOver" : "Playing";
        r.onions = [];
        const n = scene === "clones" ? 8 : scene === "gameover" ? 0 : 2;
        for (let k = 0; k < n; k++) {
          const w = r.walls[base + (k % 4)];
          const o = newOnion(v(w.a.x + 0.6, (w.a.y + w.b.y) / 2), scene === "lowlayers" ? k % 2 : 1 + (k % 4));
          stickTo(o, w);
          if (k >= 4) { o.state = "Flying"; o.wallId = null; o.normal = v(0, 0); o.pos = v(3 + k * 0.6, o.pos.y + 1.5); o.vel = v(2, 4); }
          r.onions.push(o);
        }
        r.reserves = scene === "gameover" ? 0 : 2;
        r.score = 640; r.maxHeight = Math.max(18, r.camY + 8);
        if (scene === "gameover") events.push({ type: "RunEnded", score: r.score, maxHeight: r.maxHeight });
        break;
      }
      case "gym": jump.xp = xpToNext() * 2.4; jump.level = levelCap() - 1; break;
      case "rich": wallet.ascentPoints = 1e6; wallet.launchPoints = 1e5; onion.maxLayers = layerCap(); break;
    }
  }
  applyScene();

  function loseOnion(r: MRun, o: MOnion, cause: "NoLayers" | "Fell" | "OutOfBounds") {
    r.onions = r.onions.filter((x) => x !== o);
    events.push({ type: "OnionLost", onionId: o.id, cause, pos: o.pos });
  }

  function stepRun(r: MRun, dt: number) {
    if (r.status === "GameOver") return;
    if (r.status === "StartCannon") {
      const o = r.onions[0];
      const target = 4 + 6 * shop.StartImpulse;
      const t = Math.min(1, (time - r.startT) / 0.9);
      o.pos = v(W / 2, 0.5 + (target - 0.5) * (1 - (1 - t) * (1 - t)));
      if (t >= 1) {
        const w = r.walls.reduce((best, w) => (w.a.y <= target + 1 && w.a.y > (best?.a.y ?? -1) ? w : best), r.walls[0]);
        stickTo(o, w); r.safeWall = w.id; r.status = "Playing";
        if (!r.rewarded) { r.rewarded = true; wallet.launchPoints += 3; events.push({ type: "StartRewardCredited", launchPoints: 3 }); }
      }
    }
    for (const o of [...r.onions]) {
      if (o.state !== "Flying") continue;
      o.vel = v(o.vel.x * Math.exp(-DRAG * dt), Math.max(-30, o.vel.y - G * dt));
      o.pos = v(o.pos.x + o.vel.x * dt, o.pos.y + o.vel.y * dt);
      for (const p of r.portals) {
        if (o.lastPortal === p.id || Math.hypot(o.pos.x - p.pos.x, o.pos.y - p.pos.y) > p.radius + R) continue;
        o.lastPortal = p.id;
        if (p.kind === "Layers") {
          const gained = Math.min(p.amount, o.maxLayers - o.layers);
          o.layers += gained;
          events.push({ type: "LayersPortal", onionId: o.id, portalId: p.id, gained, pos: p.pos });
        } else if (r.onions.length < 32) {
          const c: MOnion = { ...o, id: nextId++, vel: v(o.vel.x * 0.8 - 1.5, o.vel.y) };
          o.vel = v(o.vel.x * 0.8 + 1.5, o.vel.y);
          r.onions.push(c);
          events.push({ type: "Cloned", sourceId: o.id, newIds: [c.id], portalId: p.id, pos: p.pos });
        }
      }
      const hit = r.walls.find((w) => w.id !== o.lastWall && Math.hypot(o.pos.x - closest(o.pos, w.a, w.b).x, o.pos.y - closest(o.pos, w.a, w.b).y) < R + HT);
      if (hit) {
        const grade = (o as MOnion & { grade?: Grade }).grade ?? "Good";
        stickTo(o, hit); r.safeWall = hit.id;
        const pts = 10 * POINTS[grade] * multiplier();
        r.score += pts; wallet.ascentPoints += pts;
        events.push({ type: "Impact", onionId: o.id, wallId: hit.id, grade, points: pts, pos: o.pos });
        if (rand() > KEEP[grade] * (1 + 0.03 * shop.Resistance)) {
          if (o.layers === 0) loseOnion(r, o, "NoLayers");
          else { o.layers--; events.push({ type: "LayerLost", onionId: o.id, layersLeft: o.layers, pos: o.pos }); }
        }
      } else if (o.pos.y < r.camY - 1) loseOnion(r, o, "Fell");
      else if (o.pos.x < -1 || o.pos.x > W + 1) loseOnion(r, o, "OutOfBounds");
    }
    if (r.onions.length === 0 && r.status === "Playing") {
      if (r.reserves > 0) {
        r.reserves--;
        const w = r.walls.find((x) => x.id === r.safeWall) ?? r.walls[0];
        const o = newOnion(v(w.a.x, w.a.y), onion.maxLayers);
        stickTo(o, w); r.onions.push(o);
        events.push({ type: "ReserveUsed", reservesLeft: r.reserves, pos: o.pos });
      } else {
        r.status = "GameOver";
        stats.bestHeight = Math.max(stats.bestHeight, r.maxHeight);
        stats.bestScore = Math.max(stats.bestScore, r.score);
        events.push({ type: "RunEnded", score: r.score, maxHeight: r.maxHeight });
      }
    }
    if (r.onions.length) {
      const top = Math.max(...r.onions.map((o) => o.pos.y));
      r.maxHeight = Math.max(r.maxHeight, top);
      const stuck = r.onions.filter((o) => o.state === "Stuck").map((o) => o.pos.y);
      let target = top - viewH() * 0.62;
      if (stuck.length) target = Math.min(target, Math.min(...stuck) - 1.4);
      if (target > r.camY) r.camY += (target - r.camY) * Math.min(1, 6 * dt);
      genWorld(r, r.camY + viewH() * 2);
      const band = Math.floor(r.maxHeight / BAND);
      if (band !== lastBandSeen) { lastBandSeen = band; events.push({ type: "MaterialChanged", material: materialForBand(band), band }); }
    }
  }

  function stepGym(dt: number) {
    const before = Math.floor(time);
    if (Math.floor(time + dt) > before && jump.level < levelCap()) {
      const ready0 = jump.xp >= xpToNext();
      jump.xp += xpPerJump();
      if (!ready0 && jump.xp >= xpToNext()) events.push({ type: "JumpReady", levelsReady: 1 });
    }
    if (Math.floor((time + dt) / 3) > Math.floor(time / 3)) wallet.launchPoints += 1;
    jump.nextCircle -= dt;
    if (jump.nextCircle <= 0 && jump.circles.length < 3) {
      jump.nextCircle = 2 + rand() * 2.5;
      jump.circles.push({ id: jump.circleId++, x: 0.2 + rand() * 0.6, y: 0.2 + rand() * 0.6, scale: 1, kind: rand() < 0.1 ? "Golden" : "Normal" });
    }
    jump.circles = jump.circles.filter((c) => (c.scale -= dt / 2.5) > 0);
  }

  function aim() {
    if (!pointer || !run) return null;
    const dx = pointer.x - pointer.x0, dy = -(pointer.y - pointer.y0);
    const l = Math.hypot(dx, dy);
    const ok = l >= 24 && run.onions.some((o) => o.state === "Stuck");
    return { grade: pointer.grade, dir: l > 0 ? v(dx / l, dy / l) : v(0, 0), valid: ok };
  }

  function levelsReady() {
    let n = 0, xp = jump.xp, lvl = jump.level;
    while (lvl < levelCap() && xp >= 5 * Math.pow(lvl + 1, 1.5)) { xp -= 5 * Math.pow(lvl + 1, 1.5); lvl++; n++; }
    return n;
  }

  const shopView = (): ShopItemView[] => UPGRADES.map((id) => {
    const max = id === "Reach" ? 15 : id === "Resistance" ? 20 : id === "Power" ? 50 : 100;
    const lvl = shop[id];
    const eff = (l: number) => id === "Power" ? 1 + 0.04 * l : id === "Reach" ? Math.max(0.1, Math.pow(0.94, l)) : id === "StartImpulse" ? 4 + 6 * l : 1 - 0.03 * l;
    const cost = lvl < max ? upgradeCost(id) : null;
    return { id, level: lvl, maxLevel: max, cost, affordable: cost !== null && wallet.launchPoints >= cost, effect: eff(lvl), nextEffect: lvl < max ? eff(lvl + 1) : null };
  });

  return {
    tick(dtMs) {
      const dt = Math.min(dtMs, 100) / 1000;
      if (run) stepRun(run, dt);
      stepGym(dt);
      time += dt;
    },
    setViewport(w, h) { if (w > 0 && h > 0) aspect = w / h; },
    pointerDown(x, y) { pointer = { x0: x, y0: y, x, y, grade: gradeOf(phase()) }; },
    pointerMove(x, y) { if (pointer) { pointer.x = x; pointer.y = y; } },
    pointerUp(x, y) {
      if (!pointer || !run) { pointer = null; return; }
      pointer.x = x; pointer.y = y;
      const a = aim();
      if (a?.valid) {
        const stuck = run.onions.filter((o) => o.state === "Stuck");
        for (const o of stuck) {
          o.state = "Flying"; o.wallId = null; o.normal = v(0, 0);
          o.vel = v(a.dir.x * SPEED * (1 + 0.04 * shop.Power), a.dir.y * SPEED * (1 + 0.04 * shop.Power));
          (o as MOnion & { grade?: Grade }).grade = a.grade;
        }
        events.push({ type: "Launched", count: stuck.length, grade: a.grade });
      }
      pointer = null;
    },
    pointerCancel() { pointer = null; },
    startRun,
    endRun() {
      if (run && run.status !== "GameOver") events.push({ type: "RunEnded", score: run.score, maxHeight: run.maxHeight });
      run = null;
    },
    snapshot(): Snapshot {
      const r = run;
      const runView: RunView | null = r && {
        status: r.status,
        camera: { x: 0, y: r.camY, width: W, height: viewH() },
        onions: r.onions.map(({ lastWall: _a, lastPortal: _b, ...o }) => ({ ...o, maxLayers: onion.maxLayers })),
        walls: r.walls.filter((w) => w.b.y > r.camY - 2 && w.a.y < r.camY + viewH() + 4),
        portals: r.portals.filter((p) => p.pos.y > r.camY - 2 && p.pos.y < r.camY + viewH() + 4),
        activeCount: r.onions.length,
        reserves: r.reserves,
        score: r.score,
        height: r.onions.length ? Math.max(...r.onions.map((o) => o.pos.y)) : 0,
        maxHeight: r.maxHeight,
        material: { current: materialForBand(Math.floor(r.maxHeight / BAND)), next: materialForBand(Math.floor(r.maxHeight / BAND) + 1), band: Math.floor(r.maxHeight / BAND), progress: (r.maxHeight % BAND) / BAND },
        aim: aim(),
        combo: 0,
        multiplier: multiplier(),
        worldWidth: W,
      };
      const ready = levelsReady();
      return {
        time,
        run: runView,
        timing: { phase: phase(), ...ZONES, locked: pointer?.grade ?? null },
        wallet: { ...wallet },
        onion: { maxLayers: onion.maxLayers, startLayers: onion.startLayers, layerCap: layerCap(), stage: onion.stage, nextLayerCost: onion.maxLayers < layerCap() ? layerCost() : null, canBuyLayer: onion.maxLayers < layerCap() && wallet.ascentPoints >= layerCost(), canRebirth: onion.maxLayers >= layerCap(), reserves: onion.reserves },
        jump: { level: jump.level, levelCap: levelCap(), xp: jump.xp, xpToNext: xpToNext(), levelsReady: ready, canLevelUp: ready > 0, canRebirth: jump.level >= levelCap(), rebirths: jump.rebirths, exponent: jump.exponent, multiplier: multiplier(), xpPerJump: xpPerJump(), jumpPhase: time % 1, circles: jump.circles.map((c) => ({ ...c })) },
        cannon: { shotPhase: (time % 3) / 3, pointsPerShot: 1, intervalS: 3 },
        shop: shopView(),
        settings: { ...settings },
        stats: { ...stats },
      };
    },
    drainEvents() { const e = events; events = []; return e; },
    buyLayer() {
      if (onion.maxLayers >= layerCap() || wallet.ascentPoints < layerCost()) return false;
      wallet.ascentPoints -= layerCost(); onion.maxLayers++;
      events.push({ type: "LayerBought", maxLayers: onion.maxLayers });
      return true;
    },
    onionRebirth() {
      if (onion.maxLayers < layerCap()) return false;
      onion.stage++; onion.reserves++; onion.maxLayers = onion.startLayers;
      events.push({ type: "OnionRebirth", stage: onion.stage, reserves: onion.reserves, layerCap: layerCap() });
      return true;
    },
    buyUpgrade(id) {
      const item = shopView().find((s) => s.id === id)!;
      if (!item.affordable || item.cost === null) return false;
      wallet.launchPoints -= item.cost; shop[id]++;
      events.push({ type: "UpgradeBought", id, level: shop[id] });
      return true;
    },
    jumpTapCircle(id) {
      const c = jump.circles.find((x) => x.id === id);
      if (!c) return false;
      jump.circles = jump.circles.filter((x) => x !== c);
      const xp = xpPerJump() * (c.kind === "Golden" ? 10 : 3);
      jump.xp += xp;
      events.push({ type: "CircleHit", circleId: id, xp, golden: c.kind === "Golden" });
      return true;
    },
    jumpLevelUp() {
      if (levelsReady() === 0) return false;
      jump.xp -= xpToNext(); jump.level++; jump.exponent++;
      events.push({ type: "JumpLevelUp", level: jump.level, exponent: jump.exponent, multiplier: multiplier() });
      return true;
    },
    jumpRebirth() {
      if (jump.level < levelCap()) return false;
      jump.rebirths++; jump.level = 0; jump.xp = 0;
      events.push({ type: "JumpRebirth", rebirths: jump.rebirths, levelCap: levelCap(), xpPerJump: xpPerJump() });
      return true;
    },
    setSettings(sound, vibration) { settings.sound = sound; settings.vibration = vibration; },
    saveJson() { return JSON.stringify({ mock: true, wallet }); },
    resetProgress() { wallet.ascentPoints = 0; wallet.launchPoints = 0; onion.maxLayers = 3; onion.stage = 0; onion.reserves = 0; },
  };
}
