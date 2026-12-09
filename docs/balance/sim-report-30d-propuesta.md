# Informe del simulador de balance (cebolla-sim)

> Simulación con el generador de mundo real (`world.rs`, alcanzabilidad garantizada) y el balance indicado. Los perfiles son supuestos, no datos de jugadores: las cifras orientan el balance, no lo validan.

Parámetros: 30 días, 3 sesiones/día, 10 min/sesión, semilla 1, 24 muestras de `best_launch` por tiro. Determinista con la misma semilla.

Balance alternativo evaluado: `docs/balance/balance-propuesto.toml` (no es `assets/balance.toml`).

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
| 1 | 248 / 248 m | 64 | 177 | 11.3k | 600 | 192 | 9600 | 28.8k / 2924 | x1.211 | 2791 | 237 |
| 2 | 316 / 316 m | 54 | 245 | 13.3k | 601 | 162 | 14.4k | 43.2k / 2588 | x1.317 | 3167 | 578 |
| 3 | 368 / 368 m | 55 | 237 | 13.0k | 600 | 165 | 14.4k | 43.2k / 2592 | x1.393 | 5394 | 1433 |
| 4 | 360 / 368 m | 60 | 217 | 13.0k | 601 | 180 | 14.4k | 43.2k / 2296 | x1.455 | 8706 | 2969 |
| 5 | 406 / 406 m | 56 | 285 | 15.9k | 600 | 168 | 14.4k | 50.4k / 3454 | x1.770 | 10.1k | 5178 |
| 6 | 486 / 486 m | 59 | 314 | 18.5k | 600 | 177 | 14.4k | 64.8k / 4050 | x2.003 | 6675 | 3795 |
| 7 | 429 / 486 m | 62 | 338 | 21.0k | 601 | 186 | 14.4k | 64.8k / 3948 | x2.152 | 27.6k | 5240 |
| 8 | 440 / 486 m | 49 | 448 | 21.9k | 600 | 147 | 14.4k | 64.8k / 3324 | x2.285 | 3852 | 5651 |
| 9 | 546 / 546 m | 43 | 557 | 24.0k | 601 | 129 | 14.4k | 64.8k / 3360 | x2.388 | 11.6k | 2277 |
| 10 | 506 / 546 m | 41 | 633 | 25.9k | 600 | 123 | 14.4k | 64.8k / 3552 | x2.485 | 1049 | 7453 |
| 11 | 485 / 546 m | 44 | 599 | 26.4k | 600 | 132 | 14.4k | 64.8k / 4356 | x2.586 | 27.4k | 236 |
| 12 | 520 / 546 m | 46 | 559 | 25.7k | 600 | 138 | 14.4k | 64.8k / 3972 | x2.670 | 20.3k | 2824 |
| 13 | 460 / 546 m | 47 | 568 | 26.7k | 601 | 141 | 14.4k | 64.8k / 3786 | x2.757 | 47.0k | 4538 |
| 14 | 655 / 655 m | 41 | 724 | 29.7k | 600 | 123 | 14.4k | 64.8k / 3864 | x2.835 | 27.4k | 6233 |
| 15 | 562 / 655 m | 45 | 680 | 30.6k | 601 | 135 | 14.4k | 64.8k / 4164 | x2.915 | 58.0k | 5246 |
| 16 | 512 / 655 m | 45 | 674 | 30.3k | 600 | 132 | 14.4k | 64.8k / 3534 | x2.986 | 14.4k | 2807 |
| 17 | 484 / 655 m | 47 | 684 | 32.1k | 601 | 141 | 14.4k | 64.8k / 4206 | x3.058 | 46.6k | 17.9k |
| 18 | 562 / 655 m | 46 | 663 | 30.5k | 600 | 138 | 14.4k | 64.8k / 3666 | x3.132 | 77.1k | 15.0k |
| 19 | 466 / 655 m | 49 | 670 | 32.8k | 601 | 147 | 14.4k | 64.8k / 3936 | x3.195 | 109.9k | 9148 |
| 20 | 552 / 655 m | 43 | 776 | 33.4k | 600 | 129 | 14.4k | 64.8k / 3780 | x3.260 | 32.4k | 24.3k |
| 21 | 630 / 655 m | 47 | 781 | 36.7k | 600 | 141 | 14.4k | 75.6k / 4413 | x4.060 | 69.1k | 14.9k |
| 22 | 509 / 655 m | 45 | 997 | 44.9k | 601 | 135 | 14.4k | 97.2k / 5202 | x4.688 | 114.0k | 5483 |
| 23 | 460 / 655 m | 46 | 1216 | 56.0k | 600 | 138 | 14.4k | 97.2k / 5292 | x5.118 | 3696 | 20.6k |
| 24 | 535 / 655 m | 45 | 1281 | 57.6k | 601 | 135 | 14.4k | 97.2k / 5544 | x5.455 | 61.3k | 8509 |
| 25 | 590 / 655 m | 48 | 1099 | 52.7k | 600 | 141 | 14.4k | 97.2k / 6426 | x5.769 | 114.1k | 23.6k |
| 26 | 558 / 655 m | 45 | 1297 | 58.4k | 601 | 135 | 14.4k | 97.2k / 5274 | x6.052 | 172.4k | 5748 |
| 27 | 565 / 655 m | 43 | 1575 | 67.7k | 600 | 126 | 14.4k | 97.2k / 5643 | x6.324 | 240.2k | 20.9k |
| 28 | 637 / 655 m | 38 | 1938 | 73.7k | 600 | 114 | 14.4k | 97.2k / 6174 | x6.581 | 20.8k | 1550 |
| 29 | 533 / 655 m | 42 | 1681 | 70.6k | 600 | 126 | 14.4k | 97.2k / 6066 | x6.822 | 36.6k | 16.7k |
| 30 | 685 / 685 m | 39 | 1874 | 73.1k | 600 | 117 | 14.4k | 97.2k / 5247 | x7.043 | 60.4k | 31.8k |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 48 (N=48) / 0 | 0 | 15 | 1 | 15/15/18/12 | 119 | 864 | 3 | 0 | 14 | 176/550 |
| 2 | 69 (N=69) / 0 | 1 | 15 | 2 | 18/18/21/15 | 46 | 846 | 0 | 0 | 3 | 176/548 |
| 3 | 83 (N=83) / 0 | 1 | 17 | 2 | 20/19/23/16 | 22 | 830 | 1 | 0 | 7 | 167/556 |
| 4 | 94 (N=94) / 0 | 1 | 18 | 2 | 21/20/24/17 | 16 | 844 | 0 | 0 | 8 | 154/556 |
| 5 | 43 (N=143) / 1 | 1 | 19 | 2 | 21/21/25/18 | 54 | 852 | 1 | 0 | 11 | 174/552 |
| 6 | 74 (N=174) / 1 | 1 | 20 | 2 | 22/22/26/18 | 35 | 847 | 2 | 0 | 7 | 176/552 |
| 7 | 92 (N=192) / 1 | 1 | 20 | 2 | 22/22/27/19 | 20 | 871 | 3 | 0 | 7 | 175/554 |
| 8 | 107 (N=207) / 1 | 2 | 16 | 3 | 23/23/27/19 | 31 | 848 | 3 | 0 | 5 | 145/547 |
| 9 | 118 (N=218) / 1 | 2 | 18 | 3 | 23/23/28/20 | 15 | 872 | 2 | 0 | 1 | 154/554 |
| 10 | 128 (N=228) / 1 | 2 | 20 | 3 | 24/23/28/20 | 13 | 880 | 4 | 0 | 2 | 167/555 |
| 11 | 138 (N=238) / 1 | 2 | 20 | 3 | 24/24/29/20 | 12 | 883 | 6 | 0 | 1 | 172/556 |
| 12 | 146 (N=246) / 1 | 2 | 21 | 3 | 24/24/29/21 | 10 | 851 | 1 | 0 | 2 | 181/548 |
| 13 | 154 (N=254) / 1 | 2 | 21 | 3 | 25/24/29/21 | 9 | 875 | 5 | 0 | 1 | 173/560 |
| 14 | 161 (N=261) / 1 | 2 | 22 | 3 | 25/25/29/21 | 9 | 886 | 2 | 0 | 1 | 175/554 |
| 15 | 168 (N=268) / 1 | 2 | 22 | 3 | 25/25/30/21 | 8 | 894 | 9 | 0 | 3 | 194/558 |
| 16 | 174 (N=274) / 1 | 2 | 23 | 3 | 25/25/30/22 | 8 | 861 | 11 | 0 | 4 | 152/549 |
| 17 | 180 (N=280) / 1 | 2 | 23 | 3 | 25/25/30/22 | 6 | 881 | 4 | 0 | 2 | 194/564 |
| 18 | 186 (N=286) / 1 | 2 | 23 | 3 | 26/25/30/22 | 7 | 878 | 2 | 0 | 3 | 164/553 |
| 19 | 191 (N=291) / 1 | 2 | 23 | 3 | 26/25/31/22 | 6 | 892 | 3 | 0 | 1 | 180/569 |
| 20 | 196 (N=296) / 1 | 2 | 24 | 3 | 26/25/31/22 | 6 | 881 | 1 | 0 | 0 | 168/557 |
| 21 | 51 (N=351) / 2 | 2 | 24 | 3 | 27/25/31/22 | 57 | 886 | 5 | 0 | 2 | 162/555 |
| 22 | 87 (N=387) / 2 | 2 | 24 | 3 | 27/25/31/23 | 37 | 894 | 9 | 0 | 1 | 146/555 |
| 23 | 109 (N=409) / 2 | 2 | 25 | 3 | 27/25/31/23 | 23 | 904 | 7 | 0 | 2 | 161/551 |
| 24 | 125 (N=425) / 2 | 2 | 25 | 3 | 27/25/32/23 | 17 | 899 | 0 | 0 | 1 | 161/548 |
| 25 | 139 (N=439) / 2 | 2 | 25 | 3 | 27/25/32/23 | 14 | 878 | 3 | 0 | 2 | 182/563 |
| 26 | 151 (N=451) / 2 | 2 | 25 | 3 | 28/25/32/23 | 13 | 885 | 8 | 0 | 0 | 165/558 |
| 27 | 162 (N=462) / 2 | 2 | 25 | 3 | 28/25/32/23 | 11 | 925 | 5 | 0 | 2 | 167/549 |
| 28 | 172 (N=472) / 2 | 3 | 19 | 4 | 28/25/32/24 | 28 | 904 | 9 | 0 | 0 | 182/555 |
| 29 | 181 (N=481) / 2 | 3 | 21 | 4 | 28/25/32/24 | 11 | 893 | 11 | 0 | 1 | 192/557 |
| 30 | 189 (N=489) / 2 | 3 | 22 | 4 | 28/25/32/24 | 9 | 896 | 3 | 0 | 0 | 164/551 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 24.1 h (día 2)
- Primer renacimiento de saltos: 104.0 h (día 5)
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 1344 de 1434 (duración media 39 s); < 15 s: 94
- `best_launch` sin tiro alcanzable: 123 de 26300 tiros (0.5 %), abandonos por atasco: 0

## Perfil: Medio

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 401 / 401 m | 43 | 417 | 17.9k | 600 | 129 | 9600 | 28.8k / 4072 | x1.216 | 1307 | 174 |
| 2 | 413 / 413 m | 40 | 562 | 22.5k | 600 | 120 | 14.4k | 43.2k / 3992 | x1.322 | 8186 | 472 |
| 3 | 493 / 493 m | 44 | 455 | 20.0k | 600 | 132 | 14.4k | 43.2k / 3892 | x1.398 | 3897 | 1294 |
| 4 | 611 / 611 m | 42 | 542 | 22.8k | 600 | 123 | 14.4k | 43.2k / 3996 | x1.461 | 4781 | 2772 |
| 5 | 568 / 611 m | 44 | 589 | 25.9k | 601 | 132 | 14.4k | 50.4k / 5538 | x1.777 | 30.7k | 4946 |
| 6 | 578 / 611 m | 38 | 834 | 31.7k | 600 | 111 | 14.4k | 64.8k / 5886 | x2.011 | 445 | 3497 |
| 7 | 926 / 926 m | 36 | 907 | 32.6k | 600 | 108 | 14.4k | 64.8k / 6108 | x2.169 | 18.5k | 4863 |
| 8 | 585 / 926 m | 40 | 850 | 34.0k | 600 | 120 | 14.4k | 64.8k / 6456 | x2.294 | 30.6k | 5247 |
| 9 | 627 / 926 m | 34 | 1142 | 38.8k | 600 | 102 | 14.4k | 64.8k / 6216 | x2.407 | 36.6k | 1845 |
| 10 | 685 / 926 m | 36 | 1104 | 39.7k | 600 | 108 | 14.4k | 64.8k / 6576 | x2.505 | 27.1k | 7006 |
| 11 | 527 / 926 m | 41 | 990 | 40.6k | 601 | 123 | 14.4k | 64.8k / 6312 | x2.607 | 67.7k | 12.2k |
| 12 | 873 / 926 m | 35 | 1267 | 44.3k | 600 | 105 | 14.4k | 64.8k / 5664 | x2.691 | 38.1k | 2336 |
| 13 | 675 / 926 m | 36 | 1163 | 41.9k | 600 | 108 | 14.4k | 64.8k / 6378 | x2.779 | 80.0k | 4016 |
| 14 | 720 / 926 m | 37 | 1353 | 50.0k | 601 | 111 | 14.4k | 64.8k / 6288 | x2.857 | 19.2k | 5700 |
| 15 | 644 / 926 m | 38 | 1370 | 52.1k | 600 | 111 | 14.4k | 64.8k / 6192 | x2.938 | 71.3k | 4688 |
| 16 | 998 / 998 m | 34 | 1515 | 51.5k | 600 | 102 | 14.4k | 64.8k / 6036 | x3.010 | 122.8k | 2219 |
| 17 | 736 / 998 m | 39 | 1357 | 52.9k | 600 | 117 | 14.4k | 64.8k / 6072 | x3.083 | 9440 | 17.3k |
| 18 | 710 / 998 m | 36 | 1491 | 53.7k | 601 | 108 | 14.4k | 64.8k / 6414 | x3.157 | 63.1k | 14.3k |
| 19 | 703 / 998 m | 39 | 1383 | 54.0k | 600 | 117 | 14.4k | 64.8k / 6324 | x3.234 | 117.1k | 8475 |
| 20 | 799 / 998 m | 38 | 1423 | 54.1k | 600 | 114 | 14.4k | 64.8k / 6708 | x3.299 | 171.1k | 23.6k |
| 21 | 587 / 998 m | 39 | 1710 | 66.7k | 601 | 114 | 14.4k | 86.4k / 8640 | x4.328 | 237.8k | 14.2k |
| 22 | 724 / 998 m | 33 | 2324 | 76.7k | 600 | 99.0 | 14.4k | 97.2k / 9594 | x4.878 | 21.4k | 4732 |
| 23 | 1264 / 1264 m | 28 | 3321 | 93.0k | 601 | 84.0 | 14.4k | 97.2k / 8568 | x5.263 | 10.4k | 19.8k |
| 24 | 749 / 1264 m | 33 | 2713 | 89.5k | 600 | 99.0 | 14.4k | 97.2k / 9846 | x5.610 | 26.1k | 7668 |
| 25 | 817 / 1264 m | 27 | 3680 | 99.4k | 600 | 81.0 | 14.4k | 97.2k / 9621 | x5.932 | 14.6k | 22.7k |
| 26 | 783 / 1264 m | 29 | 3888 | 112.8k | 600 | 87.0 | 14.4k | 97.2k / 8289 | x6.199 | 127.4k | 4798 |
| 27 | 877 / 1264 m | 31 | 3622 | 112.3k | 601 | 93.0 | 14.4k | 97.2k / 8766 | x6.477 | 73.4k | 19.9k |
| 28 | 980 / 1264 m | 35 | 3238 | 113.3k | 600 | 105 | 14.4k | 97.2k / 9288 | x6.714 | 186.7k | 559 |
| 29 | 753 / 1264 m | 33 | 3627 | 119.7k | 600 | 99.0 | 14.4k | 97.2k / 9405 | x6.960 | 57.0k | 15.7k |
| 30 | 682 / 1264 m | 32 | 3809 | 121.9k | 600 | 96.0 | 14.4k | 97.2k / 9216 | x7.214 | 178.9k | 30.8k |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 49 (N=49) / 0 | 1 | 13 | 2 | 15/15/18/12 | 131 | 1021 | 2 | 0 | 6 | 267/549 |
| 2 | 70 (N=70) / 0 | 1 | 17 | 2 | 18/18/21/15 | 37 | 1007 | 3 | 0 | 1 | 265/548 |
| 3 | 84 (N=84) / 0 | 1 | 19 | 2 | 20/19/23/16 | 22 | 1006 | 1 | 0 | 2 | 259/556 |
| 4 | 95 (N=95) / 0 | 1 | 20 | 2 | 21/20/24/17 | 16 | 996 | 4 | 0 | 3 | 284/556 |
| 5 | 44 (N=144) / 1 | 1 | 20 | 2 | 21/21/25/18 | 53 | 1012 | 4 | 0 | 4 | 276/552 |
| 6 | 75 (N=175) / 1 | 2 | 18 | 3 | 22/22/26/18 | 50 | 1015 | 6 | 0 | 3 | 271/553 |
| 7 | 94 (N=194) / 1 | 2 | 19 | 3 | 22/22/27/19 | 22 | 998 | 7 | 0 | 1 | 288/553 |
| 8 | 108 (N=208) / 1 | 2 | 20 | 3 | 23/23/27/19 | 17 | 998 | 0 | 0 | 1 | 277/546 |
| 9 | 120 (N=220) / 1 | 2 | 21 | 3 | 23/23/28/20 | 15 | 1016 | 2 | 0 | 0 | 273/553 |
| 10 | 130 (N=230) / 1 | 2 | 22 | 3 | 24/23/28/20 | 12 | 1040 | 1 | 0 | 0 | 293/556 |
| 11 | 140 (N=240) / 1 | 2 | 22 | 3 | 24/24/28/20 | 11 | 1019 | 7 | 0 | 0 | 276/556 |
| 12 | 148 (N=248) / 1 | 2 | 23 | 3 | 24/24/29/21 | 11 | 1015 | 7 | 0 | 1 | 254/547 |
| 13 | 156 (N=256) / 1 | 2 | 23 | 3 | 25/24/29/21 | 9 | 996 | 3 | 0 | 0 | 275/560 |
| 14 | 163 (N=263) / 1 | 2 | 24 | 3 | 25/25/29/21 | 9 | 1054 | 6 | 0 | 0 | 284/555 |
| 15 | 170 (N=270) / 1 | 2 | 24 | 3 | 25/25/30/21 | 8 | 1036 | 6 | 0 | 0 | 281/557 |
| 16 | 176 (N=276) / 1 | 2 | 24 | 3 | 25/25/30/22 | 7 | 1062 | 7 | 0 | 2 | 270/549 |
| 17 | 182 (N=282) / 1 | 2 | 25 | 3 | 25/25/30/22 | 7 | 1040 | 11 | 0 | 2 | 272/564 |
| 18 | 188 (N=288) / 1 | 2 | 25 | 3 | 26/25/30/22 | 7 | 1034 | 0 | 0 | 2 | 284/553 |
| 19 | 194 (N=294) / 1 | 2 | 25 | 3 | 26/25/31/22 | 7 | 1036 | 4 | 0 | 1 | 279/569 |
| 20 | 199 (N=299) / 1 | 2 | 25 | 3 | 26/25/31/22 | 5 | 1040 | 0 | 0 | 0 | 291/557 |
| 21 | 67 (N=367) / 2 | 2 | 25 | 3 | 27/25/31/22 | 70 | 1024 | 4 | 0 | 0 | 271/554 |
| 22 | 97 (N=397) / 2 | 3 | 19 | 4 | 27/25/31/23 | 48 | 1042 | 1 | 0 | 1 | 283/555 |
| 23 | 116 (N=416) / 2 | 3 | 22 | 4 | 27/25/31/23 | 22 | 1068 | 9 | 0 | 1 | 273/552 |
| 24 | 132 (N=432) / 2 | 3 | 23 | 4 | 27/25/32/23 | 18 | 1064 | 6 | 0 | 1 | 283/547 |
| 25 | 146 (N=446) / 2 | 3 | 24 | 4 | 27/25/32/23 | 15 | 1080 | 4 | 0 | 0 | 284/563 |
| 26 | 157 (N=457) / 2 | 3 | 24 | 4 | 28/25/32/23 | 12 | 1050 | 7 | 0 | 0 | 265/558 |
| 27 | 168 (N=468) / 2 | 3 | 25 | 4 | 28/25/32/23 | 12 | 1066 | 7 | 0 | 0 | 264/551 |
| 28 | 177 (N=477) / 2 | 3 | 25 | 4 | 28/25/32/24 | 10 | 1053 | 20 | 0 | 1 | 267/554 |
| 29 | 186 (N=486) / 2 | 3 | 26 | 4 | 28/25/32/24 | 10 | 1056 | 8 | 0 | 0 | 283/558 |
| 30 | 195 (N=495) / 2 | 3 | 26 | 4 | 28/25/32/24 | 9 | 1070 | 13 | 0 | 1 | 283/551 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 16.0 h (día 1)
- Primer renacimiento de saltos: 104.0 h (día 5)
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 1000 de 1090 (duración media 51 s); < 15 s: 34
- `best_launch` sin tiro alcanzable: 160 de 31014 tiros (0.5 %), abandonos por atasco: 0

## Perfil: Experto

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1000 / 1000 m | 18 | 2507 | 45.1k | 600 | 54.0 | 9600 | 28.8k / 6568 | x1.221 | 3155 | 98.6 |
| 2 | 1007 / 1007 m | 23 | 1612 | 37.1k | 600 | 69.0 | 14.4k | 43.2k / 6176 | x1.328 | 3746 | 346 |
| 3 | 1097 / 1097 m | 23 | 1658 | 38.1k | 600 | 69.0 | 14.4k | 43.2k / 6508 | x1.410 | 485 | 1105 |
| 4 | 1082 / 1097 m | 22 | 2152 | 47.3k | 600 | 66.0 | 14.4k | 43.2k / 6388 | x1.473 | 12.7k | 2526 |
| 5 | 1118 / 1118 m | 24 | 2021 | 48.5k | 600 | 72.0 | 14.4k | 57.6k / 10.3k | x1.887 | 6466 | 4639 |
| 6 | 1136 / 1136 m | 22 | 2681 | 59.0k | 600 | 66.0 | 14.4k | 64.8k / 9456 | x2.085 | 16.2k | 3145 |
| 7 | 1072 / 1136 m | 24 | 2595 | 62.3k | 601 | 72.0 | 14.4k | 64.8k / 9246 | x2.231 | 4575 | 4476 |
| 8 | 1588 / 1588 m | 19 | 3914 | 74.4k | 600 | 57.0 | 14.4k | 64.8k / 10.3k | x2.359 | 78.9k | 4797 |
| 9 | 1256 / 1588 m | 25 | 2637 | 65.9k | 600 | 75.0 | 14.4k | 64.8k / 10.0k | x2.465 | 34.0k | 1368 |
| 10 | 1532 / 1588 m | 19 | 3844 | 73.0k | 601 | 57.0 | 14.4k | 64.8k / 10.6k | x2.565 | 107.1k | 6479 |
| 11 | 1195 / 1588 m | 26 | 2872 | 74.7k | 600 | 78.0 | 14.4k | 64.8k / 9960 | x2.670 | 15.5k | 11.6k |
| 12 | 1125 / 1588 m | 22 | 3901 | 85.8k | 600 | 66.0 | 14.4k | 64.8k / 9456 | x2.757 | 101.3k | 1724 |
| 13 | 1104 / 1588 m | 22 | 3603 | 79.3k | 600 | 66.0 | 14.4k | 64.8k / 10.2k | x2.846 | 180.6k | 3362 |
| 14 | 1244 / 1588 m | 26 | 3426 | 89.1k | 600 | 78.0 | 14.4k | 64.8k / 9936 | x2.927 | 880 | 5012 |
| 15 | 1523 / 1588 m | 16 | 5678 | 90.9k | 601 | 48.0 | 14.4k | 64.8k / 9870 | x3.010 | 12.7k | 3938 |
| 16 | 1498 / 1588 m | 17 | 5371 | 91.3k | 600 | 51.0 | 14.4k | 64.8k / 10.1k | x3.083 | 54.7k | 1418 |
| 17 | 1209 / 1588 m | 17 | 5894 | 100.2k | 600 | 51.0 | 14.4k | 64.8k / 10.2k | x3.157 | 81.0k | 16.5k |
| 18 | 1289 / 1588 m | 18 | 5428 | 97.7k | 600 | 54.0 | 14.4k | 64.8k / 9966 | x3.234 | 67.9k | 13.4k |
| 19 | 1404 / 1588 m | 19 | 5200 | 98.8k | 601 | 57.0 | 14.4k | 64.8k / 11.2k | x3.559 | 418 | 7494 |
| 20 | 1180 / 1588 m | 19 | 6580 | 125.0k | 600 | 57.0 | 14.4k | 97.2k / 16.1k | x4.577 | 125.4k | 22.6k |
| 21 | 1506 / 1588 m | 20 | 7308 | 146.2k | 600 | 60.0 | 14.4k | 97.2k / 14.0k | x5.057 | 22.2k | 13.1k |
| 22 | 1345 / 1588 m | 22 | 6651 | 146.3k | 600 | 66.0 | 14.4k | 97.2k / 15.3k | x5.434 | 168.5k | 3606 |
| 23 | 1394 / 1588 m | 21 | 7400 | 155.4k | 601 | 63.0 | 14.4k | 97.2k / 14.6k | x5.792 | 323.9k | 18.7k |
| 24 | 1386 / 1588 m | 19 | 9243 | 175.6k | 600 | 57.0 | 14.4k | 97.2k / 14.8k | x6.101 | 125.4k | 6479 |
| 25 | 1904 / 1904 m | 17 | 11.1k | 189.4k | 600 | 51.0 | 14.4k | 97.2k / 15.1k | x6.374 | 314.8k | 21.5k |
| 26 | 1300 / 1904 m | 19 | 10.0k | 190.5k | 600 | 57.0 | 14.4k | 97.2k / 14.5k | x6.661 | 505.3k | 3549 |
| 27 | 1184 / 1904 m | 24 | 8488 | 203.7k | 601 | 72.0 | 14.4k | 97.2k / 15.0k | x6.904 | 147.9k | 18.6k |
| 28 | 1298 / 1904 m | 21 | 9655 | 202.8k | 600 | 63.0 | 14.4k | 97.2k / 15.2k | x7.157 | 350.7k | 33.7k |
| 29 | 1376 / 1904 m | 17 | 14.1k | 239.5k | 600 | 51.0 | 14.4k | 97.2k / 14.4k | x7.389 | 590.1k | 14.3k |
| 30 | 1875 / 1904 m | 17 | 13.8k | 234.2k | 601 | 51.0 | 14.4k | 97.2k / 14.5k | x7.629 | 824.3k | 29.4k |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 50 (N=50) / 0 | 1 | 18 | 2 | 15/15/18/12 | 137 | 1303 | 11 | 0 | 0 | 426/549 |
| 2 | 71 (N=71) / 0 | 1 | 20 | 2 | 18/18/21/15 | 35 | 1272 | 5 | 0 | 0 | 426/548 |
| 3 | 86 (N=86) / 0 | 2 | 15 | 3 | 20/19/23/16 | 34 | 1268 | 6 | 0 | 0 | 435/556 |
| 4 | 97 (N=97) / 0 | 2 | 19 | 3 | 21/20/24/17 | 19 | 1276 | 10 | 0 | 1 | 439/555 |
| 5 | 59 (N=159) / 1 | 2 | 21 | 3 | 21/21/25/18 | 68 | 1252 | 3 | 0 | 0 | 447/553 |
| 6 | 84 (N=184) / 1 | 2 | 22 | 3 | 22/22/26/18 | 29 | 1280 | 8 | 0 | 0 | 432/552 |
| 7 | 101 (N=201) / 1 | 2 | 23 | 3 | 22/22/27/19 | 20 | 1259 | 7 | 0 | 0 | 432/554 |
| 8 | 115 (N=215) / 1 | 2 | 23 | 3 | 23/23/27/19 | 16 | 1282 | 11 | 0 | 0 | 449/546 |
| 9 | 126 (N=226) / 1 | 2 | 24 | 3 | 23/23/28/20 | 14 | 1229 | 8 | 0 | 1 | 446/553 |
| 10 | 136 (N=236) / 1 | 2 | 24 | 3 | 24/23/28/20 | 11 | 1251 | 12 | 0 | 1 | 462/556 |
| 11 | 146 (N=246) / 1 | 2 | 25 | 3 | 24/24/28/20 | 12 | 1245 | 7 | 0 | 0 | 446/556 |
| 12 | 154 (N=254) / 1 | 2 | 25 | 3 | 24/24/29/21 | 10 | 1274 | 10 | 0 | 0 | 432/547 |
| 13 | 162 (N=262) / 1 | 2 | 25 | 3 | 25/24/29/21 | 9 | 1300 | 4 | 0 | 0 | 456/560 |
| 14 | 169 (N=269) / 1 | 3 | 17 | 4 | 25/25/29/21 | 23 | 1278 | 6 | 0 | 0 | 447/554 |
| 15 | 176 (N=276) / 1 | 3 | 21 | 4 | 25/25/30/21 | 12 | 1291 | 14 | 0 | 0 | 448/558 |
| 16 | 182 (N=282) / 1 | 3 | 22 | 4 | 25/25/30/22 | 8 | 1255 | 13 | 0 | 0 | 436/549 |
| 17 | 188 (N=288) / 1 | 3 | 23 | 4 | 25/25/30/22 | 7 | 1282 | 9 | 0 | 0 | 455/564 |
| 18 | 194 (N=294) / 1 | 3 | 24 | 4 | 26/25/30/22 | 8 | 1301 | 7 | 0 | 0 | 444/553 |
| 19 | 18 (N=318) / 2 | 3 | 25 | 4 | 26/25/31/22 | 27 | 1282 | 16 | 0 | 0 | 453/569 |
| 20 | 81 (N=381) / 2 | 3 | 25 | 4 | 26/25/31/22 | 63 | 1343 | 16 | 0 | 0 | 459/556 |
| 21 | 106 (N=406) / 2 | 3 | 26 | 4 | 27/25/31/22 | 27 | 1295 | 26 | 0 | 2 | 439/555 |
| 22 | 124 (N=424) / 2 | 3 | 26 | 4 | 27/25/31/23 | 19 | 1290 | 9 | 0 | 0 | 461/555 |
| 23 | 140 (N=440) / 2 | 3 | 26 | 4 | 27/25/31/23 | 16 | 1305 | 4 | 0 | 0 | 451/551 |
| 24 | 153 (N=453) / 2 | 3 | 27 | 4 | 27/25/32/23 | 15 | 1316 | 13 | 0 | 0 | 435/548 |
| 25 | 164 (N=464) / 2 | 3 | 27 | 4 | 27/25/32/23 | 11 | 1311 | 9 | 0 | 0 | 453/562 |
| 26 | 175 (N=475) / 2 | 3 | 27 | 4 | 28/25/32/23 | 12 | 1262 | 5 | 0 | 0 | 447/558 |
| 27 | 184 (N=484) / 2 | 3 | 28 | 4 | 28/25/32/23 | 10 | 1304 | 18 | 0 | 0 | 436/551 |
| 28 | 193 (N=493) / 2 | 3 | 28 | 4 | 28/25/32/23 | 9 | 1287 | 15 | 0 | 2 | 447/555 |
| 29 | 201 (N=501) / 2 | 3 | 28 | 4 | 28/25/32/24 | 9 | 1328 | 15 | 0 | 0 | 434/557 |
| 30 | 209 (N=509) / 2 | 3 | 28 | 4 | 28/25/32/24 | 8 | 1285 | 14 | 0 | 0 | 454/552 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 8 min
- Primer renacimiento de saltos: 96.0 h (día 5)
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 528 de 618 (duración media 92 s); < 15 s: 7
- `best_launch` sin tiro alcanzable: 311 de 38506 tiros (0.8 %), abandonos por atasco: 0

## Perfil: Solo gimnasio

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 / 0 m | 0 | 0.0 | 0.0 | 599 | 0.0 | 9600 | 28.8k / 6900 | x1.221 | 0.0 | 43.6 |
| 2 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 43.2k / 6728 | x1.328 | 0.0 | 222 |
| 3 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 43.2k / 6552 | x1.410 | 0.0 | 912 |
| 4 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 43.2k / 6340 | x1.473 | 0.0 | 2267 |
| 5 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 57.6k / 9732 | x1.887 | 0.0 | 4308 |
| 6 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 64.8k / 9834 | x2.085 | 0.0 | 2748 |
| 7 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 64.8k / 9546 | x2.231 | 0.0 | 4006 |
| 8 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 64.8k / 9828 | x2.359 | 0.0 | 4270 |
| 9 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 64.8k / 10.3k | x2.465 | 0.0 | 766 |
| 10 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 64.8k / 9774 | x2.565 | 0.0 | 5819 |
| 11 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 64.8k / 10.0k | x2.670 | 0.0 | 10.9k |
| 12 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 64.8k / 9768 | x2.757 | 0.0 | 920 |
| 13 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 64.8k / 10.1k | x2.846 | 0.0 | 2492 |
| 14 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 64.8k / 10.3k | x2.927 | 0.0 | 4064 |
| 15 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 64.8k / 9690 | x3.010 | 0.0 | 2941 |
| 16 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 64.8k / 10.4k | x3.083 | 0.0 | 370 |
| 17 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 64.8k / 10.7k | x3.157 | 0.0 | 15.4k |
| 18 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 64.8k / 10.3k | x3.234 | 0.0 | 12.2k |
| 19 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 64.8k / 11.6k | x3.602 | 0.0 | 6283 |
| 20 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 97.2k / 15.9k | x4.577 | 0.0 | 21.3k |
| 21 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 97.2k / 13.9k | x5.057 | 0.0 | 11.8k |
| 22 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 97.2k / 15.4k | x5.455 | 0.0 | 2212 |
| 23 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 97.2k / 13.9k | x5.792 | 0.0 | 17.2k |
| 24 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 97.2k / 15.6k | x6.101 | 0.0 | 4964 |
| 25 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 97.2k / 14.8k | x6.374 | 0.0 | 20.0k |
| 26 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 97.2k / 14.6k | x6.661 | 0.0 | 1926 |
| 27 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 97.2k / 15.0k | x6.904 | 0.0 | 16.9k |
| 28 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 97.2k / 15.0k | x7.157 | 0.0 | 31.9k |
| 29 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 97.2k / 14.8k | x7.389 | 0.0 | 12.5k |
| 30 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.4k | 97.2k / 14.2k | x7.629 | 0.0 | 27.5k |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 50 (N=50) / 0 | 0 | 4 | 1 | 15/15/18/12 | 110 | 0 | 0 | 0 | 0 | 456/549 |
| 2 | 71 (N=71) / 0 | 0 | 4 | 1 | 18/18/21/15 | 33 | 0 | 0 | 0 | 0 | 458/547 |
| 3 | 86 (N=86) / 0 | 0 | 4 | 1 | 20/19/23/16 | 21 | 0 | 0 | 0 | 0 | 441/556 |
| 4 | 97 (N=97) / 0 | 0 | 4 | 1 | 21/20/24/17 | 15 | 0 | 0 | 0 | 0 | 442/556 |
| 5 | 59 (N=159) / 1 | 0 | 4 | 1 | 21/21/25/18 | 66 | 0 | 0 | 0 | 0 | 431/552 |
| 6 | 84 (N=184) / 1 | 0 | 4 | 1 | 22/22/26/18 | 28 | 0 | 0 | 0 | 0 | 453/552 |
| 7 | 101 (N=201) / 1 | 0 | 4 | 1 | 22/22/27/19 | 19 | 0 | 0 | 0 | 0 | 437/553 |
| 8 | 115 (N=215) / 1 | 0 | 4 | 1 | 23/23/27/19 | 16 | 0 | 0 | 0 | 0 | 441/546 |
| 9 | 126 (N=226) / 1 | 0 | 4 | 1 | 23/23/28/20 | 13 | 0 | 0 | 0 | 0 | 447/553 |
| 10 | 136 (N=236) / 1 | 0 | 4 | 1 | 24/23/28/20 | 11 | 0 | 0 | 0 | 0 | 438/556 |
| 11 | 146 (N=246) / 1 | 0 | 4 | 1 | 24/24/28/20 | 11 | 0 | 0 | 0 | 0 | 427/556 |
| 12 | 154 (N=254) / 1 | 0 | 4 | 1 | 24/24/29/21 | 10 | 0 | 0 | 0 | 0 | 440/546 |
| 13 | 162 (N=262) / 1 | 0 | 4 | 1 | 25/24/29/21 | 9 | 0 | 0 | 0 | 0 | 451/560 |
| 14 | 169 (N=269) / 1 | 0 | 4 | 1 | 25/25/29/21 | 8 | 0 | 0 | 0 | 0 | 456/554 |
| 15 | 176 (N=276) / 1 | 0 | 4 | 1 | 25/25/30/21 | 8 | 0 | 0 | 0 | 0 | 438/557 |
| 16 | 182 (N=282) / 1 | 0 | 4 | 1 | 25/25/30/22 | 7 | 0 | 0 | 0 | 0 | 454/549 |
| 17 | 188 (N=288) / 1 | 0 | 4 | 1 | 25/25/30/22 | 6 | 0 | 0 | 0 | 0 | 475/564 |
| 18 | 194 (N=294) / 1 | 0 | 4 | 1 | 26/25/30/22 | 7 | 0 | 0 | 0 | 0 | 463/552 |
| 19 | 21 (N=321) / 2 | 0 | 4 | 1 | 26/25/31/22 | 29 | 0 | 0 | 0 | 0 | 458/570 |
| 20 | 81 (N=381) / 2 | 0 | 4 | 1 | 26/25/31/22 | 60 | 0 | 0 | 0 | 0 | 449/556 |
| 21 | 106 (N=406) / 2 | 0 | 4 | 1 | 27/25/31/22 | 26 | 0 | 0 | 0 | 0 | 438/554 |
| 22 | 125 (N=425) / 2 | 0 | 4 | 1 | 27/25/31/23 | 20 | 0 | 0 | 0 | 0 | 460/555 |
| 23 | 140 (N=440) / 2 | 0 | 4 | 1 | 27/25/31/23 | 15 | 0 | 0 | 0 | 0 | 435/550 |
| 24 | 153 (N=453) / 2 | 0 | 4 | 1 | 27/25/32/23 | 14 | 0 | 0 | 0 | 0 | 457/549 |
| 25 | 164 (N=464) / 2 | 0 | 4 | 1 | 27/25/32/23 | 11 | 0 | 0 | 0 | 0 | 439/562 |
| 26 | 175 (N=475) / 2 | 0 | 4 | 1 | 28/25/32/23 | 12 | 0 | 0 | 0 | 0 | 446/558 |
| 27 | 184 (N=484) / 2 | 0 | 4 | 1 | 28/25/32/23 | 9 | 0 | 0 | 0 | 0 | 435/548 |
| 28 | 193 (N=493) / 2 | 0 | 4 | 1 | 28/25/32/23 | 9 | 0 | 0 | 0 | 0 | 442/556 |
| 29 | 201 (N=501) / 2 | 0 | 4 | 1 | 28/25/32/24 | 9 | 0 | 0 | 0 | 0 | 447/557 |
| 30 | 209 (N=509) / 2 | 0 | 4 | 1 | 28/25/32/24 | 8 | 0 | 0 | 0 | 0 | 439/552 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: no alcanzado
- Primera mejora de tienda: 1 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: no alcanzado
- Primer renacimiento de saltos: 96.0 h (día 4)
- Días sin ninguna compra posible: ninguno

## Comparación: jugar vs. solo gimnasio (último día)

| Perfil | Altura máx. | Partidas | PA totales | Multiplicador | Saltos nivel/renac. | Etapa | Capas | Tienda total | PL totales (cañón+recompensa+offline) |
|---|---|---|---|---|---|---|---|---|---|
| Casual | 685 m | 1434 | 1.07M | x7.043 | 189 / 2 | 3 | 22 | 109 | 449.5k |
| Medio | 1264 m | 1090 | 1.79M | x7.214 | 195 / 2 | 3 | 26 | 109 | 448.5k |
| Experto | 1904 m | 618 | 3.37M | x7.629 | 209 / 2 | 3 | 28 | 109 | 447.1k |
| Solo gimnasio | 0 m | 0 | 0.0 | x7.629 | 209 / 2 | 0 | 4 | 109 | 445.2k |

El perfil solo gimnasio termina con altura 0 m, 0 puntos de ascenso, 4 capas y etapa 0: **el gimnasio no sustituye jugar** en lo que respecta a cebollas y altura. Sí acumula multiplicador (x7.629) y mejoras de tienda (109 niveles) sin jugar, que solo tienen valor al ascender.

## Recomendaciones de balance

(Propuestas; `assets/balance.toml` NO se ha modificado.)

### Hallazgos de esta ejecución

- **La XP de la máquina de saltos es casi toda offline**: en solo gimnasio, 86.5 % de la XP viene del tiempo offline y 13.5 % de los círculos (el resto, saltos automáticos online). Tocar círculos apenas cambia nada.
- **Los puntos de lanzamiento también son casi todos offline**: 96.0 % offline frente a 4.0 % del cañón online y la recompensa de inicio. La recompensa de 3 PL por partida es irrelevante.
- **El multiplicador no distingue entre jugar y no jugar**: x7.629 en solo gimnasio frente a los perfiles que juegan (tabla de comparación). Lo que diferencia al que juega son los puntos de ascenso, las capas y la altura.
- Casual: 94 de 1344 partidas terminan en < 15 s (7 %); el día 1: 14 de 64.
- Medio: 34 de 1000 partidas terminan en < 15 s (3 %); el día 1: 6 de 43.
- Experto: 7 de 528 partidas terminan en < 15 s (1 %); el día 1: 0 de 18.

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

