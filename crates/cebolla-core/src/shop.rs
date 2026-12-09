//! Tienda de lanzamiento: Potencia, Alcance, Impulso inicial, Resistencia.
//! STUB con la API estable. Implementación completa: Sonnet B.
use crate::config::Config;
use crate::economy::Wallet;
use crate::events::GameEvent;
use crate::types::UpgradeId;
use crate::view::ShopItemView;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Shop {
    /// Niveles indexados por `UpgradeId::index()`.
    pub levels: [u32; 4],
}

impl Shop {
    pub fn level(&self, id: UpgradeId) -> u32 {
        self.levels[id.index()]
    }
    pub fn cost(&self, _id: UpgradeId, _cfg: &Config) -> Option<f64> {
        None
    }
    pub fn buy(&mut self, _id: UpgradeId, _wallet: &mut Wallet, _cfg: &Config, _events: &mut Vec<GameEvent>) -> bool {
        false
    }
    /// Multiplicador de la rapidez de salida (≥ 1).
    pub fn power_mult(&self, _cfg: &Config) -> f32 {
        1.0
    }
    /// Multiplicador del arrastre horizontal (≤ 1, mínimo 0.1).
    pub fn drag_mult(&self, _cfg: &Config) -> f32 {
        1.0
    }
    /// Altura objetivo del cañón de inicio (m).
    pub fn start_height(&self, cfg: &Config) -> f32 {
        cfg.start.base_height
    }
    /// Reducción de la probabilidad de perder capa, en [0, 1).
    pub fn resistance(&self, _cfg: &Config) -> f32 {
        0.0
    }
    pub fn view(&self, _wallet: &Wallet, _cfg: &Config) -> Vec<ShopItemView> {
        Vec::new()
    }
}
