//! Sexagesimal values, recurring decimals, multi-statements, repeated CALC, statistics in an
//! expression and digit separators (PLAN-006, M5). Page numbers are those printed in the manual.

use casio_core::controller::{CalcEngine, ScreenState};
use casio_core::types::{CasioErrorCode, ScreenView, StatusIndicatorId};

fn press(eng: &mut CalcEngine, keys: &str) {
    for token in keys.split_whitespace() {
        let (key, times) = token.split_once('*').unwrap_or((token, "1"));
        for _ in 0..times.parse::<usize>().unwrap() {
            eng.press_key(&format!("KEY_{key}")).unwrap();
        }
    }
}

fn after(keys: &str) -> CalcEngine {
    let mut eng = CalcEngine::new();
    press(&mut eng, keys);
    eng
}

fn result(keys: &str) -> String {
    let eng = after(keys);
    assert_eq!(eng.screen, ScreenState::NormalInput, "{keys}");
    eng.last_display
}

fn error(keys: &str) -> CasioErrorCode {
    match after(keys).screen {
        ScreenState::ErrorScreen { code, .. } => code,
        other => panic!("{keys}: expected an error, got {other:?}"),
    }
}

fn prompt(eng: &CalcEngine) -> (&'static str, String) {
    match eng.display_frame().view {
        Some(ScreenView::Prompt { name, value, .. }) => (name, value),
        other => panic!("expected a prompt on {:?}, got {other:?}", eng.screen),
    }
}

fn has(eng: &CalcEngine, indicator: StatusIndicatorId) -> bool {
    eng.display_frame().indicators.contains(&indicator)
}

/// x = 0…7, 9, 10 with frequencies: pp. 128–132.
const ONE_VAR: &str = "SHIFT MENU DOWN 3 1 MENU 6 1 0 EQ 1 EQ 2 EQ 3 EQ 4 EQ 5 EQ 6 EQ 7 EQ 9 EQ 1 0 EQ \
    RIGHT UP*10 1 EQ 2 EQ 1 EQ 2 EQ 2 EQ 2 EQ 3 EQ 4 EQ 2 EQ 1 EQ AC";
/// y = a + bx: pp. 135–137.
const TWO_VAR: &str = "MENU 6 2 1 EQ 1 DOT 2 EQ 1 DOT 5 EQ 1 DOT 6 EQ 1 DOT 9 EQ 2 DOT 1 EQ 2 DOT 4 EQ \
    2 DOT 5 EQ 2 DOT 7 EQ 3 EQ RIGHT UP*10 1 EQ 1 DOT 1 EQ 1 DOT 2 EQ 1 DOT 3 EQ 1 DOT 4 EQ \
    1 DOT 5 EQ 1 DOT 6 EQ 1 DOT 7 EQ 1 DOT 8 EQ 2 EQ AC";

#[test]
fn degrees_minutes_and_seconds() {
    // pp. 38–39
    assert_eq!(result("2 DMS 0 DMS 3 0 DMS EQ"), "2°0'30\"");
    assert_eq!(
        result("2 DMS 2 0 DMS 3 0 DMS PLUS 0 DMS 3 9 DMS 3 0 DMS EQ"),
        "3°0'0\""
    );
    assert_eq!(result("2 DOT 2 5 5 EQ DMS"), "2°15'18\"");
    assert_eq!(result("2 DOT 2 5 5 EQ DMS DMS"), "2.255");
    assert_eq!(result("SIN 3 0 DMS 0 DMS 0 DMS RPAREN EQ"), "1/2");
    assert_eq!(error("2 DMS 2 0 DMS 3 0 EQ"), CasioErrorCode::SyntaxError);
}

#[test]
fn recurring_decimals() {
    // pp. 25–26
    assert_eq!(
        result("1 DOT ALPHA SQRT 0 2 1 RIGHT PLUS 2 DOT ALPHA SQRT 3 1 2 EQ"),
        "10/3"
    );
    assert_eq!(
        result("1 DOT ALPHA SQRT 0 2 1 RIGHT PLUS 2 DOT ALPHA SQRT 3 1 2 EQ SD"),
        "3.(3)"
    );
    assert_eq!(result("1 DOT 5 LPAREN 3 RPAREN EQ"), "9/2", "a product");
    let eng = after("SHIFT MENU 1 3 1 DOT ALPHA SQRT 2");
    assert_eq!(eng.display_frame().input_line, "1.2", "no template in LineI");
}

#[test]
fn statements_run_one_at_a_time() {
    // p. 39
    let mut eng = after("3 PLUS 3 ALPHA INT 3 MUL 3 EQ");
    assert_eq!(eng.last_display, "6");
    assert!(has(&eng, StatusIndicatorId::Disp));
    press(&mut eng, "EQ");
    assert_eq!(eng.last_display, "9");
    assert!(!has(&eng, StatusIndicatorId::Disp));

    assert_eq!(result("3 ALPHA INT ANS SQR EQ EQ"), "9", "Ans of the first");
    assert_eq!(error("1 ALPHA INT 1 DIV 0 EQ EQ"), CasioErrorCode::MathError);
    assert_eq!(error("1 PLUS 1 ALPHA INT EQ"), CasioErrorCode::SyntaxError);
}

#[test]
fn calc_runs_again_after_a_result() {
    // pp. 75–77
    let mut eng = after("3 ALPHA NEG PLUS ALPHA DMS CALC 5 EQ 1 0 EQ");
    assert_eq!(prompt(&eng), ("B", "10".into()));
    press(&mut eng, "EQ");
    assert_eq!(eng.last_display, "25");
    press(&mut eng, "EQ");
    assert_eq!(prompt(&eng), ("A", "5".into()));
    press(&mut eng, "1 0 EQ 2 0 EQ EQ");
    assert_eq!(eng.last_display, "50");

    let mut eng = after("X PLUS ALPHA RPAREN ALPHA INT X MUL 2 CALC 3 EQ 4 EQ EQ");
    assert_eq!(eng.last_display, "7");
    press(&mut eng, "EQ");
    assert_eq!(eng.last_display, "6");
    press(&mut eng, "EQ");
    assert_eq!(prompt(&eng).0, "x");

    // y = x + 2A
    assert_eq!(
        result("ALPHA RPAREN ALPHA CALC X PLUS 2 ALPHA NEG CALC 1 EQ 1 EQ EQ"),
        "3"
    );
}

#[test]
fn calc_and_memory_in_complex() {
    // p. 76: A + Bi ▸r∠θ
    let polar = "MENU 2 ALPHA NEG PLUS ALPHA DMS ENG OPTN DOWN 1 CALC SQRT 3 RPAREN EQ 1 EQ EQ";
    assert_eq!(result(polar), "2∠30");
    assert_eq!(
        result(&format!("{polar} EQ 1 EQ SQRT 3 RPAREN EQ EQ")),
        "2∠60"
    );
    assert_eq!(result("MENU 2 X PLUS 1 CALC 1 PLUS 2 ENG EQ EQ"), "2+2i");
    assert_eq!(
        result("MENU 2 1 PLUS 2 ENG MPLUS 3 MPLUS ALPHA MPLUS EQ"),
        "4+2i"
    );
}

#[test]
fn one_variable_statistics_in_an_expression() {
    for (keys, value) in [
        ("OPTN DOWN 1 2 EQ", "672"),
        ("OPTN DOWN 1 1 EQ", "102"),
        ("OPTN DOWN 2 1 EQ", "5.1"),
        ("OPTN DOWN 2 3 EQ", "2.754995463"),
        ("OPTN DOWN 2 6 EQ", "20"),
        ("OPTN DOWN 3 5 EQ", "10"),
        ("OPTN DOWN 4 1 3 OPTN DOWN 4 4 RPAREN EQ", "0.22296"),
        ("OPTN DOWN 4 3 7 OPTN DOWN 4 4 RPAREN EQ", "0.24521"),
        ("2 OPTN DOWN 2 6 PLUS 1 EQ", "41"),
    ] {
        assert_eq!(result(&format!("{ONE_VAR} {keys}")), value, "{keys}");
    }
    assert_eq!(
        error("MENU 6 1 5 EQ AC OPTN DOWN 2 5 EQ"),
        CasioErrorCode::MathError,
        "sx of one value"
    );
}

#[test]
fn regression_values_in_an_expression() {
    for (keys, value) in [
        ("OPTN DOWN 1 5 EQ", "30.96"),
        ("OPTN DOWN 2 3 EQ", "0.63"),
        ("OPTN DOWN 3 4 EQ", "2"),
        ("OPTN DOWN 4 1 EQ", "0.5043587805"),
        ("OPTN DOWN 4 2 EQ", "0.4802217183"),
        ("OPTN DOWN 4 3 EQ", "0.9952824846"),
        // a + 10b and back
        ("1 0 OPTN DOWN 4 5 EQ", "5.306575964"),
        // a × cos 60°, not the function cos⁻¹
        ("OPTN DOWN 4 1 COS 6 0 RPAREN EQ", "0.2521793903"),
        ("1 0 OPTN DOWN 4 5 EQ ANS OPTN DOWN 4 4 EQ", "10"),
    ] {
        assert_eq!(result(&format!("{TWO_VAR} {keys}")), value, "{keys}");
    }
}

#[test]
fn statistics_keeps_earlier_calculations_on_the_screen() {
    let eng = after(&format!(
        "{ONE_VAR} OPTN DOWN 1 2 EQ OPTN DOWN 1 1 EQ OPTN DOWN 2 6 EQ"
    ));
    match eng.display_frame().view {
        Some(ScreenView::Input { transcript, .. }) => {
            let rows: Vec<(&str, &str)> =
                transcript.iter().map(|(line, result)| (line.as_str(), result.as_str())).collect();
            // The screen shows as many of the last ones as fit
            assert_eq!(rows, [("Σx²", "672"), ("Σx", "102")]);
        }
        other => panic!("{other:?}"),
    }
    assert!(!has(&eng, StatusIndicatorId::ScrollV));
}

#[test]
fn digits_are_separated_in_whole_numbers() {
    const ON: &str = "SHIFT MENU DOWN*2 4 1";
    assert_eq!(result(&format!("{ON} 1 2 3 4 5 6 7 EQ")), "1,234,567");
    assert_eq!(result(&format!("{ON} 1 2 3 EQ")), "123");
    assert_eq!(result(&format!("{ON} NEG 1 2 3 4 EQ")), "-1,234");
    assert_eq!(result("1 2 3 4 5 6 7 EQ"), "1234567");
}

#[test]
fn a_recalled_calculation_converts_its_own_value() {
    assert_eq!(result("1 DIV 3 EQ 5 EQ UP UP SD"), "0.(3)");
    assert_eq!(result("5 EQ 1 2 EQ UP UP DMS"), "5°0'0\"");
}

#[test]
fn switching_off_leaves_no_result_behind() {
    let eng = after("2 ALPHA INT 3 EQ SHIFT AC");
    assert_eq!(eng.display_frame().input_line, "");
    assert!(!has(&eng, StatusIndicatorId::Disp));
}
