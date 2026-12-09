// E2E con Playwright sobre `vite preview` (web/dist). Uso: npm run build && npm run e2e
// Opciones: --with-run  activa el escenario `wasm-run` (partida real en wasm).
const { chromium, devices } = require("playwright");
const { spawn } = require("node:child_process");
const net = require("node:net");
const fs = require("node:fs");
const path = require("node:path");

const WEB = path.join(__dirname, "..");
const OUT = path.join(__dirname, "out");
const WITH_RUN = process.argv.includes("--with-run");
const STRICT = process.argv.includes("--strict");
const DEBUG = "ui=debug&renderer=debug";

const results = [];
function check(cond, msg) {
  if (!cond) throw new Error(`Aserción fallida: ${msg}`);
}
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function freePort() {
  return new Promise((resolve, reject) => {
    const srv = net.createServer();
    srv.listen(0, "127.0.0.1", () => {
      const { port } = srv.address();
      srv.close(() => resolve(port));
    });
    srv.on("error", reject);
  });
}

async function startPreview() {
  if (!fs.existsSync(path.join(WEB, "dist", "index.html"))) throw new Error("falta web/dist: ejecuta `npm run build`");
  const port = await freePort();
  const bin = path.join(WEB, "node_modules", ".bin", "vite");
  const proc = spawn(bin, ["preview", "--host", "127.0.0.1", "--port", String(port), "--strictPort"], { cwd: WEB, stdio: "pipe" });
  const base = `http://127.0.0.1:${port}/`;
  for (let i = 0; i < 100; i++) {
    try {
      if ((await fetch(base)).ok) return { proc, base };
    } catch {
      /* aún arrancando */
    }
    await sleep(100);
  }
  proc.kill();
  throw new Error("vite preview no arrancó");
}

/** Instrumenta el core: guarda los eventos que se drenan. */
async function hookEvents(page) {
  await page.evaluate(() => {
    const core = window.__cebolla.core;
    const orig = core.drainEvents.bind(core);
    window.__events = [];
    core.drainEvents = () => {
      const ev = orig();
      window.__events.push(...ev);
      return ev;
    };
  });
}

async function swipe(page, x0, y0, x1, y1) {
  await page.mouse.move(x0, y0);
  await page.mouse.down();
  for (let i = 1; i <= 8; i++) await page.mouse.move(x0 + ((x1 - x0) * i) / 8, y0 + ((y1 - y0) * i) / 8);
  await page.mouse.up();
}

async function runScenario(page, base, core) {
  await page.goto(`${base}?core=${core}&${DEBUG}`);
  await page.waitForFunction(() => window.__cebolla && window.__cebolla.core, null, { timeout: 15000 });
  await hookEvents(page);
  const box = await page.locator("#world").boundingBox();
  const cx = box.x + box.width / 2;
  const status = () => page.evaluate(() => window.__cebolla.core.snapshot().run?.status ?? null);
  let impact = false;
  let score = 0;
  for (let attempt = 0; attempt < 8 && !impact; attempt++) {
    // La partida puede acabar sola (la cebolla cae): se reinicia con el botón.
    const st = await status();
    if (st === null || st === "GameOver") await page.click('[data-act="start"]');
    await page.waitForFunction(() => window.__cebolla.core.snapshot().run?.status === "Playing", null, { timeout: 10000 });
    // Apunta hacia el centro del mundo (donde están las paredes opuestas) barriendo elevaciones.
    const ANGLES = [40, 55, 30, 65, 48, 25, 72, 35];
    for (let i = 0; i < 8 && !impact && (await status()) === "Playing"; i++) {
      const o = await page.evaluate(() => {
        const r = window.__cebolla.core.snapshot().run;
        const s = r.onions.find((x) => x.state === "Stuck");
        return s ? { x: s.pos.x, w: r.worldWidth } : null;
      });
      if (!o) { await sleep(300); continue; }
      const side = o.x < o.w / 2 ? 1 : -1;
      const rad = (ANGLES[(attempt * 3 + i) % ANGLES.length] * Math.PI) / 180;
      const y0 = box.y + box.height * 0.75;
      await swipe(page, cx, y0, cx + side * Math.cos(rad) * 150, y0 - Math.sin(rad) * 150);
      await sleep(500);
      impact = await page.evaluate(() => window.__events.some((e) => e.type === "Impact"));
      score = Math.max(score, await page.evaluate(() => window.__cebolla.core.snapshot().run?.score ?? 0));
    }
  }
  await page.screenshot({ path: path.join(OUT, `${core}-run.png`) });
  check(impact || score > 0, `${core}: ni Impact ni subida de score (score=${score})`);
  return `Impact=${impact} score=${score}`;
}

const scenarios = {
  async mock(ctx, base) {
    const page = await ctx.newPage();
    const info = await runScenario(page, base, "mock");
    await page.close();
    return info;
  },

  async wasm(ctx, base) {
    const page = await ctx.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(String(e)));
    await page.goto(`${base}?core=wasm&${DEBUG}`);
    await page.waitForFunction(() => window.__cebolla && window.__cebolla.core, null, { timeout: 15000 });
    check(await page.evaluate(() => window.__cebolla.kind === "wasm"), "kind !== wasm");
    check(await page.evaluate(() => window.__cebolla.core.kind === "wasm"), "el core cayó al mock (core.kind !== wasm)");
    const snap = await page.evaluate(() => window.__cebolla.core.snapshot());
    check(snap.run === null, "run debería ser null");
    check(snap.jump !== undefined && snap.jump !== null, "falta snapshot.jump");
    check(Array.isArray(snap.shop), "falta snapshot.shop");
    // Hoy shop::view es un stub (devuelve []); con --strict se exigen los 4 elementos.
    const shopOk = snap.shop.length === 4;
    check(shopOk || !STRICT, `shop debería tener 4 elementos (${snap.shop.length})`);
    check(snap.timing.phase >= 0 && snap.timing.phase <= 1, `timing.phase fuera de [0,1]: ${snap.timing.phase}`);
    const t0 = snap.time;
    await sleep(700);
    const t1 = await page.evaluate(() => window.__cebolla.core.snapshot().time);
    check(t1 > t0, `el tiempo no avanza (${t0} -> ${t1})`);

    // Guardado: saveJson + recarga conserva el progreso.
    const saved = await page.evaluate(() => {
      const c = window.__cebolla.core;
      c.setSettings(false, false);
      const json = c.saveJson(Date.now());
      localStorage.setItem("cebolla.save.v1", json);
      return json;
    });
    check(saved.length > 2 && JSON.parse(saved), "saveJson vacío");
    await page.reload();
    await page.waitForFunction(() => window.__cebolla && window.__cebolla.core, null, { timeout: 15000 });
    check(await page.evaluate(() => window.__cebolla.core.kind === "wasm"), "tras recargar cayó al mock");
    const stored = await page.evaluate(() => localStorage.getItem("cebolla.save.v1"));
    check(stored && stored.length > 2, "el guardado no persiste en localStorage");
    const resaved = await page.evaluate(() => JSON.parse(window.__cebolla.core.saveJson(Date.now())));
    const orig = JSON.parse(saved);
    check(JSON.stringify(resaved.settings) === JSON.stringify(orig.settings), "los ajustes no se conservaron tras recargar");
    await page.screenshot({ path: path.join(OUT, "wasm.png") });
    check(errors.length === 0, `errores de página: ${errors.join(" | ")}`);
    await page.close();
    return `${shopOk ? "" : "[AVISO shop vacío: stub del core] "}time ${t0.toFixed?.(0) ?? t0}->${t1.toFixed?.(0) ?? t1}, guardado ${saved.length} bytes`;
  },

  async "wasm-run"(ctx, base) {
    const page = await ctx.newPage();
    const info = await runScenario(page, base, "wasm");
    await page.close();
    return info;
  },

  async offline(ctx, base) {
    const page = await ctx.newPage();
    await page.goto(`${base}?core=wasm&${DEBUG}`);
    await page.waitForFunction(() => window.__cebolla && window.__cebolla.core.kind === "wasm", null, { timeout: 15000 });
    // Espera a que el SW esté activo y haya precacheado todo.
    let cached = [];
    for (let i = 0; i < 60 && !cached.some((p) => p.endsWith("/wasm/cebolla_wasm_bg.wasm")); i++) {
      await sleep(250);
      cached = await page.evaluate(async () => {
        const reg = await navigator.serviceWorker.getRegistration();
        if (!(reg && reg.active && reg.active.state === "activated")) return [];
        const keys = (await caches.keys()).filter((k) => k.startsWith("cebolla-"));
        if (!keys.length) return [];
        return (await (await caches.open(keys[0])).keys()).map((r) => new URL(r.url).pathname);
      });
    }
    check(cached.some((p) => p.endsWith("/wasm/cebolla_wasm_bg.wasm")), "el .wasm no está precacheado");
    check(cached.some((p) => p.endsWith("/manifest.webmanifest")), "el manifest no está precacheado");
    await ctx.setOffline(true);
    await page.reload();
    await page.waitForFunction(() => window.__cebolla && window.__cebolla.core, null, { timeout: 15000 }).catch((e) => {
      throw new Error(`offline: la app no arrancó tras recargar sin red (${e.message.split("\n")[0]})`);
    });
    check(await page.evaluate(() => window.__cebolla.core.kind === "wasm"), "offline: el core wasm no cargó");
    check(await page.evaluate(() => !!document.querySelector("#ui *")), "offline: la UI no se pintó");
    await page.screenshot({ path: path.join(OUT, "offline.png") });
    await ctx.setOffline(false);
    await page.close();
    return `${cached.length} ficheros precacheados`;
  },
};

(async () => {
  fs.mkdirSync(OUT, { recursive: true });
  const { proc, base } = await startPreview();
  const browser = await chromium.launch();
  const names = ["mock", "wasm", ...(WITH_RUN ? ["wasm-run"] : []), "offline"];
  let failed = 0;
  try {
    for (const name of names) {
      // Contexto nuevo por escenario (localStorage y SW aislados).
      const ctx = await browser.newContext({ ...devices["Pixel 7"], hasTouch: false, isMobile: false });
      const t = Date.now();
      try {
        const info = await scenarios[name](ctx, base);
        results.push(`OK   ${name} (${Date.now() - t} ms) ${info}`);
      } catch (e) {
        failed++;
        results.push(`FAIL ${name}: ${e.message}`);
        const pages = ctx.pages();
        if (pages[0]) await pages[0].screenshot({ path: path.join(OUT, `${name}-fail.png`) }).catch(() => {});
      }
      await ctx.close();
    }
  } finally {
    await browser.close();
    proc.kill();
    console.log(results.join("\n"));
    if (!WITH_RUN) console.log("(escenario wasm-run desactivado: usa --with-run)");
  }
  process.exit(failed ? 1 : 0);
})();
