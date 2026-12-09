# Contrato core ↔ frontend

Fuente de verdad del límite entre la **lógica (Rust)** y el **diseño/frontend (TypeScript)**.
Si algo de aquí no basta, **no se cambia unilateralmente**: se pide en `docs/codex/requests.md`.

## Piezas

| Pieza | Ruta | Dueño |
|---|---|---|
| Lógica pura y determinista | `crates/cebolla-core/` | Claude + Sonnet |
| Fachada WASM | `crates/cebolla-wasm/` + `web/src/core/wasm-core.ts` | Claude + Sonnet |
| Tipos del contrato (generados) | `web/src/core/generated/*.ts` (no editar) | generados desde Rust |
| Interfaz del core | `web/src/core/api.ts` (`CoreApi`) | Claude |
| Core simulado para diseñar | `web/src/core/mock-core.ts` | Claude |
| Enchufes del frontend | `web/src/app/contracts.ts`, `web/src/app/camera.ts` | Claude |
| Bucle, entrada, guardado | `web/src/main.ts` | Claude |
| Respaldo jugable | `web/src/debug/` | Claude |
| Renderer final del mundo | `web/src/render/` | **Codex** |
| UI final (pantallas) | `web/src/ui/` | **Codex** |
| Juice / audio | `web/src/fx/` | **Codex** |
| Arte, tokens, iconos | `web/assets/`, `web/public/icons/`, `web/src/app/tokens.*`, `docs/design/` | **Codex** |
| Balance | `assets/balance.toml` | Claude (Codex puede proponer cambios) |

Regenerar los tipos TS tras tocar `view.rs`/`events.rs`/`types.rs`:
`cargo test -p cebolla-core --features ts` (desde la raíz).

## Sistemas de coordenadas
- **Mundo**: metros, `x` a la derecha, `y` hacia **arriba**. `x` jugable en `[0, run.worldWidth]`.
- **Cámara** (`run.camera`): rectángulo visible; `(x, y)` es la esquina **inferior izquierda**. El core
  ajusta `camera.height` con la relación de aspecto que recibe en `setViewport`.
- **Pantalla**: px CSS, `y` hacia abajo. Usar siempre `screenMap(camera, w, h)` de `app/camera.ts`.
- **Puntero**: `main.ts` envía coordenadas locales del canvas en px CSS. El core solo usa el vector
  de deslizamiento (dirección) y un mínimo de `min_swipe_px`.

## Bucle por frame (`main.ts`)
```
core.tick(dt) → events = core.drainEvents() → snap = core.snapshot()
renderer.render(snap, events, dt) → ui.update(snap, events) → fx.handle(events, snap)
```
Autoguardado cada 5 s y al ocultar la página (`localStorage["cebolla.save.v1"]`).
El core calcula la producción offline al crearse (emite `OfflineGains`).

## Reglas que el frontend debe respetar
1. **Leer estado solo del `Snapshot`**; las acciones (`startRun`, `buyLayer`, …) devuelven `boolean`
   y su efecto se ve en el siguiente snapshot/evento. No duplicar reglas de juego en TS.
2. **Activas ≠ reservas** (GDD §03): `run.onions`/`run.activeCount` son simultáneas;
   `run.reserves` esperan y nunca se dibujan como cebollas en el mundo.
3. La **zona perfecta** de la barra (`timing.perfect`) es fija: nunca escalarla visualmente con mejoras.
4. `run === null` ⇒ no hay partida (menús). `run.status`: `StartCannon` → `Playing` → `GameOver`.
5. Eventos = feedback (sonido, partículas, textos). No usarlos como fuente de estado.

## Gesto de lanzamiento (GDD §02)
1. `pointerDown`: el core fija la precisión (`timing.locked`, `run.aim.grade`).
2. `pointerMove`: `run.aim.dir` (unitario, mundo) y `run.aim.valid`.
3. `pointerUp`: si `valid`, se lanzan **todas** las cebollas adheridas en esa dirección (`Launched`).
   Las que vuelan lo ignoran. Sin lanzamiento válido no pasa nada (se puede esperar otro ciclo).

## Snapshot (resumen; ver `web/src/core/generated/Snapshot.ts`)
- `timing`: `phase` [0..1] (0,5 = centro perfecto), semianchos `perfect/excellent/good`, `locked`.
- `run`: cámara, `onions` (pos, vel, capas/máx, estado, normal de la pared), `walls` (segmento
  `a→b`, `halfThickness`, `material`, `styleSeed`), `portals` (`Layers`/`Clone`, `amount`),
  `score`, `height`, `maxHeight`, `material` (actual, siguiente, banda, progreso), `aim`, `multiplier`.
- `wallet`: `ascentPoints` (capas), `launchPoints` (tienda física).
- `onion`: capas compradas, límite de etapa, coste siguiente, renacimiento, reservas.
- `jump`: nivel, XP, `levelsReady`, `multiplier = 1.01^exponent`, renacimientos, `circles` (coords 0..1).
- `cannon`: `shotPhase`, producción.
- `shop`: 4 mejoras (`Power`, `Reach`, `StartImpulse`, `Resistance`) con nivel, coste, efecto.
- `settings`, `stats`.

## Eventos (ver `GameEvent.ts`)
`RunStarted`, `StartCannonFired`, `StartRewardCredited`, `Launched`, `Impact`, `LayerLost`,
`OnionLost`, `LayersPortal`, `Cloned`, `ReserveUsed`, `MaterialChanged`, `RunEnded`, `LayerBought`,
`OnionRebirth`, `JumpReady`, `JumpLevelUp`, `JumpRebirth`, `CircleHit`, `UpgradeBought`, `OfflineGains`.

## Parámetros de URL
`?core=mock|wasm` (por defecto wasm, cae a mock si falla) · `?renderer=debug` · `?ui=debug` ·
`?scene=menu|ascent|clones|lowlayers|gameover|gym|rich|late` (solo mock).
