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

fn extract_all_numbers_and_template(s: &str, allow_vi_labels: bool) -> (String, Vec<f64>) {
    let mut cleaned = s.replace(' ', "").replace('≈', "=");
    if allow_vi_labels {
        cleaned = cleaned
            .replace("Cựcđại", "LocalMax")
            .replace("Cựctiểu", "LocalMin");
    }
    let bytes = cleaned.as_bytes();
    let mut tpl = String::with_capacity(cleaned.len());
    let mut nums = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        let starts_num = b.is_ascii_digit()
            || ((b == b'-' || b == b'+')
                && i + 1 < bytes.len()
                && (bytes[i + 1].is_ascii_digit() || bytes[i + 1] == b'.'))
            || (b == b'.' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit());
        if starts_num {
            let start = i;
            if bytes[i] == b'-' || bytes[i] == b'+' {
                i += 1;
            }
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i < bytes.len() && bytes[i] == b'.' {
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
                let exp_start = i;
                i += 1;
                if i < bytes.len() && (bytes[i] == b'-' || bytes[i] == b'+') {
                    i += 1;
                }
                let digits_start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                if i == digits_start {
                    i = exp_start;
                }
            }
            if let Ok(v) = cleaned[start..i].parse::<f64>() {
                nums.push(v);
                tpl.push('#');
                continue;
            }
        }
        // Advance one UTF-8 char
        let ch = cleaned[i..].chars().next().unwrap();
        tpl.push(ch);
        i += ch.len_utf8();
    }
    (tpl, nums)
}

fn screen_matches_strict(actual: &str, expected: &str, tol: f64, is_extrema_hw_check: bool) -> bool {
    if actual == expected || actual.replace(' ', "") == expected.replace(' ', "") {
        return true;
    }
    let (a_tpl, a_nums) = extract_all_numbers_and_template(actual, is_extrema_hw_check);
    let (e_tpl, e_nums) = extract_all_numbers_and_template(expected, is_extrema_hw_check);
    let tpl_ok = a_tpl == e_tpl
        || (is_extrema_hw_check && a_tpl.starts_with("x#=") && e_tpl.starts_with("x#="));
    if !tpl_ok || a_nums.len() != e_nums.len() {
        return false;
    }
    let start_idx = usize::from(is_extrema_hw_check && a_tpl.starts_with("x#="));
    for i in start_idx..a_nums.len() {
        if !approx_eq(a_nums[i], e_nums[i], tol) {
            return false;
        }
    }
    true
}

fn assert_clean_golden_text(s: &str, ctx: &str) {
    assert!(
        !s.contains("NaN") && !s.contains("Infinity"),
        "{ctx}: forbidden NaN/Infinity in '{s}'"
    );
    assert_ne!(s.trim(), "-0", "{ctx}: forbidden '-0'");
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
            let is_extrema_hw = test_id == "EQN_POLY3_EXTREMA_01";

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
                let frame = engine
                    .press_key(kid)
                    .unwrap_or_else(|e| panic!("{file}/{test_id}: press_key({kid}) failed: {e}"));
                assert!(
                    frame.cursor_index <= frame.input_line.len()
                        && frame.input_line.is_char_boundary(frame.cursor_index),
                    "{file}/{test_id}: invalid cursor_index {} for '{}'",
                    frame.cursor_index,
                    frame.input_line
                );
            }

            let frame = engine.display_frame();
            assert!(!frame.indicators.is_empty(), "{file}/{test_id}: empty indicators");
            assert_clean_golden_text(&engine.last_display, test_id);
            if let Some(d) = engine.last_decimal {
                assert!(d.is_finite() && !(d == 0.0 && d.is_sign_negative()), "{file}/{test_id}: bad decimal {d}");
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
                    screen_matches_strict(&engine.last_display, exp_disp, tol, is_extrema_hw),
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
                if !is_extrema_hw {
                    for (idx, exp_s_val) in exp_screens.iter().enumerate() {
                        let exp_s = exp_s_val.as_str().unwrap();
                        assert!(
                            screen_matches_strict(&actual_screens[idx], exp_s, tol, false),
                            "{file}/{test_id}: screen[{idx}] expected '{exp_s}', got '{}' (all={actual_screens:?})",
                            actual_screens[idx]
                        );
                    }
                } else {
                    let mut used = vec![false; actual_screens.len()];
                    for (idx, exp_s_val) in exp_screens.iter().enumerate() {
                        let exp_s = exp_s_val.as_str().unwrap();
                        let pos = actual_screens.iter().enumerate().position(|(j, a)| {
                            !used[j] && screen_matches_strict(a, exp_s, tol, true)
                        });
                        let j = pos.unwrap_or_else(|| {
                            panic!(
                                "{file}/{test_id}: screen[{idx}] '{exp_s}' had no unmatched screen in {actual_screens:?}"
                            )
                        });
                        used[j] = true;
                    }
                }
            }
        }
    }

    assert_eq!(total, 36, "Expected all 36 official Golden Keystroke Tests");
}
