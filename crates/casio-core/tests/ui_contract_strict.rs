//! Adversarial UI-Contract & Interactive Controller Strict Verification Suite.
//!
//! Verifies every backend guarantee required before building a Web / Flutter / Tauri UI:
//! 1. Mid-expression 2D template insertion & exact flattened UTF-8 cursor offsets.
//! 2. Prefix & infix fraction entry (`KEY_FRAC`) in `MathI` and exact fraction output in `LineI/LineO`.
//! 3. All interactive key actions (`RCL`, `CALC`, `SHIFT+S⇔D`, `ENG`/`SHIFT+ENG`, `SHIFT+7 CONST`,
//!    `SHIFT+8 CONV`, `OPTN` in Calculate mode, History `▲/▼` replay, post-result `◀/▶` edit resume).
//! 4. Full 4-page interactive `SHIFT + MENU` SETUP sub-menus (all 14 settings via physical keys).
//! 5. Rich `VirtualDisplayFrame` & JSON-RPC `get_frame` contract across interactive screens.

use casio_core::conformance::ConformanceSession;
use casio_core::controller::CalcEngine;
use casio_core::controller::menu_fsm::ScreenState;
use casio_core::json::{JsonValue, parse_json};
use casio_core::modes::m01_calculate::eval_expression;
use casio_core::state::{MachineState, SetupState};
use casio_core::types::{
    AngleUnit, ComplexFormat, DecimalMark, FractionResult, InputOutputFormat, NumberFormat,
    StatusIndicatorId, TableMode, UiLanguage, VarSlot,
};

fn press_all(eng: &mut CalcEngine, keys: &[&str]) {
    for &k in keys {
        let frame = eng.press_key(k).unwrap_or_else(|e| panic!("key {k} failed: {e}"));
        assert!(
            frame.cursor_index <= frame.input_line.len()
                && frame.input_line.is_char_boundary(frame.cursor_index),
            "cursor {} invalid for '{}' after {k}",
            frame.cursor_index,
            frame.input_line
        );
    }
}

#[test]
fn ui_contract_mid_expression_2d_template_suffix_and_exact_cursor() {
    let mut eng = CalcEngine::new();
    // Type "1+2", move left once (cursor between '+' and '2'), insert √(9), exit template -> "1+√(9)2"
    press_all(&mut eng, &["KEY_1", "KEY_PLUS", "KEY_2", "KEY_LEFT"]);
    assert_eq!(eng.display_frame().input_line, "1+2");
    assert_eq!(eng.display_frame().cursor_index, 2);

    press_all(&mut eng, &["KEY_SQRT", "KEY_9"]);
    let frame_inside = eng.display_frame();
    assert_eq!(frame_inside.input_line, "1+√(9)2");
    // Cursor must point right after '9' inside "1+√(9)2" (i.e. right before ')')
    assert_eq!(&frame_inside.input_line[..frame_inside.cursor_index], "1+√(9");
    assert_eq!(&frame_inside.input_line[frame_inside.cursor_index..], ")2");

    // Exit √ template, insert explicit `×` before trailing `2`: 1 + √(9)×2 = 7
    press_all(&mut eng, &["KEY_RIGHT"]);
    let frame_after = eng.display_frame();
    assert_eq!(frame_after.input_line, "1+√(9)2");
    assert_eq!(&frame_after.input_line[..frame_after.cursor_index], "1+√(9)");

    press_all(&mut eng, &["KEY_MUL", "KEY_EQ"]);
    assert_eq!(eng.last_display, "7");
}

#[test]
fn ui_contract_prefix_and_infix_fraction_and_lineo_rationals() {
    // 1. Prefix fraction in MathI: [■/□] [3] [▼] [4] [=] -> 3/4
    let mut eng = CalcEngine::new();
    press_all(&mut eng, &["KEY_FRAC", "KEY_3", "KEY_DOWN", "KEY_4", "KEY_EQ"]);
    assert_eq!(eng.last_display, "3/4");

    // 2. Prefix fraction after operator: 1 + [■/□] 2 [▼] 5 [=] -> 7/5
    press_all(
        &mut eng,
        &[
            "KEY_AC", "KEY_1", "KEY_PLUS", "KEY_FRAC", "KEY_2", "KEY_DOWN", "KEY_5", "KEY_EQ",
        ],
    );
    assert_eq!(eng.last_display, "7/5");

    // 3. Infix fraction: 7 [■/□] 2 [=] -> 7/2, then SHIFT+S⇔D toggles Mixed 3 1/2 ⇔ 7/2
    press_all(&mut eng, &["KEY_AC", "KEY_7", "KEY_FRAC", "KEY_2", "KEY_EQ"]);
    assert_eq!(eng.last_display, "7/2");
    press_all(&mut eng, &["KEY_SHIFT", "KEY_SD"]);
    assert_eq!(eng.last_display, "3 1/2");
    press_all(&mut eng, &["KEY_SHIFT", "KEY_SD"]);
    assert_eq!(eng.last_display, "7/2");

    // 4. LineI/LineO outputs rational fractions (1/3 -> "1/3"), but decimals for surds (√2 -> 1.414213562)
    let mut st = MachineState::new();
    st.setup.input_output = InputOutputFormat::LineILineO;
    let r1 = eval_expression(&mut st, "1/3", None).unwrap();
    assert_eq!(r1.display, "1/3");
    let r2 = eval_expression(&mut st, "√(2)", None).unwrap();
    assert_eq!(r2.display, "1.414213562");
}

#[test]
fn ui_contract_history_replay_post_result_edit_and_eng_shift() {
    let mut eng = CalcEngine::new();
    // Perform two calculations: 10+5=15, then 20+3=23
    press_all(&mut eng, &["KEY_1", "KEY_0", "KEY_PLUS", "KEY_5", "KEY_EQ"]);
    assert_eq!(eng.last_display, "15");
    press_all(&mut eng, &["KEY_2", "KEY_0", "KEY_PLUS", "KEY_3", "KEY_EQ"]);
    assert_eq!(eng.last_display, "23");

    // Scroll indicator V must be active since history exists
    assert!(eng.display_frame().indicators.contains(&StatusIndicatorId::ScrollV));

    // Press UP twice to reach "10+5", then DOWN back to "20+3"
    press_all(&mut eng, &["KEY_UP"]);
    assert_eq!(eng.display_frame().input_line, "20+3");
    press_all(&mut eng, &["KEY_UP"]);
    assert_eq!(eng.display_frame().input_line, "10+5");
    assert_eq!(eng.last_display, "15");
    press_all(&mut eng, &["KEY_DOWN"]);
    assert_eq!(eng.display_frame().input_line, "20+3");

    // Post-result LEFT resumes editing at end of expression without wiping it
    press_all(&mut eng, &["KEY_LEFT", "KEY_DEL", "KEY_7", "KEY_EQ"]);
    assert_eq!(eng.last_display, "27");

    // ENG & SHIFT+ENG shifting on 1234
    press_all(&mut eng, &["KEY_AC", "KEY_1", "KEY_2", "KEY_3", "KEY_4", "KEY_EQ"]);
    assert_eq!(eng.last_display, "1234");
    press_all(&mut eng, &["KEY_ENG"]);
    assert_eq!(eng.last_display, "1.234×10^3");
    press_all(&mut eng, &["KEY_ENG"]);
    assert_eq!(eng.last_display, "1234×10^0");
    press_all(&mut eng, &["KEY_SHIFT", "KEY_ENG"]);
    assert_eq!(eng.last_display, "1.234×10^3");
    press_all(&mut eng, &["KEY_SHIFT", "KEY_ENG"]);
    assert_eq!(eng.last_display, "0.001234×10^6");
}

#[test]
fn ui_contract_rcl_calc_const_conv_and_calculate_optn() {
    let mut eng = CalcEngine::new();
    // Store A=5, M=10, then open RCL (`SHIFT+STO`) and inspect overview + recall A
    press_all(&mut eng, &["KEY_5", "KEY_EQ", "KEY_STO", "KEY_NEG"]);
    press_all(&mut eng, &["KEY_1", "KEY_0", "KEY_MPLUS"]);
    press_all(&mut eng, &["KEY_SHIFT", "KEY_STO"]);
    assert_eq!(eng.screen, ScreenState::RecallScreen);
    let rcl_frame = eng.display_frame();
    assert!(rcl_frame.output_lines.iter().any(|l| l.contains("A=5")));
    assert!(rcl_frame.output_lines.iter().any(|l| l.contains("M=10")));
    press_all(&mut eng, &["KEY_NEG"]); // recall A
    assert_eq!(eng.last_display, "5");
    assert_eq!(eng.screen, ScreenState::NormalInput);

    // Interactive CALC prompt: `2x+A`, supply x=4, keep A=5 -> 13
    press_all(
        &mut eng,
        &[
            "KEY_AC", "KEY_2", "KEY_X", "KEY_PLUS", "KEY_ALPHA", "KEY_NEG", "KEY_CALC",
        ],
    );
    assert!(matches!(eng.screen, ScreenState::CalcPrompt { .. }));
    assert!(
        eng.display_frame()
            .output_lines
            .iter()
            .any(|l| l == "x = 0")
    );
    press_all(&mut eng, &["KEY_4", "KEY_EQ", "KEY_EQ"]);
    assert_eq!(eng.last_display, "13");
    assert_eq!(eng.state.memory.get_var(VarSlot::X).re_string(), "4");

    // SHIFT+7 CONST menu: Cat 1 (Universal) -> item 3 (`c0` = 299792458) -> '='
    press_all(&mut eng, &["KEY_AC", "KEY_SHIFT", "KEY_7"]);
    assert!(matches!(eng.screen, ScreenState::ConstMenu { category: None, .. }));
    assert_eq!(eng.display_frame().output_lines.len(), 4);
    press_all(&mut eng, &["KEY_1"]); // Cat 1 (Universal: 1:h, 2:ħ, 3:c0, 4:ε0)
    assert!(matches!(eng.screen, ScreenState::ConstMenu { category: Some(0), .. }));
    press_all(&mut eng, &["KEY_3", "KEY_EQ"]);
    assert_eq!(eng.last_display, "299792458");

    // SHIFT+8 CONV menu: 10 [SHIFT+8] -> Cat 1 (Length) -> item 1 (`in>cm`) -> 127/5
    press_all(&mut eng, &["KEY_AC", "KEY_1", "KEY_0", "KEY_SHIFT", "KEY_8"]);
    assert!(matches!(eng.screen, ScreenState::ConvMenu { category: None, .. }));
    press_all(&mut eng, &["KEY_1", "KEY_1", "KEY_EQ"]);
    assert_eq!(eng.last_display, "127/5");

    // Calculate OPTN -> 1:Hyperbolic -> 2:cosh( -> 0 ) = -> 1
    press_all(
        &mut eng,
        &[
            "KEY_AC", "KEY_OPTN", "KEY_1", "KEY_2", "KEY_0", "KEY_RPAREN", "KEY_EQ",
        ],
    );
    assert_eq!(eng.last_display, "1");
}

#[test]
fn ui_contract_full_4_page_setup_submenus_via_physical_keys() {
    let mut eng = CalcEngine::new();

    // Page 1: Angle Unit -> 2:Radian
    press_all(&mut eng, &["KEY_SHIFT", "KEY_MENU"]);
    assert_eq!(eng.display_frame().output_lines.len(), 4);
    press_all(&mut eng, &["KEY_2"]);
    assert!(eng.display_frame().output_lines.iter().any(|l| l.contains("Radian")));
    press_all(&mut eng, &["KEY_2"]);
    assert_eq!(eng.state.setup.angle_unit, AngleUnit::Radian);
    assert!(eng.display_frame().indicators.contains(&StatusIndicatorId::Rad));

    // Page 1: Number Format -> 1:Fix -> 3
    press_all(&mut eng, &["KEY_SHIFT", "KEY_MENU", "KEY_3", "KEY_1", "KEY_3"]);
    assert_eq!(eng.state.setup.number_format, NumberFormat::Fix(3));
    assert!(eng.display_frame().indicators.contains(&StatusIndicatorId::Fix));

    // Page 1: Input/Output -> 3:LineI/LineO
    press_all(&mut eng, &["KEY_SHIFT", "KEY_MENU", "KEY_1", "KEY_3"]);
    assert_eq!(eng.state.setup.input_output, InputOutputFormat::LineILineO);

    // Page 2: Fraction Result -> 1:ab/c (Mixed), Complex -> 2:r∠θ, Stat Freq -> 1:On, Eqn Complex -> 2:Off
    press_all(&mut eng, &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_1", "KEY_1"]);
    assert_eq!(eng.state.setup.fraction_result, FractionResult::Mixed);
    press_all(&mut eng, &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_2", "KEY_2"]);
    assert_eq!(eng.state.setup.complex_format, ComplexFormat::Polar);
    press_all(&mut eng, &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_3", "KEY_1"]);
    assert!(eng.state.setup.stat_freq);
    press_all(&mut eng, &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_4", "KEY_2"]);
    assert!(!eng.state.setup.eqn_complex_roots);

    // Page 3: Table -> 1:f(x), Recurring -> 2:Off, Decimal Mark -> 2:Comma, Digit Sep -> 1:On
    press_all(&mut eng, &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_DOWN", "KEY_1", "KEY_1"]);
    assert_eq!(eng.state.setup.table_mode, TableMode::SingleFx);
    press_all(&mut eng, &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_DOWN", "KEY_2", "KEY_2"]);
    assert!(!eng.state.setup.recurring_dec);
    press_all(&mut eng, &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_DOWN", "KEY_3", "KEY_2"]);
    assert_eq!(eng.state.setup.decimal_mark, DecimalMark::Comma);
    press_all(&mut eng, &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_DOWN", "KEY_4", "KEY_1"]);
    assert!(eng.state.setup.digit_separator);

    // Page 4: Language -> 2:Vietnamese (`SETUP ▲ 1`, manual p. 16), Contrast is closed by AC
    press_all(&mut eng, &["KEY_SHIFT", "KEY_MENU", "KEY_UP", "KEY_1", "KEY_2"]);
    assert_eq!(eng.state.setup.language, UiLanguage::Vietnamese);
    press_all(&mut eng, &["KEY_SHIFT", "KEY_MENU", "KEY_UP", "KEY_2", "KEY_RIGHT"]);
    assert_eq!(eng.screen, ScreenState::Contrast);
    press_all(&mut eng, &["KEY_AC"]);
    assert_eq!(eng.screen, ScreenState::NormalInput);
}

/// Manual, pp. 4-5, 3 and 16; the number of steps is a guess (K-08).
#[test]
fn contrast_keys_change_the_level_and_only_they_do() {
    const OPEN: [&str; 4] = ["KEY_SHIFT", "KEY_MENU", "KEY_UP", "KEY_2"];
    const LIMIT: i8 = SetupState::CONTRAST_LIMIT;
    let frame_contrast = |sess: &mut ConformanceSession| {
        let frame = parse_json(&sess.dispatch_json(r#"{"cmd":"get_frame"}"#)).unwrap();
        frame.get("contrast").and_then(JsonValue::as_f64)
    };
    let mut sess = ConformanceSession::new();
    assert_eq!(frame_contrast(&mut sess), Some(0.0));

    press_all(&mut sess.engine, &OPEN);
    press_all(&mut sess.engine, &["KEY_RIGHT", "KEY_RIGHT", "KEY_LEFT", "KEY_5", "KEY_EQ", "KEY_UP"]);
    assert_eq!(sess.engine.screen, ScreenState::Contrast);
    assert_eq!(sess.engine.state.setup.contrast, 1);
    for _ in 0..40 {
        press_all(&mut sess.engine, &["KEY_RIGHT"]);
    }
    assert_eq!(frame_contrast(&mut sess), Some(1.0));
    for _ in 0..LIMIT {
        press_all(&mut sess.engine, &["KEY_LEFT"]);
    }
    assert_eq!(frame_contrast(&mut sess), Some(0.0));
    for _ in 0..40 {
        press_all(&mut sess.engine, &["KEY_LEFT"]);
    }
    assert_eq!(frame_contrast(&mut sess), Some(-1.0));

    // Also Vietnamese, which the resets keep as well
    press_all(&mut sess.engine, &["KEY_AC", "KEY_SHIFT", "KEY_MENU", "KEY_UP", "KEY_1", "KEY_2"]);
    let kept: [&[&str]; 6] = [
        &["KEY_1", "KEY_PLUS", "KEY_LEFT", "KEY_RIGHT", "KEY_AC"],
        &["KEY_MENU", "KEY_2"],
        &["KEY_SHIFT", "KEY_AC", "KEY_ON"],
        &["KEY_SHIFT", "KEY_9", "KEY_1", "KEY_EQ", "KEY_AC"],
        &["KEY_SHIFT", "KEY_9", "KEY_2", "KEY_EQ", "KEY_AC"],
        &["KEY_SHIFT", "KEY_9", "KEY_3", "KEY_EQ", "KEY_AC"],
    ];
    for keys in kept {
        press_all(&mut sess.engine, keys);
        assert_eq!(sess.engine.state.setup.contrast, -LIMIT, "{keys:?}");
        assert_eq!(sess.engine.state.setup.language, UiLanguage::Vietnamese, "{keys:?}");
    }
}

#[test]
fn ui_contract_json_rpc_get_frame_fields_complete() {
    let mut sess = ConformanceSession::new();
    let r = parse_json(&sess.dispatch_json(r#"{"cmd":"press_key","key":"KEY_MENU"}"#)).unwrap();
    assert_eq!(r.get("status").and_then(JsonValue::as_str), Some("ok"));
    assert_eq!(r.get("screen").and_then(JsonValue::as_str), Some("MainMenu"));
    assert_eq!(r.get("modeCode").and_then(JsonValue::as_str), Some("1"));
    assert!(
        r.get("outputLines")
            .and_then(JsonValue::as_array)
            .is_some_and(|a| a.len() == 3)
    );
    assert!(r.get("cursorIndex").and_then(JsonValue::as_i64).is_some());
    assert!(r.get("scroll").and_then(JsonValue::as_object).is_some());
    assert_eq!(r.get("overwrite").and_then(JsonValue::as_bool), Some(false));
    assert_eq!(r.get("angleUnit").and_then(JsonValue::as_str), Some("Degree"));
    assert_eq!(r.get("ioFormat").and_then(JsonValue::as_str), Some("MathI/MathO"));
    assert_eq!(r.get("baseNRadix").and_then(JsonValue::as_str), Some("DEC"));

    let gf = parse_json(&sess.dispatch_json(r#"{"cmd":"get_frame"}"#)).unwrap();
    assert_eq!(gf.get("screen").and_then(JsonValue::as_str), Some("MainMenu"));
}
