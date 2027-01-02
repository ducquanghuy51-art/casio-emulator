//! Editors filled in cell by cell, the questions of CALC and SOLVE, and the pages of results
//! (PLAN-006, M3). Pixel positions are checked in `tests/lcd-e2e/`.

use casio_core::controller::{CalcEngine, ScreenState};
use casio_core::types::{CasioErrorCode, CellsView, ScreenView, VarSlot};

fn press(eng: &mut CalcEngine, keys: &str) {
    for key in keys.split_whitespace() {
        eng.press_key(&format!("KEY_{key}")).unwrap();
    }
}

fn after(keys: &str) -> CalcEngine {
    let mut eng = CalcEngine::new();
    press(&mut eng, keys);
    eng
}

fn cells(eng: &CalcEngine) -> CellsView {
    match eng.display_frame().view {
        Some(ScreenView::Cells(view)) => view,
        other => panic!("expected cells on {:?}, got {other:?}", eng.screen),
    }
}

/// Heading and text of a result.
fn result(eng: &CalcEngine) -> (String, String) {
    match eng.display_frame().view {
        Some(ScreenView::Result { heading, text, .. }) => (heading.join("|"), text),
        other => panic!("expected a result on {:?}, got {other:?}", eng.screen),
    }
}

fn prompt(eng: &CalcEngine) -> (&'static str, String) {
    match eng.display_frame().view {
        Some(ScreenView::Prompt { name, value, .. }) => (name, value),
        other => panic!("expected a prompt on {:?}, got {other:?}", eng.screen),
    }
}

fn error(eng: &CalcEngine) -> CasioErrorCode {
    match eng.screen {
        ScreenState::ErrorScreen { code, .. } => code,
        ref other => panic!("expected an error, got {other:?}"),
    }
}

fn row(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_string()).collect()
}

const QUADRATIC: &str = "MENU 9 2 2 1 EQ 3 EQ 2 EQ EQ";

#[test]
fn arrows_move_between_cells_and_inside_typed_text() {
    let mut eng = after("MENU 4 1 2 2 1 EQ 2 EQ 3 EQ 4 EQ");
    assert_eq!(cells(&eng).cells, [row(&["1", "2"]), row(&["3", "4"])]);
    assert_eq!((cells(&eng).row, cells(&eng).col), (1, 1));
    press(&mut eng, "UP LEFT");
    assert_eq!((cells(&eng).row, cells(&eng).col), (0, 0));
    press(&mut eng, "LEFT UP");
    assert_eq!(
        (cells(&eng).row, cells(&eng).col),
        (0, 0),
        "stops at the first cell"
    );

    press(&mut eng, "5 6 LEFT 7");
    assert_eq!(cells(&eng).typing, Some(("576".to_string(), 2)));
    press(&mut eng, "AC");
    assert_eq!(cells(&eng).typing, None, "AC drops the typed text first");
    assert_eq!(cells(&eng).cells[0][0], "1");
    press(&mut eng, "AC");
    assert_eq!(eng.screen, ScreenState::NormalInput);
}

#[test]
fn cells_hold_six_characters_and_the_bottom_line_all_digits() {
    let mut eng = after("MENU 4 1 1 4 2 DIV 3 EQ NEG 1 DIV 3 EQ 1 DIV 3 0 0 EQ 1 2 3 4 5 6 7 EQ");
    assert_eq!(
        cells(&eng).cells,
        [row(&["0.6666", "-0.333", "3.3×10^-3", "1.2×10^6"])]
    );
    press(&mut eng, "LEFT LEFT");
    assert_eq!(cells(&eng).value, "-0.3333333333");
}

#[test]
fn an_error_in_a_cell_returns_to_the_cell() {
    let mut eng = after("MENU 9 1 2 7 EQ 1 DIV 0 EQ");
    assert_eq!(error(&eng), CasioErrorCode::MathError);
    press(&mut eng, "AC");
    assert_eq!(cells(&eng).cells[0], row(&["7", "0", "0"]));
    assert_eq!(cells(&eng).typing, Some(("1÷0".to_string(), 3)));

    // a = 0 is refused when solving; the coefficients stay
    let mut eng = after("MENU 9 2 2 0 EQ 3 EQ 2 EQ EQ");
    assert_eq!(error(&eng), CasioErrorCode::MathError);
    press(&mut eng, "AC");
    assert_eq!(cells(&eng).cells[0], row(&["0", "3", "2"]));
}

#[test]
fn ac_resets_coefficients_to_zero_and_ratio_terms_to_one() {
    let mut eng = after("MENU 9 1 2 7 EQ 8 EQ AC");
    assert_eq!(cells(&eng).cells, [row(&["0"; 3]), row(&["0"; 3])]);
    assert_eq!((cells(&eng).row, cells(&eng).col), (0, 0));
    eng = after("MENU INV 2 7 EQ 8 EQ AC");
    assert_eq!(cells(&eng).cells, [row(&["1"; 3])]);
    assert_eq!(cells(&eng).title, "A:B=C:X");
}

#[test]
fn solutions_step_with_equals_and_arrows_and_go_back_to_the_editor() {
    let mut eng = after(QUADRATIC);
    assert_eq!(result(&eng), ("ax²+bx+c=0|x₁=".into(), "-1".into()));
    press(&mut eng, "EQ");
    assert_eq!(result(&eng), ("ax²+bx+c=0|x₂=".into(), "-2".into()));
    press(&mut eng, "DOWN DOWN");
    assert_eq!(result(&eng), ("Min of y=ax²+bx+c|y=".into(), "-1/4".into()));
    press(&mut eng, "SD");
    assert_eq!(result(&eng).1, "-0.25");
    press(&mut eng, "DOWN");
    assert_eq!(result(&eng).1, "-0.25", "no page after the last one");
    press(&mut eng, "EQ");
    assert_eq!(cells(&eng).cells, [row(&["1", "3", "2"])]);

    let mut eng = after(&format!("{QUADRATIC} AC"));
    assert_eq!(cells(&eng).cells, [row(&["1", "3", "2"])]);
    press(&mut eng, "EQ");
    assert_eq!(result(&eng).1, "-1", "solves again");
}

#[test]
fn a_solution_can_be_stored_in_a_variable() {
    let eng = after(&format!("{QUADRATIC} DOWN STO NEG"));
    assert_eq!(eng.state.memory.get_var(VarSlot::A).re_string(), "-2");
    assert_eq!(result(&eng).1, "-2", "the solution stays on the screen");
}

#[test]
fn roots_are_exact_where_the_calculator_has_a_form_for_them() {
    let cubic = "MENU 9 2 3 1 EQ 3 EQ 0 EQ NEG 2 EQ EQ";
    assert_eq!(result(&after(cubic)).1, "-1-√3");
    assert_eq!(result(&after(&format!("{cubic} DOWN"))).1, "-1+√3");
    assert_eq!(result(&after(&format!("{cubic} DOWN DOWN"))).1, "-1");
    // Manual, p. 170: the golden ratio is a decimal in a quartic
    let quartic = after("MENU 9 2 4 1 EQ 1 EQ NEG 2 EQ NEG 1 EQ 1 EQ EQ DOWN");
    assert_eq!(
        result(&quartic),
        ("ax⁴+bx³+•••+e=0|x₂=".into(), "0.6180339887".into())
    );
    let complex = after("MENU 9 2 2 1 EQ 2 EQ 3 EQ EQ");
    assert_eq!(result(&complex).1, "-1+√2𝑖");
    // The form of complex roots follows SETUP › Complex
    let polar = after("SHIFT MENU DOWN 2 2 MENU 9 2 2 1 EQ 2 EQ 2 EQ EQ");
    assert_eq!(result(&polar).1, "√2∠135");
    let double = after("MENU 9 2 2 1 EQ 2 EQ 1 EQ EQ");
    assert_eq!(result(&double), ("ax²+bx+c=0|x=".into(), "-1".into()));
}

#[test]
fn systems_without_one_solution_say_so() {
    let none = after("MENU 9 1 2 1 EQ 1 EQ 1 EQ 1 EQ 1 EQ 2 EQ EQ");
    assert_eq!(result(&none), (String::new(), "No Solution".into()));
    let many = after("MENU 9 1 2 1 EQ 1 EQ 1 EQ 2 EQ 2 EQ 2 EQ EQ");
    assert_eq!(result(&many), (String::new(), "Infinite Sol".into()));
}

#[test]
fn inequalities_name_their_end_points() {
    let solve = |keys: &str| result(&after(&format!("MENU NEG 2 {keys} EQ")));
    assert_eq!(
        solve("2 1 EQ 2 EQ NEG 3 EQ"),
        ("a<x<b".into(), "-3<x<1".into())
    );
    assert_eq!(
        solve("3 1 EQ 2 EQ NEG 3 EQ"),
        ("x≤a,b≤x".into(), "x≤-3,1≤x".into())
    );
    assert_eq!(solve("4 1 EQ 2 EQ 1 EQ"), ("x=a".into(), "x=-1".into()));
    assert_eq!(
        solve("1 1 EQ 0 EQ NEG 2 EQ"),
        ("x<a,b<x".into(), "x<-√2,√2<x".into())
    );
    assert_eq!(
        solve("2 1 EQ 0 EQ 1 EQ"),
        (String::new(), "No Solution".into())
    );

    // Picture in the manual, p. 172
    let eng = after("SHIFT MENU 1 3 MENU NEG 2 2 1 EQ 2 EQ NEG 3 EQ EQ");
    let Some(ScreenView::Values { heading, rows, .. }) = eng.display_frame().view else {
        panic!("expected values");
    };
    assert_eq!(heading.as_deref(), Some("a<x<b"));
    assert_eq!(rows, [("a".into(), "-3".into()), ("b".into(), "1".into())]);
}

#[test]
fn a_long_solution_pans_only_as_far_as_its_end() {
    let pan = |eng: &CalcEngine| match eng.display_frame().view {
        Some(ScreenView::Result { pan, .. }) => pan,
        other => panic!("expected a result, got {other:?}"),
    };
    let mut eng = after("MENU 9 2 3 1 EQ 3 EQ 2 EQ NEG 4 EQ EQ DOWN");
    press(&mut eng, &"RIGHT ".repeat(30));
    assert_eq!(pan(&eng), 11);
    press(&mut eng, "LEFT");
    assert_eq!(pan(&eng), 10);
    press(&mut eng, "DOWN UP");
    assert_eq!(pan(&eng), 0);
    press(&mut eng, "UP RIGHT");
    assert_eq!(pan(&eng), 0, "x₁=1 fits");
}

#[test]
fn stat_table_scrolls_and_deletes_rows() {
    let mut eng = after("MENU 6 2 1 EQ 2 EQ 3 EQ 4 EQ 5 EQ");
    let view = cells(&eng);
    assert_eq!((view.start, view.row, view.labels), (2, 3, vec!["x", "y"]));
    assert_eq!(view.cells[0], row(&["3", "0"]), "a new x brings y = 0");
    press(&mut eng, "UP UP DEL");
    assert_eq!(cells(&eng).value, "5");
    press(&mut eng, "RIGHT 9 EQ UP");
    assert_eq!(cells(&eng).value, "9");
    assert_eq!(eng.state.memory.stat_rows.len(), 4);
}

#[test]
fn frequency_column_follows_x() {
    let mut eng = after("SHIFT MENU DOWN 3 1 MENU 6 1 5 EQ 7 EQ UP RIGHT 3 EQ");
    assert_eq!(cells(&eng).labels, ["x", "Freq"]);
    assert_eq!(cells(&eng).cells, [row(&["5", "1"]), row(&["7", "3"])]);
    press(&mut eng, "AC OPTN 2");
    assert!(eng.all_result_screens().contains(&"n = 4".to_string()));
}

#[test]
fn distribution_form_keeps_its_values_and_stores_ans() {
    let mut eng = after("MENU 7 1 3 6 EQ 2 EQ 3 5 EQ EQ");
    assert_eq!(result(&eng), ("p=".into(), "0.1760326634".into()));
    press(&mut eng, "AC");
    assert_eq!(cells(&eng).cells, [row(&["36"]), row(&["2"]), row(&["35"])]);
    assert!(eng.state.memory.ans.re_string().starts_with("0.17603266"));
    // σ = 0 is outside its domain
    press(&mut eng, "UP 0 EQ DOWN EQ EQ");
    press(&mut eng, "EQ");
    assert_eq!(error(&eng), CasioErrorCode::MathError);
    press(&mut eng, "AC");
    assert_eq!(cells(&eng).title, "Normal PD");
}

#[test]
fn distribution_list_fills_the_p_column() {
    // Example in the manual, p. 160
    let list = "MENU 7 4 1 1 0 EQ 1 1 EQ 1 2 EQ 1 3 EQ 1 4 EQ EQ";
    let mut eng = after(list);
    assert_eq!(cells(&eng).labels, ["N", "p"], "x is in the list");
    press(&mut eng, "1 5 EQ 0 DOT 6 EQ EQ");
    let view = cells(&eng);
    assert_eq!(view.title, "Binomial PD");
    assert_eq!(view.cells[0], row(&["10", "0.1859"]));
    press(&mut eng, "RIGHT DOWN DOWN DOWN DOWN");
    assert_eq!(cells(&eng).value, "4.701849846×10^-3");
    assert_eq!(cells(&eng).cells[3][1], "4.7×10^-3");
    press(&mut eng, "LEFT 9 EQ");
    assert_eq!(
        cells(&eng).cells[0][1],
        "",
        "a changed x clears the results"
    );

    let eng = after("MENU 7 4 1 1 EQ 9 9 EQ EQ 5 EQ 0 DOT 5 EQ EQ");
    assert_eq!(cells(&eng).cells[0][1], "0.1562");
}

#[test]
fn distribution_list_has_an_editor_menu() {
    let mut eng = after("MENU 7 4 1 1 EQ 2 EQ UP OPTN 2 1");
    assert_eq!(
        cells(&eng).cells,
        [row(&["1", ""]), row(&["0", ""]), row(&["2", ""])]
    );
    press(&mut eng, "OPTN 2 2");
    assert!(cells(&eng).cells.is_empty());
    press(&mut eng, "OPTN 1");
    assert!(matches!(eng.screen, ScreenState::DistSelectType { .. }));
}

#[test]
fn table_x_can_be_typed_over_or_stepped() {
    let mut eng = after("MENU 8 X SQR EQ EQ 1 EQ 5 EQ 2 EQ EQ");
    assert_eq!(cells(&eng).cells[1], row(&["3", "9"]));
    press(&mut eng, "DOWN 1 0 EQ");
    assert_eq!(cells(&eng).cells[1], row(&["10", "100"]));
    press(&mut eng, "EQ");
    assert_eq!(
        cells(&eng).cells[2],
        row(&["12", "144"]),
        "x above plus Step"
    );
    press(&mut eng, "MINUS");
    assert_eq!(
        cells(&eng).cells[2],
        row(&["8", "64"]),
        "x above minus Step"
    );
    press(&mut eng, "RIGHT 5");
    assert_eq!(cells(&eng).typing, None, "f(x) cannot be typed");
    press(&mut eng, "AC");
    assert_eq!(eng.display_frame().input_line, "x²", "AC returns to f(x)");
}

#[test]
fn calc_asks_for_each_variable() {
    let mut eng = after("X PLUS ALPHA RPAREN CALC");
    assert_eq!(prompt(&eng), ("x", "0".into()));
    press(&mut eng, "3 EQ");
    assert_eq!(prompt(&eng), ("y", "0".into()));
    press(&mut eng, "UP");
    assert_eq!(prompt(&eng), ("x", "3".into()));
    press(&mut eng, "DOWN 4 EQ");
    assert_eq!(prompt(&eng), ("y", "4".into()), "the last value stays on the screen");
    press(&mut eng, "EQ");
    assert_eq!(
        (eng.screen.clone(), eng.last_display.as_str()),
        (ScreenState::NormalInput, "7")
    );
}

#[test]
fn solve_solves_for_the_highlighted_variable() {
    // y = x² + B with y = 4, B = 1: manual, p. 80
    let mut eng = after("ALPHA RPAREN ALPHA CALC X SQR PLUS ALPHA DMS SHIFT CALC");
    assert_eq!(prompt(&eng).0, "y");
    press(&mut eng, "4 EQ");
    assert_eq!(prompt(&eng).0, "x");
    press(&mut eng, "1 EQ");
    assert_eq!(prompt(&eng).0, "B");
    press(&mut eng, "1 EQ UP EQ");
    let Some(ScreenView::Solved {
        name,
        value,
        residual,
        ..
    }) = eng.display_frame().view
    else {
        panic!("expected a solution on {:?}", eng.screen);
    };
    assert_eq!(
        (name, value.as_str(), residual.as_str()),
        ("x", "1.732050808", "0")
    );
    press(&mut eng, "EQ");
    assert_eq!(prompt(&eng).0, "y", "= asks again");
    press(&mut eng, "AC");
    assert_eq!(eng.screen, ScreenState::NormalInput);
}

#[test]
fn matrix_answers_have_a_cursor_and_go_on_as_mat_ans() {
    let mut eng = after("MENU 4 1 2 2 1 EQ 2 EQ 3 EQ 4 EQ AC OPTN 3 MUL 2 EQ");
    assert_eq!(cells(&eng).title, "MatAns=");
    press(&mut eng, "DOWN RIGHT");
    assert_eq!(cells(&eng).value, "8");
    press(&mut eng, "PLUS");
    assert_eq!(eng.display_frame().input_line, "MatAns+");
    eng = after("MENU 5 1 2 3 EQ 4 EQ AC OPTN 3 MUL 2 EQ");
    assert_eq!(cells(&eng).title, "VctAns=");
    assert_eq!(cells(&eng).cells, [row(&["6"]), row(&["8"])]);
}

#[test]
fn polar_modulus_is_exact() {
    let eng = after("MENU 2 1 PLUS ENG EQ OPTN DOWN 1 EQ");
    assert_eq!(eng.last_display, "√2∠45");
}
