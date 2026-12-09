import { createHash } from "node:crypto";
import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { defineConfig, type Plugin, type ResolvedConfig } from "vite";

/** Lista recursivamente los ficheros de `dir` (rutas relativas con `/`). */
function listFiles(dir: string, root = dir): string[] {
  return readdirSync(dir).flatMap((name) => {
    const full = join(dir, name);
    return statSync(full).isDirectory() ? listFiles(full, root) : [relative(root, full).split(sep).join("/")];
  });
}

/**
 * Service worker sin dependencias: tras el build escribe `dist/sw.js` con todos los
 * ficheros emitidos (incluidos los de public/) para precachearlos en `install`.
 */
function offlineServiceWorker(): Plugin {
  let config: ResolvedConfig;
  return {
    name: "cebolla-offline-sw",
    apply: "build",
    configResolved(c) {
      config = c;
    },
    closeBundle() {
      const outDir = join(config.root, config.build.outDir);
      const files = listFiles(outDir).filter((f) => f !== "sw.js").sort();
      const hash = createHash("sha256");
      for (const f of files) hash.update(f).update(readFileSync(join(outDir, f)));
      const version = hash.digest("hex").slice(0, 12);
      const precache = ["./", ...files.map((f) => `./${f}`)];
      writeFileSync(join(outDir, "sw.js"), swSource(version, precache));
    },
  };
}

function swSource(version: string, precache: string[]): string {
  return `// Generado por vite.config.ts: no editar.
const CACHE = "cebolla-${version}";
const PRECACHE = ${JSON.stringify(precache, null, 2)};

self.addEventListener("install", (event) => {
  event.waitUntil(
    caches.open(CACHE)
      .then((cache) => cache.addAll(PRECACHE.map((u) => new Request(u, { cache: "reload" }))))
      .then(() => self.skipWaiting()),
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => k.startsWith("cebolla-") && k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim()),
  );
});

self.addEventListener("fetch", (event) => {
  const req = event.request;
  if (req.method !== "GET" || new URL(req.url).origin !== self.location.origin) return;
  if (req.mode === "navigate") {
    // Red primero; sin conexion, el index precacheado (ignora ?core=... etc.).
    event.respondWith(
      fetch(req).catch(() =>
        caches.match(req, { ignoreSearch: true, ignoreVary: true }).then((r) => r || caches.match(new URL("./", self.registration.scope).href, { ignoreSearch: true, ignoreVary: true })),
      ),
    );
    return;
  }
  // Recursos: cache primero, con red como respaldo (y se guarda lo nuevo).
  event.respondWith(
    caches.match(req, { ignoreVary: true }).then(
      (hit) =>
        hit ||
        fetch(req).then((res) => {
          if (res.ok) {
            const copy = res.clone();
            caches.open(CACHE).then((c) => c.put(req, copy));
          }
          return res;
        }),
    ),
  );
});
`;
}

export default defineConfig({
  base: "./",
  build: { target: "es2022", assetsInlineLimit: 0 },
  server: { port: 5173 },
  plugins: [offlineServiceWorker()],
});
