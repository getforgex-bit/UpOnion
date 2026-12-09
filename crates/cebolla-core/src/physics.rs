//! Física de vuelo: balística con gravedad y arrastre horizontal, paso fijo.
//! Potencia = rapidez de salida. Alcance = menos arrastre horizontal (arco más largo
//! y plano sin ganar altura). Ver docs/decisions/decisiones.md (D-03).

use crate::config::Config;
use crate::math::Vec2;

/// Parámetros de vuelo efectivos de una partida (base + mejoras).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlightParams {
    pub launch_speed: f32,
    pub gravity: f32,
    pub drag_x: f32,
    pub max_fall_speed: f32,
}

impl FlightParams {
    /// Parámetros base sin mejoras.
    pub fn base(cfg: &Config) -> Self {
        Self {
            launch_speed: cfg.physics.launch_speed,
            gravity: cfg.physics.gravity,
            drag_x: cfg.physics.drag_x,
            max_fall_speed: cfg.physics.max_fall_speed,
        }
    }

    /// Aplica las mejoras de la tienda: `power_mult` multiplica la rapidez,
    /// `drag_mult` multiplica el arrastre horizontal.
    pub fn with_upgrades(cfg: &Config, power_mult: f32, drag_mult: f32) -> Self {
        let mut p = Self::base(cfg);
        p.launch_speed *= power_mult;
        p.drag_x *= drag_mult;
        p
    }

    /// Escala todo para pruebas de alcanzabilidad conservadoras.
    pub fn scaled_speed(self, k: f32) -> Self {
        Self { launch_speed: self.launch_speed * k, ..self }
    }
}

/// Integra un paso (Euler semi-implícito). Devuelve (pos, vel) nuevos.
pub fn step_flight(pos: Vec2, vel: Vec2, p: &FlightParams, dt: f32) -> (Vec2, Vec2) {
    let mut v = vel;
    v.y -= p.gravity * dt;
    if v.y < -p.max_fall_speed {
        v.y = -p.max_fall_speed;
    }
    v.x *= (-p.drag_x * dt).exp();
    (pos + v * dt, v)
}

/// Simula una trayectoria desde `pos` con dirección `dir` (unitaria) y llama a `visit`
/// en cada paso con (pos, vel). Se detiene cuando `visit` devuelve false o tras `max_t` s.
pub fn trace(
    pos: Vec2,
    dir: Vec2,
    p: &FlightParams,
    dt: f32,
    max_t: f32,
    mut visit: impl FnMut(Vec2, Vec2) -> bool,
) {
    let mut x = pos;
    let mut v = dir.normalized() * p.launch_speed;
    let mut t = 0.0;
    while t < max_t {
        let (nx, nv) = step_flight(x, v, p, dt);
        x = nx;
        v = nv;
        t += dt;
        if !visit(x, v) {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertical_apex_matches_ballistics() {
        let cfg = Config::default();
        let p = FlightParams::base(&cfg);
        let mut apex: f32 = 0.0;
        trace(Vec2::ZERO, Vec2::new(0.0, 1.0), &p, 1.0 / 240.0, 3.0, |x, v| {
            apex = apex.max(x.y);
            v.y > 0.0
        });
        let expected = p.launch_speed * p.launch_speed / (2.0 * p.gravity);
        assert!((apex - expected).abs() / expected < 0.02, "apex {apex} vs {expected}");
    }

    #[test]
    fn less_drag_goes_farther_not_higher() {
        let cfg = Config::default();
        let base = FlightParams::base(&cfg);
        let reach = FlightParams::with_upgrades(&cfg, 1.0, 0.4);
        let land = |p: FlightParams| {
            let mut out = (0.0f32, 0.0f32);
            trace(Vec2::ZERO, Vec2::new(1.0, 1.0), &p, 1.0 / 240.0, 5.0, |x, _| {
                out.1 = out.1.max(x.y);
                out.0 = x.x;
                x.y >= 0.0
            });
            out
        };
        let (dx_base, h_base) = land(base);
        let (dx_reach, h_reach) = land(reach);
        assert!(dx_reach > dx_base * 1.05);
        assert!((h_reach - h_base).abs() < 0.05);
    }
}
