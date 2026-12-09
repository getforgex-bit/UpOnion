# UpOnion — Proyecto Cebolla

Juego móvil 2D, offline y de un dedo: una cebolla en corte asciende lanzándose de pared en pared
(GDD: `docs/GDD-v0.1.pdf`). Lógica en **Rust** (compilada a WebAssembly) y frontend web instalable como **PWA**.

## Estructura
- `crates/cebolla-core/` — lógica pura y determinista (física, timing, mundo, economía, gimnasio, guardado).
- `crates/cebolla-wasm/` — fachada wasm-bindgen del core. `crates/cebolla-sim/` — simulador de jugadores para el balance.
- `android/` — envoltorio Android mínimo (una Activity con WebView, sin Gradle) para generar el APK.
- `assets/balance.toml` — todos los parámetros de balance (los "SUPUESTO" no están cerrados en el GDD).
- `web/` — Vite + TypeScript. `src/core` (contrato + mock), `src/render`, `src/ui` y `src/fx` (diseño de Codex: cuaderno artesanal), `src/debug` (respaldo).
- `docs/CONTRACT.md` — límite core ↔ frontend. `docs/decisions/` — decisiones. `docs/codex/` — prompts para Codex.

## Desarrollo
```
cargo test --workspace                         # tests de lógica
cargo test -p cebolla-core --features ts       # regenera tipos TS del contrato
cd web && npm install && npm run dev           # http://localhost:5173/?core=mock
```

## Balance
```
cargo run --release -p cebolla-sim -- --days 30 --out /tmp/informe.md          # balance actual
cargo run --release -p cebolla-sim -- --days 30 --balance otra.toml --out /tmp/b.md  # comparar propuestas
```
Informes y decisiones en `docs/balance/` y D-20 (`docs/decisions/decisiones.md`).

## APK Android (pruebas)
```
scripts/setup-android-sdk.sh   # una vez: plataforma 35 + build-tools 35 desde dl.google.com (SHA-1 verificado)
scripts/build-apk.sh           # WASM + web + APK firmado en target/android/cebolla-<versión>-<build>.apk
cd web && npm run e2e:apk      # prueba la web tal como la sirve el APK (origen, MIME, gestos táctiles)
```
- Requiere JDK 17+ y acceso a `dl.google.com`. Mínimo Android 7.0 (API 24); destino API 35.
- Se firma con un keystore **de pruebas** (`~/.android/cebolla-debug.keystore`, fuera del repo). Para instalar
  un APK nuevo encima del anterior hace falta el mismo keystore; si cambia, desinstala primero (se pierde el guardado).
- No es una build de tienda: para Google Play se empaquetará con un proyecto Gradle/Capacitor y firma de publicación (D-21).

