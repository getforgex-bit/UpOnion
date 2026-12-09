//! Máquina de saltos: XP automática, círculos que se encogen, niveles con "Mejorar",
//! multiplicador M = base^N y renacimiento propio.
//! STUB con la API estable. Implementación completa: Sonnet B.
use crate::config::Config;
use crate::events::GameEvent;
use crate::view::JumpView;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct JumpMachine {
    pub level: u32,
    pub xp: f64,
    pub rebirths: u32,
    /// Exponente N entrenado (persiste entre renacimientos de esta rama).
    pub exponent: u32,
}

impl JumpMachine {
    pub fn new(_cfg: &Config, _seed: u64) -> Self {
        Self { level: 0, xp: 0.0, rebirths: 0, exponent: 0 }
    }
    pub fn tick(&mut self, _dt: f32, _cfg: &Config, _events: &mut Vec<GameEvent>) {}
    pub fn tap_circle(&mut self, _id: u32, _cfg: &Config, _events: &mut Vec<GameEvent>) -> bool {
        false
    }
    pub fn level_up(&mut self, _cfg: &Config, _events: &mut Vec<GameEvent>) -> bool {
        false
    }
    pub fn rebirth(&mut self, _cfg: &Config, _events: &mut Vec<GameEvent>) -> bool {
        false
    }
    pub fn multiplier(&self, cfg: &Config) -> f64 {
        cfg.jump.multiplier_base.powi(self.exponent as i32)
    }
    /// XP ganada en `seconds` de producción offline (sin círculos). Devuelve la XP acreditada.
    pub fn add_offline(&mut self, _seconds: f64, _cfg: &Config) -> f64 {
        0.0
    }
    pub fn view(&self, cfg: &Config) -> JumpView {
        JumpView {
            level: self.level,
            level_cap: cfg.jump.level_cap_base,
            xp: self.xp,
            xp_to_next: 1.0,
            levels_ready: 0,
            can_level_up: false,
            can_rebirth: false,
            rebirths: self.rebirths,
            exponent: self.exponent,
            multiplier: self.multiplier(cfg),
            xp_per_jump: cfg.jump.base_xp_per_jump,
            jump_phase: 0.0,
            circles: Vec::new(),
        }
    }
}
