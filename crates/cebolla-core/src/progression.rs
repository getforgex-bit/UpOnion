//! Progreso de cebollas: capas máximas compradas, límite por etapa, renacimiento de cebollas.
//! STUB con la API estable. Implementación completa: Sonnet B.
use crate::config::Config;
use crate::economy::Wallet;
use crate::events::GameEvent;
use crate::view::OnionProgressView;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OnionProgress {
    pub max_layers: u32,
    /// Etapa = número de renacimientos de cebollas.
    pub stage: u32,
    /// Reservas con las que empieza cada partida.
    pub reserves: u32,
}

impl OnionProgress {
    pub fn new(cfg: &Config) -> Self {
        Self { max_layers: cfg.onion.start_layers, stage: 0, reserves: cfg.onion.start_reserves }
    }
    pub fn layer_cap(&self, cfg: &Config) -> u32 {
        cfg.onion.stage_cap_base + cfg.onion.stage_cap_step * self.stage
    }
    pub fn next_layer_cost(&self, _cfg: &Config) -> Option<f64> {
        None
    }
    pub fn buy_layer(&mut self, _wallet: &mut Wallet, _cfg: &Config, _events: &mut Vec<GameEvent>) -> bool {
        false
    }
    pub fn can_rebirth(&self, _cfg: &Config) -> bool {
        false
    }
    pub fn rebirth(&mut self, _cfg: &Config, _events: &mut Vec<GameEvent>) -> bool {
        false
    }
    pub fn view(&self, _wallet: &Wallet, cfg: &Config) -> OnionProgressView {
        OnionProgressView {
            max_layers: self.max_layers,
            start_layers: cfg.onion.start_layers,
            layer_cap: self.layer_cap(cfg),
            stage: self.stage,
            next_layer_cost: None,
            can_buy_layer: false,
            can_rebirth: false,
            reserves: self.reserves,
        }
    }
}
