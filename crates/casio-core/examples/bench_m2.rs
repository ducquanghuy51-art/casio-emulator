//! Release-mode Gate G7 benchmark for M2 parser, evaluator, and numerical solvers.
//! Run with: `cargo run --release -p casio-core --example bench_m2`

use std::hint::black_box;
use std::time::Instant;

use casio_core::kernel::dec24::Dec24;
use casio_core::modes::m01_calculate::{eval_expression, eval_solve};
use casio_core::state::MachineState;
use casio_core::types::{AngleUnit, VarSlot};

fn bench_us<F: FnMut()>(name: &str, iters: u64, budget_us: f64, mut f: F) -> bool {
    for _ in 0..(iters / 10).max(10) {
        f();
    }
    let start = Instant::now();
    for _ in 0..iters {
        f();
    }
    let per_op_us = (start.elapsed().as_nanos() as f64) / (iters as f64) / 1_000.0;
    let pass = per_op_us <= budget_us;
    println!(
        "  [{status}] {name:<34}: {per_op_us:>8.2} µs/op  (budget <= {budget_us:.0} µs)",
        status = if pass { "PASS" } else { "FAIL" }
    );
    pass
}

fn main() {
    println!("=== [Gate G7 — M2 Parser & Numerical Solvers Benchmark (Release)] ===");
    let mut state = MachineState::new();
    let mut all_ok = true;

    all_ok &= bench_us("Parse+Eval scientific expr", 50_000, 50.0, || {
        black_box(eval_expression(&mut state, "sin(30)+2×(3+4)^2-√(2)", None).unwrap());
    });

    all_ok &= bench_us("∫_1^e ln(x) dx (GK15)", 2_000, 2_000.0, || {
        black_box(eval_expression(&mut state, "integrate(ln(x), 1, e)", None).unwrap());
    });

    all_ok &= bench_us("∫_1^5 (1/x^2) tol=1e-7 (GK15)", 1_000, 2_000.0, || {
        black_box(eval_expression(&mut state, "integrate(1/x^2, 1, 5, 1e-7)", None).unwrap());
    });

    state.setup.angle_unit = AngleUnit::Radian;
    all_ok &= bench_us("d/dx(sin(x))|_{π/3} (Richardson)", 2_000, 2_000.0, || {
        black_box(eval_expression(&mut state, "diff(sin(x), π/3)", None).unwrap());
    });

    state.setup.angle_unit = AngleUnit::Degree;
    all_ok &= bench_us("SOLVE(e^x = 2, seed=1)", 2_000, 2_000.0, || {
        black_box(
            eval_solve(
                &mut state,
                "e^x=2",
                Some(VarSlot::X),
                &[(VarSlot::X, Dec24::ONE)],
            )
            .unwrap(),
        );
    });

    if !all_ok {
        eprintln!("FAIL: One or more M2 performance budgets were exceeded.");
        std::process::exit(1);
    }
    println!("PASSED: All M2 parser & numerical benchmarks are within Gate G7 budgets.");
}
