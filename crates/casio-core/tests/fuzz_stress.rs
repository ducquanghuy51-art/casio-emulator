//! Gate G5 — High-Throughput Randomized Fuzzer (>= 50,000 expressions & keystroke sequences)
//!
//! Verifies across all modes and the full 50-key hardware keymap:
//!   - 0 panics / uncaught failures
//!   - 0 NaN / Infinity / "-0" leaking into any display or JSON output
//!   - Release runtime < 3.0 seconds for 50,000+ iterations (DES-001 §6.1)

use std::time::Instant;

use casio_core::controller::CalcEngine;
use casio_core::modes::m01_calculate::eval_expression;
use casio_core::modes::m02_complex::eval_complex_expression;
use casio_core::modes::m03_base_n::eval_base_n_expression;
use casio_core::modes::m11_verify::eval_verify_expression;
use casio_core::ssot::KEYS;
use casio_core::state::MachineState;
use casio_core::types::{BaseNRadix, CalcMode};

struct SplitMix64(u64);

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self(seed)
    }
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        let idx = (self.next_u64() as usize) % items.len();
        &items[idx]
    }
}

fn assert_clean_output(display: &str, decimal: Option<f64>, ctx: &str) {
    assert!(
        !display.contains("NaN")
            && !display.contains("nan")
            && !display.contains("inf")
            && !display.contains("Inf"),
        "Forbidden NaN/Infinity leaked in display '{display}' for {ctx}"
    );
    assert_ne!(display.trim(), "-0", "Forbidden '-0' leaked for {ctx}");
    if let Some(d) = decimal {
        assert!(d.is_finite(), "Non-finite f64 ({d}) leaked for {ctx}");
        if d == 0.0 {
            assert!(!d.is_sign_negative(), "Negative zero f64 (-0.0) leaked for {ctx}");
        }
    }
}

fn gen_calc_expr(rng: &mut SplitMix64) -> String {
    const ATOMS: &[&str] = &[
        "0", "1", "2", "3", "7", "12", "0.5", "3.14", "1e-50", "1e60", "π", "e", "Ans", "x",
        "sin(30)", "cos(60)", "tan(45)", "√(2)", "√(0)", "√(-1)", "ln(2)", "ln(0)", "log(10)",
        "Abs(-5)", "5!", "0^0", "(-8)^(1/3)", "(-2)^2", "1/3", "10%", "GCD(12,18)",
    ];
    const OPS: &[&str] = &["+", "-", "×", "÷", "/", "^", "÷R", ""];
    const PREFIXES: &[&str] = &["", "-", "+", "sin(", "cos(", "√(", "ln(", "Abs(", "("];

    let parts = 1 + (rng.next_u64() % 4) as usize;
    let mut expr = String::with_capacity(48);
    let mut open_parens = 0usize;
    for i in 0..parts {
        if i > 0 {
            expr.push_str(rng.pick(OPS));
        }
        let pref = *rng.pick(PREFIXES);
        expr.push_str(pref);
        if pref.ends_with('(') {
            open_parens += 1;
        }
        expr.push_str(rng.pick(ATOMS));
        if open_parens > 0 && (rng.next_u64() & 1) == 0 {
            expr.push(')');
            open_parens -= 1;
        }
    }
    // Intentionally leave some unmatched parens to stress parser error paths too
    if !rng.next_u64().is_multiple_of(5) {
        for _ in 0..open_parens {
            expr.push(')');
        }
    }
    expr
}

fn gen_complex_expr(rng: &mut SplitMix64) -> String {
    const ATOMS: &[&str] = &[
        "1+2i", "3-i", "i", "-i", "0", "2∠30", "3∠60", "Conjg(1+i)", "Arg(1+i)", "Abs(3+4i)",
        "ReP(2+5i)", "ImP(2+5i)", "√(-4)", "√(i)", "(1+i)^2", "(1+i)^4",
    ];
    const OPS: &[&str] = &["+", "-", "×", "÷", "^", ""];
    let a = *rng.pick(ATOMS);
    let op = *rng.pick(OPS);
    let b = *rng.pick(ATOMS);
    format!("({a}){op}({b})")
}

fn gen_base_n_expr(rng: &mut SplitMix64) -> String {
    const ATOMS: &[&str] = &[
        "d0", "d1", "d-1", "d2147483647", "d-2147483648", "hFF", "hFFFFFFFF", "b1010", "o77",
        "Not(d0)", "Neg(d5)", "hZZ", "b102",
    ];
    const OPS: &[&str] = &[" + ", " - ", " × ", " ÷ ", " and ", " or ", " xor ", " xnor "];
    format!("{}{}{}", rng.pick(ATOMS), rng.pick(OPS), rng.pick(ATOMS))
}

fn gen_verify_expr(rng: &mut SplitMix64) -> String {
    const VALS: &[&str] = &["0", "1", "-2", "√(2)", "sin(30)", "1/2", "3", "π", "1/0"];
    const OPS: &[&str] = &["=", "≠", "<", ">", "≤", "≥"];
    if (rng.next_u64() & 1) == 0 {
        format!("{}{}{}", rng.pick(VALS), rng.pick(OPS), rng.pick(VALS))
    } else {
        format!(
            "{}{}{}{}{}",
            rng.pick(VALS),
            rng.pick(OPS),
            rng.pick(VALS),
            rng.pick(OPS),
            rng.pick(VALS)
        )
    }
}

#[test]
fn fuzz_50k_expressions_and_keystrokes_zero_panic_clean_output() {
    // Full 50,000 iterations in release (Gate G5); scaled to 6,000 in unoptimized debug builds
    // so `cargo test` debug completes briskly while `cargo test --release --test fuzz_stress`
    // enforces the full 50,000+ / < 3.0s hard Gate G5 & G7 contract.
    let (expr_iters, keystroke_seqs) = if cfg!(debug_assertions) {
        (4_000usize, 2_000usize)
    } else {
        (30_000usize, 20_000usize)
    };

    let mut rng = SplitMix64::new(0xFA57_580D_EC24);
    let mut state = MachineState::new();
    let start = Instant::now();

    // 1. Fuzz expression parsers & evaluators across Calculate, Complex, Base-N, Verify
    for i in 0..expr_iters {
        match i % 4 {
            0 => {
                state.switch_mode(CalcMode::Calculate);
                let expr = gen_calc_expr(&mut rng);
                if let Ok(out) = eval_expression(&mut state, &expr, None) {
                    let dec = out.value.dec.to_f64();
                    assert_clean_output(&out.display, Some(dec), &expr);
                }
            }
            1 => {
                state.switch_mode(CalcMode::Complex);
                let expr = gen_complex_expr(&mut rng);
                if let Ok(out) = eval_complex_expression(&mut state, &expr) {
                    assert_clean_output(&out.display, None, &expr);
                }
            }
            2 => {
                state.switch_mode(CalcMode::BaseN);
                let expr = gen_base_n_expr(&mut rng);
                let radix = *rng.pick(&[
                    BaseNRadix::Dec,
                    BaseNRadix::Hex,
                    BaseNRadix::Bin,
                    BaseNRadix::Oct,
                ]);
                if let Ok(out) = eval_base_n_expression(&mut state, &expr, radix, None) {
                    assert_clean_output(&out.display, None, &expr);
                }
            }
            _ => {
                state.switch_mode(CalcMode::Verify);
                let expr = gen_verify_expr(&mut rng);
                if let Ok(out) = eval_verify_expression(&mut state, &expr) {
                    assert_clean_output(out.display, None, &expr);
                }
            }
        }
    }

    // 2. Fuzz physical 50-key hardware keystroke controller (`CalcEngine`)
    let mut engine = CalcEngine::new();
    for seq in 0..keystroke_seqs {
        if seq % 25 == 0 {
            engine.reset_all();
        }
        let steps = 4 + (rng.next_u64() % 10) as usize;
        for _ in 0..steps {
            let code = (rng.next_u64() as usize % KEYS.len()) as u8;
            let frame = engine
                .press_key_code(code)
                .expect("every valid SSOT key code 0..50 must execute without error");
            for line in &frame.output_lines {
                assert_clean_output(line, engine.last_decimal, "keystroke_fuzz");
            }
            assert_clean_output(&engine.last_display, engine.last_decimal, "keystroke_last_disp");
        }
        // Finish sequence with `=` to stress execution paths across whatever wizard/mode was entered
        let _ = engine.press_key("KEY_EQ");
        let frame = engine.display_frame();
        for line in &frame.output_lines {
            assert_clean_output(line, engine.last_decimal, "keystroke_eq");
        }
    }

    let elapsed = start.elapsed();
    let total = expr_iters + keystroke_seqs;
    eprintln!(
        "[G5 Fuzz] Completed {total} iterations ({expr_iters} expressions + {keystroke_seqs} keystroke sequences) in {:.3}s (0 panics, 0 NaN/Inf/-0).",
        elapsed.as_secs_f64()
    );

    if !cfg!(debug_assertions) {
        assert!(
            total >= 50_000,
            "Release fuzz gate requires >= 50,000 iterations, got {total}"
        );
        assert!(
            elapsed.as_secs_f64() < 3.0,
            "Gate G5/G7 fuzz budget exceeded: {:.3}s >= 3.0s",
            elapsed.as_secs_f64()
        );
    }
}
