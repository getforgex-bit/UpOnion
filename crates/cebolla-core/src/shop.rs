//! Tienda de lanzamiento: Potencia, Alcance, Impulso inicial, Resistencia.
use crate::config::{Config, ShopItemConfig};
use crate::economy::Wallet;
use crate::events::GameEvent;
use crate::types::UpgradeId;
use crate::view::ShopItemView;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shop {
    /// Niveles indexados por `UpgradeId::index()`.
    pub levels: [u32; 4],
}

fn item_cfg(id: UpgradeId, cfg: &Config) -> &ShopItemConfig {
    match id {
        UpgradeId::Power => &cfg.shop.power,
        UpgradeId::Reach => &cfg.shop.reach,
        UpgradeId::StartImpulse => &cfg.shop.start_impulse,
        UpgradeId::Resistance => &cfg.shop.resistance,
    }
}

/// Valor del efecto de `id` al nivel `level` (multiplicador, metros o fracción).
fn effect_at(id: UpgradeId, level: u32, cfg: &Config) -> f32 {
    let per = item_cfg(id, cfg).per_level;
    match id {
        UpgradeId::Power => 1.0 + per * level as f32,
        UpgradeId::Reach => (1.0 - per).powi(level as i32).max(0.1),
        UpgradeId::StartImpulse => cfg.start.base_height + per * level as f32,
        UpgradeId::Resistance => (per * level as f32).min(0.95),
    }
}

impl Shop {
    pub fn level(&self, id: UpgradeId) -> u32 {
        self.levels[id.index()]
    }
    /// Coste del siguiente nivel; `None` en el máximo.
    pub fn cost(&self, id: UpgradeId, cfg: &Config) -> Option<f64> {
        let ic = item_cfg(id, cfg);
        let l = self.level(id);
        if l >= ic.max_level {
            return None;
        }
        Some(ic.base_cost * ic.growth.powf(l as f64))
    }
    pub fn buy(&mut self, id: UpgradeId, wallet: &mut Wallet, cfg: &Config, events: &mut Vec<GameEvent>) -> bool {
        let Some(cost) = self.cost(id, cfg) else {
            return false;
        };
        if wallet.launch_points < cost {
            return false;
        }
        wallet.launch_points -= cost;
        self.levels[id.index()] += 1;
        events.push(GameEvent::UpgradeBought { id, level: self.level(id) });
        true
    }
    /// Multiplicador de la rapidez de salida (≥ 1).
    pub fn power_mult(&self, cfg: &Config) -> f32 {
        effect_at(UpgradeId::Power, self.level(UpgradeId::Power), cfg)
    }
    /// Multiplicador del arrastre horizontal (≤ 1, mínimo 0.1).
    pub fn drag_mult(&self, cfg: &Config) -> f32 {
        effect_at(UpgradeId::Reach, self.level(UpgradeId::Reach), cfg)
    }
    /// Altura objetivo del cañón de inicio (m).
    pub fn start_height(&self, cfg: &Config) -> f32 {
        effect_at(UpgradeId::StartImpulse, self.level(UpgradeId::StartImpulse), cfg)
    }
    /// Reducción de la probabilidad de perder capa, en [0, 1).
    pub fn resistance(&self, cfg: &Config) -> f32 {
        effect_at(UpgradeId::Resistance, self.level(UpgradeId::Resistance), cfg)
    }
    pub fn view(&self, wallet: &Wallet, cfg: &Config) -> Vec<ShopItemView> {
        UpgradeId::ALL
            .iter()
            .map(|&id| {
                let l = self.level(id);
                let ic = item_cfg(id, cfg);
                let cost = self.cost(id, cfg);
                ShopItemView {
                    id,
                    level: l,
                    max_level: ic.max_level,
                    cost,
                    affordable: cost.is_some_and(|c| wallet.launch_points >= c),
                    effect: effect_at(id, l, cfg),
                    next_effect: cost.map(|_| effect_at(id, l + 1, cfg)),
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn costs_effects_and_max() {
        let c = Config::default();
        let mut s = Shop::default();
        let mut ev = Vec::new();
        assert_eq!(s.cost(UpgradeId::Power, &c), Some(c.shop.power.base_cost));
        let mut w = Wallet { ascent_points: 5.0, launch_points: 1e12 };
        for l in 0..c.shop.reach.max_level {
            let cost = s.cost(UpgradeId::Reach, &c).unwrap();
            assert!((cost - c.shop.reach.base_cost * c.shop.reach.growth.powi(l as i32)).abs() < 1e-6);
            assert!(s.buy(UpgradeId::Reach, &mut w, &c, &mut ev));
        }
        assert_eq!(s.cost(UpgradeId::Reach, &c), None);
        let snapshot = (s.clone(), w.clone(), ev.len());
        assert!(!s.buy(UpgradeId::Reach, &mut w, &c, &mut ev));
        assert_eq!(snapshot, (s.clone(), w.clone(), ev.len()));
        assert_eq!(w.ascent_points, 5.0);
        assert!(s.drag_mult(&c) >= 0.1);
        assert!(
            (s.drag_mult(&c) - (1.0 - c.shop.reach.per_level).powi(c.shop.reach.max_level as i32).max(0.1)).abs()
                < 1e-6
        );
        assert!(matches!(ev[0], GameEvent::UpgradeBought { id: UpgradeId::Reach, level: 1 }));

        s.levels = [10, 0, 5, 40];
        assert!((s.power_mult(&c) - (1.0 + c.shop.power.per_level * 10.0)).abs() < 1e-6);
        assert!((s.start_height(&c) - (c.start.base_height + c.shop.start_impulse.per_level * 5.0)).abs() < 1e-6);
        assert!((s.resistance(&c) - (c.shop.resistance.per_level * 40.0).min(0.95)).abs() < 1e-6);
        assert_eq!(Shop::default().start_height(&c), c.start.base_height);
    }

    #[test]
    fn no_funds_changes_nothing() {
        let c = Config::default();
        let mut s = Shop::default();
        let mut w = Wallet { ascent_points: 1e9, launch_points: 1.0 };
        let mut ev = Vec::new();
        let (s0, w0) = (s.clone(), w.clone());
        assert!(!s.buy(UpgradeId::Power, &mut w, &c, &mut ev));
        assert_eq!((s, w), (s0, w0));
        assert!(ev.is_empty());
    }

    #[test]
    fn view_order_and_affordability() {
        let c = Config::default();
        let mut s = Shop::default();
        let w = Wallet { ascent_points: 0.0, launch_points: 10.0 };
        let v = s.view(&w, &c);
        assert_eq!(v.iter().map(|i| i.id).collect::<Vec<_>>(), UpgradeId::ALL.to_vec());
        assert!(v[0].affordable && !v[3].affordable);
        assert_eq!(v[0].effect, 1.0);
        assert!((v[0].next_effect.unwrap() - (1.0 + c.shop.power.per_level)).abs() < 1e-6);
        s.levels[0] = c.shop.power.max_level;
        let v = s.view(&w, &c);
        assert_eq!((v[0].cost, v[0].next_effect, v[0].affordable), (None, None, false));
    }
}
