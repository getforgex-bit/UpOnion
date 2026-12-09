//! Cañón de entrenamiento: produce puntos de lanzamiento automáticamente.
//! STUB con la API estable. Implementación completa: Sonnet B.
use crate::config::Config;
use crate::economy::Wallet;
use crate::view::CannonView;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Cannon {
    pub timer: f32,
}

impl Cannon {
    pub fn tick(&mut self, _dt: f32, _wallet: &mut Wallet, _cfg: &Config) {}
    /// Puntos de lanzamiento de `seconds` offline. Devuelve lo acreditado.
    pub fn add_offline(&mut self, _seconds: f64, _wallet: &mut Wallet, _cfg: &Config) -> f64 {
        0.0
    }
    pub fn view(&self, cfg: &Config) -> CannonView {
        CannonView { shot_phase: 0.0, points_per_shot: cfg.cannon.points_per_shot, interval_s: cfg.cannon.interval_s }
    }
}
