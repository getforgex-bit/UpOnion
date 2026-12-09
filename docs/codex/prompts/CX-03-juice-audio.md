# CX-03 — Juice: sonido, vibración y feedback

> Pega este documento completo en Codex. Repo: `getforgex-bit/UpOnion`.
> Rama base: `ccr-0becd2d1-6ljq2l`. **Rama de entrega: `codex/cx-03-juice`.**
> Puede ejecutarse en paralelo con CX-01 y CX-02 (carpetas distintas).

## Contexto
"Proyecto Cebolla" (GDD en `docs/GDD-v0.1.pdf`): juego móvil 2D, offline y de un dedo, con estética de
cuaderno artesanal. Pilar del diseño: **relajación** ("estética artesanal", sesiones cortas sin estrés) y
**habilidad** (timing de cada lanzamiento). GDD §07: "Cada material tiene textura, sonidos, partículas y
estilo de trazo propio… Texturas suaves, sonidos breves, partículas discretas y vibración opcional."

La lógica está en Rust y emite **eventos** por frame (`GameEvent`). Tú conviertes esos eventos en sonido,
vibración y pequeños efectos de pantalla. No implementes reglas de juego.

## Lee primero
- `docs/CONTRACT.md` y `web/src/core/generated/GameEvent.ts` (todos los eventos y sus campos).
- `web/src/fx/index.ts` (interfaz `FxModule { handle(events, snap) }` que `main.ts` ya llama cada frame).
- `web/src/core/generated/Snapshot.ts` (`snap.settings.sound`, `snap.settings.vibration`, `snap.run.material`).

## Ejecutar
```
cd web && npm install && npm run dev
# http://localhost:5173/?core=mock&scene=ascent   (pulsa la UI de depuración y lanza con un gesto)
```

## Entregables
1. `web/src/fx/` implementando `createFx(): FxModule` (sustituye el stub):
   - **Audio 100 % sintetizado con WebAudio** (osciladores, ruido filtrado, envolventes): sin ficheros de audio de
     terceros ni red. Sonidos breves y suaves, con personalidad de papel/lápiz:
     `Launched` (whoosh de papel; tono según `grade`), `Impact` (golpe sordo sobre papel; la precisión se nota:
     perfecto = acorde brillante corto), `LayerLost` (rasgado de papel), `OnionLost`, `LayersPortal`,
     `Cloned`, `ReserveUsed`, `MaterialChanged` (variación del timbre por material: papel, cartón, corcho,
     lienzo, madera), `StartCannonFired`, `RunEnded`, y del gimnasio `CircleHit` (dorado distinto),
     `JumpReady`, `JumpLevelUp`, `JumpRebirth`, `UpgradeBought`, `LayerBought`, `OnionRebirth`, `OfflineGains`.
   - Agrupa ráfagas: con 16–32 clones pueden llegar muchos `Impact` en el mismo frame; limita voces
     simultáneas (p. ej. máx. 6) y mezcla para que no sature ni suba el volumen.
   - El `AudioContext` se crea/reanuda en el primer gesto del usuario (política de autoplay móvil).
   - **Vibración opcional** (`navigator.vibrate`, si existe): patrones muy cortos para `Impact` perfecto,
     `LayerLost`, `OnionLost`. Respeta `snap.settings.vibration`.
   - Respeta `snap.settings.sound` (silencio total) y `prefers-reduced-motion` para efectos visuales.
   - Opcional: un pequeño "screen shake" en CSS sobre `#world` al perder una cebolla (desactivado con reduced-motion).
2. `docs/design/audio.md`: tabla evento → sonido/vibración, con los parámetros de síntesis.

## Criterios de aceptación
- `cd web && npm run build` pasa (TypeScript estricto).
- Sin dependencias nuevas, sin recursos de red, sin ficheros de audio externos.
- Sin errores en consola si WebAudio o `vibrate` no existen (degradación silenciosa).
- Coste por frame despreciable (nada de crear nodos sin liberar; reutiliza buffers de ruido).
- Escuchado en el mock: lanzar, impactar, perder capa, clonar (escena `clones`) y gimnasio.

## No toques
Todo lo que no sea `web/src/fx/**` y `docs/design/audio.md`. En particular `web/src/main.ts`,
`web/src/core/**`, `web/src/render/**`, `web/src/ui/**`, `crates/**`. Si necesitas un dato nuevo en eventos,
descríbelo en `docs/codex/requests.md`.
