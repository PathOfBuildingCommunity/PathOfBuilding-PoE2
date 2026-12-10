//! The trade query system: `Classes/TradeQueryGenerator.lua` (weighted stat searches built
//! from the calculator), `TradeQueryRequests.lua` and `TradeQueryRateLimiter.lua` (the
//! official trade API), the result handling of `TradeQuery.lua` and the stateless parts of
//! `TradeHelpers.lua`.
//!
//! Everything here is UI-free. The trader window in `pob-app` drives it: the generator runs
//! on the UI thread (the calculator is not `Send`), the requests on a worker thread.

pub mod category;
pub mod currency;
pub mod data;
pub mod filters;
pub mod generator;
pub mod helpers;
pub mod init_mods;
pub mod rate_limiter;
pub mod requests;
pub mod results;
pub mod stats;
pub mod trade_hash;
pub mod transport;

pub use generator::{GeneratorJob, QueryOptions, SpecialItem};
pub use rate_limiter::RateLimiter;
pub use requests::{TradeItem, TradeRequests};
pub use stats::{StatWeight, Stats};
