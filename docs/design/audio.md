# Sonido y vibración de Proyecto Cebolla

Los efectos traducen los eventos del core a gestos sonoros breves, con susurros de papel, toques de lápiz y notas de baja intensidad. WebAudio sintetiza toda la señal en el dispositivo con osciladores sinusoidales o triangulares y un búfer mono de ruido blanco filtrado. El contexto se abre con la primera interacción real del usuario.

## Síntesis por evento

Las frecuencias de la tabla se expresan en Hz y las duraciones en ms. Una flecha entre frecuencias indica un barrido. En los motivos de varias notas, los números entre paréntesis indican el retardo de la entrada respecto al comienzo del efecto. Las ganancias de pico de cada voz se definen en `web/src/fx/sounds.ts`.

| Evento | Sonido y parámetros | Vibración |
| --- | --- | --- |
| `Launched` | Whoosh con ruido de material de 107 ms y seno ascendente de 96 ms, del 64 % al 100 % del tono de precisión. Deficiente / bueno / excelente / perfecto terminan en 190 / 247 / 294 / 392 Hz. | — |
| `Impact` | Golpe de papel de 51 ms y triángulo de 73 ms que cae a 83 Hz desde 123 / 145 / 173 Hz según la precisión. En perfecto, ruido de 49 ms, triángulo 196 → 119 Hz de 65 ms y acorde de 523 Hz / 103 ms y 784 Hz / 106 ms (10 ms). | 12 ms en perfecto |
| `LayerLost` | Rasgado en dos pulsos de ruido, 2420 Hz / Q 0,95 / 91 ms y 1480 Hz / Q 1,1 / 62 ms (24 ms). | 22 ms |
| `OnionLost` | Triángulo descendente de 144 → 58 Hz de 148 ms y soplo de 710 Hz / Q 0,85 / 99 ms. | 20 ms, pausa de 25 ms, 18 ms |
| `LayersPortal` | Dos senos claros de 392 → 395 Hz / 82 ms y 587 → 590 Hz / 104 ms (36 ms). | — |
| `Cloned` | Tres ecos sinusoidales de 330 → 340 Hz / 63 ms, 440 → 450 Hz / 78 ms (38 ms) y 660 → 663 Hz / 100 ms (72 ms). | — |
| `ReserveUsed` | Respuesta ascendente de triángulo de 247 → 294 Hz / 98 ms y seno de 392 Hz / 114 ms (55 ms). | — |
| `MaterialChanged` | Roce de 159 ms con el filtro del material de destino. A los 22 ms entra un triángulo de 122 ms que barre del 24 % al 18 % de la frecuencia del filtro. | — |
| `StartCannonFired` | Soplido de 570 Hz / Q 0,9 / 130 ms con triángulo ascendente de 104 → 218 Hz de 146 ms. | — |
| `RunEnded` | Dos senos descendentes de 330 → 306 Hz / 116 ms y 247 → 219 Hz / 148 ms (80 ms). | — |
| `CircleHit` | Toque triangular de 520 → 390 Hz de 75 ms. En dorado suenan dos senos de 659 Hz / 115 ms y 988 → 990 Hz / 140 ms (30 ms). | — |
| `JumpReady` | Aviso sinusoidal de 428 → 440 Hz de 82 ms. | — |
| `JumpLevelUp` | Dos senos de 330 Hz / 83 ms y 495 → 498 Hz / 107 ms (48 ms). | — |
| `JumpRebirth` | Tres senos de 330 Hz / 120 ms, 494 Hz / 129 ms (54 ms) y 659 Hz / 150 ms (105 ms). | — |
| `UpgradeBought` | Marca de lápiz de 1340 Hz / Q 2,4 / 33 ms seguida de un triángulo de 277 → 304 Hz / 82 ms (17 ms). | — |
| `LayerBought` | Roce de 2110 Hz / Q 0,9 / 53 ms y seno de 440 → 450 Hz / 88 ms (25 ms). | — |
| `OnionRebirth` | Triángulo de 262 Hz / 141 ms seguido de senos de 392 Hz / 133 ms (54 ms) y 523 Hz / 150 ms (108 ms). | — |
| `OfflineGains` | Dos senos de 349 Hz / 100 ms y 523 Hz / 127 ms (63 ms). Si llega antes del primer toque con sonido activado, se reproduce al desbloquear el contexto. | — |
| `RunStarted`, `StartRewardCredited` | Silencio. El efecto de inicio se asocia al disparo del cañón. | — |

El ruido de `Launched` e `Impact` usa el material actual del snapshot. Cada familia emplea un filtro paso banda que también identifica un cambio hacia ese soporte.

| Familia | Materiales del core | Centro | Q |
| --- | --- | ---: | ---: |
| Papel | `ToiletPaper`, `WhitePaper`, `RuledPaper`, `DoubleRuled`, `GridPaper`, `GraphPaper`, `Kraft`, `Watercolor` | 1750 | 0,85 |
| Cartón | `Corrugated`, `Cardstock` | 830 | 1,25 |
| Corcho | `Cork` | 530 | 1,65 |
| Lienzo | `Canvas` | 1250 | 0,62 |
| Madera | `Wood` | 1030 | 3,1 |

## Mezcla y ajustes

- Cada voz tiene un ataque lineal del 18 % de su duración, con un máximo de 14 ms, y decae exponencialmente durante el resto. Las voces se desconectan al terminar y reutilizan el mismo búfer de ruido de un segundo.
- Se agrupan los eventos del mismo tipo por frame. Los impactos conservan el mejor grado y los círculos favorecen el dorado. Se admiten hasta seis voces simultáneas, incluidas las entradas programadas. Los efectos se priorizan por tipo y se omiten si no caben en el presupuesto. Tras un impacto, hay 65 ms de espera para otro de precisión igual o menor.
- La ganancia general es 0,65. Un compresor de umbral −15 dB, relación 4:1, ataque de 3 ms y recuperación de 80 ms suaviza la suma. La cantidad de clones no escala la ganancia.
- El ajuste de sonido silencia la salida y detiene las voces activas. La vibración respeta su propio ajuste y, si el dispositivo ofrece la API, solo ejecuta el patrón de mayor prioridad por frame. La espera de 120 ms entre patrones se puede interrumpir por un patrón de mayor prioridad.
- Al perder una cebolla, el lienzo se desplaza horizontalmente hasta 1,5 px durante 150 ms. El desplazamiento se desactiva con `prefers-reduced-motion`. Si falta WebAudio o vibración, el juego sigue funcionando sin esa señal.
