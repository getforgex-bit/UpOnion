# Informe del simulador de balance (cebolla-sim)

> **Resultados de altura PROVISIONALES**: el generador de mundo actual (`world.rs`) es un marcador simple en el que el bot puede atascarse; las alturas, tiempos por partida y tiros a ciegas deben revalidarse al integrar el generador real. Las cifras de economía de gimnasio/offline no dependen del mundo.

Parámetros: 30 días, 3 sesiones/día, 10 min/sesión, semilla 1, 24 muestras de `best_launch` por tiro. Determinista con la misma semilla.

Balance alternativo evaluado: `docs/balance/balance-propuesto.toml` (no es `assets/balance.toml`).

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
| 1 | 624 / 624 m | 57 | 249 | 14.2k | 600 | 171 | 9600 | 28.8k / 2896 | x1.211 | 287 | 216 |
| 2 | 547 / 624 m | 55 | 245 | 13.5k | 600 | 165 | 14.4k | 43.2k / 2296 | x1.317 | 1903 | 559 |
| 3 | 359 / 624 m | 66 | 184 | 12.2k | 601 | 198 | 14.4k | 43.2k / 2220 | x1.393 | 7588 | 1448 |
| 4 | 384 / 624 m | 64 | 218 | 14.0k | 600 | 192 | 14.4k | 43.2k / 2280 | x1.455 | 11.8k | 2995 |
| 5 | 397 / 624 m | 71 | 206 | 14.6k | 601 | 213 | 14.4k | 50.4k / 3178 | x1.770 | 11.9k | 5250 |
| 6 | 469 / 624 m | 59 | 352 | 20.8k | 600 | 177 | 14.4k | 64.8k / 4026 | x2.003 | 10.7k | 3867 |
| 7 | 420 / 624 m | 64 | 352 | 22.5k | 601 | 192 | 14.4k | 64.8k / 3468 | x2.152 | 10.4 | 5318 |
| 8 | 583 / 624 m | 48 | 448 | 21.5k | 600 | 144 | 14.4k | 64.8k / 3876 | x2.285 | 2576 | 5726 |
| 9 | 718 / 718 m | 48 | 486 | 23.3k | 601 | 144 | 14.4k | 64.8k / 4008 | x2.388 | 1564 | 2367 |
| 10 | 550 / 718 m | 44 | 610 | 26.8k | 600 | 132 | 14.4k | 64.8k / 3390 | x2.495 | 6497 | 7552 |
| 11 | 712 / 718 m | 40 | 658 | 26.3k | 601 | 120 | 14.4k | 64.8k / 3816 | x2.586 | 32.8k | 324 |
| 12 | 551 / 718 m | 44 | 628 | 27.6k | 600 | 132 | 14.4k | 64.8k / 4572 | x2.670 | 27.6k | 2906 |
| 13 | 550 / 718 m | 45 | 632 | 28.4k | 600 | 135 | 14.4k | 64.8k / 4152 | x2.757 | 6759 | 4613 |
| 14 | 540 / 718 m | 47 | 694 | 32.6k | 600 | 141 | 14.4k | 64.8k / 4116 | x2.835 | 39.4k | 6326 |
| 15 | 530 / 718 m | 46 | 681 | 31.3k | 601 | 138 | 14.4k | 64.8k / 3624 | x2.915 | 70.7k | 5342 |
| 16 | 625 / 718 m | 44 | 810 | 35.6k | 600 | 132 | 14.4k | 64.8k / 3660 | x2.986 | 32.4k | 2903 |
| 17 | 525 / 718 m | 45 | 742 | 33.4k | 601 | 135 | 14.4k | 64.8k / 4062 | x3.058 | 65.8k | 18.0k |
| 18 | 708 / 718 m | 51 | 602 | 30.7k | 600 | 153 | 14.4k | 64.8k / 3978 | x3.132 | 96.5k | 15.1k |
| 19 | 509 / 718 m | 49 | 592 | 29.0k | 600 | 147 | 14.4k | 64.8k / 4518 | x3.195 | 14.6k | 9252 |
| 20 | 540 / 718 m | 46 | 782 | 36.0k | 600 | 138 | 14.4k | 64.8k / 3972 | x3.273 | 50.6k | 24.4k |
| 21 | 527 / 718 m | 51 | 713 | 36.4k | 601 | 153 | 14.4k | 75.6k / 4803 | x4.060 | 87.0k | 15.1k |
| 22 | 635 / 718 m | 48 | 931 | 44.7k | 600 | 144 | 14.4k | 97.2k / 5652 | x4.688 | 131.7k | 5617 |
| 23 | 668 / 718 m | 48 | 1121 | 53.8k | 600 | 144 | 14.4k | 97.2k / 5121 | x5.118 | 19.2k | 20.8k |
| 24 | 625 / 718 m | 53 | 952 | 50.4k | 600 | 159 | 14.4k | 97.2k / 5913 | x5.455 | 69.7k | 8672 |
| 25 | 560 / 718 m | 50 | 1188 | 59.4k | 600 | 150 | 14.4k | 97.2k / 5553 | x5.769 | 129.1k | 23.8k |
| 26 | 555 / 718 m | 50 | 1181 | 59.0k | 600 | 150 | 14.4k | 97.2k / 5679 | x6.052 | 188.1k | 5934 |
| 27 | 716 / 718 m | 53 | 1086 | 57.5k | 601 | 159 | 14.4k | 97.2k / 5670 | x6.324 | 245.6k | 21.1k |
| 28 | 542 / 718 m | 40 | 1705 | 68.2k | 600 | 120 | 14.4k | 97.2k / 5787 | x6.581 | 20.8k | 1776 |
| 29 | 616 / 718 m | 37 | 1844 | 68.2k | 601 | 111 | 14.4k | 97.2k / 6120 | x6.822 | 34.2k | 16.9k |
| 30 | 620 / 718 m | 42 | 1566 | 65.8k | 600 | 126 | 14.4k | 97.2k / 5841 | x7.043 | 50.8k | 32.0k |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 48 (N=48) / 0 | 1 | 10 | 2 | 15/15/18/12 | 127 | 780 | 6 | 0 | 16 | 183/549 |
| 2 | 69 (N=69) / 0 | 1 | 16 | 2 | 18/18/21/15 | 39 | 790 | 0 | 0 | 3 | 168/548 |
| 3 | 83 (N=83) / 0 | 1 | 17 | 2 | 20/19/23/16 | 21 | 803 | 2 | 0 | 7 | 157/556 |
| 4 | 94 (N=94) / 0 | 1 | 18 | 2 | 21/20/24/17 | 16 | 814 | 1 | 0 | 10 | 155/556 |
| 5 | 43 (N=143) / 1 | 1 | 19 | 2 | 21/21/25/18 | 54 | 803 | 0 | 0 | 18 | 165/553 |
| 6 | 74 (N=174) / 1 | 1 | 20 | 2 | 22/22/26/18 | 35 | 792 | 1 | 0 | 10 | 170/552 |
| 7 | 92 (N=192) / 1 | 2 | 8 | 3 | 22/22/27/19 | 26 | 799 | 0 | 0 | 9 | 167/555 |
| 8 | 107 (N=207) / 1 | 2 | 17 | 3 | 23/23/27/19 | 26 | 807 | 1 | 0 | 4 | 178/546 |
| 9 | 118 (N=218) / 1 | 2 | 19 | 3 | 23/23/28/20 | 15 | 794 | 1 | 0 | 3 | 183/554 |
| 10 | 129 (N=229) / 1 | 2 | 20 | 3 | 24/23/28/20 | 13 | 811 | 1 | 0 | 0 | 151/556 |
| 11 | 138 (N=238) / 1 | 2 | 20 | 3 | 24/24/29/20 | 11 | 798 | 2 | 0 | 0 | 163/556 |
| 12 | 146 (N=246) / 1 | 2 | 21 | 3 | 24/24/29/21 | 10 | 800 | 2 | 0 | 0 | 184/547 |
| 13 | 154 (N=254) / 1 | 2 | 22 | 3 | 25/24/29/21 | 10 | 802 | 5 | 0 | 0 | 184/560 |
| 14 | 161 (N=261) / 1 | 2 | 22 | 3 | 25/25/29/21 | 8 | 786 | 3 | 0 | 0 | 175/554 |
| 15 | 168 (N=268) / 1 | 2 | 22 | 3 | 25/25/30/21 | 8 | 802 | 5 | 0 | 3 | 164/558 |
| 16 | 174 (N=274) / 1 | 2 | 23 | 3 | 25/25/30/22 | 8 | 796 | 4 | 0 | 1 | 166/548 |
| 17 | 180 (N=280) / 1 | 2 | 23 | 3 | 25/25/30/22 | 6 | 799 | 5 | 0 | 2 | 186/565 |
| 18 | 186 (N=286) / 1 | 2 | 23 | 3 | 26/25/30/22 | 7 | 778 | 6 | 0 | 3 | 179/552 |
| 19 | 191 (N=291) / 1 | 2 | 24 | 3 | 26/25/31/22 | 7 | 780 | 3 | 0 | 2 | 181/570 |
| 20 | 197 (N=297) / 1 | 2 | 24 | 3 | 26/25/31/22 | 6 | 780 | 6 | 0 | 3 | 174/556 |
| 21 | 51 (N=351) / 2 | 2 | 24 | 3 | 27/25/31/22 | 56 | 788 | 3 | 0 | 3 | 179/555 |
| 22 | 87 (N=387) / 2 | 2 | 24 | 3 | 27/25/31/23 | 37 | 794 | 2 | 0 | 4 | 172/555 |
| 23 | 109 (N=409) / 2 | 2 | 25 | 3 | 27/25/31/23 | 23 | 797 | 10 | 0 | 2 | 157/551 |
| 24 | 125 (N=425) / 2 | 2 | 25 | 3 | 27/25/32/23 | 17 | 784 | 5 | 0 | 2 | 163/548 |
| 25 | 139 (N=439) / 2 | 2 | 25 | 3 | 27/25/32/23 | 14 | 778 | 6 | 0 | 0 | 173/562 |
| 26 | 151 (N=451) / 2 | 2 | 25 | 3 | 28/25/32/23 | 13 | 780 | 7 | 0 | 2 | 173/558 |
| 27 | 162 (N=462) / 2 | 2 | 25 | 3 | 28/25/32/23 | 11 | 781 | 8 | 0 | 3 | 161/550 |
| 28 | 172 (N=472) / 2 | 3 | 19 | 4 | 28/25/32/24 | 28 | 780 | 4 | 0 | 1 | 170/555 |
| 29 | 181 (N=481) / 2 | 3 | 21 | 4 | 28/25/32/24 | 11 | 798 | 7 | 0 | 1 | 187/558 |
| 30 | 189 (N=489) / 2 | 3 | 22 | 4 | 28/25/32/24 | 9 | 789 | 10 | 0 | 0 | 179/551 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 16.1 h (día 1)
- Primer renacimiento de saltos: 104.0 h (día 5)
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 1415 de 1505 (duración media 37 s); < 15 s: 112
- `best_launch` sin tiro alcanzable: 116 de 23783 tiros (0.5 %), abandonos por atasco: 0

## Perfil: Medio

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 573 / 573 m | 45 | 502 | 22.6k | 600 | 135 | 9600 | 28.8k / 4548 | x1.216 | 1154 | 180 |
| 2 | 597 / 597 m | 40 | 705 | 28.2k | 600 | 120 | 14.4k | 43.2k / 4244 | x1.322 | 8793 | 478 |
| 3 | 575 / 597 m | 53 | 447 | 23.7k | 601 | 156 | 14.4k | 43.2k / 3980 | x1.398 | 17.9k | 1325 |
| 4 | 532 / 597 m | 55 | 491 | 27.0k | 600 | 165 | 14.4k | 43.2k / 4084 | x1.461 | 23.0k | 2845 |
| 5 | 759 / 759 m | 48 | 686 | 32.9k | 600 | 144 | 14.4k | 50.4k / 4778 | x1.777 | 3705 | 5030 |
| 6 | 647 / 759 m | 42 | 781 | 32.8k | 600 | 126 | 14.4k | 64.8k / 6402 | x2.011 | 12.2k | 3596 |
| 7 | 691 / 759 m | 41 | 1043 | 42.8k | 600 | 120 | 14.4k | 64.8k / 6198 | x2.169 | 231 | 4974 |
| 8 | 915 / 915 m | 35 | 1283 | 44.9k | 601 | 105 | 14.4k | 64.8k / 6168 | x2.294 | 45.1k | 5344 |
| 9 | 616 / 915 m | 45 | 956 | 43.0k | 600 | 135 | 14.4k | 64.8k / 6738 | x2.407 | 38.9k | 1975 |
| 10 | 1003 / 1003 m | 36 | 1287 | 46.3k | 600 | 108 | 14.4k | 64.8k / 6366 | x2.505 | 11.3k | 7136 |
| 11 | 675 / 1003 m | 42 | 1189 | 49.9k | 600 | 126 | 14.4k | 64.8k / 5904 | x2.607 | 61.3k | 12.3k |
| 12 | 686 / 1003 m | 43 | 1068 | 45.9k | 600 | 129 | 14.4k | 64.8k / 6048 | x2.691 | 107.2k | 2492 |
| 13 | 682 / 1003 m | 42 | 1237 | 52.0k | 600 | 126 | 14.4k | 64.8k / 6156 | x2.779 | 48.3k | 4190 |
| 14 | 639 / 1003 m | 44 | 1204 | 53.0k | 601 | 132 | 14.4k | 64.8k / 5970 | x2.857 | 101.3k | 5895 |
| 15 | 677 / 1003 m | 46 | 1140 | 52.4k | 600 | 138 | 14.4k | 64.8k / 5898 | x2.938 | 153.8k | 4910 |
| 16 | 833 / 1003 m | 45 | 1184 | 53.3k | 600 | 135 | 14.4k | 64.8k / 6600 | x3.010 | 40.8k | 2474 |
| 17 | 728 / 1003 m | 44 | 1145 | 50.4k | 600 | 132 | 14.4k | 64.8k / 5916 | x3.083 | 91.2k | 17.6k |
| 18 | 762 / 1003 m | 49 | 1006 | 49.3k | 600 | 147 | 14.4k | 64.8k / 6468 | x3.157 | 140.5k | 14.6k |
| 19 | 742 / 1003 m | 49 | 1021 | 50.0k | 600 | 147 | 14.4k | 64.8k / 6126 | x3.234 | 190.5k | 8813 |
| 20 | 677 / 1003 m | 53 | 907 | 48.1k | 600 | 159 | 14.4k | 64.8k / 6798 | x3.299 | 238.6k | 24.0k |
| 21 | 881 / 1003 m | 42 | 1466 | 61.6k | 601 | 126 | 14.4k | 86.4k / 9387 | x4.345 | 7084 | 14.6k |
| 22 | 581 / 1003 m | 46 | 1408 | 64.8k | 600 | 138 | 14.4k | 97.2k / 9693 | x4.878 | 17.1k | 5166 |
| 23 | 689 / 1003 m | 39 | 2063 | 80.4k | 600 | 117 | 14.4k | 97.2k / 8892 | x5.284 | 48.3k | 20.3k |
| 24 | 687 / 1003 m | 45 | 1777 | 79.9k | 600 | 135 | 14.4k | 97.2k / 9279 | x5.610 | 54.4k | 8170 |
| 25 | 606 / 1003 m | 41 | 2158 | 88.5k | 600 | 123 | 14.4k | 97.2k / 9585 | x5.932 | 32.0k | 23.3k |
| 26 | 698 / 1003 m | 44 | 1923 | 84.6k | 601 | 132 | 14.4k | 97.2k / 9144 | x6.199 | 116.6k | 5388 |
| 27 | 764 / 1003 m | 45 | 1863 | 83.8k | 600 | 135 | 14.4k | 97.2k / 9270 | x6.477 | 34.2k | 20.5k |
| 28 | 621 / 1003 m | 46 | 2037 | 93.7k | 600 | 138 | 14.4k | 97.2k / 9225 | x6.741 | 127.9k | 1223 |
| 29 | 557 / 1003 m | 48 | 1814 | 87.1k | 600 | 144 | 14.4k | 97.2k / 9252 | x6.960 | 215.0k | 16.4k |
| 30 | 553 / 1003 m | 47 | 1921 | 90.3k | 600 | 141 | 14.4k | 97.2k / 8577 | x7.214 | 55.9k | 31.5k |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 49 (N=49) / 0 | 1 | 15 | 2 | 15/15/18/12 | 133 | 909 | 16 | 0 | 11 | 295/550 |
| 2 | 70 (N=70) / 0 | 1 | 18 | 2 | 18/18/21/15 | 36 | 949 | 4 | 0 | 3 | 293/547 |
| 3 | 84 (N=84) / 0 | 1 | 19 | 2 | 20/19/23/16 | 21 | 979 | 0 | 0 | 5 | 271/556 |
| 4 | 95 (N=95) / 0 | 1 | 20 | 2 | 21/20/24/17 | 16 | 975 | 1 | 0 | 6 | 282/556 |
| 5 | 44 (N=144) / 1 | 2 | 17 | 3 | 21/21/25/18 | 68 | 959 | 0 | 0 | 4 | 251/552 |
| 6 | 75 (N=175) / 1 | 2 | 19 | 3 | 22/22/26/18 | 36 | 954 | 3 | 0 | 2 | 281/553 |
| 7 | 94 (N=194) / 1 | 2 | 21 | 3 | 22/22/27/19 | 23 | 940 | 3 | 0 | 0 | 293/553 |
| 8 | 108 (N=208) / 1 | 2 | 21 | 3 | 23/23/27/19 | 16 | 946 | 4 | 0 | 1 | 275/547 |
| 9 | 120 (N=220) / 1 | 2 | 22 | 3 | 23/23/28/20 | 15 | 924 | 4 | 0 | 1 | 295/552 |
| 10 | 130 (N=230) / 1 | 2 | 23 | 3 | 24/23/28/20 | 12 | 932 | 3 | 0 | 1 | 286/555 |
| 11 | 140 (N=240) / 1 | 2 | 23 | 3 | 24/24/28/20 | 11 | 948 | 12 | 0 | 2 | 272/556 |
| 12 | 148 (N=248) / 1 | 2 | 23 | 3 | 24/24/29/21 | 10 | 922 | 2 | 0 | 1 | 273/546 |
| 13 | 156 (N=256) / 1 | 2 | 24 | 3 | 25/24/29/21 | 10 | 927 | 3 | 0 | 1 | 272/560 |
| 14 | 163 (N=263) / 1 | 2 | 24 | 3 | 25/25/29/21 | 8 | 930 | 9 | 0 | 0 | 278/554 |
| 15 | 170 (N=270) / 1 | 2 | 24 | 3 | 25/25/30/21 | 8 | 921 | 4 | 0 | 1 | 274/558 |
| 16 | 176 (N=276) / 1 | 2 | 25 | 3 | 25/25/30/22 | 8 | 924 | 4 | 0 | 2 | 285/549 |
| 17 | 182 (N=282) / 1 | 2 | 25 | 3 | 25/25/30/22 | 6 | 912 | 4 | 0 | 1 | 268/564 |
| 18 | 188 (N=288) / 1 | 2 | 25 | 3 | 26/25/30/22 | 7 | 899 | 8 | 0 | 3 | 280/552 |
| 19 | 194 (N=294) / 1 | 2 | 25 | 3 | 26/25/31/22 | 7 | 903 | 12 | 0 | 5 | 268/568 |
| 20 | 199 (N=299) / 1 | 2 | 25 | 3 | 26/25/31/22 | 5 | 888 | 7 | 0 | 3 | 296/557 |
| 21 | 68 (N=368) / 2 | 3 | 19 | 4 | 27/25/31/22 | 88 | 905 | 4 | 0 | 1 | 294/554 |
| 22 | 97 (N=397) / 2 | 3 | 21 | 4 | 27/25/31/23 | 32 | 864 | 10 | 0 | 2 | 296/554 |
| 23 | 117 (N=417) / 2 | 3 | 22 | 4 | 27/25/31/23 | 21 | 899 | 5 | 0 | 0 | 278/551 |
| 24 | 132 (N=432) / 2 | 3 | 23 | 4 | 27/25/32/23 | 17 | 883 | 7 | 0 | 2 | 276/548 |
| 25 | 146 (N=446) / 2 | 3 | 24 | 4 | 27/25/32/23 | 15 | 893 | 4 | 0 | 1 | 292/562 |
| 26 | 157 (N=457) / 2 | 3 | 24 | 4 | 28/25/32/23 | 12 | 865 | 10 | 0 | 1 | 292/558 |
| 27 | 168 (N=468) / 2 | 3 | 25 | 4 | 28/25/32/23 | 12 | 875 | 6 | 0 | 0 | 264/551 |
| 28 | 178 (N=478) / 2 | 3 | 25 | 4 | 28/25/32/24 | 11 | 903 | 13 | 0 | 2 | 274/555 |
| 29 | 186 (N=486) / 2 | 3 | 25 | 4 | 28/25/32/24 | 8 | 880 | 3 | 0 | 0 | 282/557 |
| 30 | 195 (N=495) / 2 | 3 | 26 | 4 | 28/25/32/24 | 10 | 888 | 14 | 0 | 1 | 271/551 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 1 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 8.1 h (día 1)
- Primer renacimiento de saltos: 104.0 h (día 5)
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 1250 de 1340 (duración media 41 s); < 15 s: 63
- `best_launch` sin tiro alcanzable: 179 de 27496 tiros (0.7 %), abandonos por atasco: 0

## Perfil: Experto

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1590 / 1590 m | 21 | 5889 | 123.7k | 600 | 63.0 | 9600 | 28.8k / 6784 | x1.221 | 3813 | 108 |
| 2 | 1167 / 1590 m | 16 | 6529 | 104.5k | 600 | 48.0 | 14.4k | 43.2k / 6476 | x1.328 | 18.4k | 334 |
| 3 | 1024 / 1590 m | 27 | 2129 | 57.5k | 600 | 81.0 | 14.4k | 43.2k / 6556 | x1.410 | 26.6k | 1105 |
| 4 | 1379 / 1590 m | 23 | 3574 | 82.2k | 600 | 69.0 | 14.4k | 43.2k / 6480 | x1.473 | 34.9k | 2529 |
| 5 | 967 / 1590 m | 26 | 2811 | 73.1k | 600 | 78.0 | 14.4k | 57.6k / 10.0k | x1.887 | 108.0k | 4648 |
| 6 | 1446 / 1590 m | 19 | 5257 | 99.9k | 601 | 57.0 | 14.4k | 64.8k / 9366 | x2.085 | 97.1k | 3146 |
| 7 | 1096 / 1590 m | 21 | 4896 | 102.8k | 600 | 63.0 | 14.4k | 64.8k / 9318 | x2.231 | 33.6k | 4467 |
| 8 | 1240 / 1590 m | 19 | 5741 | 109.1k | 600 | 57.0 | 14.4k | 64.8k / 10.1k | x2.359 | 142.7k | 4788 |
| 9 | 886 / 1590 m | 25 | 3616 | 90.4k | 601 | 75.0 | 14.4k | 64.8k / 9942 | x2.465 | 233.1k | 1360 |
| 10 | 1694 / 1694 m | 18 | 7668 | 138.0k | 600 | 54.0 | 14.4k | 64.8k / 10.3k | x2.565 | 23.3k | 6467 |
| 11 | 1565 / 1694 m | 18 | 13.7k | 246.4k | 600 | 54.0 | 14.4k | 64.8k / 10.3k | x2.670 | 35.7k | 11.6k |
| 12 | 1273 / 1694 m | 19 | 6058 | 115.1k | 600 | 57.0 | 14.4k | 64.8k / 9438 | x2.757 | 150.8k | 1679 |
| 13 | 1630 / 1694 m | 16 | 8548 | 136.8k | 600 | 48.0 | 14.4k | 64.8k / 10.1k | x2.846 | 121.3k | 3299 |
| 14 | 1734 / 1734 m | 14 | 15.0k | 210.0k | 601 | 42.0 | 14.4k | 64.8k / 10.1k | x2.927 | 81.8k | 4914 |
| 15 | 1607 / 1734 m | 18 | 7683 | 138.3k | 600 | 54.0 | 14.4k | 64.8k / 9774 | x3.010 | 220.1k | 3845 |
| 16 | 1338 / 1734 m | 19 | 6889 | 130.9k | 600 | 57.0 | 14.4k | 64.8k / 9990 | x3.083 | 351.0k | 1331 |
| 17 | 1596 / 1734 m | 19 | 6968 | 132.4k | 600 | 57.0 | 14.4k | 64.8k / 9894 | x3.157 | 109.3k | 16.4k |
| 18 | 1177 / 1734 m | 24 | 4176 | 100.2k | 600 | 72.0 | 14.4k | 64.8k / 9924 | x3.234 | 209.5k | 13.3k |
| 19 | 1399 / 1734 m | 22 | 5894 | 129.7k | 601 | 66.0 | 14.4k | 64.8k / 10.8k | x3.503 | 339.2k | 7440 |
| 20 | 1323 / 1734 m | 21 | 7064 | 148.4k | 600 | 63.0 | 14.4k | 97.2k / 15.1k | x4.558 | 487.6k | 22.5k |
| 21 | 1463 / 1734 m | 23 | 6097 | 140.2k | 600 | 69.0 | 14.4k | 97.2k / 14.6k | x5.037 | 66.6k | 13.1k |
| 22 | 1265 / 1734 m | 27 | 6225 | 168.1k | 601 | 81.0 | 14.4k | 97.2k / 15.4k | x5.434 | 234.7k | 3583 |
| 23 | 1424 / 1734 m | 25 | 7753 | 193.8k | 600 | 75.0 | 14.4k | 97.2k / 13.9k | x5.769 | 428.5k | 18.7k |
| 24 | 1111 / 1734 m | 24 | 8271 | 198.5k | 601 | 72.0 | 14.4k | 97.2k / 14.9k | x6.076 | 627.0k | 6483 |
| 25 | 1417 / 1734 m | 23 | 8213 | 188.9k | 600 | 69.0 | 14.4k | 97.2k / 15.2k | x6.374 | 815.9k | 21.6k |
| 26 | 1153 / 1734 m | 23 | 9071 | 208.6k | 600 | 69.0 | 14.4k | 97.2k / 14.2k | x6.634 | 182.9k | 3583 |
| 27 | 1332 / 1734 m | 23 | 9412 | 216.5k | 600 | 69.0 | 14.4k | 97.2k / 14.7k | x6.904 | 399.3k | 18.7k |
| 28 | 1408 / 1734 m | 27 | 7153 | 193.1k | 600 | 81.0 | 14.4k | 97.2k / 15.2k | x7.157 | 592.5k | 33.7k |
| 29 | 1184 / 1734 m | 26 | 8342 | 216.9k | 600 | 78.0 | 14.4k | 97.2k / 14.7k | x7.389 | 809.4k | 14.4k |
| 30 | 1326 / 1734 m | 21 | 10.5k | 221.3k | 601 | 63.0 | 14.4k | 97.2k / 13.7k | x7.629 | 1.03M | 29.4k |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 50 (N=50) / 0 | 2 | 15 | 3 | 15/15/18/12 | 152 | 1142 | 21 | 0 | 1 | 444/549 |
| 2 | 71 (N=71) / 0 | 2 | 21 | 3 | 18/18/21/15 | 39 | 1187 | 4 | 0 | 0 | 437/548 |
| 3 | 86 (N=86) / 0 | 2 | 22 | 3 | 20/19/23/16 | 22 | 1241 | 4 | 0 | 1 | 439/556 |
| 4 | 97 (N=97) / 0 | 2 | 23 | 3 | 21/20/24/17 | 16 | 1234 | 3 | 0 | 1 | 449/555 |
| 5 | 59 (N=159) / 1 | 2 | 23 | 3 | 21/21/25/18 | 66 | 1227 | 3 | 0 | 0 | 453/553 |
| 6 | 84 (N=184) / 1 | 2 | 24 | 3 | 22/22/26/18 | 29 | 1182 | 1 | 0 | 0 | 427/552 |
| 7 | 101 (N=201) / 1 | 2 | 25 | 3 | 22/22/27/19 | 20 | 1185 | 14 | 0 | 0 | 429/554 |
| 8 | 115 (N=215) / 1 | 2 | 25 | 3 | 23/23/27/19 | 16 | 1144 | 8 | 0 | 0 | 434/546 |
| 9 | 126 (N=226) / 1 | 2 | 25 | 3 | 23/23/28/20 | 13 | 1132 | 8 | 0 | 0 | 438/554 |
| 10 | 136 (N=236) / 1 | 3 | 21 | 4 | 24/23/28/20 | 30 | 1133 | 12 | 0 | 0 | 453/556 |
| 11 | 146 (N=246) / 1 | 3 | 24 | 4 | 24/24/28/20 | 14 | 1124 | 8 | 0 | 0 | 451/556 |
| 12 | 154 (N=254) / 1 | 3 | 24 | 4 | 24/24/29/21 | 10 | 1123 | 10 | 0 | 0 | 431/546 |
| 13 | 162 (N=262) / 1 | 3 | 25 | 4 | 25/24/29/21 | 10 | 1123 | 12 | 0 | 0 | 448/559 |
| 14 | 169 (N=269) / 1 | 3 | 26 | 4 | 25/25/29/21 | 9 | 1124 | 17 | 0 | 0 | 450/555 |
| 15 | 176 (N=276) / 1 | 3 | 26 | 4 | 25/25/30/21 | 8 | 1125 | 19 | 0 | 2 | 445/557 |
| 16 | 182 (N=282) / 1 | 3 | 26 | 4 | 25/25/30/22 | 7 | 1113 | 9 | 0 | 0 | 443/549 |
| 17 | 188 (N=288) / 1 | 3 | 27 | 4 | 25/25/30/22 | 7 | 1135 | 12 | 0 | 0 | 447/563 |
| 18 | 194 (N=294) / 1 | 3 | 27 | 4 | 26/25/30/22 | 7 | 1079 | 7 | 0 | 0 | 444/554 |
| 19 | 14 (N=314) / 2 | 3 | 27 | 4 | 26/25/31/22 | 22 | 1108 | 20 | 0 | 1 | 462/569 |
| 20 | 80 (N=380) / 2 | 3 | 27 | 4 | 26/25/31/22 | 66 | 1100 | 20 | 0 | 1 | 442/556 |
| 21 | 105 (N=405) / 2 | 3 | 28 | 4 | 27/25/31/22 | 27 | 1082 | 9 | 0 | 1 | 449/555 |
| 22 | 124 (N=424) / 2 | 3 | 28 | 4 | 27/25/31/23 | 20 | 1093 | 13 | 0 | 1 | 451/555 |
| 23 | 139 (N=439) / 2 | 3 | 28 | 4 | 27/25/31/23 | 15 | 1064 | 8 | 0 | 0 | 435/551 |
| 24 | 152 (N=452) / 2 | 3 | 28 | 4 | 27/25/32/23 | 14 | 1063 | 11 | 0 | 0 | 438/548 |
| 25 | 164 (N=464) / 2 | 3 | 28 | 4 | 27/25/32/23 | 12 | 1077 | 9 | 0 | 0 | 450/563 |
| 26 | 174 (N=474) / 2 | 3 | 29 | 4 | 28/25/32/23 | 12 | 1066 | 11 | 0 | 0 | 443/558 |
| 27 | 184 (N=484) / 2 | 3 | 29 | 4 | 28/25/32/23 | 10 | 1032 | 10 | 0 | 1 | 422/550 |
| 28 | 193 (N=493) / 2 | 3 | 29 | 4 | 28/25/32/23 | 9 | 1034 | 12 | 0 | 0 | 439/555 |
| 29 | 201 (N=501) / 2 | 3 | 29 | 4 | 28/25/32/24 | 9 | 1036 | 16 | 0 | 2 | 445/557 |
| 30 | 209 (N=509) / 2 | 3 | 29 | 4 | 28/25/32/24 | 8 | 1040 | 8 | 0 | 0 | 428/551 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 10 min
- Primer renacimiento de saltos: 96.0 h (día 5)
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 557 de 647 (duración media 88 s); < 15 s: 12
- `best_launch` sin tiro alcanzable: 319 de 33548 tiros (1.0 %), abandonos por atasco: 0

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
| Casual | 718 m | 1505 | 1.06M | xx7. | 189 / 2 | 3 | 22 | 109 | 449.7k |
| Medio | 1003 m | 1340 | 1.66M | xx7. | 195 / 2 | 3 | 26 | 109 | 449.2k |
| Experto | 1734 m | 647 | 4.42M | xx7. | 209 / 2 | 3 | 29 | 109 | 447.1k |
| Solo gimnasio | 0 m | 0 | 0.0 | xx7. | 209 / 2 | 0 | 4 | 109 | 445.2k |

El perfil solo gimnasio termina con altura 0 m, 0 puntos de ascenso, 4 capas y etapa 0: **el gimnasio no sustituye jugar** en lo que respecta a cebollas y altura. Sí acumula multiplicador (x7.629) y mejoras de tienda (109 niveles) sin jugar, que solo tienen valor al ascender.

## Recomendaciones de balance

(Propuestas; `assets/balance.toml` NO se ha modificado.)

### Hallazgos de esta ejecución

- **La XP de la máquina de saltos es casi toda offline**: en solo gimnasio, 86.5 % de la XP viene del tiempo offline y 13.5 % de los círculos (el resto, saltos automáticos online). Tocar círculos apenas cambia nada.
- **Los puntos de lanzamiento también son casi todos offline**: 96.0 % offline frente a 4.0 % del cañón online y la recompensa de inicio. La recompensa de 3 PL por partida es irrelevante.
- **El multiplicador no distingue entre jugar y no jugar**: x7.629 en solo gimnasio frente a los perfiles que juegan (tabla de comparación). Lo que diferencia al que juega son los puntos de ascenso, las capas y la altura.
- Casual: 112 de 1415 partidas terminan en < 15 s (8 %); el día 1: 16 de 57.
- Medio: 63 de 1250 partidas terminan en < 15 s (5 %); el día 1: 11 de 45.
- Experto: 12 de 557 partidas terminan en < 15 s (2 %); el día 1: 1 de 21.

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

