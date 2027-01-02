//! PLAN-006 M1: inputs that used to give a wrong number without any error.
//! Sources: fx-580VNX_VI.pdf pages 34 (fractions), 40 (ENG), 41-42 (engineer symbols), 49 (STO).

use casio_core::controller::{CalcEngine, ScreenState};

/// Presses keys written without the `KEY_` prefix.
fn press(eng: &mut CalcEngine, keys: &str) {
    for key in keys.split_whitespace() {
        eng.press_key(&format!("KEY_{key}")).expect("valid key");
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

const LINE_I: &str = "SHIFT MENU 1 3";
const ENGINEER_ON: &str = "SHIFT MENU 4 1";

#[test]
fn sto_evaluates_the_expression_first() {
    let mut eng = run("3 PLUS 5 STO NEG");
    assert_eq!(eng.display_frame().input_line, "3+5→A");
    assert_eq!(eng.last_display, "8");
    press(&mut eng, "AC ALPHA NEG EQ");
    assert_eq!(eng.last_display, "8");

    assert_eq!(result("4 MUL 6 STO X AC X EQ"), "24");
    assert_eq!(result("4 MUL 6 STO LPAREN AC X EQ"), "24");
    // Ans follows STO, and a shown result is stored as is
    assert_eq!(result("3 PLUS 5 STO NEG AC ANS EQ"), "8");
    assert_eq!(result("5 EQ STO NEG AC ALPHA NEG EQ"), "5");
}

#[test]
fn sto_line_can_be_executed_and_accumulated_again() {
    // A = A+1, repeated with `=`
    assert_eq!(result("5 STO NEG AC ALPHA NEG PLUS 1 STO NEG EQ EQ AC ALPHA NEG EQ"), "8");
    assert_eq!(result("3 PLUS 5 STO NEG MPLUS AC ALPHA MPLUS EQ"), "8");
    // Storing again from the edited line replaces the target
    let eng = run("3 PLUS 5 STO NEG LEFT STO DMS");
    assert_eq!(eng.display_frame().input_line, "3+5→B");
}

#[test]
fn sto_keeps_the_variable_when_the_expression_fails() {
    let mut eng = run("5 EQ STO NEG AC 3 PLUS STO NEG");
    assert!(matches!(eng.screen, ScreenState::ErrorScreen { .. }));
    press(&mut eng, "AC ALPHA NEG EQ");
    assert_eq!(eng.last_display, "5");
}

#[test]
fn sto_m_overwrites_independent_memory() {
    assert_eq!(result("5 MPLUS AC 7 STO MPLUS AC ALPHA MPLUS EQ"), "7");
    assert_eq!(result("5 MPLUS AC 0 STO MPLUS AC ALPHA MPLUS EQ"), "0");
}

#[test]
fn sto_after_recall_stores_the_recalled_value() {
    assert_eq!(
        result("5 STO NEG AC 9 EQ SHIFT STO NEG STO DMS AC ALPHA DMS EQ"),
        "5"
    );
}

#[test]
fn sto_works_outside_calculate_and_never_in_verify() {
    assert_eq!(result("MENU 2 1 PLUS ENG STO NEG AC ALPHA NEG MUL 2 EQ"), "2+2i");
    // A matrix has no scalar value: A must not silently receive the old Ans
    assert_eq!(
        result("9 EQ MENU 4 1 1 1 7 EQ AC OPTN 3 STO NEG MENU 1 ALPHA NEG EQ"),
        "0"
    );
    assert_eq!(result("9 EQ MENU DMS 1 STO NEG MENU 1 ALPHA NEG EQ"), "0");
}

#[test]
fn mixed_fraction_template() {
    let mut eng = run("SHIFT FRAC 2 RIGHT 1 RIGHT 3");
    assert_eq!(eng.display_frame().input_line, "(2)⌟(1)⌟(3)");
    press(&mut eng, "EQ");
    assert_eq!(eng.last_display, "7/3");

    assert_eq!(result("SHIFT FRAC 2 RIGHT 1 DOWN 3 EQ"), "7/3");
    assert_eq!(result("SHIFT FRAC 2 RIGHT 1 DOWN 3 UP DEL 2 EQ"), "8/3");
    assert_eq!(result("SHIFT FRAC NEG 2 RIGHT 1 RIGHT 3 EQ"), "-7/3");
    assert_eq!(result("NEG SHIFT FRAC 2 RIGHT 1 RIGHT 3 EQ"), "-7/3");
    assert_eq!(result("SHIFT FRAC 2 RIGHT 1 RIGHT 3 RIGHT PLUS 1 EQ"), "10/3");
    let eng = run("SHIFT FRAC 2 RIGHT 1 EQ");
    assert!(matches!(eng.screen, ScreenState::ErrorScreen { .. }));
}

#[test]
fn mixed_fraction_cursor_offsets() {
    for (keys, before_cursor) in [
        ("SHIFT FRAC 2", "(2"),
        ("SHIFT FRAC 2 RIGHT 1", "(2)⌟(1"),
        ("SHIFT FRAC 2 RIGHT 1 RIGHT 3", "(2)⌟(1)⌟(3"),
    ] {
        let frame = run(keys).display_frame();
        assert_eq!(&frame.input_line[..frame.cursor_index], before_cursor);
    }
}

#[test]
fn line_input_uses_the_fraction_mark() {
    assert_eq!(result(&format!("{LINE_I} 2 FRAC 1 FRAC 3 EQ")), "7/3");
    assert_eq!(result(&format!("{LINE_I} 2 FRAC 3 PLUS 1 FRAC 2 EQ")), "7/6");
    assert_eq!(result(&format!("{LINE_I} NEG 2 FRAC 1 FRAC 3 EQ")), "-7/3");
    let eng = run(&format!("{LINE_I} 1 FRAC 2 FRAC 3 FRAC 4 EQ"));
    assert!(matches!(eng.screen, ScreenState::ErrorScreen { .. }));
}

#[test]
fn engineer_symbols_do_not_depend_on_the_setting() {
    assert_eq!(result("5 OPTN 3 7 EQ"), "5000000");
    assert_eq!(result("5 OPTN 3 DMS EQ"), "5×10^18");
    assert_eq!(result("5 OPTN 3 NEG EQ"), "5×10^15");
    for (key, want) in [
        ("1", "5×10^-3"),
        ("2", "5×10^-6"),
        ("3", "5×10^-9"),
        ("4", "5×10^-12"),
        ("5", "5×10^-15"),
        ("6", "5000"),
        ("8", "5000000000"),
        ("9", "5×10^12"),
    ] {
        // `SHIFT` `=` gives the decimal form of exact results such as 1/200
        assert_eq!(result(&format!("5 OPTN 3 {key} SHIFT EQ")), want, "symbol {key}");
    }
}

#[test]
fn m_and_e_stay_variables_when_engineer_symbol_is_on() {
    assert_eq!(
        result(&format!("5 STO MPLUS {ENGINEER_ON} AC 2 ALPHA MPLUS EQ")),
        "10"
    );
    assert_eq!(
        result(&format!("5 STO COS {ENGINEER_ON} AC 2 ALPHA COS EQ")),
        "10"
    );
}

#[test]
fn engineer_symbol_manual_example() {
    let mut eng = run(&format!("{ENGINEER_ON} 9 9 9 OPTN 3 6 PLUS 2 5 OPTN 3 6 EQ"));
    assert_eq!(eng.display_frame().input_line, "999𝐤+25𝐤");
    assert_eq!(eng.last_display, "1.024𝐌");
    for (keys, want) in [
        ("ENG", "1024𝐤"),
        ("ENG", "1024000"),
        ("SHIFT ENG", "1024𝐤"),
    ] {
        press(&mut eng, keys);
        assert_eq!(eng.last_display, want);
    }
}

#[test]
fn eng_left_shifts_on_the_first_press() {
    let mut eng = run("1 2 3 EQ SHIFT ENG");
    assert_eq!(eng.last_display, "0.123×10^3");
    press(&mut eng, "SHIFT ENG");
    assert_eq!(eng.last_display, "0.000123×10^6");

    let mut eng = run("1 2 3 4 EQ ENG");
    assert_eq!(eng.last_display, "1.234×10^3");
    press(&mut eng, "ENG");
    assert_eq!(eng.last_display, "1234×10^0");
}

/// PLAN-006 M6, found by comparing with the fallback engine.
#[test]
fn exponent_key_without_digits_is_not_the_variable_e() {
    assert_eq!(result("2 EXP EQ"), "Syntax ERROR");
    assert_eq!(result("7 EXP 3 EXP EQ"), "Syntax ERROR");
    assert_eq!(result("3 STO COS AC 2 ALPHA COS EQ"), "6");
}

/// Manual, p. 183: powers and the functions typed after a value share a level, from left to right.
#[test]
fn what_follows_a_power_applies_to_all_of_it() {
    assert_eq!(result(&format!("{LINE_I} 2 POW 3 RPAREN SQR EQ")), "64");
    assert_eq!(result("2 POW 3 RIGHT SQR EQ"), "64");
    assert_eq!(result("2 POW 3 RIGHT INV EQ"), "1/8");
    assert_eq!(result("2 POW 3 SQR EQ"), "512");
    assert_eq!(result("2 POW 3 POW 2 EQ"), "512");
    assert_eq!(result("NEG 2 POW 2 RIGHT EQ"), "-4");
}

/// Manual, p. 184: the stacks hold what waits, and nothing waits in a sum.
#[test]
fn long_sum_does_not_fill_the_stack() {
    for (mode, terms) in [("1", 60), ("2", 40)] {
        let sum = vec!["1"; terms].join(" PLUS ");
        assert_eq!(result(&format!("MENU {mode} {sum} EQ")), terms.to_string());
    }
}
