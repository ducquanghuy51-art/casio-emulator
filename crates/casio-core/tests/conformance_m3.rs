use std::fs;
use std::path::PathBuf;

use casio_core::conformance::ConformanceSession;
use casio_core::json::{JsonValue, parse_json};
use casio_core::modes::m02_complex::eval_complex_expression;
use casio_core::modes::m03_base_n::eval_base_n_expression;
use casio_core::modes::m04_matrix::{MatEvalValue, eval_matrix_expression};
use casio_core::modes::m05_vector::{VctEvalValue, VctVal, eval_vector_expression};
use casio_core::kernel::dec24::Dec24;
use casio_core::state::MachineState;
use casio_core::types::{BaseNRadix, CalcMode, CasioErrorCode, MatSlot, VctSlot};

fn approx_eq(actual: f64, expected: f64, tol: f64) -> bool {
    if !actual.is_finite() || !expected.is_finite() {
        return false;
    }
    let scale = expected.abs().max(1.0);
    (actual - expected).abs() <= tol * scale || (actual - expected).abs() <= tol
}

fn check_nested(actual: &JsonValue, expected: &JsonValue, tol: f64, ctx: &str) {
    match expected {
        JsonValue::Number(exp_n) => {
            let act_n = actual
                .as_f64()
                .unwrap_or_else(|| panic!("{ctx}: expected number {exp_n}, got {actual:?}"));
            assert!(
                approx_eq(act_n, *exp_n, tol),
                "{ctx}: expected {exp_n} (±{tol}), got {act_n}"
            );
        }
        JsonValue::String(exp_s) => {
            assert_eq!(actual.as_str(), Some(exp_s.as_str()), "{ctx}");
        }
        JsonValue::Array(exp_arr) => {
            let act_arr = actual
                .as_array()
                .unwrap_or_else(|| panic!("{ctx}: expected array, got {actual:?}"));
            assert_eq!(act_arr.len(), exp_arr.len(), "{ctx} array len");
            for (i, (a, e)) in act_arr.iter().zip(exp_arr.iter()).enumerate() {
                check_nested(a, e, tol, &format!("{ctx}[{i}]"));
            }
        }
        JsonValue::Object(exp_obj) => {
            let act_obj = actual
                .as_object()
                .unwrap_or_else(|| panic!("{ctx}: expected object, got {actual:?}"));
            for (k, v) in exp_obj {
                let av = act_obj
                    .get(k)
                    .unwrap_or_else(|| panic!("{ctx}: missing key '{k}' in {act_obj:?}"));
                check_nested(av, v, tol, &format!("{ctx}.{k}"));
            }
        }
        _ => assert_eq!(actual, expected, "{ctx}"),
    }
}

#[test]
fn native_conformance_m3_nine_suites_124_cases() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let suites_dir = manifest_dir.join("../../tests/conformance/suites");
    let m3_suites = [
        "01-precedence-and-arithmetic.json",
        "02-fractions-recurring-sexagesimal.json",
        "03-scientific-and-exact-matho.json",
        "04-calculus-calc-solve.json",
        "05-constants-and-conversions.json",
        "06-complex-mode.json",
        "07-base-n-mode.json",
        "08-matrix-and-vector.json",
        "12-memory-setup-errors-stacks.json",
    ];

    let mut session = ConformanceSession::new();
    let mut total = 0usize;

    for file in m3_suites {
        let raw = fs::read_to_string(suites_dir.join(file)).unwrap();
        let suite = parse_json(&raw).unwrap();
        let cases = suite.get("cases").unwrap().as_array().unwrap();
        for tc in cases {
            total += 1;
            let id = tc.get("id").unwrap().as_str().unwrap();
            let mode = tc.get("mode").unwrap().as_str().unwrap();
            let expect = tc.get("expect").unwrap();

            session.reset_all();
            if let Some(setup) = tc.get("setup") {
                session.apply_setup(setup).unwrap();
            }
            session.set_mode(mode).unwrap();
            let actual = session.execute_conformance_case(tc);

            let exp_status = expect.get("status").unwrap().as_str().unwrap();
            assert_eq!(
                actual.get("status").and_then(JsonValue::as_str),
                Some(exp_status),
                "{file} / {id}: actual={actual:?}"
            );
            if exp_status == "error" {
                let exp_code = expect.get("errorCode").unwrap().as_str().unwrap();
                assert_eq!(
                    actual.get("errorCode").and_then(JsonValue::as_str),
                    Some(exp_code),
                    "{file} / {id}"
                );
                continue;
            }
            let tol = expect
                .get("tolerance")
                .and_then(JsonValue::as_f64)
                .unwrap_or(1e-9);
            for key in ["display", "exact", "decimal", "toggledDisplays", "outputs", "memory"] {
                if let Some(exp_v) = expect.get(key) {
                    let act_v = actual
                        .get(key)
                        .unwrap_or_else(|| panic!("{file} / {id}: missing '{key}' in {actual:?}"));
                    check_nested(act_v, exp_v, tol, &format!("{file}/{id}.{key}"));
                }
            }
        }
    }
    assert_eq!(
        total, 124,
        "Expected all 124 cases across the 9 cumulative M3 suites (95 M2 + 10 Complex + 8 Base-N + 11 Mat/Vct)"
    );
}

#[test]
fn m3_edge_cases_mode_exit_and_restrictions() {
    let mut st = MachineState::new();

    // 1. Complex: Arg(0) -> Math ERROR, sin(i) -> Math ERROR, e^i -> Math ERROR, PreAns unsupported
    st.switch_mode(CalcMode::Complex);
    assert_eq!(
        eval_complex_expression(&mut st, "Arg(0)").unwrap_err().code,
        CasioErrorCode::MathError
    );
    assert_eq!(
        eval_complex_expression(&mut st, "sin(i)").unwrap_err().code,
        CasioErrorCode::MathError
    );
    assert_eq!(
        eval_complex_expression(&mut st, "e^i").unwrap_err().code,
        CasioErrorCode::MathError
    );
    assert_eq!(
        eval_complex_expression(&mut st, "PreAns").unwrap_err().code,
        CasioErrorCode::SyntaxError
    );

    // 2. Base-N: unary minus forbidden in HEX, Neg(1) = FFFFFFFF, -2147483648 valid in DEC, ÷0 -> Math ERROR
    st.switch_mode(CalcMode::BaseN);
    assert_eq!(
        eval_base_n_expression(&mut st, "-1", BaseNRadix::Hex, None)
            .unwrap_err()
            .code,
        CasioErrorCode::SyntaxError
    );
    let neg_hex = eval_base_n_expression(&mut st, "Neg(1)", BaseNRadix::Hex, None).unwrap();
    assert_eq!(neg_hex.display, "FFFFFFFF");
    let min_i32 = eval_base_n_expression(&mut st, "-2147483648", BaseNRadix::Dec, None).unwrap();
    assert_eq!(min_i32.value, i32::MIN);
    assert_eq!(min_i32.hex, "80000000");
    assert_eq!(
        eval_base_n_expression(&mut st, "-2147483648÷-1", BaseNRadix::Dec, None)
            .unwrap_err()
            .code,
        CasioErrorCode::MathError
    );

    // 3. Matrix: Identity(3), Mat^3, Identity(5) -> Argument ERROR, exiting Matrix clears MatA..MatD & MatAns
    st.switch_mode(CalcMode::Matrix);
    let id3 = eval_matrix_expression(&mut st, "Identity(3)").unwrap();
    let MatEvalValue::Matrix(m_id) = id3.value else {
        panic!("expected matrix");
    };
    assert_eq!(m_id.rows, 3);
    assert_eq!(m_id.get(1, 1), Dec24::ONE);
    assert_eq!(
        eval_matrix_expression(&mut st, "Identity(5)").unwrap_err().code,
        CasioErrorCode::ArgumentError
    );
    st.memory.set_matrix(MatSlot::MatA, m_id.to_matrix_data());
    st.switch_mode(CalcMode::Calculate);
    assert!(st.memory.get_matrix(MatSlot::MatA).is_none());
    assert!(st.memory.mat_ans.is_none());

    // 4. Vector: exiting Vector clears VctA..VctD & VctAns; Angle with zero vector -> Math ERROR
    st.switch_mode(CalcMode::Vector);
    let mut z = VctVal::new(3).unwrap();
    z.data = [Dec24::ZERO, Dec24::ZERO, Dec24::ZERO];
    let mut u = VctVal::new(3).unwrap();
    u.data = [Dec24::ONE, Dec24::ZERO, Dec24::ZERO];
    st.memory.set_vector(VctSlot::VctA, z.to_vector_data());
    st.memory.set_vector(VctSlot::VctB, u.to_vector_data());
    assert_eq!(
        eval_vector_expression(&mut st, "Angle(VctA,VctB)")
            .unwrap_err()
            .code,
        CasioErrorCode::MathError
    );
    let out = eval_vector_expression(&mut st, "2VctB").unwrap();
    let VctEvalValue::Vector(v2) = out.value else {
        panic!("expected vector");
    };
    assert_eq!(v2.data[0], Dec24::from_i64(2));
    st.switch_mode(CalcMode::Calculate);
    assert!(st.memory.get_vector(VctSlot::VctA).is_none());
    assert!(st.memory.vct_ans.is_none());
}
