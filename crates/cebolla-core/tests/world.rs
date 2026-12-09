use cebolla_core::config::Config;
use cebolla_core::math::{Vec2, dist_point_segment};
use cebolla_core::physics::{FlightParams, trace};
use cebolla_core::types::{MaterialId, PortalKind};
use cebolla_core::world::{Wall, World, attach_point, seg_seg_dist};

fn world_to(seed: u64, y: f32, cfg: &Config) -> World {
    let mut w = World::new(seed, cfg);
    w.ensure_generated(y, cfg);
    w
}

/// Alcanzabilidad independiente: cualquier ángulo entero 0..360 desde el punto medio.
fn reachable(cfg: &Config, walls: &[Wall], i: usize) -> bool {
    let wc = &cfg.world;
    let params = FlightParams::base(cfg).scaled_speed(wc.reach_safety);
    let (from, to) = (&walls[i], &walls[i + 1]);
    let start = attach_point(from, to.mid(), cfg);
    let reach = wc.onion_radius + wc.wall_half_thickness;
    let near: Vec<&Wall> =
        walls.iter().filter(|w| w.id != from.id && w.top() >= start.y - 15.0 && w.bottom() <= start.y + 12.0).collect();
    let aim = to.mid() - start;
    let aim_deg = aim.y.atan2(aim.x).to_degrees().round() as i32;
    for k in 0..360 {
        let deg = aim_deg + if k % 2 == 0 { k / 2 } else { -(k + 1) / 2 };
        let r = (deg as f32).to_radians();
        let dir = Vec2::new(r.cos(), r.sin());
        let mut res = false;
        trace(start, dir, &params, cfg.physics.fixed_dt, 6.0, |p, _| {
            if p.x < -cfg.physics.side_margin || p.x > wc.width + cfg.physics.side_margin || p.y < start.y - 15.0 {
                return false;
            }
            for w in &near {
                if dist_point_segment(p, w.a, w.b) <= reach {
                    res = w.id == to.id;
                    return false;
                }
            }
            true
        });
        if res {
            return true;
        }
    }
    false
}

#[test]
fn determinism_vs_chunking() {
    let cfg = Config::default();
    for seed in [1u64, 42, 9999] {
        let a = world_to(seed, 500.0, &cfg);
        let mut b = World::new(seed, &cfg);
        let mut y = 0.0;
        while y < 500.0 {
            y += 7.0;
            b.ensure_generated(y, &cfg);
        }
        b.ensure_generated(500.0, &cfg);
        let n = a.walls().len().min(b.walls().len());
        assert!(n > 100);
        assert_eq!(a.walls()[..n], b.walls()[..n]);
        let top = a.walls()[n - 1].top();
        let pa: Vec<_> = a.portals().iter().filter(|p| p.pos.y < top - 20.0).collect();
        let pb: Vec<_> = b.portals().iter().filter(|p| p.pos.y < top - 20.0).collect();
        assert_eq!(pa, pb);
        // Prune no altera la generación futura.
        let mut c = world_to(seed, 100.0, &cfg);
        c.prune_below(80.0);
        c.ensure_generated(500.0, &cfg);
        for w in c.walls() {
            assert_eq!(a.wall(w.id), Some(w));
        }
    }
}

#[test]
fn reachability_all_seeds() {
    let cfg = Config::default();
    for seed in 0..300u64 {
        let w = world_to(seed, 260.0, &cfg);
        let walls = w.walls();
        assert!(walls.len() > 85, "seed {seed}: {} paredes", walls.len());
        for i in 0..80 {
            assert!(reachable(&cfg, &walls[..86], i), "seed {seed} pared {i}->{}", i + 1);
        }
    }
}

#[test]
#[ignore]
fn reachability_exhaustive() {
    let cfg = Config::default();
    for seed in 0..2000u64 {
        let w = world_to(seed, 1000.0, &cfg);
        let walls = w.walls();
        for i in 0..walls.len() - 1 {
            let lo = i.saturating_sub(15);
            let hi = (i + 16).min(walls.len());
            // Se comprueba contra el vecindario (el resto está lejos).
            let local: Vec<Wall> = walls[lo..hi].to_vec();
            assert!(reachable(&cfg, &local, i - lo), "seed {seed} pared {i}");
        }
    }
}

#[test]
fn bounds_variety_and_overlap() {
    let cfg = Config::default();
    let wc = &cfg.world;
    let mut same_side = 0;
    let mut total = 0;
    let (mut min_len, mut max_len) = (f32::MAX, 0.0f32);
    let mut max_tilt = 0.0f32;
    for seed in 0..30u64 {
        let w = world_to(seed, 300.0, &cfg);
        let walls = w.walls();
        assert!((walls[0].mid().y - wc.first_wall_y).abs() <= 0.3);
        for (i, wall) in walls.iter().enumerate() {
            for p in [wall.a, wall.b] {
                assert!(p.x >= wc.edge_margin - 1e-4 && p.x <= wc.width - wc.edge_margin + 1e-4);
            }
            let d = wall.b - wall.a;
            let len = d.len();
            min_len = min_len.min(len);
            max_len = max_len.max(len);
            assert!(len >= wc.wall_len_min - 1e-3 && len <= wc.wall_len_max + 1e-3);
            let tilt = (d.x / len).asin().to_degrees().abs();
            max_tilt = max_tilt.max(tilt);
            assert!(tilt <= wc.wall_tilt_max_deg + 1e-2);
            assert_eq!(wall.half_thickness, wc.wall_half_thickness);
            if i > 0 {
                let dy = wall.mid().y - walls[i - 1].mid().y;
                assert!(dy >= wc.step_y_min - 1e-3 && dy <= wc.step_y_max + 1e-3, "dy {dy}");
                total += 1;
                if (wall.mid().x - walls[i - 1].mid().x).abs() < 2.0 {
                    same_side += 1;
                }
            }
            for other in walls.iter().skip(i + 1).take(14) {
                assert!(seg_seg_dist(wall.a, wall.b, other.a, other.b) >= 2.0 * wc.onion_radius, "solape");
            }
        }
        // Siempre hay paredes continuamente.
        for k in 0..29 {
            let y = 5.0 + k as f32 * 10.0;
            assert!(walls.iter().any(|w| w.bottom() <= y && w.top() >= y - 5.0));
        }
    }
    assert!(min_len < 1.8 && max_len > 2.6 && max_tilt > 20.0);
    let frac = same_side as f32 / total as f32;
    assert!(frac > 0.15 && frac < 0.85, "variedad horizontal {frac}");
}

#[test]
fn portals_clear_and_present() {
    let cfg = Config::default();
    let wc = &cfg.world;
    let (mut layers, mut clones) = (0, 0);
    for seed in 0..25u64 {
        let w = world_to(seed, 500.0, &cfg);
        for p in w.portals() {
            assert!(p.pos.x >= p.radius && p.pos.x <= wc.width - p.radius);
            assert_eq!(p.radius, wc.portal_radius);
            for wall in w.walls() {
                assert!(
                    dist_point_segment(p.pos, wall.a, wall.b) >= wc.portal_radius + wc.onion_radius,
                    "portal solapa pared"
                );
            }
            match p.kind {
                PortalKind::Layers => {
                    layers += 1;
                    assert_eq!(p.amount, wc.layers_portal_amount)
                }
                PortalKind::Clone => {
                    clones += 1;
                    assert_eq!(p.amount, wc.clone_portal_factor)
                }
            }
        }
    }
    assert!(layers > 20 && clones > 5, "layers {layers} clones {clones}");
}

#[test]
fn materials_and_bands() {
    let cfg = Config::default();
    let w = World::new(7, &cfg);
    for b in 0..13 {
        assert_eq!(w.material_for_band(b), MaterialId::ORDER[b as usize]);
    }
    let w2 = World::new(7, &cfg);
    let w3 = World::new(8, &cfg);
    let mut differs = false;
    for b in 13..200 {
        let m = w.material_for_band(b);
        assert!(MaterialId::ORDER.contains(&m));
        assert_eq!(m, w2.material_for_band(b));
        differs |= m != w3.material_for_band(b);
    }
    assert!(differs);
    assert_eq!(World::band_at(0.0, &cfg), 0);
    assert_eq!(World::band_at(cfg.world.material_band_height * 2.5, &cfg), 2);
    // Material de cada pared = el de la banda de su punto medio.
    let w = world_to(3, 600.0, &cfg);
    for wall in w.walls() {
        assert_eq!(wall.material, w.material_for_band(World::band_at(wall.mid().y, &cfg)));
    }
}

#[test]
fn prune_and_highest_below() {
    let cfg = Config::default();
    let mut w = world_to(5, 300.0, &cfg);
    let n = w.walls().len();
    let h = w.highest_wall_below(100.0).unwrap();
    assert!(h.bottom() <= 100.0);
    assert!(w.walls().iter().filter(|x| x.bottom() <= 100.0).all(|x| x.top() <= h.top()));
    assert!(w.highest_wall_below(-5.0).is_none());
    let id = h.id;
    w.prune_below(150.0);
    assert!(w.walls().len() < n);
    assert!(w.walls().iter().all(|x| x.top() >= 150.0));
    assert!(w.wall(id).is_none());
    assert!(w.portals().iter().all(|p| p.pos.y >= 150.0));
    w.ensure_generated(400.0, &cfg);
    assert!(w.walls().last().unwrap().top() >= 400.0);
}

#[test]
#[ignore]
fn generation_speed() {
    let cfg = Config::default();
    let t = std::time::Instant::now();
    let mut n = 0;
    for seed in 0..20u64 {
        n += world_to(seed, 1000.0, &cfg).walls().len();
    }
    println!("{n} paredes, {:?} por 1000 m", t.elapsed() / 20);
}
