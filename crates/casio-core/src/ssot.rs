//! Compile-time Single Source of Truth (SSOT) tables generated from
//! `casio-fx580vnx-kb/02-core-data/*.json`.
//!
//! Zero runtime JSON parsing overhead; 100% locked to Casio fx-580VN X hardware specs.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeySpec {
    pub enum_code: u8,
    pub key_id: &'static str,
    pub row: u8,
    pub col: u8,
    pub zone: &'static str,
    pub label_primary: &'static str,
    pub main_action: Option<&'static str>,
    pub shift_action: Option<&'static str>,
    pub alpha_action: Option<&'static str>,
    pub complex_action: Option<&'static str>,
    pub base_n_action: Option<&'static str>,
    pub menu_shortcut: Option<&'static str>,
    pub needs_hardware_check: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModeSpec {
    pub mode_id: &'static str,
    pub menu_code: &'static str,
    pub shortcut_key_id: &'static str,
    pub grid_row: u8,
    pub grid_col: u8,
    pub name_en: &'static str,
    pub name_vi: &'static str,
    pub status_indicator: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScientificConstant {
    pub index: u8,
    pub category: &'static str,
    pub symbol: &'static str,
    pub name_en: &'static str,
    pub name_vi: &'static str,
    pub value_str: &'static str,
    pub unit: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConversionKind {
    Linear {
        factor_str: &'static str,
        exact_rational: Option<(i64, i64)>,
    },
    Affine {
        formula: &'static str,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetricConversion {
    pub index: u8,
    pub category: &'static str,
    pub code: &'static str,
    pub label: &'static str,
    pub kind: ConversionKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorSpec {
    pub code: &'static str,
    pub label_vi: &'static str,
    pub needs_hardware_check: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusIndicatorSpec {
    pub id: &'static str,
    pub symbol: &'static str,
    pub meaning_en: &'static str,
    pub meaning_vi: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/ssot_generated.rs"));

pub fn find_key(key_id: &str) -> Option<&'static KeySpec> {
    KEYS.iter().find(|k| k.key_id == key_id)
}

pub fn find_key_by_code(enum_code: u8) -> Option<&'static KeySpec> {
    KEYS.get(usize::from(enum_code))
}

pub fn find_mode(mode_id: &str) -> Option<&'static ModeSpec> {
    MODES.iter().find(|m| m.mode_id == mode_id)
}

pub fn find_mode_by_menu_code(menu_code: &str) -> Option<&'static ModeSpec> {
    MODES
        .iter()
        .find(|m| m.menu_code.eq_ignore_ascii_case(menu_code))
}

pub fn find_constant(symbol: &str) -> Option<&'static ScientificConstant> {
    SCIENTIFIC_CONSTANTS.iter().find(|c| c.symbol == symbol)
}

pub fn find_conversion(code: &str) -> Option<&'static MetricConversion> {
    METRIC_CONVERSIONS
        .iter()
        .find(|c| c.code == code || c.label == code)
}

pub fn find_error(code: &str) -> Option<&'static ErrorSpec> {
    ERROR_SPECS.iter().find(|e| e.code == code)
}

pub fn find_indicator(id: &str) -> Option<&'static StatusIndicatorSpec> {
    STATUS_INDICATORS.iter().find(|i| i.id == id)
}

pub fn hardware_check_key_ids() -> Vec<&'static str> {
    KEYS.iter()
        .filter(|k| k.needs_hardware_check)
        .map(|k| k.key_id)
        .collect()
}
