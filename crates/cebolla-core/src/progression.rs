//! Progreso de cebollas: capas máximas compradas, límite por etapa, renacimiento de cebollas
//! (GDD §03-§04). Independiente de la máquina de saltos.
use crate::config::Config;
use crate::economy::Wallet;
use crate::events::GameEvent;
use crate::view::OnionProgressView;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OnionProgress {
    pub max_layers: u32,
    /// Etapa = número de renacimientos de cebollas.
    pub stage: u32,
    /// Reservas con las que empieza cada partida.
    pub reserves: u32,
}

impl Default for OnionProgress {
    fn default() -> Self {
        Self::new(&Config::default())
    }
}

impl OnionProgress {
    pub fn new(cfg: &Config) -> Self {
        Self { max_layers: cfg.onion.start_layers, stage: 0, reserves: cfg.onion.start_reserves }
    }
    pub fn layer_cap(&self, cfg: &Config) -> u32 {
        cfg.onion.stage_cap_base + cfg.onion.stage_cap_step * self.stage
    }
    /// Coste de la siguiente capa; `None` si se alcanzó el límite de la etapa.
    pub fn next_layer_cost(&self, cfg: &Config) -> Option<f64> {
        if self.max_layers >= self.layer_cap(cfg) {
            return None;
        }
        let k = self.max_layers.saturating_sub(cfg.onion.start_layers);
        Some(cfg.onion.layer_cost_base * cfg.onion.layer_cost_growth.powf(k as f64))
    }
    pub fn buy_layer(&mut self, wallet: &mut Wallet, cfg: &Config, events: &mut Vec<GameEvent>) -> bool {
        let Some(cost) = self.next_layer_cost(cfg) else {
            return false;
        };
        if wallet.ascent_points < cost {
            return false;
        }
        wallet.ascent_points -= cost;
        self.max_layers += 1;
        events.push(GameEvent::LayerBought { max_layers: self.max_layers });
        true
    }
    pub fn can_rebirth(&self, cfg: &Config) -> bool {
        self.max_layers >= self.layer_cap(cfg)
    }
    /// Renacimiento de cebollas: nueva etapa, +reservas, capas al inicial. No toca la máquina de saltos.
    pub fn rebirth(&mut self, cfg: &Config, events: &mut Vec<GameEvent>) -> bool {
        if !self.can_rebirth(cfg) {
            return false;
        }
        self.stage += 1;
        self.reserves += cfg.onion.reserves_per_rebirth;
        self.max_layers = cfg.onion.start_layers;
        events.push(GameEvent::OnionRebirth {
            stage: self.stage,
            reserves: self.reserves,
            layer_cap: self.layer_cap(cfg),
        });
        true
    }
    pub fn view(&self, wallet: &Wallet, cfg: &Config) -> OnionProgressView {
        let cost = self.next_layer_cost(cfg);
        OnionProgressView {
            max_layers: self.max_layers,
            start_layers: cfg.onion.start_layers,
            layer_cap: self.layer_cap(cfg),
            stage: self.stage,
            next_layer_cost: cost,
            can_buy_layer: cost.is_some_and(|c| wallet.ascent_points >= c),
            can_rebirth: self.can_rebirth(cfg),
            reserves: self.reserves,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gym::JumpMachine;

    #[test]
    fn costs_and_cap() {
        let c = Config::default();
        let mut p = OnionProgress::new(&c);
        let mut w = Wallet { ascent_points: 0.0, launch_points: 7.0 };
        let mut ev = Vec::new();
        assert_eq!(p.next_layer_cost(&c), Some(c.onion.layer_cost_base));
        assert!(!p.buy_layer(&mut w, &c, &mut ev));
        assert!(ev.is_empty());
        w.ascent_points = 1e9;
        let mut expected = c.onion.layer_cost_base;
        while p.max_layers < p.layer_cap(&c) {
            let cost = p.next_layer_cost(&c).unwrap();
            assert!((cost - expected).abs() < 1e-6);
            let before = w.ascent_points;
            assert!(p.buy_layer(&mut w, &c, &mut ev));
            assert!((before - w.ascent_points - cost).abs() < 1e-6);
            expected *= c.onion.layer_cost_growth;
        }
        assert_eq!(p.max_layers, c.onion.stage_cap_base);
        assert_eq!(p.next_layer_cost(&c), None);
        assert!(!p.buy_layer(&mut w, &c, &mut ev));
        assert_eq!(w.launch_points, 7.0);
        assert_eq!(ev.len() as u32, c.onion.stage_cap_base - c.onion.start_layers);
        assert!(matches!(ev[0], GameEvent::LayerBought { .. }));
    }

    #[test]
    fn full_rebirth_flow_and_independence() {
        let c = Config::default();
        let mut p = OnionProgress::new(&c);
        let mut w = Wallet { ascent_points: 1e9, launch_points: 0.0 };
        let mut jump = JumpMachine::new(&c, 1);
        jump.exponent = 7;
        jump.level = 3;
        let jump_before = jump.clone();
        let mut ev = Vec::new();
        assert!(!p.rebirth(&c, &mut ev));
        while p.buy_layer(&mut w, &c, &mut ev) {}
        assert!(p.can_rebirth(&c) && p.view(&w, &c).can_rebirth);
        let wallet_before = w.clone();
        ev.clear();
        assert!(p.rebirth(&c, &mut ev));
        assert_eq!((p.stage, p.max_layers), (1, c.onion.start_layers));
        assert_eq!(p.reserves, c.onion.start_reserves + c.onion.reserves_per_rebirth);
        assert_eq!(p.layer_cap(&c), c.onion.stage_cap_base + c.onion.stage_cap_step);
        assert_eq!(
            ev,
            vec![GameEvent::OnionRebirth {
                stage: 1,
                reserves: p.reserves,
                layer_cap: p.layer_cap(&c)
            }]
        );
        assert_eq!(w, wallet_before);
        assert_eq!(jump, jump_before);
        assert!(!p.can_rebirth(&c));
        // Y al revés: renacer saltos no toca cebollas ni cartera.
        let p_before = p.clone();
        jump.level = jump.level_cap(&c);
        assert!(jump.rebirth(&c, &mut ev));
        assert_eq!(p, p_before);
        assert_eq!(w, wallet_before);
    }
}
