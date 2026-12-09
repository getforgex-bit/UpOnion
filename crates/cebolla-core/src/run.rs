//! Partida de ascenso (GDD §02-§03): cañón de inicio, lanzamientos, impactos, capas,
//! portales, clones, reservas, cámara y fin de partida. Determinista con semilla.

use crate::config::Config;
use crate::events::GameEvent;
use crate::math::{Vec2, dist_point_segment};
use crate::onion::{Onion, StartFlight, face_normal_toward};
use crate::physics::{FlightParams, step_flight};
use crate::rng::Rng;
use crate::types::{DeathCause, Grade, OnionState, PortalKind, RunStatus};
use crate::view::{AimView, CameraView, MaterialView, PortalView, RunView, WallView};
use crate::world::World;

/// Parámetros con los que empieza una partida (salen del progreso persistente).
#[derive(Debug, Clone)]
pub struct RunSetup {
    pub seed: u64,
    pub max_layers: u32,
    pub reserves: u32,
    pub multiplier: f64,
    pub flight: FlightParams,
    /// Reducción de la probabilidad de perder capa [0, 1).
    pub resistance: f32,
    pub start_height: f32,
}

#[derive(Debug, Clone)]
pub struct Run {
    setup: RunSetup,
    status: RunStatus,
    world: World,
    onions: Vec<Onion>,
    reserves: u32,
    score: f64,
    max_height: f32,
    /// Borde inferior de la cámara (m).
    camera_y: f32,
    /// Relación ancho/alto del canvas.
    aspect: f32,
    /// Pared más alta alcanzada: reaparición de reservas.
    safe_wall: Option<u32>,
    rng: Rng,
    next_id: u32,
    combo: u32,
    band: u32,
    start_rewarded: bool,
}

/// Máximo desplazamiento por subpaso de colisión (evita atravesar paredes).
const MAX_SUBSTEP_DIST: f32 = 0.15;

impl Run {
    pub fn new(setup: RunSetup, cfg: &Config, events: &mut Vec<GameEvent>) -> Self {
        let mut rng = Rng::new(setup.seed);
        let mut world = World::new(rng.next_u64(), cfg);
        let target_h = setup.start_height.max(cfg.world.first_wall_y);
        world.ensure_generated(target_h + 40.0, cfg);
        let mut run = Self {
            reserves: setup.reserves,
            setup,
            status: RunStatus::StartCannon,
            world,
            onions: Vec::new(),
            score: 0.0,
            max_height: 0.0,
            camera_y: 0.0,
            aspect: cfg.camera.default_aspect,
            safe_wall: None,
            rng,
            next_id: 1,
            combo: 0,
            band: 0,
            start_rewarded: false,
        };
        events.push(GameEvent::RunStarted);
        run.fire_start_cannon(cfg, events);
        run
    }

    fn fire_start_cannon(&mut self, cfg: &Config, events: &mut Vec<GameEvent>) {
        let target_h = self.setup.start_height.max(cfg.world.first_wall_y);
        let center_x = cfg.world.width * 0.5;
        let wall = self
            .world
            .highest_wall_below(target_h)
            .or_else(|| self.world.walls().first())
            .cloned()
            .expect("el mundo siempre genera paredes");
        let normal = face_normal_toward(&wall, center_x);
        let to = wall.mid() + normal * (cfg.world.onion_radius + wall.half_thickness);
        let id = self.alloc_id();
        let mut o = Onion::new(id, Vec2::new(center_x, 0.5), self.setup.max_layers, self.setup.max_layers);
        o.state = OnionState::Starting;
        o.start = Some(StartFlight { from: o.pos, to, wall_id: wall.id, normal, t: 0.0 });
        self.onions.push(o);
        events.push(GameEvent::StartCannonFired { target_height: to.y });
    }

    pub fn set_aspect(&mut self, aspect: f32) {
        self.aspect = aspect.clamp(0.2, 3.0);
    }

    /// Alto visible del mundo (m): el ancho del mundo llena el ancho del canvas.
    fn view_height(&self, cfg: &Config) -> f32 {
        cfg.world.width / self.aspect
    }

    pub fn status(&self) -> RunStatus {
        self.status
    }
    pub fn score(&self) -> f64 {
        self.score
    }
    pub fn max_height(&self) -> f32 {
        self.max_height
    }
    pub fn reserves(&self) -> u32 {
        self.reserves
    }
    pub fn onions(&self) -> &[Onion] {
        &self.onions
    }
    pub fn world(&self) -> &World {
        &self.world
    }
    pub fn camera_y(&self) -> f32 {
        self.camera_y
    }

    pub fn has_stuck(&self) -> bool {
        self.status == RunStatus::Playing && self.onions.iter().any(|o| o.state == OnionState::Stuck)
    }

    /// Lanza TODAS las cebollas adheridas en `dir` (unitaria, mundo). Devuelve cuántas salieron.
    /// Si `dir` apunta hacia su propia pared, la atraviesa al despegar (D-18).
    pub fn launch(&mut self, dir: Vec2, grade: Grade, cfg: &Config, events: &mut Vec<GameEvent>) -> u32 {
        if self.status != RunStatus::Playing || dir == Vec2::ZERO {
            return 0;
        }
        let dir = dir.normalized();
        let combo_factor = self.next_combo_factor(grade, cfg);
        let speed = self.setup.flight.launch_speed;
        let mut count = 0;
        for o in self.onions.iter_mut().filter(|o| o.state == OnionState::Stuck) {
            o.vel = dir * speed;
            o.state = OnionState::Flying;
            o.wall_id = None;
            o.grade = grade;
            o.combo_factor = combo_factor;
            o.cleared_origin = false;
            count += 1;
        }
        if count > 0 {
            events.push(GameEvent::Launched { count, grade });
        }
        count
    }

    fn next_combo_factor(&mut self, grade: Grade, cfg: &Config) -> f64 {
        let s = &cfg.score;
        if !s.combo_enabled {
            return 1.0;
        }
        if grade == Grade::Perfect {
            self.combo += 1;
        } else {
            self.combo = 0;
        }
        (1.0 + s.combo_step * self.combo.saturating_sub(1) as f64).min(s.combo_max)
    }

    pub fn step(&mut self, dt: f32, cfg: &Config, events: &mut Vec<GameEvent>) {
        match self.status {
            RunStatus::GameOver => return,
            RunStatus::StartCannon => self.step_start(dt, cfg, events),
            RunStatus::Playing => self.step_playing(dt, cfg, events),
        }
        self.update_camera(dt, cfg);
        self.update_heights(cfg, events);
        let vh = self.view_height(cfg);
        self.world.ensure_generated(self.camera_y + vh * 2.0 + 10.0, cfg);
        self.world.prune_below(self.camera_y - 12.0);
    }

    fn step_start(&mut self, dt: f32, cfg: &Config, events: &mut Vec<GameEvent>) {
        let dur = cfg.physics.start_flight_time.max(0.05);
        let Some(o) = self.onions.first_mut() else { return };
        let Some(mut sf) = o.start else { return };
        sf.t = (sf.t + dt / dur).min(1.0);
        let e = 1.0 - (1.0 - sf.t) * (1.0 - sf.t); // ease-out
        let lateral = sf.from.lerp(sf.to, e);
        o.pos = Vec2::new(lateral.x, sf.from.y + (sf.to.y - sf.from.y) * e);
        o.start = Some(sf);
        if sf.t >= 1.0 {
            o.pos = sf.to;
            o.normal = sf.normal;
            o.vel = Vec2::ZERO;
            o.state = OnionState::Stuck;
            o.wall_id = Some(sf.wall_id);
            o.last_wall = Some(sf.wall_id);
            o.cleared_origin = false;
            o.start = None;
            self.safe_wall = Some(sf.wall_id);
            self.status = RunStatus::Playing;
            if !self.start_rewarded {
                self.start_rewarded = true;
                events.push(GameEvent::StartRewardCredited { launch_points: cfg.cannon.start_reward });
            }
        }
    }

    fn step_playing(&mut self, dt: f32, cfg: &Config, events: &mut Vec<GameEvent>) {
        let radius = cfg.world.onion_radius;
        let flight = self.setup.flight;
        let mut spawned: Vec<Onion> = Vec::new();
        let mut active_total = self.onions.len() as u32;
        let mut dead: Vec<(u32, DeathCause, Vec2)> = Vec::new();

        for i in 0..self.onions.len() {
            if self.onions[i].state != OnionState::Flying {
                continue;
            }
            let speed = self.onions[i].vel.len().max(flight.launch_speed);
            let n = ((speed * dt) / MAX_SUBSTEP_DIST).ceil().max(1.0) as u32;
            let sub = dt / n as f32;
            for _ in 0..n {
                let o = &mut self.onions[i];
                let (p, v) = step_flight(o.pos, o.vel, &flight, sub);
                o.pos = p;
                o.vel = v;

                // Portales
                for portal in self.world.portals() {
                    if o.last_portal == Some(portal.id) || (o.pos - portal.pos).len() > portal.radius + radius * 0.5 {
                        continue;
                    }
                    o.last_portal = Some(portal.id);
                    match portal.kind {
                        PortalKind::Layers => {
                            let gained = portal.amount.min(o.max_layers.saturating_sub(o.layers));
                            o.layers += gained;
                            events.push(GameEvent::LayersPortal {
                                onion_id: o.id,
                                portal_id: portal.id,
                                gained,
                                pos: portal.pos,
                            });
                        }
                        PortalKind::Clone => {
                            let room = cfg.physics.max_active_onions.saturating_sub(active_total);
                            let copies = portal.amount.saturating_sub(1).min(room);
                            if copies == 0 {
                                continue;
                            }
                            let spread = cfg.physics.clone_spread_deg.to_radians();
                            let base_vel = o.vel;
                            let k = copies + 1;
                            let angle = |j: u32| spread * (j as f32 - (k - 1) as f32 / 2.0);
                            o.vel = base_vel.rotated(angle(0));
                            let mut new_ids = Vec::new();
                            for j in 1..k {
                                let mut c = o.clone();
                                c.id = self.next_id;
                                self.next_id += 1;
                                c.vel = base_vel.rotated(angle(j));
                                new_ids.push(c.id);
                                spawned.push(c);
                                active_total += 1;
                            }
                            events.push(GameEvent::Cloned {
                                source_id: o.id,
                                new_ids,
                                portal_id: portal.id,
                                pos: portal.pos,
                            });
                        }
                    }
                }

                // Paredes
                let contact = radius;
                let hit = self.world.walls().iter().find(|w| {
                    (w.mid().y - o.pos.y).abs() < cfg.world.wall_len_max + 1.0
                        && dist_point_segment(o.pos, w.a, w.b) <= contact + w.half_thickness
                        && !(Some(w.id) == o.last_wall && !o.cleared_origin)
                });
                if !o.cleared_origin
                    && let Some(w) = o.last_wall.and_then(|id| self.world.wall(id))
                    && dist_point_segment(o.pos, w.a, w.b) > contact + w.half_thickness + 0.05
                {
                    o.cleared_origin = true;
                }
                if let Some(wall) = hit {
                    let valid = o.last_wall != Some(wall.id);
                    o.stick_to(wall, radius);
                    if valid {
                        let grade = o.grade;
                        let points = cfg.score.base_points
                            * cfg.timing.points_mult[grade.index()]
                            * self.setup.multiplier
                            * o.combo_factor;
                        self.score += points;
                        events.push(GameEvent::Impact { onion_id: o.id, wall_id: wall.id, grade, points, pos: o.pos });
                        let keep = cfg.timing.keep_layer_chance[grade.index()];
                        let p_lose = (1.0 - keep) * (1.0 - self.setup.resistance.clamp(0.0, 0.99));
                        if self.rng.chance(p_lose) {
                            if o.layers > 0 {
                                o.layers -= 1;
                                events.push(GameEvent::LayerLost { onion_id: o.id, layers_left: o.layers, pos: o.pos });
                            } else {
                                dead.push((o.id, DeathCause::NoLayers, o.pos));
                            }
                        }
                        let higher =
                            self.safe_wall.and_then(|id| self.world.wall(id)).is_none_or(|s| wall.top() >= s.top());
                        if higher {
                            self.safe_wall = Some(wall.id);
                        }
                    }
                    break;
                }

                // Fuera del mapa
                let w = cfg.world.width;
                if o.pos.x < -cfg.physics.side_margin || o.pos.x > w + cfg.physics.side_margin {
                    dead.push((o.id, DeathCause::OutOfBounds, o.pos));
                    break;
                }
                if o.pos.y < self.camera_y - cfg.physics.kill_margin {
                    dead.push((o.id, DeathCause::Fell, o.pos));
                    break;
                }
            }
        }

        self.onions.extend(spawned);
        for (id, cause, pos) in dead {
            if let Some(idx) = self.onions.iter().position(|o| o.id == id) {
                self.onions.remove(idx);
                events.push(GameEvent::OnionLost { onion_id: id, cause, pos });
            }
        }

        if self.onions.is_empty() {
            if self.reserves > 0 {
                self.reserves -= 1;
                self.spawn_reserve(cfg, events);
            } else {
                self.status = RunStatus::GameOver;
                events.push(GameEvent::RunEnded { score: self.score, max_height: self.max_height });
            }
        }
    }

    /// Reaparece una reserva en la pared segura más alta visible (GDD §03: "continuar desde la zona alcanzada").
    fn spawn_reserve(&mut self, cfg: &Config, events: &mut Vec<GameEvent>) {
        let radius = cfg.world.onion_radius;
        let vh = self.view_height(cfg);
        let wall = self
            .safe_wall
            .and_then(|id| self.world.wall(id))
            .filter(|w| w.top() >= self.camera_y)
            .or_else(|| {
                self.world
                    .walls()
                    .iter()
                    .filter(|w| w.top() >= self.camera_y + 1.0 && w.bottom() <= self.camera_y + vh * 0.5)
                    .min_by(|a, b| a.bottom().total_cmp(&b.bottom()))
            })
            .or_else(|| self.world.highest_wall_below(self.camera_y + vh))
            .cloned();
        let Some(wall) = wall else {
            self.status = RunStatus::GameOver;
            events.push(GameEvent::RunEnded { score: self.score, max_height: self.max_height });
            return;
        };
        let normal = face_normal_toward(&wall, cfg.world.width * 0.5);
        let id = self.alloc_id();
        let mut o = Onion::new(
            id,
            wall.mid() + normal * (radius + wall.half_thickness),
            self.setup.max_layers,
            self.setup.max_layers,
        );
        o.stick_to(&wall, radius);
        events.push(GameEvent::ReserveUsed { reserves_left: self.reserves, pos: o.pos });
        self.onions.push(o);
    }

    fn update_camera(&mut self, dt: f32, cfg: &Config) {
        let vh = self.view_height(cfg);
        let Some(leader) = self.onions.iter().map(|o| o.pos.y).reduce(f32::max) else { return };
        let mut desired = leader - vh * cfg.camera.leader_screen_frac;
        if let Some(low) = self.onions.iter().filter(|o| o.state == OnionState::Stuck).map(|o| o.pos.y).reduce(f32::min)
        {
            desired = desired.min(low - cfg.camera.bottom_margin);
        }
        if self.status == RunStatus::StartCannon {
            // Seguir el disparo inicial sin retraso.
            self.camera_y = self.camera_y.max(desired);
            return;
        }
        if desired > self.camera_y {
            let k = 1.0 - (-cfg.camera.smoothing * dt).exp();
            self.camera_y += (desired - self.camera_y) * k;
        }
    }

    fn update_heights(&mut self, cfg: &Config, events: &mut Vec<GameEvent>) {
        if let Some(top) = self.onions.iter().map(|o| o.pos.y).reduce(f32::max) {
            self.max_height = self.max_height.max(top);
        }
        let band = World::band_at(self.max_height, cfg);
        if band != self.band {
            self.band = band;
            events.push(GameEvent::MaterialChanged { material: self.world.material_for_band(band), band });
        }
    }

    fn alloc_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn view(&self, aim: Option<AimView>, cfg: &Config) -> RunView {
        let radius = cfg.world.onion_radius;
        let vh = self.view_height(cfg);
        let (lo, hi) = (self.camera_y - 2.0, self.camera_y + vh + 4.0);
        let band_h = cfg.world.material_band_height;
        RunView {
            status: self.status,
            camera: CameraView { x: 0.0, y: self.camera_y, width: cfg.world.width, height: vh },
            onions: self.onions.iter().map(|o| o.view(radius)).collect(),
            walls: self
                .world
                .walls()
                .iter()
                .filter(|w| w.top() >= lo && w.bottom() <= hi)
                .map(|w| WallView {
                    id: w.id,
                    a: w.a,
                    b: w.b,
                    half_thickness: w.half_thickness,
                    material: w.material,
                    style_seed: w.style_seed,
                })
                .collect(),
            portals: self
                .world
                .portals()
                .iter()
                .filter(|p| p.pos.y >= lo && p.pos.y <= hi)
                .map(|p| PortalView { id: p.id, kind: p.kind, amount: p.amount, pos: p.pos, radius: p.radius })
                .collect(),
            active_count: self.onions.len() as u32,
            reserves: self.reserves,
            score: self.score,
            height: self.onions.iter().map(|o| o.pos.y).reduce(f32::max).unwrap_or(0.0),
            max_height: self.max_height,
            material: MaterialView {
                current: self.world.material_for_band(self.band),
                next: self.world.material_for_band(self.band + 1),
                band: self.band,
                progress: ((self.max_height / band_h) - self.band as f32).clamp(0.0, 0.999),
            },
            aim,
            combo: self.combo,
            multiplier: self.setup.multiplier,
            world_width: cfg.world.width,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bot;
    use crate::onion::stick_point;
    use crate::world::Wall;

    fn setup(cfg: &Config, seed: u64) -> RunSetup {
        RunSetup {
            seed,
            max_layers: 3,
            reserves: 0,
            multiplier: 1.0,
            flight: FlightParams::base(cfg),
            resistance: 0.0,
            start_height: cfg.start.base_height,
        }
    }

    fn started(cfg: &Config, s: RunSetup) -> (Run, Vec<GameEvent>) {
        let mut ev = Vec::new();
        let mut run = Run::new(s, cfg, &mut ev);
        bot::settle(&mut run, cfg, &mut ev, 3.0);
        assert_eq!(run.status(), RunStatus::Playing);
        (run, ev)
    }

    /// Una pared distinta de la actual y por encima de la cámara.
    fn other_wall(run: &Run) -> Wall {
        let cur = run.onions[0].last_wall;
        run.world
            .walls()
            .iter()
            .find(|w| Some(w.id) != cur && w.bottom() > run.camera_y + 2.0)
            .cloned()
            .expect("hay otra pared")
    }

    /// Coloca la cebolla `i` volando justo antes de chocar con `w`.
    fn aim_at(run: &mut Run, i: usize, w: &Wall, grade: Grade, cfg: &Config) {
        let (p, n) = stick_point(
            w,
            w.mid() + Vec2::new(cfg.world.width / 2.0 - w.mid().x, 0.0).normalized(),
            cfg.world.onion_radius,
        );
        let o = &mut run.onions[i];
        o.pos = p + n * 0.05;
        o.vel = -n * 4.0;
        o.state = OnionState::Flying;
        o.wall_id = None;
        o.grade = grade;
        o.cleared_origin = true;
    }

    #[test]
    fn start_cannon_sticks_and_rewards_once() {
        let cfg = Config::default();
        let (mut run, mut ev) = started(&cfg, setup(&cfg, 1));
        assert_eq!(run.onions().len(), 1);
        assert_eq!(run.onions()[0].state, OnionState::Stuck);
        assert!(matches!(ev[0], GameEvent::RunStarted));
        assert!(ev.iter().any(|e| matches!(e, GameEvent::StartCannonFired { .. })));
        for _ in 0..120 {
            run.step(cfg.physics.fixed_dt, &cfg, &mut ev);
        }
        let rewards: Vec<_> = ev.iter().filter(|e| matches!(e, GameEvent::StartRewardCredited { .. })).collect();
        assert_eq!(rewards, vec![&GameEvent::StartRewardCredited { launch_points: cfg.cannon.start_reward }]);
    }

    #[test]
    fn start_impulse_skips_low_sections() {
        let cfg = Config::default();
        let mut s = setup(&cfg, 2);
        s.start_height = 120.0;
        let (run, _) = started(&cfg, s);
        let y = run.onions()[0].pos.y;
        assert!(y > 100.0 && y <= 121.0, "y = {y}");
    }

    #[test]
    fn perfect_impact_scores_base_times_three_times_multiplier() {
        let cfg = Config::default();
        let mut s = setup(&cfg, 3);
        s.multiplier = 1.5;
        let (mut run, _) = started(&cfg, s);
        let plan = bot::best_launch(&run, &cfg, 48, Grade::Perfect).expect("hay un tiro que sube");
        let mut ev = Vec::new();
        assert_eq!(run.launch(plan.dir, Grade::Perfect, &cfg, &mut ev), 1);
        bot::settle(&mut run, &cfg, &mut ev, 3.0);
        let pts: Vec<f64> = ev
            .iter()
            .filter_map(|e| if let GameEvent::Impact { points, .. } = e { Some(*points) } else { None })
            .collect();
        assert_eq!(pts.len(), 1);
        assert!((pts[0] - cfg.score.base_points * 3.0 * 1.5).abs() < 1e-9);
        assert!((run.score() - pts[0]).abs() < 1e-9);
    }

    #[test]
    fn returning_to_same_wall_restick_without_points() {
        let cfg = Config::default();
        let (mut run, _) = started(&cfg, setup(&cfg, 4));
        let wall_id = run.onions[0].wall_id.unwrap();
        let n = run.onions[0].normal;
        let o = &mut run.onions[0];
        o.pos += n * 0.2;
        o.vel = -n * 3.0;
        o.state = OnionState::Flying;
        o.cleared_origin = true;
        let mut ev = Vec::new();
        bot::settle(&mut run, &cfg, &mut ev, 1.0);
        assert_eq!(run.onions[0].wall_id, Some(wall_id));
        assert!(!ev.iter().any(|e| matches!(e, GameEvent::Impact { .. })));
        assert_eq!(run.score(), 0.0);
    }

    #[test]
    fn poor_impact_with_no_layers_loses_core_and_ends_run() {
        let cfg = Config::default();
        let (mut run, _) = started(&cfg, setup(&cfg, 5));
        run.onions[0].layers = 0;
        let w = other_wall(&run);
        aim_at(&mut run, 0, &w, Grade::Poor, &cfg);
        let mut ev = Vec::new();
        run.step(cfg.physics.fixed_dt, &cfg, &mut ev);
        assert!(ev.iter().any(|e| matches!(e, GameEvent::Impact { .. })));
        assert!(ev.iter().any(|e| matches!(e, GameEvent::OnionLost { cause: DeathCause::NoLayers, .. })));
        assert_eq!(run.status(), RunStatus::GameOver);
        assert!(matches!(ev.last(), Some(GameEvent::RunEnded { .. })));
    }

    #[test]
    fn poor_impact_with_layers_peels_one() {
        let cfg = Config::default();
        let (mut run, _) = started(&cfg, setup(&cfg, 6));
        let w = other_wall(&run);
        aim_at(&mut run, 0, &w, Grade::Poor, &cfg);
        let mut ev = Vec::new();
        run.step(cfg.physics.fixed_dt, &cfg, &mut ev);
        assert_eq!(run.onions[0].layers, 2);
        assert!(ev.iter().any(|e| matches!(e, GameEvent::LayerLost { layers_left: 2, .. })));
    }

    #[test]
    fn layer_loss_rates_follow_grade_and_resistance() {
        let cfg = Config::default();
        let trials = 2000;
        let rate = |grade: Grade, resistance: f32| {
            let mut lost = 0;
            for seed in 0..trials {
                let mut s = setup(&cfg, 10_000 + seed);
                s.resistance = resistance;
                let (mut run, _) = started(&cfg, s);
                let w = other_wall(&run);
                aim_at(&mut run, 0, &w, grade, &cfg);
                let mut ev = Vec::new();
                run.step(cfg.physics.fixed_dt, &cfg, &mut ev);
                if ev.iter().any(|e| matches!(e, GameEvent::LayerLost { .. })) {
                    lost += 1;
                }
            }
            lost as f32 / trials as f32
        };
        let p_lose = |g: Grade| 1.0 - cfg.timing.keep_layer_chance[g.index()];
        assert_eq!(rate(Grade::Perfect, 0.0), 0.0);
        assert!((rate(Grade::Excellent, 0.0) - p_lose(Grade::Excellent)).abs() < 0.04);
        assert!((rate(Grade::Good, 0.0) - p_lose(Grade::Good)).abs() < 0.04);
        assert!((rate(Grade::Good, 0.5) - p_lose(Grade::Good) * 0.5).abs() < 0.04);
        assert!((rate(Grade::Poor, 0.0) - p_lose(Grade::Poor)).abs() < 0.04);
    }

    #[test]
    fn reserve_respawns_then_game_over() {
        let cfg = Config::default();
        let mut s = setup(&cfg, 7);
        s.reserves = 1;
        let (mut run, _) = started(&cfg, s);
        let kill = |run: &mut Run| {
            let o = &mut run.onions[0];
            o.state = OnionState::Flying;
            o.pos = Vec2::new(5.0, run.camera_y - 5.0);
            o.vel = Vec2::new(0.0, -1.0);
            let mut ev = Vec::new();
            run.step(cfg.physics.fixed_dt, &cfg, &mut ev);
            ev
        };
        let ev = kill(&mut run);
        assert!(ev.iter().any(|e| matches!(e, GameEvent::OnionLost { cause: DeathCause::Fell, .. })));
        assert!(ev.iter().any(|e| matches!(e, GameEvent::ReserveUsed { reserves_left: 0, .. })));
        assert_eq!(run.reserves(), 0);
        assert_eq!(run.onions().len(), 1);
        assert_eq!(run.onions()[0].state, OnionState::Stuck);
        assert_eq!(run.onions()[0].layers, 3);
        assert!(run.onions()[0].pos.y >= run.camera_y);
        let ev = kill(&mut run);
        assert_eq!(run.status(), RunStatus::GameOver);
        assert!(ev.iter().any(|e| matches!(e, GameEvent::RunEnded { .. })));
    }

    #[test]
    fn losing_one_onion_keeps_the_others() {
        let cfg = Config::default();
        let (mut run, _) = started(&cfg, setup(&cfg, 8));
        let mut twin = run.onions[0].clone();
        twin.id = 99;
        twin.state = OnionState::Flying;
        twin.pos = Vec2::new(-3.0, run.camera_y + 5.0);
        twin.vel = Vec2::new(-1.0, 0.0);
        run.onions.push(twin);
        let mut ev = Vec::new();
        run.step(cfg.physics.fixed_dt, &cfg, &mut ev);
        assert!(
            ev.contains(&GameEvent::OnionLost { onion_id: 99, cause: DeathCause::OutOfBounds, pos: run.onions[0].pos })
                || ev.iter().any(|e| matches!(e, GameEvent::OnionLost { onion_id: 99, .. }))
        );
        assert_eq!(run.onions().len(), 1);
        assert_eq!(run.status(), RunStatus::Playing);
    }

    fn run_with_portal(cfg: &Config, kind: PortalKind) -> (Run, crate::world::Portal) {
        for seed in 0..500 {
            let (run, _) = started(cfg, setup(cfg, 20_000 + seed));
            if let Some(p) = run.world.portals().iter().find(|p| p.kind == kind && p.pos.y > run.camera_y + 1.0) {
                let p = p.clone();
                return (run, p);
            }
        }
        panic!("ninguna semilla generó un portal {kind:?}");
    }

    #[test]
    fn clone_portal_doubles_and_does_not_reclone() {
        let cfg = Config::default();
        let (mut run, p) = run_with_portal(&cfg, PortalKind::Clone);
        let o = &mut run.onions[0];
        o.layers = 2;
        o.state = OnionState::Flying;
        o.pos = p.pos;
        o.vel = Vec2::new(0.0, 3.0);
        let mut ev = Vec::new();
        run.step(cfg.physics.fixed_dt, &cfg, &mut ev);
        let cloned: Vec<_> = ev.iter().filter(|e| matches!(e, GameEvent::Cloned { .. })).collect();
        assert_eq!(cloned.len(), 1);
        assert_eq!(run.onions().len(), p.amount as usize);
        assert!(run.onions().iter().all(|o| o.layers == 2 && o.last_portal == Some(p.id)));
        let (v0, v1) = (run.onions[0].vel, run.onions[1].vel);
        assert!(v0.x != v1.x, "los clones divergen");
        for _ in 0..10 {
            run.step(cfg.physics.fixed_dt, &cfg, &mut ev);
        }
        assert_eq!(ev.iter().filter(|e| matches!(e, GameEvent::Cloned { .. })).count(), 1);
    }

    #[test]
    fn clone_cap_is_respected() {
        let mut cfg = Config::default();
        cfg.physics.max_active_onions = 1;
        let (mut run, p) = run_with_portal(&cfg, PortalKind::Clone);
        let o = &mut run.onions[0];
        o.state = OnionState::Flying;
        o.pos = p.pos;
        o.vel = Vec2::new(0.0, 3.0);
        let mut ev = Vec::new();
        run.step(cfg.physics.fixed_dt, &cfg, &mut ev);
        assert_eq!(run.onions().len(), 1);
        assert!(!ev.iter().any(|e| matches!(e, GameEvent::Cloned { .. })));
    }

    #[test]
    fn layers_portal_restores_up_to_max() {
        let cfg = Config::default();
        let (mut run, p) = run_with_portal(&cfg, PortalKind::Layers);
        let o = &mut run.onions[0];
        o.layers = 1;
        o.state = OnionState::Flying;
        o.pos = p.pos;
        o.vel = Vec2::new(0.0, 3.0);
        let mut ev = Vec::new();
        run.step(cfg.physics.fixed_dt, &cfg, &mut ev);
        assert_eq!(run.onions[0].layers, 1 + p.amount.min(2));
        assert!(ev.iter().any(|e| matches!(e, GameEvent::LayersPortal { .. })));
    }

    #[test]
    fn launching_into_own_wall_passes_through_it() {
        let cfg = Config::default();
        let (mut run, _) = started(&cfg, setup(&cfg, 9));
        let n = run.onions[0].normal;
        let wall = run.world.wall(run.onions[0].wall_id.unwrap()).unwrap().clone();
        let mut ev = Vec::new();
        assert_eq!(run.launch(-n, Grade::Good, &cfg, &mut ev), 1);
        for _ in 0..6 {
            run.step(cfg.physics.fixed_dt, &cfg, &mut ev);
        }
        let o = &run.onions[0];
        let (c, _) = crate::math::closest_point_on_segment(o.pos, wall.a, wall.b);
        assert!((o.pos - c).dot(n) < 0.0, "debe quedar al otro lado de su pared");
        assert_ne!(o.wall_id, Some(wall.id));
    }

    #[test]
    fn launch_requires_playing_and_stuck_onions() {
        let cfg = Config::default();
        let mut ev = Vec::new();
        let mut run = Run::new(setup(&cfg, 10), &cfg, &mut ev);
        assert_eq!(run.launch(Vec2::new(0.0, 1.0), Grade::Good, &cfg, &mut ev), 0);
        bot::settle(&mut run, &cfg, &mut ev, 3.0);
        assert_eq!(run.launch(Vec2::new(0.0, 1.0), Grade::Good, &cfg, &mut ev), 1);
        assert_eq!(run.launch(Vec2::new(0.0, 1.0), Grade::Good, &cfg, &mut ev), 0, "en vuelo no se relanza");
    }

    /// Integración: el bot sube con lanzamientos perfectos; la cámara nunca baja y no oculta cebollas adheridas.
    #[test]
    fn bot_climbs_and_camera_is_monotonic() {
        let cfg = Config::default();
        let (mut run, _) = started(&cfg, setup(&cfg, 11));
        let mut ev = Vec::new();
        let mut last_cam = run.camera_y();
        for i in 0..18 {
            let plan = bot::best_launch(&run, &cfg, 30, Grade::Perfect)
                .unwrap_or_else(|| panic!("sin tiro alcanzable en el lanzamiento {i} a {} m", run.max_height()));
            run.launch(plan.dir, Grade::Perfect, &cfg, &mut ev);
            let dt = cfg.physics.fixed_dt;
            for _ in 0..240 {
                run.step(dt, &cfg, &mut ev);
                assert!(run.camera_y() >= last_cam - 1e-4, "la cámara bajó");
                last_cam = run.camera_y();
            }
            assert_eq!(run.status(), RunStatus::Playing);
            for o in run.onions().iter().filter(|o| o.state == OnionState::Stuck) {
                assert!(o.pos.y >= run.camera_y() - 0.5, "cebolla adherida fuera de cámara");
            }
        }
        assert!(run.max_height() > 20.0, "solo subió {} m", run.max_height());
        // Con clones (portales ×2) hay más impactos que lanzamientos.
        assert!(ev.iter().filter(|e| matches!(e, GameEvent::Impact { .. })).count() >= 18);
    }

    #[test]
    fn same_seed_same_inputs_same_events() {
        let cfg = Config::default();
        let play = || {
            let (mut run, mut ev) = started(&cfg, setup(&cfg, 12));
            for k in 0u32..6 {
                let dir = Vec2::new(if k.is_multiple_of(2) { 0.6 } else { -0.6 }, 0.8);
                run.launch(dir, Grade::Good, &cfg, &mut ev);
                bot::settle(&mut run, &cfg, &mut ev, 3.0);
                if run.status() == RunStatus::GameOver {
                    break;
                }
            }
            ev
        };
        assert_eq!(play(), play());
    }
}
