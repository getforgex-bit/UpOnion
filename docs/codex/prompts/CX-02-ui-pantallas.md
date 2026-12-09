# CX-02 — UI y pantallas

> Pega este documento completo en Codex. Repo: `getforgex-bit/UpOnion`.
> Rama base: `ccr-0becd2d1-6ljq2l`. **Rama de entrega: `codex/cx-02-ui`.**

## Contexto
"Proyecto Cebolla" es un juego móvil 2D, offline y de un dedo (GDD en `docs/GDD-v0.1.pdf`): ascenso
vertical con barra de precisión, capas, portales, clones y reservas; un **gimnasio** con dos máquinas
(máquina de saltos → multiplicador general; cañón → puntos de lanzamiento), una **tienda de
lanzamiento** (Potencia, Alcance, Impulso inicial, Resistencia) y **dos renacimientos independientes**
(cebollas y multiplicador). Estética de cuaderno artesanal (lápiz, tinta, papel). Sesiones cortas,
progresión comprensible y recompensas visibles.

La **lógica está en Rust** y expone un `Snapshot` por frame; tú haces las **pantallas y el HUD** en
DOM/CSS sobre el canvas del mundo. No implementes reglas en TypeScript: lee el estado del snapshot y
llama a las acciones de `core` (devuelven `boolean`).

## Lee primero
- `docs/CONTRACT.md` (reglas para el frontend; muy importante: **activas ≠ reservas**).
- `web/src/app/contracts.ts` → implementa `CreateUI` / `UIModule` / `UIContext`.
- `web/src/core/api.ts` (acciones) y `web/src/core/generated/` (tipos del snapshot y eventos).
- `web/src/debug/debug-ui.ts` → respaldo funcional de referencia (feo a propósito).
- `web/src/app/tokens.css` → variables de diseño (las define CX-01 en paralelo; **úsalas, no las edites**).

## Ejecutar
```
cd web && npm install && npm run dev
# http://localhost:5173/?core=mock             (menú)
# ?core=mock&scene=ascent | clones | gameover | gym | rich | lowlayers
```

## Pantallas (navegación del GDD §01; nombres finales aún no definidos)
1. **Ascenso (HUD)**: barra de precisión oscilante (`timing.phase`, zonas por semiancho, indicador
   bloqueado con `timing.locked`; la **zona perfecta nunca cambia de tamaño**), puntos de la partida,
   altura y material actual, multiplicador, **cebollas activas** y **reservas** con iconografía claramente
   distinta, capas de la cebolla líder. Estados: cañón de inicio, jugando, fin de partida (resumen con
   puntos/altura y botones "Otra vez" / "Salir"). Botón de pausa/abandonar discreto.
2. **Gimnasio**: máquina de saltos (trampolín animado con `jump.jumpPhase`, barra de XP, nivel/límite,
   botón **Mejorar** con `levelsReady`, **círculos que se encogen** usando `jump.circles` — coords 0..1 y
   `scale` 1→0, variante dorada — tocables con `core.jumpTapCircle(id)`; renacimiento del multiplicador con
   explicación de qué se reinicia y qué se gana). Cañón de entrenamiento animado con `cannon.shotPhase`.
3. **Cebollas**: capas máximas vs límite de etapa, comprar capa (`buyLayer`), renacimiento de cebollas
   (`onionRebirth`) con explicación (reinicia capas compradas, +1 reserva, sube el límite).
4. **Tienda de lanzamiento**: las 4 mejoras de `snap.shop` con nivel, efecto actual → siguiente y coste en
   puntos de lanzamiento (`buyUpgrade`). Texto: la Resistencia reduce la probabilidad de perder capas y
   **no** cambia la zona perfecta.
5. **Ajustes**: sonido, vibración (`setSettings`), borrar progreso con confirmación (`resetProgress`),
   créditos/versión.
- Monedas siempre visibles donde importan: puntos de ascenso (capas) y de lanzamiento (tienda).
- Feedback por eventos: `OfflineGains` (modal "mientras no estabas…"), `JumpReady`, `LayerBought`,
  `OnionRebirth`, `JumpLevelUp`, `JumpRebirth`, `UpgradeBought`, `RunEnded`.
- Fuera del ascenso usa `ctx.setWorldVisible(false)`.

## Criterios de aceptación
- `cd web && npm run build` pasa (TypeScript estricto).
- `web/src/ui/index.ts` exporta `createUI: CreateUI` (sustituye el reexport del debug).
- Usable con **un pulgar** en 360×640 a 430×932: objetivos táctiles ≥ 44 px, safe areas (`env(safe-area-inset-*)`),
  sin scroll accidental; la zona central del canvas queda libre para el gesto de lanzamiento.
- `root` tiene `pointer-events:none`: activa `pointer-events:auto` solo en controles; durante el ascenso los
  controles no deben capturar el gesto.
- Sin dependencias de runtime nuevas (DOM + CSS + TS). Sin recursos de red. Textos en español.
- Accesible: contraste AA, `aria-label` en botones de icono, respeta `prefers-reduced-motion`.
- No re-renderiza todo el DOM cada frame: actualiza solo lo que cambia.
- Capturas en `docs/design/screens/ui-*.png` de cada pantalla con el mock.

## No toques
`crates/**`, `assets/balance.toml`, `web/src/core/**`, `web/src/main.ts`, `web/src/app/**`,
`web/src/debug/**`, `web/src/render/**` y `web/assets/**` (son de CX-01, en paralelo). Si necesitas
datos que el snapshot no da, descríbelos en `docs/codex/requests.md`.

## Convenciones
Identificadores en inglés; comentarios y textos visibles en español. CSS propio en `web/src/ui/` (importado
desde `ui/index.ts`). Un commit por bloque lógico.
