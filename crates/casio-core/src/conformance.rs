//! Shared JSON command & conformance dispatch facade used identically across
//! Native (`casio-cli`, `casio-ffi`) and WebAssembly (`casio-wasm`).

use std::collections::BTreeMap;

use crate::json::{JsonValue, parse_json};
use crate::ssot::{
    ERROR_SPECS, KEYS, METRIC_CONVERSIONS, MODES, OPTN_MODE_COUNT, SCIENTIFIC_CONSTANTS,
    SETUP_ITEM_COUNT, SETUP_PAGE_COUNT, SSOT_MODEL, STATUS_INDICATORS,
};
use crate::state::{MachineState, ResetKind};
use crate::types::{CalcMode, CasioError, CasioErrorCode};

#[derive(Debug, Default)]
pub struct ConformanceSession {
    pub state: MachineState,
}

impl ConformanceSession {
    pub fn new() -> Self {
        Self {
            state: MachineState::new(),
        }
    }

    pub fn reset_all(&mut self) {
        self.state.reset(ResetKind::InitializeAll);
    }

    pub fn apply_setup(&mut self, setup: &JsonValue) -> Result<(), CasioError> {
        self.state.setup.apply_json(setup)
    }

    pub fn set_mode(&mut self, mode_name: &str) -> Result<(), CasioError> {
        let mode = CalcMode::parse(mode_name).ok_or_else(|| {
            CasioError::with_detail(
                CasioErrorCode::ArgumentError,
                format!("unknown mode '{mode_name}'"),
            )
        })?;
        self.state.switch_mode(mode);
        Ok(())
    }

    /// Dispatches a JSON command string and returns a JSON response string.
    /// Guaranteed panic-free for all inputs (including malformed JSON).
    pub fn dispatch_json(&mut self, req_json: &str) -> String {
        let parsed = match parse_json(req_json) {
            Ok(v) => v,
            Err(e) => return error_json(CasioErrorCode::SyntaxError, &e.to_string()),
        };

        let Some(cmd) = parsed.get("cmd").and_then(JsonValue::as_str) else {
            return error_json(CasioErrorCode::ArgumentError, "missing string field 'cmd'");
        };

        match cmd {
            "ping" => ok_object([
                ("model", JsonValue::String(SSOT_MODEL.to_string())),
                (
                    "version",
                    JsonValue::String(crate::ENGINE_VERSION.to_string()),
                ),
            ]),
            "ssot_summary" => ok_object([
                ("model", JsonValue::String(SSOT_MODEL.to_string())),
                ("keys", JsonValue::Number(KEYS.len() as f64)),
                ("modes", JsonValue::Number(MODES.len() as f64)),
                (
                    "constants",
                    JsonValue::Number(SCIENTIFIC_CONSTANTS.len() as f64),
                ),
                (
                    "conversions",
                    JsonValue::Number(METRIC_CONVERSIONS.len() as f64),
                ),
                ("errors", JsonValue::Number(ERROR_SPECS.len() as f64)),
                (
                    "indicators",
                    JsonValue::Number(STATUS_INDICATORS.len() as f64),
                ),
                ("setup_pages", JsonValue::Number(SETUP_PAGE_COUNT as f64)),
                ("setup_items", JsonValue::Number(SETUP_ITEM_COUNT as f64)),
                ("optn_modes", JsonValue::Number(OPTN_MODE_COUNT as f64)),
            ]),
            "reset_all" => {
                self.reset_all();
                self.state_snapshot_json()
            }
            "apply_setup" => match parsed.get("setup") {
                Some(setup_obj) => match self.apply_setup(setup_obj) {
                    Ok(()) => self.state_snapshot_json(),
                    Err(e) => error_json(e.code, &e.to_string()),
                },
                None => error_json(CasioErrorCode::ArgumentError, "missing 'setup' object"),
            },
            "set_mode" => match parsed.get("mode").and_then(JsonValue::as_str) {
                Some(mode_name) => match self.set_mode(mode_name) {
                    Ok(()) => self.state_snapshot_json(),
                    Err(e) => error_json(e.code, &e.to_string()),
                },
                None => error_json(CasioErrorCode::ArgumentError, "missing 'mode' string"),
            },
            "get_state" => self.state_snapshot_json(),
            "execute_conformance" => error_json(
                CasioErrorCode::SyntaxError,
                "execute_conformance engine arrives in Milestones M1–M4",
            ),
            other => error_json(
                CasioErrorCode::ArgumentError,
                &format!("unknown command '{other}'"),
            ),
        }
    }

    fn state_snapshot_json(&self) -> String {
        let indicators = self
            .state
            .active_indicators()
            .into_iter()
            .map(|id| JsonValue::String(id.ssot_id().to_string()))
            .collect();
        ok_object([
            (
                "mode",
                JsonValue::String(self.state.mode.conformance_name().to_string()),
            ),
            (
                "mode_id",
                JsonValue::String(self.state.mode.mode_id().to_string()),
            ),
            (
                "angle_unit",
                JsonValue::String(self.state.setup.angle_unit.as_str().to_string()),
            ),
            (
                "input_output",
                JsonValue::String(self.state.setup.input_output.as_str().to_string()),
            ),
            ("indicators", JsonValue::Array(indicators)),
        ])
    }
}

fn ok_object<const N: usize>(entries: [(&str, JsonValue); N]) -> String {
    let mut map = BTreeMap::new();
    map.insert("status".to_string(), JsonValue::String("ok".to_string()));
    for (k, v) in entries {
        map.insert(k.to_string(), v);
    }
    JsonValue::Object(map).to_json_string()
}

fn error_json(code: CasioErrorCode, detail: &str) -> String {
    let mut map = BTreeMap::new();
    map.insert("status".to_string(), JsonValue::String("error".to_string()));
    map.insert(
        "errorCode".to_string(),
        JsonValue::String(code.as_str().to_string()),
    );
    map.insert(
        "detail".to_string(),
        JsonValue::String(detail.to_string()),
    );
    JsonValue::Object(map).to_json_string()
}
