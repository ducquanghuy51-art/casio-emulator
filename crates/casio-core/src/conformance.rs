//! Shared JSON command & conformance dispatch facade used identically across
//! Native (`casio-cli`, `casio-ffi`) and WebAssembly (`casio-wasm`).

use std::collections::BTreeMap;

use crate::json::{JsonValue, parse_json};
use crate::kernel::arithmetic_ext::{dec_to_dms, format_prime_factors, prime_factorize};
use crate::kernel::dec24::Dec24;
use crate::modes::m01_calculate::{
    CalcEvalOutput, SpecialOutput, eval_calc, eval_expression, eval_solve,
};
use crate::ssot::{
    ERROR_SPECS, KEYS, METRIC_CONVERSIONS, MODES, OPTN_MODE_COUNT, SCIENTIFIC_CONSTANTS,
    SETUP_ITEM_COUNT, SETUP_PAGE_COUNT, SSOT_MODEL, STATUS_INDICATORS,
};
use crate::state::{MachineState, ResetKind, StoredScalar};
use crate::types::{CalcMode, CasioError, CasioErrorCode, VarSlot};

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

    /// Executes a single conformance test case object (`tests/conformance/schema.json`)
    /// and returns a `JsonValue` matching `ConformanceActualResult`.
    pub fn execute_conformance_case(&mut self, tc: &JsonValue) -> JsonValue {
        if let Some(mem_init) = tc.get("memoryInit").and_then(JsonValue::as_object) {
            for (k, v) in mem_init {
                if let Some(num_str) = json_scalar_to_string(v) {
                    if k == "M" {
                        self.state.memory.independent_m = StoredScalar::real(num_str);
                    } else if k == "Ans" {
                        self.state.memory.ans = StoredScalar::real(num_str);
                    } else if k == "PreAns" {
                        self.state.memory.pre_ans = StoredScalar::real(num_str);
                    } else if let Some(slot) = VarSlot::parse(k) {
                        self.state.memory.set_var(slot, StoredScalar::real(num_str));
                    }
                }
            }
        }

        let Some(input) = tc.get("input") else {
            return error_value(CasioErrorCode::ArgumentError, "missing 'input' object");
        };

        let res = match self.state.mode {
            CalcMode::Calculate => self.execute_calculate_input(input),
            // Allow M2 stack-limit verification in Complex mode (STK-002 in Suite 12)
            CalcMode::Complex => {
                if let Some(expr) = input.get("expression").and_then(JsonValue::as_str) {
                    eval_expression(&mut self.state, expr, None).map(|o| self.calc_output_to_json(o))
                } else {
                    Err(CasioError::with_detail(
                        CasioErrorCode::SyntaxError,
                        "Complex mode arrives in M3",
                    ))
                }
            }
            other => Err(CasioError::with_detail(
                CasioErrorCode::SyntaxError,
                format!("mode '{}' arrives in M3–M4", other.conformance_name()),
            )),
        };

        match res {
            Ok(v) => v,
            Err(e) => error_value(e.code, &e.to_string()),
        }
    }

    fn execute_calculate_input(&mut self, input: &JsonValue) -> Result<JsonValue, CasioError> {
        let action = input.get("action").and_then(JsonValue::as_str);
        match action {
            Some("fact") => {
                let raw_val = input.get("value").ok_or_else(|| {
                    CasioError::with_detail(CasioErrorCode::ArgumentError, "missing 'value'")
                })?;
                let n = raw_val
                    .as_i64()
                    .ok_or_else(|| CasioError::new(CasioErrorCode::MathError))?;
                if n < 2 {
                    return Err(CasioError::new(CasioErrorCode::MathError));
                }
                let factors = prime_factorize(n as u64)?;
                let disp = format_prime_factors(&factors, false);
                let mut map = BTreeMap::new();
                map.insert("status".to_string(), JsonValue::String("ok".to_string()));
                map.insert("display".to_string(), JsonValue::String(disp));
                map.insert("decimal".to_string(), JsonValue::Number(n as f64));
                Ok(JsonValue::Object(map))
            }
            Some("toSexagesimal") => {
                let raw_val = input.get("value").ok_or_else(|| {
                    CasioError::with_detail(CasioErrorCode::ArgumentError, "missing 'value'")
                })?;
                let s = json_scalar_to_string(raw_val)
                    .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
                let d = Dec24::parse_str(&s)?;
                let dms = dec_to_dms(d)?.format_casio();
                let mut map = BTreeMap::new();
                map.insert("status".to_string(), JsonValue::String("ok".to_string()));
                map.insert("display".to_string(), JsonValue::String(dms));
                map.insert("decimal".to_string(), JsonValue::Number(d.to_f64()));
                Ok(JsonValue::Object(map))
            }
            Some("calc") => {
                let expr = input
                    .get("expression")
                    .and_then(JsonValue::as_str)
                    .ok_or_else(|| {
                        CasioError::with_detail(CasioErrorCode::ArgumentError, "missing 'expression'")
                    })?;
                let mut vars = Vec::new();
                if let Some(vmap) = input.get("vars").and_then(JsonValue::as_object) {
                    for (k, v) in vmap {
                        let slot = VarSlot::parse(k).ok_or_else(|| {
                            CasioError::with_detail(
                                CasioErrorCode::ArgumentError,
                                format!("unknown variable '{k}'"),
                            )
                        })?;
                        let s = json_scalar_to_string(v)
                            .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
                        vars.push((slot, Dec24::parse_str(&s)?));
                    }
                }
                let out = eval_calc(&mut self.state, expr, &vars)?;
                Ok(self.calc_output_to_json(out))
            }
            Some("solve") => {
                let eq = input
                    .get("equation")
                    .and_then(JsonValue::as_str)
                    .ok_or_else(|| {
                        CasioError::with_detail(CasioErrorCode::ArgumentError, "missing 'equation'")
                    })?;
                let target = input
                    .get("target")
                    .and_then(JsonValue::as_str)
                    .and_then(VarSlot::parse);
                let mut seeds = Vec::new();
                if let Some(smap) = input.get("seed").and_then(JsonValue::as_object) {
                    for (k, v) in smap {
                        if let Some(slot) = VarSlot::parse(k)
                            && let Some(s) = json_scalar_to_string(v)
                        {
                            seeds.push((slot, Dec24::parse_str(&s)?));
                        }
                    }
                }
                let out = eval_solve(&mut self.state, eq, target, &seeds)?;
                Ok(self.calc_output_to_json(out))
            }
            Some("sequence") => {
                let mut last_out: Option<CalcEvalOutput> = None;
                if let Some(exprs) = input.get("expressions").and_then(JsonValue::as_array) {
                    for item in exprs {
                        let expr = item
                            .as_str()
                            .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
                        last_out = Some(eval_expression(&mut self.state, expr, None)?);
                    }
                } else if let Some(steps) = input.get("steps").and_then(JsonValue::as_array) {
                    for step in steps {
                        let op = step
                            .get("op")
                            .and_then(JsonValue::as_str)
                            .unwrap_or("eval");
                        let expr = step
                            .get("expression")
                            .and_then(JsonValue::as_str)
                            .unwrap_or("0");
                        let out = eval_expression(&mut self.state, expr, None)?;
                        let cur_m = Dec24::parse_str(&self.state.memory.independent_m.re)
                            .unwrap_or(Dec24::ZERO);
                        match op {
                            "mplus" => {
                                let next_m = cur_m.add(out.value.dec)?.round_casio_15()?;
                                self.state.memory.independent_m =
                                    StoredScalar::real(next_m.to_plain_string(15));
                            }
                            "mminus" => {
                                let next_m = cur_m.sub(out.value.dec)?.round_casio_15()?;
                                self.state.memory.independent_m =
                                    StoredScalar::real(next_m.to_plain_string(15));
                            }
                            "sto" => {
                                if let Some(var_name) = step.get("var").and_then(JsonValue::as_str)
                                    && let Some(slot) = VarSlot::parse(var_name)
                                {
                                    self.state.memory.set_var(
                                        slot,
                                        StoredScalar::real(out.value.dec.to_plain_string(15)),
                                    );
                                }
                            }
                            _ => {}
                        }
                        last_out = Some(out);
                    }
                } else {
                    return Err(CasioError::with_detail(
                        CasioErrorCode::ArgumentError,
                        "sequence requires 'expressions' or 'steps'",
                    ));
                }
                let out = last_out.ok_or_else(|| CasioError::new(CasioErrorCode::SyntaxError))?;
                Ok(self.calc_output_to_json(out))
            }
            None => {
                let expr = input
                    .get("expression")
                    .and_then(JsonValue::as_str)
                    .ok_or_else(|| {
                        CasioError::with_detail(CasioErrorCode::ArgumentError, "missing 'expression'")
                    })?;
                let sd_toggles = input
                    .get("sdToggles")
                    .and_then(JsonValue::as_i64)
                    .and_then(|v| usize::try_from(v).ok());
                let out = eval_expression(&mut self.state, expr, sd_toggles)?;
                Ok(self.calc_output_to_json(out))
            }
            Some(other) => Err(CasioError::with_detail(
                CasioErrorCode::ArgumentError,
                format!("unknown Calculate action '{other}'"),
            )),
        }
    }

    fn calc_output_to_json(&self, out: CalcEvalOutput) -> JsonValue {
        let mut map = BTreeMap::new();
        map.insert("status".to_string(), JsonValue::String("ok".to_string()));
        map.insert("display".to_string(), JsonValue::String(out.display));
        map.insert(
            "decimal".to_string(),
            JsonValue::Number(out.value.dec.to_f64()),
        );
        if let Some(ex) = out.exact {
            map.insert("exact".to_string(), JsonValue::String(ex));
        }
        if let Some(toggles) = out.toggled_displays {
            map.insert(
                "toggledDisplays".to_string(),
                JsonValue::Array(toggles.into_iter().map(JsonValue::String).collect()),
            );
        }
        if let Some(sp) = out.special {
            let mut outputs = BTreeMap::new();
            match sp {
                SpecialOutput::DivRem {
                    quotient,
                    remainder,
                } => {
                    outputs.insert("quotient".to_string(), JsonValue::Number(quotient as f64));
                    outputs.insert("remainder".to_string(), JsonValue::Number(remainder as f64));
                }
                SpecialOutput::Pol { r, theta } => {
                    outputs.insert("r".to_string(), JsonValue::Number(r.to_f64()));
                    outputs.insert("theta".to_string(), JsonValue::Number(theta.to_f64()));
                }
                SpecialOutput::Rec { x, y } => {
                    outputs.insert("x".to_string(), JsonValue::Number(x.to_f64()));
                    outputs.insert("y".to_string(), JsonValue::Number(y.to_f64()));
                }
                SpecialOutput::MultiSteps(steps) => {
                    outputs.insert(
                        "steps".to_string(),
                        JsonValue::Array(
                            steps
                                .into_iter()
                                .map(|d| JsonValue::Number(d.to_f64()))
                                .collect(),
                        ),
                    );
                }
                SpecialOutput::Solve {
                    var_name,
                    root,
                    residual,
                } => {
                    outputs.insert(var_name, JsonValue::Number(root.to_f64()));
                    outputs.insert("residual".to_string(), JsonValue::Number(residual.to_f64()));
                }
                SpecialOutput::Sexagesimal(_) => {}
            }
            if !outputs.is_empty() {
                map.insert("outputs".to_string(), JsonValue::Object(outputs));
            }
        }
        map.insert("memory".to_string(), self.memory_snapshot_json());
        JsonValue::Object(map)
    }

    fn memory_snapshot_json(&self) -> JsonValue {
        let mut mem = BTreeMap::new();
        let insert_num = |m: &mut BTreeMap<String, JsonValue>, key: &str, raw: &str| {
            let n = Dec24::parse_str(raw).map_or(0.0, Dec24::to_f64);
            m.insert(key.to_string(), JsonValue::Number(n));
        };
        insert_num(&mut mem, "Ans", &self.state.memory.ans.re);
        insert_num(&mut mem, "PreAns", &self.state.memory.pre_ans.re);
        insert_num(&mut mem, "M", &self.state.memory.independent_m.re);
        for slot in [
            VarSlot::A,
            VarSlot::B,
            VarSlot::C,
            VarSlot::D,
            VarSlot::E,
            VarSlot::F,
            VarSlot::X,
            VarSlot::Y,
            VarSlot::Z,
        ] {
            insert_num(&mut mem, slot.name(), &self.state.memory.get_var(slot).re);
        }
        JsonValue::Object(mem)
    }

    /// Dispatches a JSON command string and returns a JSON response string.
    /// Guaranteed panic-free for all inputs (including malformed JSON).
    pub fn dispatch_json(&mut self, req_json: &str) -> String {
        let parsed = match parse_json(req_json) {
            Ok(v) => v,
            Err(e) => return error_value(CasioErrorCode::SyntaxError, &e.to_string()).to_json_string(),
        };

        let Some(cmd) = parsed.get("cmd").and_then(JsonValue::as_str) else {
            return error_value(CasioErrorCode::ArgumentError, "missing string field 'cmd'")
                .to_json_string();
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
                    Err(e) => error_value(e.code, &e.to_string()).to_json_string(),
                },
                None => {
                    error_value(CasioErrorCode::ArgumentError, "missing 'setup' object").to_json_string()
                }
            },
            "set_mode" => match parsed.get("mode").and_then(JsonValue::as_str) {
                Some(mode_name) => match self.set_mode(mode_name) {
                    Ok(()) => self.state_snapshot_json(),
                    Err(e) => error_value(e.code, &e.to_string()).to_json_string(),
                },
                None => {
                    error_value(CasioErrorCode::ArgumentError, "missing 'mode' string").to_json_string()
                }
            },
            "get_state" => self.state_snapshot_json(),
            "execute_conformance" => match parsed.get("testCase") {
                Some(tc) => self.execute_conformance_case(tc).to_json_string(),
                None => error_value(CasioErrorCode::ArgumentError, "missing 'testCase' object")
                    .to_json_string(),
            },
            other => error_value(
                CasioErrorCode::ArgumentError,
                &format!("unknown command '{other}'"),
            )
            .to_json_string(),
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

fn json_scalar_to_string(v: &JsonValue) -> Option<String> {
    match v {
        JsonValue::Number(n) if n.is_finite() => Some(format!("{n}")),
        JsonValue::String(s) => Some(s.clone()),
        _ => None,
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

fn error_value(code: CasioErrorCode, detail: &str) -> JsonValue {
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
    JsonValue::Object(map)
}
