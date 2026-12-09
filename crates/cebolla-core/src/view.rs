//! Snapshot de solo lectura que el frontend dibuja cada frame.
//! CONTRATO con el frontend: cambios aquí => regenerar tipos TS y actualizar docs/CONTRACT.md.
//! Coordenadas de mundo: x a la derecha, y hacia ARRIBA, 1 u = 1 m.

use crate::math::Vec2;
use crate::types::*;
use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// Segundos de simulación desde que se creó el juego.
    pub time: f64,
    /// `null` fuera de una partida (menús, gimnasio…).
    pub run: Option<RunView>,
    pub timing: TimingView,
    pub wallet: WalletView,
    pub onion: OnionProgressView,
    pub jump: JumpView,
    pub cannon: CannonView,
    pub shop: Vec<ShopItemView>,
    pub settings: SettingsView,
    pub stats: StatsView,
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunView {
    pub status: RunStatus,
    pub camera: CameraView,
    /// Cebollas ACTIVAS (simultáneas). Las reservas NO aparecen aquí.
    pub onions: Vec<OnionView>,
    /// Paredes cercanas a la cámara.
    pub walls: Vec<WallView>,
    pub portals: Vec<PortalView>,
    pub active_count: u32,
    /// Cebollas de reserva que quedan (no puntúan, no son clones).
    pub reserves: u32,
    /// Puntos de ascenso ganados en esta partida.
    pub score: f64,
    /// Altura de la cebolla activa más alta (m).
    pub height: f32,
    pub max_height: f32,
    pub material: MaterialView,
    /// Gesto en curso (dedo apoyado), si lo hay.
    pub aim: Option<AimView>,
    /// Perfectos encadenados (0 si el combo está desactivado).
    pub combo: u32,
    /// Multiplicador general permanente aplicado a los impactos.
    pub multiplier: f64,
    /// Ancho jugable del mundo (m). x válido en [0, world_width].
    pub world_width: f32,
}

/// Rectángulo visible del mundo. (x, y) = esquina INFERIOR izquierda.
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraView {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OnionView {
    pub id: u32,
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    /// Capas actuales (protección consumible). 0 = núcleo expuesto.
    pub layers: u32,
    /// Capas máximas compradas.
    pub max_layers: u32,
    pub state: OnionState,
    /// Pared a la que está adherida.
    pub wall_id: Option<u32>,
    /// Normal de la superficie si está adherida (apunta hacia fuera de la pared); (0,0) si no.
    pub normal: Vec2,
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WallView {
    pub id: u32,
    /// Extremos del eje de la pared.
    pub a: Vec2,
    pub b: Vec2,
    pub half_thickness: f32,
    pub material: MaterialId,
    /// Semilla estable para el trazo "a mano" (irregularidades del borde).
    pub style_seed: u32,
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalView {
    pub id: u32,
    pub kind: PortalKind,
    /// Capas que recupera (Layers) o factor de multiplicación (Clone).
    pub amount: u32,
    pub pos: Vec2,
    pub radius: f32,
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialView {
    pub current: MaterialId,
    pub next: MaterialId,
    /// Índice de banda (0 = primer material). Desde 13 la mezcla es aleatoria.
    pub band: u32,
    /// Progreso dentro de la banda actual [0, 1) para anticipar la transición.
    pub progress: f32,
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AimView {
    /// Precisión registrada al apoyar el dedo.
    pub grade: Grade,
    /// Dirección de lanzamiento en el mundo (unitaria) o (0,0) si el deslizamiento es corto.
    pub dir: Vec2,
    /// true si al soltar se lanzaría (deslizamiento suficiente y hay cebollas adheridas).
    pub valid: bool,
}

/// Barra oscilante (GDD §02). La zona perfecta NO cambia de tamaño con mejoras.
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimingView {
    /// Posición del indicador en [0, 1]; el centro (0.5) es perfecto.
    pub phase: f32,
    /// Semianchos de zona alrededor del centro.
    pub perfect: f32,
    pub excellent: f32,
    pub good: f32,
    /// Categoría bloqueada mientras el dedo está apoyado.
    pub locked: Option<Grade>,
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalletView {
    /// Puntos de ascenso / cebolla (se gastan en capas).
    pub ascent_points: f64,
    /// Puntos de lanzamiento (se gastan en la tienda física).
    pub launch_points: f64,
}

/// Progreso de cebollas: capas compradas, etapas y renacimiento de cebollas.
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OnionProgressView {
    pub max_layers: u32,
    pub start_layers: u32,
    /// Límite de capas de la etapa actual.
    pub layer_cap: u32,
    /// Etapa = número de renacimientos de cebollas.
    pub stage: u32,
    /// `null` si ya está en el límite.
    pub next_layer_cost: Option<f64>,
    pub can_buy_layer: bool,
    pub can_rebirth: bool,
    /// Reservas con las que empieza cada partida.
    pub reserves: u32,
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JumpView {
    pub level: u32,
    pub level_cap: u32,
    pub xp: f64,
    pub xp_to_next: f64,
    /// Niveles que se pueden confirmar ya con "Mejorar".
    pub levels_ready: u32,
    pub can_level_up: bool,
    pub can_rebirth: bool,
    pub rebirths: u32,
    /// Exponente N entrenado (persiste entre renacimientos de esta rama).
    pub exponent: u32,
    /// M = base^N.
    pub multiplier: f64,
    pub xp_per_jump: f64,
    /// Fase del salto automático [0, 1) para animar el trampolín.
    pub jump_phase: f32,
    pub circles: Vec<CircleView>,
}

/// Círculo que se encoge en la máquina de saltos. Coordenadas normalizadas del panel.
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CircleView {
    pub id: u32,
    /// [0, 1] dentro del área de la máquina.
    pub x: f32,
    pub y: f32,
    /// 1 al aparecer → 0 al desaparecer.
    pub scale: f32,
    pub kind: CircleKind,
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CannonView {
    /// Fase del ciclo de disparo [0, 1).
    pub shot_phase: f32,
    pub points_per_shot: f64,
    pub interval_s: f32,
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShopItemView {
    pub id: UpgradeId,
    pub level: u32,
    pub max_level: u32,
    /// `null` en el nivel máximo.
    pub cost: Option<f64>,
    pub affordable: bool,
    /// Efecto actual (multiplicador, metros o fracción según la mejora).
    pub effect: f32,
    pub next_effect: Option<f32>,
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    pub sound: bool,
    pub vibration: bool,
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatsView {
    pub best_height: f32,
    pub best_score: f64,
    pub runs: u32,
}
