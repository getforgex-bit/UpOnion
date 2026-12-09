//! Generación del informe Markdown.

use crate::sim::{DayRecord, Outcome, Params};
use std::fmt::Write;

fn fmt_num(x: f64) -> String {
    let a = x.abs();
    if a >= 1e9 {
        format!("{:.2e}", x)
    } else if a >= 1e6 {
        format!("{:.2}M", x / 1e6)
    } else if a >= 1e4 {
        format!("{:.1}k", x / 1e3)
    } else if a >= 100.0 {
        format!("{:.0}", x)
    } else {
        format!("{:.1}", x)
    }
}

fn fmt_mult(x: f64) -> String {
    if x >= 1e6 { format!("x{x:.2e}") } else { format!("x{x:.3}") }
}

fn fmt_time(t: Option<f64>) -> String {
    match t {
        None => "no alcanzado".into(),
        Some(s) if s < 3600.0 => format!("{:.0} min", s / 60.0),
        Some(s) => format!("{:.1} h (día {})", s / 3600.0, (s / 86400.0).floor() as u32 + 1),
    }
}

pub fn render(outs: &[Outcome], par: &Params, balance: Option<&str>) -> String {
    let mut s = String::new();
    let w = &mut s;
    let _ = writeln!(w, "# Informe del simulador de balance (cebolla-sim)\n");
    let _ = writeln!(
        w,
        "> **Resultados de altura PROVISIONALES**: el generador de mundo actual (`world.rs`) es un marcador \
         simple en el que el bot puede atascarse; las alturas, tiempos por partida y tiros a ciegas deben \
         revalidarse al integrar el generador real. Las cifras de economía de gimnasio/offline no dependen del mundo.\n"
    );
    let _ = writeln!(
        w,
        "Parámetros: {} días, {} sesiones/día, {} min/sesión, semilla {}, {} muestras de `best_launch` por tiro. \
         Determinista con la misma semilla.\n",
        par.days, par.sessions_per_day, par.session_min, par.seed, par.samples
    );
    if let Some(b) = balance {
        let _ = writeln!(w, "Balance alternativo evaluado: `{b}` (no es `assets/balance.toml`).\n");
    }
    let _ = writeln!(w, "## Supuestos\n");
    let _ = writeln!(
        w,
        "- El jugador usa solo la API pública de `Game` (`start_run`, `pointer_*`, `buy_layer`, `onion_rebirth`, \
         `buy_upgrade`, `jump_*`, `save_json`/`Game::new`). `bot::best_launch` (con {} muestras; el core usa 48 en \
         tests, aquí se reduce por rendimiento) elige la dirección; `timing::grade_at` decide cuándo tocar.",
        par.samples
    );
    let _ = writeln!(
        w,
        "- La categoría objetivo se sortea por perfil; el jugador avanza el tiempo hasta que la barra está en esa \
         categoría y entonces desliza 100 px (con error angular uniforme ±N°). Pausa de reacción uniforme entre tiros."
    );
    let _ = writeln!(
        w,
        "- Si `best_launch` devuelve `None` el jugador dispara \"a ciegas\" a 65°/115° hacia el lado contrario; tras 8 \
         tiros ciegos seguidos sin ganar altura abandona la partida (cuenta como atasco)."
    );
    let _ = writeln!(
        w,
        "- Ciclo de vida: sesiones de {} min en tiempo simulado (60 Hz); entre sesiones se guarda con `save_json`, \
         pasa el tiempo offline (24 h / sesiones − sesión; tope del core 8 h) y se recrea `Game::new(Some(json), ...)`.",
        par.session_min
    );
    let _ = writeln!(
        w,
        "- Gasto voraz: nivel de saltos y renacimiento de saltos cuando se puede; capas mientras se pueda; renacimiento \
         de cebollas al llegar al límite; mejora de tienda más barata asequible. Se revisa antes de cada partida y cada ~20 s.\n"
    );
    let _ = writeln!(w, "| Perfil | Perfecto | Excelente | Bueno | Deficiente | Ruido | Círculos tocados | Reacción (s) |");
    let _ = writeln!(w, "|---|---|---|---|---|---|---|---|");
    for o in outs {
        let p = &o.profile;
        let _ = writeln!(
            w,
            "| {} | {:.0} % | {:.0} % | {:.0} % | {:.0} % | ±{:.0}° | {:.0} % | {:.1}–{:.1} |",
            p.name,
            p.grades[0] * 100.0,
            p.grades[1] * 100.0,
            p.grades[2] * 100.0,
            p.grades[3] * 100.0,
            p.noise_deg,
            p.gym_prob * 100.0,
            p.react.0,
            p.react.1
        );
    }
    let _ = writeln!(w, "\n(Solo gimnasio nunca asciende; solo gimnasio, cañón y offline. Los círculos de gimnasio se deciden una vez por círculo y se tocan 0,3–0,9 s después de aparecer.)\n");

    for o in outs {
        profile_section(w, o);
    }
    compare_section(w, outs);
    recommendations(w, outs);
    s
}

fn profile_section(w: &mut String, o: &Outcome) {
    let _ = writeln!(w, "## Perfil: {}\n", o.profile.name);
    let _ = writeln!(
        w,
        "| Día | Altura máx. (día / acum.) | Partidas | Punt. media | PA ganados | PL cañón (online) | PL recompensa inicial | PL offline | XP offline / círculos | Mult. | PA sin gastar | PL sin gastar |"
    );
    let _ = writeln!(w, "|---|---|---|---|---|---|---|---|---|---|---|---|");
    for d in &o.days {
        let _ = writeln!(
            w,
            "| {} | {:.0} / {:.0} m | {} | {} | {} | {} | {} | {} | {} / {} | {} | {} | {} |",
            d.day,
            d.best_height_day,
            d.best_height_cum,
            d.runs,
            fmt_num(d.avg_score()),
            fmt_num(d.ascent_gained),
            fmt_num(d.lp_cannon),
            fmt_num(d.lp_reward),
            fmt_num(d.lp_offline),
            fmt_num(d.xp_offline),
            fmt_num(d.xp_circles),
            fmt_mult(d.multiplier),
            fmt_num(d.wallet_pa),
            fmt_num(d.wallet_lp)
        );
    }
    let _ = writeln!(
        w,
        "\n| Día | Saltos nivel (N / renac.) | Etapa | Capas | Reservas | Tienda Pot/Alc/Imp/Res | Compras | Tiros | Sin tiro (`None`) | Atascos (abandono) | Partidas <15 s | Círculos tocados/vistos |"
    );
    let _ = writeln!(w, "|---|---|---|---|---|---|---|---|---|---|---|---|");
    for d in &o.days {
        let _ = writeln!(
            w,
            "| {} | {} (N={}) / {} | {} | {} | {} | {}/{}/{}/{} | {} | {} | {} | {} | {} | {}/{} |",
            d.day,
            d.jump_level,
            d.jump_exponent,
            d.jump_rebirths,
            d.stage,
            d.layers,
            d.reserves,
            d.shop[0],
            d.shop[1],
            d.shop[2],
            d.shop[3],
            d.purchases,
            d.shots,
            d.no_plan,
            d.give_ups,
            d.short_runs,
            d.circles_tapped,
            d.circles_seen
        );
    }
    let m = &o.milestones;
    let _ = writeln!(w, "\n**Hitos** (tiempo simulado desde el inicio):\n");
    let _ = writeln!(w, "- Primera capa comprada: {}", fmt_time(m.first_layer));
    let _ = writeln!(w, "- Primera mejora de tienda: {}", fmt_time(m.first_upgrade));
    let _ = writeln!(w, "- Primer nivel de saltos (multiplicador > 1): {}", fmt_time(m.first_level_up));
    let _ = writeln!(w, "- Primer renacimiento de cebollas: {}", fmt_time(m.first_onion_rebirth));
    let _ = writeln!(w, "- Primer renacimiento de saltos: {}", fmt_time(m.first_jump_rebirth));
    let nodays: Vec<String> = o.days.iter().filter(|d| d.purchases == 0).map(|d| d.day.to_string()).collect();
    let _ = writeln!(
        w,
        "- Días sin ninguna compra posible: {}",
        if nodays.is_empty() { "ninguno".into() } else { nodays.join(", ") }
    );
    if o.profile.plays {
        let total_none: u32 = o.days.iter().map(|d| d.no_plan).sum();
        let total_shots: u32 = o.days.iter().map(|d| d.shots).sum();
        let short: u32 = o.days.iter().map(|d| d.short_runs).sum();
        let ended = o.run_durations.len();
        let avg_dur = if ended == 0 { 0.0 } else { o.run_durations.iter().sum::<f64>() / ended as f64 };
        let _ = writeln!(
            w,
            "- Partidas terminadas por derrota: {ended} de {} (duración media {:.0} s); < 15 s: {short}",
            o.total_runs, avg_dur
        );
        let _ = writeln!(
            w,
            "- `best_launch` sin tiro alcanzable: {total_none} de {total_shots} tiros ({:.1} %), abandonos por atasco: {}",
            100.0 * total_none as f64 / total_shots.max(1) as f64,
            o.days.iter().map(|d| d.give_ups).sum::<u32>()
        );
    }
    let _ = writeln!(w);
}

fn last(o: &Outcome) -> DayRecord {
    o.days.last().cloned().unwrap_or_default()
}

fn compare_section(w: &mut String, outs: &[Outcome]) {
    let _ = writeln!(w, "## Comparación: jugar vs. solo gimnasio (último día)\n");
    let _ = writeln!(
        w,
        "| Perfil | Altura máx. | Partidas | PA totales | Multiplicador | Saltos nivel/renac. | Etapa | Capas | Tienda total | PL totales (cañón+recompensa+offline) |"
    );
    let _ = writeln!(w, "|---|---|---|---|---|---|---|---|---|---|");
    for o in outs {
        let d = last(o);
        let pa: f64 = o.days.iter().map(|d| d.ascent_gained).sum();
        let pl: f64 = o.days.iter().map(|d| d.lp_cannon + d.lp_reward + d.lp_offline).sum();
        let runs: u32 = o.days.iter().map(|d| d.runs).sum();
        let _ = writeln!(
            w,
            "| {} | {:.0} m | {} | {} | x{:.3} | {} / {} | {} | {} | {} | {} |",
            o.profile.name,
            d.best_height_cum,
            runs,
            fmt_num(pa),
            fmt_mult(d.multiplier),
            d.jump_level,
            d.jump_rebirths,
            d.stage,
            d.layers,
            d.shop.iter().sum::<u32>(),
            fmt_num(pl)
        );
    }
    let _ = writeln!(w);
    if let Some(g) = outs.iter().find(|o| !o.profile.plays) {
        let gd = last(g);
        let _ = writeln!(
            w,
            "El perfil solo gimnasio termina con altura {:.0} m, 0 puntos de ascenso, {} capas y etapa {}: \
             **el gimnasio no sustituye jugar** en lo que respecta a cebollas y altura. Sí acumula multiplicador \
             ({}) y mejoras de tienda ({} niveles) sin jugar, que solo tienen valor al ascender.\n",
            gd.best_height_cum,
            gd.layers,
            gd.stage,
            fmt_mult(gd.multiplier),
            gd.shop.iter().sum::<u32>()
        );
    }
}

fn recommendations(w: &mut String, outs: &[Outcome]) {
    let _ = writeln!(w, "## Recomendaciones de balance\n");
    let _ = writeln!(w, "(Propuestas; `assets/balance.toml` NO se ha modificado.)\n");
    let _ = outs;
    crate::advice::write(w, outs);
}
