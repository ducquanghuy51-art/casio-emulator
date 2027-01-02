//! Results the calculator gives because it computes with 15 digits, and results shown as multiples of π.
//! Source: fx-580VNX_VI.pdf, printed pages 29-30, 53, 58-66, 72-73, 82, 176, 185 and 188.

use casio_core::controller::CalcEngine;
use casio_core::kernel::dec24::Dec24;
use casio_core::kernel::exact_surd::RealValue;
use casio_core::modes::m11_verify::eval_verify_expression;
use casio_core::state::MachineState;
use casio_core::types::CalcMode;

/// Presses keys written without the `KEY_` prefix and returns what the last line shows.
fn result(keys: &str) -> String {
    let mut eng = CalcEngine::new();
    for key in keys.split_whitespace() {
        eng.press_key(&format!("KEY_{key}")).expect("valid key");
    }
    eng.last_display
}

const RADIAN: &str = "SHIFT MENU 2 2";
const LINE_I: &str = "SHIFT MENU 1 3";
const PI_KEY: &str = "SHIFT EXP";

#[test]
fn e_minus_its_series() {
    // Manual, p. 66: A = 5, then 10, then 15
    for (last, shown) in [("5", "1.615161792×10^-3"), ("1 0", "2.731267×10^-8"), ("1 5", "0")] {
        let series = "SHIFT X FRAC 1 RIGHT X SHIFT INV RIGHT RIGHT 0 RIGHT";
        assert_eq!(result(&format!("ALPHA EXP MINUS {series} {last} EQ")), shown);
    }
}

#[test]
fn differences_have_the_digits_of_the_stored_numbers() {
    // Manual, p. 53: π is 3.14159265358980
    assert_eq!(result("SHIFT EXP MINUS 3 DOT 1 4 1 5 9 2 6 5 EQ"), "3.5898×10^-9");
    assert_eq!(result("MENU 4 AC SHIFT EXP MINUS 3 DOT 1 4 1 5 9 2 6 5 EQ"), "3.5898×10^-9");
    assert_eq!(result("SHIFT EXP EQ ANS MINUS SHIFT EXP EQ"), "0");
    assert_eq!(result("SIN 2 0 RPAREN SQR PLUS COS 2 0 RPAREN SQR MINUS 1 EQ"), "0");
    assert_eq!(result("MENU 2 1 DIV 3 MUL 3 MINUS 1 EQ"), "0");
    // Captures 44 and 45: 𝑒 is 2.71828182845904, in Ans and in a memory too
    for mode in ["", "MENU 2", "MENU 4 AC", "MENU 5 AC"] {
        assert_eq!(result(&format!("{mode} ALPHA EXP MINUS 2 DOT 7 1 8 2 8 1 8 EQ")), "2.845904×10^-8", "{mode}");
    }
    assert_eq!(result("ALPHA EXP EQ ANS MINUS 2 DOT 7 1 8 2 8 1 8 EQ"), "2.845904×10^-8");
    assert_eq!(result("ALPHA EXP STO NEG ALPHA NEG MINUS 2 DOT 7 1 8 2 8 1 8 EQ"), "2.845904×10^-8");
    assert_eq!(result("ALPHA EXP MINUS ALPHA EXP EQ"), "0");
    assert_eq!(result("ALPHA PLUS LN ALPHA EXP RPAREN RPAREN EQ"), "1");
    let logs = "SHIFT X LN ALPHA EXP POW X RIGHT RPAREN RIGHT 1 RIGHT 3 RIGHT";
    assert_eq!(result(&format!("ALPHA PLUS {logs} RPAREN EQ")), "6");
    // Two digits are a residue, five are not
    assert_eq!(result("ALPHA EXP MINUS 2 DOT 7 1 8 2 8 1 8 2 8 4 5 8 9 EQ"), "0");
    assert_eq!(result("ALPHA EXP MINUS 2 DOT 7 1 8 2 8 1 8 2 8 5 9 EQ"), "-1.3096×10^-10");
    // A number next to nothing is no residue
    assert_eq!(result("1 EXP NEG 2 0 PLUS 0 EQ"), "1×10^-20");
    assert_eq!(result("1 EXP NEG 2 0 MINUS 3 EXP NEG 2 0 EQ"), "-2×10^-20");
}

#[test]
fn exact_results_stay_exact() {
    for (keys, shown) in [
        ("SQRT 2 RIGHT SQR MINUS 2 EQ", "0"),
        ("1 FRAC 3 RIGHT MUL 3 MINUS 1 EQ", "0"),
        ("LPAREN SQRT 2 RIGHT PLUS 2 RPAREN MUL SQRT 3 EQ", "√6+2√3"),
        ("LPAREN SQRT 2 RIGHT PLUS 1 RPAREN LPAREN SQRT 2 RIGHT MINUS 1 RPAREN EQ", "1"),
        ("SHIFT EXP DIV 6 EQ", "(1/6)π"),
        ("SHIFT X FRAC 1 RIGHT X SHIFT INV RIGHT RIGHT 0 RIGHT 5 EQ", "163/60"),
        ("2 0 0 DIV 7 MUL 1 4 EQ", "400"),
    ] {
        assert_eq!(result(keys), shown, "{keys}");
    }
}

#[test]
fn decimal_examples_of_the_manual() {
    for (keys, shown) in [
        ("SHIFT LN 5 RIGHT MUL 2 EQ", "296.8263182"),
        ("SHIFT NEG 1 6 RPAREN EQ", "1.204119983"),
        ("LN 9 0 RPAREN EQ", "4.49980967"),
        ("LPAREN NEG 2 RPAREN POW 2 FRAC 3 EQ", "1.587401052"),
        ("SHIFT MENU 3 1 3 2 0 0 DIV 7 MUL 1 4 EQ", "400.000"),
        ("SHIFT MENU 3 1 3 1 0 DIV 3 MUL 3 SHIFT EQ", "10.000"),
    ] {
        assert_eq!(result(keys), shown, "{keys}");
    }
}

#[test]
fn integrals_and_derivatives_show_multiples_of_pi() {
    let square = "INT LPAREN SIN X RPAREN PLUS COS X RPAREN RPAREN SQR RIGHT 0 RIGHT";
    // Manual, p. 63
    assert_eq!(result(&format!("{RADIAN} {square} {PI_KEY} EQ")), "π");
    assert_eq!(result(&format!("{RADIAN} {square} {PI_KEY} EQ SD")), "3.141592654");
    assert_eq!(result(&format!("{RADIAN} {square} {PI_KEY} SHIFT EQ")), "3.141592654");
    assert_eq!(result(&format!("{RADIAN} {square} 1 EQ")), "1.708073418");
    assert_eq!(result(&format!("{RADIAN} INT SIN X RPAREN RIGHT 0 RIGHT {PI_KEY} EQ")), "2");

    assert_eq!(result(&format!("{RADIAN} INT SIN X RPAREN SQR RIGHT 0 RIGHT {PI_KEY} EQ")), "(1/2)π");
    assert_eq!(result(&format!("{RADIAN} SHIFT INT {PI_KEY} X SQR RIGHT 1 EQ")), "6.283185307");
    // Manual, p. 65
    assert_eq!(result(&format!("{RADIAN} SHIFT INT SIN X RPAREN RIGHT {PI_KEY} FRAC 2 EQ")), "0");
    // LineO has no π form
    let line = "INT SIN X RPAREN SQR SHIFT RPAREN 0 SHIFT RPAREN SHIFT EXP RPAREN EQ";
    assert_eq!(result(&format!("{RADIAN} {LINE_I} {line}")), "1.570796327");
}

#[test]
fn only_all_fifteen_digits_make_a_multiple_of_pi() {
    let is_pi = |digits| RealValue::recover_pi(Dec24::parse_str(digits).unwrap()).exact.is_some();
    for yes in ["3.14159265358979", "3.14159265358980", "-1.57079632679490", "0.785398163397448"] {
        assert!(is_pi(yes), "{yes}");
    }
    for no in ["0", "3", "3.14159265358978", "3.14159265358982", "3.141592654", "1.5707963268"] {
        assert!(!is_pi(no), "{no}");
    }
}

#[test]
fn stored_multiples_of_pi_are_right_angles() {
    assert_eq!(result(&format!("{RADIAN} {PI_KEY} EQ SIN ANS RPAREN EQ")), "0");
    assert_eq!(result(&format!("{RADIAN} {PI_KEY} FRAC 2 RIGHT EQ COS ANS RPAREN EQ")), "0");
    assert_eq!(result(&format!("{RADIAN} 1 EXP 6 MUL {PI_KEY} EQ SIN ANS RPAREN EQ")), "0");
}

#[test]
fn verify_compares_stored_numbers() {
    let mut st = MachineState::new();
    st.switch_mode(CalcMode::Verify);
    for (relation, truth) in [
        ("sin(20)^2+cos(20)^2=1", true),
        ("sin(20)^2+cos(20)^2<1", false),
        ("e^(ln(3))≥3", true),
        ("(8÷9)^2-8÷9>0", false),
        ("log(2)<log(3)<log(4)", true),
        ("π=3.141592654", false),
        ("9e99>-9e99", true),
    ] {
        assert_eq!(eval_verify_expression(&mut st, relation).unwrap().result, truth, "{relation}");
    }
}
