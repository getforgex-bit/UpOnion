# UpOnion — Proyecto Cebolla

Juego móvil 2D, offline y de un dedo: una cebolla en corte asciende lanzándose de pared en pared
(GDD: `docs/GDD-v0.1.pdf`). Lógica en **Rust** (compilada a WebAssembly) y frontend web instalable como **PWA**.

## Estructura
- `crates/cebolla-core/` — lógica pura y determinista (física, timing, mundo, economía, gimnasio, guardado).
- `assets/balance.toml` — todos los parámetros de balance (los "SUPUESTO" no están cerrados en el GDD).
- `web/` — Vite + TypeScript. `src/core` (contrato + mock), `src/render` y `src/ui` (diseño, Codex), `src/debug` (respaldo).
- `docs/CONTRACT.md` — límite core ↔ frontend. `docs/decisions/` — decisiones. `docs/codex/` — prompts para Codex.

## Desarrollo
```
cargo test --workspace                         # tests de lógica
cargo test -p cebolla-core --features ts       # regenera tipos TS del contrato
cd web && npm install && npm run dev           # http://localhost:5173/?core=mock
```
