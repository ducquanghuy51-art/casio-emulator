//! Menus and lists (PLAN-006 M2): `view` of each frame, paging, item keys, `LEFT` to go back.

use casio_core::conformance::ConformanceSession;
use casio_core::controller::{CalcEngine, ScreenState};
use casio_core::json::{JsonValue, parse_json};
use casio_core::ssot::{
    METRIC_CONVERSIONS, MenuChoice, MenuSpec, OPTN_MENUS, SCIENTIFIC_CONSTANTS,
};
use casio_core::types::{
    CalcMode, ENGINEER_SYMBOLS, ListView, ScreenView, StatusIndicatorId, VarSlot,
};

fn press(eng: &mut CalcEngine, keys: &str) {
    for k in keys.split_whitespace() {
        eng.press_key(&format!("KEY_{k}")).unwrap();
    }
}

fn after(keys: &str) -> CalcEngine {
    let mut eng = CalcEngine::new();
    press(&mut eng, keys);
    eng
}

fn list(eng: &CalcEngine) -> ListView {
    match eng.display_frame().view {
        Some(ScreenView::List(list)) => list,
        other => panic!("expected a list on {:?}, got {other:?}", eng.screen),
    }
}

fn first_cell(eng: &CalcEngine) -> String {
    list(eng).rows[0][0].clone()
}

const STAT_1VAR: &str = "MENU 6 1 2 EQ 3 EQ";

#[test]
fn main_menu_moves_with_arrows_and_enters_with_equals() {
    let mut eng = after("MENU");
    let selected = |eng: &CalcEngine| match eng.display_frame().view {
        Some(ScreenView::Menu { selected }) => selected,
        other => panic!("expected MENU, got {other:?}"),
    };
    assert_eq!(selected(&eng), "1");
    press(&mut eng, "LEFT");
    assert_eq!(
        selected(&eng),
        "C",
        "LEFT of the first mode is the last one"
    );
    press(&mut eng, "RIGHT");
    assert_eq!(selected(&eng), "1");
    press(&mut eng, "UP");
    assert_eq!(selected(&eng), "1", "no row above the first one");
    press(&mut eng, "DOWN DOWN");
    assert_eq!(selected(&eng), "9");
    press(&mut eng, "DOWN RIGHT RIGHT RIGHT");
    assert_eq!(selected(&eng), "C");
    press(&mut eng, "UP EQ");
    assert_eq!(eng.state.mode, CalcMode::Table);
    assert!(matches!(eng.screen, ScreenState::TableInputFx { .. }));
    press(&mut eng, "MENU");
    assert_eq!(selected(&eng), "8", "MENU opens on the current mode");
    press(&mut eng, "AC");
    assert_eq!(eng.state.mode, CalcMode::Table);
}

#[test]
fn left_walks_back_through_lists() {
    let mut eng = after("SHIFT MENU 3 1");
    assert_eq!(list(&eng).prompt, Some("Fix:Select 0~9"));
    assert!(list(&eng).can_go_back);
    press(&mut eng, "LEFT");
    assert_eq!(list(&eng).prompt, None);
    press(&mut eng, "LEFT");
    assert_eq!(first_cell(&eng), "1:Input/Output");
    assert!(!list(&eng).can_go_back);
    press(&mut eng, "LEFT");
    assert_eq!(
        first_cell(&eng),
        "1:Input/Output",
        "nothing before the first list"
    );

    // Back to the page the submenu was opened from, not to page 1
    let mut eng = after("SHIFT 8 DOWN 3");
    press(&mut eng, "LEFT");
    assert_eq!(first_cell(&eng), "1:Velocity");

    // AC and a new menu both drop the trail
    let mut eng = after("MENU 9 1 AC");
    assert_eq!(first_cell(&eng), "1:Simul Equation");
    assert!(!list(&eng).can_go_back);
    press(&mut eng, "1 SHIFT MENU");
    assert!(!list(&eng).can_go_back);
}

#[test]
fn paged_lists_wrap_around() {
    for (open, pages) in [
        ("SHIFT MENU", 4),
        ("SHIFT 7", 2),
        ("SHIFT 8", 3),
        ("MENU 4 1 1 1 AC OPTN", 3),
    ] {
        let mut eng = after(open);
        let first = first_cell(&eng);
        assert_eq!(list(&eng).pages, pages, "{open}");
        press(&mut eng, "UP");
        assert_eq!(
            list(&eng).page,
            pages - 1,
            "{open}: UP from page 1 reaches the last page"
        );
        press(&mut eng, "DOWN");
        assert_eq!(first_cell(&eng), first, "{open}");
    }
}

/// Keys of items 1–17: digits, then the keys of A–F, M, x.
const ITEM_KEYS: [&str; 17] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "NEG", "DMS", "INV", "SIN", "COS", "TAN", "MPLUS",
    "X",
];

#[test]
fn every_constant_and_conversion_is_reachable() {
    let reachable = |menu: &str, expected: Vec<(&str, String)>| {
        let mut categories: Vec<&str> = expected.iter().map(|(c, _)| *c).collect();
        categories.dedup();
        for (c, category) in categories.iter().enumerate() {
            let items = expected.iter().filter(|(name, _)| name == category);
            for (i, (_, token)) in items.enumerate() {
                let keys = format!(
                    "{menu} {} {} {}",
                    "DOWN ".repeat(c / 4),
                    c % 4 + 1,
                    ITEM_KEYS[i]
                );
                let eng = after(&keys);
                assert_eq!(eng.screen, ScreenState::NormalInput, "{keys}");
                assert_eq!(eng.editor.to_expression_string().trim(), token, "{keys}");
            }
        }
    };
    let constants = SCIENTIFIC_CONSTANTS
        .iter()
        .map(|c| (c.category, format!("CONST({})", c.lcd)));
    reachable("SHIFT 7", constants.collect());
    let conversions = METRIC_CONVERSIONS
        .iter()
        .map(|c| (c.category, format!("CONV({})", c.label)));
    reachable("SHIFT 8", conversions.collect());
    // A key beyond the last item changes nothing
    assert_eq!(list(&after("SHIFT 7 DOWN 2 2")).rows, [["1:t"]]);
}

fn walk(menu: &'static MenuSpec, visit: &mut dyn FnMut(&MenuSpec)) {
    visit(menu);
    for item in menu.pages.iter().flat_map(|p| p.items) {
        if let MenuChoice::Submenu(sub) = item.choice {
            walk(sub, visit);
        }
    }
}

#[test]
fn optn_tables_cover_every_mode_and_fit_the_lcd() {
    for mode in CalcMode::ALL {
        assert!(
            OPTN_MENUS
                .iter()
                .any(|(id, _)| id.starts_with(mode.mode_id())),
            "{mode:?}"
        );
    }
    for (id, menu) in OPTN_MENUS {
        walk(menu, &mut |m| {
            for page in m.pages {
                assert!(
                    page.rows.len() <= 4 && page.items.len() <= ITEM_KEYS.len(),
                    "{id}: {}",
                    m.title
                );
            }
        });
    }
    // The bold prefixes in the JSON are the ones the evaluator knows
    let symbols: Vec<String> = list(&after("OPTN 3"))
        .rows
        .concat()
        .iter()
        .map(|cell| cell[2..].to_string())
        .collect();
    let known: Vec<String> = ENGINEER_SYMBOLS
        .iter()
        .map(|(c, _)| c.to_string())
        .collect();
    assert_eq!(symbols, known);
}

#[test]
fn optn_types_into_the_field_it_was_opened_from() {
    // f(x) of Table
    let eng = after("MENU 8 OPTN 1 1");
    assert!(
        matches!(&eng.screen, ScreenState::TableInputFx { editor } if editor.to_expression_string() == "sinh(")
    );
    // UP/DOWN move inside its fraction
    let eng = after("MENU 8 FRAC 1 DOWN 2 UP 3");
    assert!(
        matches!(&eng.screen, ScreenState::TableInputFx { editor } if editor.to_expression_string() == "(13)/(2)")
    );
    // Cell of a matrix, then AC closes OPTN without losing it
    let mut eng = after("MENU 4 1 2 2 OPTN DOWN 1 1 0 RPAREN PLUS 3 EQ");
    assert!(matches!(&eng.screen, ScreenState::MatrixGrid { cells, .. } if cells[0] == "3"));
    press(&mut eng, "OPTN AC");
    assert!(matches!(eng.screen, ScreenState::MatrixGrid { .. }));
    // After a result: operators continue with Ans, functions start over
    let mut eng = after("MENU 2 1 PLUS 1 EQ OPTN DOWN 1");
    assert_eq!(eng.editor.to_expression_string(), "Ans▶r∠θ");
    press(&mut eng, "EQ OPTN 1");
    assert_eq!(eng.editor.to_expression_string(), "Arg(");
    assert!(!eng.showing_result);
}

#[test]
fn optn_of_solver_screens_picks_another_problem() {
    for (keys, screen) in [
        ("MENU 9 1 2 OPTN 2", ScreenState::EqnPolySelectDeg),
        ("MENU 9 2 2 OPTN 1", ScreenState::EqnSimulSelectN),
        ("MENU NEG 2 1 OPTN 1", ScreenState::IneqSelectDeg),
        ("MENU INV 1 OPTN 1", ScreenState::RatioSelectType),
        ("MENU 7 1 OPTN 1", ScreenState::DistSelectType { page: 0 }),
        (
            "MENU 4 1 1 1 OPTN 2",
            ScreenState::MatrixSelectSlot {
                edit_existing: true,
            },
        ),
        (
            "MENU 5 1 2 OPTN 1",
            ScreenState::VectorSelectSlot {
                edit_existing: false,
            },
        ),
    ] {
        let eng = after(keys);
        assert_eq!(eng.screen, screen, "{keys}");
        assert!(list(&eng).can_go_back, "{keys}: LEFT returns to OPTN");
    }
}

#[test]
fn statistics_data_survives_the_calculation_screen() {
    let mut eng = after(&format!("{STAT_1VAR} AC"));
    assert_eq!(eng.screen, ScreenState::NormalInput);
    assert_eq!(
        eng.display_frame().view,
        Some(ScreenView::Input {
            prefix: "",
            mode_label: vec!["Statistics", "1-Variable"],
            transcript: Vec::new()
        })
    );
    press(&mut eng, "OPTN 2");
    assert!(
        eng.display_frame()
            .output_lines
            .contains(&"x̄ = 2.5".to_string())
    );
    press(&mut eng, "AC OPTN 3");
    let ScreenState::StatTable { rows, .. } = &eng.screen else {
        panic!("Data must reopen the table, got {:?}", eng.screen)
    };
    assert_eq!(rows.len(), 2);

    // AC clears a half-typed cell first
    press(&mut eng, "9 AC");
    assert!(matches!(eng.screen, ScreenState::StatTable { .. }));
    press(&mut eng, "AC OPTN 2");
    assert!(
        eng.display_frame()
            .output_lines
            .contains(&"n = 2".to_string())
    );

    // A new type starts an empty table
    press(&mut eng, "AC OPTN 1 2 AC OPTN 4");
    assert!(matches!(&eng.screen, ScreenState::StatTable { rows, .. } if rows.is_empty()));
}

#[test]
fn statistics_editor_menu_inserts_and_deletes_rows() {
    let xs = |eng: &CalcEngine| -> Vec<String> {
        match &eng.screen {
            ScreenState::StatTable { rows, .. } => rows.iter().map(|r| r.0.clone()).collect(),
            other => panic!("expected the data table, got {other:?}"),
        }
    };
    let mut eng = after(&format!("{STAT_1VAR} UP OPTN 2 1"));
    assert_eq!(
        xs(&eng),
        ["2", "0", "3"],
        "the new row goes above the cursor"
    );
    press(&mut eng, "OPTN 4 OPTN 3");
    assert_eq!(
        xs(&eng),
        ["2", "0", "3"],
        "the calculation screen sees the new row"
    );
    press(&mut eng, "OPTN 2 2");
    assert!(xs(&eng).is_empty());
}

#[test]
fn two_variable_calc_is_not_the_regression() {
    let data = "MENU 6 2 1 EQ 2 EQ 3 EQ RIGHT UP UP UP 4 EQ 6 EQ 8 EQ";
    let lines = after(&format!("{data} OPTN 3"))
        .display_frame()
        .output_lines;
    for want in ["x̄ = 2", "ȳ = 6", "n = 3", "max(y) = 8"] {
        assert!(
            lines.iter().any(|l| l == want),
            "missing {want} in {lines:?}"
        );
    }
    let lines = after(&format!("{data} AC OPTN 3"))
        .display_frame()
        .output_lines;
    assert!(
        lines.iter().any(|l| l == "b = 2"),
        "Regression Calc: {lines:?}"
    );
}

#[test]
fn quadratic_regression_has_its_own_submenu() {
    let cells = |keys: &str| list(&after(keys)).rows.concat();
    assert!(cells("MENU 6 2 AC OPTN DOWN 4").contains(&"3:r".to_string()));
    let quadratic = cells("MENU 6 3 AC OPTN DOWN 4");
    assert!(quadratic.contains(&"3:c".to_string()) && !quadratic.contains(&"3:r".to_string()));
}

#[test]
fn only_modes_with_natural_input_show_the_math_indicator() {
    for (keys, math, angle) in [
        ("AC", true, true),
        ("MENU 2", true, true),
        ("MENU 3", false, false),
        ("MENU 4 AC", false, true),
        ("MENU 6 1", false, true),
        ("MENU 7 1", false, true),
        ("MENU 8", true, true),
        ("MENU DMS", true, true),
    ] {
        let lit = after(keys).display_frame().indicators;
        assert_eq!(lit.contains(&StatusIndicatorId::Math), math, "{keys}");
        assert_eq!(lit.contains(&StatusIndicatorId::Deg), angle, "{keys}");
    }
}

#[test]
fn reset_memory_returns_to_the_first_screen_of_the_mode() {
    let mut eng = after(&format!("{STAT_1VAR} SHIFT 9 2 EQ"));
    assert_eq!(
        eng.display_frame().view,
        Some(ScreenView::Dialog {
            name: "reset",
            step: "done",
            target: "Memory"
        })
    );
    press(&mut eng, "AC");
    assert_eq!(eng.screen, ScreenState::StatSelectType { page: 0 });
}

#[test]
fn view_reaches_json_for_every_kind() {
    let frame = |keys: &str| {
        let mut session = ConformanceSession::new();
        let keys: Vec<String> = keys
            .split_whitespace()
            .map(|k| format!("\"KEY_{k}\""))
            .collect();
        let request = format!(
            r#"{{"cmd":"run_keystrokes","keystrokes":[{}]}}"#,
            keys.join(",")
        );
        parse_json(&session.dispatch_json(&request)).unwrap()
    };
    let view =
        |keys: &str, field: &str| frame(keys).get("view").and_then(|v| v.get(field)).cloned();
    let text = |s: &str| Some(JsonValue::String(s.to_string()));

    assert_eq!(view("MENU RIGHT", "selected"), text("2"));
    assert_eq!(view("SHIFT MENU 3 1", "prompt"), text("Fix:Select 0~9"));
    assert_eq!(view("SHIFT MENU 3", "prompt"), None);
    assert_eq!(view("SHIFT 7 1", "columns"), Some(JsonValue::Number(3.0)));
    assert_eq!(view("SHIFT 9 1", "step"), text("confirm"));
    assert_eq!(view("MENU 8", "prefix"), text("f(𝑥)="));
    assert_eq!(view("MENU 8 1 EQ", "prefix"), text("g(𝑥)="));
    assert_eq!(view("MENU 9 1 2 7", "typing"), text("7"));
    assert_eq!(view("MENU 9 1 2 7 EQ", "col"), Some(JsonValue::Number(1.0)));
    let vars = view("5 EQ STO NEG SHIFT STO", "vars").unwrap();
    assert_eq!(vars.get("A"), text("5").as_ref());
    for name in VarSlot::ALL.iter().map(|v| v.name()).chain(["M"]) {
        assert!(vars.get(name).is_some(), "RECALL must list {name}");
    }
    assert_eq!(frame("1 DIV 0 EQ").get("view"), None, "errors have no view");
}
