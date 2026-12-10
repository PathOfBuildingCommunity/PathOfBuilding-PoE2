//! Node power (`CalcsTab:PowerBuilder`), the heat map's data, and the power report.

mod builder;
pub mod list_ui;
mod panel;
mod report;
pub(crate) mod stats;
#[cfg(test)]
mod spec_tests;
#[cfg(test)]
pub(crate) mod test_build;
#[cfg(test)]
mod tests;
mod workers;

pub use builder::{PowerMax, PowerResults, add_nodes};
pub use panel::{PowerPanel, REPORT_HEIGHT};
pub use report::StatFormat;
pub use stats::{PowerStat, calculate_power_stat, get_from_output, node_power_stats, power_stats};
