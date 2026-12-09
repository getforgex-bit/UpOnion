# Informe del simulador de balance (cebolla-sim)

> **Resultados de altura PROVISIONALES**: el generador de mundo actual (`world.rs`) es un marcador simple en el que el bot puede atascarse; las alturas, tiempos por partida y tiros a ciegas deben revalidarse al integrar el generador real. Las cifras de economía de gimnasio/offline no dependen del mundo.

Parámetros: 3 días, 3 sesiones/día, 10 min/sesión, semilla 1, 24 muestras de `best_launch` por tiro. Determinista con la misma semilla.

## Supuestos

- El jugador usa solo la API pública de `Game` (`start_run`, `pointer_*`, `buy_layer`, `onion_rebirth`, `buy_upgrade`, `jump_*`, `save_json`/`Game::new`). `bot::best_launch` (con 24 muestras; el core usa 48 en tests, aquí se reduce por rendimiento) elige la dirección; `timing::grade_at` decide cuándo tocar.
- La categoría objetivo se sortea por perfil; el jugador avanza el tiempo hasta que la barra está en esa categoría y entonces desliza 100 px (con error angular uniforme ±N°). Pausa de reacción uniforme entre tiros.
- Si `best_launch` devuelve `None` el jugador dispara "a ciegas" a 65°/115° hacia el lado contrario; tras 8 tiros ciegos seguidos sin ganar altura abandona la partida (cuenta como atasco).
- Ciclo de vida: sesiones de 10 min en tiempo simulado (60 Hz); entre sesiones se guarda con `save_json`, pasa el tiempo offline (24 h / sesiones − sesión; tope del core 8 h) y se recrea `Game::new(Some(json), ...)`.
- Gasto voraz: nivel de saltos y renacimiento de saltos cuando se puede; capas mientras se pueda; renacimiento de cebollas al llegar al límite; mejora de tienda más barata asequible. Se revisa antes de cada partida y cada ~20 s.

| Perfil | Perfecto | Excelente | Bueno | Deficiente | Ruido | Círculos tocados | Reacción (s) |
|---|---|---|---|---|---|---|---|
| Casual | 10 % | 30 % | 40 % | 20 % | ±8° | 30 % | 0.8–1.5 |
| Medio | 20 % | 40 % | 30 % | 10 % | ±5° | 50 % | 0.6–1.1 |
| Experto | 40 % | 40 % | 15 % | 5 % | ±2° | 80 % | 0.4–0.7 |
| Solo gimnasio | 0 % | 0 % | 0 % | 100 % | ±0° | 80 % | 0.4–0.7 |

(Solo gimnasio nunca asciende; solo gimnasio, cañón y offline. Los círculos de gimnasio se deciden una vez por círculo y se tocan 0,3–0,9 s después de aparecer.)

## Perfil: Casual

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 388 / 388 m | 77 | 256 | 19.7k | 600 | 231 | 18.8k | 112.8k / 1226 | x2.217 | 1520 | 83.1 |
| 2 | 359 / 388 m | 74 | 502 | 37.1k | 601 | 222 | 28.2k | 225.6k / 2110 | x5.996 | 13.3k | 355 |
| 3 | 540 / 540 m | 59 | 1617 | 95.4k | 600 | 177 | 28.2k | 338.4k / 2528 | x10.785 | 10.3k | 7252 |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 80 (N=80) / 0 | 2 | 12 | 2 | 18/15/21/14 | 178 | 790 | 12 | 0 | 30 | 160/550 |
| 2 | 80 (N=180) / 1 | 2 | 17 | 2 | 21/15/25/17 | 116 | 806 | 2 | 0 | 14 | 178/547 |
| 3 | 139 (N=239) / 1 | 3 | 17 | 3 | 22/15/26/19 | 81 | 807 | 0 | 0 | 7 | 164/556 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 5 min
- Primer renacimiento de saltos: 32.0 h (día 2)
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 201 de 210 (duración media 26 s); < 15 s: 51
- `best_launch` sin tiro alcanzable: 14 de 2403 tiros (0.6 %), abandonos por atasco: 0

## Perfil: Medio

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 689 / 689 m | 59 | 578 | 34.1k | 600 | 177 | 18.8k | 112.8k / 2128 | x2.217 | 233 | 29.1 |
| 2 | 635 / 689 m | 56 | 1380 | 77.3k | 600 | 168 | 28.2k | 225.6k / 3732 | x6.056 | 31.3k | 246 |
| 3 | 720 / 720 m | 38 | 4417 | 167.9k | 601 | 114 | 28.2k | 338.4k / 4088 | x10.893 | 18.6k | 7081 |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 80 (N=80) / 0 | 2 | 16 | 2 | 18/15/21/14 | 182 | 969 | 12 | 0 | 15 | 273/549 |
| 2 | 81 (N=181) / 1 | 2 | 19 | 2 | 21/15/25/17 | 115 | 979 | 3 | 0 | 4 | 301/548 |
| 3 | 140 (N=240) / 1 | 3 | 21 | 3 | 22/15/26/19 | 83 | 973 | 1 | 0 | 2 | 273/556 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 4 min
- Primer renacimiento de saltos: 32.0 h (día 2)
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 144 de 153 (duración media 36 s); < 15 s: 21
- `best_launch` sin tiro alcanzable: 16 de 2921 tiros (0.5 %), abandonos por atasco: 0

## Perfil: Experto

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1288 / 1288 m | 28 | 3489 | 97.7k | 600 | 84.0 | 18.8k | 112.8k / 3310 | x2.217 | 17.6k | 1579 |
| 2 | 1385 / 1385 m | 24 | 10.6k | 254.9k | 600 | 72.0 | 28.2k | 225.6k / 5676 | x6.056 | 18.0k | 56.6 |
| 3 | 1193 / 1385 m | 25 | 15.9k | 396.3k | 600 | 72.0 | 28.2k | 338.4k / 6612 | x10.893 | 137.2k | 6849 |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 80 (N=80) / 0 | 2 | 19 | 2 | 17/15/21/14 | 184 | 1205 | 24 | 0 | 2 | 442/549 |
| 2 | 81 (N=181) / 1 | 3 | 22 | 3 | 21/15/25/17 | 134 | 1253 | 5 | 0 | 0 | 451/548 |
| 3 | 140 (N=240) / 1 | 3 | 24 | 3 | 22/15/26/19 | 65 | 1196 | 6 | 0 | 0 | 432/556 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 2 min
- Primer renacimiento de saltos: 32.0 h (día 2)
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 68 de 77 (duración media 70 s); < 15 s: 2
- `best_launch` sin tiro alcanzable: 35 de 3654 tiros (1.0 %), abandonos por atasco: 0

## Perfil: Solo gimnasio

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 / 0 m | 0 | 0.0 | 0.0 | 599 | 0.0 | 18.8k | 112.8k / 3450 | x2.217 | 0.0 | 1494 |
| 2 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 225.6k / 5586 | x6.056 | 0.0 | 4242 |
| 3 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 338.4k / 6552 | x10.893 | 0.0 | 6620 |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 80 (N=80) / 0 | 0 | 3 | 0 | 17/15/21/14 | 147 | 0 | 0 | 0 | 0 | 456/549 |
| 2 | 81 (N=181) / 1 | 0 | 3 | 0 | 21/15/24/17 | 112 | 0 | 0 | 0 | 0 | 458/547 |
| 3 | 140 (N=240) / 1 | 0 | 3 | 0 | 22/15/26/19 | 64 | 0 | 0 | 0 | 0 | 441/556 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: no alcanzado
- Primera mejora de tienda: 1 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: no alcanzado
- Primer renacimiento de saltos: 32.0 h (día 2)
- Días sin ninguna compra posible: ninguno

## Comparación: jugar vs. solo gimnasio (último día)

| Perfil | Altura máx. | Partidas | PA totales | Multiplicador | Saltos nivel/renac. | Etapa | Capas | Tienda total | PL totales (cañón+recompensa+offline) |
|---|---|---|---|---|---|---|---|---|---|
| Casual | 540 m | 210 | 152.3k | xx10 | 139 / 1 | 3 | 17 | 82 | 77.6k |
| Medio | 720 m | 153 | 279.2k | xx10 | 140 / 1 | 3 | 21 | 82 | 77.5k |
| Experto | 1385 m | 77 | 748.8k | xx10 | 140 / 1 | 3 | 24 | 82 | 77.2k |
| Solo gimnasio | 0 m | 0 | 0.0 | xx10 | 140 / 1 | 0 | 3 | 82 | 77.0k |

El perfil solo gimnasio termina con altura 0 m, 0 puntos de ascenso, 3 capas y etapa 0: **el gimnasio no sustituye jugar** en lo que respecta a cebollas y altura. Sí acumula multiplicador (x10.893) y mejoras de tienda (82 niveles) sin jugar, que solo tienen valor al ascender.

## Recomendaciones de balance

(Propuestas; `assets/balance.toml` NO se ha modificado.)

### Hallazgos de esta ejecución

- **La XP de la máquina de saltos es casi toda offline**: en solo gimnasio, 97.7 % de la XP viene del tiempo offline y 2.3 % de los círculos (el resto, saltos automáticos online). Tocar círculos apenas cambia nada.
- **Los puntos de lanzamiento también son casi todos offline**: 97.7 % offline frente a 2.3 % del cañón online y la recompensa de inicio. La recompensa de 3 PL por partida es irrelevante.
- **El multiplicador no distingue entre jugar y no jugar**: x10.893 en solo gimnasio frente a los perfiles que juegan (tabla de comparación). Lo que diferencia al que juega son los puntos de ascenso, las capas y la altura.
- Casual: 51 de 201 partidas terminan en < 15 s (25 %); el día 1: 30 de 77.
- Medio: 21 de 144 partidas terminan en < 15 s (15 %); el día 1: 15 de 59.
- Experto: 2 de 68 partidas terminan en < 15 s (3 %); el día 1: 2 de 28.

### Cambios propuestos a `assets/balance.toml`

Medidos con `--days 30 --seed 1` (todos los perfiles). El conjunto completo está en `docs/balance/balance-propuesto.toml` y se puede reevaluar con `--balance`.

| Clave | Actual → propuesto | Motivo | Efecto esperado (medido) |
|---|---|---|---|
| `jump.multiplier_base` | 1.01 → 1.004 | M = base^N con N persistente y XP doble por renacimiento crece sin freno: con 1.01 el multiplicador llega a x171 en 7 días, x1e9 en 21 y ~x1e48 en 30 (todos los perfiles). | x2.2 a 7 días, x2.9 a 14, x7 a 30; sigue siendo visible sin romper la escala de puntos. |
| `jump.base_xp_per_jump` | 2.0 → 1.0 | El nivel 100 se alcanza en el primer periodo offline (XP offline 113k el día 1 frente a ~20k necesarios). | Primer renacimiento de saltos pasa de 32 h a 96-104 h (día 4-5). |
| `jump.rebirth_xp_factor` | 2.0 → 1.5 | Con factor 2 cada renacimiento duplica la velocidad de la máquina y desboca N. | Ritmo de ~2-3 renacimientos de saltos en 30 días en lugar de 14-15. |
| `jump.circle_xp_mult` / `jump.golden_xp_mult` | 3.0 → 12.0 / 10.0 → 40.0 | Los círculos aportan < 2 % de la XP: ignorarlos no cuesta nada. El gimnasio debe recompensar la atención. | Los círculos pasan a ~5-12 % de la XP (aún secundarios; ver petición de API offline.efficiency). |
| `offline.max_hours` | 8.0 → 4.0 | Con 3 sesiones/día cada hueco offline llega al tope: 97 % de la producción es offline y no depende del jugador. | Reduce a la mitad XP y PL offline; la tienda de lanzamiento deja de agotarse en el día 1. |
| `onion.start_layers` | 3 → 4 | El día 1 el casual pierde 30 de 77 partidas en < 15 s: con 3 capas y sin reservas muere tras ~5 impactos. | Menos abandonos tempranos (casual, 30 días: 112 de 1505 partidas < 15 s); el día 1 sigue siendo duro (16 de 45). |
| `timing.keep_layer_chance` | [1.0, 0.75, 0.25, 0.0] → [1.0, 0.9, 0.6, 0.3] | La pérdida esperada de capa por impacto del casual es 0.58 (casi una capa cada dos impactos). | Pérdida esperada ~0.33; la precisión sigue importando (perfecto 1.0 frente a deficiente 0.3). |
| `onion.start_reserves` | 0 → 1 | Las reservas son lo que más alarga las partidas: retrasar el primer renacimiento sin reservas disparó las partidas < 15 s del casual (112 → 479 de ~2000). | Con start_reserves = 1 el casual vuelve a 112 de 1505 aunque el primer renacimiento llegue más tarde. |
| `onion.stage_cap_base` | 10 → 16 | El primer renacimiento de cebollas llega a los 2-5 min (ya en la primera sesión): no hay etapa 0 que jugar. | Primer renacimiento: casual 16 h, medio 8 h, experto 10 min. |
| `shop.reach` `per_level` / `max_level` | 0.06 / 15 → 0.04 / 25 | Alcance se agota el día 1 (15/15) y deja de ser un sumidero de PL. | Mismo techo de efecto (~0.36 de arrastre) repartido en más niveles; sigue activo toda la semana. |
| `shop.resistance` `per_level` / `max_level` | 0.03 / 20 → 0.02 / 30 | Resistencia se agota el día 4-5; los PL sobrantes no tienen destino. | Mismo techo (60 % menos de pérdida de capa) con más niveles. |

Efecto global de la propuesta (30 días): el multiplicador ya no es explosivo (x7), solo gimnasio sigue en 0 m, 0 PA y etapa 0 (el gimnasio no sustituye el ascenso) y el experto sube a etapa 3-5 frente a la etapa 3 del casual.

### Peticiones de API al core (no implementadas)

- `offline.efficiency` (fracción, p. ej. 0.25) aplicada a la XP de saltos offline: con `max_hours` se reduce el tope, pero solo un factor de eficiencia permite que el tiempo online (círculos, cañón) pese de verdad frente al offline.
- Exponer en `Game` o en los eventos el origen de los puntos de lanzamiento (cañón / recompensa / offline) para no inferirlo por diferencia de cartera.
- Un indicador público del número de tiros a ciegas/atascos no es necesario: se cuenta aquí con `best_launch`.

### Avisos

- Alturas y duración de partida son provisionales hasta integrar el generador de mundo real.
- Los perfiles son supuestos, no datos de jugadores reales: validar con playtest.
- Con un único perfil de gasto voraz no se exploran estrategias alternativas (p. ej. no renacer).

