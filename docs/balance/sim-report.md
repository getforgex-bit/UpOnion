# Informe del simulador de balance (cebolla-sim)

> Simulación con el generador de mundo real (`world.rs`, alcanzabilidad garantizada) y el balance indicado. Los perfiles son supuestos, no datos de jugadores: las cifras orientan el balance, no lo validan.

Parámetros: 3 días, 3 sesiones/día, 10 min/sesión, semilla 1, 24 muestras de `best_launch` por tiro. Determinista con la misma semilla.

## Supuestos

- El jugador usa solo la API pública de `Game` (`start_run`, `pointer_*`, `buy_layer`, `onion_rebirth`, `buy_upgrade`, `jump_*`, `save_json`/`Game::new`). `bot::best_launch` (con 24 muestras; el core usa 48 en tests, aquí se reduce por rendimiento) elige la dirección; `timing::grade_at` decide cuándo tocar.
- La categoría objetivo se sortea por perfil; el jugador avanza el tiempo hasta que la barra está en esa categoría y entonces desliza 100 px (con error angular uniforme ±N°). Pausa de reacción uniforme entre tiros.
- Si `best_launch` devuelve `None` el jugador dispara "a ciegas" a 65°/115° hacia el lado contrario; tras 8 tiros ciegos seguidos sin ganar altura abandona la partida (cuenta como atasco).
- Ciclo de vida: sesiones de 10 min en tiempo simulado (60 Hz); entre sesiones se guarda con `save_json`, pasa el tiempo offline (24 h / sesiones − sesión; tope `offline.max_hours`, rendimiento `offline.efficiency`) y se recrea `Game::new(Some(json), ...)`.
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
| 1 | 251 / 251 m | 73 | 185 | 13.5k | 600 | 219 | 9400 | 28.2k / 2700 | x1.596 | 204 | 63.6 |
| 2 | 362 / 362 m | 59 | 320 | 18.9k | 601 | 174 | 14.1k | 42.3k / 2264 | x1.967 | 117 | 117 |
| 3 | 416 / 416 m | 59 | 378 | 22.3k | 600 | 177 | 14.1k | 42.3k / 2532 | x2.261 | 12.7k | 684 |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 47 (N=47) / 0 | 1 | 8 | 2 | 15/15/18/12 | 124 | 858 | 5 | 0 | 18 | 176/550 |
| 2 | 68 (N=68) / 0 | 1 | 17 | 2 | 18/18/21/15 | 42 | 863 | 4 | 0 | 6 | 163/547 |
| 3 | 82 (N=82) / 0 | 1 | 18 | 2 | 20/19/23/16 | 21 | 857 | 3 | 0 | 6 | 169/557 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 16.2 h (día 1)
- Primer renacimiento de saltos: no alcanzado
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 182 de 191 (duración media 29 s); < 15 s: 30
- `best_launch` sin tiro alcanzable: 12 de 2578 tiros (0.5 %), abandonos por atasco: 0

## Perfil: Medio

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 435 / 435 m | 50 | 449 | 22.5k | 599 | 150 | 9400 | 28.2k / 3936 | x1.612 | 1035 | 686 |
| 2 | 422 / 435 m | 40 | 771 | 30.8k | 601 | 120 | 14.1k | 42.3k / 4008 | x1.987 | 11.3k | 1660 |
| 3 | 490 / 490 m | 48 | 721 | 34.6k | 600 | 144 | 14.1k | 42.3k / 3872 | x2.284 | 9455 | 527 |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 48 (N=48) / 0 | 1 | 15 | 2 | 15/15/17/12 | 131 | 1034 | 7 | 0 | 6 | 265/549 |
| 2 | 69 (N=69) / 0 | 1 | 18 | 2 | 18/18/21/14 | 36 | 1022 | 5 | 0 | 1 | 278/548 |
| 3 | 83 (N=83) / 0 | 1 | 20 | 2 | 20/19/23/16 | 23 | 1007 | 8 | 0 | 5 | 276/556 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 8.1 h (día 1)
- Primer renacimiento de saltos: no alcanzado
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 129 de 138 (duración media 39 s); < 15 s: 12
- `best_launch` sin tiro alcanzable: 20 de 3063 tiros (0.7 %), abandonos por atasco: 0

## Perfil: Experto

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 850 / 850 m | 23 | 2047 | 47.1k | 600 | 69.0 | 9400 | 28.2k / 6844 | x1.645 | 5115 | 606 |
| 2 | 840 / 850 m | 30 | 1913 | 57.4k | 600 | 90.0 | 14.1k | 42.3k / 6368 | x2.027 | 26.0k | 1549 |
| 3 | 949 / 949 m | 24 | 2662 | 63.9k | 600 | 72.0 | 14.1k | 42.3k / 6508 | x2.330 | 13.4k | 344 |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 50 (N=50) / 0 | 1 | 18 | 2 | 15/15/17/12 | 136 | 1311 | 11 | 0 | 0 | 449/550 |
| 2 | 71 (N=71) / 0 | 1 | 20 | 2 | 18/18/21/14 | 35 | 1252 | 13 | 0 | 1 | 428/547 |
| 3 | 85 (N=85) / 0 | 2 | 19 | 3 | 20/19/23/16 | 38 | 1272 | 5 | 0 | 0 | 435/556 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 10 min
- Primer renacimiento de saltos: no alcanzado
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 68 de 77 (duración media 74 s); < 15 s: 1
- `best_launch` sin tiro alcanzable: 29 de 3835 tiros (0.8 %), abandonos por atasco: 0

## Perfil: Solo gimnasio

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 / 0 m | 0 | 0.0 | 0.0 | 599 | 0.0 | 9400 | 28.2k / 6900 | x1.645 | 0.0 | 536 |
| 2 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 42.3k / 6728 | x2.027 | 0.0 | 1389 |
| 3 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 42.3k / 6552 | x2.330 | 0.0 | 112 |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 50 (N=50) / 0 | 0 | 4 | 1 | 15/15/17/12 | 109 | 0 | 0 | 0 | 0 | 456/549 |
| 2 | 71 (N=71) / 0 | 0 | 4 | 1 | 18/18/21/14 | 33 | 0 | 0 | 0 | 0 | 458/547 |
| 3 | 85 (N=85) / 0 | 0 | 4 | 1 | 20/19/23/16 | 21 | 0 | 0 | 0 | 0 | 441/556 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: no alcanzado
- Primera mejora de tienda: 1 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: no alcanzado
- Primer renacimiento de saltos: no alcanzado
- Días sin ninguna compra posible: ninguno

## Comparación: jugar vs. solo gimnasio (último día)

| Perfil | Altura máx. | Partidas | PA totales | Multiplicador | Saltos nivel/renac. | Etapa | Capas | Tienda total | PL totales (cañón+recompensa+offline) |
|---|---|---|---|---|---|---|---|---|---|
| Casual | 416 m | 191 | 54.7k | x2.261 | 82 / 0 | 1 | 18 | 78 | 40.0k |
| Medio | 490 m | 138 | 87.9k | x2.284 | 83 / 0 | 1 | 20 | 78 | 39.8k |
| Experto | 949 m | 77 | 168.4k | x2.330 | 85 / 0 | 2 | 19 | 78 | 39.6k |
| Solo gimnasio | 0 m | 0 | 0.0 | x2.330 | 85 / 0 | 0 | 4 | 78 | 39.4k |

El perfil solo gimnasio termina con altura 0 m, 0 puntos de ascenso, 4 capas y etapa 0: **el gimnasio no sustituye jugar** en lo que respecta a cebollas y altura. Sí acumula multiplicador (x2.330) y mejoras de tienda (78 niveles) sin jugar, que solo tienen valor al ascender.

## Recomendaciones de balance

(Propuestas; `assets/balance.toml` NO se ha modificado.)

### Hallazgos de esta ejecución

- **La XP de la máquina de saltos es casi toda offline**: en solo gimnasio, 84.8 % de la XP viene del tiempo offline y 15.2 % de los círculos (el resto, saltos automáticos online). Tocar círculos apenas cambia nada.
- **Los puntos de lanzamiento también son casi todos offline**: 95.4 % offline frente a 4.6 % del cañón online y la recompensa de inicio. La recompensa de 3 PL por partida es irrelevante.
- **El multiplicador no distingue entre jugar y no jugar**: x2.330 en solo gimnasio frente a los perfiles que juegan (tabla de comparación). Lo que diferencia al que juega son los puntos de ascenso, las capas y la altura.
- Casual: 30 de 182 partidas terminan en < 15 s (16 %); el día 1: 18 de 73.
- Medio: 12 de 129 partidas terminan en < 15 s (9 %); el día 1: 6 de 50.
- Experto: 1 de 68 partidas terminan en < 15 s (1 %); el día 1: 0 de 23.

### Historial: primera pasada de recomendaciones

Medidas con `--days 30 --seed 1` contra el balance inicial. Se aplicaron con ajustes (D-20 en `docs/decisions/decisiones.md`): se mantuvo `multiplier_base = 1.01` del GDD y, en lugar de bajar `offline.max_hours`, se añadió `offline.efficiency = 0.5`. La propuesta original sigue en `docs/balance/balance-propuesto.toml` y se puede reevaluar con `--balance`.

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

### Peticiones de API al core

- Hecho: `offline.efficiency` (fracción 0..=1) escala la producción offline de ambas máquinas.
- Pendiente: exponer en `Game` o en los eventos el origen de los puntos de lanzamiento (cañón / recompensa / offline) para no inferirlo por diferencia de cartera.
- Un indicador público del número de tiros a ciegas/atascos no es necesario: se cuenta aquí con `best_launch`.

### Avisos

- Los perfiles son supuestos, no datos de jugadores reales: validar con playtest.
- Con un único perfil de gasto voraz no se exploran estrategias alternativas (p. ej. no renacer).

