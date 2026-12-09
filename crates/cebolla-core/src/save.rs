//! Guardado local versionado + producción offline con tope y protección de reloj.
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
#[serde(default)]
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
#[serde(default)]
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
#[serde(default)]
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

impl Default for SaveData {
    fn default() -> Self {
        Self::new(&Config::default(), 0, 0.0)
    }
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

    /// Carga un guardado: rechaza JSON inválido y versiones futuras, migra las antiguas
    /// y completa con valores por defecto los campos ausentes.
    pub fn from_json(s: &str) -> Result<Self, String> {
        let mut value: serde_json::Value = serde_json::from_str(s).map_err(|e| e.to_string())?;
        let obj = value.as_object_mut().ok_or("el guardado no es un objeto JSON")?;
        let version = match obj.get("version") {
            None => SAVE_VERSION as u64,
            Some(v) => v.as_u64().ok_or("versión de guardado inválida")?,
        };
        if version > SAVE_VERSION as u64 {
            return Err(format!("versión de guardado futura: {version} > {SAVE_VERSION}"));
        }
        let mut version = version as u32;
        // Punto de migración explícito: cada paso lleva `version` -> `version + 1`.
        while version < SAVE_VERSION {
            match version {
                // v0 -> v1: sin cambios de forma (los campos ausentes toman su valor por defecto).
                0 => {}
                v => return Err(format!("migración no definida desde la versión {v}")),
            }
            version += 1;
        }
        obj.insert("version".into(), version.into());
        serde_json::from_value(value).map_err(|e| e.to_string())
    }
}

/// Acredita producción offline de ambas máquinas desde `last_seen_ms` hasta `now_ms`
/// (tope `offline.max_hours`; si el reloj retrocede no acredita nada). Actualiza
/// `last_seen_ms` y devuelve `OfflineGains` si hubo ganancias.
pub fn apply_offline(save: &mut SaveData, now_ms: f64, cfg: &Config) -> Option<GameEvent> {
    if now_ms.is_nan() {
        return None;
    }
    if now_ms < save.last_seen_ms {
        save.last_seen_ms = now_ms;
        return None;
    }
    let elapsed = (now_ms - save.last_seen_ms) / 1000.0;
    save.last_seen_ms = now_ms;
    let seconds = elapsed.min(cfg.offline.max_hours * 3600.0);
    if seconds < 1.0 {
        return None;
    }
    // Las máquinas rinden una fracción de su ritmo online mientras no se juega.
    let productive = seconds * cfg.offline.efficiency.clamp(0.0, 1.0);
    let xp = save.jump.add_offline(productive, cfg);
    let launch_points = save.cannon.add_offline(productive, &mut save.wallet, cfg);
    if xp > 0.0 || launch_points > 0.0 { Some(GameEvent::OfflineGains { seconds, xp, launch_points }) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let c = Config::default();
        let mut s = SaveData::new(&c, 9, 1234.0);
        s.wallet.ascent_points = 42.5;
        s.wallet.launch_points = 7.0;
        s.onion.max_layers = 5;
        s.jump.exponent = 3;
        s.jump.xp = 11.0;
        s.shop.levels = [1, 2, 3, 4];
        s.settings.sound = false;
        s.stats.runs = 4;
        let back = SaveData::from_json(&s.to_json()).unwrap();
        assert_eq!(back, s);
    }

    #[test]
    fn missing_fields_use_defaults() {
        let s = SaveData::from_json("{}").unwrap();
        assert_eq!(s.version, SAVE_VERSION);
        assert_eq!(s.onion, OnionProgress::new(&Config::default()));
        let s = SaveData::from_json(r#"{"version":1,"wallet":{"ascent_points":5.0},"jump":{"exponent":4}}"#).unwrap();
        assert_eq!(s.wallet.ascent_points, 5.0);
        assert_eq!(s.wallet.launch_points, 0.0);
        assert_eq!(s.jump.exponent, 4);
        assert!(s.settings.sound);
    }

    #[test]
    fn rejects_bad_input() {
        assert!(SaveData::from_json("{no es json").is_err());
        assert!(SaveData::from_json("[1,2]").is_err());
        assert!(SaveData::from_json(r#"{"version":2}"#).is_err());
        assert!(SaveData::from_json(r#"{"version":"x"}"#).is_err());
        assert!(SaveData::from_json(r#"{"version":1,"wallet":"mal"}"#).is_err());
        assert!(SaveData::from_json(r#"{"version":0}"#).is_ok());
    }

    #[test]
    fn offline_credits_and_cap() {
        let mut c = Config::default();
        c.offline.efficiency = 1.0;
        let mut s = SaveData::new(&c, 1, 0.0);
        let g = apply_offline(&mut s, 10_000.0, &c);
        assert_eq!(
            g,
            Some(GameEvent::OfflineGains {
                seconds: 10.0,
                xp: 10.0 * c.jump.base_xp_per_jump / c.jump.interval_s as f64,
                launch_points: 3.0 * c.cannon.points_per_shot,
            })
        );
        assert_eq!(s.last_seen_ms, 10_000.0);
        assert_eq!(s.wallet.launch_points, 3.0 * c.cannon.points_per_shot);
        // Tope de horas.
        let mut s = SaveData::new(&c, 1, 0.0);
        let week = 7.0 * 24.0 * 3600.0 * 1000.0;
        let Some(GameEvent::OfflineGains { seconds, .. }) = apply_offline(&mut s, week, &c) else {
            panic!("debía haber ganancias");
        };
        assert_eq!(seconds, c.offline.max_hours * 3600.0);
        assert_eq!(s.last_seen_ms, week);
    }

    #[test]
    fn offline_efficiency_scales_production_not_elapsed_time() {
        let mut c = Config::default();
        c.offline.efficiency = 0.5;
        let mut s = SaveData::new(&c, 1, 0.0);
        let Some(GameEvent::OfflineGains { seconds, xp, launch_points }) = apply_offline(&mut s, 60_000.0, &c) else {
            panic!("debía haber ganancias");
        };
        assert_eq!(seconds, 60.0);
        assert_eq!(xp, 30.0 * c.jump.base_xp_per_jump / c.jump.interval_s as f64);
        assert_eq!(launch_points, (30.0 / c.cannon.interval_s as f64).floor() * c.cannon.points_per_shot);
        // Valores fuera de rango se acotan a 0..=1.
        c.offline.efficiency = 7.0;
        let mut s = SaveData::new(&c, 1, 0.0);
        let Some(GameEvent::OfflineGains { xp, .. }) = apply_offline(&mut s, 60_000.0, &c) else {
            panic!("debía haber ganancias");
        };
        assert_eq!(xp, 60.0 * c.jump.base_xp_per_jump / c.jump.interval_s as f64);
    }

    #[test]
    fn offline_clock_backwards_and_tiny() {
        let c = Config::default();
        let mut s = SaveData::new(&c, 1, 50_000.0);
        let before = s.clone();
        assert_eq!(apply_offline(&mut s, 10_000.0, &c), None);
        assert_eq!(s.last_seen_ms, 10_000.0);
        assert_eq!(s.wallet, before.wallet);
        assert_eq!(s.jump.xp, before.jump.xp);
        assert_eq!(apply_offline(&mut s, 10_900.0, &c), None);
        assert_eq!(s.wallet, before.wallet);
        assert_eq!(s.last_seen_ms, 10_900.0);
    }
}
