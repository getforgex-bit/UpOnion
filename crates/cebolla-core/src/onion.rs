//! Cebolla activa: posición, vuelo, adherencia y capas propias (GDD §03).

use crate::math::{Vec2, closest_point_on_segment};
use crate::types::{Grade, OnionState};
use crate::view::OnionView;
use crate::world::Wall;

#[derive(Debug, Clone)]
pub struct Onion {
    pub id: u32,
    pub pos: Vec2,
    pub vel: Vec2,
    /// Capas actuales (protección consumible). 0 = núcleo expuesto.
    pub layers: u32,
    pub max_layers: u32,
    pub state: OnionState,
    pub wall_id: Option<u32>,
    pub normal: Vec2,
    /// Última pared a la que estuvo adherida (regla de impacto válido, D-06).
    pub last_wall: Option<u32>,
    /// Ya se separó de `last_wall` tras lanzarse.
    pub cleared_origin: bool,
    /// Último portal atravesado (inmunidad, D-07).
    pub last_portal: Option<u32>,
    /// Precisión del lanzamiento en curso.
    pub grade: Grade,
    /// Multiplicador de combo del lanzamiento en curso.
    pub combo_factor: f64,
    /// Animación del cañón de inicio.
    pub start: Option<StartFlight>,
}

#[derive(Debug, Clone, Copy)]
pub struct StartFlight {
    pub from: Vec2,
    pub to: Vec2,
    pub wall_id: u32,
    pub normal: Vec2,
    pub t: f32,
}

impl Onion {
    pub fn new(id: u32, pos: Vec2, layers: u32, max_layers: u32) -> Self {
        Self {
            id,
            pos,
            vel: Vec2::ZERO,
            layers,
            max_layers,
            state: OnionState::Flying,
            wall_id: None,
            normal: Vec2::ZERO,
            last_wall: None,
            cleared_origin: true,
            last_portal: None,
            grade: Grade::Good,
            combo_factor: 1.0,
            start: None,
        }
    }

    /// Adhiere la cebolla a `wall` en el punto más cercano, del lado en que está.
    pub fn stick_to(&mut self, wall: &Wall, radius: f32) {
        let (pos, normal) = stick_point(wall, self.pos, radius);
        self.pos = pos;
        self.normal = normal;
        self.vel = Vec2::ZERO;
        self.state = OnionState::Stuck;
        self.wall_id = Some(wall.id);
        self.last_wall = Some(wall.id);
        self.cleared_origin = false;
        self.start = None;
    }

    pub fn view(&self, radius: f32) -> OnionView {
        OnionView {
            id: self.id,
            pos: self.pos,
            vel: self.vel,
            radius,
            layers: self.layers,
            max_layers: self.max_layers,
            state: self.state,
            wall_id: self.wall_id,
            normal: self.normal,
        }
    }
}

/// Punto de adherencia y normal (hacia fuera) para una cebolla cerca de `near`.
pub fn stick_point(wall: &Wall, near: Vec2, radius: f32) -> (Vec2, Vec2) {
    let (c, _) = closest_point_on_segment(near, wall.a, wall.b);
    let mut n = (near - c).normalized();
    if n == Vec2::ZERO {
        n = (wall.b - wall.a).perp().normalized();
    }
    (c + n * (radius + wall.half_thickness), n)
}

/// Normal de la cara de `wall` que mira hacia `toward_x`.
pub fn face_normal_toward(wall: &Wall, toward_x: f32) -> Vec2 {
    let mut n = (wall.b - wall.a).perp().normalized();
    if (toward_x - wall.mid().x) * n.x < 0.0 {
        n = -n;
    }
    n
}
