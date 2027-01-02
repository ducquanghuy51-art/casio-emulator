//! PLAN-007: what the memories keep and how results are first shown.
//! Sources: fx-580VNX_VI.pdf pages 28-32 (`LineO`), 45 (history), 47-51 (memories), 73 (Rnd).

use casio_core::controller::CalcEngine;
use casio_core::types::ScreenView;

fn press(eng: &mut CalcEngine, keys: &str) {
    for token in keys.split_whitespace() {
        let (key, count) = token.split_once('*').unwrap_or((token, "1"));
        for _ in 0..count.parse().unwrap() {
            eng.press_key(&format!("KEY_{key}")).expect("valid key");
        }
    }
}

fn run(keys: &str) -> CalcEngine {
    let mut eng = CalcEngine::new();
    press(&mut eng, keys);
    eng
}

fn result(keys: &str) -> String {
    run(keys).last_display
}

fn recall(eng: &mut CalcEngine) -> Vec<(&'static str, String)> {
    press(eng, "SHIFT STO");
    match eng.display_frame().view {
        Some(ScreenView::Recall { vars }) => vars,
        other => panic!("{other:?}"),
    }
}

const LINE_I: &str = "SHIFT MENU 1 3";

/// Pages 28, 29 and 32, `LineI/LineO`.
#[test]
fn line_o_shows_a_fraction_first_when_one_was_typed() {
    for (keys, forms) in [
        ("1 FRAC 7 EQ", ["1/7", "0.(142857)", "0.1428571429", "1/7"]),
        ("1 DIV 7 EQ", ["0.1428571429", "1/7", "0.(142857)", "0.1428571429"]),
        ("1 DIV 5 EQ", ["0.2", "1/5", "0.2", "1/5"]),
        ("1 MINUS 4 FRAC 5 EQ", ["1/5", "0.2", "1/5", "0.2"]),
        // A fraction stays one in the memories
        ("1 FRAC 5 STO NEG AC ALPHA NEG MUL 2 EQ", ["2/5", "0.4", "2/5", "0.4"]),
        ("1 DIV 5 STO NEG AC ALPHA NEG MUL 2 EQ", ["0.4", "2/5", "0.4", "2/5"]),
    ] {
        let recurring = if keys.contains('7') { "SHIFT MENU DOWN DOWN 2 1" } else { "" };
        let mut eng = run(&format!("{recurring} {LINE_I} {keys}"));
        for form in forms {
            assert_eq!(eng.last_display, form, "{keys}");
            press(&mut eng, "SD");
        }
    }
}

/// Page 49: the picture of the `RECALL` screen.
#[test]
fn recall_screen_of_the_manual() {
    let mut eng = run(concat!(
        "3 PLUS 5 STO NEG SQRT 2 RIGHT STO DMS SHIFT EXP STO INV ",
        "DOT 4 2 8 5 7 1 4 2 8 5 7 STO SIN 1 FRAC 3 RIGHT STO COS SQRT 7 RIGHT STO TAN ",
        "7 2 1 5 0 0 0 0 0 0 0 STO MPLUS 4 MUL 6 STO LPAREN ",
        "2 DMS 1 5 DMS 1 8 DMS STO RPAREN NEG 3 STO SD"
    ));
    let expected = [
        ("A", "8"),
        ("B", "√(2)"),
        ("C", "3.14159265"),
        ("D", "0.42857142"),
        ("E", "1⌟3"),
        ("F", "√(7)"),
        ("x", "24"),
        ("y", "2°15'18\""),
        ("z", "-3"),
        ("M", "7.215×10^10"),
    ];
    assert_eq!(recall(&mut eng), expected.map(|(name, text)| (name, text.to_string())));
    // Page 50: always in Norm 1
    press(&mut eng, "AC SHIFT MENU 3 1 2");
    assert_eq!(recall(&mut eng)[0].1, "8");
}

#[test]
fn memories_keep_fractions_and_roots() {
    assert_eq!(result("SQRT 2 EQ ANS EQ"), "√2");
    assert_eq!(result("SQRT 2 EQ ANS SQR EQ"), "2");
    assert_eq!(result("1 DIV 3 STO NEG AC ALPHA NEG MUL 3 EQ"), "1");
    assert_eq!(result("SQRT 2 RIGHT PLUS SQRT 3 EQ ANS EQ"), "√3+√2");
    assert_eq!(result("1 FRAC 3 EQ 0 STO MPLUS 1 FRAC 3 RIGHT MPLUS MPLUS ALPHA MPLUS EQ"), "2/3");
    // π is kept as a number
    assert_eq!(result("SHIFT EXP EQ ANS EQ"), "3.141592654");
    assert_eq!(result("2 DMS 3 0 DMS 0 DMS EQ ANS EQ"), "2°30'0\"");
}

/// Page 47: `RECALL` is one of the keys that change `Ans`.
#[test]
fn recall_changes_ans() {
    let mut eng = run("8 STO NEG 5 EQ SHIFT STO NEG");
    assert_eq!(eng.last_display, "8");
    press(&mut eng, "PLUS 1 EQ");
    assert_eq!(eng.last_display, "9");
}

/// Page 51: `M+` adds the value on the screen.
#[test]
fn m_plus_adds_the_shown_result() {
    let mut eng = run("5 EQ PLUS 1 EQ MPLUS");
    assert_eq!(eng.last_display, "6");
    press(&mut eng, "AC ALPHA MPLUS EQ");
    assert_eq!(eng.last_display, "6");
    assert_eq!(result("2 3 PLUS 9 MPLUS 5 3 MINUS 6 MPLUS 4 5 MUL 2 SHIFT MPLUS 9 9 DIV 3 MPLUS SHIFT STO MPLUS"), "22");
}

/// Page 73.
#[test]
fn rnd_rounds_the_shown_result() {
    let mut eng = run("SHIFT MENU 3 1 3 2 0 0 DIV 7 EQ SHIFT 0");
    assert_eq!(eng.display_frame().input_line, "Rnd(Ans");
    press(&mut eng, "EQ");
    assert_eq!(eng.last_display, "28.571");
    press(&mut eng, "MUL 1 4 EQ");
    assert_eq!(eng.last_display, "399.994");
}

/// Page 45: `ON` and another `Input/Output` erase the history.
#[test]
fn history_is_erased() {
    assert_eq!(run("1 PLUS 1 EQ AC UP").display_frame().input_line, "1+1");
    for keys in ["ON", "SHIFT MENU 1 3"] {
        assert_eq!(run(&format!("1 PLUS 1 EQ {keys} AC UP")).display_frame().input_line, "", "{keys}");
    }
}

#[test]
fn letters_that_start_another_word() {
    // 3×C×2, not the combinations of 3 and 2
    assert_eq!(result("5 STO INV AC 3 ALPHA INV LPAREN 2 RPAREN EQ"), "30");
    assert_eq!(result("5 STO INV AC 3 ALPHA INV LPAREN 2 RPAREN EQ UP EQ"), "30");
    // As for any variable, a number cannot follow
    assert_eq!(result("3 ALPHA INV 2 EQ"), "Syntax ERROR");
    assert_eq!(result("3 ALPHA NEG 2 EQ"), "Syntax ERROR");
    assert_eq!(result("1 0 SHIFT DIV 4 EQ"), "210");
    // 6÷Rnd(4), not 6÷R
    assert_eq!(result("6 DIV SHIFT 0 4 RPAREN EQ"), "1.5");
    assert_eq!(result("6 DIV SHIFT 0 4 RPAREN EQ UP EQ"), "1.5");
}

/// Pages 47, 49 and 51: `STO` and `M+` take the shown result, of a former calculation too.
#[test]
fn former_results_are_stored_and_added() {
    assert_eq!(result("1 PLUS 1 EQ 5 EQ UP UP STO NEG AC ALPHA NEG EQ"), "2");
    assert_eq!(result("5 EQ PLUS 1 EQ UP MPLUS AC ALPHA MPLUS EQ"), "6");
    assert_eq!(result("1 FRAC 3 EQ 5 EQ UP UP STO NEG AC ALPHA NEG EQ"), "1/3");
    // It leaves the screen when the history is erased
    let eng = run("1 PLUS 1 EQ 5 EQ UP UP SHIFT MENU 1 4");
    assert_eq!(eng.display_frame().input_line, "");
}

#[test]
fn recall_screen_keeps_all_ten_digits() {
    let shown = |keys: &str| recall(&mut run(&format!("{keys} STO NEG")))[0].1.clone();
    assert_eq!(shown("NEG 1 2 3 4 5 6 7 8 9 0"), "-1234567890");
    assert_eq!(shown("1 2 3 4 5 6 7 8 9 DOT 1"), "123456789");
    assert_eq!(shown("NEG 1 DOT 2 3 4 5 6 7 8 9 EXP 2 0"), "-1.2345×10^20");
}

/// Only a typed fraction counts in `LineI`, and both outputs keep the same number.
#[test]
fn line_i_numbers_in_the_memories() {
    assert_eq!(result(&format!("{LINE_I} 2 SHIFT POW 1 DIV 4 RPAREN EQ")), "0.5");
    for output in ["SHIFT MENU 1 3", "SHIFT MENU 1 4"] {
        let stored = |keys: &str| recall(&mut run(&format!("{output} {keys} STO NEG")))[0].1.clone();
        assert_eq!(stored("SQRT 2 RPAREN"), "1.41421356");
        assert_eq!(stored("1 DIV 3 SHIFT EQ"), "0.33333333");
        assert_eq!(stored("1 FRAC 3 SHIFT EQ"), "1⌟3");
    }
}
