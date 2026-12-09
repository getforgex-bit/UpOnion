//! Jugador simulado: maneja `Game` solo con la API pública (como el frontend).

use crate::rng::Rng64;
use cebolla_core::bot::best_launch;
use cebolla_core::events::GameEvent;
use cebolla_core::types::{Grade, OnionState, RunStatus, UpgradeId};
use cebolla_core::{Config, Game, timing};
use std::collections::HashSet;

const FRAME_MS: f64 = 1000.0 / 60.0;
/// Lanzamientos sin avanzar de altura tras los cuales el jugador abandona la partida.
const BLIND_GIVE_UP: u32 = 8;
const SHORT_RUN_S: f64 = 15.0;

#[derive(Debug, Clone)]
pub struct Profile {
    pub key: &'static str,
    pub name: &'static str,
    /// Probabilidad de objetivo por categoría: [perfecto, excelente, bueno, deficiente].
    pub grades: [f64; 4],
    /// Error angular uniforme en ±grados.
    pub noise_deg: f64,
    /// Fracción de círculos del gimnasio que toca.
    pub gym_prob: f64,
    /// Tiempo de reacción entre tiros (s).
    pub react: (f64, f64),
    pub plays: bool,
}

pub fn profiles() -> Vec<Profile> {
    vec![
        Profile {
            key: "casual",
            name: "Casual",
            grades: [0.10, 0.30, 0.40, 0.20],
            noise_deg: 8.0,
            gym_prob: 0.30,
            react: (0.8, 1.5),
            plays: true,
        },
        Profile {
            key: "medio",
            name: "Medio",
            grades: [0.20, 0.40, 0.30, 0.10],
            noise_deg: 5.0,
            gym_prob: 0.50,
            react: (0.6, 1.1),
            plays: true,
        },
        Profile {
            key: "experto",
            name: "Experto",
            grades: [0.40, 0.40, 0.15, 0.05],
            noise_deg: 2.0,
            gym_prob: 0.80,
            react: (0.4, 0.7),
            plays: true,
        },
        Profile {
            key: "solo-gimnasio",
            name: "Solo gimnasio",
            grades: [0.0, 0.0, 0.0, 1.0],
            noise_deg: 0.0,
            gym_prob: 0.80,
            react: (0.4, 0.7),
            plays: false,
        },
    ]
}

#[derive(Debug, Clone, Copy)]
pub struct Params {
    pub days: u32,
    pub sessions_per_day: u32,
    pub session_min: f64,
    pub seed: u64,
    /// Muestras de `best_launch` por tiro.
    pub samples: u32,
}

/// Acumuladores de un día.
#[derive(Debug, Clone, Default)]
pub struct DayRecord {
    pub day: u32,
    pub best_height_cum: f32,
    pub best_height_day: f32,
    pub runs: u32,
    pub run_scores: f64,
    pub ascent_gained: f64,
    pub lp_cannon: f64,
    pub lp_reward: f64,
    pub lp_offline: f64,
    pub xp_offline: f64,
    pub xp_circles: f64,
    pub wallet_pa: f64,
    pub wallet_lp: f64,
    pub multiplier: f64,
    pub jump_level: u32,
    pub jump_exponent: u32,
    pub jump_rebirths: u32,
    pub stage: u32,
    pub layers: u32,
    pub reserves: u32,
    pub shop: [u32; 4],
    pub purchases: u32,
    pub blind_shots: u32,
    pub no_plan: u32,
    pub shots: u32,
    pub short_runs: u32,
    pub give_ups: u32,
    pub abandoned_by_session: u32,
    pub circles_tapped: u32,
    pub circles_seen: u32,
}

impl DayRecord {
    pub fn avg_score(&self) -> f64 {
        if self.runs == 0 { 0.0 } else { self.run_scores / self.runs as f64 }
    }
}

/// Hitos: segundos de tiempo simulado desde el inicio (None = no alcanzado).
#[derive(Debug, Clone, Default)]
pub struct Milestones {
    pub first_layer: Option<f64>,
    pub first_upgrade: Option<f64>,
    pub first_level_up: Option<f64>,
    pub first_onion_rebirth: Option<f64>,
    pub first_jump_rebirth: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct Outcome {
    pub profile: Profile,
    pub days: Vec<DayRecord>,
    pub milestones: Milestones,
    pub total_runs: u32,
    pub run_durations: Vec<f64>,
}

struct RunTrack {
    start_clock: f64,
    blind_streak: u32,
    best_h_at_streak: f32,
}

struct Sim {
    p: Profile,
    par: Params,
    cfg: Config,
    game: Game,
    rng: Rng64,
    now_ms: f64,
    clock: f64,
    session_elapsed: f64,
    day: DayRecord,
    days: Vec<DayRecord>,
    ms: Milestones,
    seen: HashSet<u32>,
    pending: Vec<(u32, f64)>,
    last_spend: f64,
    frame: u64,
    durations: Vec<f64>,
    total_runs: u32,
    day_best_h: f32,
}

pub fn simulate(p: &Profile, par: Params, cfg: &Config) -> Outcome {
    let cfg = cfg.clone();
    let game = Game::with_config(cfg.clone(), None, 0.0, par.seed);
    let mut s = Sim {
        p: p.clone(),
        par,
        cfg,
        game,
        rng: Rng64::new(par.seed ^ (p.key.len() as u64 * 0x1234_5679)),
        now_ms: 0.0,
        clock: 0.0,
        session_elapsed: 0.0,
        day: DayRecord::default(),
        days: Vec::new(),
        ms: Milestones::default(),
        seen: HashSet::new(),
        pending: Vec::new(),
        last_spend: 0.0,
        frame: 0,
        durations: Vec::new(),
        total_runs: 0,
        day_best_h: 0.0,
    };
    s.game.set_viewport(412.0, 915.0);
    s.drive();
    Outcome { profile: s.p, days: s.days, milestones: s.ms, total_runs: s.total_runs, run_durations: s.durations }
}

impl Sim {
    fn drive(&mut self) {
        let session_s = self.par.session_min * 60.0;
        let offline_s = (24.0 * 3600.0 / self.par.sessions_per_day as f64 - session_s).max(0.0);
        let mut idx: u64 = 0;
        for d in 0..self.par.days {
            self.day = DayRecord { day: d + 1, ..Default::default() };
            self.day_best_h = 0.0;
            for _ in 0..self.par.sessions_per_day {
                if idx > 0 {
                    self.reload(offline_s, idx);
                }
                idx += 1;
                self.session(session_s);
                self.now_ms += session_s * 1000.0;
            }
            self.close_day();
        }
    }

    /// Guarda, deja pasar `offline_s` y recrea el juego desde el JSON (guardado + offline reales).
    fn reload(&mut self, offline_s: f64, idx: u64) {
        let json = self.game.save_json(self.now_ms);
        self.now_ms += offline_s * 1000.0;
        self.clock += offline_s;
        self.game =
            Game::with_config(self.cfg.clone(), Some(&json), self.now_ms, self.par.seed.wrapping_add(idx * 7919));
        self.game.set_viewport(412.0, 915.0);
        self.seen.clear();
        self.pending.clear();
        for ev in self.game.drain_events() {
            if let GameEvent::OfflineGains { xp, launch_points, .. } = ev {
                self.day.xp_offline += xp;
                self.day.lp_offline += launch_points;
            }
        }
    }

    fn close_day(&mut self) {
        let m = self.game.meta();
        let cfg = &self.cfg;
        let mut d = std::mem::take(&mut self.day);
        d.best_height_cum = m.stats.best_height;
        d.best_height_day = self.day_best_h;
        d.wallet_pa = m.wallet.ascent_points;
        d.wallet_lp = m.wallet.launch_points;
        d.multiplier = m.jump.multiplier(cfg);
        d.jump_level = m.jump.level;
        d.jump_exponent = m.jump.exponent;
        d.jump_rebirths = m.jump.rebirths;
        d.stage = m.onion.stage;
        d.layers = m.onion.max_layers;
        d.reserves = m.onion.reserves;
        d.shop = m.shop.levels;
        self.days.push(d);
    }

    fn session(&mut self, secs: f64) {
        self.session_elapsed = 0.0;
        self.spend();
        if self.p.plays {
            while self.session_elapsed < secs {
                self.spend();
                if !self.game.start_run() {
                    self.game.end_run();
                    self.game.start_run();
                }
                self.play_run(secs);
            }
        } else {
            while self.session_elapsed < secs {
                self.pump(100.0);
                if self.clock - self.last_spend > 10.0 {
                    self.spend();
                }
            }
        }
        self.spend();
    }

    fn mark(slot: &mut Option<f64>, clock: f64) {
        if slot.is_none() {
            *slot = Some(clock);
        }
    }

    /// Política de gasto voraz y sensata. Devuelve compras hechas.
    fn spend(&mut self) {
        self.last_spend = self.clock;
        let clock = self.clock;
        loop {
            let mut did = false;
            while self.game.jump_level_up() {
                self.day.purchases += 1;
                Self::mark(&mut self.ms.first_level_up, clock);
                did = true;
            }
            if self.game.jump_rebirth() {
                self.day.purchases += 1;
                Self::mark(&mut self.ms.first_jump_rebirth, clock);
                did = true;
            }
            while self.game.buy_layer() {
                self.day.purchases += 1;
                Self::mark(&mut self.ms.first_layer, clock);
                did = true;
            }
            if self.game.onion_rebirth() {
                self.day.purchases += 1;
                Self::mark(&mut self.ms.first_onion_rebirth, clock);
                did = true;
            }
            // Mejora de tienda más barata asequible.
            let lp = self.game.meta().wallet.launch_points;
            let best = UpgradeId::ALL
                .iter()
                .filter_map(|&id| self.game.meta().shop.cost(id, &self.cfg).map(|c| (id, c)))
                .filter(|&(_, c)| c <= lp)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((id, _)) = best
                && self.game.buy_upgrade(id)
            {
                self.day.purchases += 1;
                Self::mark(&mut self.ms.first_upgrade, clock);
                did = true;
            }
            if !did {
                break;
            }
        }
    }

    /// Avanza `ms` de tiempo y procesa eventos y círculos del gimnasio.
    fn pump(&mut self, ms: f64) {
        let lp0 = self.game.meta().wallet.launch_points;
        self.game.tick(ms);
        let dt = ms / 1000.0;
        self.session_elapsed += dt;
        self.clock += dt;
        self.frame += 1;
        let mut reward = 0.0;
        for ev in self.game.drain_events() {
            match ev {
                GameEvent::Impact { points, .. } => self.day.ascent_gained += points,
                GameEvent::StartRewardCredited { launch_points } => reward += launch_points,
                GameEvent::CircleHit { xp, .. } => self.day.xp_circles += xp,
                _ => {}
            }
        }
        self.day.lp_reward += reward;
        self.day.lp_cannon += (self.game.meta().wallet.launch_points - lp0 - reward).max(0.0);
        if self.p.gym_prob > 0.0 && (ms > 50.0 || self.frame.is_multiple_of(6)) {
            self.poll_circles();
        }
    }

    fn poll_circles(&mut self) {
        let circles = self.game.snapshot().jump.circles;
        for c in circles {
            if self.seen.insert(c.id) {
                self.day.circles_seen += 1;
                // Decide una sola vez por círculo.
                if self.rng.chance(self.p.gym_prob) {
                    let due = self.clock + self.rng.range(0.3, 0.9);
                    self.pending.push((c.id, due));
                }
            }
        }
        let clock = self.clock;
        let mut tapped = 0;
        let game = &mut self.game;
        self.pending.retain(|&(id, due)| {
            if due <= clock {
                if game.jump_tap_circle(id) {
                    tapped += 1;
                }
                false
            } else {
                true
            }
        });
        self.day.circles_tapped += tapped;
    }

    fn run_status(&self) -> Option<RunStatus> {
        self.game.run().map(|r| r.status())
    }

    fn finish_run(&mut self, tr: &RunTrack, over: bool) {
        let Some(run) = self.game.run() else { return };
        let (score, h) = (run.score(), run.max_height());
        let dur = self.clock - tr.start_clock;
        self.day.runs += 1;
        self.total_runs += 1;
        self.day.run_scores += score;
        self.day_best_h = self.day_best_h.max(h);
        if over {
            self.durations.push(dur);
            if dur < SHORT_RUN_S {
                self.day.short_runs += 1;
            }
        }
        self.game.end_run();
    }

    fn play_run(&mut self, secs: f64) {
        let mut tr = RunTrack { start_clock: self.clock, blind_streak: 0, best_h_at_streak: 0.0 };
        loop {
            if self.session_elapsed >= secs {
                self.day.abandoned_by_session += 1;
                self.finish_run(&tr, false);
                return;
            }
            let Some(status) = self.run_status() else { return };
            if status == RunStatus::GameOver {
                self.finish_run(&tr, true);
                return;
            }
            let all_stuck = self
                .game
                .run()
                .is_some_and(|r| r.has_stuck() && r.onions().iter().all(|o| o.state == OnionState::Stuck));
            if status != RunStatus::Playing || !all_stuck {
                self.pump(FRAME_MS);
                continue;
            }
            if self.clock - self.last_spend > 20.0 {
                self.spend();
            }
            self.shoot(&mut tr);
            if tr.blind_streak >= BLIND_GIVE_UP {
                self.day.give_ups += 1;
                self.finish_run(&tr, false);
                return;
            }
        }
    }

    fn shoot(&mut self, tr: &mut RunTrack) {
        // Tiempo de reacción.
        let react = self.rng.range(self.p.react.0, self.p.react.1);
        for _ in 0..(react * 60.0) as u32 {
            self.pump(FRAME_MS);
        }
        let target = [Grade::Perfect, Grade::Excellent, Grade::Good, Grade::Poor][self.rng.weighted(&self.p.grades)];
        let Some(run) = self.game.run() else { return };
        if run.status() != RunStatus::Playing || !run.has_stuck() {
            return;
        }
        let height = run.max_height();
        let plan = best_launch(run, &self.cfg, self.par.samples, target);
        let base_deg = match plan {
            Some(pl) => pl.dir.y.atan2(pl.dir.x).to_degrees() as f64,
            None => {
                // A ciegas: hacia arriba, hacia el lado contrario al que está la cebolla.
                self.day.no_plan += 1;
                self.day.blind_shots += 1;
                let x = run.onions().iter().map(|o| o.pos.x).sum::<f32>() / run.onions().len().max(1) as f32;
                if x < self.cfg.world.width / 2.0 { 65.0 } else { 115.0 }
            }
        };
        if plan.is_some() {
            tr.blind_streak = 0;
        } else {
            if tr.blind_streak == 0 {
                tr.best_h_at_streak = height;
            }
            tr.blind_streak += 1;
            if height > tr.best_h_at_streak + 0.5 {
                tr.blind_streak = 1;
                tr.best_h_at_streak = height;
            }
        }
        let deg = base_deg + self.rng.range(-self.p.noise_deg, self.p.noise_deg);
        let (dx, dy) = ((deg.to_radians().cos() * 100.0) as f32, (deg.to_radians().sin() * 100.0) as f32);
        // Esperar a que la barra esté en la categoría objetivo (máx. ~3 ciclos).
        for _ in 0..240 {
            if timing::grade_at(self.game.time(), &self.cfg.timing) == target {
                break;
            }
            self.pump(FRAME_MS);
        }
        let (sx, sy) = (200.0_f32, 600.0_f32);
        self.game.pointer_down(sx, sy);
        // Pantalla: y hacia abajo.
        self.game.pointer_move(sx + dx * 0.5, sy - dy * 0.5);
        self.game.pointer_up(sx + dx, sy - dy);
        self.day.shots += 1;
        self.pump(FRAME_MS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn par() -> Params {
        Params { days: 1, sessions_per_day: 2, session_min: 1.0, seed: 5, samples: 8 }
    }

    #[test]
    fn deterministic_and_gym_only_never_ascends() {
        let cfg = Config::default();
        let ps = profiles();
        let a = simulate(&ps[1], par(), &cfg);
        let b = simulate(&ps[1], par(), &cfg);
        assert_eq!(a.days[0].shots, b.days[0].shots);
        assert_eq!(a.days[0].ascent_gained, b.days[0].ascent_gained);
        assert!(a.total_runs > 0);
        let g = simulate(&ps[3], par(), &cfg);
        assert_eq!(g.total_runs, 0);
        assert_eq!(g.days[0].ascent_gained, 0.0);
        assert!(g.days[0].lp_offline > 0.0, "el guardado/offline real se ejercita");
    }
}
