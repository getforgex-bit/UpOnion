//! Puente `wasm-bindgen` sobre `cebolla_core::Game`. Envoltorio 1:1 con nombres camelCase.
//! Los snapshots y eventos viajan como JSON (contrato en `docs/CONTRACT.md`).

use cebolla_core::Game;
use cebolla_core::types::UpgradeId;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WasmGame {
    game: Game,
}

/// Convierte el id textual de la tienda en `UpgradeId`.
fn parse_upgrade(id: &str) -> Option<UpgradeId> {
    match id {
        "Power" => Some(UpgradeId::Power),
        "Reach" => Some(UpgradeId::Reach),
        "StartImpulse" => Some(UpgradeId::StartImpulse),
        "Resistance" => Some(UpgradeId::Resistance),
        _ => None,
    }
}

#[wasm_bindgen]
impl WasmGame {
    #[wasm_bindgen(constructor)]
    pub fn new(save: Option<String>, now_ms: f64, seed: u32) -> WasmGame {
        WasmGame {
            game: Game::new(save.as_deref(), now_ms, u64::from(seed)),
        }
    }

    #[wasm_bindgen(js_name = tick)]
    pub fn tick(&mut self, dt_ms: f64) {
        self.game.tick(dt_ms);
    }

    #[wasm_bindgen(js_name = setViewport)]
    pub fn set_viewport(&mut self, width_px: f32, height_px: f32) {
        self.game.set_viewport(width_px, height_px);
    }

    #[wasm_bindgen(js_name = pointerDown)]
    pub fn pointer_down(&mut self, x: f32, y: f32) {
        self.game.pointer_down(x, y);
    }

    #[wasm_bindgen(js_name = pointerMove)]
    pub fn pointer_move(&mut self, x: f32, y: f32) {
        self.game.pointer_move(x, y);
    }

    #[wasm_bindgen(js_name = pointerUp)]
    pub fn pointer_up(&mut self, x: f32, y: f32) {
        self.game.pointer_up(x, y);
    }

    #[wasm_bindgen(js_name = pointerCancel)]
    pub fn pointer_cancel(&mut self) {
        self.game.pointer_cancel();
    }

    #[wasm_bindgen(js_name = startRun)]
    pub fn start_run(&mut self) -> bool {
        self.game.start_run()
    }

    #[wasm_bindgen(js_name = endRun)]
    pub fn end_run(&mut self) {
        self.game.end_run();
    }

    #[wasm_bindgen(js_name = snapshotJson)]
    pub fn snapshot_json(&self) -> String {
        self.game.snapshot_json()
    }

    #[wasm_bindgen(js_name = drainEventsJson)]
    pub fn drain_events_json(&mut self) -> String {
        self.game.drain_events_json()
    }

    #[wasm_bindgen(js_name = buyLayer)]
    pub fn buy_layer(&mut self) -> bool {
        self.game.buy_layer()
    }

    #[wasm_bindgen(js_name = onionRebirth)]
    pub fn onion_rebirth(&mut self) -> bool {
        self.game.onion_rebirth()
    }

    /// `id` = "Power" | "Reach" | "StartImpulse" | "Resistance"; otro valor da `false`.
    #[wasm_bindgen(js_name = buyUpgrade)]
    pub fn buy_upgrade(&mut self, id: &str) -> bool {
        parse_upgrade(id).is_some_and(|u| self.game.buy_upgrade(u))
    }

    #[wasm_bindgen(js_name = jumpTapCircle)]
    pub fn jump_tap_circle(&mut self, id: u32) -> bool {
        self.game.jump_tap_circle(id)
    }

    #[wasm_bindgen(js_name = jumpLevelUp)]
    pub fn jump_level_up(&mut self) -> bool {
        self.game.jump_level_up()
    }

    #[wasm_bindgen(js_name = jumpRebirth)]
    pub fn jump_rebirth(&mut self) -> bool {
        self.game.jump_rebirth()
    }

    #[wasm_bindgen(js_name = setSettings)]
    pub fn set_settings(&mut self, sound: bool, vibration: bool) {
        self.game.set_settings(sound, vibration);
    }

    #[wasm_bindgen(js_name = saveJson)]
    pub fn save_json(&mut self, now_ms: f64) -> String {
        self.game.save_json(now_ms)
    }

    #[wasm_bindgen(js_name = resetProgress)]
    pub fn reset_progress(&mut self) {
        self.game.reset_progress();
    }
}

#[cfg(test)]
mod tests {
    use super::parse_upgrade;

    #[test]
    fn ids_de_mejora() {
        assert!(parse_upgrade("Power").is_some());
        assert!(parse_upgrade("Resistance").is_some());
        assert!(parse_upgrade("power").is_none());
        assert!(parse_upgrade("").is_none());
    }
}
