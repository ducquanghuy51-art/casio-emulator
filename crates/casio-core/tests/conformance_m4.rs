use std::fs;
use std::path::PathBuf;

use casio_core::conformance::ConformanceSession;
use casio_core::json::{JsonValue, parse_json};
use casio_core::kernel::dec24::Dec24;
use casio_core::modes::m06_statistics::{StatType, compute_one_var, compute_regression};
use casio_core::modes::m07_distribution::{binomial_cd, poisson_cd};
use casio_core::modes::m08_table::{TableCell, eval_table_row_at, generate_table};
use casio_core::modes::m09_equation_func::solve_polynomial;
use casio_core::modes::m10_inequality::{IneqOp, solve_inequality};
use casio_core::modes::m11_verify::eval_verify_expression;
use casio_core::state::{MachineState, StoredScalar};
use casio_core::types::{CalcMode, CasioErrorCode, TableMode, VarSlot};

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
        JsonValue::Bool(exp_b) => {
            assert_eq!(actual.as_bool(), Some(*exp_b), "{ctx}");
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
fn native_conformance_all_12_suites_161_cases() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let suites_dir = manifest_dir.join("../../tests/conformance/suites");
    let all_suites = [
        "01-precedence-and-arithmetic.json",
        "02-fractions-recurring-sexagesimal.json",
        "03-scientific-and-exact-matho.json",
        "04-calculus-calc-solve.json",
        "05-constants-and-conversions.json",
        "06-complex-mode.json",
        "07-base-n-mode.json",
        "08-matrix-and-vector.json",
        "09-statistics-and-distribution.json",
        "10-table-equation-inequality.json",
        "11-verify-and-ratio.json",
        "12-memory-setup-errors-stacks.json",
    ];

    let mut session = ConformanceSession::new();
    let mut total = 0usize;

    for file in all_suites {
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
        total >= 220,
        "Expected 100% pass across >= 220 cases in all 12 Conformance Suites (M6 Gate G3), got {total}"
    );
}

#[test]
fn m4_extended_regression_distribution_table_equation_verify_edge_cases() {
    // 1. Statistics: Logarithmic, ExpE, ExpAb, Inverse regressions + Insufficient MEM on 2-Var Freq On (> 53 rows)
    let xs_inv: Vec<Dec24> = [1, 2, 4, 5].into_iter().map(Dec24::from_i64).collect();
    let ys_inv: Vec<Dec24> = ["7", "4", "2.5", "2.2"]
        .into_iter()
        .map(|s| Dec24::parse_str(s).unwrap())
        .collect();
    let reg_inv = compute_regression(
        StatType::Inverse,
        &xs_inv,
        &ys_inv,
        None,
        false,
        Some(Dec24::from_i64(10)),
        None,
    )
    .unwrap();
    assert!((reg_inv.a.to_f64() - 1.0).abs() < 1e-11);
    assert!((reg_inv.b.to_f64() - 6.0).abs() < 1e-11);
    assert!((reg_inv.y_hat.unwrap().to_f64() - 1.6).abs() < 1e-11);

    // ExpAb: y = 2 * 3^x
    let xs_ab: Vec<Dec24> = [0, 1, 2, 3].into_iter().map(Dec24::from_i64).collect();
    let ys_ab: Vec<Dec24> = [2, 6, 18, 54].into_iter().map(Dec24::from_i64).collect();
    let reg_ab = compute_regression(StatType::ExpAb, &xs_ab, &ys_ab, None, false, None, None).unwrap();
    assert!((reg_ab.a.to_f64() - 2.0).abs() < 1e-11);
    assert!((reg_ab.b.to_f64() - 3.0).abs() < 1e-11);

    let too_many_2var = vec![Dec24::ONE; 54];
    assert_eq!(
        compute_regression(
            StatType::Linear,
            &too_many_2var,
            &too_many_2var,
            Some(&too_many_2var),
            true,
            None,
            None
        )
        .unwrap_err()
        .code,
        CasioErrorCode::InsufficientMem
    );
    assert_eq!(
        compute_one_var(&[], None, false).unwrap_err().code,
        CasioErrorCode::MathError
    );

    // 2. Distribution: Binomial CD & Poisson CD
    let bcd = binomial_cd(
        Dec24::from_i64(2),
        Dec24::from_i64(5),
        Dec24::parse_str("0.5").unwrap(),
    )
    .unwrap();
    assert!((bcd.to_f64() - 0.5).abs() < 1e-12);
    let pcd = poisson_cd(Dec24::from_i64(1), Dec24::ONE).unwrap();
    // (1 + 1) * e^-1 = 2/e ≈ 0.7357588823428847
    assert!((pcd.to_f64() - 0.735_758_882_342_884_7).abs() < 1e-12);

    // 3. Table: preserves existing variable `x` and supports direct single-row editing
    let mut st = MachineState::new();
    st.memory.set_var(VarSlot::X, StoredScalar::real("42"));
    st.switch_mode(CalcMode::Table);
    st.setup.table_mode = TableMode::DualFxGx;
    let tbl = generate_table(
        &mut st,
        "x^2",
        Some("2x+1"),
        Dec24::ZERO,
        Dec24::from_i64(3),
        Dec24::ONE,
    )
    .unwrap();
    assert_eq!(tbl.rows.len(), 4);
    assert_eq!(tbl.rows[3].fx, TableCell::Value(Dec24::from_i64(9)));
    assert_eq!(tbl.rows[3].gx, Some(TableCell::Value(Dec24::from_i64(7))));
    assert_eq!(st.memory.get_var(VarSlot::X).re_string(), "42");
    let edited = eval_table_row_at(&mut st, "x^2", Some("2x+1"), Dec24::from_i64(10)).unwrap();
    assert_eq!(edited.fx, TableCell::Value(Dec24::from_i64(100)));
    assert_eq!(edited.gx, Some(TableCell::Value(Dec24::from_i64(21))));

    // 4. Equation: Complex Roots Off filters out non-real roots; double root deduplicated
    let c_no_real: Vec<Dec24> = [1, 0, 1].into_iter().map(Dec24::from_i64).collect();
    let sol_real_only = solve_polynomial(2, &c_no_real, false).unwrap();
    assert!(sol_real_only.roots.is_empty());
    let c_double: Vec<Dec24> = [1, -2, 1].into_iter().map(Dec24::from_i64).collect();
    let sol_double = solve_polynomial(2, &c_double, true).unwrap();
    assert_eq!(sol_double.roots.len(), 1);
    assert_eq!(sol_double.roots[0].re, Dec24::ONE);

    // 5. Inequality: cubic `(x-1)(x-2)(x-3) > 0` => `1<x<2,3<x`
    let c_cub: Vec<Dec24> = [1, -6, 11, -6].into_iter().map(Dec24::from_i64).collect();
    let ineq3 = solve_inequality(3, IneqOp::Gt, &c_cub, &st.setup).unwrap();
    assert_eq!(ineq3.display, "1<x<2,3<x");

    // 6. Verify: does NOT overwrite `Ans`
    st.memory.ans = StoredScalar::real("99");
    st.switch_mode(CalcMode::Verify);
    let v = eval_verify_expression(&mut st, "Ans=99").unwrap();
    assert!(v.result);
    assert_eq!(st.memory.ans.re_string(), "99");
}
