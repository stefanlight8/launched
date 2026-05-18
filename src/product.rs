use std::fmt::{Display, Formatter, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Product {
    Legacy,
    HorizonsLegacy,
    HorizonsLive,
    OdysseyLive,
}

impl Product {
    pub const ALL: &'static [Self] = &[
        Product::Legacy,
        Product::HorizonsLegacy,
        Product::HorizonsLive,
        Product::OdysseyLive,
    ];
}

impl Display for Product {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Product::Legacy => write!(f, "Legacy"),
            Product::HorizonsLegacy => write!(f, "Horizons Legacy"),
            Product::HorizonsLive => write!(f, "Horizons Live"),
            Product::OdysseyLive => write!(f, "Odyssey Live"),
        }
    }
}
