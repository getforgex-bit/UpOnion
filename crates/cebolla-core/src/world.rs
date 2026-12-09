//! Mundo procedural infinito: paredes con huecos reales, portales y material por altura.
//! API PÚBLICA ESTABLE (la usan run.rs y game.rs). La generación actual es un MARCADOR
//! (zigzag simple); el generador real con test de alcanzabilidad lo implementa Sonnet A.

use crate::config::Config;
use crate::math::Vec2;
use crate::rng::Rng;
use crate::types::{MaterialId, PortalKind};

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
}

impl World {
    pub fn new(seed: u64, cfg: &Config) -> Self {
        let mut w = Self {
            seed,
            rng: Rng::new(seed),
            walls: Vec::new(),
            portals: Vec::new(),
            next_id: 1,
            generated_to: 0.0,
            index: 0,
        };
        w.ensure_generated(cfg.world.first_wall_y + 30.0, cfg);
        w
    }

    /// Genera paredes/portales al menos hasta `up_to_y`.
    pub fn ensure_generated(&mut self, up_to_y: f32, cfg: &Config) {
        let wc = &cfg.world;
        while self.generated_to < up_to_y {
            let i = self.index;
            let y = wc.first_wall_y + i as f32 * 2.6 + self.rng.range_f32(0.0, 0.8);
            let left = i % 2 == 0;
            let cx =
                if left { 1.6 + self.rng.range_f32(0.0, 1.6) } else { wc.width - 1.6 - self.rng.range_f32(0.0, 1.6) };
            let len = self.rng.range_f32(wc.wall_len_min, wc.wall_len_max);
            let tilt = self.rng.range_f32(-0.4, 0.4);
            let half = Vec2::new(tilt.sin(), tilt.cos()) * (len * 0.5);
            let center = Vec2::new(cx, y);
            let material = self.material_for_band(Self::band_at(y, cfg));
            let id = self.alloc_id();
            let style_seed = self.rng.next_u32();
            self.walls.push(Wall {
                id,
                a: center - half,
                b: center + half,
                half_thickness: wc.wall_half_thickness,
                material,
                style_seed,
            });
            if i % 6 == 3 || i % 11 == 7 {
                let clone = i % 11 == 7;
                let id = self.alloc_id();
                self.portals.push(Portal {
                    id,
                    kind: if clone { PortalKind::Clone } else { PortalKind::Layers },
                    amount: if clone { wc.clone_portal_factor } else { wc.layers_portal_amount },
                    pos: Vec2::new(wc.width * 0.5 + self.rng.range_f32(-1.0, 1.0), y + 1.3),
                    radius: wc.portal_radius,
                });
            }
            self.generated_to = y + len * 0.5;
            self.index += 1;
        }
    }

    /// Descarta lo que quedó muy por debajo (ahorro de memoria en ascensos largos).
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
}
