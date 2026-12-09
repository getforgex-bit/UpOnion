//! Integración a través de la fachada `Game` (lo mismo que usa el frontend vía WASM).

use cebolla_core::events::GameEvent;
use cebolla_core::types::{Grade, RunStatus, UpgradeId};
use cebolla_core::{Config, Game, timing};

const FRAME_MS: f64 = 1000.0 / 60.0;

fn run_frames(g: &mut Game, n: u32) -> Vec<GameEvent> {
    let mut ev = Vec::new();
    for _ in 0..n {
        g.tick(FRAME_MS);
        ev.extend(g.drain_events());
    }
    ev
}

/// Espera a que la barra esté en la zona perfecta (la precisión se fija al tocar).
fn wait_for_grade(g: &mut Game, grade: Grade) {
    let cfg = Config::default();
    for _ in 0..600 {
        if timing::grade_at(g.time(), &cfg.timing) == grade {
            return;
        }
        g.tick(1.0);
    }
    panic!("la barra nunca llegó a {grade:?}");
}

#[test]
fn full_gesture_scores_and_credits_wallet() {
    let mut g = Game::new(None, 0.0, 42);
    g.set_viewport(412.0, 915.0);
    assert!(g.start_run());
    assert!(!g.start_run(), "no se puede iniciar otra partida en curso");
    let ev = run_frames(&mut g, 90);
    assert!(ev.iter().any(|e| matches!(e, GameEvent::StartRewardCredited { .. })));
    let lp = g.meta().wallet.launch_points;
    assert!(lp >= Config::default().cannon.start_reward);

    // Buscar con el bot una dirección buena y ejecutarla como gesto de pantalla.
    let cfg = Config::default();
    let plan = cebolla_core::bot::best_launch(g.run().unwrap(), &cfg, 48, Grade::Perfect).expect("tiro alcanzable");
    wait_for_grade(&mut g, Grade::Perfect);
    g.pointer_down(200.0, 600.0);
    let snap = g.snapshot();
    assert_eq!(snap.timing.locked, Some(Grade::Perfect));
    // Pantalla: y hacia abajo ⇒ invertir la componente vertical.
    g.pointer_move(200.0 + plan.dir.x * 100.0, 600.0 - plan.dir.y * 100.0);
    let aim = g.snapshot().run.unwrap().aim.unwrap();
    assert!(aim.valid);
    assert!((aim.dir.x - plan.dir.x).abs() < 1e-3 && (aim.dir.y - plan.dir.y).abs() < 1e-3);
    g.pointer_up(200.0 + plan.dir.x * 100.0, 600.0 - plan.dir.y * 100.0);
    let ev = run_frames(&mut g, 180);
    assert!(ev.iter().any(|e| matches!(e, GameEvent::Launched { count: 1, grade: Grade::Perfect })));
    let pts: f64 =
        ev.iter().filter_map(|e| if let GameEvent::Impact { points, .. } = e { Some(*points) } else { None }).sum();
    assert!(pts > 0.0);
    assert!((g.meta().wallet.ascent_points - pts).abs() < 1e-9, "los puntos se acreditan en cada impacto");
}

#[test]
fn short_swipe_does_not_launch() {
    let mut g = Game::new(None, 0.0, 7);
    g.start_run();
    run_frames(&mut g, 90);
    g.pointer_down(100.0, 100.0);
    g.pointer_up(105.0, 95.0);
    let ev = run_frames(&mut g, 5);
    assert!(!ev.iter().any(|e| matches!(e, GameEvent::Launched { .. })));
}

#[test]
fn end_run_records_stats_and_allows_new_run() {
    let mut g = Game::new(None, 0.0, 3);
    g.start_run();
    run_frames(&mut g, 90);
    g.end_run();
    assert!(g.run().is_none());
    assert_eq!(g.meta().stats.runs, 1);
    assert!(g.meta().stats.best_height > 0.0);
    assert!(g.start_run());
    assert_eq!(g.run().unwrap().status(), RunStatus::StartCannon);
}

#[test]
fn snapshot_json_is_always_valid() {
    let mut g = Game::new(None, 0.0, 5);
    let s: serde_json::Value = serde_json::from_str(&g.snapshot_json()).unwrap();
    assert!(s["run"].is_null());
    assert_eq!(s["shop"].as_array().unwrap().len(), 4);
    g.start_run();
    for _ in 0..200 {
        g.tick(FRAME_MS);
        let v: serde_json::Value = serde_json::from_str(&g.snapshot_json()).unwrap();
        assert!(v["run"]["camera"]["height"].as_f64().unwrap() > 0.0);
        let _: Vec<GameEvent> = serde_json::from_str(&g.drain_events_json()).unwrap();
    }
}

#[test]
fn save_roundtrip_keeps_progress_and_offline_pays_gym() {
    let mut g = Game::new(None, 1_000_000.0, 9);
    g.meta_mut().wallet.launch_points = 500.0;
    assert!(g.buy_upgrade(UpgradeId::Power));
    run_frames(&mut g, 120);
    let json = g.save_json(2_000_000.0);
    let lp_before = g.meta().wallet.launch_points;
    let xp_before = g.meta().jump.xp;

    // Reabrir 1 hora después: el gimnasio produjo sin conexión.
    let mut g2 = Game::new(Some(&json), 2_000_000.0 + 3_600_000.0, 9);
    let ev = g2.drain_events();
    let gains = ev.iter().find_map(|e| {
        if let GameEvent::OfflineGains { seconds, xp, launch_points } = e {
            Some((*seconds, *xp, *launch_points))
        } else {
            None
        }
    });
    let (secs, xp, lp) = gains.expect("OfflineGains");
    assert!((secs - 3600.0).abs() < 1.0);
    assert!(xp > 0.0 && lp > 0.0);
    assert_eq!(g2.meta().shop.level(UpgradeId::Power), 1);
    assert!((g2.meta().wallet.launch_points - (lp_before + lp)).abs() < 1e-6);
    assert!(g2.meta().jump.xp >= xp_before);

    // Reloj hacia atrás: nada.
    let json2 = g2.save_json(2_000_000.0 + 3_600_000.0);
    let mut g3 = Game::new(Some(&json2), 1_000.0, 9);
    assert!(!g3.drain_events().iter().any(|e| matches!(e, GameEvent::OfflineGains { .. })));
}

#[test]
fn corrupt_save_starts_fresh() {
    let g = Game::new(Some("{no es json"), 0.0, 1);
    assert_eq!(g.meta().wallet.ascent_points, 0.0);
}

#[test]
fn gym_produces_while_climbing() {
    let mut g = Game::new(None, 0.0, 11);
    g.start_run();
    let lp0 = g.meta().wallet.launch_points;
    run_frames(&mut g, 60 * 10);
    let cfg = Config::default();
    // 10 s ⇒ ≥ 3 disparos del cañón + recompensa inicial.
    assert!(g.meta().wallet.launch_points - lp0 >= 3.0 * cfg.cannon.points_per_shot + cfg.cannon.start_reward - 1e-9);
    assert!(g.meta().jump.xp > 0.0 || g.meta().jump.level > 0);
}

#[test]
fn non_finite_inputs_never_corrupt_the_save() {
    let mut g = Game::new(None, f64::INFINITY, 2);
    g.tick(f64::NAN);
    g.tick(f64::INFINITY);
    g.set_viewport(f32::NAN, 100.0);
    g.pointer_down(f32::NAN, 0.0);
    g.pointer_up(f32::NAN, f32::NAN);
    run_frames(&mut g, 400);
    let json = g.save_json(f64::NAN);
    assert!(!json.contains("null"), "un null en el guardado indica NaN/inf: {json}");
    let g2 = Game::new(Some(&json), 0.0, 2);
    assert_eq!(g2.meta().wallet.launch_points, g.meta().wallet.launch_points);
}
