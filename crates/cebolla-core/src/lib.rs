//! # cebolla-core
//! Lógica pura y determinista de Proyecto Cebolla. Sin E/S ni dependencias de plataforma:
//! el frontend (web/wasm) llama a `Game` y dibuja `Snapshot`.
//!
//! Propiedad de módulos (para trabajo en paralelo):
//! - Claude: config, math, rng, timing, physics, onion/run, game, view, events, types
//! - Sonnet A: world
//! - Sonnet B: economy, progression, shop, gym, save

pub mod bot;
pub mod config;
pub mod economy;
pub mod events;
pub mod game;
pub mod gym;
pub mod math;
pub mod onion;
pub mod physics;
pub mod progression;
pub mod rng;
pub mod run;
pub mod save;
pub mod shop;
pub mod timing;
pub mod types;
pub mod view;
pub mod world;

pub use config::Config;
pub use events::GameEvent;
pub use game::Game;
pub use math::Vec2;
pub use types::*;
pub use view::Snapshot;
