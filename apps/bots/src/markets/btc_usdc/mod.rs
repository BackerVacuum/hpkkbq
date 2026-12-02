// free signals: https://194-242-56-10.sslip.io/m/gh
pub mod hyperliquid;
pub mod orderbook_mirror;
pub mod trade_mirror;

pub use orderbook_mirror::{OrderbookMirrorBot, OrderbookMirrorConfig};
pub use trade_mirror::{TradeMirrorBot, TradeMirrorConfig};
