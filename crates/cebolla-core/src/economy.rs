//! Monedas persistentes. [Sonnet B]
use crate::view::WalletView;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Wallet {
    /// Puntos de ascenso / cebolla (se ganan jugando, se gastan en capas).
    pub ascent_points: f64,
    /// Puntos de lanzamiento (cañón; se gastan en la tienda física).
    pub launch_points: f64,
}

impl Wallet {
    pub fn view(&self) -> WalletView {
        WalletView { ascent_points: self.ascent_points, launch_points: self.launch_points }
    }
}
