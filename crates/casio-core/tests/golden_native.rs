use std::fs;
use std::path::PathBuf;

use casio_core::controller::CalcEngine;
use casio_core::json::{JsonValue, parse_json};
use casio_core::types::{AngleUnit, CalcMode, InputOutputFormat};

fn approx_eq(actual: f64, expected: f64, tol: f64) -> bool {
    if !actual.is_finite() || !expected.is_finite() {
        return false;
    }
    let scale = expected.abs().max(1.0);
    (actual - expected).abs() <= tol * scale || (actual - expected).abs() <= tol
}

fn extract_last_number(s: &str) -> Option<f64> {
    let bytes = s.as_bytes();
    let mut end = bytes.len();
    while end > 0 && !bytes[end - 1].is_ascii_digit() {
        end -= 1;
    }
    if end == 0 {
        return None;
    }
    let mut start = end;
    while start > 0
        && (bytes[start - 1].is_ascii_digit()
            || matches!(bytes[start - 1], b'.' | b'-' | b'+' | b'e' | b'E'))
    {
        start -= 1;
    }
    s[start..end].parse::<f64>().ok()
}

fn screen_matches(actual: &str, expected: &str, tol: f64) -> bool {
    if actual == expected {
        return true;
    }
    let norm = |s: &str| {
        s.replace(' ', "")
            .replace('≈', "=")
            .replace("Cựcđại", "LocalMax")
            .replace("Cựctiểu", "LocalMin")
    };
    if norm(actual) == norm(expected) {
        return true;
    }
    // Compare numeric RHS when labels match (e.g. `x1 ≈ 1.532088886` vs `x1 = 1.532088886`)
    if let (Some(a_num), Some(e_num)) = (extract_last_number(actual), extract_last_number(expected))
        && approx_eq(a_num, e_num, tol)
    {
        let a_prefix = norm(actual);
        let e_prefix = norm(expected);
        let a_key = a_prefix.split('=').next().unwrap_or("");
        let e_key = e_prefix.split('=').next().unwrap_or("");
        if a_key == e_key || (a_key.starts_with('x') && e_key.starts_with('x')) {
            return true;
        }
    }
    false
}

#[test]
fn gate_g4_all_36_golden_keystroke_tests_native() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let golden_dir = manifest_dir.join("../../casio-fx580vnx-kb/05-golden-tests");
    let files = [
        "basic-and-calculus.json",
        "equation-inequality.json",
        "matrix-vector-complex.json",
        "stats-distribution-table.json",
        "edge-cases-and-errors.json",
    ];

    let mut engine = CalcEngine::new();
    let mut total = 0usize;

    for file in files {
        let raw = fs::read_to_string(golden_dir.join(file)).unwrap();
        let suite = parse_json(&raw).unwrap();
        let tests = suite.get("tests").unwrap().as_array().unwrap();
        for tc in tests {
            total += 1;
            let test_id = tc.get("test_id").unwrap().as_str().unwrap();
            let pre = tc.get("preconditions").unwrap();
            let keystrokes = tc.get("keystrokes").unwrap().as_array().unwrap();
            let exp = tc.get("expected_output").unwrap();

            engine.reset_all();
            if let Some(au) = pre.get("angle_unit").and_then(JsonValue::as_str) {
                engine.state.setup.angle_unit = AngleUnit::parse(au).unwrap();
            }
            if let Some(io) = pre.get("io_format").and_then(JsonValue::as_str) {
                engine.state.setup.input_output = InputOutputFormat::parse(io).unwrap();
            }
            if let Some(extra) = pre.get("extra_setup") {
                engine.apply_setup(extra).unwrap();
            }
            if let Some(mode_id) = pre.get("mode").and_then(JsonValue::as_str) {
                let m = CalcMode::parse(mode_id).unwrap();
                engine.set_mode_direct(m);
            }

            for k in keystrokes {
                let kid = k.as_str().unwrap();
                engine
                    .press_key(kid)
                    .unwrap_or_else(|e| panic!("{file}/{test_id}: press_key({kid}) failed: {e}"));
            }

            let exp_type = exp.get("type").unwrap().as_str().unwrap();
            let tol = exp
                .get("tolerance")
                .and_then(JsonValue::as_f64)
                .unwrap_or(1e-7);

            if exp_type == "error" {
                let exp_err = exp.get("expected_error").unwrap().as_str().unwrap();
                let act_err = engine.last_error.map(|c| c.as_str());
                assert_eq!(
                    act_err,
                    Some(exp_err),
                    "{file}/{test_id}: expected error '{exp_err}', got {act_err:?} (display='{}')",
                    engine.last_display
                );
                continue;
            }

            assert!(
                engine.last_error.is_none(),
                "{file}/{test_id}: unexpected error {:?}",
                engine.last_error
            );

            if let Some(exp_disp) = exp.get("display").and_then(JsonValue::as_str) {
                assert!(
                    screen_matches(&engine.last_display, exp_disp, tol),
                    "{file}/{test_id}: expected display '{exp_disp}', got '{}'",
                    engine.last_display
                );
            }
            if let Some(exp_dec) = exp.get("decimal").and_then(JsonValue::as_f64) {
                let act_dec = engine
                    .last_decimal
                    .unwrap_or_else(|| panic!("{file}/{test_id}: missing last_decimal"));
                assert!(
                    approx_eq(act_dec, exp_dec, tol),
                    "{file}/{test_id}: expected decimal {exp_dec} (±{tol}), got {act_dec}"
                );
            }
            if let Some(exp_screens) = exp.get("screens").and_then(JsonValue::as_array) {
                let actual_screens = engine.all_result_screens();
                assert_eq!(
                    actual_screens.len(),
                    exp_screens.len(),
                    "{file}/{test_id}: screen count mismatch: actual={actual_screens:?}, expected={exp_screens:?}"
                );
                for (idx, exp_s_val) in exp_screens.iter().enumerate() {
                    let exp_s = exp_s_val.as_str().unwrap();
                    let matched = screen_matches(&actual_screens[idx], exp_s, tol)
                        || actual_screens.iter().any(|a| screen_matches(a, exp_s, tol));
                    assert!(
                        matched,
                        "{file}/{test_id}: screen[{idx}] expected '{exp_s}', actual screens={actual_screens:?}"
                    );
                }
            }
        }
    }

    assert_eq!(total, 36, "Expected all 36 official Golden Keystroke Tests");
}
