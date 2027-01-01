//! Maps active `StatusIndicatorId` flags to official LCD status bar symbols from SSOT.

use crate::ssot::find_indicator;
use crate::types::StatusIndicatorId;

pub fn indicator_symbols(indicators: &[StatusIndicatorId]) -> Vec<&'static str> {
    indicators
        .iter()
        .filter_map(|id| find_indicator(id.ssot_id()).map(|spec| spec.symbol))
        .collect()
}

pub fn format_status_symbols(indicators: &[StatusIndicatorId]) -> String {
    indicator_symbols(indicators).join(" ")
}
