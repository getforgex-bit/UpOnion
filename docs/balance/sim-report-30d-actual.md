# Informe del simulador de balance (cebolla-sim)

> Simulación con el generador de mundo real (`world.rs`, alcanzabilidad garantizada) y el balance indicado. Los perfiles son supuestos, no datos de jugadores: las cifras orientan el balance, no lo validan.

Parámetros: 30 días, 3 sesiones/día, 10 min/sesión, semilla 1, 24 muestras de `best_launch` por tiro. Determinista con la misma semilla.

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
| 4 | 376 / 416 m | 57 | 429 | 24.5k | 600 | 171 | 14.1k | 42.3k / 2384 | x2.523 | 688 | 1910 |
| 5 | 391 / 416 m | 64 | 489 | 31.3k | 601 | 192 | 14.1k | 49.4k / 2968 | x4.108 | 32.0k | 3844 |
| 6 | 523 / 523 m | 44 | 1304 | 57.4k | 600 | 129 | 14.1k | 63.5k / 3450 | x5.592 | 12.8k | 2113 |
| 7 | 472 / 523 m | 47 | 1337 | 62.8k | 601 | 141 | 14.1k | 63.5k / 3822 | x6.689 | 20.9k | 3213 |
| 8 | 515 / 523 m | 46 | 1685 | 77.5k | 600 | 138 | 14.1k | 63.5k / 3894 | x7.689 | 49.2k | 3315 |
| 9 | 460 / 523 m | 50 | 1658 | 82.9k | 601 | 150 | 14.1k | 63.5k / 4098 | x8.664 | 58.1k | 9202 |
| 10 | 491 / 523 m | 51 | 1826 | 93.1k | 600 | 153 | 14.1k | 63.5k / 3582 | x9.571 | 40.4k | 4568 |
| 11 | 433 / 523 m | 48 | 2190 | 105.1k | 600 | 144 | 14.1k | 63.5k / 4200 | x10.572 | 145.5k | 9465 |
| 12 | 587 / 587 m | 52 | 2117 | 110.1k | 600 | 156 | 14.1k | 63.5k / 3828 | x11.448 | 89.4k | 11.9k |
| 13 | 653 / 653 m | 48 | 2578 | 123.8k | 600 | 141 | 14.1k | 63.5k / 3954 | x12.397 | 213.1k | 782 |
| 14 | 536 / 653 m | 45 | 2901 | 130.5k | 601 | 135 | 14.1k | 63.5k / 4152 | x13.291 | 28.7k | 2190 |
| 15 | 524 / 653 m | 41 | 3546 | 145.4k | 600 | 123 | 14.1k | 63.5k / 4122 | x14.109 | 18.1k | 890 |
| 16 | 477 / 653 m | 47 | 3097 | 145.6k | 600 | 141 | 14.1k | 63.5k / 3978 | x15.126 | 52.8k | 15.7k |
| 17 | 528 / 653 m | 38 | 4301 | 163.4k | 602 | 114 | 14.1k | 63.5k / 4086 | x16.057 | 50.0k | 13.0k |
| 18 | 526 / 653 m | 43 | 3761 | 161.7k | 600 | 129 | 14.1k | 63.5k / 3762 | x16.876 | 211.7k | 9678 |
| 19 | 671 / 671 m | 39 | 4719 | 184.0k | 601 | 117 | 14.1k | 63.5k / 4266 | x17.914 | 146.3k | 3536 |
| 20 | 487 / 671 m | 41 | 4465 | 183.1k | 600 | 123 | 14.1k | 63.5k / 3744 | x18.828 | 329.4k | 18.4k |
| 21 | 500 / 671 m | 44 | 4741 | 208.6k | 601 | 132 | 14.1k | 63.5k / 3756 | x23.436 | 163.9k | 8719 |
| 22 | 567 / 671 m | 43 | 8431 | 362.5k | 601 | 129 | 14.1k | 95.2k / 5319 | x42.575 | 526.4k | 23.5k |
| 23 | 668 / 671 m | 36 | 14.6k | 526.4k | 600 | 105 | 14.1k | 95.2k / 5238 | x54.059 | 491.6k | 13.8k |
| 24 | 678 / 678 m | 37 | 18.3k | 678.7k | 601 | 111 | 14.1k | 95.2k / 5427 | x64.663 | 328.6k | 1320 |
| 25 | 563 / 678 m | 41 | 17.5k | 716.9k | 600 | 123 | 14.1k | 95.2k / 6147 | x75.072 | 1.05M | 16.1k |
| 26 | 570 / 678 m | 40 | 21.3k | 850.5k | 601 | 120 | 14.1k | 95.2k / 5571 | x84.593 | 633.4k | 31.0k |
| 27 | 614 / 678 m | 39 | 25.7k | 1.00M | 601 | 117 | 14.1k | 95.2k / 6741 | x95.321 | 1.63M | 12.7k |
| 28 | 662 / 678 m | 35 | 30.9k | 1.08M | 600 | 105 | 14.1k | 95.2k / 6147 | x105.294 | 74.9k | 27.5k |
| 29 | 604 / 678 m | 33 | 36.2k | 1.19M | 601 | 99.0 | 14.1k | 95.2k / 5697 | x115.158 | 333.2k | 7911 |
| 30 | 605 / 678 m | 33 | 38.4k | 1.27M | 600 | 99.0 | 14.1k | 95.2k / 4545 | x124.700 | 758.6k | 22.7k |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 47 (N=47) / 0 | 1 | 8 | 2 | 15/15/18/12 | 124 | 858 | 5 | 0 | 18 | 176/550 |
| 2 | 68 (N=68) / 0 | 1 | 17 | 2 | 18/18/21/15 | 42 | 863 | 4 | 0 | 6 | 163/547 |
| 3 | 82 (N=82) / 0 | 1 | 18 | 2 | 20/19/23/16 | 21 | 857 | 3 | 0 | 6 | 169/557 |
| 4 | 93 (N=93) / 0 | 1 | 20 | 2 | 21/20/24/17 | 17 | 852 | 2 | 0 | 6 | 159/556 |
| 5 | 42 (N=142) / 1 | 1 | 20 | 2 | 21/21/25/18 | 53 | 870 | 8 | 0 | 10 | 158/552 |
| 6 | 73 (N=173) / 1 | 2 | 19 | 3 | 22/22/26/18 | 51 | 893 | 5 | 0 | 3 | 152/552 |
| 7 | 91 (N=191) / 1 | 2 | 21 | 3 | 22/22/27/19 | 22 | 861 | 0 | 0 | 0 | 175/554 |
| 8 | 105 (N=205) / 1 | 2 | 22 | 3 | 23/23/27/19 | 17 | 890 | 6 | 0 | 1 | 165/547 |
| 9 | 117 (N=217) / 1 | 2 | 23 | 3 | 23/23/27/20 | 14 | 876 | 5 | 0 | 4 | 181/554 |
| 10 | 127 (N=227) / 1 | 2 | 24 | 3 | 24/23/28/20 | 13 | 873 | 6 | 0 | 2 | 157/555 |
| 11 | 137 (N=237) / 1 | 2 | 24 | 3 | 24/24/28/20 | 11 | 880 | 3 | 0 | 2 | 175/555 |
| 12 | 145 (N=245) / 1 | 2 | 25 | 3 | 24/24/29/20 | 10 | 867 | 2 | 0 | 3 | 173/547 |
| 13 | 153 (N=253) / 1 | 2 | 25 | 3 | 25/24/29/21 | 10 | 890 | 2 | 0 | 1 | 180/559 |
| 14 | 160 (N=260) / 1 | 3 | 20 | 4 | 25/25/29/21 | 26 | 895 | 0 | 0 | 0 | 177/555 |
| 15 | 166 (N=266) / 1 | 3 | 23 | 4 | 25/25/30/21 | 10 | 897 | 6 | 0 | 1 | 180/558 |
| 16 | 173 (N=273) / 1 | 3 | 24 | 4 | 25/25/30/21 | 8 | 881 | 4 | 0 | 0 | 165/549 |
| 17 | 179 (N=279) / 1 | 3 | 25 | 4 | 25/25/30/22 | 8 | 891 | 5 | 0 | 0 | 178/564 |
| 18 | 184 (N=284) / 1 | 3 | 25 | 4 | 26/25/30/22 | 6 | 877 | 4 | 0 | 1 | 160/553 |
| 19 | 190 (N=290) / 1 | 3 | 26 | 4 | 26/25/31/22 | 8 | 903 | 0 | 0 | 0 | 181/569 |
| 20 | 195 (N=295) / 1 | 3 | 26 | 4 | 26/25/31/22 | 5 | 902 | 1 | 0 | 0 | 166/557 |
| 21 | 17 (N=317) / 2 | 3 | 27 | 4 | 27/25/31/22 | 25 | 904 | 7 | 0 | 0 | 155/556 |
| 22 | 77 (N=377) / 2 | 3 | 27 | 4 | 27/25/31/22 | 60 | 902 | 3 | 0 | 0 | 169/554 |
| 23 | 101 (N=401) / 2 | 3 | 28 | 4 | 27/25/31/23 | 26 | 905 | 2 | 0 | 0 | 173/552 |
| 24 | 119 (N=419) / 2 | 3 | 29 | 4 | 27/25/32/23 | 20 | 925 | 1 | 0 | 0 | 152/548 |
| 25 | 134 (N=434) / 2 | 3 | 29 | 4 | 27/25/32/23 | 15 | 901 | 7 | 0 | 0 | 181/563 |
| 26 | 146 (N=446) / 2 | 3 | 30 | 4 | 27/25/32/23 | 13 | 901 | 0 | 0 | 0 | 169/559 |
| 27 | 158 (N=458) / 2 | 3 | 30 | 4 | 28/25/32/23 | 13 | 921 | 2 | 0 | 0 | 189/550 |
| 28 | 168 (N=468) / 2 | 4 | 26 | 5 | 28/25/32/23 | 34 | 893 | 3 | 0 | 0 | 174/555 |
| 29 | 177 (N=477) / 2 | 4 | 28 | 5 | 28/25/32/24 | 12 | 899 | 2 | 0 | 0 | 176/557 |
| 30 | 185 (N=485) / 2 | 4 | 29 | 5 | 28/25/32/24 | 9 | 908 | 1 | 0 | 1 | 145/552 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 16.2 h (día 1)
- Primer renacimiento de saltos: 104.1 h (día 5)
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 1283 de 1373 (duración media 40 s); < 15 s: 65
- `best_launch` sin tiro alcanzable: 99 de 26635 tiros (0.4 %), abandonos por atasco: 0

## Perfil: Medio

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 435 / 435 m | 50 | 449 | 22.5k | 599 | 150 | 9400 | 28.2k / 3936 | x1.612 | 1035 | 686 |
| 2 | 422 / 435 m | 40 | 771 | 30.8k | 601 | 120 | 14.1k | 42.3k / 4008 | x1.987 | 11.3k | 1660 |
| 3 | 490 / 490 m | 48 | 721 | 34.6k | 600 | 144 | 14.1k | 42.3k / 3872 | x2.284 | 9455 | 527 |
| 4 | 531 / 531 m | 45 | 872 | 39.3k | 601 | 135 | 14.1k | 42.3k / 3832 | x2.548 | 2999 | 1718 |
| 5 | 540 / 540 m | 39 | 1408 | 54.9k | 600 | 117 | 14.1k | 49.4k / 5274 | x4.191 | 5207 | 3576 |
| 6 | 641 / 641 m | 35 | 2605 | 91.2k | 600 | 105 | 14.1k | 63.5k / 5724 | x5.648 | 14.3k | 1821 |
| 7 | 669 / 669 m | 37 | 2866 | 106.0k | 600 | 111 | 14.1k | 63.5k / 6030 | x6.824 | 46.4k | 2890 |
| 8 | 551 / 669 m | 43 | 2855 | 122.7k | 600 | 129 | 14.1k | 63.5k / 6240 | x7.844 | 58.3k | 2983 |
| 9 | 767 / 767 m | 35 | 4302 | 150.6k | 600 | 105 | 14.1k | 63.5k / 5862 | x8.839 | 42.6k | 8824 |
| 10 | 563 / 767 m | 45 | 3470 | 156.1k | 601 | 135 | 14.1k | 63.5k / 6918 | x9.763 | 198.8k | 4173 |
| 11 | 621 / 767 m | 33 | 5371 | 177.2k | 600 | 96.0 | 14.1k | 63.5k / 6588 | x10.785 | 28.2k | 9022 |
| 12 | 961 / 961 m | 30 | 6701 | 201.0k | 600 | 90.0 | 14.1k | 63.5k / 5976 | x11.678 | 106.0k | 11.4k |
| 13 | 687 / 961 m | 35 | 6118 | 214.1k | 601 | 105 | 14.1k | 63.5k / 5592 | x12.646 | 43.1k | 238 |
| 14 | 640 / 961 m | 34 | 6795 | 231.0k | 600 | 102 | 14.1k | 63.5k / 6492 | x13.558 | 24.7k | 1612 |
| 15 | 746 / 961 m | 35 | 6760 | 236.6k | 601 | 105 | 14.1k | 63.5k / 6360 | x14.536 | 261.3k | 295 |
| 16 | 619 / 961 m | 36 | 6715 | 241.7k | 600 | 108 | 14.1k | 63.5k / 5850 | x15.430 | 128.9k | 15.1k |
| 17 | 552 / 961 m | 36 | 7170 | 258.1k | 600 | 108 | 14.1k | 63.5k / 5940 | x16.380 | 387.0k | 12.3k |
| 18 | 710 / 961 m | 30 | 10.2k | 307.4k | 600 | 90.0 | 14.1k | 63.5k / 5784 | x17.387 | 133.3k | 9003 |
| 19 | 701 / 961 m | 35 | 8560 | 299.6k | 600 | 105 | 14.1k | 63.5k / 6546 | x18.274 | 432.9k | 2848 |
| 20 | 807 / 961 m | 33 | 9506 | 313.7k | 600 | 99.0 | 14.1k | 63.5k / 6612 | x19.399 | 746.6k | 17.6k |
| 21 | 754 / 961 m | 33 | 13.1k | 433.4k | 601 | 99.0 | 14.1k | 74.0k / 8028 | x33.199 | 338.3k | 7974 |
| 22 | 950 / 961 m | 31 | 24.1k | 747.2k | 601 | 93.0 | 14.1k | 95.2k / 9324 | x47.500 | 1.09M | 22.8k |
| 23 | 737 / 961 m | 30 | 32.8k | 984.1k | 601 | 90.0 | 14.1k | 95.2k / 9117 | x59.124 | 807.0k | 13.0k |
| 24 | 667 / 961 m | 37 | 29.7k | 1.10M | 600 | 111 | 14.1k | 95.2k / 9252 | x69.327 | 2996 | 524 |
| 25 | 700 / 961 m | 34 | 34.4k | 1.17M | 600 | 102 | 14.1k | 95.2k / 9630 | x79.690 | 59.7k | 15.3k |
| 26 | 987 / 987 m | 28 | 54.0k | 1.51M | 600 | 81.0 | 14.1k | 95.2k / 8667 | x89.797 | 169.1k | 30.1k |
| 27 | 798 / 987 m | 28 | 59.3k | 1.66M | 600 | 84.0 | 14.1k | 95.2k / 9513 | x100.183 | 566.9k | 11.9k |
| 28 | 994 / 994 m | 29 | 63.3k | 1.84M | 601 | 87.0 | 14.1k | 95.2k / 8649 | x110.665 | 510.2k | 26.6k |
| 29 | 802 / 994 m | 31 | 68.8k | 2.13M | 601 | 93.0 | 14.1k | 95.2k / 9081 | x121.033 | 2.64M | 6997 |
| 30 | 877 / 994 m | 26 | 85.7k | 2.23M | 600 | 78.0 | 14.1k | 95.2k / 9270 | x132.372 | 2.03M | 21.8k |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 48 (N=48) / 0 | 1 | 15 | 2 | 15/15/17/12 | 131 | 1034 | 7 | 0 | 6 | 265/549 |
| 2 | 69 (N=69) / 0 | 1 | 18 | 2 | 18/18/21/14 | 36 | 1022 | 5 | 0 | 1 | 278/548 |
| 3 | 83 (N=83) / 0 | 1 | 20 | 2 | 20/19/23/16 | 23 | 1007 | 8 | 0 | 5 | 276/556 |
| 4 | 94 (N=94) / 0 | 2 | 16 | 3 | 21/20/24/17 | 29 | 1039 | 4 | 0 | 4 | 268/556 |
| 5 | 44 (N=144) / 1 | 2 | 20 | 3 | 21/21/25/18 | 58 | 1035 | 9 | 0 | 1 | 257/552 |
| 6 | 74 (N=174) / 1 | 2 | 22 | 3 | 22/22/26/18 | 35 | 1068 | 2 | 0 | 0 | 262/553 |
| 7 | 93 (N=193) / 1 | 2 | 23 | 3 | 22/22/27/19 | 22 | 1041 | 7 | 0 | 0 | 279/553 |
| 8 | 107 (N=207) / 1 | 2 | 24 | 3 | 23/23/27/19 | 17 | 1040 | 2 | 0 | 0 | 272/545 |
| 9 | 119 (N=219) / 1 | 2 | 25 | 3 | 23/23/27/20 | 14 | 1045 | 3 | 0 | 1 | 258/553 |
| 10 | 129 (N=229) / 1 | 2 | 25 | 3 | 24/23/28/20 | 12 | 1034 | 3 | 0 | 0 | 298/556 |
| 11 | 139 (N=239) / 1 | 3 | 21 | 4 | 24/24/28/20 | 30 | 1031 | 3 | 0 | 0 | 289/557 |
| 12 | 147 (N=247) / 1 | 3 | 23 | 4 | 24/24/29/20 | 11 | 1052 | 7 | 0 | 0 | 269/547 |
| 13 | 155 (N=255) / 1 | 3 | 25 | 4 | 25/24/29/21 | 12 | 1040 | 6 | 0 | 0 | 257/559 |
| 14 | 162 (N=262) / 1 | 3 | 26 | 4 | 25/25/29/21 | 9 | 1048 | 7 | 0 | 0 | 286/555 |
| 15 | 169 (N=269) / 1 | 3 | 26 | 4 | 25/25/30/21 | 8 | 1061 | 0 | 0 | 0 | 288/558 |
| 16 | 175 (N=275) / 1 | 3 | 27 | 4 | 25/25/30/21 | 7 | 1028 | 5 | 0 | 1 | 262/548 |
| 17 | 181 (N=281) / 1 | 3 | 27 | 4 | 25/25/30/22 | 7 | 1045 | 4 | 0 | 0 | 267/564 |
| 18 | 187 (N=287) / 1 | 3 | 28 | 4 | 26/25/30/22 | 8 | 1073 | 4 | 0 | 0 | 263/553 |
| 19 | 192 (N=292) / 1 | 3 | 28 | 4 | 26/25/31/22 | 6 | 1046 | 4 | 0 | 0 | 282/569 |
| 20 | 198 (N=298) / 1 | 3 | 28 | 4 | 26/25/31/22 | 6 | 1064 | 2 | 0 | 0 | 288/557 |
| 21 | 52 (N=352) / 2 | 3 | 29 | 4 | 27/25/31/22 | 57 | 1082 | 2 | 0 | 1 | 284/555 |
| 22 | 88 (N=388) / 2 | 3 | 29 | 4 | 27/25/31/22 | 36 | 1060 | 5 | 0 | 0 | 273/555 |
| 23 | 110 (N=410) / 2 | 3 | 30 | 4 | 27/25/31/23 | 24 | 1081 | 0 | 0 | 0 | 277/552 |
| 24 | 126 (N=426) / 2 | 4 | 15 | 5 | 27/25/32/23 | 30 | 1065 | 7 | 0 | 1 | 275/547 |
| 25 | 140 (N=440) / 2 | 4 | 27 | 5 | 27/25/32/23 | 26 | 1049 | 5 | 0 | 1 | 282/563 |
| 26 | 152 (N=452) / 2 | 4 | 29 | 5 | 27/25/32/23 | 14 | 1061 | 2 | 0 | 0 | 272/558 |
| 27 | 163 (N=463) / 2 | 4 | 30 | 5 | 28/25/32/23 | 13 | 1072 | 5 | 0 | 0 | 273/550 |
| 28 | 173 (N=473) / 2 | 4 | 31 | 5 | 28/25/32/23 | 11 | 1061 | 4 | 0 | 0 | 262/555 |
| 29 | 182 (N=482) / 2 | 4 | 31 | 5 | 28/25/32/24 | 10 | 1070 | 12 | 0 | 1 | 271/557 |
| 30 | 191 (N=491) / 2 | 4 | 32 | 5 | 28/25/32/24 | 10 | 1058 | 4 | 0 | 0 | 278/552 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 8.1 h (día 1)
- Primer renacimiento de saltos: 104.0 h (día 5)
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 971 de 1061 (duración media 52 s); < 15 s: 23
- `best_launch` sin tiro alcanzable: 138 de 31512 tiros (0.4 %), abandonos por atasco: 0

## Perfil: Experto

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 850 / 850 m | 23 | 2047 | 47.1k | 600 | 69.0 | 9400 | 28.2k / 6844 | x1.645 | 5115 | 606 |
| 2 | 840 / 850 m | 30 | 1913 | 57.4k | 600 | 90.0 | 14.1k | 42.3k / 6368 | x2.027 | 26.0k | 1549 |
| 3 | 949 / 949 m | 24 | 2662 | 63.9k | 600 | 72.0 | 14.1k | 42.3k / 6508 | x2.330 | 13.4k | 344 |
| 4 | 1260 / 1260 m | 20 | 4115 | 82.3k | 600 | 60.0 | 14.1k | 42.3k / 6572 | x2.625 | 40.9k | 1459 |
| 5 | 1255 / 1260 m | 20 | 5898 | 118.0k | 601 | 60.0 | 14.1k | 56.4k / 10.1k | x4.865 | 35.7k | 3261 |
| 6 | 996 / 1260 m | 23 | 6966 | 160.2k | 600 | 69.0 | 14.1k | 63.5k / 9888 | x6.177 | 85.1k | 1470 |
| 7 | 1219 / 1260 m | 25 | 8203 | 205.1k | 600 | 75.0 | 14.1k | 63.5k / 9504 | x7.316 | 123.9k | 2503 |
| 8 | 1067 / 1260 m | 22 | 10.3k | 226.7k | 600 | 66.0 | 14.1k | 63.5k / 9804 | x8.410 | 2838 | 2533 |
| 9 | 1387 / 1387 m | 19 | 13.5k | 257.1k | 600 | 57.0 | 14.1k | 63.5k / 10.0k | x9.382 | 25.9k | 8326 |
| 10 | 1248 / 1387 m | 20 | 15.8k | 316.3k | 600 | 60.0 | 14.1k | 63.5k / 10.3k | x10.468 | 175.9k | 3599 |
| 11 | 1042 / 1387 m | 21 | 16.0k | 336.4k | 601 | 63.0 | 14.1k | 63.5k / 10.3k | x11.448 | 263.0k | 8416 |
| 12 | 1373 / 1387 m | 19 | 19.4k | 367.7k | 600 | 57.0 | 14.1k | 63.5k / 9480 | x12.397 | 256.6k | 10.8k |
| 13 | 1348 / 1387 m | 20 | 19.0k | 380.6k | 600 | 60.0 | 14.1k | 63.5k / 10.3k | x13.424 | 76.0k | 13.0k |
| 14 | 1436 / 1436 m | 18 | 23.6k | 424.2k | 601 | 54.0 | 14.1k | 63.5k / 9756 | x14.392 | 500.2k | 880 |
| 15 | 1564 / 1564 m | 19 | 21.6k | 409.7k | 600 | 54.0 | 14.1k | 63.5k / 9834 | x15.278 | 68.2k | 15.6k |
| 16 | 2020 / 2020 m | 16 | 34.2k | 546.6k | 600 | 48.0 | 14.1k | 63.5k / 9762 | x16.380 | 614.8k | 14.3k |
| 17 | 1255 / 2020 m | 17 | 29.9k | 508.1k | 600 | 51.0 | 14.1k | 63.5k / 10.4k | x17.387 | 1.12M | 11.4k |
| 18 | 2204 / 2204 m | 16 | 33.3k | 532.2k | 600 | 48.0 | 14.1k | 63.5k / 10.0k | x18.457 | 392.6k | 8060 |
| 19 | 1638 / 2204 m | 19 | 29.6k | 561.8k | 601 | 57.0 | 14.1k | 63.5k / 10.3k | x19.399 | 954.4k | 1858 |
| 20 | 1375 / 2204 m | 20 | 46.5k | 929.3k | 600 | 60.0 | 14.1k | 84.6k / 16.0k | x39.711 | 1.88M | 16.6k |
| 21 | 1356 / 2204 m | 17 | 77.8k | 1.32M | 600 | 51.0 | 14.1k | 95.2k / 13.6k | x52.469 | 190.7k | 6896 |
| 22 | 1517 / 2204 m | 15 | 117.4k | 1.76M | 600 | 45.0 | 14.1k | 95.2k / 15.3k | x64.023 | 548.8k | 21.6k |
| 23 | 1753 / 2204 m | 14 | 159.9k | 2.24M | 600 | 42.0 | 14.1k | 95.2k / 14.0k | x75.072 | 1.53M | 11.8k |
| 24 | 1401 / 2204 m | 17 | 151.7k | 2.58M | 600 | 51.0 | 14.1k | 95.2k / 15.3k | x86.293 | 2.21M | 26.5k |
| 25 | 1766 / 2204 m | 17 | 158.4k | 2.69M | 601 | 51.0 | 14.1k | 95.2k / 15.1k | x97.237 | 2.06M | 14.0k |
| 26 | 1544 / 2204 m | 17 | 171.8k | 2.92M | 600 | 51.0 | 14.1k | 95.2k / 14.5k | x107.410 | 722.5k | 28.8k |
| 27 | 1608 / 2204 m | 17 | 205.5k | 3.49M | 600 | 51.0 | 14.1k | 95.2k / 14.9k | x118.648 | 4.22M | 10.5k |
| 28 | 1510 / 2204 m | 18 | 193.9k | 3.49M | 600 | 54.0 | 14.1k | 95.2k / 14.6k | x129.763 | 1.31M | 25.3k |
| 29 | 2144 / 2204 m | 15 | 318.0k | 4.77M | 600 | 45.0 | 14.1k | 95.2k / 14.9k | x140.515 | 6.08M | 5565 |
| 30 | 1790 / 2204 m | 17 | 259.6k | 4.41M | 600 | 51.0 | 14.1k | 95.2k / 14.5k | x152.158 | 909.3k | 20.3k |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 50 (N=50) / 0 | 1 | 18 | 2 | 15/15/17/12 | 136 | 1311 | 11 | 0 | 0 | 449/550 |
| 2 | 71 (N=71) / 0 | 1 | 20 | 2 | 18/18/21/14 | 35 | 1252 | 13 | 0 | 1 | 428/547 |
| 3 | 85 (N=85) / 0 | 2 | 19 | 3 | 20/19/23/16 | 38 | 1272 | 5 | 0 | 0 | 435/556 |
| 4 | 97 (N=97) / 0 | 2 | 21 | 3 | 21/20/24/17 | 18 | 1295 | 9 | 0 | 1 | 452/556 |
| 5 | 59 (N=159) / 1 | 2 | 23 | 3 | 21/21/25/18 | 68 | 1292 | 17 | 0 | 1 | 456/552 |
| 6 | 83 (N=183) / 1 | 2 | 24 | 3 | 22/22/26/18 | 28 | 1276 | 11 | 0 | 1 | 442/552 |
| 7 | 100 (N=200) / 1 | 2 | 25 | 3 | 22/22/27/19 | 20 | 1275 | 11 | 0 | 0 | 444/553 |
| 8 | 114 (N=214) / 1 | 3 | 21 | 4 | 23/23/27/19 | 35 | 1272 | 8 | 0 | 0 | 435/547 |
| 9 | 125 (N=225) / 1 | 3 | 24 | 4 | 23/23/27/20 | 15 | 1291 | 9 | 0 | 0 | 443/553 |
| 10 | 136 (N=236) / 1 | 3 | 25 | 4 | 24/23/28/20 | 14 | 1258 | 16 | 0 | 0 | 456/556 |
| 11 | 145 (N=245) / 1 | 3 | 26 | 4 | 24/24/28/20 | 11 | 1254 | 5 | 0 | 0 | 445/556 |
| 12 | 153 (N=253) / 1 | 3 | 27 | 4 | 24/24/29/20 | 10 | 1285 | 14 | 0 | 0 | 431/547 |
| 13 | 161 (N=261) / 1 | 3 | 28 | 4 | 24/24/29/21 | 10 | 1294 | 9 | 0 | 0 | 453/559 |
| 14 | 168 (N=268) / 1 | 3 | 28 | 4 | 25/25/29/21 | 9 | 1300 | 11 | 0 | 0 | 437/555 |
| 15 | 174 (N=274) / 1 | 3 | 29 | 4 | 25/25/29/21 | 7 | 1280 | 5 | 0 | 0 | 439/558 |
| 16 | 181 (N=281) / 1 | 3 | 29 | 4 | 25/25/30/21 | 8 | 1294 | 9 | 0 | 0 | 428/548 |
| 17 | 187 (N=287) / 1 | 3 | 29 | 4 | 25/25/30/22 | 7 | 1307 | 7 | 0 | 0 | 459/564 |
| 18 | 193 (N=293) / 1 | 3 | 30 | 4 | 26/25/30/22 | 8 | 1311 | 5 | 0 | 0 | 444/553 |
| 19 | 198 (N=298) / 1 | 3 | 30 | 4 | 26/25/31/22 | 6 | 1309 | 11 | 0 | 0 | 454/569 |
| 20 | 70 (N=370) / 2 | 3 | 30 | 4 | 26/25/31/22 | 73 | 1299 | 9 | 0 | 0 | 461/556 |
| 21 | 98 (N=398) / 2 | 4 | 27 | 5 | 27/25/31/22 | 54 | 1317 | 8 | 0 | 0 | 433/555 |
| 22 | 118 (N=418) / 2 | 4 | 29 | 5 | 27/25/31/22 | 22 | 1303 | 10 | 0 | 0 | 453/554 |
| 23 | 134 (N=434) / 2 | 4 | 30 | 5 | 27/25/31/23 | 18 | 1326 | 8 | 0 | 0 | 432/552 |
| 24 | 148 (N=448) / 2 | 4 | 31 | 5 | 27/25/31/23 | 15 | 1296 | 7 | 0 | 0 | 443/547 |
| 25 | 160 (N=460) / 2 | 4 | 32 | 5 | 27/25/32/23 | 14 | 1340 | 10 | 0 | 0 | 452/563 |
| 26 | 170 (N=470) / 2 | 4 | 33 | 5 | 27/25/32/23 | 11 | 1299 | 13 | 0 | 0 | 439/557 |
| 27 | 180 (N=480) / 2 | 4 | 33 | 5 | 28/25/32/23 | 11 | 1325 | 7 | 0 | 0 | 438/551 |
| 28 | 189 (N=489) / 2 | 4 | 34 | 5 | 28/25/32/23 | 10 | 1274 | 10 | 0 | 0 | 429/555 |
| 29 | 197 (N=497) / 2 | 4 | 34 | 5 | 28/25/32/24 | 9 | 1301 | 8 | 0 | 0 | 456/557 |
| 30 | 205 (N=505) / 2 | 4 | 35 | 5 | 28/25/32/24 | 9 | 1321 | 9 | 0 | 0 | 442/551 |

**Hitos** (tiempo simulado desde el inicio):

- Primera capa comprada: 0 min
- Primera mejora de tienda: 0 min
- Primer nivel de saltos (multiplicador > 1): 0 min
- Primer renacimiento de cebollas: 10 min
- Primer renacimiento de saltos: 96.0 h (día 5)
- Días sin ninguna compra posible: ninguno
- Partidas terminadas por derrota: 485 de 575 (duración media 101 s); < 15 s: 4
- `best_launch` sin tiro alcanzable: 285 de 38829 tiros (0.7 %), abandonos por atasco: 0

## Perfil: Solo gimnasio

| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 / 0 m | 0 | 0.0 | 0.0 | 599 | 0.0 | 9400 | 28.2k / 6900 | x1.645 | 0.0 | 536 |
| 2 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 42.3k / 6728 | x2.027 | 0.0 | 1389 |
| 3 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 42.3k / 6552 | x2.330 | 0.0 | 112 |
| 4 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 42.3k / 6340 | x2.625 | 0.0 | 1167 |
| 5 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 56.4k / 9732 | x4.865 | 0.0 | 2908 |
| 6 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 63.5k / 9834 | x6.177 | 0.0 | 1048 |
| 7 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 63.5k / 9546 | x7.316 | 0.0 | 2006 |
| 8 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 63.5k / 9828 | x8.410 | 0.0 | 1970 |
| 9 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 63.5k / 10.3k | x9.382 | 0.0 | 7706 |
| 10 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 63.5k / 9774 | x10.364 | 0.0 | 2919 |
| 11 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 63.5k / 10.0k | x11.448 | 0.0 | 7672 |
| 12 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 63.5k / 9768 | x12.397 | 0.0 | 9970 |
| 13 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 63.5k / 10.1k | x13.424 | 0.0 | 12.1k |
| 14 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 63.5k / 10.3k | x14.392 | 0.0 | 13.4k |
| 15 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 63.5k / 9690 | x15.278 | 0.0 | 14.7k |
| 16 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 63.5k / 10.4k | x16.380 | 0.0 | 13.2k |
| 17 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 63.5k / 10.7k | x17.387 | 0.0 | 10.4k |
| 18 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 63.5k / 10.3k | x18.457 | 0.0 | 6943 |
| 19 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 63.5k / 10.4k | x19.399 | 0.0 | 683 |
| 20 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 84.6k / 15.9k | x39.318 | 0.0 | 15.4k |
| 21 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 95.2k / 13.9k | x52.469 | 0.0 | 5610 |
| 22 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 95.2k / 15.4k | x64.023 | 0.0 | 20.3k |
| 23 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 95.2k / 13.9k | x75.072 | 0.0 | 10.4k |
| 24 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 95.2k / 15.6k | x86.293 | 0.0 | 25.1k |
| 25 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 95.2k / 14.8k | x97.237 | 0.0 | 12.6k |
| 26 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 95.2k / 14.6k | x107.410 | 0.0 | 27.3k |
| 27 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 95.2k / 15.0k | x118.648 | 0.0 | 8926 |
| 28 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 95.2k / 15.0k | x129.763 | 0.0 | 23.6k |
| 29 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 95.2k / 14.8k | x140.515 | 0.0 | 3888 |
| 30 | 0 / 0 m | 0 | 0.0 | 0.0 | 600 | 0.0 | 14.1k | 95.2k / 14.2k | x152.158 | 0.0 | 18.6k |

| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 50 (N=50) / 0 | 0 | 4 | 1 | 15/15/17/12 | 109 | 0 | 0 | 0 | 0 | 456/549 |
| 2 | 71 (N=71) / 0 | 0 | 4 | 1 | 18/18/21/14 | 33 | 0 | 0 | 0 | 0 | 458/547 |
| 3 | 85 (N=85) / 0 | 0 | 4 | 1 | 20/19/23/16 | 21 | 0 | 0 | 0 | 0 | 441/556 |
| 4 | 97 (N=97) / 0 | 0 | 4 | 1 | 21/20/24/17 | 16 | 0 | 0 | 0 | 0 | 442/556 |
| 5 | 59 (N=159) / 1 | 0 | 4 | 1 | 21/21/25/18 | 66 | 0 | 0 | 0 | 0 | 431/552 |
| 6 | 83 (N=183) / 1 | 0 | 4 | 1 | 22/22/26/18 | 27 | 0 | 0 | 0 | 0 | 453/552 |
| 7 | 100 (N=200) / 1 | 0 | 4 | 1 | 22/22/27/19 | 19 | 0 | 0 | 0 | 0 | 437/553 |
| 8 | 114 (N=214) / 1 | 0 | 4 | 1 | 23/23/27/19 | 16 | 0 | 0 | 0 | 0 | 441/546 |
| 9 | 125 (N=225) / 1 | 0 | 4 | 1 | 23/23/27/20 | 12 | 0 | 0 | 0 | 0 | 447/553 |
| 10 | 135 (N=235) / 1 | 0 | 4 | 1 | 24/23/28/20 | 12 | 0 | 0 | 0 | 0 | 438/556 |
| 11 | 145 (N=245) / 1 | 0 | 4 | 1 | 24/24/28/20 | 11 | 0 | 0 | 0 | 0 | 427/556 |
| 12 | 153 (N=253) / 1 | 0 | 4 | 1 | 24/24/29/20 | 9 | 0 | 0 | 0 | 0 | 440/546 |
| 13 | 161 (N=261) / 1 | 0 | 4 | 1 | 24/24/29/21 | 9 | 0 | 0 | 0 | 0 | 451/560 |
| 14 | 168 (N=268) / 1 | 0 | 4 | 1 | 25/24/29/21 | 8 | 0 | 0 | 0 | 0 | 456/554 |
| 15 | 174 (N=274) / 1 | 0 | 4 | 1 | 25/25/29/21 | 7 | 0 | 0 | 0 | 0 | 438/557 |
| 16 | 181 (N=281) / 1 | 0 | 4 | 1 | 25/25/30/21 | 8 | 0 | 0 | 0 | 0 | 454/549 |
| 17 | 187 (N=287) / 1 | 0 | 4 | 1 | 25/25/30/22 | 7 | 0 | 0 | 0 | 0 | 475/564 |
| 18 | 193 (N=293) / 1 | 0 | 4 | 1 | 26/25/30/22 | 7 | 0 | 0 | 0 | 0 | 463/552 |
| 19 | 198 (N=298) / 1 | 0 | 4 | 1 | 26/25/31/22 | 6 | 0 | 0 | 0 | 0 | 458/570 |
| 20 | 69 (N=369) / 2 | 0 | 4 | 1 | 26/25/31/22 | 72 | 0 | 0 | 0 | 0 | 449/556 |
| 21 | 98 (N=398) / 2 | 0 | 4 | 1 | 27/25/31/22 | 30 | 0 | 0 | 0 | 0 | 438/554 |
| 22 | 118 (N=418) / 2 | 0 | 4 | 1 | 27/25/31/22 | 20 | 0 | 0 | 0 | 0 | 460/555 |
| 23 | 134 (N=434) / 2 | 0 | 4 | 1 | 27/25/31/23 | 17 | 0 | 0 | 0 | 0 | 435/550 |
| 24 | 148 (N=448) / 2 | 0 | 4 | 1 | 27/25/31/23 | 14 | 0 | 0 | 0 | 0 | 457/549 |
| 25 | 160 (N=460) / 2 | 0 | 4 | 1 | 27/25/32/23 | 13 | 0 | 0 | 0 | 0 | 439/562 |
| 26 | 170 (N=470) / 2 | 0 | 4 | 1 | 27/25/32/23 | 10 | 0 | 0 | 0 | 0 | 446/558 |
| 27 | 180 (N=480) / 2 | 0 | 4 | 1 | 28/25/32/23 | 11 | 0 | 0 | 0 | 0 | 435/548 |
| 28 | 189 (N=489) / 2 | 0 | 4 | 1 | 28/25/32/23 | 9 | 0 | 0 | 0 | 0 | 442/556 |
| 29 | 197 (N=497) / 2 | 0 | 4 | 1 | 28/25/32/24 | 9 | 0 | 0 | 0 | 0 | 447/557 |
| 30 | 205 (N=505) / 2 | 0 | 4 | 1 | 28/25/32/24 | 8 | 0 | 0 | 0 | 0 | 439/552 |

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
| Casual | 678 m | 1373 | 9.82M | x124.700 | 185 / 2 | 4 | 29 | 109 | 440.4k |
| Medio | 994 m | 1061 | 17.09M | x132.372 | 191 / 2 | 4 | 32 | 109 | 439.5k |
| Experto | 2204 m | 575 | 36.21M | x152.158 | 205 / 2 | 4 | 35 | 109 | 438.0k |
| Solo gimnasio | 0 m | 0 | 0.0 | x152.158 | 205 / 2 | 0 | 4 | 109 | 436.3k |

El perfil solo gimnasio termina con altura 0 m, 0 puntos de ascenso, 4 capas y etapa 0: **el gimnasio no sustituye jugar** en lo que respecta a cebollas y altura. Sí acumula multiplicador (x152.158) y mejoras de tienda (109 niveles) sin jugar, que solo tienen valor al ascender.

## Recomendaciones de balance

(Propuestas; `assets/balance.toml` NO se ha modificado.)

### Hallazgos de esta ejecución

- **La XP de la máquina de saltos es casi toda offline**: en solo gimnasio, 86.3 % de la XP viene del tiempo offline y 13.7 % de los círculos (el resto, saltos automáticos online). Tocar círculos apenas cambia nada.
- **Los puntos de lanzamiento también son casi todos offline**: 95.9 % offline frente a 4.1 % del cañón online y la recompensa de inicio. La recompensa de 3 PL por partida es irrelevante.
- **El multiplicador no distingue entre jugar y no jugar**: x152.158 en solo gimnasio frente a los perfiles que juegan (tabla de comparación). Lo que diferencia al que juega son los puntos de ascenso, las capas y la altura.
- Casual: 65 de 1283 partidas terminan en < 15 s (5 %); el día 1: 18 de 73.
- Medio: 23 de 971 partidas terminan en < 15 s (2 %); el día 1: 6 de 50.
- Experto: 4 de 485 partidas terminan en < 15 s (1 %); el día 1: 0 de 23.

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

