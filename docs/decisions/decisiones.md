# Registro de decisiones (ADR ligero)

Formato: **ID — decisión** · motivo · estado. "Supuesto" = no cerrado en el GDD, revisable con playtest.

- **D-01 — Rust→WASM + web (Vite/TS) + PWA offline.** Iteración más rápida, verificable con
  navegador headless, instalable en móvil sin tiendas; Capacitor después si se publica. *Aprobado por el usuario.*
- **D-02 — Simulación determinista a paso fijo (60 Hz) en el core; la cámara vive en el core.**
  La regla "caer fuera del mapa" depende de la cámara, así que debe ser lógica y testeable. *Vigente.*
- **D-03 — Potencia vs alcance.** Potencia = rapidez de salida (sube altura y distancia).
  Alcance = menos arrastre horizontal (más distancia sin más altura). *Supuesto.*
- **D-04 — Gesto.** Precisión en `pointerDown`; dirección = deslizamiento; lanzamiento en `pointerUp`
  de **todas** las cebollas adheridas. *Según GDD §02.*
- **D-05 — Regla de muerte.** Con 0 capas el núcleo queda expuesto; perder otra capa = se pierde la
  cebolla. También se pierde al caer bajo la cámara o salir por un lateral. *Supuesto.*
- **D-06 — Impacto válido** = contacto con una pared distinta de la última. Rebotar contra la propia
  pared re-adhiere sin puntos ni tirada de capa. *Supuesto.*
- **D-07 — Clones** copian capas actuales; inmunidad por portal (un clon no se re-clona en el mismo
  portal); tope 32 activas. Los clones nunca pasan a reservas. *Supuesto + GDD §03.*
- **D-08 — Exponente N del multiplicador persiste** entre renacimientos de la máquina de saltos;
  se reinicia el nivel, sube el límite y se duplica la XP por salto. *Supuesto (GDD: "permanente").*
- **D-09 — Curva de XP polinómica** `5·(L+1)^1.5` en lugar de exponencial: con `1.15^L` el nivel 100
  exigía años de juego. *Supuesto; afinar con cebolla-sim.*
- **D-10 — Excedente de XP se conserva**; cada "Mejorar" consume un nivel. En el límite de nivel la XP
  se topa. *Supuesto.*
- **D-11 — Puntos de ascenso se acreditan en cada impacto** (no al final), así abandonar no pierde lo
  ganado. La partida en curso no se guarda (al recargar se pierde la partida, no los puntos). *Supuesto.*
- **D-12 — Recompensa del cañón de inicio al tocar la primera pared**, una vez por partida
  (protección contra reinicios, GDD §06). *Según propuesta del GDD.*
- **D-13 — Offline:** tope 8 h; si el reloj retrocede no se acredita nada y se reajusta la referencia. *Supuesto.*
- **D-14 — Generación**: alcanzable con el 85 % de la capacidad **base** (sin mejoras): las mejoras
  hacen el ascenso más cómodo, nunca imposible sin ellas. *Supuesto.*
- **D-15 — Canvas 2D** con sprites pre-renderizados (sin PixiJS). *Vigente; revisar si el rendimiento lo exige.*
- **D-16 — Snapshot como JSON** por frame (serde_json → `JSON.parse`): evita discrepancias
  `null`/`undefined` y es suficiente para ≤32 cebollas. *Vigente.*
- **D-17 — Codex vía puente humano**: prompts en `docs/codex/prompts/`, entregas en ramas `codex/*`,
  revisión Haiku + integración Claude. *Aprobado por el usuario.*
- **D-18 — Despegar a través de la propia pared.** Si el gesto apunta hacia la pared a la que está
  adherida, la cebolla la atraviesa al despegar (se ignora esa pared hasta separarse). Reflejar el tiro
  dejaba cebollas atrapadas en la cara exterior de paredes junto al borde. Coherente con "deslizar hacia
  el destino" (GDD §02). *Supuesto; revisar en playtest (Codex puede añadir un efecto de "voltereta").*
- **D-19 — Entradas no finitas** (NaN/inf en tiempo, reloj o puntero) se ignoran en la fachada `Game`
  para que nunca lleguen al guardado. *Vigente.*
- **D-20 — Balance v1 con `cebolla-sim`** (30 días, 4 perfiles, semilla 1, mundo real). El balance
  inicial desbocaba el multiplicador (×1e48 a 30 días) y la XP dependía en un 98 % del offline. Cambios:
  `jump.base_xp_per_jump` 2→1, `jump.rebirth_xp_factor` 2→1,5, círculos ×3→×12 y dorados ×10→×40,
  nuevo `offline.efficiency = 0.5` (las máquinas rinden la mitad sin jugar; el tope sigue en 8 h),
  `onion.start_layers` 3→4, `onion.start_reserves` 0→1, `onion.stage_cap_base` 10→16,
  `timing.keep_layer_chance` [1; 0,75; 0,25; 0]→[1; 0,85; 0,5; 0,1] y tienda Alcance 0,06/15→0,04/25 y
  Resistencia 0,03/20→0,02/30 (mismo techo, más niveles). **Se mantiene `multiplier_base = 1.01`** del
  GDD; a 30 días el multiplicador queda en ×125–152, en línea con el ejemplo ×144,77 (N = 500) del GDD.
  El primer renacimiento de cebollas pasa de 2–5 min a ~10 min (experto), 8 h (medio) y 16 h (casual),
  y el de saltos de 32 h al día 4–5. El gimnasio sigue sin sustituir el ascenso (solo gimnasio: 0 m).
  Informes en `docs/balance/`. *Supuesto basado en perfiles simulados; validar con playtest.*
- **D-21 — APK de pruebas sin Gradle.** `android/` es una sola Activity con WebView que sirve `web/dist`
  desde `assets/www` bajo `https://appassets.androidplatform.net` (interceptando peticiones), porque
  `file://` no permite módulos ES ni `fetch()` del `.wasm`. Se compila con aapt2 + javac + d8 + zipalign +
  apksigner (`scripts/build-apk.sh`); sin AndroidX ni dependencias. Sin service worker dentro de la app
  (los ficheros ya son locales). minSdk 24, targetSdk 35, firma v2+v3 con keystore de pruebas.
  Para publicar en tiendas se migrará a Gradle/Capacitor con firma de publicación. *Vigente para pruebas.*
- **D-22 — Diseño "cuaderno artesanal" de Codex** (CX-01/02/03, rama `codex/cuaderno-artesanal`)
  integrado tras revisión Haiku (sin desviaciones del contrato). Se acepta permitir el zoom del
  navegador en la web (accesibilidad); dentro del APK el zoom se desactiva en el WebView para no
  interferir con el gesto. *Vigente.*
