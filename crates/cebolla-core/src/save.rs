//! Guardado local versionado + producción offline con tope y protección de reloj.
//! STUB con la API estable. Implementación completa: Sonnet B.
use crate::config::Config;
use crate::economy::Wallet;
use crate::events::GameEvent;
use crate::gym::{Cannon, JumpMachine};
use crate::progression::OnionProgress;
use crate::shop::Shop;
use crate::view::{SettingsView, StatsView};
use serde::{Deserialize, Serialize};

pub const SAVE_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub sound: bool,
    pub vibration: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { sound: true, vibration: true }
    }
}

impl Settings {
    pub fn view(&self) -> SettingsView {
        SettingsView { sound: self.sound, vibration: self.vibration }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Stats {
    pub best_height: f32,
    pub best_score: f64,
    pub runs: u32,
}

impl Stats {
    pub fn view(&self) -> StatsView {
        StatsView { best_height: self.best_height, best_score: self.best_score, runs: self.runs }
    }
}

/// Todo el progreso persistente. La partida en curso NO se guarda (D-11).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveData {
    pub version: u32,
    pub wallet: Wallet,
    pub onion: OnionProgress,
    pub jump: JumpMachine,
    pub cannon: Cannon,
    pub shop: Shop,
    pub settings: Settings,
    pub stats: Stats,
    /// Date.now() del último guardado/visita (ms).
    pub last_seen_ms: f64,
}

impl SaveData {
    pub fn new(cfg: &Config, seed: u64, now_ms: f64) -> Self {
        Self {
            version: SAVE_VERSION,
            wallet: Wallet::default(),
            onion: OnionProgress::new(cfg),
            jump: JumpMachine::new(cfg, seed),
            cannon: Cannon::default(),
            shop: Shop::default(),
            settings: Settings::default(),
            stats: Stats::default(),
            last_seen_ms: now_ms,
        }
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("SaveData serializable")
    }
    pub fn from_json(s: &str) -> Result<Self, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }
}

/// Acredita producción offline de ambas máquinas desde `last_seen_ms` hasta `now_ms`
/// (tope `offline.max_hours`; si el reloj retrocede no acredita nada). Actualiza
/// `last_seen_ms` y devuelve `OfflineGains` si hubo ganancias.
pub fn apply_offline(_save: &mut SaveData, _now_ms: f64, _cfg: &Config) -> Option<GameEvent> {
    None
}
