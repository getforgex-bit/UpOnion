# CX-01 — Dirección de arte y renderer del mundo

> Pega este documento completo en Codex. Repo: `getforgex-bit/UpOnion`.
> Rama base: `ccr-0becd2d1-6ljq2l`. **Rama de entrega: `codex/cx-01-arte`.**

## Contexto
"Proyecto Cebolla" es un juego móvil 2D, offline y de un dedo (GDD completo en `docs/GDD-v0.1.pdf`).
Una cebolla vista en **corte** (núcleo + capas concéntricas visibles) se lanza de pared en pared
ascendiendo sin fin; se adhiere al impactar y puede desprender una capa. Hay portales que recuperan
capas (`Layers`) y portales que duplican cebollas (`Clone`, ×2). Estética: **cuaderno artesanal**:
trazos de lápiz y tinta, papel rasgado, texturas de materiales físicos, todo dibujado a mano y original.
El mundo cambia de soporte con la altura en este **orden fijo** (GDD §07):

1 Papel higiénico · 2 Papel blanco · 3 Papel rayado · 4 Doble raya · 5 Cuadriculado · 6 Milimetrado ·
7 Papel kraft · 8 Cartón corrugado · 9 Cartulina · 10 Papel de acuarela · 11 Corcho · 12 Lienzo · 13 Madera
(después, mezcla aleatoria). Cada material tiene textura y estilo de trazo propio; el papel se rasga
o revela el siguiente soporte. El lienzo admite pinceladas/salpicaduras; la madera, grabados.

La **lógica está en Rust** (otro equipo) y expone un `Snapshot` por frame. Tú haces el **diseño visual
y el renderer**. No implementes reglas de juego en TypeScript.

## Lee primero
- `docs/CONTRACT.md` (límites, coordenadas, reglas para el frontend).
- `web/src/app/contracts.ts` → implementa `CreateRenderer` / `WorldRenderer`.
- `web/src/app/camera.ts` → usa `screenMap()` para mundo↔pantalla.
- `web/src/core/generated/` → tipos (`Snapshot`, `RunView`, `OnionView`, `WallView`, `PortalView`, `GameEvent`).
- `web/src/debug/debug-renderer.ts` → respaldo de referencia (formas simples).
- `web/src/app/tokens.ts|css` → paleta semilla del GDD (puedes refinarla; eres su dueño).

## Ejecutar
```
cd web && npm install && npm run dev
# http://localhost:5173/?core=mock&scene=ascent   (también: clones, lowlayers, gameover, late)
```
El core simulado (`?core=mock`) genera paredes, portales, clones, capas y eventos plausibles.

## Entregables
1. **Guía de estilo** `docs/design/style-guide.md`: paleta final, tipografía (offline: fuentes del sistema o
   woff2 auto-alojadas con licencia OFL en `web/assets/fonts/` + LICENSE), grosor y jitter de trazo,
   reglas para los 13 materiales, iconografía, motion (incluye `prefers-reduced-motion`).
2. **Sprites/arte** en `web/assets/` (SVG preferido, originales, sin recursos de terceros):
   cebolla en corte (núcleo + hasta ~20 capas; generable por código), tira de capa que se desprende,
   paredes (trazo de tinta / recorte de papel con bordes irregulares, variante por material), portal
   de capas y portal ×2 (legibles y distintos a simple vista), cañón de inicio, fondos/texturas de los
   13 materiales (tileables o procedurales en canvas).
3. **Iconos PWA** en `web/public/icons/`: 192, 512 y 512 *maskable* (PNG), más `favicon.svg`.
4. **Renderer** en `web/src/render/` exportando `createRenderer: CreateRenderer` desde `index.ts`
   (sustituye la línea que hoy reexporta el debug renderer). Debe dibujar:
   - fondo del material actual y **transición** al siguiente según `run.material.progress`/`MaterialChanged`
     (papel que se rasga o revela el siguiente soporte);
   - paredes a partir de `a`, `b`, `halfThickness`, con trazo "a mano" estable por `styleSeed`;
   - portales por tipo con su `amount`;
   - cada cebolla con **tantos anillos como `layers`** sobre su `maxLayers`, orientada hacia fuera de la
     pared (`normal`) cuando está adherida; estado `Starting` (sale del cañón);
   - **feedback de eventos**: `LayerLost` (tira de papel que se desprende), `Impact` (texto flotante con
     puntos y color por precisión), `Cloned`, `LayersPortal`, `OnionLost`, `ReserveUsed`;
   - **guía de puntería** cuando `run.aim?.valid` (dirección desde cada cebolla adherida, color por `aim.grade`).
   - Si `snap.run === null`, un fondo de papel neutro.

## Criterios de aceptación
- `cd web && npm run build` pasa (TypeScript estricto, sin errores).
- 60 fps estables en móvil de gama media con la escena `?scene=clones` (8 cebollas) y fluido con 32:
  pre-renderiza sprites en `OffscreenCanvas`/canvas caché; nada de filtros caros por frame; respeta `dpr`.
- Sin dependencias nuevas de runtime (si alguna es imprescindible, justifícala en el PR).
- Funciona 100 % offline (nada cargado desde CDN).
- Las cebollas **activas** son claramente distinguibles entre sí; la zona perfecta de la barra **no** es asunto
  del renderer (la barra la dibuja la UI, CX-02).
- Arte original, coherente con el boceto del GDD; nada que imite otro juego existente.
- Capturas en `docs/design/screens/` de las escenas `ascent`, `clones`, `lowlayers`, `late` (viewport 412×915).

## No toques
`crates/**`, `assets/balance.toml`, `web/src/core/**`, `web/src/main.ts`, `web/src/app/contracts.ts`,
`web/src/app/camera.ts`, `web/src/debug/**`, `web/src/ui/**` (es de CX-02, en paralelo).
Si necesitas datos que el snapshot no da, descríbelos en `docs/codex/requests.md`.

## Convenciones
Identificadores en inglés; comentarios y textos visibles en español. Un commit por bloque lógico.
