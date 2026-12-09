//! Geometría 2D mínima. Mundo: x a la derecha, y hacia ARRIBA, 1 u = 1 m.

use serde::{Deserialize, Serialize};
use std::ops::{Add, AddAssign, Mul, Neg, Sub};

#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const ZERO: Vec2 = Vec2 { x: 0.0, y: 0.0 };
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn dot(self, o: Vec2) -> f32 {
        self.x * o.x + self.y * o.y
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn len_sq(self) -> f32 {
        self.dot(self)
    }
    pub fn normalized(self) -> Vec2 {
        let l = self.len();
        if l > 1e-6 { self * (1.0 / l) } else { Vec2::ZERO }
    }
    pub fn perp(self) -> Vec2 {
        Vec2::new(-self.y, self.x)
    }
    pub fn rotated(self, rad: f32) -> Vec2 {
        let (s, c) = rad.sin_cos();
        Vec2::new(self.x * c - self.y * s, self.x * s + self.y * c)
    }
    pub fn lerp(self, o: Vec2, t: f32) -> Vec2 {
        self + (o - self) * t
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x + o.x, self.y + o.y)
    }
}
impl AddAssign for Vec2 {
    fn add_assign(&mut self, o: Vec2) {
        self.x += o.x;
        self.y += o.y;
    }
}
impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, o: Vec2) -> Vec2 {
        Vec2::new(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, k: f32) -> Vec2 {
        Vec2::new(self.x * k, self.y * k)
    }
}
impl Neg for Vec2 {
    type Output = Vec2;
    fn neg(self) -> Vec2 {
        Vec2::new(-self.x, -self.y)
    }
}

/// Punto más cercano a `p` sobre el segmento `a`-`b` y su parámetro t en [0,1].
pub fn closest_point_on_segment(p: Vec2, a: Vec2, b: Vec2) -> (Vec2, f32) {
    let ab = b - a;
    let l2 = ab.len_sq();
    if l2 < 1e-12 {
        return (a, 0.0);
    }
    let t = ((p - a).dot(ab) / l2).clamp(0.0, 1.0);
    (a + ab * t, t)
}

/// Distancia de `p` al segmento `a`-`b`.
pub fn dist_point_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    (p - closest_point_on_segment(p, a, b).0).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closest_point_clamps() {
        let a = Vec2::new(0.0, 0.0);
        let b = Vec2::new(0.0, 2.0);
        let (c, t) = closest_point_on_segment(Vec2::new(1.0, 5.0), a, b);
        assert_eq!(c, b);
        assert_eq!(t, 1.0);
        assert!((dist_point_segment(Vec2::new(1.0, 1.0), a, b) - 1.0).abs() < 1e-6);
    }
}
