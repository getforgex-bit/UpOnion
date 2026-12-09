//! Eventos discretos para feedback (sonido, partículas, vibración, textos flotantes).
//! El frontend los obtiene con `drain_events()` una vez por frame.

use crate::math::Vec2;
use crate::types::*;
use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all_fields = "camelCase")]
pub enum GameEvent {
    RunStarted,
    /// El cañón de inicio dispara hacia `target_height`.
    StartCannonFired {
        target_height: f32,
    },
    /// Recompensa del cañón de inicio (al alcanzar la primera pared).
    StartRewardCredited {
        launch_points: f64,
    },
    /// Un gesto lanzó `count` cebollas adheridas.
    Launched {
        count: u32,
        grade: Grade,
    },
    /// Impacto válido contra una pared nueva: puntúa.
    Impact {
        onion_id: u32,
        wall_id: u32,
        grade: Grade,
        points: f64,
        pos: Vec2,
    },
    /// Se desprendió una capa (tira de papel).
    LayerLost {
        onion_id: u32,
        layers_left: u32,
        pos: Vec2,
    },
    /// Se perdió una cebolla activa. Las demás siguen.
    OnionLost {
        onion_id: u32,
        cause: DeathCause,
        pos: Vec2,
    },
    LayersPortal {
        onion_id: u32,
        portal_id: u32,
        gained: u32,
        pos: Vec2,
    },
    Cloned {
        source_id: u32,
        new_ids: Vec<u32>,
        portal_id: u32,
        pos: Vec2,
    },
    /// Se consumió una reserva al quedarse sin activas.
    ReserveUsed {
        reserves_left: u32,
        pos: Vec2,
    },
    MaterialChanged {
        material: MaterialId,
        band: u32,
    },
    RunEnded {
        score: f64,
        max_height: f32,
    },
    LayerBought {
        max_layers: u32,
    },
    OnionRebirth {
        stage: u32,
        reserves: u32,
        layer_cap: u32,
    },
    /// La barra de experiencia se llenó: hay niveles listos para "Mejorar".
    JumpReady {
        levels_ready: u32,
    },
    JumpLevelUp {
        level: u32,
        exponent: u32,
        multiplier: f64,
    },
    JumpRebirth {
        rebirths: u32,
        level_cap: u32,
        xp_per_jump: f64,
    },
    CircleHit {
        circle_id: u32,
        xp: f64,
        golden: bool,
    },
    UpgradeBought {
        id: UpgradeId,
        level: u32,
    },
    /// Producción acumulada con la app cerrada.
    OfflineGains {
        seconds: f64,
        xp: f64,
        launch_points: f64,
    },
}
