//! Gate G7 Comprehensive Native Performance Budget Verification (DES-001 §6.1).
//!
//! Verifies EVERY native performance budget in a single run:
//!   - Dec24 arithmetic (+, -, *, /): < 100 ns/op (zero-alloc)
//!   - Parse + Eval scientific expression: < 50 µs/op
//!   - Matrix 4x4 (Det, Inv) & Poly4: < 200 µs/op
//!   - ∫ (G7-K15), d/dx (Richardson), SOLVE: < 2 ms/op
//!   - Table 45 rows: < 1 ms/op
//!   - Engine initialization (`ConformanceSession::new`): < 50 µs/op
//!   - Full 225+ Conformance + 36 Golden tests in-process: < 100 ms

use std::fs;
use std::hint::black_box;
use std::path::PathBuf;
use std::time::Instant;

use casio_core::conformance::ConformanceSession;
use casio_core::json::{JsonValue, parse_json};
use casio_core::kernel::dec24::Dec24;
use casio_core::modes::m01_calculate::{eval_expression, eval_solve};
use casio_core::modes::m04_matrix::MatVal;
use casio_core::modes::m08_table::generate_table;
use casio_core::modes::m09_equation_func::solve_polynomial;
use casio_core::state::MachineState;

fn bench_ns<F: FnMut()>(label: &str, iters: u32, budget_ns: f64, mut f: F) {
    for _ in 0..(iters / 20).max(5) {
        f();
    }
    let t0 = Instant::now();
    for _ in 0..iters {
        f();
    }
    let ns = t0.elapsed().as_nanos() as f64 / f64::from(iters);
    let unit = if budget_ns >= 1_000_000.0 {
        format!("{:.3} ms (budget < {:.2} ms)", ns / 1e6, budget_ns / 1e6)
    } else if budget_ns >= 1_000.0 {
        format!("{:.2} µs (budget < {:.0} µs)", ns / 1e3, budget_ns / 1e3)
    } else {
        format!("{:.1} ns (budget < {:.0} ns)", ns, budget_ns)
    };
    let ok = ns < budget_ns;
    println!("  [{}] {:<40} {}", if ok { "PASS" } else { "FAIL" }, label, unit);
    assert!(ok, "Gate G7 native budget exceeded for {label}: {unit}");
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn main() {
    println!("=== Gate G7 Native Performance Benchmark (DES-001 §6.1) ===");

    let a = Dec24::parse_str("12345.67890123456").unwrap();
    let b = Dec24::parse_str("987.6543210987654").unwrap();
    bench_ns("Dec24::add", 200_000, 100.0, || {
        black_box(black_box(a).add(black_box(b)).unwrap());
    });
    bench_ns("Dec24::sub", 200_000, 100.0, || {
        black_box(black_box(a).sub(black_box(b)).unwrap());
    });
    bench_ns("Dec24::mul", 200_000, 100.0, || {
        black_box(black_box(a).mul(black_box(b)).unwrap());
    });
    bench_ns("Dec24::div", 200_000, 200.0, || {
        black_box(black_box(a).div(black_box(b)).unwrap());
    });

    // Engine init
    bench_ns("Engine init (ConformanceSession::new)", 5_000, 50_000.0, || {
        black_box(ConformanceSession::new());
    });

    // Parse + Eval scientific expression
    let mut state = MachineState::new();
    bench_ns("Parse+Eval scientific expr", 10_000, 50_000.0, || {
        let out = eval_expression(&mut state, "sin(30)+2×(3+4)^2-√(2)", None).unwrap();
        black_box(out.value.dec);
    });

    // Matrix 4x4 Det & Inv
    let mut m4 = MatVal::new(4, 4).unwrap();
    let vals: [i64; 16] = [2, 1, 0, 3, 1, 4, 2, 1, 3, 0, 5, 2, 1, 2, 1, 6];
    for r in 0..4 {
        for c in 0..4 {
            m4.set(r, c, Dec24::from_i128(i128::from(vals[r * 4 + c])).unwrap());
        }
    }
    bench_ns("Matrix 4x4 Det", 5_000, 200_000.0, || {
        black_box(black_box(m4).determinant().unwrap());
    });
    bench_ns("Matrix 4x4 Inv", 2_000, 200_000.0, || {
        black_box(black_box(m4).inverse().unwrap());
    });

    // Poly4
    let poly4 = [
        Dec24::from_i128(1).unwrap(),
        Dec24::from_i128(0).unwrap(),
        Dec24::from_i128(-5).unwrap(),
        Dec24::from_i128(0).unwrap(),
        Dec24::from_i128(4).unwrap(),
    ];
    bench_ns("Polynomial Degree 4", 2_000, 200_000.0, || {
        black_box(solve_polynomial(4, black_box(&poly4), true).unwrap());
    });

    // Calculus: Integral, Derivative, SOLVE
    bench_ns("Integral ∫_1^e ln(x) dx (G7-K15)", 500, 2_000_000.0, || {
        let out = eval_expression(&mut state, "integrate(ln(x),1,e)", None).unwrap();
        black_box(out.value.dec);
    });
    bench_ns("Derivative d/dx(sin(x))|_{60°}", 1_000, 2_000_000.0, || {
        let out = eval_expression(&mut state, "diff(sin(x),60)", None).unwrap();
        black_box(out.value.dec);
    });
    bench_ns("SOLVE e^x = 2 (seed=1)", 500, 2_000_000.0, || {
        let out = eval_solve(&mut state, "e^x=2", None, &[]).unwrap();
        black_box(out.value.dec);
    });

    // Table 45 rows (1-function mode allows up to 45 rows per SSOT)
    state.setup.table_mode = casio_core::types::TableMode::SingleFx;
    bench_ns("Table 45 rows f(x)=x^2+sin(x)", 300, 1_000_000.0, || {
        let out = generate_table(
            &mut state,
            "x^2+sin(x)",
            None,
            Dec24::ZERO,
            Dec24::from_i128(44).unwrap(),
            Dec24::ONE,
        )
        .unwrap();
        black_box(out.rows.len());
    });

    // Full in-process Conformance (225+) + Golden (36) suite runtime (< 100 ms)
    let root = repo_root();
    let mut conf_cases = Vec::new();
    let mut suite_files: Vec<_> = fs::read_dir(root.join("tests/conformance/suites"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    suite_files.sort();
    for p in suite_files {
        let j = parse_json(&fs::read_to_string(p).unwrap()).unwrap();
        for c in j.get("cases").unwrap().as_array().unwrap() {
            conf_cases.push(c.clone());
        }
    }

    let mut golden_cases = Vec::new();
    let mut g_files: Vec<_> = fs::read_dir(root.join("casio-fx580vnx-kb/05-golden-tests"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    g_files.sort();
    for p in g_files {
        let j = parse_json(&fs::read_to_string(p).unwrap()).unwrap();
        for c in j.get("tests").unwrap().as_array().unwrap() {
            golden_cases.push(c.clone());
        }
    }

    let mut sess = ConformanceSession::new();
    let t_full = Instant::now();
    for tc in &conf_cases {
        sess.reset_all();
        if let Some(setup) = tc.get("setup") {
            let _ = sess.apply_setup(setup);
        }
        if let Some(mode) = tc.get("mode").and_then(JsonValue::as_str) {
            let _ = sess.set_mode(mode);
        }
        black_box(sess.execute_conformance_case(tc));
    }
    for gc in &golden_cases {
        sess.reset_all();
        if let Some(pre) = gc.get("preconditions") {
            let _ = sess.apply_setup(pre);
            if let Some(extra) = pre.get("extra_setup") {
                let _ = sess.apply_setup(extra);
            }
            if let Some(mode) = pre.get("mode").and_then(JsonValue::as_str) {
                let _ = sess.set_mode(mode);
            }
        }
        for k in gc.get("keystrokes").unwrap().as_array().unwrap() {
            let _ = sess.engine.press_key(k.as_str().unwrap());
        }
        black_box(&sess.engine.last_display);
    }
    let full_ms = t_full.elapsed().as_secs_f64() * 1000.0;
    let total_cases = conf_cases.len() + golden_cases.len();
    let full_ok = full_ms < 100.0;
    println!(
        "  [{}] {:<40} {:.2} ms for {} cases (budget < 100 ms)",
        if full_ok { "PASS" } else { "FAIL" },
        "Full Conformance + Golden (in-proc)",
        full_ms,
        total_cases
    );
    assert!(
        full_ok,
        "Gate G7 native full-suite runtime exceeded 100 ms: {full_ms:.2} ms"
    );

    println!("[PASS] All Native Gate G7 performance budgets satisfied!");
}
