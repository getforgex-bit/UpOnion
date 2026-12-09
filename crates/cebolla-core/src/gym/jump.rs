//! Máquina de saltos: XP automática, círculos que se encogen, niveles con "Mejorar",
//! multiplicador M = base^N y renacimiento propio (GDD §05).
use crate::config::Config;
use crate::events::GameEvent;
use crate::rng::Rng;
use crate::types::CircleKind;
use crate::view::{CircleView, JumpView};
use serde::{Deserialize, Serialize};

/// Círculo vivo (no se persiste).
#[derive(Debug, Clone, PartialEq)]
struct Circle {
    id: u32,
    x: f32,
    y: f32,
    age: f32,
    kind: CircleKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct JumpMachine {
    pub level: u32,
    pub xp: f64,
    pub rebirths: u32,
    /// Exponente N entrenado (persiste entre renacimientos de esta rama).
    pub exponent: u32,
    jump_timer: f32,
    circle_timer: f32,
    next_circle_id: u32,
    /// Último `levels_ready` observado (para emitir `JumpReady` solo en el flanco).
    ready_prev: u32,
    rng: Rng,
    #[serde(skip)]
    circles: Vec<Circle>,
}

impl PartialEq for JumpMachine {
    fn eq(&self, o: &Self) -> bool {
        self.level == o.level
            && self.xp == o.xp
            && self.rebirths == o.rebirths
            && self.exponent == o.exponent
            && self.jump_timer == o.jump_timer
            && self.circle_timer == o.circle_timer
            && self.next_circle_id == o.next_circle_id
            && self.ready_prev == o.ready_prev
            && serde_json::to_string(&self.rng).ok() == serde_json::to_string(&o.rng).ok()
    }
}

impl Default for JumpMachine {
    fn default() -> Self {
        Self::new(&Config::default(), 0)
    }
}

impl JumpMachine {
    pub fn new(cfg: &Config, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let circle_timer = rng.range_f32(cfg.jump.circle_spawn_min_s, cfg.jump.circle_spawn_max_s);
        Self {
            level: 0,
            xp: 0.0,
            rebirths: 0,
            exponent: 0,
            jump_timer: 0.0,
            circle_timer,
            next_circle_id: 1,
            ready_prev: 0,
            rng,
            circles: Vec::new(),
        }
    }

    /// XP por salto: `base * rebirth_xp_factor^renacimientos`.
    pub fn xp_per_jump(&self, cfg: &Config) -> f64 {
        cfg.jump.base_xp_per_jump * cfg.jump.rebirth_xp_factor.powf(self.rebirths as f64)
    }

    pub fn level_cap(&self, cfg: &Config) -> u32 {
        cfg.jump.level_cap_base + cfg.jump.level_cap_step * self.rebirths
    }

    /// XP necesaria para pasar del nivel `level` al siguiente.
    pub fn xp_cost(level: u32, cfg: &Config) -> f64 {
        cfg.jump.xp_level_base * (level as f64 + 1.0).powf(cfg.jump.xp_level_exp)
    }

    pub fn xp_to_next(&self, cfg: &Config) -> f64 {
        Self::xp_cost(self.level, cfg)
    }

    /// Niveles consecutivos confirmables con la XP actual sin superar el tope.
    pub fn levels_ready(&self, cfg: &Config) -> u32 {
        let cap = self.level_cap(cfg);
        let mut rem = self.xp;
        let mut l = self.level;
        let mut n = 0;
        while l < cap {
            let c = Self::xp_cost(l, cfg);
            if rem < c {
                break;
            }
            rem -= c;
            l += 1;
            n += 1;
        }
        n
    }

    pub fn can_rebirth(&self, cfg: &Config) -> bool {
        self.level >= self.level_cap(cfg)
    }

    /// En el límite de nivel la XP se topa en `xp_to_next`.
    fn clamp_xp(&mut self, cfg: &Config) {
        if self.level >= self.level_cap(cfg) {
            self.xp = self.xp.min(self.xp_to_next(cfg));
        }
    }

    fn add_xp(&mut self, amount: f64, cfg: &Config) -> f64 {
        let before = self.xp;
        self.xp += amount;
        self.clamp_xp(cfg);
        self.xp - before
    }

    fn check_ready(&mut self, cfg: &Config, events: &mut Vec<GameEvent>) {
        let ready = self.levels_ready(cfg);
        if self.ready_prev == 0 && ready >= 1 {
            events.push(GameEvent::JumpReady { levels_ready: ready });
        }
        self.ready_prev = ready;
    }

    pub fn tick(&mut self, dt: f32, cfg: &Config, events: &mut Vec<GameEvent>) {
        if dt > 0.0 {
            // Saltos automáticos.
            self.jump_timer += dt;
            let interval = cfg.jump.interval_s.max(1e-3);
            let n = (self.jump_timer / interval).floor();
            if n >= 1.0 {
                self.jump_timer -= n * interval;
                let xp = self.xp_per_jump(cfg) * n as f64;
                self.add_xp(xp, cfg);
            }
            // Círculos: envejecen y caducan (ignorarlos no penaliza).
            let life = cfg.jump.circle_life_s;
            for c in &mut self.circles {
                c.age += dt;
            }
            self.circles.retain(|c| c.age < life);
            // Aparición.
            self.circle_timer -= dt;
            if self.circle_timer <= 0.0 {
                if (self.circles.len() as u32) < cfg.jump.max_circles {
                    self.spawn_circle(cfg);
                }
                self.circle_timer = self.rng.range_f32(cfg.jump.circle_spawn_min_s, cfg.jump.circle_spawn_max_s);
            }
        }
        self.check_ready(cfg, events);
    }

    fn spawn_circle(&mut self, cfg: &Config) {
        let x = self.rng.range_f32(0.1, 0.9);
        let y = self.rng.range_f32(0.1, 0.9);
        let kind = if self.rng.chance(cfg.jump.golden_chance) { CircleKind::Golden } else { CircleKind::Normal };
        let id = self.next_circle_id;
        self.next_circle_id = self.next_circle_id.wrapping_add(1);
        self.circles.push(Circle { id, x, y, age: 0.0, kind });
    }

    pub fn tap_circle(&mut self, id: u32, cfg: &Config, events: &mut Vec<GameEvent>) -> bool {
        let Some(pos) = self.circles.iter().position(|c| c.id == id) else {
            return false;
        };
        let c = self.circles.remove(pos);
        let golden = c.kind == CircleKind::Golden;
        let mult = if golden { cfg.jump.golden_xp_mult } else { cfg.jump.circle_xp_mult };
        let xp = self.xp_per_jump(cfg) * mult;
        self.add_xp(xp, cfg);
        events.push(GameEvent::CircleHit { circle_id: id, xp, golden });
        self.check_ready(cfg, events);
        true
    }

    /// "Mejorar": confirma un nivel consumiendo su XP.
    pub fn level_up(&mut self, cfg: &Config, events: &mut Vec<GameEvent>) -> bool {
        if self.level >= self.level_cap(cfg) || self.xp < self.xp_to_next(cfg) {
            return false;
        }
        self.xp -= self.xp_to_next(cfg);
        self.level += 1;
        self.exponent += 1;
        self.clamp_xp(cfg);
        events.push(GameEvent::JumpLevelUp {
            level: self.level,
            exponent: self.exponent,
            multiplier: self.multiplier(cfg),
        });
        // Tras confirmar no se vuelve a emitir JumpReady aunque queden niveles.
        self.ready_prev = self.levels_ready(cfg);
        true
    }

    /// Renacimiento de saltos: solo en el tope. El exponente se conserva (D-08).
    pub fn rebirth(&mut self, cfg: &Config, events: &mut Vec<GameEvent>) -> bool {
        if !self.can_rebirth(cfg) {
            return false;
        }
        self.level = 0;
        self.xp = 0.0;
        self.rebirths += 1;
        self.ready_prev = 0;
        events.push(GameEvent::JumpRebirth {
            rebirths: self.rebirths,
            level_cap: self.level_cap(cfg),
            xp_per_jump: self.xp_per_jump(cfg),
        });
        true
    }

    pub fn multiplier(&self, cfg: &Config) -> f64 {
        cfg.jump.multiplier_base.powf(self.exponent as f64).min(1e300)
    }

    /// XP ganada en `seconds` de producción offline (sin círculos). Devuelve la XP acreditada.
    pub fn add_offline(&mut self, seconds: f64, cfg: &Config) -> f64 {
        if seconds.is_nan() || seconds <= 0.0 {
            return 0.0;
        }
        let jumps = (seconds / cfg.jump.interval_s.max(1e-3) as f64).floor();
        let xp = jumps * self.xp_per_jump(cfg);
        self.add_xp(xp, cfg)
    }

    pub fn view(&self, cfg: &Config) -> JumpView {
        let ready = self.levels_ready(cfg);
        let life = cfg.jump.circle_life_s.max(1e-3);
        JumpView {
            level: self.level,
            level_cap: self.level_cap(cfg),
            xp: self.xp,
            xp_to_next: self.xp_to_next(cfg),
            levels_ready: ready,
            can_level_up: ready >= 1,
            can_rebirth: self.can_rebirth(cfg),
            rebirths: self.rebirths,
            exponent: self.exponent,
            multiplier: self.multiplier(cfg),
            xp_per_jump: self.xp_per_jump(cfg),
            jump_phase: (self.jump_timer / cfg.jump.interval_s.max(1e-3)).clamp(0.0, 0.999_999),
            circles: self
                .circles
                .iter()
                .map(|c| CircleView {
                    id: c.id,
                    x: c.x,
                    y: c.y,
                    scale: (1.0 - c.age / life).clamp(0.0, 1.0),
                    kind: c.kind,
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Config {
        Config::default()
    }

    #[test]
    fn multiplier_matches_gdd() {
        let c = cfg();
        let mut j = JumpMachine::new(&c, 1);
        for (n, expected) in [(1u32, 1.01), (15, 1.16), (152, 4.54), (500, 144.77)] {
            j.exponent = n;
            assert!((j.multiplier(&c) - expected).abs() < 0.01, "N={n}: {}", j.multiplier(&c));
        }
        j.exponent = 0;
        assert_eq!(j.multiplier(&c), 1.0);
        j.exponent = 100_000;
        assert!(j.multiplier(&c).is_finite());
    }

    #[test]
    fn auto_xp_and_phase() {
        let c = cfg();
        let mut j = JumpMachine::new(&c, 1);
        let mut ev = Vec::new();
        j.tick(0.5, &c, &mut ev);
        assert_eq!(j.xp, 0.0);
        assert!((j.view(&c).jump_phase - 0.5).abs() < 1e-5);
        j.tick(0.5, &c, &mut ev);
        assert!((j.xp - c.jump.base_xp_per_jump).abs() < 1e-9);
        j.tick(3.0, &c, &mut ev);
        assert!((j.xp - 4.0 * c.jump.base_xp_per_jump).abs() < 1e-9);
    }

    #[test]
    fn levels_ready_keeps_excess_and_level_up() {
        let c = cfg();
        let mut j = JumpMachine::new(&c, 1);
        let c0 = JumpMachine::xp_cost(0, &c);
        let c1 = JumpMachine::xp_cost(1, &c);
        j.xp = c0 + c1 + 1.5;
        assert_eq!(j.levels_ready(&c), 2);
        let mut ev = Vec::new();
        assert!(j.level_up(&c, &mut ev));
        assert_eq!((j.level, j.exponent), (1, 1));
        assert!((j.xp - (c1 + 1.5)).abs() < 1e-9);
        assert_eq!(j.levels_ready(&c), 1);
        assert!(j.level_up(&c, &mut ev));
        assert!((j.xp - 1.5).abs() < 1e-9);
        assert!(!j.level_up(&c, &mut ev));
        assert!(matches!(ev.last(), Some(GameEvent::JumpLevelUp { level: 2, exponent: 2, .. })));
    }

    #[test]
    fn jump_ready_only_on_rising_edge() {
        let c = cfg();
        let mut j = JumpMachine::new(&c, 1);
        let mut ev = Vec::new();
        j.xp = JumpMachine::xp_cost(0, &c) - 1.0;
        j.tick(0.01, &c, &mut ev);
        assert!(ev.is_empty());
        j.xp += 1.0;
        j.tick(0.01, &c, &mut ev);
        assert_eq!(ev, vec![GameEvent::JumpReady { levels_ready: 1 }]);
        ev.clear();
        j.xp += 1.0; // sigue listo: sin evento
        j.tick(0.01, &c, &mut ev);
        assert!(!ev.iter().any(|e| matches!(e, GameEvent::JumpReady { .. })));
        // Tras confirmar y volver a llenar, vuelve a emitir.
        assert!(j.level_up(&c, &mut ev));
        ev.clear();
        j.tick(0.01, &c, &mut ev);
        assert!(ev.is_empty());
        j.xp = JumpMachine::xp_cost(1, &c);
        j.tick(0.01, &c, &mut ev);
        assert_eq!(ev, vec![GameEvent::JumpReady { levels_ready: 1 }]);
    }

    #[test]
    fn xp_capped_at_level_limit_and_rebirth() {
        let mut c = cfg();
        c.jump.level_cap_base = 2;
        c.jump.level_cap_step = 3;
        let mut j = JumpMachine::new(&c, 1);
        let mut ev = Vec::new();
        assert!(!j.rebirth(&c, &mut ev));
        j.add_offline(1e9, &c);
        assert_eq!(j.levels_ready(&c), 2); // topado por level_cap
        assert!(j.level_up(&c, &mut ev) && j.level_up(&c, &mut ev));
        assert_eq!(j.level, 2);
        assert!(!j.level_up(&c, &mut ev));
        assert!(j.xp <= j.xp_to_next(&c) + 1e-9);
        j.add_offline(1e9, &c);
        assert_eq!(j.xp, j.xp_to_next(&c));
        let exp = j.exponent;
        ev.clear();
        assert!(j.rebirth(&c, &mut ev));
        assert_eq!((j.level, j.xp, j.rebirths, j.exponent), (0, 0.0, 1, exp));
        assert_eq!(j.level_cap(&c), 5);
        assert_eq!(
            ev,
            vec![GameEvent::JumpRebirth {
                rebirths: 1,
                level_cap: 5,
                xp_per_jump: c.jump.base_xp_per_jump * c.jump.rebirth_xp_factor
            }]
        );
    }

    #[test]
    fn circles_expire_and_tap_gives_xp() {
        let c = cfg();
        let mut j = JumpMachine::new(&c, 5);
        let mut ev = Vec::new();
        for _ in 0..600 {
            j.tick(0.1, &c, &mut ev);
            let v = j.view(&c);
            assert!(v.circles.len() as u32 <= c.jump.max_circles);
            for ci in &v.circles {
                assert!((0.1..=0.9).contains(&ci.x) && (0.1..=0.9).contains(&ci.y));
                assert!((0.0..=1.0).contains(&ci.scale));
            }
        }
        // Espera hasta que haya uno y tócalo.
        let mut j = JumpMachine::new(&c, 5);
        while j.view(&c).circles.is_empty() {
            j.tick(0.1, &c, &mut ev);
        }
        let ci = j.view(&c).circles[0].clone();
        ev.clear();
        let before = j.xp;
        assert!(j.tap_circle(ci.id, &c, &mut ev));
        assert!(!j.tap_circle(ci.id, &c, &mut ev));
        let mult = if ci.kind == CircleKind::Golden { c.jump.golden_xp_mult } else { c.jump.circle_xp_mult };
        assert!((j.xp - before - c.jump.base_xp_per_jump * mult).abs() < 1e-9);
        assert!(matches!(ev[0], GameEvent::CircleHit { .. }));
        // Caducan sin penalización.
        let mut j = JumpMachine::new(&c, 5);
        while j.view(&c).circles.is_empty() {
            j.tick(0.1, &c, &mut ev);
        }
        let xp = j.xp;
        j.circle_timer = 1e9;
        j.tick(c.jump.circle_life_s + 0.2, &c, &mut ev);
        assert!(j.view(&c).circles.is_empty());
        assert!(j.xp >= xp);
        assert!(!j.tap_circle(9999, &c, &mut ev));
    }

    #[test]
    fn deterministic_with_same_seed() {
        let c = cfg();
        let run = |seed| {
            let mut j = JumpMachine::new(&c, seed);
            let mut ev = Vec::new();
            for _ in 0..500 {
                j.tick(0.05, &c, &mut ev);
            }
            serde_json::to_string(&j.view(&c)).unwrap()
        };
        assert_eq!(run(3), run(3));
        assert_ne!(run(3), run(4));
    }

    #[test]
    fn offline_xp() {
        let c = cfg();
        let mut j = JumpMachine::new(&c, 1);
        assert_eq!(j.add_offline(10.7, &c), 10.0 * c.jump.base_xp_per_jump);
        assert_eq!(j.add_offline(0.5, &c), 0.0);
    }
}
