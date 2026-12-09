// Prueba de la capa web TAL COMO LA SIRVE EL APK, sin dispositivo Android:
// mismo origen (https://appassets.androidplatform.net), mismos tipos MIME que
// MainActivity.mimeFor, mismo marcador de user agent y los assets de target/android/assets/www.
// Usa la UI y el renderer finales (sin ?ui=debug) y gestos táctiles reales (CDP).
// Uso: scripts/build-apk.sh && node web/e2e/apk.cjs
const { chromium, devices } = require("playwright");
const fs = require("node:fs");
const path = require("node:path");

const ROOT = path.join(__dirname, "..", "..");
const WWW = path.join(ROOT, "target", "android", "assets", "www");
const OUT = path.join(__dirname, "out");
const HOST = "appassets.androidplatform.net";
const START = `https://${HOST}/index.html`;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
function check(cond, msg) {
  if (!cond) throw new Error(`Aserción fallida: ${msg}`);
}

// Espejo de MainActivity.mimeFor.
function mimeFor(p) {
  const ext = p.toLowerCase().split(".").pop();
  return (
    {
      html: "text/html", js: "text/javascript", mjs: "text/javascript", css: "text/css", wasm: "application/wasm",
      json: "application/json", webmanifest: "application/manifest+json", svg: "image/svg+xml", png: "image/png",
      webp: "image/webp", jpg: "image/jpeg", jpeg: "image/jpeg", woff2: "font/woff2", woff: "font/woff",
    }[ext] ?? "application/octet-stream"
  );
}

async function serveLikeApk(ctx) {
  const outside = [];
  await ctx.route("**/*", async (route) => {
    const url = new URL(route.request().url());
    if (url.host !== HOST) {
      outside.push(url.href);
      return route.abort();
    }
    let p = decodeURIComponent(url.pathname);
    if (p === "/" || p === "") p = "/index.html";
    const file = path.join(WWW, p);
    if (p.includes("..") || !file.startsWith(WWW) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) {
      return route.fulfill({ status: 404, contentType: "text/plain", body: "" });
    }
    return route.fulfill({ status: 200, contentType: mimeFor(p), headers: { "Cache-Control": "no-cache" }, body: fs.readFileSync(file) });
  });
  return outside;
}

/** Deslizamiento táctil real (touchstart/move/end) con CDP. */
async function touchSwipe(cdp, x0, y0, x1, y1) {
  const pt = (x, y) => [{ x, y, id: 1, radiusX: 8, radiusY: 8, force: 1 }];
  await cdp.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: pt(x0, y0) });
  for (let i = 1; i <= 8; i++) {
    await cdp.send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: pt(x0 + ((x1 - x0) * i) / 8, y0 + ((y1 - y0) * i) / 8) });
    await sleep(12);
  }
  await cdp.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
}

(async () => {
  check(fs.existsSync(path.join(WWW, "index.html")), "falta target/android/assets/www: ejecuta scripts/build-apk.sh");
  check(!fs.existsSync(path.join(WWW, "sw.js")), "el APK no debe incluir sw.js");
  fs.mkdirSync(OUT, { recursive: true });
  const browser = await chromium.launch();
  const device = devices["Pixel 7"];
  const ctx = await browser.newContext({ ...device, userAgent: `${device.userAgent} CebollaApp/test`, deviceScaleFactor: 1 });
  const outside = await serveLikeApk(ctx);
  const page = await ctx.newPage();
  const errors = [];
  page.on("pageerror", (e) => errors.push(`pageerror: ${e.message}`));
  page.on("console", (m) => m.type() === "error" && errors.push(`console: ${m.text()}`));
  const shot = (name) => page.screenshot({ path: path.join(OUT, `apk-${name}.png`) });
  const results = [];
  try {
    await page.goto(START);
    await page.waitForFunction(() => window.__cebolla && window.__cebolla.core, null, { timeout: 15000 });
    check(await page.evaluate(() => window.__cebolla.core.kind === "wasm"), "el core cayó al mock dentro del APK");
    check(!(await page.getByText("Modo demostración").count()), "aparece el aviso de modo demostración");
    check(await page.evaluate(async () => !(await navigator.serviceWorker?.getRegistration())), "no debe registrar service worker en el APK");
    await sleep(400);
    await shot("1-portada");
    results.push("portada: core wasm, sin service worker");

    // Partida real con gestos táctiles.
    await page.evaluate(() => {
      const core = window.__cebolla.core;
      const orig = core.drainEvents.bind(core);
      window.__events = [];
      core.drainEvents = () => { const ev = orig(); window.__events.push(...ev); return ev; };
    });
    const cdp = await ctx.newCDPSession(page);
    const status = () => page.evaluate(() => window.__cebolla.core.snapshot().run?.status ?? null);
    const box = await page.locator("#world").boundingBox();
    const cx = box.x + box.width / 2;
    const ANGLES = [40, 55, 30, 65, 48, 25, 72, 35];
    let impacts = 0;
    let shotDuringRun = false;
    for (let attempt = 0; attempt < 6 && impacts < 3; attempt++) {
      const st = await status();
      if (st === null || st === "GameOver") {
        await page.locator('[data-action="start"]:visible').first().tap();
      }
      await page.waitForFunction(() => window.__cebolla.core.snapshot().run?.status === "Playing", null, { timeout: 10000 });
      for (let i = 0; i < 10 && impacts < 3 && (await status()) === "Playing"; i++) {
        const o = await page.evaluate(() => {
          const r = window.__cebolla.core.snapshot().run;
          const s = r.onions.find((x) => x.state === "Stuck");
          return s ? { x: s.pos.x, w: r.worldWidth } : null;
        });
        if (!o) { await sleep(300); continue; }
        const side = o.x < o.w / 2 ? 1 : -1;
        const rad = (ANGLES[(attempt * 3 + i) % ANGLES.length] * Math.PI) / 180;
        const y0 = box.y + box.height * 0.6;
        await touchSwipe(cdp, cx, y0, cx + side * Math.cos(rad) * 140, y0 - Math.sin(rad) * 140);
        await sleep(700);
        impacts = await page.evaluate(() => window.__events.filter((e) => e.type === "Impact").length);
        if (impacts > 0 && !shotDuringRun) { await shot("2-ascenso"); shotDuringRun = true; }
      }
    }
    const score = await page.evaluate(() => window.__cebolla.core.snapshot().run?.score ?? 0);
    check(impacts > 0, `ningún impacto con gestos táctiles (score=${score})`);
    results.push(`partida táctil: ${impacts} impactos, score ${score}`);

    // Abandona (o cierra el resultado) y recorre las pantallas.
    if ((await status()) === "Playing") {
      await page.locator('[data-action="abandon"]').tap();
      await page.locator('dialog [data-action="confirm"]').tap();
    }
    await page.waitForFunction(() => { const s = window.__cebolla.core.snapshot().run?.status; return s === undefined || s === "GameOver"; }, null, { timeout: 10000 });
    if ((await status()) === "GameOver") await shot("3-resultado");
    const exit = page.locator('[data-action="exit"]:visible');
    if (await exit.count()) await exit.first().tap();
    for (const [n, screen] of [["4", "gym"], ["5", "onions"], ["6", "shop"], ["7", "settings"]]) {
      await page.locator(`[data-go="${screen}"]`).tap();
      await sleep(500);
      check(await page.locator(`[data-screen="${screen}"]`).isVisible(), `no se muestra la pantalla ${screen}`);
      await shot(`${n}-${screen}`);
    }
    results.push("pantallas: gimnasio, cebollas, tienda y ajustes visibles");

    // Guardado en localStorage del origen de la app: sobrevive a recargar.
    const before = await page.evaluate(() => window.__cebolla.core.snapshot().stats.runs);
    await page.evaluate(() => window.dispatchEvent(new Event("pagehide")));
    await page.reload();
    await page.waitForFunction(() => window.__cebolla && window.__cebolla.core, null, { timeout: 15000 });
    const after = await page.evaluate(() => window.__cebolla.core.snapshot().stats.runs);
    check(after === before && after > 0, `el guardado no persiste (${before} -> ${after})`);
    results.push(`guardado: ${after} partidas conservadas tras recargar`);

    check(outside.length === 0, `peticiones fuera del APK: ${outside.join(", ")}`);
    check(errors.length === 0, `errores: ${errors.join(" | ")}`);
    console.log(results.map((r) => `OK   ${r}`).join("\n"));
  } catch (e) {
    await shot("fail").catch(() => {});
    console.log(results.map((r) => `OK   ${r}`).join("\n"));
    console.log(`FAIL ${e.message}`);
    if (errors.length) console.log(errors.join("\n"));
    process.exitCode = 1;
  } finally {
    await browser.close();
  }
})();
