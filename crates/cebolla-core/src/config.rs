//! Parámetros de balance. Fuente única: `assets/balance.toml`, convertido a JSON por `build.rs`
//! y embebido en compilación.

use serde::{Deserialize, Serialize};

const DEFAULT_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/balance.json"));

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub world: WorldConfig,
    pub physics: PhysicsConfig,
    pub camera: CameraConfig,
    pub timing: TimingConfig,
    pub score: ScoreConfig,
    pub onion: OnionConfig,
    pub jump: JumpConfig,
    pub cannon: CannonConfig,
    pub offline: OfflineConfig,
    pub shop: ShopConfig,
    pub start: StartConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldConfig {
    pub width: f32,
    pub onion_radius: f32,
    pub wall_half_thickness: f32,
    pub first_wall_y: f32,
    pub material_band_height: f32,
    pub wall_len_min: f32,
    pub wall_len_max: f32,
    pub wall_tilt_max_deg: f32,
    pub step_y_min: f32,
    pub step_y_max: f32,
    pub edge_margin: f32,
    pub portal_radius: f32,
    pub portal_layers_chance: f32,
    pub portal_clone_chance: f32,
    pub layers_portal_amount: u32,
    pub clone_portal_factor: u32,
    pub reach_safety: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhysicsConfig {
    pub fixed_dt: f32,
    pub gravity: f32,
    pub launch_speed: f32,
    pub drag_x: f32,
    pub max_fall_speed: f32,
    pub min_swipe_px: f32,
    pub kill_margin: f32,
    pub side_margin: f32,
    pub clone_spread_deg: f32,
    pub max_active_onions: u32,
    pub start_flight_time: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CameraConfig {
    pub leader_screen_frac: f32,
    pub bottom_margin: f32,
    pub smoothing: f32,
    pub default_aspect: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimingConfig {
    pub period_s: f32,
    pub perfect: f32,
    pub excellent: f32,
    pub good: f32,
    /// Orden: [perfecto, excelente, bueno, deficiente].
    pub points_mult: [f64; 4],
    /// Probabilidad de conservar la capa en un impacto válido. Mismo orden.
    pub keep_layer_chance: [f32; 4],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreConfig {
    pub base_points: f64,
    pub combo_enabled: bool,
    pub combo_step: f64,
    pub combo_max: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnionConfig {
    pub start_layers: u32,
    pub layer_cost_base: f64,
    pub layer_cost_growth: f64,
    pub stage_cap_base: u32,
    pub stage_cap_step: u32,
    pub start_reserves: u32,
    pub reserves_per_rebirth: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JumpConfig {
    pub interval_s: f32,
    pub base_xp_per_jump: f64,
    pub xp_level_base: f64,
    pub xp_level_exp: f64,
    pub multiplier_base: f64,
    pub level_cap_base: u32,
    pub level_cap_step: u32,
    pub rebirth_xp_factor: f64,
    pub circle_spawn_min_s: f32,
    pub circle_spawn_max_s: f32,
    pub circle_life_s: f32,
    pub circle_xp_mult: f64,
    pub golden_chance: f32,
    pub golden_xp_mult: f64,
    pub max_circles: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CannonConfig {
    pub interval_s: f32,
    pub points_per_shot: f64,
    pub start_reward: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfflineConfig {
    pub max_hours: f64,
    /// Fracción de la producción online que rinden las máquinas sin jugar (0..=1).
    #[serde(default = "full_efficiency")]
    pub efficiency: f64,
}

fn full_efficiency() -> f64 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShopConfig {
    pub power: ShopItemConfig,
    pub reach: ShopItemConfig,
    pub start_impulse: ShopItemConfig,
    pub resistance: ShopItemConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShopItemConfig {
    pub base_cost: f64,
    pub growth: f64,
    pub per_level: f32,
    pub max_level: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartConfig {
    pub base_height: f32,
}

impl Config {
    /// Carga un balance alternativo en TOML (mismo esquema que `assets/balance.toml`).
    #[cfg(feature = "toml")]
    pub fn from_toml_str(s: &str) -> Result<Self, String> {
        toml::from_str(s).map_err(|e| e.to_string())
    }

    pub fn from_json_str(s: &str) -> Result<Self, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::from_json_str(DEFAULT_JSON).expect("assets/balance.toml inválido")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_balance_parses() {
        let c = Config::default();
        assert!(c.timing.perfect < c.timing.excellent && c.timing.excellent < c.timing.good);
        assert!(c.timing.good < 0.5);
        assert_eq!(c.timing.points_mult, [3.0, 2.0, 1.0, 0.5]);
    }
}
