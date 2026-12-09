//! Cañón de entrenamiento: produce puntos de lanzamiento automáticamente (GDD §06).
use crate::config::Config;
use crate::economy::Wallet;
use crate::view::CannonView;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cannon {
    pub timer: f32,
}

impl Cannon {
    pub fn tick(&mut self, dt: f32, wallet: &mut Wallet, cfg: &Config) {
        if dt <= 0.0 {
            return;
        }
        let interval = cfg.cannon.interval_s.max(1e-3);
        self.timer += dt;
        let n = (self.timer / interval).floor();
        if n >= 1.0 {
            self.timer -= n * interval;
            wallet.launch_points += n as f64 * cfg.cannon.points_per_shot;
        }
    }
    /// Puntos de lanzamiento de `seconds` offline. Devuelve lo acreditado.
    pub fn add_offline(&mut self, seconds: f64, wallet: &mut Wallet, cfg: &Config) -> f64 {
        if seconds.is_nan() || seconds <= 0.0 {
            return 0.0;
        }
        let shots = (seconds / cfg.cannon.interval_s.max(1e-3) as f64).floor();
        let pts = shots * cfg.cannon.points_per_shot;
        wallet.launch_points += pts;
        pts
    }
    pub fn view(&self, cfg: &Config) -> CannonView {
        CannonView {
            shot_phase: (self.timer / cfg.cannon.interval_s.max(1e-3)).clamp(0.0, 0.999_999),
            points_per_shot: cfg.cannon.points_per_shot,
            interval_s: cfg.cannon.interval_s,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shoots_every_interval() {
        let c = Config::default();
        let mut w = Wallet::default();
        let mut k = Cannon::default();
        k.tick(c.cannon.interval_s * 0.5, &mut w, &c);
        assert_eq!(w.launch_points, 0.0);
        assert!((k.view(&c).shot_phase - 0.5).abs() < 1e-5);
        k.tick(c.cannon.interval_s * 0.5, &mut w, &c);
        assert_eq!(w.launch_points, c.cannon.points_per_shot);
        k.tick(c.cannon.interval_s * 2.0, &mut w, &c);
        assert_eq!(w.launch_points, 3.0 * c.cannon.points_per_shot);
        assert_eq!(w.ascent_points, 0.0);
    }

    #[test]
    fn offline() {
        let c = Config::default();
        let mut w = Wallet::default();
        let mut k = Cannon::default();
        let got = k.add_offline(10.0, &mut w, &c);
        assert_eq!(got, 3.0 * c.cannon.points_per_shot);
        assert_eq!(w.launch_points, got);
        assert_eq!(k.add_offline(-5.0, &mut w, &c), 0.0);
    }
}
