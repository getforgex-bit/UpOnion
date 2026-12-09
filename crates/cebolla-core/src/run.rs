//! Partida de ascenso. [Claude] — en implementación (Fase 1).
use crate::config::Config;
use crate::events::GameEvent;
use crate::math::Vec2;
use crate::physics::FlightParams;
use crate::types::{Grade, RunStatus};
use crate::view::{AimView, RunView};

/// Parámetros con los que empieza una partida (salen del progreso persistente).
#[derive(Debug, Clone)]
pub struct RunSetup {
    pub seed: u64,
    pub max_layers: u32,
    pub reserves: u32,
    pub multiplier: f64,
    pub flight: FlightParams,
    /// Reducción de la probabilidad de perder capa [0, 1).
    pub resistance: f32,
    pub start_height: f32,
}

#[derive(Debug, Clone)]
pub struct Run {
    status: RunStatus,
}

impl Run {
    pub fn new(_setup: RunSetup, _cfg: &Config, events: &mut Vec<GameEvent>) -> Self {
        events.push(GameEvent::RunStarted);
        Self { status: RunStatus::StartCannon }
    }
    pub fn step(&mut self, _dt: f32, _cfg: &Config, _events: &mut Vec<GameEvent>) {}
    pub fn set_aspect(&mut self, _aspect: f32) {}
    pub fn has_stuck(&self) -> bool {
        false
    }
    /// Lanza todas las cebollas adheridas. Devuelve cuántas salieron.
    pub fn launch(&mut self, _dir: Vec2, _grade: Grade, _cfg: &Config, _events: &mut Vec<GameEvent>) -> u32 {
        0
    }
    pub fn status(&self) -> RunStatus {
        self.status
    }
    pub fn score(&self) -> f64 {
        0.0
    }
    pub fn max_height(&self) -> f32 {
        0.0
    }
    pub fn view(&self, _aim: Option<AimView>, _cfg: &Config) -> RunView {
        unimplemented!("Run::view")
    }
}
