use std::fs;
use std::path::PathBuf;

use casio_core::conformance::ConformanceSession;
use casio_core::json::{JsonValue, parse_json};
use casio_core::modes::m01_calculate::eval_expression;
use casio_core::state::{MachineState, StoredScalar};
use casio_core::types::{CasioErrorCode, VarSlot};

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
fn native_conformance_m2_six_suites_95_cases() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let suites_dir = manifest_dir.join("../../tests/conformance/suites");
    let m2_suites = [
        "01-precedence-and-arithmetic.json",
        "02-fractions-recurring-sexagesimal.json",
        "03-scientific-and-exact-matho.json",
        "04-calculus-calc-solve.json",
        "05-constants-and-conversions.json",
        "12-memory-setup-errors-stacks.json",
    ];

    let mut session = ConformanceSession::new();
    let mut total = 0usize;

    for file in m2_suites {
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
    assert!(
        total >= 95,
        "Expected at least 95 cases across the 6 M2 suites, got {total}"
    );
}

#[test]
fn m2_edge_cases_nesting_var_preservation_and_error_spans() {
    let mut state = MachineState::new();
    // Calculus must NOT clobber user's stored variable x
    state.memory.set_var(VarSlot::X, StoredScalar::real("42"));
    let sum_out = eval_expression(&mut state, "sum(x, 1, 5)", None).unwrap();
    assert_eq!(sum_out.display, "15");
    assert_eq!(state.memory.get_var(VarSlot::X).re_string(), "42");

    let int_out = eval_expression(&mut state, "integrate(x^2, 0, 3)", None).unwrap();
    assert!((int_out.value.dec.to_f64() - 9.0).abs() < 1e-7);
    assert_eq!(state.memory.get_var(VarSlot::X).re_string(), "42");

    // Forbidden nested calculus -> Syntax ERROR
    assert_eq!(
        eval_expression(&mut state, "integrate(integrate(x, 0, 1), 0, 1)", None)
            .unwrap_err()
            .code,
        CasioErrorCode::SyntaxError
    );
    assert_eq!(
        eval_expression(&mut state, "integrate(Pol(x, 1), 1, 2)", None)
            .unwrap_err()
            .code,
        CasioErrorCode::SyntaxError
    );

    // Syntax error carries token span for cursor jump ([◀]/[▶])
    let err = eval_expression(&mut state, "2+3)", None).unwrap_err();
    assert_eq!(err.code, CasioErrorCode::SyntaxError);
    assert_eq!(err.span, Some((3, 4)));

    // Stack ERROR carries span
    let stk = eval_expression(
        &mut state,
        "1+(2+(3+(4+(5+(6+(7+(8+(9+(10+11)))))))))",
        None,
    )
    .unwrap_err();
    assert_eq!(stk.code, CasioErrorCode::StackError);
    assert!(stk.span.is_some());
}
