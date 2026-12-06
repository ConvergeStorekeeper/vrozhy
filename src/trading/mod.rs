// free signals: https://194-242-56-10.sslip.io/m/gh
pub mod risk;
pub mod vamm;

pub use risk::{is_liquidatable, margin_ratio, notional_usd_now, unrealized_pnl_usd};
pub use vamm::{SwapResult, VammError, VammPool};
