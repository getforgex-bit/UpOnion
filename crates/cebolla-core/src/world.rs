//! Mundo procedural infinito: paredes con huecos reales, portales y material por altura.
//! API PÚBLICA ESTABLE (la usan run.rs y game.rs).
//!
//! Generador procedural: cada pared se elige entre candidatos aleatorios y solo se acepta si
//! (1) respeta límites y holguras, (2) existe un ángulo de lanzamiento (muestreo de 1°) desde la
//! pared anterior que la alcanza sin chocar antes con otra pared, con el `reach_safety` de la
//! capacidad base (D-14) y (3) no invalida las trayectorias testigo de los tramos previos.
//! Si tras N intentos nada vale, se recorre una rejilla determinista de respaldo.
//! La generación depende solo de la semilla y del índice de pared, nunca del troceo de
//! `ensure_generated` ni de `prune_below`.

use std::collections::VecDeque;

use crate::config::Config;
use crate::math::{Vec2, dist_point_segment};
use crate::physics::{self, FlightParams};
use crate::rng::Rng;
use crate::types::{MaterialId, PortalKind};

/// Paredes recientes que se conservan (privadas) para validar la generación.
const RECENT_WALLS: usize = 12;
/// Trayectorias testigo conservadas (tramos previos que una pared nueva no debe bloquear).
const RECENT_WITNESS: usize = 6;
const RECENT_PORTALS: usize = 4;
/// Intentos aleatorios antes de recurrir a la rejilla de respaldo.
const RANDOM_ATTEMPTS: u32 = 24;
/// Tiempo máximo (s) de una trayectoria de prueba.
const MAX_FLIGHT_T: f32 = 5.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Wall {
    pub id: u32,
    pub a: Vec2,
    pub b: Vec2,
    pub half_thickness: f32,
    pub material: MaterialId,
    pub style_seed: u32,
}

impl Wall {
    pub fn top(&self) -> f32 {
        self.a.y.max(self.b.y)
    }
    pub fn bottom(&self) -> f32 {
        self.a.y.min(self.b.y)
    }
    pub fn mid(&self) -> Vec2 {
        self.a.lerp(self.b, 0.5)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Portal {
    pub id: u32,
    pub kind: PortalKind,
    /// Capas que recupera (Layers) o factor (Clone).
    pub amount: u32,
    pub pos: Vec2,
    pub radius: f32,
}

#[derive(Debug, Clone)]
pub struct World {
    seed: u64,
    rng: Rng,
    walls: Vec<Wall>,
    portals: Vec<Portal>,
    next_id: u32,
    generated_to: f32,
    index: u32,
    recent: VecDeque<Wall>,
    witnesses: VecDeque<Vec<Vec2>>,
    recent_portals: VecDeque<Portal>,
}

impl World {
    pub fn new(seed: u64, cfg: &Config) -> Self {
        let mut w = Self {
            seed,
            rng: Rng::new(seed),
            walls: Vec::new(),
            portals: Vec::new(),
            next_id: 1,
            generated_to: f32::NEG_INFINITY,
            index: 0,
            recent: VecDeque::new(),
            witnesses: VecDeque::new(),
            recent_portals: VecDeque::new(),
        };
        w.ensure_generated(cfg.world.first_wall_y + 30.0, cfg);
        w
    }

    /// Genera paredes/portales al menos hasta `up_to_y`.
    pub fn ensure_generated(&mut self, up_to_y: f32, cfg: &Config) {
        while self.generated_to < up_to_y {
            self.generate_next(cfg);
        }
    }

    /// Descarta lo que quedó muy por debajo (ahorro de memoria en ascensos largos).
    /// No afecta a la generación futura (usa su propio estado privado).
    pub fn prune_below(&mut self, y: f32) {
        self.walls.retain(|w| w.top() >= y);
        self.portals.retain(|p| p.pos.y >= y);
    }

    pub fn walls(&self) -> &[Wall] {
        &self.walls
    }
    pub fn portals(&self) -> &[Portal] {
        &self.portals
    }
    pub fn wall(&self, id: u32) -> Option<&Wall> {
        self.walls.iter().find(|w| w.id == id)
    }

    /// Pared más alta cuya base está por debajo de `y` (cañón de inicio, reaparición de reservas).
    pub fn highest_wall_below(&self, y: f32) -> Option<&Wall> {
        self.walls.iter().filter(|w| w.bottom() <= y).max_by(|a, b| a.top().total_cmp(&b.top()))
    }

    pub fn band_at(y: f32, cfg: &Config) -> u32 {
        (y.max(0.0) / cfg.world.material_band_height) as u32
    }

    /// Orden fijo para las 13 primeras bandas; después, mezcla determinista por semilla.
    pub fn material_for_band(&self, band: u32) -> MaterialId {
        let order = MaterialId::ORDER;
        if (band as usize) < order.len() {
            return order[band as usize];
        }
        let mut r = Rng::new(self.seed ^ (band as u64).wrapping_mul(0x9E37_79B9));
        order[r.below(order.len() as u32) as usize]
    }

    fn alloc_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn generate_next(&mut self, cfg: &Config) {
        let wc = &cfg.world;
        let prev = self.recent.back().cloned();
        let (a, b, witness) = match prev {
            None => {
                let (a, b) = self.first_candidate(cfg);
                (a, b, Vec::new())
            }
            Some(prev) => self.place_next(&prev, cfg),
        };
        let id = self.alloc_id();
        let style_seed = self.rng.next_u32();
        let mid = a.lerp(b, 0.5);
        let material = self.material_for_band(Self::band_at(mid.y, cfg));
        let wall = Wall { id, a, b, half_thickness: wc.wall_half_thickness, material, style_seed };
        self.generated_to = wall.top();
        self.walls.push(wall.clone());
        self.recent.push_back(wall);
        if self.recent.len() > RECENT_WALLS {
            self.recent.pop_front();
        }
        // Tiradas fijas por pared para que el flujo de RNG no dependa del éxito de colocación.
        let roll = self.rng.next_f32();
        let frac = self.rng.next_f32();
        if !witness.is_empty() {
            self.maybe_place_portal(roll, frac, &witness, cfg);
            self.witnesses.push_back(witness);
            if self.witnesses.len() > RECENT_WITNESS {
                self.witnesses.pop_front();
            }
        }
        self.index += 1;
    }

    fn make_wall(rng: &mut Rng, cfg: &Config, cx: Option<f32>, cy: f32) -> (Vec2, Vec2) {
        let wc = &cfg.world;
        let len = rng.range_f32(wc.wall_len_min, wc.wall_len_max);
        let tilt = rng.range_f32(-wc.wall_tilt_max_deg, wc.wall_tilt_max_deg).to_radians();
        let half = Vec2::new(tilt.sin(), tilt.cos()) * (len * 0.5);
        let lo = wc.edge_margin + half.x.abs();
        let hi = wc.width - wc.edge_margin - half.x.abs();
        let x = match cx {
            Some(x) => x,
            None => rng.range_f32(lo, hi),
        };
        let c = Vec2::new(x.clamp(lo, hi), cy);
        (c - half, c + half)
    }

    fn first_candidate(&mut self, cfg: &Config) -> (Vec2, Vec2) {
        let cy = cfg.world.first_wall_y + self.rng.range_f32(-0.2, 0.2);
        Self::make_wall(&mut self.rng, cfg, None, cy)
    }

    /// Busca la siguiente pared alcanzable. Devuelve (a, b, trayectoria testigo).
    fn place_next(&mut self, prev: &Wall, cfg: &Config) -> (Vec2, Vec2, Vec<Vec2>) {
        let wc = &cfg.world;
        let params = FlightParams::base(cfg).scaled_speed(wc.reach_safety);
        let recent = std::mem::take(&mut self.recent);
        let pm = prev.mid();
        let mut buf = Vec::new();
        let mut found: Option<(Vec2, Vec2)> = None;

        for _ in 0..RANDOM_ATTEMPTS {
            let dy = self.rng.range_f32(wc.step_y_min, wc.step_y_max);
            let mode = self.rng.below(10);
            let cx = match mode {
                0..=3 => Some(pm.x + self.rng.range_f32(-1.5, 1.5)),
                4..=6 => None,
                _ => Some(wc.width - pm.x + self.rng.range_f32(-1.0, 1.0)),
            };
            let (a, b) = Self::make_wall(&mut self.rng, cfg, cx, pm.y + dy);
            if self.candidate_ok(&recent, prev, a, b, &params, cfg, &mut buf) {
                found = Some((a, b));
                break;
            }
        }
        if found.is_none() {
            'grid: for dy in [wc.step_y_min, 0.5 * (wc.step_y_min + wc.step_y_max)] {
                for tilt_deg in [wc.wall_tilt_max_deg, -wc.wall_tilt_max_deg, 0.0] {
                    for len in [wc.wall_len_max, wc.wall_len_min] {
                        for k in 0..=10 {
                            let tilt = tilt_deg.to_radians();
                            let half = Vec2::new(tilt.sin(), tilt.cos()) * (len * 0.5);
                            let lo = wc.edge_margin + half.x.abs();
                            let hi = wc.width - wc.edge_margin - half.x.abs();
                            let x = lo + (hi - lo) * (k as f32 / 10.0);
                            let c = Vec2::new(x, pm.y + dy);
                            let (a, b) = (c - half, c + half);
                            if self.candidate_ok(&recent, prev, a, b, &params, cfg, &mut buf) {
                                found = Some((a, b));
                                break 'grid;
                            }
                        }
                    }
                }
            }
        }
        self.recent = recent;
        match found {
            Some((a, b)) => (a, b, buf),
            None => {
                // Último recurso (no observado en la práctica): pared vertical sobre la anterior.
                let half = Vec2::new(0.0, wc.wall_len_min * 0.5);
                let x = pm.x.clamp(wc.edge_margin, wc.width - wc.edge_margin);
                let c = Vec2::new(x, pm.y + wc.step_y_min);
                (c - half, c + half, Vec::new())
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn candidate_ok(
        &self,
        recent: &VecDeque<Wall>,
        prev: &Wall,
        a: Vec2,
        b: Vec2,
        params: &FlightParams,
        cfg: &Config,
        buf: &mut Vec<Vec2>,
    ) -> bool {
        let wc = &cfg.world;
        let ht = wc.wall_half_thickness;
        let min_gap = 2.0 * wc.onion_radius + 2.0 * ht;
        if recent.iter().any(|w| seg_seg_dist(a, b, w.a, w.b) < min_gap) {
            return false;
        }
        let clear = wc.portal_radius + wc.onion_radius + ht;
        if self.recent_portals.iter().any(|p| dist_point_segment(p.pos, a, b) < clear) {
            return false;
        }
        let reach = wc.onion_radius + ht;
        if self.witnesses.iter().any(|wit| wit.iter().any(|&p| dist_point_segment(p, a, b) <= reach + 0.02)) {
            return false;
        }
        let cand = Wall { id: 0, a, b, half_thickness: ht, material: MaterialId::ORDER[0], style_seed: 0 };
        let start_y = prev.mid().y;
        let mut obstacles: Vec<&Wall> =
            recent.iter().filter(|w| w.id != prev.id && w.top() >= start_y - 12.0).collect();
        obstacles.push(&cand);
        find_launch(cfg, params, prev, obstacles.len() - 1, &obstacles, buf)
    }

    fn maybe_place_portal(&mut self, roll: f32, frac: f32, witness: &[Vec2], cfg: &Config) {
        let wc = &cfg.world;
        let (kind, amount) = if roll < wc.portal_layers_chance {
            (PortalKind::Layers, wc.layers_portal_amount)
        } else if roll < wc.portal_layers_chance + wc.portal_clone_chance {
            (PortalKind::Clone, wc.clone_portal_factor)
        } else {
            return;
        };
        let clear = wc.portal_radius + wc.onion_radius + wc.wall_half_thickness;
        let n = witness.len();
        let base = ((0.3 + 0.4 * frac) * n as f32) as i32;
        for off in [0i32, 2, -2, 4, -4, 7, -7, 10, -10, 14, -14] {
            let idx = base + off;
            if idx < 0 || idx as usize >= n {
                continue;
            }
            let pos = witness[idx as usize];
            if pos.x < wc.portal_radius || pos.x > wc.width - wc.portal_radius {
                continue;
            }
            if self.recent.iter().any(|w| dist_point_segment(pos, w.a, w.b) < clear) {
                continue;
            }
            if self.recent_portals.iter().any(|p| (p.pos - pos).len() < 2.0 * wc.portal_radius + 0.2) {
                continue;
            }
            let id = self.alloc_id();
            let portal = Portal { id, kind, amount, pos, radius: wc.portal_radius };
            self.portals.push(portal.clone());
            self.recent_portals.push_back(portal);
            if self.recent_portals.len() > RECENT_PORTALS {
                self.recent_portals.pop_front();
            }
            return;
        }
    }
}

/// Punto de partida de una cebolla adherida en el punto medio de `from`, en la cara que mira a `toward`.
pub fn attach_point(from: &Wall, toward: Vec2, cfg: &Config) -> Vec2 {
    let mid = from.mid();
    let mut n = (from.b - from.a).perp().normalized();
    if n.dot(toward - mid) < 0.0 {
        n = -n;
    }
    mid + n * (cfg.world.onion_radius + from.half_thickness)
}

/// Busca un ángulo entero (grados) de lanzamiento desde `from` que alcance `obstacles[target]`
/// sin chocar antes con otra pared de `obstacles`. Deja la trayectoria en `buf` si lo encuentra.
fn find_launch(
    cfg: &Config,
    params: &FlightParams,
    from: &Wall,
    target: usize,
    obstacles: &[&Wall],
    buf: &mut Vec<Vec2>,
) -> bool {
    let wc = &cfg.world;
    let tw = obstacles[target];
    let start = attach_point(from, tw.mid(), cfg);
    let reach = wc.onion_radius + wc.wall_half_thickness;
    // Si el punto de partida ya toca otra pared, descartamos.
    if obstacles.iter().any(|w| dist_point_segment(start, w.a, w.b) <= reach) {
        return false;
    }
    // Descartes rápidos: ni el apogeo ni el alcance máximo (sin arrastre) llegan a la pared.
    let apex = params.launch_speed * params.launch_speed / (2.0 * params.gravity);
    if tw.bottom() - start.y > apex + reach {
        return false;
    }
    if dist_point_segment(start, tw.a, tw.b) - reach
        > 2.0 * apex + 1.0 + params.launch_speed * params.launch_speed / params.gravity
    {
        return false;
    }
    let aim = tw.mid() - start;
    let aim_deg = aim.y.atan2(aim.x).to_degrees().round() as i32;
    let dt = cfg.physics.fixed_dt;
    let side = cfg.physics.side_margin;
    let min_y = start.y - 10.0;
    // Bajo la base de la pared objetivo, y cayendo, ya no se puede alcanzar: se aborta.
    let give_up_y = tw.bottom() - reach;
    let near: Vec<(usize, &Wall)> = obstacles
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, w)| w.bottom() <= start.y + apex + reach && w.top() >= start.y.min(give_up_y) - reach)
        .collect();
    for k in 0..=100i32 {
        for sign in [1, -1] {
            if k == 0 && sign == -1 {
                continue;
            }
            let deg = aim_deg + sign * k;
            let rad = (deg as f32).to_radians();
            let dir = Vec2::new(rad.cos(), rad.sin());
            buf.clear();
            let mut result = false;
            physics::trace(start, dir, params, dt, MAX_FLIGHT_T, |p, v| {
                buf.push(p);
                if p.x < -side || p.x > wc.width + side || p.y < min_y || (v.y < 0.0 && p.y < give_up_y) {
                    return false;
                }
                for &(i, w) in &near {
                    if dist_point_segment(p, w.a, w.b) <= reach {
                        result = i == target;
                        return false;
                    }
                }
                true
            });
            if result {
                return true;
            }
        }
    }
    false
}

fn ccw(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    (b - a).x * (c - a).y - (b - a).y * (c - a).x
}

/// Distancia mínima entre dos segmentos (0 si se cruzan).
pub fn seg_seg_dist(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> f32 {
    let d1 = ccw(a, b, c);
    let d2 = ccw(a, b, d);
    let d3 = ccw(c, d, a);
    let d4 = ccw(c, d, b);
    if d1 * d2 < 0.0 && d3 * d4 < 0.0 {
        return 0.0;
    }
    dist_point_segment(a, c, d)
        .min(dist_point_segment(b, c, d))
        .min(dist_point_segment(c, a, b))
        .min(dist_point_segment(d, a, b))
}
