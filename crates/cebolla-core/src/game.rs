//! Fachada única del core. Todo lo que hace el frontend pasa por aquí.
//! API ESTABLE: la envuelve `cebolla-wasm` 1:1 (nombres en camelCase en JS).

use crate::config::Config;
use crate::events::GameEvent;
use crate::math::Vec2;
use crate::physics::FlightParams;
use crate::rng::Rng;
use crate::run::{Run, RunSetup};
use crate::save::{self, SaveData};
use crate::timing;
use crate::types::{Grade, RunStatus, UpgradeId};
use crate::view::{AimView, Snapshot, TimingView};

/// Gesto en curso: precisión fijada al apoyar el dedo (GDD §02).
#[derive(Debug, Clone, Copy)]
struct Gesture {
    start: Vec2,
    current: Vec2,
    grade: Grade,
}

#[derive(Debug, Clone)]
pub struct Game {
    cfg: Config,
    meta: SaveData,
    run: Option<Run>,
    events: Vec<GameEvent>,
    /// Tiempo de simulación (s).
    time: f64,
    /// Acumulador del paso fijo (s).
    accumulator: f64,
    aspect: f32,
    gesture: Option<Gesture>,
    rng: Rng,
}

impl Game {
    /// Crea el juego con el balance por defecto. `save_json` corrupto ⇒ progreso nuevo.
    pub fn new(save_json: Option<&str>, now_ms: f64, seed: u64) -> Self {
        Self::with_config(Config::default(), save_json, now_ms, seed)
    }

    pub fn with_config(cfg: Config, save_json: Option<&str>, now_ms: f64, seed: u64) -> Self {
        // Entradas no finitas (NaN/inf) nunca deben llegar al estado persistente.
        let now_ms = if now_ms.is_finite() { now_ms } else { 0.0 };
        let mut events = Vec::new();
        let meta = match save_json.map(SaveData::from_json) {
            Some(Ok(mut data)) => {
                if let Some(ev) = save::apply_offline(&mut data, now_ms, &cfg) {
                    events.push(ev);
                }
                data
            }
            _ => SaveData::new(&cfg, seed, now_ms),
        };
        let aspect = cfg.camera.default_aspect;
        Self {
            cfg,
            meta,
            run: None,
            events,
            time: 0.0,
            accumulator: 0.0,
            aspect,
            gesture: None,
            rng: Rng::new(seed ^ 0xC0FF_EE00),
        }
    }

    pub fn config(&self) -> &Config {
        &self.cfg
    }

    /// Avanza la simulación `dt_ms` (se trocea en pasos fijos; máx. 250 ms por llamada).
    pub fn tick(&mut self, dt_ms: f64) {
        if !dt_ms.is_finite() {
            return;
        }
        let fixed = self.cfg.physics.fixed_dt as f64;
        self.accumulator += (dt_ms / 1000.0).clamp(0.0, 0.25);
        while self.accumulator >= fixed {
            self.accumulator -= fixed;
            self.step(fixed as f32);
        }
    }

    fn step(&mut self, dt: f32) {
        let first = self.events.len();
        let cfg = &self.cfg;
        self.meta.jump.tick(dt, cfg, &mut self.events);
        self.meta.cannon.tick(dt, &mut self.meta.wallet, cfg);
        if let Some(run) = self.run.as_mut() {
            let was_over = run.status() == RunStatus::GameOver;
            run.step(dt, cfg, &mut self.events);
            if !was_over && run.status() == RunStatus::GameOver {
                let (score, h) = (run.score(), run.max_height());
                let st = &mut self.meta.stats;
                st.best_score = st.best_score.max(score);
                st.best_height = st.best_height.max(h);
            }
        }
        // Acreditar en la cartera lo que la partida generó en este paso (D-11, D-12).
        for ev in &self.events[first..] {
            match ev {
                GameEvent::Impact { points, .. } => self.meta.wallet.ascent_points += points,
                GameEvent::StartRewardCredited { launch_points } => self.meta.wallet.launch_points += launch_points,
                _ => {}
            }
        }
        self.time += dt as f64;
    }

    /// Relación de aspecto del canvas (ancho/alto en px).
    pub fn set_viewport(&mut self, width_px: f32, height_px: f32) {
        if width_px > 0.0 && height_px > 0.0 {
            self.aspect = width_px / height_px;
            if let Some(run) = self.run.as_mut() {
                run.set_aspect(self.aspect);
            }
        }
    }

    // ---- Gesto (coordenadas de pantalla en px CSS, y hacia abajo) ----

    pub fn pointer_down(&mut self, x: f32, y: f32) {
        let grade = timing::grade_at(self.time, &self.cfg.timing);
        let p = Vec2::new(x, y);
        self.gesture = Some(Gesture { start: p, current: p, grade });
    }

    pub fn pointer_move(&mut self, x: f32, y: f32) {
        if let Some(g) = self.gesture.as_mut() {
            g.current = Vec2::new(x, y);
        }
    }

    pub fn pointer_up(&mut self, x: f32, y: f32) {
        self.pointer_move(x, y);
        let Some(g) = self.gesture.take() else { return };
        let Some(dir) = self.swipe_dir(&g) else { return };
        if let Some(run) = self.run.as_mut() {
            run.launch(dir, g.grade, &self.cfg, &mut self.events);
        }
    }

    pub fn pointer_cancel(&mut self) {
        self.gesture = None;
    }

    /// Dirección de mundo (unitaria) si el deslizamiento supera el mínimo.
    fn swipe_dir(&self, g: &Gesture) -> Option<Vec2> {
        let d = g.current - g.start;
        if d.len() < self.cfg.physics.min_swipe_px {
            return None;
        }
        Some(Vec2::new(d.x, -d.y).normalized())
    }

    fn aim(&self) -> Option<AimView> {
        let g = self.gesture?;
        let dir = self.swipe_dir(&g);
        let can = self.run.as_ref().is_some_and(|r| r.has_stuck());
        Some(AimView { grade: g.grade, dir: dir.unwrap_or(Vec2::ZERO), valid: dir.is_some() && can })
    }

    // ---- Partida ----

    pub fn start_run(&mut self) -> bool {
        if self.run.as_ref().is_some_and(|r| r.status() != RunStatus::GameOver) {
            return false;
        }
        let cfg = &self.cfg;
        let shop = &self.meta.shop;
        let setup = RunSetup {
            seed: self.rng.next_u64(),
            max_layers: self.meta.onion.max_layers,
            reserves: self.meta.onion.reserves,
            multiplier: self.meta.jump.multiplier(cfg),
            flight: FlightParams::with_upgrades(cfg, shop.power_mult(cfg), shop.drag_mult(cfg)),
            resistance: shop.resistance(cfg),
            start_height: shop.start_height(cfg),
        };
        let mut run = Run::new(setup, cfg, &mut self.events);
        run.set_aspect(self.aspect);
        self.run = Some(run);
        self.gesture = None;
        self.meta.stats.runs += 1;
        true
    }

    /// Abandona/cierra la partida. Lo ganado ya está en la cartera.
    pub fn end_run(&mut self) {
        if let Some(run) = self.run.take()
            && run.status() != RunStatus::GameOver
        {
            let (score, h) = (run.score(), run.max_height());
            let st = &mut self.meta.stats;
            st.best_score = st.best_score.max(score);
            st.best_height = st.best_height.max(h);
            self.events.push(GameEvent::RunEnded { score, max_height: h });
        }
        self.gesture = None;
    }

    // ---- Progreso ----

    pub fn buy_layer(&mut self) -> bool {
        self.meta.onion.buy_layer(&mut self.meta.wallet, &self.cfg, &mut self.events)
    }

    pub fn onion_rebirth(&mut self) -> bool {
        self.meta.onion.rebirth(&self.cfg, &mut self.events)
    }

    pub fn buy_upgrade(&mut self, id: UpgradeId) -> bool {
        self.meta.shop.buy(id, &mut self.meta.wallet, &self.cfg, &mut self.events)
    }

    pub fn jump_tap_circle(&mut self, id: u32) -> bool {
        self.meta.jump.tap_circle(id, &self.cfg, &mut self.events)
    }

    pub fn jump_level_up(&mut self) -> bool {
        self.meta.jump.level_up(&self.cfg, &mut self.events)
    }

    pub fn jump_rebirth(&mut self) -> bool {
        self.meta.jump.rebirth(&self.cfg, &mut self.events)
    }

    pub fn set_settings(&mut self, sound: bool, vibration: bool) {
        self.meta.settings.sound = sound;
        self.meta.settings.vibration = vibration;
    }

    pub fn reset_progress(&mut self) {
        let seed = self.rng.next_u64();
        let now = self.meta.last_seen_ms;
        self.meta = SaveData::new(&self.cfg, seed, now);
        self.run = None;
        self.gesture = None;
    }

    // ---- Salida ----

    pub fn save_json(&mut self, now_ms: f64) -> String {
        if now_ms.is_finite() && now_ms >= self.meta.last_seen_ms {
            self.meta.last_seen_ms = now_ms;
        }
        self.meta.to_json()
    }

    pub fn drain_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn drain_events_json(&mut self) -> String {
        serde_json::to_string(&self.drain_events()).expect("eventos serializables")
    }

    pub fn snapshot(&self) -> Snapshot {
        let cfg = &self.cfg;
        let t = &cfg.timing;
        Snapshot {
            time: self.time,
            run: self.run.as_ref().map(|r| r.view(self.aim(), cfg)),
            timing: TimingView {
                phase: timing::phase_at(self.time, t),
                perfect: t.perfect,
                excellent: t.excellent,
                good: t.good,
                locked: self.gesture.map(|g| g.grade),
            },
            wallet: self.meta.wallet.view(),
            onion: self.meta.onion.view(&self.meta.wallet, cfg),
            jump: self.meta.jump.view(cfg),
            cannon: self.meta.cannon.view(cfg),
            shop: self.meta.shop.view(&self.meta.wallet, cfg),
            settings: self.meta.settings.view(),
            stats: self.meta.stats.view(),
        }
    }

    pub fn snapshot_json(&self) -> String {
        serde_json::to_string(&self.snapshot()).expect("snapshot serializable")
    }

    /// Progreso persistente (para tests y el simulador).
    pub fn meta(&self) -> &SaveData {
        &self.meta
    }
    pub fn meta_mut(&mut self) -> &mut SaveData {
        &mut self.meta
    }
    pub fn run(&self) -> Option<&Run> {
        self.run.as_ref()
    }
    pub fn time(&self) -> f64 {
        self.time
    }
}
