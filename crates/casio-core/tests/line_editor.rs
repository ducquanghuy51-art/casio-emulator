//! Keys that edit the line: `INS`, leaving a template, open parentheses in a box, a full line.
//! Key sequences and results are those of fx-580VNX_VI.pdf, by printed page.

use casio_core::controller::CalcEngine;

const LINE_I: &str = "SHIFT MENU 1 3";

/// Presses keys written without the `KEY_` prefix; `RIGHT*3` repeats one.
fn press(eng: &mut CalcEngine, keys: &str) {
    for token in keys.split_whitespace() {
        let (key, times) = token.split_once('*').unwrap_or((token, "1"));
        for _ in 0..times.parse().expect("a number of presses") {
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

/// The line with `|` at the caret, without the marks of parentheses that were not typed.
fn line(keys: &str) -> String {
    let frame = run(keys).display_frame();
    let (before, after) = frame.input_line.split_at(frame.cursor_index);
    format!("{before}|{after}").replace('\u{2063}', "")
}

/// Manual, p. 23: `▶` from the end of the line goes on at its start.
const IN_FRONT_OF_PARENTHESIS: &str = "1 PLUS LPAREN 2 PLUS 3 RPAREN PLUS 4 RIGHT*3";

#[test]
fn ins_puts_the_value_after_the_caret_into_the_next_template() {
    assert_eq!(line(IN_FRONT_OF_PARENTHESIS), "1+|(2+3)+4");
    let armed = run(&format!("{IN_FRONT_OF_PARENTHESIS} SHIFT DEL"));
    assert!(armed.is_overwrite());
    assert_eq!(line(&format!("{IN_FRONT_OF_PARENTHESIS} SHIFT DEL SQRT")), "1+√(|(2+3))+4");
    assert_eq!(result(&format!("{IN_FRONT_OF_PARENTHESIS} SHIFT DEL SQRT EQ")), "5+√5");
    assert!(!run(&format!("{IN_FRONT_OF_PARENTHESIS} SHIFT DEL SQRT")).is_overwrite());
}

#[test]
fn ins_takes_one_value_of_any_kind() {
    for (keys, want) in [
        ("1 2 DOT 5 PLUS 3 RIGHT SHIFT DEL SQRT", "√(|12.5)+3"),
        ("2 EXP NEG 3 PLUS 1 RIGHT SHIFT DEL FRAC", "(|2E−3)/()+1"),
        ("1 DOT ALPHA SQRT 3 RIGHT PLUS 1 RIGHT SHIFT DEL SQRT", "√(|1.₍3₎)+1"),
        ("SIN 3 0 RPAREN PLUS 1 RIGHT SHIFT DEL SHIFT LPAREN", "Abs(|sin(30))+1"),
        ("SQRT 2 RIGHT PLUS 1 RIGHT SHIFT DEL FRAC", "(|√(2))/()+1"),
        ("ANS PLUS 1 RIGHT SHIFT DEL INT", "integrate(|Ans,,)+1"),
        ("SHIFT EXP 2 RIGHT SHIFT DEL SHIFT X", "sum(|π,,)2"),
        ("2 LPAREN 3 RIGHT*2 SHIFT DEL POW", "2^(|(3))"),
        ("LPAREN SQRT SIN 3 RIGHT RPAREN 5 RIGHT SHIFT DEL SQRT", "√(|(√(sin(3))))5"),
        // The argument of these is their second box
        ("8 RIGHT SHIFT DEL LOG_BASE", "log_base(|,8)"),
        ("8 RIGHT SHIFT DEL SHIFT POW", "root(|,8)"),
        // Inside a box it takes nothing from outside
        ("SQRT 2 RIGHT 3 LEFT*2 SHIFT DEL SQRT", "√(2√(|))3"),
    ] {
        assert_eq!(line(keys), want, "{keys}");
    }
}

#[test]
fn ins_ends_with_any_other_key_or_without_a_value() {
    for keys in ["SHIFT DEL", "1 2 SHIFT DEL", "1 PLUS 2 LEFT*2 SHIFT DEL"] {
        assert!(!run(keys).is_overwrite(), "{keys}");
    }
    assert_eq!(line("1 2 RIGHT SHIFT DEL SHIFT DEL SQRT"), "√(|)12");
    assert_eq!(line("1 2 RIGHT SHIFT DEL RIGHT SQRT"), "1√(|)2");
    // MathI never types over anything
    assert_eq!(line("1 2 RIGHT SHIFT DEL 9"), "9|12");
    assert_eq!(line("1 2 RIGHT SHIFT DEL SQRT ALPHA DEL"), "|12");
    // Overwriting does not stay behind in MathI
    assert_eq!(line(&format!("{LINE_I} SHIFT DEL SHIFT MENU 1 1 1 2 RIGHT 9")), "9|12");
}

#[test]
fn ins_types_over_in_line_input() {
    // Manual, pp. 20–21
    let typed = format!("{LINE_I} SHIFT DEL 3 6 9 MUL MUL 1 2 LEFT*3");
    assert!(run(&typed).is_overwrite());
    assert_eq!(line(&typed), "369×|×12");
    assert_eq!(line(&format!("{typed} DEL")), "369|×12");
    assert_eq!(line(&format!("{LINE_I} SHIFT DEL COS 6 0 RPAREN LEFT*4 SIN")), "sin(|60)");
    // The function of Table is a line too
    assert_eq!(line("SHIFT MENU 1 3 MENU 8 SHIFT DEL 1 2 LEFT*2 9"), "9|2");
}

#[test]
fn only_an_arrow_leaves_a_template() {
    assert_eq!(line("1 FRAC"), "(1)/(|)");
    assert_eq!(line("1 FRAC 2 PLUS"), "(1)/(2+|)");
    assert_eq!(line("1 FRAC 2 RIGHT PLUS"), "(1)/(2)+|");
    for template in ["SQRT", "SHIFT SQRT", "2 POW", "LOG_BASE", "SHIFT LN", "SHIFT LPAREN", "INT"] {
        let typed = line(&format!("{template} 2 PLUS"));
        assert!(typed.contains("(2+|"), "{typed}");
    }
    for (page, keys, want) in [
        (22, "2 POW 3 RIGHT PLUS 1 EQ", "9"),
        (27, "1 FRAC 7 EQ", "1/7"),
        (30, "1 2 3 FRAC 9 9 9 EQ", "41/333"),
        (34, "7 FRAC 3 EQ", "7/3"),
        (34, "FRAC 2 DOWN 3 RIGHT PLUS FRAC 1 DOWN 2 EQ", "7/6"),
        (60, "LPAREN NEG 2 RPAREN POW 2 FRAC 3 EQ", "1.587401052"),
    ] {
        assert_eq!(result(keys), want, "p. {page}: {keys}");
    }
    // p. 65 and p. 69, in radians
    let radian = "SHIFT MENU 2 2";
    assert_eq!(result(&format!("{radian} SHIFT INT SIN X RPAREN RIGHT SHIFT EXP FRAC 2 EQ")), "0");
    assert_eq!(
        result(&format!("{radian} SHIFT MINUS 2 SHIFT RPAREN SHIFT EXP FRAC 6 RIGHT RPAREN EQ")),
        "x=1.732050808, y=1"
    );
    // p. 66: 1/x! in the body of Σ, then the limits
    assert_eq!(
        line("SHIFT X 1 FRAC X SHIFT INV RIGHT*2 0 RIGHT ALPHA NEG"),
        "sum((1)/(x!),0,A|)"
    );
}

#[test]
fn the_fraction_key_takes_the_value_in_front_of_it() {
    for (keys, want) in [
        ("3 PLUS 1 2 DOT 5 FRAC", "3+(12.5)/(|)"),
        ("SHIFT EXP SQR FRAC", "(π²)/(|)"),
        ("2 POW 5 RIGHT FRAC", "(2^(5))/(|)"),
        ("2 EXP NEG 3 FRAC", "(2E−3)/(|)"),
        ("SIN 3 0 RPAREN FRAC", "(sin(30))/(|)"),
        ("1 DOT ALPHA SQRT 3 RIGHT FRAC", "(1.₍3₎)/(|)"),
        ("1 FRAC 2 RIGHT FRAC 3", "((1)/(2))/(3|)"),
        ("SQRT 2 FRAC", "√((2)/(|))"),
        // The open parenthesis under the root is not the partner of the last one
        ("2 PLUS LPAREN SQRT SIN 3 RIGHT RPAREN FRAC", "2+((√(sin(3))))/(|)"),
        ("2 PLUS FRAC", "2+(|)/()"),
        ("5 ALPHA FRAC FRAC", "5÷R(|)/()"),
    ] {
        assert_eq!(line(keys), want, "{keys}");
    }
}

#[test]
fn a_power_after_a_fraction_belongs_to_all_of_it() {
    assert_eq!(result("2 FRAC 3 RIGHT SQR EQ"), "4/9");
    assert_eq!(result("FRAC 2 DOWN 3 RIGHT POW 3 EQ"), "8/27");
    assert_eq!(result("SHIFT FRAC 1 RIGHT 2 RIGHT 3 RIGHT SQR EQ"), "25/9");
    // The line read back from the history is the same one
    assert_eq!(result("2 FRAC 3 RIGHT SQR EQ UP LEFT DEL EQ"), "2/3");
    // Manual, p. 177: 0<(8/9)²−8/9 is false
    assert_eq!(result("MENU DMS 0 OPTN 4 8 FRAC 9 RIGHT SQR MINUS 8 FRAC 9 EQ"), "FALSE");
}

#[test]
fn a_parenthesis_left_open_in_a_box_is_marked() {
    let eng = run("SQRT SIN 3 0 RIGHT PLUS 5");
    assert_eq!(eng.display_frame().input_line, "√(sin(30\u{2063}))+5");
    assert_eq!(result("SQRT LPAREN 4 PLUS 5 EQ"), "3");
    // The one that was typed has no mark
    assert_eq!(run("SQRT SIN 3 0 RPAREN").display_frame().input_line, "√(sin(30))");
    // Read back from the history it is still open
    assert_eq!(line("SQRT LPAREN 4 EQ UP LEFT LEFT RPAREN"), "√((4)|)");
}

#[test]
fn a_full_line_takes_no_more_keys() {
    for (format, room) in [("", 199), (LINE_I, 199)] {
        let mut eng = run(&format!("{format} 1*{}", room - 11));
        assert!(!eng.is_line_nearly_full());
        press(&mut eng, "1");
        assert!(eng.is_line_nearly_full(), "10 bytes are left");
        press(&mut eng, "1*10");
        let full = eng.display_frame();
        assert_eq!(full.input_line.len(), room);
        press(&mut eng, "SIN PLUS 2 SQRT FRAC ALPHA NEG SQR");
        assert_eq!(eng.display_frame().input_line, full.input_line);
        assert_eq!(eng.display_frame().cursor_index, full.cursor_index);
        press(&mut eng, "DEL 2");
        assert!(eng.display_frame().input_line.ends_with("12"));
    }
    // A function is one byte, whatever its name
    assert!(!run(&format!("{LINE_I} SIN*188")).is_line_nearly_full());
    // Typing over needs no room
    let eng = run(&format!("{LINE_I} SHIFT DEL 1*199 LEFT 2"));
    assert!(eng.display_frame().input_line.ends_with("12"));
    // A cell has a line of its own
    assert!(!run("MENU 9 1 2 1").is_line_nearly_full());
}

/// Manual, p. 23: `UNDO` takes back the last key, `UNDO` again repeats it.
#[test]
fn undo_twice_redoes_the_last_key() {
    assert_eq!(line("1 2 3 ALPHA DEL"), "12|");
    assert_eq!(line("1 2 3 ALPHA DEL ALPHA DEL"), "123|");
    assert_eq!(line("1 2 3 DEL ALPHA DEL"), "123|");
    assert_eq!(line("1 2 3 DEL ALPHA DEL ALPHA DEL"), "12|");
}
