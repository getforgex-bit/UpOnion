//! Barra oscilante de precisión (GDD §02). La precisión se captura al TOCAR.
//! Onda triangular: velocidad constante del indicador => ventanas justas y legibles.

use crate::config::TimingConfig;
use crate::types::Grade;

/// Posición del indicador en [0, 1] para un tiempo `t` (s).
pub fn phase_at(t: f64, cfg: &TimingConfig) -> f32 {
    let period = cfg.period_s.max(0.05) as f64;
    let u = (t / period).rem_euclid(1.0); // 0..1 a lo largo del ciclo
    let tri = if u < 0.5 { u * 2.0 } else { 2.0 - u * 2.0 };
    tri as f32
}

/// Clasifica una posición del indicador.
pub fn classify(phase: f32, cfg: &TimingConfig) -> Grade {
    let d = (phase - 0.5).abs();
    if d <= cfg.perfect {
        Grade::Perfect
    } else if d <= cfg.excellent {
        Grade::Excellent
    } else if d <= cfg.good {
        Grade::Good
    } else {
        Grade::Poor
    }
}

pub fn grade_at(t: f64, cfg: &TimingConfig) -> Grade {
    classify(phase_at(t, cfg), cfg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn triangle_wave_covers_bar() {
        let c = Config::default().timing;
        assert!((phase_at(0.0, &c) - 0.0).abs() < 1e-6);
        assert!((phase_at(c.period_s as f64 * 0.25, &c) - 0.5).abs() < 1e-5);
        assert!((phase_at(c.period_s as f64 * 0.5, &c) - 1.0).abs() < 1e-5);
        assert!((phase_at(c.period_s as f64 * 0.75, &c) - 0.5).abs() < 1e-5);
    }

    #[test]
    fn zones_classify() {
        let c = Config::default().timing;
        assert_eq!(classify(0.5, &c), Grade::Perfect);
        assert_eq!(classify(0.5 + c.perfect + 0.01, &c), Grade::Excellent);
        assert_eq!(classify(0.5 - c.excellent - 0.01, &c), Grade::Good);
        assert_eq!(classify(0.0, &c), Grade::Poor);
        assert_eq!(classify(1.0, &c), Grade::Poor);
    }

    #[test]
    fn zone_shares_match_widths() {
        // Con velocidad constante, la fracción de tiempo en cada zona = su ancho total.
        let c = Config::default().timing;
        let n = 120_000;
        let mut perfect = 0;
        for i in 0..n {
            let t = i as f64 / n as f64 * c.period_s as f64;
            if grade_at(t, &c) == Grade::Perfect {
                perfect += 1;
            }
        }
        let share = perfect as f32 / n as f32;
        assert!((share - 2.0 * c.perfect).abs() < 0.005, "share {share}");
    }
}
