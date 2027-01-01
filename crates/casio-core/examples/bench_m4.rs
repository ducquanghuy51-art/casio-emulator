//! Gate G7 release micro-benchmark for M4 modes (`Statistics`, `Distribution`, `Table`, `Equation`, `Inequality`).
//! Targets from DES-001 §6.1 / PLAN-001 M4:
//! - Polynomial deg 4 (`Poly4`) < 200 µs
//! - Table 45 rows < 1 ms (1000 µs)

use std::hint::black_box;
use std::time::Instant;

use casio_core::kernel::dec24::Dec24;
use casio_core::modes::m06_statistics::compute_one_var;
use casio_core::modes::m07_distribution::{inverse_normal, normal_cd};
use casio_core::modes::m08_table::generate_table;
use casio_core::modes::m09_equation_func::{solve_polynomial, solve_simul};
use casio_core::modes::m10_inequality::{IneqOp, solve_inequality};
use casio_core::state::{MachineState, SetupState};
use casio_core::types::{CalcMode, TableMode};

fn bench<F: FnMut()>(name: &str, iters: u32, budget_us: f64, mut f: F) -> bool {
    for _ in 0..5 {
        f();
    }
    let start = Instant::now();
    for _ in 0..iters {
        f();
    }
    let elapsed_us = start.elapsed().as_secs_f64() * 1e6;
    let avg_us = elapsed_us / f64::from(iters);
    let pass = avg_us <= budget_us;
    println!(
        "{name:<44} | {avg_us:>8.2} µs/op | budget <= {budget_us:>6.0} µs | {}",
        if pass { "PASS" } else { "FAIL" }
    );
    pass
}

fn main() {
    println!("=== CASIO fx-580VN X — Gate G7 M4 Release Benchmark ===");

    let poly4_coeffs: Vec<Dec24> = [1, -2, -5, 6, 1]
        .into_iter()
        .map(Dec24::from_i64)
        .collect();
    let ineq4_coeffs: Vec<Dec24> = [1, 0, -5, 0, 4]
        .into_iter()
        .map(Dec24::from_i64)
        .collect();
    let simul4: Vec<Vec<Dec24>> = vec![
        vec![1, 1, 1, 1, 10],
        vec![2, -1, 1, 0, 3],
        vec![1, 2, -1, 1, 6],
        vec![0, 1, 2, -1, 4],
    ]
    .into_iter()
    .map(|r| r.into_iter().map(Dec24::from_i64).collect())
    .collect();
    let stat_160: Vec<Dec24> = (1..=160).map(Dec24::from_i64).collect();
    let setup = SetupState::default();

    let mut st_tbl = MachineState::new();
    st_tbl.switch_mode(CalcMode::Table);
    st_tbl.setup.table_mode = TableMode::SingleFx;

    let p975 = Dec24::parse_str("0.975").unwrap();

    let mut ok = true;
    ok &= bench("Equation: Poly4 (Aberth-Ehrlich on Dec24)", 2_000, 200.0, || {
        let out = solve_polynomial(4, &poly4_coeffs, true).unwrap();
        black_box(out);
    });
    ok &= bench("Equation: Simul 4×4 (Gauss-Jordan RREF)", 5_000, 200.0, || {
        let out = solve_simul(4, &simul4).unwrap();
        black_box(out);
    });
    ok &= bench("Inequality: Deg 4 sign chart", 2_000, 200.0, || {
        let out = solve_inequality(4, IneqOp::Le, &ineq4_coeffs, &setup).unwrap();
        black_box(out);
    });
    ok &= bench("Table: 45 rows f(x) = x^2 + sin(x)", 500, 1_000.0, || {
        let out = generate_table(
            &mut st_tbl,
            "x^2+sin(x)",
            None,
            Dec24::ZERO,
            Dec24::from_i64(44),
            Dec24::ONE,
        )
        .unwrap();
        black_box(out);
    });
    ok &= bench("Distribution: Normal CD [-1, 1]", 2_000, 200.0, || {
        let out = normal_cd(Dec24::from_i64(-1), Dec24::ONE, Dec24::ONE, Dec24::ZERO).unwrap();
        black_box(out);
    });
    ok &= bench("Distribution: Inverse Normal (0.975)", 1_000, 500.0, || {
        let out = inverse_normal(p975, Dec24::ONE, Dec24::ZERO).unwrap();
        black_box(out);
    });
    ok &= bench("Statistics: 1-Var 160 rows + quartiles", 1_000, 500.0, || {
        let out = compute_one_var(&stat_160, None, false).unwrap();
        black_box(out);
    });

    if !ok {
        eprintln!("One or more M4 G7 benchmarks FAILED budget!");
        std::process::exit(1);
    }
    println!("All 7 M4 Gate G7 benchmarks PASSED.");
}
