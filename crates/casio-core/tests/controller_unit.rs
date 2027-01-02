//! Comprehensive unit tests for M5 Keystroke Controller & 2D/1D Editor:
//!   - `UNDO` (`ALPHA + DEL`)
//!   - `INS` overwrite toggle (`SHIFT + DEL`)
//!   - `DEL` (`KEY_DEL`) including mid-expression and template unwrap
//!   - Error cursor jump (`KEY_LEFT` / `KEY_RIGHT` on `ErrorScreen` -> fix -> re-evaluate)
//!   - `STO` variable storage & recall (`A–F, x, y, z`)
//!   - `SHIFT + 9` Reset Menu (`1: Setup`, `2: Memory`, `3: Initialize All`, and `AC` cancel)

use casio_core::controller::CalcEngine;
use casio_core::controller::menu_fsm::ScreenState;
use casio_core::types::{AngleUnit, CasioErrorCode, StatusIndicatorId, VarSlot};

fn run_keys(eng: &mut CalcEngine, keys: &[&str]) {
    for &k in keys {
        eng.press_key(k)
            .unwrap_or_else(|e| panic!("key '{k}' failed unexpectedly: {e}"));
    }
}

#[test]
fn controller_del_mid_expression_and_template_unwrap() {
    let mut eng = CalcEngine::new();
    // Type "1234", move left twice -> cursor between 2 and 3, press DEL -> "134", press '=' -> 134
    run_keys(
        &mut eng,
        &[
            "KEY_1", "KEY_2", "KEY_3", "KEY_4", "KEY_LEFT", "KEY_LEFT", "KEY_DEL", "KEY_EQ",
        ],
    );
    assert_eq!(eng.last_display, "134");

    // Unwrap empty 2D sqrt template with DEL after prefix "5+"
    eng.reset_all();
    run_keys(
        &mut eng,
        &["KEY_5", "KEY_PLUS", "KEY_SQRT", "KEY_DEL", "KEY_3", "KEY_EQ"],
    );
    assert_eq!(eng.last_display, "8");
}

#[test]
fn controller_ins_overwrite_mode_toggle() {
    let mut eng = CalcEngine::new();
    // Type "123", jump to start (SHIFT+LEFT), toggle INS (SHIFT+DEL), type "9" -> overwrites '1' -> "923"
    run_keys(
        &mut eng,
        &[
            "KEY_1",
            "KEY_2",
            "KEY_3",
            "KEY_SHIFT",
            "KEY_LEFT",
            "KEY_SHIFT",
            "KEY_DEL",
        ],
    );
    assert!(eng.editor.is_overwrite(), "INS should enable overwrite mode");
    run_keys(&mut eng, &["KEY_9"]);
    assert_eq!(eng.editor.to_expression_string(), "923");

    // Toggle INS off -> normal insertion before '2'
    run_keys(&mut eng, &["KEY_SHIFT", "KEY_DEL"]);
    assert!(!eng.editor.is_overwrite(), "second INS should disable overwrite mode");
    run_keys(&mut eng, &["KEY_0", "KEY_EQ"]);
    assert_eq!(eng.last_display, "9023");
}

#[test]
fn controller_undo_restores_insert_and_delete() {
    let mut eng = CalcEngine::new();
    // Type "12+5", delete '5' -> "12+", then ALPHA+DEL (UNDO) restores "12+5", evaluate -> 17
    run_keys(
        &mut eng,
        &[
            "KEY_1", "KEY_2", "KEY_PLUS", "KEY_5", "KEY_DEL", "KEY_ALPHA", "KEY_DEL",
        ],
    );
    assert_eq!(eng.editor.to_expression_string(), "12+5");
    run_keys(&mut eng, &["KEY_EQ"]);
    assert_eq!(eng.last_display, "17");

    // Undo an unintended extra digit insertion
    eng.reset_all();
    run_keys(
        &mut eng,
        &["KEY_4", "KEY_MUL", "KEY_5", "KEY_9", "KEY_ALPHA", "KEY_DEL", "KEY_EQ"],
    );
    assert_eq!(eng.last_display, "20");
}

#[test]
fn controller_error_screen_cursor_jump_and_recovery() {
    let mut eng = CalcEngine::new();
    // Trigger Syntax ERROR with "1++2" (invalid double '+' or trailing op "2+×3")
    run_keys(&mut eng, &["KEY_2", "KEY_PLUS", "KEY_MUL", "KEY_3", "KEY_EQ"]);
    assert_eq!(eng.last_error, Some(CasioErrorCode::SyntaxError));
    assert!(matches!(
        eng.screen,
        ScreenState::ErrorScreen {
            code: CasioErrorCode::SyntaxError,
            ..
        }
    ));

    // Non-navigation key stays on ErrorScreen
    run_keys(&mut eng, &["KEY_5"]);
    assert!(matches!(eng.screen, ScreenState::ErrorScreen { .. }));

    // Press KEY_LEFT to dismiss error and jump cursor to error location inside the expression
    run_keys(&mut eng, &["KEY_LEFT"]);
    assert_eq!(eng.screen, ScreenState::NormalInput);
    assert_eq!(eng.last_error, None);
    let expr_after_jump = eng.editor.to_expression_string();
    assert!(
        expr_after_jump.contains('2') && expr_after_jump.contains('3'),
        "original expression must remain editable after error cursor jump, got '{expr_after_jump}'"
    );

    // Also test KEY_RIGHT error dismiss on Math ERROR (1 ÷ 0) and KEY_AC clear
    eng.reset_all();
    run_keys(&mut eng, &["KEY_1", "KEY_DIV", "KEY_0", "KEY_EQ"]);
    assert_eq!(eng.last_error, Some(CasioErrorCode::MathError));
    run_keys(&mut eng, &["KEY_RIGHT"]);
    assert_eq!(eng.screen, ScreenState::NormalInput);
    assert_eq!(eng.last_error, None);
    // Replace trailing '0' with '2' -> 1÷2 = 1/2
    run_keys(&mut eng, &["KEY_SHIFT", "KEY_RIGHT", "KEY_DEL", "KEY_2", "KEY_EQ"]);
    assert_eq!(eng.last_display, "1/2");

    // KEY_AC clears ErrorScreen completely
    run_keys(&mut eng, &["KEY_1", "KEY_DIV", "KEY_0", "KEY_EQ"]);
    assert_eq!(eng.last_error, Some(CasioErrorCode::MathError));
    run_keys(&mut eng, &["KEY_AC"]);
    assert_eq!(eng.screen, ScreenState::NormalInput);
    assert!(eng.editor.is_empty());
}

#[test]
fn controller_sto_variable_store_and_recall() {
    let mut eng = CalcEngine::new();
    // Compute 6 * 7 = 42, then press STO -> check IND_STO -> press KEY_NEG (variable A)
    run_keys(&mut eng, &["KEY_6", "KEY_MUL", "KEY_7", "KEY_EQ", "KEY_STO"]);
    let frame_sto = eng.display_frame();
    assert!(
        frame_sto.indicators.contains(&StatusIndicatorId::Sto),
        "STO indicator should be active after pressing KEY_STO"
    );

    run_keys(&mut eng, &["KEY_NEG"]);
    assert_eq!(eng.state.memory.get_var(VarSlot::A).re_string(), "42");
    assert!(!eng.state.sto_active, "STO modifier should clear after storing");

    // Recall variable A inside a new expression: 2 * A + 1 = 85
    run_keys(
        &mut eng,
        &[
            "KEY_AC", "KEY_2", "KEY_MUL", "KEY_ALPHA", "KEY_NEG", "KEY_PLUS", "KEY_1", "KEY_EQ",
        ],
    );
    assert_eq!(eng.last_display, "85");
}

#[test]
fn controller_shift_9_reset_menu_all_three_options_and_cancel() {
    let mut eng = CalcEngine::new();

    // 1. Setup custom angle (Radian) + store variable A = 99
    eng.state.setup.angle_unit = AngleUnit::Radian;
    run_keys(&mut eng, &["KEY_9", "KEY_9", "KEY_EQ", "KEY_STO", "KEY_NEG"]);
    assert_eq!(eng.state.memory.get_var(VarSlot::A).re_string(), "99");

    // Open SHIFT+9 Reset Menu -> select 3 -> cancel with AC (nothing should reset!)
    run_keys(&mut eng, &["KEY_SHIFT", "KEY_9"]);
    assert_eq!(eng.screen, ScreenState::ResetMenu { pending_confirm: None });
    run_keys(&mut eng, &["KEY_3"]);
    assert_eq!(
        eng.screen,
        ScreenState::ResetMenu {
            pending_confirm: Some(3)
        }
    );
    run_keys(&mut eng, &["KEY_AC"]);
    assert_eq!(eng.screen, ScreenState::NormalInput);
    assert_eq!(eng.state.setup.angle_unit, AngleUnit::Radian);
    assert_eq!(eng.state.memory.get_var(VarSlot::A).re_string(), "99");

    // 2. SHIFT+9 -> 1 (Setup Data) -> '=': resets angle_unit to Degree, keeps variable A = 99
    run_keys(&mut eng, &["KEY_SHIFT", "KEY_9", "KEY_1", "KEY_EQ"]);
    assert_eq!(eng.screen, ScreenState::ResetDone { choice: 1 });
    run_keys(&mut eng, &["KEY_7"]);
    assert_eq!(eng.screen, ScreenState::ResetDone { choice: 1 }, "only AC leaves the Reset! screen");
    run_keys(&mut eng, &["KEY_AC"]);
    assert_eq!(eng.screen, ScreenState::NormalInput);
    assert_eq!(eng.state.setup.angle_unit, AngleUnit::Degree);
    assert_eq!(eng.state.memory.get_var(VarSlot::A).re_string(), "99");

    // 3. Set Radian again, then SHIFT+9 -> 2 (Memory) -> '=': clears A to 0, keeps Radian
    eng.state.setup.angle_unit = AngleUnit::Radian;
    run_keys(&mut eng, &["KEY_SHIFT", "KEY_9", "KEY_2", "KEY_EQ", "KEY_AC"]);
    assert_eq!(eng.state.setup.angle_unit, AngleUnit::Radian);
    assert_eq!(eng.state.memory.get_var(VarSlot::A).re_string(), "0");

    // 4. Store A = 77 again, keep Radian, then SHIFT+9 -> 3 (Initialize All) -> '=': resets BOTH
    run_keys(&mut eng, &["KEY_7", "KEY_7", "KEY_EQ", "KEY_STO", "KEY_NEG"]);
    assert_eq!(eng.state.memory.get_var(VarSlot::A).re_string(), "77");
    run_keys(&mut eng, &["KEY_SHIFT", "KEY_9", "KEY_3", "KEY_EQ", "KEY_AC"]);
    assert_eq!(eng.state.setup.angle_unit, AngleUnit::Degree);
    assert_eq!(eng.state.memory.get_var(VarSlot::A).re_string(), "0");
}
