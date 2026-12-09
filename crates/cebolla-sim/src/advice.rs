//! Sección "Recomendaciones de balance". Texto fijo derivado de ejecuciones de 30 días con la semilla 1
//! (`--days 30`) contra `assets/balance.toml` y contra `docs/balance/balance-propuesto.toml`.
//! Las cifras de la sección "Hallazgos" se calculan con los datos de esta ejecución.

use crate::sim::Outcome;
use std::fmt::Write;

pub fn write(w: &mut String, outs: &[Outcome]) {
    // Hallazgos calculados con esta ejecución.
    let _ = writeln!(w, "### Hallazgos de esta ejecución\n");
    if let Some(g) = outs.iter().find(|o| !o.profile.plays)
        && let Some(gd) = g.days.last()
    {
        let (xp_off, xp_circ): (f64, f64) =
            g.days.iter().fold((0.0, 0.0), |a, d| (a.0 + d.xp_offline, a.1 + d.xp_circles));
        let _ = writeln!(
            w,
            "- **La XP de la máquina de saltos es casi toda offline**: en solo gimnasio, {:.1} % de la XP viene del tiempo \
             offline y {:.1} % de los círculos (el resto, saltos automáticos online). Tocar círculos apenas cambia nada.",
            100.0 * xp_off / (xp_off + xp_circ + 1e-9),
            100.0 * xp_circ / (xp_off + xp_circ + 1e-9)
        );
        let lp_off: f64 = g.days.iter().map(|d| d.lp_offline).sum();
        let lp_on: f64 = g.days.iter().map(|d| d.lp_cannon + d.lp_reward).sum();
        let _ = writeln!(
            w,
            "- **Los puntos de lanzamiento también son casi todos offline**: {:.1} % offline frente a {:.1} % del cañón online \
             y la recompensa de inicio. La recompensa de 3 PL por partida es irrelevante.",
            100.0 * lp_off / (lp_off + lp_on + 1e-9),
            100.0 * lp_on / (lp_off + lp_on + 1e-9)
        );
        let _ = writeln!(
            w,
            "- **El multiplicador no distingue entre jugar y no jugar**: x{:.3} en solo gimnasio frente a los perfiles que \
             juegan (tabla de comparación). Lo que diferencia al que juega son los puntos de ascenso, las capas y la altura.",
            gd.multiplier
        );
    }
    let tot = |o: &Outcome| (o.days.iter().map(|d| d.short_runs).sum::<u32>(), o.run_durations.len());
    for o in outs.iter().filter(|o| o.profile.plays) {
        let (s, n) = tot(o);
        let first = o.days.first().map(|d| (d.short_runs, d.runs)).unwrap_or((0, 0));
        let _ = writeln!(
            w,
            "- {}: {s} de {n} partidas terminan en < 15 s ({:.0} %); el día 1: {} de {}.",
            o.profile.name,
            100.0 * s as f64 / n.max(1) as f64,
            first.0,
            first.1
        );
    }
    let _ = writeln!(
        w,
        "\n### Cambios propuestos a `assets/balance.toml`\n\n\
         Medidos con `--days 30 --seed 1` (todos los perfiles). El conjunto completo está en \
         `docs/balance/balance-propuesto.toml` y se puede reevaluar con `--balance`.\n"
    );
    let _ = writeln!(w, "| Clave | Actual → propuesto | Motivo | Efecto esperado (medido) |");
    let _ = writeln!(w, "|---|---|---|---|");
    let rows = [
        (
            "`jump.multiplier_base`",
            "1.01 → 1.004",
            "M = base^N con N persistente y XP doble por renacimiento crece sin freno: con 1.01 el multiplicador llega a x171 en 7 días, x1e9 en 21 y ~x1e48 en 30 (todos los perfiles).",
            "x2.2 a 7 días, x2.9 a 14, x7 a 30; sigue siendo visible sin romper la escala de puntos.",
        ),
        (
            "`jump.base_xp_per_jump`",
            "2.0 → 1.0",
            "El nivel 100 se alcanza en el primer periodo offline (XP offline 113k el día 1 frente a ~20k necesarios).",
            "Primer renacimiento de saltos pasa de 32 h a 96-104 h (día 4-5).",
        ),
        (
            "`jump.rebirth_xp_factor`",
            "2.0 → 1.5",
            "Con factor 2 cada renacimiento duplica la velocidad de la máquina y desboca N.",
            "Ritmo de ~2-3 renacimientos de saltos en 30 días en lugar de 14-15.",
        ),
        (
            "`jump.circle_xp_mult` / `jump.golden_xp_mult`",
            "3.0 → 12.0 / 10.0 → 40.0",
            "Los círculos aportan < 2 % de la XP: ignorarlos no cuesta nada. El gimnasio debe recompensar la atención.",
            "Los círculos pasan a ~5-12 % de la XP (aún secundarios; ver petición de API offline.efficiency).",
        ),
        (
            "`offline.max_hours`",
            "8.0 → 4.0",
            "Con 3 sesiones/día cada hueco offline llega al tope: 97 % de la producción es offline y no depende del jugador.",
            "Reduce a la mitad XP y PL offline; la tienda de lanzamiento deja de agotarse en el día 1.",
        ),
        (
            "`onion.start_layers`",
            "3 → 4",
            "El día 1 el casual pierde 30 de 77 partidas en < 15 s: con 3 capas y sin reservas muere tras ~5 impactos.",
            "Menos abandonos tempranos (casual, 30 días: 112 de 1505 partidas < 15 s); el día 1 sigue siendo duro (16 de 45).",
        ),
        (
            "`timing.keep_layer_chance`",
            "[1.0, 0.75, 0.25, 0.0] → [1.0, 0.9, 0.6, 0.3]",
            "La pérdida esperada de capa por impacto del casual es 0.58 (casi una capa cada dos impactos).",
            "Pérdida esperada ~0.33; la precisión sigue importando (perfecto 1.0 frente a deficiente 0.3).",
        ),
        (
            "`onion.start_reserves`",
            "0 → 1",
            "Las reservas son lo que más alarga las partidas: retrasar el primer renacimiento sin reservas disparó las partidas < 15 s del casual (112 → 479 de ~2000).",
            "Con start_reserves = 1 el casual vuelve a 112 de 1505 aunque el primer renacimiento llegue más tarde.",
        ),
        (
            "`onion.stage_cap_base`",
            "10 → 16",
            "El primer renacimiento de cebollas llega a los 2-5 min (ya en la primera sesión): no hay etapa 0 que jugar.",
            "Primer renacimiento: casual 16 h, medio 8 h, experto 10 min.",
        ),
        (
            "`shop.reach` `per_level` / `max_level`",
            "0.06 / 15 → 0.04 / 25",
            "Alcance se agota el día 1 (15/15) y deja de ser un sumidero de PL.",
            "Mismo techo de efecto (~0.36 de arrastre) repartido en más niveles; sigue activo toda la semana.",
        ),
        (
            "`shop.resistance` `per_level` / `max_level`",
            "0.03 / 20 → 0.02 / 30",
            "Resistencia se agota el día 4-5; los PL sobrantes no tienen destino.",
            "Mismo techo (60 % menos de pérdida de capa) con más niveles.",
        ),
    ];
    for (a, b, c, d) in rows {
        let _ = writeln!(w, "| {a} | {b} | {c} | {d} |");
    }
    let _ = writeln!(
        w,
        "\nEfecto global de la propuesta (30 días): el multiplicador ya no es explosivo (x7), solo gimnasio sigue en 0 m, \
         0 PA y etapa 0 (el gimnasio no sustituye el ascenso) y el experto sube a etapa 3-5 frente a la etapa 3 del casual.\n"
    );
    let _ = writeln!(
        w,
        "### Peticiones de API al core (no implementadas)\n\n\
         - `offline.efficiency` (fracción, p. ej. 0.25) aplicada a la XP de saltos offline: con `max_hours` se reduce el \
         tope, pero solo un factor de eficiencia permite que el tiempo online (círculos, cañón) pese de verdad frente al offline.\n\
         - Exponer en `Game` o en los eventos el origen de los puntos de lanzamiento (cañón / recompensa / offline) para no \
         inferirlo por diferencia de cartera.\n\
         - Un indicador público del número de tiros a ciegas/atascos no es necesario: se cuenta aquí con `best_launch`.\n"
    );
    let _ = writeln!(
        w,
        "### Avisos\n\n\
         - Alturas y duración de partida son provisionales hasta integrar el generador de mundo real.\n\
         - Los perfiles son supuestos, no datos de jugadores reales: validar con playtest.\n\
         - Con un único perfil de gasto voraz no se exploran estrategias alternativas (p. ej. no renacer).\n"
    );
}
