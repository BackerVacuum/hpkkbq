// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
pub mod lmsr_market_maker;
pub mod synthetic_trader;

pub use lmsr_market_maker::{LmsrConfig, LmsrMarketMakerBot};
pub use synthetic_trader::{SyntheticTraderBot, SyntheticTraderConfig};
