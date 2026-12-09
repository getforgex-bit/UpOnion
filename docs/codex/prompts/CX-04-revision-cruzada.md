# CX-04 — Revisión cruzada del core Rust y del balance

> Pega este documento completo en Codex. Repo: `getforgex-bit/UpOnion`.
> Rama base: `ccr-0becd2d1-6ljq2l`. **Rama de entrega: `codex/cx-04-revision`.**
> Es una revisión: **no modifiques código** fuera de `docs/codex/reviews/`.

## Contexto
"Proyecto Cebolla" (GDD en `docs/GDD-v0.1.pdf`). Toda la lógica vive en `crates/cebolla-core` (Rust,
determinista, paso fijo de 60 Hz) y se compila a WebAssembly (`crates/cebolla-wasm`). El balance está en
`assets/balance.toml` y se ha ajustado con el simulador `crates/cebolla-sim` (informes en `docs/balance/`,
decisión D-20 en `docs/decisions/decisiones.md`). Ya existe un APK de prueba (`scripts/build-apk.sh`).

Buscamos una segunda opinión independiente antes de jugar con usuarios.

## Ejecutar
```
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run --release -p cebolla-sim -- --days 7 --out /tmp/sim.md
```

## Qué revisar (por prioridad)
1. **Bugs y casos límite del core**: `run.rs` (lanzamiento, impactos, capas, portales, clones con tope,
   reservas, muerte, cámara), `world.rs` (generación y alcanzabilidad), `game.rs` (gestos, fachada,
   guardado), `save.rs` (offline, reloj hacia atrás, migración), `gym/`, `shop.rs`, `progression.rs`.
   Busca: pánicos posibles, NaN/inf, desbordes, estados imposibles, eventos duplicados o perdidos,
   puntos acreditados dos veces, guardados que se corrompen, dependencia del framerate.
2. **Coherencia con el GDD**: reglas implementadas de forma distinta a lo escrito (cita la sección del GDD
   y el fichero/línea). Distingue "contradice el GDD" de "el GDD no lo define".
3. **Balance**: lee `docs/balance/sim-report-30d-actual.md`. ¿Ves curvas que se rompan pasado el día 30,
   sumideros que se agoten, o pasos sin recompensa? Propón cambios concretos de `balance.toml`
   **con su motivo** y, si puedes, mídelos con `cebolla-sim --balance <tu-propuesta.toml>`.
4. **Rendimiento**: coste por frame con 32 clones y ~40 paredes; asignaciones evitables en `step`/`snapshot`.

## Entregable
`docs/codex/reviews/CX-04.md` con una tabla por hallazgo:
| # | Severidad (alta/media/baja) | Fichero:línea | Problema | Cómo reproducirlo (test o pasos) | Arreglo propuesto |

Reglas:
- Cada hallazgo de severidad alta o media debe traer **un test que falle** (pégalo en el informe, no lo
  añadas al código) o pasos exactos para reproducirlo. Sin reproducción, márcalo como "sospecha".
- No inventes resultados: si no ejecutaste algo, dilo.
- Si propones balance, adjunta `docs/codex/reviews/CX-04-balance.toml` y el resumen del simulador.

Claude filtrará el informe, reproducirá cada hallazgo y aplicará solo lo verificado.
