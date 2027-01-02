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

/// Manual, p. 185: the stacks hold what waits, and nothing waits in a sum.
#[test]
fn long_sum_does_not_fill_the_stack() {
    for (mode, terms) in [("1", 60), ("2", 40)] {
        let sum = vec!["1"; terms].join(" PLUS ");
        assert_eq!(result(&format!("MENU {mode} {sum} EQ")), terms.to_string());
    }
}

fn times(key: &str, count: usize) -> String {
    vec![key; count].join(" ")
}

/// Manual, p. 185: in the figure each open bracket is a command, next to the operators that wait.
#[test]
fn open_brackets_fill_the_command_stack() {
    let figure = "2 MUL LPAREN LPAREN 3 PLUS 4 MUL LPAREN 5 PLUS 4 RPAREN DIV 3 RPAREN DIV 5 RPAREN PLUS 8 EQ";
    assert_eq!(result(figure), "14");
    // Its 7 commands, and as many brackets in front as still fit
    for (brackets, shown) in [(17, "14"), (18, "Stack ERROR")] {
        assert_eq!(result(&format!("{} {figure}", times("LPAREN", brackets))), shown);
    }
    // Calculate, Complex, Base-N, Matrix, Vector
    for mode in ["1", "2", "3", "4 AC", "5 AC"] {
        for (brackets, shown) in [(24, "7"), (25, "Stack ERROR"), (150, "Stack ERROR")] {
            let line = format!("MENU {mode} {} 7 EQ", times("LPAREN", brackets));
            assert_eq!(result(&line), shown, "{line}");
        }
        // A closed bracket leaves the stack
        let closed = vec!["LPAREN 1 RPAREN"; 30].join(" PLUS ");
        assert_eq!(result(&format!("MENU {mode} {closed} EQ")), "30");
    }
}

#[test]
fn a_function_and_its_bracket_are_one_command() {
    for (count, shown) in [(24, "0"), (25, "Stack ERROR"), (150, "Stack ERROR")] {
        assert_eq!(result(&format!("{} 0 EQ", times("SIN", count))), shown);
    }
    for (brackets, shown) in [(23, "0"), (24, "Stack ERROR")] {
        assert_eq!(result(&format!("SIN {} 0 EQ", times("LPAREN", brackets))), shown);
        assert_eq!(result(&format!("{} SIN 0 EQ", times("LPAREN", brackets))), shown);
    }
    // `^(` in LineI too
    for (brackets, shown) in [(23, "8"), (24, "Stack ERROR")] {
        let line = format!("{LINE_I} 2 POW {} 3 EQ", times("LPAREN", brackets));
        assert_eq!(result(&line), shown);
    }
}

/// The brackets that the templates write in the text of the line are not typed.
#[test]
fn template_slots_take_no_bracket_level() {
    // 1/2/1/1/… with every new fraction in the numerator of the one before
    for (nested, shown) in [(10, "1/2"), (20, "1/2")] {
        let line = format!("{} 1 DOWN 2 {} EQ", times("FRAC", nested), times("RIGHT DOWN 1", nested - 1));
        assert_eq!(result(&line), shown);
    }
    // A bracket typed round a fraction counts, next to the fraction itself
    for (brackets, shown) in [(23, "1/2"), (24, "Stack ERROR")] {
        let line = format!("{} FRAC 1 DOWN 2 EQ", times("LPAREN", brackets));
        assert_eq!(result(&line), shown);
    }
}

#[test]
fn very_deep_lines_are_a_stack_error() {
    use casio_core::{modes::m01_calculate::eval_expression, state::MachineState};
    for head in ["(", "-", "sin(", "√", "2^(", "1/(", "root(2,"] {
        let line = format!("{}1", head.repeat(100_000));
        let error = eval_expression(&mut MachineState::new(), &line, None).expect_err(head);
        assert_eq!(error.code.as_str(), "Stack ERROR", "{head}");
    }
}

const DIV_R: &str = "ALPHA FRAC";

/// Manual, p. 44: a division with remainder that is calculated as an ordinary one.
#[test]
fn remainder_division_falls_back_to_an_ordinary_one() {
    let div_r = |a: &str, b: &str| result(&format!("{LINE_I} {a} {DIV_R} {b} EQ"));
    // The two examples
    assert_eq!(div_r("NEG 5", "2"), "-2.5");
    assert_eq!(result(&format!("NEG 5 {DIV_R} 2 EQ")), "-5/2");
    assert_eq!(
        result(&format!("2 {} {DIV_R} 1 7 EQ", times("0", 10))),
        result(&format!("2 {} DIV 1 7 EQ", times("0", 10))),
    );
    // Too large a divisor; ten digits are fine
    assert_eq!(div_r("5", &format!("2 {}", times("0", 10))), "2.5×10^-10");
    assert_eq!(div_r("9 9 9 9 9 9 9 9 9 9", "2"), "4999999999, R=1");
    // No positive quotient
    assert_eq!(div_r("5", "NEG 2"), "-2.5");
    assert_eq!(div_r("NEG 5", "NEG 2"), "2.5");
    assert_eq!(div_r("2", "5"), "0.4");
    assert_eq!(result(&format!("5 {DIV_R} 0 EQ")), "Math ERROR");
}

/// Capture 35-result-div-remainder-zero: a remainder of 0 is shown, and kept in F.
#[test]
fn remainder_of_zero_is_shown() {
    assert_eq!(result(&format!("6 {DIV_R} 2 EQ")), "3, R=0");
    assert_eq!(result(&format!("5 {DIV_R} 2 EQ AC 6 {DIV_R} 2 EQ AC ALPHA TAN EQ")), "0");
    assert_eq!(result(&format!("1 0 PLUS 1 2 {DIV_R} 6 EQ")), "12");
}

/// Capture 41-result-integral-sqrt: all ten digits are right, also where the slope is infinite.
#[test]
fn integrals_have_ten_right_digits() {
    for (body, from, to, expected) in [
        ("SQRT X RIGHT", "0", "1", "0.6666666667"),
        ("SQRT 1 MINUS X SQR RIGHT", "0", "1", "0.7853981634"),
        ("1 FRAC SQRT X RIGHT RIGHT", "0", "1", "2"),
        ("LN X RPAREN", "0", "1", "-1"),
        ("SHIFT LPAREN X RIGHT", "NEG 1", "2", "2.5"),
    ] {
        assert_eq!(result(&format!("INT {body} RIGHT {from} RIGHT {to} EQ")), expected, "{body}");
    }
}

/// Capture 39-result-integral-one-third, and the manual, p. 64, in LineI.
#[test]
fn integrals_give_fractions_and_derivatives_decimals() {
    assert_eq!(result("INT X SQR RIGHT 0 RIGHT 1 EQ"), "1/3");
    // Capture 51-result-derivative-of-pi
    assert_eq!(result("SHIFT INT SHIFT EXP X SQR RIGHT 1 EQ"), "6.283185307");
    assert_eq!(result("SHIFT INT 1 FRAC X RIGHT RIGHT 3 EQ"), "-0.1111111111");
    assert_eq!(result("SHIFT INT 1 FRAC X RIGHT RIGHT 3 EQ SD"), "-1/9");
    assert_eq!(result("1 PLUS SHIFT INT X SQR DIV 4 RIGHT 1 EQ"), "1.5");
    let comma = "SHIFT RPAREN";
    assert_eq!(
        result(&format!("{LINE_I} INT 1 FRAC X SQR {comma} 1 {comma} 5 {comma} 1 EXP NEG 7 RPAREN EQ")),
        "0.8"
    );
}

/// Captures 46-result-remainder-decimal and 53-result-remainder-none: a decimal remainder is shown,
/// but there is none for numbers whose decimals do not end.
#[test]
fn remainder_can_be_a_decimal() {
    assert_eq!(result(&format!("1 {DIV_R} LPAREN 3 FRAC 7 RIGHT RPAREN EQ")), "7/3");
    assert_eq!(result(&format!("7 FRAC 3 RIGHT {DIV_R} 2 EQ")), "7/6");
    assert_eq!(result(&format!("1 {DIV_R} LPAREN 1 FRAC 3 RIGHT RPAREN EQ")), "3");
    assert_eq!(result(&format!("5 DOT 5 {DIV_R} 2 EQ")), "2, R=1.5");
    assert_eq!(result(&format!("5 DOT 5 {DIV_R} 2 EQ AC ALPHA TAN EQ")), "3/2");
    assert_eq!(result(&format!("1 {DIV_R} FRAC 3 DOWN 1 0 RIGHT EQ")), "3, R=0.1");
    // √5 leaves no fraction
    assert_eq!(result(&format!("SQRT 5 RIGHT {DIV_R} 2 EQ")), result("SQRT 5 RIGHT DIV 2 EQ"));
}

/// Manual, p. 43-44: what goes to `Ans`, E and F, and to the rest of a longer calculation.
#[test]
fn remainder_division_memory() {
    assert_eq!(result(&format!("1 0 PLUS 1 7 {DIV_R} 6 EQ")), "12");
    assert_eq!(result(&format!("1 0 PLUS NEG 5 {DIV_R} 2 EQ")), "15/2");
    assert_eq!(result(&format!("5 {DIV_R} 2 STO TAN ALPHA TAN EQ")), "2");
    // An ordinary division leaves E and F alone
    let kept = format!("5 {DIV_R} 2 EQ AC NEG 5 {DIV_R} 2 EQ");
    assert_eq!(result(&format!("{kept} AC ALPHA COS EQ")), "2");
    assert_eq!(result(&format!("{kept} AC ALPHA TAN EQ")), "1");
    assert_eq!(result(&format!("{kept} AC ANS EQ")), "-5/2");
    assert_eq!(result(&format!("NEG 5 {DIV_R} 2 STO X")), "-5/2");
    // `S⇔D` and `°'"` are off while the remainder is shown
    for key in ["SD", "SHIFT SD", "DMS"] {
        assert_eq!(result(&format!("5 {DIV_R} 2 EQ {key}")), "2, R=1");
    }
    assert_eq!(result(&format!("NEG 5 {DIV_R} 2 EQ DMS")), "-2°30'0\"");
}

/// Manual, p. 208: a negative base takes the exponents `m/(2n+1)`, however they were typed.
#[test]
fn negative_base_takes_fractions_in_every_mode() {
    for mode in ["", "MENU 2", "MENU 4 AC", "MENU 5 AC"] {
        for (keys, shown) in [
            ("LPAREN NEG 8 RPAREN POW 1 FRAC 3 EQ", "-2"),
            ("LPAREN NEG 8 RPAREN POW 2 FRAC 3 EQ", "4"),
            ("LPAREN NEG 3 2 RPAREN POW DOT 2 EQ", "-2"),
            ("LPAREN NEG 3 2 RPAREN POW 2 EXP NEG 1 EQ", "-2"),
        ] {
            assert_eq!(result(&format!("{mode} {keys}")), shown, "{mode} {keys}");
        }
        assert_eq!(result(&format!("{mode} LPAREN NEG 4 RPAREN POW DOT 5 EQ")), "Math ERROR");
    }
    assert_eq!(result("1 FRAC 3 EQ LPAREN NEG 8 RPAREN POW ANS EQ"), "-2");
}
