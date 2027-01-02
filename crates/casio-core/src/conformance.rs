//! Shared JSON command & conformance dispatch facade used identically across
//! Native (`casio-cli`, `casio-ffi`) and WebAssembly (`casio-wasm`).

use std::collections::BTreeMap;

use crate::controller::CalcEngine;
use crate::json::{JsonValue, parse_json};
use crate::kernel::arithmetic_ext::{dec_to_dms, format_prime_factors, prime_factorize};
use crate::kernel::dec24::Dec24;
use crate::modes::m01_calculate::{
    CalcEvalOutput, SpecialOutput, eval_calc, eval_expression, eval_solve,
};
use crate::modes::m02_complex::{ComplexDisplayKind, ComplexEvalOutput, eval_complex_expression};
use crate::modes::m03_base_n::eval_base_n_expression;
use crate::modes::m04_matrix::{MatEvalValue, eval_matrix_expression};
use crate::modes::m05_vector::{VctEvalValue, eval_vector_expression};
use crate::modes::m06_statistics::{StatType, compute_one_var, compute_regression};
use crate::modes::m07_distribution::{
    DistType, MAX_DIST_LIST_LEN, binomial_cd, binomial_pd, inverse_normal, normal_cd, normal_pd,
    poisson_cd, poisson_pd,
};
use crate::modes::m08_table::{TableCell, generate_table};
use crate::modes::m09_equation_func::{SimulSolution, solve_polynomial, solve_simul};
use crate::modes::m10_inequality::{IneqOp, solve_inequality};
use crate::modes::m11_verify::eval_verify_expression;
use crate::modes::m12_ratio::{RatioType, solve_ratio};
use crate::ssot::{
    ERROR_SPECS, KEYS, METRIC_CONVERSIONS, MODES, OPTN_MODE_COUNT, SCIENTIFIC_CONSTANTS,
    SETUP_ITEM_COUNT, SETUP_PAGE_COUNT, SSOT_MODEL, STATUS_INDICATORS,
};
use crate::state::{MachineState, MatrixData, ResetKind, SetupState, StoredScalar, VectorData};
use crate::types::{BaseNRadix, CalcMode, CasioError, CasioErrorCode, MatSlot, ScreenView, VarSlot, VctSlot};

#[derive(Debug, Default)]
pub struct ConformanceSession {
    pub state: MachineState,
    pub engine: CalcEngine,
}

impl ConformanceSession {
    pub fn new() -> Self {
        Self {
            state: MachineState::new(),
            engine: CalcEngine::new(),
        }
    }

    pub fn reset_all(&mut self) {
        self.state.reset(ResetKind::InitializeAll);
        self.engine.reset_all();
    }

    pub fn apply_setup(&mut self, setup: &JsonValue) -> Result<(), CasioError> {
        self.state.setup.apply_json(setup)?;
        self.engine.apply_setup(setup)
    }

    pub fn set_mode(&mut self, mode_name: &str) -> Result<(), CasioError> {
        let mode = CalcMode::parse(mode_name).ok_or_else(|| {
            CasioError::with_detail(
                CasioErrorCode::ArgumentError,
                format!("unknown mode '{mode_name}'"),
            )
        })?;
        self.state.switch_mode(mode);
        self.engine.set_mode_direct(mode);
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
            CalcMode::Complex => self.execute_complex_input(input),
            CalcMode::BaseN => self.execute_base_n_input(input),
            CalcMode::Matrix => self.execute_matrix_input(input),
            CalcMode::Vector => self.execute_vector_input(input),
            CalcMode::Statistics => self.execute_statistics_input(input),
            CalcMode::Distribution => self.execute_distribution_input(input),
            CalcMode::Table => self.execute_table_input(input),
            CalcMode::Equation => self.execute_equation_input(input),
            CalcMode::Inequality => self.execute_inequality_input(input),
            CalcMode::Verify => self.execute_verify_input(input),
            CalcMode::Ratio => self.execute_ratio_input(input),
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
                        let cur_m = self.state.memory.independent_m.re;
                        match op {
                            "mplus" => {
                                let next_m = cur_m.add(out.value.dec)?.round_casio_15()?;
                                self.state.memory.independent_m = StoredScalar::from_dec(next_m);
                            }
                            "mminus" => {
                                let next_m = cur_m.sub(out.value.dec)?.round_casio_15()?;
                                self.state.memory.independent_m = StoredScalar::from_dec(next_m);
                            }
                            "sto" => {
                                if let Some(var_name) = step.get("var").and_then(JsonValue::as_str)
                                    && let Some(slot) = VarSlot::parse(var_name)
                                {
                                    self.state
                                        .memory
                                        .set_var(slot, StoredScalar::from_dec(out.value.dec));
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

    fn execute_complex_input(&mut self, input: &JsonValue) -> Result<JsonValue, CasioError> {
        let action = input.get("action").and_then(JsonValue::as_str);
        match action {
            Some("batch") => {
                let exprs = input
                    .get("expressions")
                    .and_then(JsonValue::as_array)
                    .ok_or_else(|| {
                        CasioError::with_detail(
                            CasioErrorCode::ArgumentError,
                            "Complex batch requires 'expressions' array",
                        )
                    })?;
                let mut outputs = BTreeMap::new();
                let mut last_display = String::new();
                for item in exprs {
                    let expr = item
                        .as_str()
                        .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
                    let out = eval_complex_expression(&mut self.state, expr)?;
                    last_display = out.display.clone();
                    let trimmed = expr.trim();
                    if trimmed.starts_with("Conjg(") {
                        let mut cobj = BTreeMap::new();
                        cobj.insert("re".to_string(), JsonValue::Number(out.value.re.to_f64()));
                        cobj.insert("im".to_string(), JsonValue::Number(out.value.im.to_f64()));
                        outputs.insert("conjg".to_string(), JsonValue::Object(cobj));
                    } else if trimmed.starts_with("ReP(") {
                        outputs.insert("rep".to_string(), JsonValue::Number(out.value.re.to_f64()));
                    } else if trimmed.starts_with("ImP(") {
                        outputs.insert("imp".to_string(), JsonValue::Number(out.value.re.to_f64()));
                    } else if trimmed.starts_with("Abs(") {
                        outputs.insert("abs".to_string(), JsonValue::Number(out.value.re.to_f64()));
                    } else if trimmed.starts_with("Arg(") {
                        outputs.insert("arg".to_string(), JsonValue::Number(out.value.re.to_f64()));
                    }
                }
                let mut map = BTreeMap::new();
                map.insert("status".to_string(), JsonValue::String("ok".to_string()));
                map.insert("display".to_string(), JsonValue::String(last_display));
                map.insert("outputs".to_string(), JsonValue::Object(outputs));
                map.insert("memory".to_string(), self.memory_snapshot_json());
                Ok(JsonValue::Object(map))
            }
            None => {
                let expr = input
                    .get("expression")
                    .and_then(JsonValue::as_str)
                    .ok_or_else(|| {
                        CasioError::with_detail(
                            CasioErrorCode::ArgumentError,
                            "missing 'expression'",
                        )
                    })?;
                let out = eval_complex_expression(&mut self.state, expr)?;
                Ok(self.complex_output_to_json(out))
            }
            Some(other) => Err(CasioError::with_detail(
                CasioErrorCode::ArgumentError,
                format!("unknown Complex action '{other}'"),
            )),
        }
    }

    fn complex_output_to_json(&self, out: ComplexEvalOutput) -> JsonValue {
        let mut map = BTreeMap::new();
        map.insert("status".to_string(), JsonValue::String("ok".to_string()));
        map.insert("display".to_string(), JsonValue::String(out.display));
        map.insert(
            "decimal".to_string(),
            JsonValue::Number(out.value.re.to_f64()),
        );
        let mut outputs = BTreeMap::new();
        match out.kind {
            ComplexDisplayKind::Rectangular { re, im } => {
                outputs.insert("re".to_string(), JsonValue::Number(re.to_f64()));
                outputs.insert("im".to_string(), JsonValue::Number(im.to_f64()));
            }
            ComplexDisplayKind::Polar { r, theta } => {
                outputs.insert("r".to_string(), JsonValue::Number(r.to_f64()));
                outputs.insert("theta".to_string(), JsonValue::Number(theta.to_f64()));
            }
        }
        map.insert("outputs".to_string(), JsonValue::Object(outputs));
        map.insert("memory".to_string(), self.memory_snapshot_json());
        JsonValue::Object(map)
    }

    fn execute_base_n_input(&mut self, input: &JsonValue) -> Result<JsonValue, CasioError> {
        let base_str = input
            .get("base")
            .and_then(JsonValue::as_str)
            .unwrap_or("DEC");
        let active_radix = BaseNRadix::parse(base_str).ok_or_else(|| {
            CasioError::with_detail(
                CasioErrorCode::ArgumentError,
                format!("unknown Base-N radix '{base_str}'"),
            )
        })?;
        let convert_to = match input.get("convertTo").and_then(JsonValue::as_str) {
            Some(s) => Some(BaseNRadix::parse(s).ok_or_else(|| {
                CasioError::with_detail(
                    CasioErrorCode::ArgumentError,
                    format!("unknown Base-N convertTo radix '{s}'"),
                )
            })?),
            None => None,
        };
        let expr = input
            .get("expression")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| {
                CasioError::with_detail(CasioErrorCode::ArgumentError, "missing 'expression'")
            })?;
        let out = eval_base_n_expression(&mut self.state, expr, active_radix, convert_to)?;
        let mut outputs = BTreeMap::new();
        outputs.insert("DEC".to_string(), JsonValue::Number(f64::from(out.dec)));
        outputs.insert("HEX".to_string(), JsonValue::String(out.hex));
        outputs.insert("OCT".to_string(), JsonValue::String(out.oct));
        outputs.insert("BIN".to_string(), JsonValue::String(out.bin));

        let mut map = BTreeMap::new();
        map.insert("status".to_string(), JsonValue::String("ok".to_string()));
        map.insert("display".to_string(), JsonValue::String(out.display));
        map.insert(
            "decimal".to_string(),
            JsonValue::Number(f64::from(out.value)),
        );
        map.insert("outputs".to_string(), JsonValue::Object(outputs));
        Ok(JsonValue::Object(map))
    }

    fn execute_matrix_input(&mut self, input: &JsonValue) -> Result<JsonValue, CasioError> {
        if let Some(mats) = input.get("matrices").and_then(JsonValue::as_object) {
            for (name, val) in mats {
                let slot = MatSlot::parse(name).ok_or_else(|| {
                    CasioError::with_detail(
                        CasioErrorCode::ArgumentError,
                        format!("unknown matrix slot '{name}'"),
                    )
                })?;
                let md = parse_json_matrix(val)?;
                self.state.memory.set_matrix(slot, md);
            }
        }
        let expr = input
            .get("expression")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| {
                CasioError::with_detail(CasioErrorCode::ArgumentError, "missing 'expression'")
            })?;
        let out = eval_matrix_expression(&mut self.state, expr)?;
        let mut map = BTreeMap::new();
        map.insert("status".to_string(), JsonValue::String("ok".to_string()));
        map.insert("display".to_string(), JsonValue::String(out.display));
        match out.value {
            MatEvalValue::Matrix(m) => {
                let mut outputs = BTreeMap::new();
                outputs.insert("matrix".to_string(), matrix_f64_to_json(m.to_rows_f64()));
                map.insert("outputs".to_string(), JsonValue::Object(outputs));
            }
            MatEvalValue::Scalar(s) => {
                map.insert("decimal".to_string(), JsonValue::Number(s.to_f64()));
            }
        }
        map.insert("memory".to_string(), self.memory_snapshot_json());
        Ok(JsonValue::Object(map))
    }

    fn execute_vector_input(&mut self, input: &JsonValue) -> Result<JsonValue, CasioError> {
        if let Some(vcts) = input.get("vectors").and_then(JsonValue::as_object) {
            for (name, val) in vcts {
                let slot = VctSlot::parse(name).ok_or_else(|| {
                    CasioError::with_detail(
                        CasioErrorCode::ArgumentError,
                        format!("unknown vector slot '{name}'"),
                    )
                })?;
                let vd = parse_json_vector(val)?;
                self.state.memory.set_vector(slot, vd);
            }
        }
        let action = input.get("action").and_then(JsonValue::as_str);
        match action {
            Some("batch") => {
                let exprs = input
                    .get("expressions")
                    .and_then(JsonValue::as_array)
                    .ok_or_else(|| {
                        CasioError::with_detail(
                            CasioErrorCode::ArgumentError,
                            "Vector batch requires 'expressions' array",
                        )
                    })?;
                let mut outputs = BTreeMap::new();
                let mut last_display = String::new();
                for item in exprs {
                    let expr = item
                        .as_str()
                        .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
                    let out = eval_vector_expression(&mut self.state, expr)?;
                    last_display = out.display.clone();
                    let trimmed = expr.trim();
                    if trimmed.contains('•') {
                        if let VctEvalValue::Scalar(s) = out.value {
                            outputs.insert("dot".to_string(), JsonValue::Number(s.to_f64()));
                        }
                    } else if trimmed.starts_with("Angle(") {
                        if let VctEvalValue::Scalar(s) = out.value {
                            outputs.insert("angle".to_string(), JsonValue::Number(s.to_f64()));
                        }
                    } else if trimmed.starts_with("UnitV(") {
                        if let VctEvalValue::Vector(v) = out.value {
                            outputs
                                .insert("unitV".to_string(), vector_f64_to_json(v.to_vec_f64()));
                        }
                    } else if trimmed.starts_with("Abs(")
                        && let VctEvalValue::Scalar(s) = out.value
                    {
                        outputs.insert("abs".to_string(), JsonValue::Number(s.to_f64()));
                    }
                }
                let mut map = BTreeMap::new();
                map.insert("status".to_string(), JsonValue::String("ok".to_string()));
                map.insert("display".to_string(), JsonValue::String(last_display));
                map.insert("outputs".to_string(), JsonValue::Object(outputs));
                map.insert("memory".to_string(), self.memory_snapshot_json());
                Ok(JsonValue::Object(map))
            }
            None => {
                let expr = input
                    .get("expression")
                    .and_then(JsonValue::as_str)
                    .ok_or_else(|| {
                        CasioError::with_detail(
                            CasioErrorCode::ArgumentError,
                            "missing 'expression'",
                        )
                    })?;
                let out = eval_vector_expression(&mut self.state, expr)?;
                let mut map = BTreeMap::new();
                map.insert("status".to_string(), JsonValue::String("ok".to_string()));
                map.insert("display".to_string(), JsonValue::String(out.display));
                match out.value {
                    VctEvalValue::Vector(v) => {
                        let mut outputs = BTreeMap::new();
                        outputs.insert("vector".to_string(), vector_f64_to_json(v.to_vec_f64()));
                        map.insert("outputs".to_string(), JsonValue::Object(outputs));
                    }
                    VctEvalValue::Scalar(s) => {
                        map.insert("decimal".to_string(), JsonValue::Number(s.to_f64()));
                    }
                }
                map.insert("memory".to_string(), self.memory_snapshot_json());
                Ok(JsonValue::Object(map))
            }
            Some(other) => Err(CasioError::with_detail(
                CasioErrorCode::ArgumentError,
                format!("unknown Vector action '{other}'"),
            )),
        }
    }

    fn execute_statistics_input(&mut self, input: &JsonValue) -> Result<JsonValue, CasioError> {
        let stat_str = input
            .get("statType")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| CasioError::with_detail(CasioErrorCode::ArgumentError, "missing 'statType'"))?;
        let stat_type = StatType::parse(stat_str).ok_or_else(|| {
            CasioError::with_detail(
                CasioErrorCode::ArgumentError,
                format!("unknown statType '{stat_str}'"),
            )
        })?;
        let xs = json_dec_array(input, "x")?;
        let freqs = match input.get("freq") {
            Some(v) => Some(json_value_to_dec_vec(v)?),
            None => None,
        };
        let freq_on = self.state.setup.stat_freq || freqs.is_some();

        let mut outputs = BTreeMap::new();
        if stat_type == StatType::OneVar {
            let st = compute_one_var(&xs, freqs.as_deref(), freq_on)?;
            outputs.insert("n".to_string(), JsonValue::Number(st.n.to_f64()));
            outputs.insert("sumX".to_string(), JsonValue::Number(st.sum_x.to_f64()));
            outputs.insert("sumX2".to_string(), JsonValue::Number(st.sum_x2.to_f64()));
            outputs.insert("meanX".to_string(), JsonValue::Number(st.mean_x.to_f64()));
            outputs.insert("sigma2X".to_string(), JsonValue::Number(st.sigma2_x.to_f64()));
            outputs.insert("sigmaX".to_string(), JsonValue::Number(st.sigma_x.to_f64()));
            if let Some(s2) = st.s2_x {
                outputs.insert("s2X".to_string(), JsonValue::Number(s2.to_f64()));
            }
            if let Some(s) = st.s_x {
                outputs.insert("sX".to_string(), JsonValue::Number(s.to_f64()));
            }
            outputs.insert("minX".to_string(), JsonValue::Number(st.min_x.to_f64()));
            if let Some(q1) = st.q1 {
                outputs.insert("Q1".to_string(), JsonValue::Number(q1.to_f64()));
            }
            if let Some(med) = st.med {
                outputs.insert("Med".to_string(), JsonValue::Number(med.to_f64()));
            }
            if let Some(q3) = st.q3 {
                outputs.insert("Q3".to_string(), JsonValue::Number(q3.to_f64()));
            }
            outputs.insert("maxX".to_string(), JsonValue::Number(st.max_x.to_f64()));
        } else {
            let ys = json_dec_array(input, "y")?;
            let est_y = json_opt_dec_field(input, "estimateYAt")?;
            let est_x = json_opt_dec_field(input, "estimateXAt")?;
            let reg = compute_regression(
                stat_type,
                &xs,
                &ys,
                freqs.as_deref(),
                freq_on,
                est_y,
                est_x,
            )?;
            outputs.insert("a".to_string(), JsonValue::Number(reg.a.to_f64()));
            outputs.insert("b".to_string(), JsonValue::Number(reg.b.to_f64()));
            if let Some(c) = reg.c {
                outputs.insert("c".to_string(), JsonValue::Number(c.to_f64()));
            }
            if let Some(r) = reg.r {
                outputs.insert("r".to_string(), JsonValue::Number(r.to_f64()));
            }
            if let Some(yh) = reg.y_hat {
                outputs.insert("yHat".to_string(), JsonValue::Number(yh.to_f64()));
            }
            if let Some(xh) = reg.x_hat {
                outputs.insert("xHat".to_string(), JsonValue::Number(xh.to_f64()));
            }
            if let Some(xh2) = reg.x_hat2 {
                outputs.insert("xHat2".to_string(), JsonValue::Number(xh2.to_f64()));
            }
        }

        let mut map = BTreeMap::new();
        map.insert("status".to_string(), JsonValue::String("ok".to_string()));
        map.insert("outputs".to_string(), JsonValue::Object(outputs));
        Ok(JsonValue::Object(map))
    }

    fn execute_distribution_input(&mut self, input: &JsonValue) -> Result<JsonValue, CasioError> {
        let dist_str = input
            .get("distType")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| CasioError::with_detail(CasioErrorCode::ArgumentError, "missing 'distType'"))?;
        let dist_type = DistType::parse(dist_str).ok_or_else(|| {
            CasioError::with_detail(
                CasioErrorCode::ArgumentError,
                format!("unknown distType '{dist_str}'"),
            )
        })?;

        let mut map = BTreeMap::new();
        map.insert("status".to_string(), JsonValue::String("ok".to_string()));

        match dist_type {
            DistType::NormalPd => {
                let x = json_dec_field(input, "x")?;
                let sigma = json_dec_field(input, "sigma")?;
                let mu = json_dec_field(input, "mu")?;
                let p = normal_pd(x, sigma, mu)?;
                self.state.memory.ans = StoredScalar::from_dec(p);
                map.insert("decimal".to_string(), JsonValue::Number(p.to_f64()));
            }
            DistType::NormalCd => {
                let lower = json_dec_field(input, "lower")?;
                let upper = json_dec_field(input, "upper")?;
                let sigma = json_dec_field(input, "sigma")?;
                let mu = json_dec_field(input, "mu")?;
                let p = normal_cd(lower, upper, sigma, mu)?;
                self.state.memory.ans = StoredScalar::from_dec(p);
                map.insert("decimal".to_string(), JsonValue::Number(p.to_f64()));
            }
            DistType::InverseNormal => {
                let area = json_dec_field(input, "area")?;
                let sigma = json_dec_field(input, "sigma")?;
                let mu = json_dec_field(input, "mu")?;
                let x = inverse_normal(area, sigma, mu)?;
                self.state.memory.ans = StoredScalar::from_dec(x);
                map.insert("decimal".to_string(), JsonValue::Number(x.to_f64()));
            }
            DistType::BinomialPd | DistType::BinomialCd => {
                let n = json_dec_field(input, "N")?;
                let p_param = json_dec_field(input, "p")?;
                if let Some(xlist_val) = input.get("xList") {
                    let xs = json_value_to_dec_vec(xlist_val)?;
                    if xs.len() > MAX_DIST_LIST_LEN {
                        return Err(CasioError::new(CasioErrorCode::RangeError));
                    }
                    let mut probs = Vec::with_capacity(xs.len());
                    for x in xs {
                        let pv = if dist_type == DistType::BinomialPd {
                            binomial_pd(x, n, p_param)?
                        } else {
                            binomial_cd(x, n, p_param)?
                        };
                        probs.push(JsonValue::Number(pv.to_f64()));
                    }
                    let mut outputs = BTreeMap::new();
                    outputs.insert("probabilities".to_string(), JsonValue::Array(probs));
                    map.insert("outputs".to_string(), JsonValue::Object(outputs));
                } else {
                    let x = json_dec_field(input, "x")?;
                    let pv = if dist_type == DistType::BinomialPd {
                        binomial_pd(x, n, p_param)?
                    } else {
                        binomial_cd(x, n, p_param)?
                    };
                    self.state.memory.ans = StoredScalar::from_dec(pv);
                    map.insert("decimal".to_string(), JsonValue::Number(pv.to_f64()));
                }
            }
            DistType::PoissonPd | DistType::PoissonCd => {
                let lambda = json_dec_field(input, "lambda")?;
                if let Some(xlist_val) = input.get("xList") {
                    let xs = json_value_to_dec_vec(xlist_val)?;
                    if xs.len() > MAX_DIST_LIST_LEN {
                        return Err(CasioError::new(CasioErrorCode::RangeError));
                    }
                    let mut probs = Vec::with_capacity(xs.len());
                    for x in xs {
                        let pv = if dist_type == DistType::PoissonPd {
                            poisson_pd(x, lambda)?
                        } else {
                            poisson_cd(x, lambda)?
                        };
                        probs.push(JsonValue::Number(pv.to_f64()));
                    }
                    let mut outputs = BTreeMap::new();
                    outputs.insert("probabilities".to_string(), JsonValue::Array(probs));
                    map.insert("outputs".to_string(), JsonValue::Object(outputs));
                } else {
                    let x = json_dec_field(input, "x")?;
                    let pv = if dist_type == DistType::PoissonPd {
                        poisson_pd(x, lambda)?
                    } else {
                        poisson_cd(x, lambda)?
                    };
                    self.state.memory.ans = StoredScalar::from_dec(pv);
                    map.insert("decimal".to_string(), JsonValue::Number(pv.to_f64()));
                }
            }
        }

        Ok(JsonValue::Object(map))
    }

    fn execute_table_input(&mut self, input: &JsonValue) -> Result<JsonValue, CasioError> {
        let f_expr = input
            .get("f")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| CasioError::with_detail(CasioErrorCode::ArgumentError, "missing 'f'"))?;
        let g_expr = input.get("g").and_then(JsonValue::as_str);
        let start = json_dec_field(input, "start")?;
        let end = json_dec_field(input, "end")?;
        let step = json_dec_field(input, "step")?;

        let tbl = generate_table(&mut self.state, f_expr, g_expr, start, end, step)?;
        let rows_json: Vec<JsonValue> = tbl
            .rows
            .into_iter()
            .map(|r| {
                let mut row_obj = BTreeMap::new();
                row_obj.insert("x".to_string(), JsonValue::Number(r.x.to_f64()));
                row_obj.insert(
                    "fx".to_string(),
                    match r.fx {
                        TableCell::Value(v) => JsonValue::Number(v.to_f64()),
                        TableCell::Error => JsonValue::String("ERROR".to_string()),
                    },
                );
                if let Some(gx_cell) = r.gx {
                    row_obj.insert(
                        "gx".to_string(),
                        match gx_cell {
                            TableCell::Value(v) => JsonValue::Number(v.to_f64()),
                            TableCell::Error => JsonValue::String("ERROR".to_string()),
                        },
                    );
                }
                JsonValue::Object(row_obj)
            })
            .collect();

        let mut outputs = BTreeMap::new();
        outputs.insert("rows".to_string(), JsonValue::Array(rows_json));

        let mut map = BTreeMap::new();
        map.insert("status".to_string(), JsonValue::String("ok".to_string()));
        map.insert("outputs".to_string(), JsonValue::Object(outputs));
        Ok(JsonValue::Object(map))
    }

    fn execute_equation_input(&mut self, input: &JsonValue) -> Result<JsonValue, CasioError> {
        let eqn_type = input
            .get("eqnType")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| CasioError::with_detail(CasioErrorCode::ArgumentError, "missing 'eqnType'"))?;

        let mut outputs = BTreeMap::new();
        match eqn_type {
            "Simul" => {
                let unknowns = input
                    .get("unknowns")
                    .and_then(JsonValue::as_i64)
                    .and_then(|v| usize::try_from(v).ok())
                    .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
                let mat_arr = input
                    .get("matrix")
                    .and_then(JsonValue::as_array)
                    .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
                let mut rows = Vec::with_capacity(mat_arr.len());
                for r_val in mat_arr {
                    rows.push(json_value_to_dec_vec(r_val)?);
                }
                match solve_simul(unknowns, &rows)? {
                    SimulSolution::Unique(vals) => {
                        outputs.insert(
                            "solutionType".to_string(),
                            JsonValue::String("Unique".to_string()),
                        );
                        let names = ["x", "y", "z", "t"];
                        for (i, v) in vals.into_iter().enumerate() {
                            if let Some(&name) = names.get(i) {
                                outputs.insert(name.to_string(), JsonValue::Number(v.to_f64()));
                            }
                        }
                    }
                    SimulSolution::NoSolution => {
                        outputs.insert(
                            "solutionType".to_string(),
                            JsonValue::String("No Solution".to_string()),
                        );
                    }
                    SimulSolution::InfiniteSolutions => {
                        outputs.insert(
                            "solutionType".to_string(),
                            JsonValue::String("Infinite Sol".to_string()),
                        );
                    }
                }
            }
            "Polynomial" => {
                let degree = input
                    .get("degree")
                    .and_then(JsonValue::as_i64)
                    .and_then(|v| usize::try_from(v).ok())
                    .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
                let coeffs = json_dec_array(input, "coeffs")?;
                let sol = solve_polynomial(degree, &coeffs, self.state.setup.eqn_complex_roots)?;
                let roots_json: Vec<JsonValue> = sol
                    .roots
                    .into_iter()
                    .map(|z| {
                        if z.is_real() {
                            JsonValue::Number(z.re.to_f64())
                        } else {
                            let mut cobj = BTreeMap::new();
                            cobj.insert("re".to_string(), JsonValue::Number(z.re.to_f64()));
                            cobj.insert("im".to_string(), JsonValue::Number(z.im.to_f64()));
                            JsonValue::Object(cobj)
                        }
                    })
                    .collect();
                outputs.insert("roots".to_string(), JsonValue::Array(roots_json));

                if let Some(ext) = sol.quad_extremum {
                    let mut eobj = BTreeMap::new();
                    eobj.insert(
                        "kind".to_string(),
                        JsonValue::String(ext.kind.as_str().to_string()),
                    );
                    eobj.insert("x".to_string(), JsonValue::Number(ext.x.to_f64()));
                    eobj.insert("y".to_string(), JsonValue::Number(ext.y.to_f64()));
                    outputs.insert("extremum".to_string(), JsonValue::Object(eobj));
                }
                if let Some(lmax) = sol.local_max {
                    let mut pobj = BTreeMap::new();
                    pobj.insert("x".to_string(), JsonValue::Number(lmax.x.to_f64()));
                    pobj.insert("y".to_string(), JsonValue::Number(lmax.y.to_f64()));
                    outputs.insert("localMax".to_string(), JsonValue::Object(pobj));
                }
                if let Some(lmin) = sol.local_min {
                    let mut pobj = BTreeMap::new();
                    pobj.insert("x".to_string(), JsonValue::Number(lmin.x.to_f64()));
                    pobj.insert("y".to_string(), JsonValue::Number(lmin.y.to_f64()));
                    outputs.insert("localMin".to_string(), JsonValue::Object(pobj));
                }
            }
            other => {
                return Err(CasioError::with_detail(
                    CasioErrorCode::ArgumentError,
                    format!("unknown eqnType '{other}'"),
                ));
            }
        }

        let mut map = BTreeMap::new();
        map.insert("status".to_string(), JsonValue::String("ok".to_string()));
        map.insert("outputs".to_string(), JsonValue::Object(outputs));
        Ok(JsonValue::Object(map))
    }

    fn execute_inequality_input(&mut self, input: &JsonValue) -> Result<JsonValue, CasioError> {
        let degree = input
            .get("degree")
            .and_then(JsonValue::as_i64)
            .and_then(|v| usize::try_from(v).ok())
            .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
        let op_str = input
            .get("op")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
        let op = IneqOp::parse(op_str).ok_or_else(|| {
            CasioError::with_detail(
                CasioErrorCode::ArgumentError,
                format!("unknown inequality op '{op_str}'"),
            )
        })?;
        let coeffs = json_dec_array(input, "coeffs")?;
        let sol = solve_inequality(degree, op, &coeffs, &self.state.setup)?;

        let mut map = BTreeMap::new();
        map.insert("status".to_string(), JsonValue::String("ok".to_string()));
        map.insert("display".to_string(), JsonValue::String(sol.display));
        Ok(JsonValue::Object(map))
    }

    fn execute_verify_input(&mut self, input: &JsonValue) -> Result<JsonValue, CasioError> {
        let expr = input
            .get("expression")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| CasioError::with_detail(CasioErrorCode::ArgumentError, "missing 'expression'"))?;
        let out = eval_verify_expression(&mut self.state, expr)?;
        let mut outputs = BTreeMap::new();
        outputs.insert("result".to_string(), JsonValue::Bool(out.result));

        let mut map = BTreeMap::new();
        map.insert("status".to_string(), JsonValue::String("ok".to_string()));
        map.insert(
            "display".to_string(),
            JsonValue::String(out.display.to_string()),
        );
        map.insert("outputs".to_string(), JsonValue::Object(outputs));
        Ok(JsonValue::Object(map))
    }

    fn execute_ratio_input(&mut self, input: &JsonValue) -> Result<JsonValue, CasioError> {
        let rt_str = input
            .get("ratioType")
            .and_then(JsonValue::as_str)
            .ok_or_else(|| CasioError::with_detail(CasioErrorCode::ArgumentError, "missing 'ratioType'"))?;
        let rt = RatioType::parse(rt_str).ok_or_else(|| {
            CasioError::with_detail(
                CasioErrorCode::ArgumentError,
                format!("unknown ratioType '{rt_str}'"),
            )
        })?;
        let a_str = input
            .get("A")
            .and_then(json_scalar_to_string)
            .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
        let b_str = input
            .get("B")
            .and_then(json_scalar_to_string)
            .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
        let third_key = match rt {
            RatioType::UnknownC => "D",
            RatioType::UnknownD => "C",
        };
        let third_str = input
            .get(third_key)
            .and_then(json_scalar_to_string)
            .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;

        let out = solve_ratio(&mut self.state, rt, &a_str, &b_str, &third_str)?;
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
        Ok(JsonValue::Object(map))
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
                    outputs.insert("remainder".to_string(), JsonValue::Number(remainder.to_f64()));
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
        let insert_num = |m: &mut BTreeMap<String, JsonValue>, key: &str, val: Dec24| {
            m.insert(key.to_string(), JsonValue::Number(val.to_f64()));
        };
        insert_num(&mut mem, "Ans", self.state.memory.ans.re);
        insert_num(&mut mem, "PreAns", self.state.memory.pre_ans.re);
        insert_num(&mut mem, "M", self.state.memory.independent_m.re);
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
            insert_num(&mut mem, slot.name(), self.state.memory.get_var(slot).re);
        }
        if let Some(mat_ans) = &self.state.memory.mat_ans {
            mem.insert("MatAns".to_string(), matrix_data_to_json(mat_ans));
        }
        if let Some(vct_ans) = &self.state.memory.vct_ans {
            mem.insert("VctAns".to_string(), vector_data_to_json(vct_ans));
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
            "get_frame" => self.engine_frame_json(),
            "execute_conformance" => match parsed.get("testCase") {
                Some(tc) => self.execute_conformance_case(tc).to_json_string(),
                None => error_value(CasioErrorCode::ArgumentError, "missing 'testCase' object")
                    .to_json_string(),
            },
            "evaluate" => match parsed.get("expression").and_then(JsonValue::as_str) {
                Some(expr) => {
                    let mut input_map = BTreeMap::new();
                    input_map.insert("expression".to_string(), JsonValue::String(expr.to_string()));
                    let mut tc_map = BTreeMap::new();
                    tc_map.insert("input".to_string(), JsonValue::Object(input_map));
                    self.execute_conformance_case(&JsonValue::Object(tc_map))
                        .to_json_string()
                }
                None => error_value(CasioErrorCode::ArgumentError, "missing 'expression' string")
                    .to_json_string(),
            },
            "press_key" => match parsed.get("key").and_then(JsonValue::as_str) {
                Some(key_id) => match self.engine.press_key(key_id) {
                    Ok(_) => self.engine_frame_json(),
                    Err(e) => error_value(e.code, &e.to_string()).to_json_string(),
                },
                None => error_value(CasioErrorCode::ArgumentError, "missing 'key' string")
                    .to_json_string(),
            },
            "press_key_code" => match parsed.get("code").and_then(JsonValue::as_i64) {
                Some(raw) => match u8::try_from(raw) {
                    Ok(code) => self.press_key_code(code),
                    Err(_) => error_value(CasioErrorCode::ArgumentError, "key code out of u8 range")
                        .to_json_string(),
                },
                None => error_value(CasioErrorCode::ArgumentError, "missing integer 'code'")
                    .to_json_string(),
            },
            "run_keystrokes" => match parsed.get("keystrokes").and_then(JsonValue::as_array) {
                Some(arr) => {
                    for k in arr {
                        let Some(kid) = k.as_str() else {
                            return error_value(
                                CasioErrorCode::ArgumentError,
                                "keystrokes must be strings",
                            )
                            .to_json_string();
                        };
                        if let Err(e) = self.engine.press_key(kid) {
                            return error_value(e.code, &e.to_string()).to_json_string();
                        }
                    }
                    self.engine_frame_json()
                }
                None => error_value(CasioErrorCode::ArgumentError, "missing 'keystrokes' array")
                    .to_json_string(),
            },
            other => error_value(
                CasioErrorCode::ArgumentError,
                &format!("unknown command '{other}'"),
            )
            .to_json_string(),
        }
    }

    /// Hot-path keystroke execution by SSOT enum code (`0..50`), returning the
    /// serialized display frame JSON (shared by C ABI `casio_press_key` and WASM).
    pub fn press_key_code(&mut self, code: u8) -> String {
        match self.engine.press_key_code(code) {
            Ok(_) => self.engine_frame_json(),
            Err(e) => error_value(e.code, &e.to_string()).to_json_string(),
        }
    }

    fn engine_frame_json(&self) -> String {
        let frame = self.engine.display_frame();
        let mut map = BTreeMap::new();
        map.insert("status".to_string(), JsonValue::String("ok".to_string()));
        map.insert(
            "mode".to_string(),
            JsonValue::String(frame.mode.conformance_name().to_string()),
        );
        map.insert(
            "modeCode".to_string(),
            JsonValue::String(frame.mode.menu_code().to_string()),
        );
        map.insert(
            "screen".to_string(),
            JsonValue::String(self.engine.screen.screen_name().to_string()),
        );
        map.insert(
            "inputLine".to_string(),
            JsonValue::String(frame.input_line),
        );
        map.insert(
            "outputLines".to_string(),
            JsonValue::Array(
                frame
                    .output_lines
                    .into_iter()
                    .map(JsonValue::String)
                    .collect(),
            ),
        );
        map.insert(
            "cursorIndex".to_string(),
            JsonValue::Number(frame.cursor_index as f64),
        );
        map.insert(
            "overwrite".to_string(),
            JsonValue::Bool(self.engine.is_overwrite()),
        );
        map.insert(
            "lineNearlyFull".to_string(),
            JsonValue::Bool(self.engine.is_line_nearly_full()),
        );
        map.insert(
            "showingResult".to_string(),
            JsonValue::Bool(self.engine.showing_result),
        );
        map.insert(
            "resultScroll".to_string(),
            JsonValue::Number(self.engine.result_scroll as f64),
        );
        map.insert(
            "angleUnit".to_string(),
            JsonValue::String(self.engine.state.setup.angle_unit.as_str().to_string()),
        );
        map.insert(
            "ioFormat".to_string(),
            JsonValue::String(self.engine.state.setup.input_output.as_str().to_string()),
        );
        map.insert(
            "baseNRadix".to_string(),
            JsonValue::String(self.engine.state.memory.base_n_radix.as_str().to_string()),
        );
        let contrast = f64::from(self.engine.state.setup.contrast);
        map.insert(
            "contrast".to_string(),
            JsonValue::Number(contrast / f64::from(SetupState::CONTRAST_LIMIT)),
        );
        let mut scroll_map = BTreeMap::new();
        scroll_map.insert("up".to_string(), JsonValue::Bool(frame.scroll.up));
        scroll_map.insert("down".to_string(), JsonValue::Bool(frame.scroll.down));
        scroll_map.insert("left".to_string(), JsonValue::Bool(frame.scroll.left));
        scroll_map.insert("right".to_string(), JsonValue::Bool(frame.scroll.right));
        map.insert("scroll".to_string(), JsonValue::Object(scroll_map));
        map.insert(
            "display".to_string(),
            JsonValue::String(self.engine.last_display.clone()),
        );
        if let Some(d) = self.engine.last_decimal {
            map.insert("decimal".to_string(), JsonValue::Number(d));
        }
        map.insert(
            "screens".to_string(),
            JsonValue::Array(
                self.engine
                    .all_result_screens()
                    .into_iter()
                    .map(JsonValue::String)
                    .collect(),
            ),
        );
        if let Some(code) = frame.error_code {
            map.insert(
                "errorCode".to_string(),
                JsonValue::String(code.as_str().to_string()),
            );
        }
        map.insert(
            "indicators".to_string(),
            JsonValue::Array(
                frame
                    .indicators
                    .into_iter()
                    .map(|id| JsonValue::String(id.ssot_id().to_string()))
                    .collect(),
            ),
        );
        if let Some(view) = &frame.view {
            map.insert("view".to_string(), view_json(view));
        }
        JsonValue::Object(map).to_json_string()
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

fn view_json(view: &ScreenView) -> JsonValue {
    let text = |s: &str| JsonValue::String(s.to_string());
    let number = |n: usize| JsonValue::Number(n as f64);
    let grid = |rows: &[Vec<String>]| {
        let row = |cells: &Vec<String>| JsonValue::Array(cells.iter().map(|c| text(c)).collect());
        JsonValue::Array(rows.iter().map(row).collect())
    };
    let fields = match view {
        ScreenView::Menu { selected } => vec![("kind", text("menu")), ("selected", text(selected))],
        ScreenView::List(list) => {
            let mut fields = vec![
                ("kind", text("list")),
                ("rows", grid(&list.rows)),
                ("columns", number(list.columns)),
                ("small", JsonValue::Bool(list.small)),
                ("page", number(list.page)),
                ("pages", number(list.pages)),
                ("canGoBack", JsonValue::Bool(list.can_go_back)),
            ];
            fields.extend(list.prompt.map(|p| ("prompt", text(p))));
            fields
        }
        ScreenView::Dialog { name, step, target } => vec![
            ("kind", text("dialog")),
            ("name", text(name)),
            ("step", text(step)),
            ("target", text(target)),
        ],
        ScreenView::Recall { vars } => {
            let vars = vars.iter().map(|(k, v)| ((*k).to_string(), text(v)));
            vec![("kind", text("recall")), ("vars", JsonValue::Object(vars.collect()))]
        }
        ScreenView::Input { prefix, mode_label, transcript } => vec![
            ("kind", text("input")),
            ("prefix", text(prefix)),
            ("modeLabel", JsonValue::Array(mode_label.iter().map(|l| text(l)).collect())),
            (
                "transcript",
                JsonValue::Array(
                    transcript
                        .iter()
                        .map(|(line, result)| JsonValue::Array(vec![text(line), text(result)]))
                        .collect(),
                ),
            ),
        ],
        ScreenView::Prompt {
            expression,
            name,
            value,
            cursor,
        } => {
            let mut fields = vec![
                ("kind", text("prompt")),
                ("expression", text(expression)),
                ("name", text(name)),
                ("value", text(value)),
            ];
            fields.extend(cursor.map(|c| ("cursor", number(c))));
            fields
        }
        ScreenView::Solved {
            expression,
            name,
            value,
            residual,
        } => vec![
            ("kind", text("solved")),
            ("expression", text(expression)),
            ("name", text(name)),
            ("value", text(value)),
            ("residual", text(residual)),
        ],
        ScreenView::Cells(view) => {
            let mut fields = vec![
                ("kind", text(view.layout.as_str())),
                ("title", text(&view.title)),
                (
                    "labels",
                    JsonValue::Array(view.labels.iter().map(|l| text(l)).collect()),
                ),
                ("cells", grid(&view.cells)),
                ("start", number(view.start)),
                ("row", number(view.row)),
                ("col", number(view.col)),
                ("value", text(&view.value)),
            ];
            if let Some((typed, cursor)) = &view.typing {
                fields.push(("typing", text(typed)));
                fields.push(("cursor", number(*cursor)));
            }
            fields
        }
        ScreenView::Result {
            heading,
            text: value,
            pan,
        } => vec![
            ("kind", text("result")),
            (
                "heading",
                JsonValue::Array(heading.iter().map(|l| text(l)).collect()),
            ),
            ("text", text(value)),
            ("pan", number(*pan)),
        ],
        ScreenView::Values {
            layout,
            heading,
            rows,
            page,
            pages,
        } => {
            let rows = rows
                .iter()
                .map(|(label, value)| vec![label.clone(), value.clone()]);
            let mut fields = vec![
                ("kind", text("values")),
                ("layout", text(layout.as_str())),
                ("rows", grid(&rows.collect::<Vec<_>>())),
                ("page", number(*page)),
                ("pages", number(*pages)),
            ];
            fields.extend(heading.as_ref().map(|h| ("heading", text(h))));
            fields
        }
    };
    JsonValue::Object(fields.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn json_scalar_to_string(v: &JsonValue) -> Option<String> {
    match v {
        JsonValue::Number(n) if n.is_finite() => Some(format!("{n}")),
        JsonValue::String(s) => Some(s.clone()),
        _ => None,
    }
}

fn json_dec_field(obj: &JsonValue, key: &str) -> Result<Dec24, CasioError> {
    let raw = obj
        .get(key)
        .and_then(json_scalar_to_string)
        .ok_or_else(|| {
            CasioError::with_detail(CasioErrorCode::ArgumentError, format!("missing '{key}'"))
        })?;
    Dec24::parse_str(&raw)
}

fn json_opt_dec_field(obj: &JsonValue, key: &str) -> Result<Option<Dec24>, CasioError> {
    match obj.get(key) {
        Some(v) => {
            let raw = json_scalar_to_string(v).ok_or_else(|| {
                CasioError::with_detail(CasioErrorCode::ArgumentError, format!("invalid '{key}'"))
            })?;
            Ok(Some(Dec24::parse_str(&raw)?))
        }
        None => Ok(None),
    }
}

fn json_dec_array(obj: &JsonValue, key: &str) -> Result<Vec<Dec24>, CasioError> {
    let val = obj.get(key).ok_or_else(|| {
        CasioError::with_detail(CasioErrorCode::ArgumentError, format!("missing '{key}'"))
    })?;
    json_value_to_dec_vec(val)
}

fn json_value_to_dec_vec(val: &JsonValue) -> Result<Vec<Dec24>, CasioError> {
    let arr = val
        .as_array()
        .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let s = json_scalar_to_string(item)
            .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
        out.push(Dec24::parse_str(&s)?);
    }
    Ok(out)
}

fn parse_json_matrix(val: &JsonValue) -> Result<MatrixData, CasioError> {
    let rows_arr = val
        .as_array()
        .ok_or_else(|| CasioError::new(CasioErrorCode::DimensionError))?;
    let rows = rows_arr.len();
    if !(1..=4).contains(&rows) {
        return Err(CasioError::new(CasioErrorCode::DimensionError));
    }
    let first_row = rows_arr[0]
        .as_array()
        .ok_or_else(|| CasioError::new(CasioErrorCode::DimensionError))?;
    let cols = first_row.len();
    if !(1..=4).contains(&cols) {
        return Err(CasioError::new(CasioErrorCode::DimensionError));
    }
    let mut entries = Vec::with_capacity(rows * cols);
    for row_v in rows_arr {
        let row = row_v
            .as_array()
            .ok_or_else(|| CasioError::new(CasioErrorCode::DimensionError))?;
        if row.len() != cols {
            return Err(CasioError::new(CasioErrorCode::DimensionError));
        }
        for cell in row {
            let s = json_scalar_to_string(cell)
                .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
            entries.push(s);
        }
    }
    Ok(MatrixData {
        rows: rows as u8,
        cols: cols as u8,
        entries,
    })
}

fn parse_json_vector(val: &JsonValue) -> Result<VectorData, CasioError> {
    let arr = val
        .as_array()
        .ok_or_else(|| CasioError::new(CasioErrorCode::DimensionError))?;
    let dim = arr.len();
    if dim != 2 && dim != 3 {
        return Err(CasioError::new(CasioErrorCode::DimensionError));
    }
    let mut entries = Vec::with_capacity(dim);
    for item in arr {
        let s = json_scalar_to_string(item)
            .ok_or_else(|| CasioError::new(CasioErrorCode::ArgumentError))?;
        entries.push(s);
    }
    Ok(VectorData {
        dim: dim as u8,
        entries,
    })
}

fn matrix_f64_to_json(rows: Vec<Vec<f64>>) -> JsonValue {
    JsonValue::Array(
        rows.into_iter()
            .map(|r| JsonValue::Array(r.into_iter().map(JsonValue::Number).collect()))
            .collect(),
    )
}

fn vector_f64_to_json(vals: Vec<f64>) -> JsonValue {
    JsonValue::Array(vals.into_iter().map(JsonValue::Number).collect())
}

fn matrix_data_to_json(md: &MatrixData) -> JsonValue {
    let r = md.rows as usize;
    let c = md.cols as usize;
    let mut rows = Vec::with_capacity(r);
    for i in 0..r {
        let mut row = Vec::with_capacity(c);
        for j in 0..c {
            let n = md
                .entries
                .get(i * c + j)
                .and_then(|s| Dec24::parse_str(s).ok())
                .map_or(0.0, Dec24::to_f64);
            row.push(JsonValue::Number(n));
        }
        rows.push(JsonValue::Array(row));
    }
    JsonValue::Array(rows)
}

fn vector_data_to_json(vd: &VectorData) -> JsonValue {
    JsonValue::Array(
        vd.entries
            .iter()
            .map(|s| JsonValue::Number(Dec24::parse_str(s).map_or(0.0, Dec24::to_f64)))
            .collect(),
    )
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
