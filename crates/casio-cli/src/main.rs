#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

//! Headless Casio fx-580VN X CLI & Interactive REPL (`casio-cli`).
//!
//! Supports:
//!   - `--json-rpc`     : line-delimited JSON-RPC (shared with conformance/golden/parity runners)
//!   - `--ssot-summary` : print compile-time SSOT table counts
//!   - `--version`      : print engine version and locked hardware model
//!   - `repl` (default) : interactive REPL with `eval`, `keys`, `setup`, `mode`, `mem`, `reset`, `bench-quick`
//!   - One-shot commands: `casio-cli eval <expr>`, `casio-cli keys <KEY...>`, `casio-cli bench-quick`

use std::collections::BTreeMap;
use std::env;
use std::hint::black_box;
use std::io::{self, BufRead, Write};
use std::time::Instant;

use casio_core::conformance::ConformanceSession;
use casio_core::json::{JsonValue, parse_json};
use casio_core::kernel::dec24::Dec24;
use casio_core::modes::m01_calculate::eval_expression;
use casio_core::modes::m04_matrix::MatVal;
use casio_core::modes::m09_equation_func::solve_polynomial;
use casio_core::state::MachineState;
use casio_core::types::{MatSlot, VarSlot, VctSlot};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut session = ConformanceSession::new();

    match args.first().map(String::as_str) {
        Some("--version") | Some("-V") => {
            println!(
                "casio-cli {} ({})",
                casio_core::ENGINE_VERSION,
                casio_core::ssot::SSOT_MODEL
            );
        }
        Some("--ssot-summary") => {
            println!("{}", session.dispatch_json(r#"{"cmd":"ssot_summary"}"#));
        }
        Some("--json-rpc") => run_json_rpc(&mut session),
        Some("--help") | Some("-h") => print_help(),
        Some("repl") => run_repl(&mut session),
        Some(_) => {
            let line = args.join(" ");
            let output = handle_repl_command(&mut session, &line);
            if !output.text.is_empty() {
                println!("{}", output.text);
            }
        }
        None => run_repl(&mut session),
    }
}

fn run_json_rpc(session: &mut ConformanceSession) {
    let stdin = io::stdin();
    let mut stdout = io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(raw) = line else {
            break;
        };
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resp = session.dispatch_json(trimmed);
        if writeln!(stdout, "{resp}").is_err() || stdout.flush().is_err() {
            break;
        }
    }
}

fn run_repl(session: &mut ConformanceSession) {
    println!(
        "Casio fx-580VN X Headless REPL (casio-cli {}) — type 'help' for commands, 'quit' to exit.",
        casio_core::ENGINE_VERSION
    );
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    loop {
        let mode = session.state.mode.conformance_name();
        let angle = session.state.setup.angle_unit.as_str();
        if write!(stdout, "fx-580VN X [{mode}|{angle}]> ").is_err() || stdout.flush().is_err() {
            break;
        }
        let mut line = String::new();
        match stdin.lock().read_line(&mut line) {
            Ok(0) => break, // EOF
            Ok(_) => {
                let res = handle_repl_command(session, &line);
                if !res.text.is_empty() {
                    println!("{}", res.text);
                }
                if res.should_exit {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CommandOutput {
    text: String,
    should_exit: bool,
}

impl CommandOutput {
    fn msg(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            should_exit: false,
        }
    }
}

fn handle_repl_command(session: &mut ConformanceSession, raw_line: &str) -> CommandOutput {
    let trimmed = raw_line.trim();
    if trimmed.is_empty() {
        return CommandOutput::msg("");
    }

    let (cmd, rest) = split_first_word(trimmed);
    match cmd {
        "quit" | "exit" | ":q" => CommandOutput {
            text: "Bye.".to_string(),
            should_exit: true,
        },
        "help" | "?" => CommandOutput::msg(help_text()),
        "eval" => {
            if rest.is_empty() {
                return CommandOutput::msg("Usage: eval <expression>");
            }
            eval_and_format(session, rest)
        }
        "keys" => {
            if rest.is_empty() {
                return CommandOutput::msg("Usage: keys <KEY_ID> [KEY_ID...]");
            }
            run_keys_and_format(session, rest)
        }
        "mode" => handle_mode_cmd(session, rest),
        "setup" => handle_setup_cmd(session, rest),
        "mem" => CommandOutput::msg(format_memory(session)),
        "reset" => {
            session.reset_all();
            CommandOutput::msg("Initialized All (SHIFT+9 -> 3).")
        }
        "bench-quick" => CommandOutput::msg(run_bench_quick()),
        _ => {
            // Convenience: evaluate bare expressions directly in REPL
            eval_and_format(session, trimmed)
        }
    }
}

fn split_first_word(s: &str) -> (&str, &str) {
    match s.find(char::is_whitespace) {
        Some(idx) => (&s[..idx], s[idx..].trim()),
        None => (s, ""),
    }
}

fn eval_and_format(session: &mut ConformanceSession, expr: &str) -> CommandOutput {
    let mut req = BTreeMap::new();
    req.insert("cmd".to_string(), JsonValue::String("evaluate".to_string()));
    req.insert(
        "expression".to_string(),
        JsonValue::String(expr.to_string()),
    );
    let raw = session.dispatch_json(&JsonValue::Object(req).to_json_string());
    let Ok(v) = parse_json(&raw) else {
        return CommandOutput::msg(raw);
    };
    if v.get("status").and_then(JsonValue::as_str) == Some("error") {
        let code = v
            .get("errorCode")
            .and_then(JsonValue::as_str)
            .unwrap_or("ERROR");
        let detail = v.get("detail").and_then(JsonValue::as_str).unwrap_or("");
        return CommandOutput::msg(if detail.is_empty() {
            format!("[ERROR] {code}")
        } else {
            format!("[ERROR] {code} ({detail})")
        });
    }
    let disp = v.get("display").and_then(JsonValue::as_str).unwrap_or("");
    let exact = v.get("exact").and_then(JsonValue::as_str);
    let dec = v.get("decimal").and_then(JsonValue::as_f64);
    let mut lines = vec![format!("= {disp}")];
    if let Some(ex) = exact
        && ex != disp
    {
        lines.push(format!("  exact  : {ex}"));
    }
    if let Some(d) = dec {
        lines.push(format!("  decimal: {d}"));
    }
    CommandOutput::msg(lines.join("\n"))
}

fn run_keys_and_format(session: &mut ConformanceSession, rest: &str) -> CommandOutput {
    let keys: Vec<JsonValue> = rest
        .split_whitespace()
        .map(|k| JsonValue::String(k.to_string()))
        .collect();
    let mut req = BTreeMap::new();
    req.insert(
        "cmd".to_string(),
        JsonValue::String("run_keystrokes".to_string()),
    );
    req.insert("keystrokes".to_string(), JsonValue::Array(keys));
    let raw = session.dispatch_json(&JsonValue::Object(req).to_json_string());
    let Ok(v) = parse_json(&raw) else {
        return CommandOutput::msg(raw);
    };
    if v.get("status").and_then(JsonValue::as_str) == Some("error") {
        let code = v
            .get("errorCode")
            .and_then(JsonValue::as_str)
            .unwrap_or("ERROR");
        let detail = v.get("detail").and_then(JsonValue::as_str).unwrap_or("");
        return CommandOutput::msg(format!("[ERROR] {code} {detail}").trim().to_string());
    }
    let mode = v.get("mode").and_then(JsonValue::as_str).unwrap_or("?");
    let input_line = v.get("inputLine").and_then(JsonValue::as_str).unwrap_or("");
    let disp = v.get("display").and_then(JsonValue::as_str).unwrap_or("");
    let err = v.get("errorCode").and_then(JsonValue::as_str);
    let inds: Vec<&str> = v
        .get("indicators")
        .and_then(JsonValue::as_array)
        .map(|a| a.iter().filter_map(JsonValue::as_str).collect())
        .unwrap_or_default();

    let mut out = vec![
        format!("mode      : {mode}"),
        format!("indicators: [{}]", inds.join(", ")),
        format!("input     : {input_line}"),
        format!("display   : {disp}"),
    ];
    if let Some(e) = err {
        out.push(format!("error     : {e}"));
    }
    if let Some(screens) = v.get("screens").and_then(JsonValue::as_array)
        && screens.len() > 1
    {
        let joined: Vec<&str> = screens.iter().filter_map(JsonValue::as_str).collect();
        out.push(format!("screens   : {}", joined.join(" | ")));
    }
    CommandOutput::msg(out.join("\n"))
}

fn handle_mode_cmd(session: &mut ConformanceSession, rest: &str) -> CommandOutput {
    if rest.is_empty() {
        return CommandOutput::msg(format!(
            "Current mode: {} ({}, MENU {})",
            session.state.mode.conformance_name(),
            session.state.mode.mode_id(),
            session.state.mode.menu_code()
        ));
    }
    match session.set_mode(rest) {
        Ok(()) => CommandOutput::msg(format!(
            "Mode switched to {} (MENU {})",
            session.state.mode.conformance_name(),
            session.state.mode.menu_code()
        )),
        Err(e) => CommandOutput::msg(format!("[ERROR] {e}")),
    }
}

fn handle_setup_cmd(session: &mut ConformanceSession, rest: &str) -> CommandOutput {
    if rest.is_empty() {
        let s = &session.state.setup;
        return CommandOutput::msg(format!(
            "SETUP ({}):\n\
             \x20 inputOutput     = {}\n\
             \x20 angleUnit       = {}\n\
             \x20 numberFormat    = {:?}\n\
             \x20 engineerSymbol  = {}\n\
             \x20 fractionResult  = {:?}\n\
             \x20 complexFormat   = {:?}\n\
             \x20 statFreq        = {}\n\
             \x20 eqnComplexRoots = {}\n\
             \x20 tableMode       = {:?}\n\
             \x20 recurringDec    = {}\n\
             \x20 decimalMark     = {:?}\n\
             \x20 digitSeparator  = {}\n\
             \x20 multiLineFont   = {:?}\n\
             \x20 language        = {:?}",
            casio_core::ssot::SSOT_MODEL,
            s.input_output.as_str(),
            s.angle_unit.as_str(),
            s.number_format,
            on_off(s.engineer_symbol),
            s.fraction_result,
            s.complex_format,
            on_off(s.stat_freq),
            on_off(s.eqn_complex_roots),
            s.table_mode,
            on_off(s.recurring_dec),
            s.decimal_mark,
            on_off(s.digit_separator),
            s.multiline_font,
            s.language,
        ));
    }

    // Accept either raw JSON object or space-separated `key=value` pairs (quotes supported)
    let json_val = if rest.starts_with('{') {
        match parse_json(rest) {
            Ok(v) => v,
            Err(e) => return CommandOutput::msg(format!("[ERROR] invalid JSON: {e}")),
        }
    } else {
        let mut map = BTreeMap::new();
        for tok in split_shell_tokens(rest) {
            let Some((k, v)) = tok.split_once('=') else {
                return CommandOutput::msg(format!(
                    "[ERROR] expected key=value pair, got '{tok}'"
                ));
            };
            map.insert(k.to_string(), JsonValue::String(v.to_string()));
        }
        JsonValue::Object(map)
    };

    match session.apply_setup(&json_val) {
        Ok(()) => CommandOutput::msg(format!(
            "SETUP updated -> angleUnit={}, inputOutput={}, numberFormat={:?}",
            session.state.setup.angle_unit.as_str(),
            session.state.setup.input_output.as_str(),
            session.state.setup.number_format
        )),
        Err(e) => CommandOutput::msg(format!("[ERROR] {e}")),
    }
}

fn split_shell_tokens(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in input.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            c if c.is_whitespace() && !in_quotes => {
                if !cur.is_empty() {
                    tokens.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens
}

const fn on_off(b: bool) -> &'static str {
    if b { "On" } else { "Off" }
}

fn format_memory(session: &ConformanceSession) -> String {
    let m = &session.state.memory;
    let mut lines = vec![
        format!("Ans    = {}", m.ans.re_string()),
        format!("PreAns = {}", m.pre_ans.re_string()),
        format!("M      = {}", m.independent_m.re_string()),
    ];
    let mut vars = Vec::new();
    for slot in [
        VarSlot::A,
        VarSlot::B,
        VarSlot::C,
        VarSlot::D,
        VarSlot::E,
        VarSlot::F,
        VarSlot::X,
        VarSlot::Y,
        VarSlot::Z,
    ] {
        vars.push(format!("{}={}", slot.name(), m.get_var(slot).re_string()));
    }
    lines.push(format!("Vars   : {}", vars.join("  ")));

    for slot in [MatSlot::MatA, MatSlot::MatB, MatSlot::MatC, MatSlot::MatD] {
        if let Some(mat) = m.get_matrix(slot) {
            lines.push(format!(
                "{slot:?} ({}x{}): [{}]",
                mat.rows,
                mat.cols,
                mat.entries.join(", ")
            ));
        }
    }
    if let Some(mat) = &m.mat_ans {
        lines.push(format!(
            "MatAns ({}x{}): [{}]",
            mat.rows,
            mat.cols,
            mat.entries.join(", ")
        ));
    }
    for slot in [VctSlot::VctA, VctSlot::VctB, VctSlot::VctC, VctSlot::VctD] {
        if let Some(vct) = m.get_vector(slot) {
            lines.push(format!(
                "{slot:?} ({}D): [{}]",
                vct.dim,
                vct.entries.join(", ")
            ));
        }
    }
    if let Some(vct) = &m.vct_ans {
        lines.push(format!(
            "VctAns ({}D): [{}]",
            vct.dim,
            vct.entries.join(", ")
        ));
    }

    // Also surface keystroke-engine Ans if different from eval-session Ans
    let eng_ans = session.engine.state.memory.ans.re;
    if eng_ans != m.ans.re {
        lines.push(format!("Keystroke Engine Ans = {}", eng_ans.to_plain_string(15)));
    }
    lines.join("\n")
}

fn run_bench_quick() -> String {
    let mut lines = vec!["=== casio-cli bench-quick (Gate G7 quick check) ===".to_string()];

    // 1. Dec24::mul
    if let (Ok(a), Ok(b)) = (
        Dec24::parse_str("12345.67890123456"),
        Dec24::parse_str("987.6543210987654"),
    ) {
        let iters = 50_000u32;
        let t0 = Instant::now();
        for _ in 0..iters {
            if let Ok(r) = black_box(a).mul(black_box(b)) {
                black_box(r);
            }
        }
        let ns = t0.elapsed().as_nanos() as f64 / f64::from(iters);
        lines.push(format!("  Dec24::mul                : {ns:7.1} ns/op (budget < 100 ns)"));
    }

    // 2. Parse + Eval
    let mut st = MachineState::new();
    {
        let iters = 1_000u32;
        let t0 = Instant::now();
        for _ in 0..iters {
            if let Ok(r) = eval_expression(&mut st, "sin(30)+2×(3+4)^2-√(2)", None) {
                black_box(r.value.dec);
            }
        }
        let us = t0.elapsed().as_nanos() as f64 / (f64::from(iters) * 1e3);
        lines.push(format!("  Parse+Eval scientific expr: {us:7.2} µs/op (budget < 50 µs)"));
    }

    // 3. Matrix 4x4 Inv
    if let Ok(mut m4) = MatVal::new(4, 4) {
        let vals: [i64; 16] = [2, 1, 0, 3, 1, 4, 2, 1, 3, 0, 5, 2, 1, 2, 1, 6];
        for r in 0..4 {
            for c in 0..4 {
                m4.set(r, c, Dec24::from_i64(vals[r * 4 + c]));
            }
        }
        let iters = 500u32;
        let t0 = Instant::now();
        for _ in 0..iters {
            if let Ok(inv) = black_box(m4).inverse() {
                black_box(inv);
            }
        }
        let us = t0.elapsed().as_nanos() as f64 / (f64::from(iters) * 1e3);
        lines.push(format!("  Matrix 4x4 Inverse        : {us:7.2} µs/op (budget < 200 µs)"));
    }

    // 4. Polynomial Degree 4
    {
        let poly4 = [
            Dec24::from_i64(1),
            Dec24::from_i64(0),
            Dec24::from_i64(-5),
            Dec24::from_i64(0),
            Dec24::from_i64(4),
        ];
        let iters = 500u32;
        let t0 = Instant::now();
        for _ in 0..iters {
            if let Ok(sol) = solve_polynomial(4, black_box(&poly4), true) {
                black_box(sol.roots.len());
            }
        }
        let us = t0.elapsed().as_nanos() as f64 / (f64::from(iters) * 1e3);
        lines.push(format!("  Polynomial Degree 4       : {us:7.2} µs/op (budget < 200 µs)"));
    }

    // 5. Integral G7-K15
    {
        let iters = 100u32;
        let t0 = Instant::now();
        for _ in 0..iters {
            if let Ok(r) = eval_expression(&mut st, "integrate(ln(x),1,e)", None) {
                black_box(r.value.dec);
            }
        }
        let us = t0.elapsed().as_nanos() as f64 / (f64::from(iters) * 1e3);
        lines.push(format!("  Integral ∫_1^e ln(x) dx   : {us:7.2} µs/op (budget < 2000 µs)"));
    }

    lines.join("\n")
}

fn help_text() -> String {
    "\
Commands:
  eval <expr>             Evaluate an expression in the current mode (or type <expr> directly)
  keys <KEY_1> [KEY_2...] Send SSOT hardware key_id sequence (e.g. keys KEY_2 KEY_PLUS KEY_3 KEY_EQ)
  mode [1..9|A..C|name]   Show or switch active Casio fx-580VN X mode
  setup [k=v ...]         Show all 14 SETUP settings, or update (e.g. setup angleUnit=Rad numberFormat=\"Fix 3\")
  mem                     Show Ans, PreAns, M, variables A..F/x/y/z, Matrix and Vector memory
  reset                   Initialize All (SHIFT+9 -> 3)
  bench-quick             Run quick Gate G7 micro-benchmarks (Dec24, Eval, Mat4 Inv, Poly4, ∫)
  help                    Show this command reference
  quit                    Exit REPL"
        .to_string()
}

fn print_help() {
    println!("casio-cli — Headless Casio fx-580VN X backend test & REPL tool");
    println!("Usage:");
    println!("  casio-cli                     Start interactive REPL");
    println!("  casio-cli --json-rpc          Line-delimited JSON-RPC mode");
    println!("  casio-cli --ssot-summary      Print SSOT compile-time table counts");
    println!("  casio-cli --version           Print version & hardware model");
    println!("  casio-cli eval <expr>         One-shot expression evaluation");
    println!("  casio-cli keys <KEY...>       One-shot hardware keystroke sequence");
    println!("  casio-cli bench-quick         Run quick Gate G7 micro-benchmarks");
    println!();
    println!("{}", help_text());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repl_eval_keys_setup_mode_mem_reset_bench_quick() {
        let mut s = ConformanceSession::new();

        // eval & mem
        let r1 = handle_repl_command(&mut s, "eval 6÷2(1+2)");
        assert!(r1.text.contains("= 1"), "unexpected eval output: {}", r1.text);
        let mem = handle_repl_command(&mut s, "mem");
        assert!(mem.text.contains("Ans    = 1"));

        // setup update & inspection
        let set_out = handle_repl_command(&mut s, r#"setup angleUnit=Rad numberFormat="Fix 3""#);
        assert!(set_out.text.contains("Radian"));
        let show_setup = handle_repl_command(&mut s, "setup");
        assert!(show_setup.text.contains("angleUnit       = Radian"));

        // mode switch
        let mode_out = handle_repl_command(&mut s, "mode Complex");
        assert!(mode_out.text.contains("Complex"));
        let cur_mode = handle_repl_command(&mut s, "mode");
        assert!(cur_mode.text.contains("MENU 2"));

        // keys sequence
        let _ = handle_repl_command(&mut s, "reset");
        let k_out = handle_repl_command(&mut s, "keys KEY_SQRT KEY_2 KEY_RIGHT KEY_PLUS KEY_SQRT KEY_8 KEY_EQ");
        assert!(k_out.text.contains("display   : 3√2"), "unexpected keys output: {}", k_out.text);

        // bench-quick
        let b_out = handle_repl_command(&mut s, "bench-quick");
        assert!(b_out.text.contains("Dec24::mul"));
        assert!(b_out.text.contains("Matrix 4x4 Inverse"));
        assert!(b_out.text.contains("Integral"));

        // quit
        let q = handle_repl_command(&mut s, "quit");
        assert!(q.should_exit);
    }
}
