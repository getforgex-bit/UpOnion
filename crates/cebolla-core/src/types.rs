//! Enumeraciones compartidas por el core y el contrato con el frontend.

use serde::{Deserialize, Serialize};

/// Categoría de precisión capturada al tocar la pantalla (GDD §02).
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Grade {
    Perfect,
    Excellent,
    Good,
    Poor,
}

impl Grade {
    /// Índice en los arrays de balance: [perfecto, excelente, bueno, deficiente].
    pub fn index(self) -> usize {
        match self {
            Grade::Perfect => 0,
            Grade::Excellent => 1,
            Grade::Good => 2,
            Grade::Poor => 3,
        }
    }
}

/// Materiales en orden fijo (GDD §07). Después de `Wood` se mezclan al azar.
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MaterialId {
    ToiletPaper,
    WhitePaper,
    RuledPaper,
    DoubleRuled,
    GridPaper,
    GraphPaper,
    Kraft,
    Corrugated,
    Cardstock,
    Watercolor,
    Cork,
    Canvas,
    Wood,
}

impl MaterialId {
    pub const ORDER: [MaterialId; 13] = [
        MaterialId::ToiletPaper,
        MaterialId::WhitePaper,
        MaterialId::RuledPaper,
        MaterialId::DoubleRuled,
        MaterialId::GridPaper,
        MaterialId::GraphPaper,
        MaterialId::Kraft,
        MaterialId::Corrugated,
        MaterialId::Cardstock,
        MaterialId::Watercolor,
        MaterialId::Cork,
        MaterialId::Canvas,
        MaterialId::Wood,
    ];
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OnionState {
    /// Disparada por el cañón de inicio (sin colisiones hasta llegar a la primera pared).
    Starting,
    /// Adherida a una pared, lista para lanzarse.
    Stuck,
    Flying,
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PortalKind {
    /// Recupera capas.
    Layers,
    /// Multiplica cebollas activas.
    Clone,
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunStatus {
    /// Disparo del cañón de inicio en curso.
    StartCannon,
    Playing,
    /// Sin activas ni reservas.
    GameOver,
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeathCause {
    /// Perdió una capa sin capas restantes: se pierde el núcleo.
    NoLayers,
    /// Cayó por debajo de la cámara.
    Fell,
    /// Salió por un lateral.
    OutOfBounds,
}

/// Mejoras de la tienda de lanzamiento (GDD §06).
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UpgradeId {
    Power,
    Reach,
    StartImpulse,
    Resistance,
}

impl UpgradeId {
    pub const ALL: [UpgradeId; 4] = [
        UpgradeId::Power,
        UpgradeId::Reach,
        UpgradeId::StartImpulse,
        UpgradeId::Resistance,
    ];
    pub fn index(self) -> usize {
        match self {
            UpgradeId::Power => 0,
            UpgradeId::Reach => 1,
            UpgradeId::StartImpulse => 2,
            UpgradeId::Resistance => 3,
        }
    }
}

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CircleKind {
    Normal,
    Golden,
}
