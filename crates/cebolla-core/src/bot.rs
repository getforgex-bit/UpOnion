//! Bot de referencia: busca por fuerza bruta un lanzamiento que suba a una pared más alta.
//! Herramienta para tests de integración y para el simulador de balance (no es IA del juego).

use crate::config::Config;
use crate::events::GameEvent;
use crate::math::Vec2;
use crate::run::Run;
use crate::types::{Grade, OnionState, RunStatus};

/// Resultado de evaluar una dirección.
#[derive(Debug, Clone, Copy)]
pub struct LaunchPlan {
    pub dir: Vec2,
    /// Altura de la cebolla más alta tras aterrizar.
    pub landed_height: f32,
}

/// Prueba `samples` direcciones (en el semicírculo superior ampliado) y devuelve la que deja a
/// alguna cebolla adherida más alto sin perder cebollas. `None` si ninguna mejora la altura.
pub fn best_launch(run: &Run, cfg: &Config, samples: u32, grade: Grade) -> Option<LaunchPlan> {
    if !run.has_stuck() {
        return None;
    }
    let start_top = run.onions().iter().map(|o| o.pos.y).fold(f32::MIN, f32::max);
    let start_count = run.onions().len();
    let mut best: Option<LaunchPlan> = None;
    for k in 0..samples {
        // De -20° a 200°: cubre lanzamientos laterales y hacia arriba.
        let deg = -20.0 + 220.0 * (k as f32 + 0.5) / samples as f32;
        let dir = Vec2::new(deg.to_radians().cos(), deg.to_radians().sin());
        let mut sim = run.clone();
        let mut ev = Vec::new();
        if sim.launch(dir, grade, cfg, &mut ev) == 0 {
            continue;
        }
        let dt = cfg.physics.fixed_dt;
        let mut t = 0.0;
        while t < 2.5
            && sim.onions().iter().any(|o| o.state == OnionState::Flying)
            && sim.status() == RunStatus::Playing
        {
            sim.step(dt, cfg, &mut ev);
            t += dt;
        }
        let lost = ev.iter().any(|e| matches!(e, GameEvent::OnionLost { .. } | GameEvent::ReserveUsed { .. }));
        if lost || sim.onions().len() < start_count || sim.status() != RunStatus::Playing {
            continue;
        }
        if sim.onions().iter().any(|o| o.state != OnionState::Stuck) {
            continue;
        }
        let top = sim.onions().iter().map(|o| o.pos.y).fold(f32::MIN, f32::max);
        if top > start_top + 0.3 && best.is_none_or(|b| top > b.landed_height) {
            best = Some(LaunchPlan { dir, landed_height: top });
        }
    }
    best
}

/// Avanza la partida hasta que no quede ninguna cebolla volando (o `max_s`).
pub fn settle(run: &mut Run, cfg: &Config, events: &mut Vec<GameEvent>, max_s: f32) {
    let dt = cfg.physics.fixed_dt;
    let mut t = 0.0;
    while t < max_s
        && run.status() != RunStatus::GameOver
        && (run.status() == RunStatus::StartCannon || run.onions().iter().any(|o| o.state != OnionState::Stuck))
    {
        run.step(dt, cfg, events);
        t += dt;
    }
}
