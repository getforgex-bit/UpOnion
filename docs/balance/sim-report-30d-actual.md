# Informe del simulador de balance (cebolla-sim)

> **Resultados de altura PROVISIONALES**: el generador de mundo actual (`world.rs`) es un marcador simple en el que el bot puede atascarse; las alturas, tiempos por partida y tiros a ciegas deben revalidarse al integrar el generador real. Las cifras de economía de gimnasio/offline no dependen del mundo.

Parámetros: 30 días, 3 sesiones/día, 10 min/sesión, semilla 1, 24 muestras de `best_launch` por tiro. Determinista con la misma semilla.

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
| 4 | 589 / 589 m | 46 | 3251 | 149.6k | 600 | 138 | 28.2k | 338.4k / 2536 | x15.278 | 41.3k | 2979 |
| 5 | 663 / 663 m | 40 | 5601 | 224.0k | 600 | 120 | 28.2k | 338.4k / 3412 | x25.126 | 80.6k | 9550 |
| 6 | 687 / 687 m | 40 | 21.6k | 862.0k | 600 | 120 | 28.2k | 676.8k / 4552 | x101.185 | 28.3k | 8919 |
| 7 | 658 / 687 m | 42 | 32.7k | 1.37M | 601 | 126 | 28.2k | 676.8k / 4392 | x171.455 | 216.5k | 19.7k |
| 8 | 578 / 687 m | 41 | 56.3k | 2.31M | 600 | 123 | 28.2k | 676.8k / 5560 | x250.243 | 419.0k | 3208 |
| 9 | 674 / 687 m | 33 | 101.9k | 3.36M | 601 | 99.0 | 28.2k | 676.8k / 4656 | x340.663 | 204.6k | 4860 |
| 10 | 597 / 687 m | 38 | 203.1k | 7.72M | 600 | 114 | 28.2k | 902.4k / 9144 | x1592.715 | 1.08M | 737 |
| 11 | 682 / 687 m | 36 | 825.5k | 29.72M | 600 | 108 | 28.2k | 1.35M / 10.0k | x4438.533 | 10.56M | 29.6k |
| 12 | 787 / 787 m | 32 | 1.94M | 61.93M | 601 | 96.0 | 28.2k | 1.35M / 9344 | x8063.469 | 14.97M | 23.1k |
| 13 | 606 / 787 m | 31 | 3.37M | 104.62M | 600 | 93.0 | 28.2k | 1.35M / 8992 | x12871.420 | 17.12M | 7411 |
| 14 | 667 / 787 m | 27 | 6.10M | 164.59M | 601 | 81.0 | 28.2k | 1.35M / 9168 | x18974.050 | 108.90M | 36.3k |
| 15 | 929 / 929 m | 25 | 55.57M | 1.39e9 | 600 | 75.0 | 28.2k | 2.26M / 22.1k | x237568.571 | 283.12M | 19.1k |
| 16 | 1023 / 1023 m | 21 | 265.46M | 5.57e9 | 600 | 60.0 | 28.2k | 2.71M / 19.6k | x695820.716 | 743.73M | 48.0k |
| 17 | 993 / 1023 m | 21 | 598.10M | 1.26e10 | 600 | 63.0 | 28.2k | 2.71M / 20.3k | x1.42e6 | 4.44e9 | 17.0k |
| 18 | 843 / 1023 m | 23 | 970.52M | 2.23e10 | 601 | 69.0 | 28.2k | 2.71M / 22.0k | x2.54e6 | 1.57e9 | 45.8k |
| 19 | 946 / 1023 m | 18 | 9.01e9 | 1.62e11 | 600 | 54.0 | 28.2k | 3.61M / 29.9k | x3.47e7 | 1.08e10 | 14.5k |
| 20 | 1047 / 1047 m | 16 | 8.95e10 | 1.43e12 | 601 | 48.0 | 28.2k | 5.41M / 43.6k | x2.08e8 | 5.91e10 | 43.3k |
| 21 | 1177 / 1177 m | 14 | 3.83e11 | 5.36e12 | 600 | 42.0 | 28.2k | 5.41M / 42.4k | x5.98e8 | 2.30e11 | 72.2k |
| 22 | 1214 / 1214 m | 14 | 9.59e11 | 1.34e13 | 600 | 42.0 | 28.2k | 5.41M / 45.0k | x2.51e9 | 2.63e12 | 23.2k |
| 23 | 1139 / 1214 m | 14 | 7.55e13 | 1.06e15 | 600 | 42.0 | 28.2k | 10.83M / 62.7k | x1.72e11 | 5.03e13 | 52.0k |
| 24 | 1471 / 1471 m | 12 | 5.72e14 | 6.86e15 | 600 | 36.0 | 28.2k | 10.83M / 77.2k | x8.37e11 | 1.40e14 | 80.9k |
| 25 | 1471 / 1471 m | 10 | 1.53e17 | 1.53e18 | 601 | 30.0 | 28.2k | 18.05M / 156.3k | x3.38e14 | 2.41e17 | 28.4k |
| 26 | 1907 / 1907 m | 9 | 5.00e18 | 4.50e19 | 600 | 27.0 | 28.2k | 21.66M / 205.8k | x1.33e16 | 5.57e18 | 57.3k |
| 27 | 1982 / 1982 m | 8 | 1.60e22 | 1.28e23 | 601 | 24.0 | 28.2k | 43.32M / 307.2k | x2.09e19 | 2.16e22 | 86.1k |
| 28 | 2330 / 2330 m | 7 | 3.05e26 | 2.13e27 | 600 | 21.0 | 28.2k | 72.19M / 652.3k | x4.80e23 | 2.95e26 | 13.7k |
| 29 | 2615 / 2615 m | 6 | 1.59e32 | 9.52e32 | 601 | 18.0 | 28.2k | 144.38M / 1.69M | x7.04e29 | 7.36e31 | 42.5k |
| 30 | 3154 / 3154 m | 5 | 2.00e48 | 9.99e48 | 601 | 15.0 | 28.2k | 808.55M / 10.29M | x2.51e48 | 1.50e48 | 71.4k |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 80 (N=80) / 0 | 2 | 12 | 2 | 18/15/21/14 | 178 | 790 | 12 | 0 | 30 | 160/550 |
| 2 | 80 (N=180) / 1 | 2 | 17 | 2 | 21/15/25/17 | 116 | 806 | 2 | 0 | 14 | 178/547 |
| 3 | 139 (N=239) / 1 | 3 | 17 | 3 | 22/15/26/19 | 81 | 807 | 0 | 0 | 7 | 164/556 |
| 4 | 174 (N=274) / 1 | 3 | 21 | 3 | 23/15/28/20 | 43 | 810 | 2 | 0 | 1 | 174/555 |
| 5 | 24 (N=324) / 2 | 3 | 23 | 3 | 24/15/29/20 | 55 | 809 | 5 | 0 | 2 | 174/553 |
| 6 | 164 (N=464) / 2 | 4 | 24 | 4 | 25/15/30/20 | 166 | 800 | 3 | 0 | 0 | 150/552 |
| 7 | 217 (N=517) / 2 | 4 | 27 | 4 | 26/15/30/20 | 57 | 784 | 6 | 0 | 2 | 148/554 |
| 8 | 255 (N=555) / 2 | 4 | 29 | 4 | 27/15/31/20 | 42 | 799 | 9 | 0 | 1 | 171/546 |
| 9 | 286 (N=586) / 2 | 5 | 27 | 5 | 27/15/32/20 | 58 | 807 | 4 | 0 | 0 | 159/553 |
| 10 | 141 (N=741) / 3 | 5 | 31 | 5 | 28/15/32/20 | 161 | 770 | 7 | 0 | 3 | 172/556 |
| 11 | 244 (N=844) / 3 | 5 | 34 | 5 | 28/15/32/20 | 106 | 797 | 8 | 0 | 1 | 167/556 |
| 12 | 304 (N=904) / 3 | 6 | 35 | 6 | 28/15/33/20 | 95 | 787 | 17 | 0 | 0 | 155/547 |
| 13 | 351 (N=951) / 3 | 6 | 38 | 6 | 29/15/33/20 | 51 | 788 | 2 | 0 | 0 | 157/559 |
| 14 | 390 (N=990) / 3 | 6 | 39 | 6 | 29/15/33/20 | 40 | 785 | 4 | 0 | 0 | 163/555 |
| 15 | 244 (N=1244) / 4 | 7 | 43 | 7 | 29/15/34/20 | 298 | 809 | 0 | 0 | 0 | 181/558 |
| 16 | 352 (N=1352) / 4 | 8 | 46 | 8 | 29/15/34/20 | 154 | 812 | 6 | 0 | 0 | 162/548 |
| 17 | 424 (N=1424) / 4 | 8 | 49 | 8 | 29/15/35/20 | 76 | 802 | 11 | 0 | 0 | 169/564 |
| 18 | 482 (N=1482) / 4 | 9 | 50 | 9 | 29/15/35/20 | 107 | 798 | 8 | 0 | 0 | 182/553 |
| 19 | 245 (N=1745) / 5 | 10 | 51 | 10 | 30/15/35/20 | 319 | 803 | 10 | 1 | 0 | 160/570 |
| 20 | 425 (N=1925) / 5 | 11 | 57 | 11 | 30/15/35/20 | 244 | 795 | 5 | 0 | 0 | 185/556 |
| 21 | 531 (N=2031) / 5 | 11 | 64 | 11 | 30/15/35/20 | 113 | 816 | 6 | 0 | 0 | 179/555 |
| 22 | 75 (N=2175) / 6 | 12 | 65 | 12 | 30/15/36/20 | 210 | 798 | 2 | 0 | 0 | 153/555 |
| 23 | 500 (N=2600) / 6 | 14 | 75 | 14 | 30/15/36/20 | 576 | 816 | 12 | 1 | 0 | 133/551 |
| 24 | 659 (N=2759) / 6 | 15 | 80 | 15 | 30/15/36/20 | 242 | 804 | 11 | 1 | 0 | 159/547 |
| 25 | 562 (N=3362) / 7 | 17 | 94 | 17 | 31/15/36/20 | 790 | 809 | 1 | 0 | 0 | 164/563 |
| 26 | 131 (N=3731) / 8 | 19 | 102 | 19 | 31/15/36/20 | 569 | 822 | 2 | 0 | 0 | 168/559 |
| 27 | 871 (N=4471) / 8 | 23 | 121 | 23 | 31/15/36/20 | 1201 | 816 | 7 | 0 | 0 | 158/550 |
| 28 | 980 (N=5480) / 9 | 28 | 144 | 28 | 31/15/37/20 | 1699 | 818 | 4 | 0 | 0 | 168/555 |
| 29 | 307 (N=6907) / 11 | 34 | 178 | 34 | 31/15/37/20 | 2426 | 825 | 7 | 0 | 0 | 173/558 |
| 30 | 700 (N=11200) / 14 | 52 | 269 | 52 | 31/15/37/20 | 8356 | 816 | 4 | 0 | 0 | 162/551 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 5 min
- Primer renacimiento de saltos: 32.0 h (día 2)
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 746 de 839 (duración media 63 s); < 15 s: 61
- `best_launch` sin tiro alcanzable: 177 de 24098 tiros (0.7 %), abandonos por atasco: 3

## Perfil: Medio

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 689 / 689 m | 59 | 578 | 34.1k | 600 | 177 | 18.8k | 112.8k / 2128 | x2.217 | 233 | 29.1 |
| 2 | 635 / 689 m | 56 | 1380 | 77.3k | 600 | 168 | 28.2k | 225.6k / 3732 | x6.056 | 31.3k | 246 |
| 3 | 720 / 720 m | 38 | 4417 | 167.9k | 601 | 114 | 28.2k | 338.4k / 4088 | x10.893 | 18.6k | 7081 |
| 4 | 688 / 720 m | 42 | 7223 | 303.4k | 600 | 126 | 28.2k | 338.4k / 3820 | x15.430 | 137.2k | 2796 |
| 5 | 740 / 740 m | 36 | 9870 | 355.3k | 600 | 108 | 28.2k | 338.4k / 5592 | x25.631 | 11.3k | 9355 |
| 6 | 613 / 740 m | 40 | 30.2k | 1.21M | 600 | 120 | 28.2k | 676.8k / 8440 | x102.197 | 161.6k | 8724 |
| 7 | 751 / 751 m | 46 | 45.9k | 2.11M | 600 | 138 | 28.2k | 676.8k / 8288 | x171.455 | 868.2k | 19.5k |
| 8 | 761 / 761 m | 40 | 79.1k | 3.17M | 601 | 120 | 28.2k | 676.8k / 7600 | x250.243 | 129.1k | 3022 |
| 9 | 615 / 761 m | 38 | 112.4k | 4.27M | 600 | 114 | 28.2k | 676.8k / 8800 | x344.070 | 1.36M | 4688 |
| 10 | 700 / 761 m | 38 | 298.1k | 11.33M | 601 | 114 | 28.2k | 902.4k / 13.5k | x1592.715 | 3.69M | 566 |
| 11 | 706 / 761 m | 37 | 1.23M | 45.35M | 600 | 111 | 28.2k | 1.35M / 16.1k | x4438.533 | 5.90M | 29.5k |
| 12 | 769 / 769 m | 31 | 3.02M | 93.48M | 600 | 93.0 | 28.2k | 1.35M / 16.4k | x8144.103 | 15.09M | 22.9k |
| 13 | 951 / 951 m | 31 | 5.17M | 160.15M | 600 | 93.0 | 28.2k | 1.35M / 17.5k | x13000.134 | 53.90M | 7239 |
| 14 | 1045 / 1045 m | 27 | 8.94M | 241.39M | 601 | 81.0 | 28.2k | 1.35M / 16.3k | x19163.791 | 40.48M | 36.1k |
| 15 | 893 / 1045 m | 28 | 62.72M | 1.76e9 | 600 | 84.0 | 28.2k | 2.26M / 34.6k | x239944.257 | 283.52M | 19.0k |
| 16 | 1019 / 1045 m | 22 | 363.35M | 7.99e9 | 600 | 66.0 | 28.2k | 2.71M / 34.3k | x695820.716 | 1.85e9 | 47.8k |
| 17 | 806 / 1045 m | 23 | 712.02M | 1.64e10 | 600 | 69.0 | 28.2k | 2.71M / 33.1k | x1.44e6 | 1.20e9 | 16.8k |
| 18 | 900 / 1045 m | 22 | 1.35e9 | 2.96e10 | 601 | 66.0 | 28.2k | 2.71M / 31.8k | x2.56e6 | 6.22e9 | 45.7k |
| 19 | 1166 / 1166 m | 16 | 4.39e10 | 7.02e11 | 600 | 48.0 | 28.2k | 4.51M / 61.0k | x7.47e7 | 1.09e11 | 14.3k |
| 20 | 1642 / 1642 m | 16 | 1.96e11 | 3.14e12 | 600 | 45.0 | 28.2k | 5.41M / 69.4k | x3.10e8 | 1.89e11 | 43.2k |
| 21 | 1134 / 1642 m | 14 | 7.21e11 | 1.01e13 | 600 | 42.0 | 28.2k | 5.41M / 65.7k | x8.06e8 | 7.87e11 | 72.0k |
| 22 | 1080 / 1642 m | 15 | 1.08e13 | 1.62e14 | 601 | 45.0 | 28.2k | 7.22M / 114.4k | x3.05e10 | 9.78e12 | 23.0k |
| 23 | 1313 / 1642 m | 14 | 2.10e14 | 2.95e15 | 600 | 42.0 | 28.2k | 10.83M / 134.0k | x3.19e11 | 1.58e14 | 51.9k |
| 24 | 1585 / 1642 m | 11 | 1.88e15 | 2.07e16 | 600 | 33.0 | 28.2k | 10.83M / 171.3k | x3.61e12 | 1.26e15 | 80.7k |
| 25 | 1714 / 1714 m | 10 | 7.09e17 | 7.09e18 | 600 | 30.0 | 28.2k | 21.66M / 282.6k | x9.13e14 | 1.71e18 | 28.3k |
| 26 | 2063 / 2063 m | 9 | 1.17e21 | 1.06e22 | 601 | 27.0 | 28.2k | 28.88M / 401.9k | x1.02e18 | 9.72e20 | 57.1k |
| 27 | 2163 / 2163 m | 8 | 7.53e22 | 6.02e23 | 600 | 24.0 | 28.2k | 43.32M / 730.6k | x1.83e20 | 5.97e22 | 85.9k |
| 28 | 2114 / 2163 m | 7 | 2.30e27 | 1.61e28 | 600 | 21.0 | 28.2k | 86.63M / 1.39M | x6.70e24 | 2.10e27 | 13.6k |
| 29 | 2489 / 2489 m | 7 | 4.12e37 | 2.88e38 | 600 | 21.0 | 28.2k | 231.01M / 4.66M | x3.60e35 | 5.70e37 | 42.4k |
| 30 | 3435 / 3435 m | 5 | 2.81e56 | 1.41e57 | 600 | 15.0 | 28.2k | 1.62e9 / 38.32M | x1.21e56 | 1.38e55 | 71.2k |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 80 (N=80) / 0 | 2 | 16 | 2 | 18/15/21/14 | 182 | 969 | 12 | 0 | 15 | 273/549 |
| 2 | 81 (N=181) / 1 | 2 | 19 | 2 | 21/15/25/17 | 115 | 979 | 3 | 0 | 4 | 301/548 |
| 3 | 140 (N=240) / 1 | 3 | 21 | 3 | 22/15/26/19 | 83 | 973 | 1 | 0 | 2 | 273/556 |
| 4 | 175 (N=275) / 1 | 3 | 23 | 3 | 23/15/28/20 | 41 | 943 | 4 | 0 | 0 | 267/556 |
| 5 | 26 (N=326) / 2 | 4 | 19 | 4 | 24/15/29/20 | 73 | 934 | 9 | 0 | 2 | 270/552 |
| 6 | 165 (N=465) / 2 | 4 | 26 | 4 | 25/15/30/20 | 148 | 910 | 12 | 0 | 2 | 277/552 |
| 7 | 217 (N=517) / 2 | 4 | 28 | 4 | 26/15/30/20 | 55 | 913 | 17 | 0 | 3 | 280/554 |
| 8 | 255 (N=555) / 2 | 5 | 25 | 5 | 27/15/31/20 | 65 | 896 | 14 | 0 | 3 | 263/546 |
| 9 | 287 (N=587) / 2 | 5 | 29 | 5 | 27/15/32/20 | 37 | 894 | 9 | 0 | 0 | 285/554 |
| 10 | 141 (N=741) / 3 | 5 | 32 | 5 | 28/15/32/20 | 159 | 891 | 8 | 0 | 1 | 274/556 |
| 11 | 244 (N=844) / 3 | 6 | 32 | 6 | 28/15/32/20 | 136 | 893 | 14 | 0 | 1 | 261/556 |
| 12 | 305 (N=905) / 3 | 6 | 37 | 6 | 28/15/33/20 | 67 | 897 | 11 | 0 | 0 | 279/547 |
| 13 | 352 (N=952) / 3 | 6 | 39 | 6 | 29/15/33/20 | 50 | 871 | 10 | 0 | 1 | 287/559 |
| 14 | 391 (N=991) / 3 | 7 | 38 | 7 | 29/15/33/20 | 76 | 878 | 7 | 0 | 1 | 277/555 |
| 15 | 245 (N=1245) / 4 | 7 | 44 | 7 | 29/15/34/20 | 262 | 889 | 8 | 0 | 0 | 293/558 |
| 16 | 352 (N=1352) / 4 | 8 | 47 | 8 | 29/15/34/20 | 153 | 884 | 2 | 0 | 0 | 285/549 |
| 17 | 425 (N=1425) / 4 | 9 | 46 | 9 | 29/15/35/20 | 121 | 888 | 8 | 0 | 0 | 275/563 |
| 18 | 483 (N=1483) / 4 | 9 | 51 | 9 | 29/15/35/20 | 63 | 885 | 20 | 1 | 0 | 275/554 |
| 19 | 322 (N=1822) / 5 | 10 | 58 | 10 | 30/15/35/20 | 401 | 888 | 10 | 0 | 0 | 275/569 |
| 20 | 465 (N=1965) / 5 | 11 | 62 | 11 | 30/15/35/20 | 205 | 882 | 3 | 0 | 0 | 275/556 |
| 21 | 561 (N=2061) / 5 | 12 | 63 | 12 | 30/15/35/20 | 160 | 887 | 5 | 0 | 0 | 286/555 |
| 22 | 326 (N=2426) / 6 | 13 | 71 | 13 | 30/15/36/20 | 443 | 875 | 3 | 0 | 0 | 277/554 |
| 23 | 562 (N=2662) / 6 | 14 | 79 | 14 | 30/15/36/20 | 317 | 896 | 4 | 0 | 0 | 293/552 |
| 24 | 106 (N=2906) / 7 | 15 | 84 | 15 | 30/15/36/20 | 328 | 880 | 3 | 0 | 0 | 258/548 |
| 25 | 662 (N=3462) / 7 | 18 | 97 | 18 | 31/15/36/20 | 834 | 911 | 10 | 0 | 0 | 298/562 |
| 26 | 567 (N=4167) / 8 | 22 | 114 | 22 | 31/15/36/20 | 1145 | 907 | 13 | 1 | 0 | 265/558 |
| 27 | 189 (N=4689) / 9 | 24 | 124 | 24 | 31/15/36/20 | 774 | 893 | 10 | 0 | 0 | 274/551 |
| 28 | 245 (N=5745) / 10 | 29 | 149 | 29 | 31/15/37/20 | 1773 | 905 | 9 | 0 | 0 | 278/554 |
| 29 | 428 (N=8228) / 12 | 40 | 209 | 40 | 31/15/37/20 | 4503 | 896 | 15 | 1 | 0 | 250/558 |
| 30 | 978 (N=12978) / 15 | 62 | 313 | 62 | 31/15/37/20 | 10588 | 901 | 17 | 1 | 0 | 275/551 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 4 min
- Primer renacimiento de saltos: 32.0 h (día 2)
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 692 de 786 (duración media 68 s); < 15 s: 35
- `best_launch` sin tiro alcanzable: 271 de 27108 tiros (1.0 %), abandonos por atasco: 4

## Perfil: Experto

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1288 / 1288 m | 28 | 3489 | 97.7k | 600 | 84.0 | 18.8k | 112.8k / 3310 | x2.217 | 17.6k | 1579 |
| 2 | 1385 / 1385 m | 24 | 10.6k | 254.9k | 600 | 72.0 | 28.2k | 225.6k / 5676 | x6.056 | 18.0k | 56.6 |
| 3 | 1193 / 1385 m | 25 | 15.9k | 396.3k | 600 | 72.0 | 28.2k | 338.4k / 6612 | x10.893 | 137.2k | 6849 |
| 4 | 1565 / 1565 m | 21 | 27.4k | 574.4k | 600 | 63.0 | 28.2k | 338.4k / 6536 | x15.430 | 129.8k | 2501 |
| 5 | 1553 / 1565 m | 18 | 50.1k | 901.4k | 600 | 54.0 | 28.2k | 338.4k / 9252 | x26.408 | 241.4k | 9006 |
| 6 | 1277 / 1565 m | 21 | 190.1k | 3.99M | 600 | 63.0 | 28.2k | 676.8k / 13.3k | x102.197 | 1.57M | 8318 |
| 7 | 1641 / 1641 m | 16 | 325.8k | 5.21M | 601 | 48.0 | 28.2k | 676.8k / 12.9k | x173.170 | 1.10M | 19.0k |
| 8 | 1744 / 1744 m | 16 | 489.8k | 7.84M | 600 | 48.0 | 28.2k | 676.8k / 13.6k | x252.746 | 4.20M | 2454 |
| 9 | 1653 / 1744 m | 16 | 682.3k | 10.92M | 600 | 48.0 | 28.2k | 676.8k / 13.1k | x347.510 | 4.47M | 4054 |
| 10 | 1934 / 1934 m | 18 | 1.71M | 30.83M | 600 | 54.0 | 28.2k | 902.4k / 21.8k | x1608.642 | 2.81M | 32.9k |
| 11 | 1868 / 1934 m | 19 | 5.45M | 103.63M | 601 | 57.0 | 28.2k | 1.35M / 27.1k | x4482.919 | 17.89M | 28.7k |
| 12 | 1274 / 1934 m | 19 | 11.07M | 210.30M | 600 | 57.0 | 28.2k | 1.35M / 26.2k | x8225.544 | 106.84M | 22.2k |
| 13 | 2197 / 2197 m | 15 | 24.58M | 368.77M | 600 | 45.0 | 28.2k | 1.35M / 27.2k | x13130.136 | 38.78M | 6407 |
| 14 | 1525 / 2197 m | 15 | 31.13M | 466.96M | 600 | 45.0 | 28.2k | 1.35M / 27.7k | x19355.429 | 96.21M | 35.3k |
| 15 | 1288 / 2197 m | 19 | 203.18M | 3.86e9 | 600 | 57.0 | 28.2k | 2.26M / 50.2k | x242343.699 | 547.22M | 18.1k |
| 16 | 1499 / 2197 m | 15 | 1.01e9 | 1.52e10 | 600 | 45.0 | 28.2k | 2.71M / 52.3k | x702778.923 | 4.83e9 | 46.9k |
| 17 | 1531 / 2197 m | 16 | 1.84e9 | 2.95e10 | 600 | 48.0 | 28.2k | 2.71M / 53.8k | x1.45e6 | 9.14e9 | 15.9k |
| 18 | 1526 / 2197 m | 13 | 5.35e9 | 6.95e10 | 600 | 39.0 | 28.2k | 2.71M / 52.3k | x2.59e6 | 1.88e9 | 44.7k |
| 19 | 1606 / 2197 m | 11 | 8.96e10 | 9.86e11 | 601 | 33.0 | 28.2k | 4.51M / 108.1k | x7.70e7 | 2.13e11 | 13.4k |
| 20 | 2172 / 2197 m | 10 | 6.03e11 | 6.03e12 | 600 | 30.0 | 28.2k | 5.41M / 114.9k | x3.16e8 | 3.68e11 | 42.2k |
| 21 | 1697 / 2197 m | 11 | 1.65e12 | 1.82e13 | 600 | 33.0 | 28.2k | 5.41M / 98.9k | x8.22e8 | 3.40e12 | 71.0k |
| 22 | 1799 / 2197 m | 10 | 2.86e13 | 2.86e14 | 601 | 30.0 | 28.2k | 7.22M / 181.5k | x3.08e10 | 2.73e13 | 22.0k |
| 23 | 2619 / 2619 m | 8 | 7.21e14 | 5.77e15 | 600 | 24.0 | 28.2k | 10.83M / 199.6k | x3.25e11 | 2.95e14 | 50.8k |
| 24 | 2384 / 2619 m | 10 | 3.75e15 | 3.75e16 | 600 | 30.0 | 28.2k | 10.83M / 272.9k | x3.95e12 | 3.71e15 | 79.7k |
| 25 | 3026 / 3026 m | 8 | 1.45e18 | 1.16e19 | 600 | 24.0 | 28.2k | 21.66M / 440.1k | x9.32e14 | 1.78e18 | 27.2k |
| 26 | 2773 / 3026 m | 7 | 1.42e21 | 9.95e21 | 600 | 21.0 | 28.2k | 28.88M / 674.0k | x1.05e18 | 3.74e20 | 56.0k |
| 27 | 3530 / 3530 m | 6 | 1.23e23 | 7.36e23 | 600 | 18.0 | 28.2k | 43.32M / 1.16M | x2.19e20 | 9.14e22 | 84.9k |
| 28 | 2926 / 3530 m | 6 | 3.98e27 | 2.39e28 | 600 | 18.0 | 28.2k | 86.63M / 2.29M | x8.26e24 | 3.50e27 | 12.5k |
| 29 | 4044 / 4044 m | 5 | 1.04e38 | 5.18e38 | 601 | 15.0 | 28.2k | 231.01M / 7.73M | x5.47e35 | 4.46e36 | 41.3k |
| 30 | 4037 / 4044 m | 4 | 1.66e55 | 6.64e55 | 600 | 12.0 | 28.2k | 1.62e9 / 59.60M | x2.55e56 | 1.49e55 | 70.1k |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 80 (N=80) / 0 | 2 | 19 | 2 | 17/15/21/14 | 184 | 1205 | 24 | 0 | 2 | 442/549 |
| 2 | 81 (N=181) / 1 | 3 | 22 | 3 | 21/15/25/17 | 134 | 1253 | 5 | 0 | 0 | 451/548 |
| 3 | 140 (N=240) / 1 | 3 | 24 | 3 | 22/15/26/19 | 65 | 1196 | 6 | 0 | 0 | 432/556 |
| 4 | 175 (N=275) / 1 | 4 | 23 | 4 | 23/15/28/20 | 61 | 1133 | 5 | 0 | 0 | 456/556 |
| 5 | 29 (N=329) / 2 | 4 | 26 | 4 | 24/15/29/20 | 60 | 1125 | 9 | 0 | 0 | 441/552 |
| 6 | 165 (N=465) / 2 | 4 | 29 | 4 | 25/15/30/20 | 141 | 1104 | 10 | 0 | 0 | 458/552 |
| 7 | 218 (N=518) / 2 | 5 | 29 | 5 | 26/15/30/20 | 82 | 1117 | 10 | 0 | 0 | 446/553 |
| 8 | 256 (N=556) / 2 | 5 | 31 | 5 | 27/15/31/20 | 42 | 1085 | 12 | 0 | 0 | 452/547 |
| 9 | 288 (N=588) / 2 | 5 | 33 | 5 | 27/15/32/20 | 35 | 1093 | 10 | 0 | 0 | 431/553 |
| 10 | 142 (N=742) / 3 | 6 | 31 | 6 | 27/15/32/20 | 186 | 1088 | 13 | 0 | 0 | 443/556 |
| 11 | 245 (N=845) / 3 | 6 | 37 | 6 | 28/15/32/20 | 110 | 1049 | 10 | 0 | 0 | 443/556 |
| 12 | 306 (N=906) / 3 | 6 | 39 | 6 | 28/15/33/20 | 64 | 1061 | 11 | 0 | 0 | 441/547 |
| 13 | 353 (N=953) / 3 | 7 | 40 | 7 | 29/15/33/20 | 87 | 1084 | 26 | 0 | 0 | 453/559 |
| 14 | 392 (N=992) / 3 | 7 | 42 | 7 | 29/15/33/20 | 41 | 1026 | 13 | 0 | 0 | 458/555 |
| 15 | 246 (N=1246) / 4 | 8 | 44 | 8 | 29/15/34/20 | 301 | 1032 | 24 | 0 | 0 | 423/557 |
| 16 | 353 (N=1353) / 4 | 8 | 49 | 8 | 29/15/34/20 | 112 | 1025 | 7 | 0 | 0 | 440/549 |
| 17 | 426 (N=1426) / 4 | 9 | 50 | 9 | 29/15/35/20 | 123 | 1002 | 9 | 0 | 0 | 446/564 |
| 18 | 484 (N=1484) / 4 | 9 | 54 | 9 | 29/15/35/20 | 62 | 1027 | 10 | 0 | 0 | 440/553 |
| 19 | 325 (N=1825) / 5 | 10 | 59 | 10 | 30/15/35/20 | 401 | 1012 | 7 | 0 | 0 | 451/569 |
| 20 | 467 (N=1967) / 5 | 11 | 64 | 11 | 30/15/35/20 | 205 | 975 | 15 | 0 | 0 | 454/557 |
| 21 | 563 (N=2063) / 5 | 12 | 66 | 12 | 30/15/35/20 | 161 | 989 | 9 | 0 | 0 | 436/554 |
| 22 | 327 (N=2427) / 6 | 13 | 73 | 13 | 30/15/36/20 | 441 | 1001 | 7 | 0 | 0 | 457/555 |
| 23 | 564 (N=2664) / 6 | 15 | 78 | 15 | 30/15/36/20 | 393 | 999 | 15 | 0 | 0 | 431/551 |
| 24 | 115 (N=2915) / 7 | 16 | 82 | 16 | 30/15/36/20 | 339 | 996 | 27 | 1 | 0 | 423/548 |
| 25 | 664 (N=3464) / 7 | 18 | 99 | 18 | 31/15/36/20 | 748 | 963 | 15 | 0 | 0 | 454/562 |
| 26 | 570 (N=4170) / 8 | 22 | 114 | 22 | 31/15/36/20 | 1144 | 979 | 16 | 0 | 0 | 448/557 |
| 27 | 207 (N=4707) / 9 | 24 | 125 | 24 | 31/15/36/20 | 790 | 979 | 22 | 0 | 0 | 423/551 |
| 28 | 266 (N=5766) / 10 | 29 | 151 | 29 | 31/15/37/20 | 1777 | 993 | 17 | 0 | 0 | 446/555 |
| 29 | 470 (N=8270) / 12 | 41 | 209 | 41 | 31/15/37/20 | 4730 | 981 | 20 | 0 | 0 | 437/557 |
| 30 | 1053 (N=13053) / 15 | 60 | 307 | 60 | 31/15/37/20 | 9786 | 998 | 27 | 1 | 0 | 438/552 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 2 min
- Primer renacimiento de saltos: 32.0 h (día 2)
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 338 de 430 (duración media 129 s); < 15 s: 2
- `best_launch` sin tiro alcanzable: 411 de 31570 tiros (1.3 %), abandonos por atasco: 2

## Perfil: Solo gimnasio

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 / 0 m | 0 | 0.0 | 0.0 | 599 | 0.0 | 18.8k | 112.8k / 3450 | x2.217 | 0.0 | 1494 |
| 2 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 225.6k / 5586 | x6.056 | 0.0 | 4242 |
| 3 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 338.4k / 6552 | x10.893 | 0.0 | 6620 |
| 4 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 338.4k / 6340 | x15.430 | 0.0 | 2209 |
| 5 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 338.4k / 8720 | x26.146 | 0.0 | 8660 |
| 6 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 676.8k / 13.1k | x102.197 | 0.0 | 7909 |
| 7 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 676.8k / 12.7k | x173.170 | 0.0 | 18.6k |
| 8 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 676.8k / 13.1k | x252.746 | 0.0 | 1948 |
| 9 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 676.8k / 13.7k | x344.070 | 0.0 | 3500 |
| 10 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 902.4k / 21.4k | x1608.642 | 0.0 | 32.3k |
| 11 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 1.35M / 26.8k | x4482.919 | 0.0 | 28.1k |
| 12 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 1.35M / 26.0k | x8225.544 | 0.0 | 21.4k |
| 13 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 1.35M / 26.8k | x13130.136 | 0.0 | 5639 |
| 14 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 1.35M / 27.4k | x19355.429 | 0.0 | 34.4k |
| 15 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 2.26M / 51.7k | x242343.699 | 0.0 | 17.2k |
| 16 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 2.71M / 55.2k | x709806.712 | 0.0 | 46.0k |
| 17 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 2.71M / 57.2k | x1.45e6 | 0.0 | 14.9k |
| 18 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 2.71M / 55.2k | x2.59e6 | 0.0 | 43.7k |
| 19 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 4.51M / 110.8k | x7.70e7 | 0.0 | 12.3k |
| 20 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 5.41M / 113.1k | x3.16e8 | 0.0 | 41.1k |
| 21 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 5.41M / 98.9k | x8.22e8 | 0.0 | 69.9k |
| 22 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 7.22M / 182.5k | x3.08e10 | 0.0 | 20.9k |
| 23 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 10.83M / 198.4k | x3.25e11 | 0.0 | 49.7k |
| 24 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 10.83M / 296.3k | x4.03e12 | 0.0 | 78.5k |
| 25 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 21.66M / 422.4k | x9.32e14 | 0.0 | 26.0k |
| 26 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 28.88M / 686.8k | x1.05e18 | 0.0 | 54.8k |
| 27 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 43.32M / 1.15M | x2.15e20 | 0.0 | 83.6k |
| 28 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 86.63M / 2.25M | x8.18e24 | 0.0 | 11.2k |
| 29 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 231.01M / 8.10M | x5.47e35 | 0.0 | 40.0k |
| 30 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 28.2k | 1.62e9 / 59.52M | x2.60e56 | 0.0 | 68.8k |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 80 (N=80) / 0 | 0 | 3 | 0 | 17/15/21/14 | 147 | 0 | 0 | 0 | 0 | 456/549 |
| 2 | 81 (N=181) / 1 | 0 | 3 | 0 | 21/15/24/17 | 112 | 0 | 0 | 0 | 0 | 458/547 |
| 3 | 140 (N=240) / 1 | 0 | 3 | 0 | 22/15/26/19 | 64 | 0 | 0 | 0 | 0 | 441/556 |
| 4 | 175 (N=275) / 1 | 0 | 3 | 0 | 23/15/28/20 | 39 | 0 | 0 | 0 | 0 | 442/556 |
| 5 | 28 (N=328) / 2 | 0 | 3 | 0 | 24/15/29/20 | 56 | 0 | 0 | 0 | 0 | 431/552 |
| 6 | 165 (N=465) / 2 | 0 | 3 | 0 | 25/15/30/20 | 139 | 0 | 0 | 0 | 0 | 453/552 |
| 7 | 218 (N=518) / 2 | 0 | 3 | 0 | 26/15/30/20 | 54 | 0 | 0 | 0 | 0 | 437/553 |
| 8 | 256 (N=556) / 2 | 0 | 3 | 0 | 27/15/31/20 | 40 | 0 | 0 | 0 | 0 | 441/546 |
| 9 | 287 (N=587) / 2 | 0 | 3 | 0 | 27/15/32/20 | 32 | 0 | 0 | 0 | 0 | 447/553 |
| 10 | 142 (N=742) / 3 | 0 | 3 | 0 | 27/15/32/20 | 156 | 0 | 0 | 0 | 0 | 438/556 |
| 11 | 245 (N=845) / 3 | 0 | 3 | 0 | 28/15/32/20 | 104 | 0 | 0 | 0 | 0 | 427/556 |
| 12 | 306 (N=906) / 3 | 0 | 3 | 0 | 28/15/33/20 | 62 | 0 | 0 | 0 | 0 | 440/546 |
| 13 | 353 (N=953) / 3 | 0 | 3 | 0 | 29/15/33/20 | 48 | 0 | 0 | 0 | 0 | 451/560 |
| 14 | 392 (N=992) / 3 | 0 | 3 | 0 | 29/15/33/20 | 39 | 0 | 0 | 0 | 0 | 456/554 |
| 15 | 246 (N=1246) / 4 | 0 | 3 | 0 | 29/15/34/20 | 256 | 0 | 0 | 0 | 0 | 438/557 |
| 16 | 354 (N=1354) / 4 | 0 | 3 | 0 | 29/15/34/20 | 108 | 0 | 0 | 0 | 0 | 454/549 |
| 17 | 426 (N=1426) / 4 | 0 | 3 | 0 | 29/15/35/20 | 73 | 0 | 0 | 0 | 0 | 475/564 |
| 18 | 484 (N=1484) / 4 | 0 | 3 | 0 | 29/15/35/20 | 58 | 0 | 0 | 0 | 0 | 463/552 |
| 19 | 325 (N=1825) / 5 | 0 | 3 | 0 | 30/15/35/20 | 343 | 0 | 0 | 0 | 0 | 458/570 |
| 20 | 467 (N=1967) / 5 | 0 | 3 | 0 | 30/15/35/20 | 142 | 0 | 0 | 0 | 0 | 449/556 |
| 21 | 563 (N=2063) / 5 | 0 | 3 | 0 | 30/15/35/20 | 96 | 0 | 0 | 0 | 0 | 438/554 |
| 22 | 327 (N=2427) / 6 | 0 | 3 | 0 | 30/15/36/20 | 366 | 0 | 0 | 0 | 0 | 460/555 |
| 23 | 564 (N=2664) / 6 | 0 | 3 | 0 | 30/15/36/20 | 237 | 0 | 0 | 0 | 0 | 435/550 |
| 24 | 117 (N=2917) / 7 | 0 | 3 | 0 | 30/15/36/20 | 254 | 0 | 0 | 0 | 0 | 457/549 |
| 25 | 664 (N=3464) / 7 | 0 | 3 | 0 | 31/15/36/20 | 548 | 0 | 0 | 0 | 0 | 439/562 |
| 26 | 570 (N=4170) / 8 | 0 | 3 | 0 | 31/15/36/20 | 707 | 0 | 0 | 0 | 0 | 446/558 |
| 27 | 205 (N=4705) / 9 | 0 | 3 | 0 | 31/15/36/20 | 536 | 0 | 0 | 0 | 0 | 435/548 |
| 28 | 265 (N=5765) / 10 | 0 | 3 | 0 | 31/15/37/20 | 1062 | 0 | 0 | 0 | 0 | 442/556 |
| 29 | 470 (N=8270) / 12 | 0 | 3 | 0 | 31/15/37/20 | 2507 | 0 | 0 | 0 | 0 | 447/557 |
| 30 | 1055 (N=13055) / 15 | 0 | 3 | 0 | 31/15/37/20 | 4788 | 0 | 0 | 0 | 0 | 439/552 |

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
| Casual | 3154 m | 839 | 9.99e48 | xx2. | 700 / 14 | 52 | 269 | 103 | 857.1k |
| Medio | 3435 m | 786 | 1.41e57 | xx1. | 978 / 15 | 62 | 313 | 103 | 857.0k |
| Experto | 4044 m | 430 | 6.64e55 | xx2. | 1053 / 15 | 60 | 307 | 103 | 855.9k |
| Solo gimnasio | 0 m | 0 | 0.0 | xx2. | 1055 / 15 | 0 | 3 | 103 | 854.6k |

El perfil solo gimnasio termina con altura 0 m, 0 puntos de ascenso, 3 capas y etapa 0: **el gimnasio no sustituye jugar** en lo que respecta a cebollas y altura. Sí acumula multiplicador (x2.60e56) y mejoras de tienda (103 niveles) sin jugar, que solo tienen valor al ascender.

## Recomendaciones de balance

(Propuestas; `assets/balance.toml` NO se ha modificado.)

### Hallazgos de esta ejecución

- **La XP de la máquina de saltos es casi toda offline**: en solo gimnasio, 96.6 % de la XP viene del tiempo offline y 3.4 % de los círculos (el resto, saltos automáticos online). Tocar círculos apenas cambia nada.
- **Los puntos de lanzamiento también son casi todos offline**: 97.9 % offline frente a 2.1 % del cañón online y la recompensa de inicio. La recompensa de 3 PL por partida es irrelevante.
- **El multiplicador no distingue entre jugar y no jugar**: x260336302519460842808370313619151641262907722599369801728.000 en solo gimnasio frente a los perfiles que juegan (tabla de comparación). Lo que diferencia al que juega son los puntos de ascenso, las capas y la altura.
- Casual: 61 de 746 partidas terminan en < 15 s (8 %); el día 1: 30 de 77.
- Medio: 35 de 692 partidas terminan en < 15 s (5 %); el día 1: 15 de 59.
- Experto: 2 de 338 partidas terminan en < 15 s (1 %); el día 1: 2 de 28.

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

