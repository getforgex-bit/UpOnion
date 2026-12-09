//! # cebolla-core
//! Lógica pura y determinista de Proyecto Cebolla. Sin E/S ni dependencias de plataforma:
//! el frontend (web/wasm) llama a `Game` y dibuja `Snapshot`.

pub mod config;
pub mod events;
pub mod math;
pub mod physics;
pub mod rng;
pub mod timing;
pub mod types;
pub mod view;

pub use config::Config;
pub use events::GameEvent;
pub use math::Vec2;
pub use types::*;
pub use view::Snapshot;
