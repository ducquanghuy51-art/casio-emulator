//! Release-mode micro-benchmark enforcing Gate G7 latency budgets for M1 kernel primitives.
//! Run with: `cargo run --release -p casio-core --example bench_m1`

use std::hint::black_box;
use std::time::Instant;

use casio_core::kernel::arithmetic_ext::prime_factorize;
use casio_core::kernel::dec24::Dec24;
use casio_core::kernel::transcendental;
use casio_core::types::AngleUnit;

fn bench_ns<F: FnMut()>(name: &str, iters: u64, budget_ns: f64, mut f: F) -> bool {
    // Warmup
    for _ in 0..(iters / 10).max(100) {
        f();
    }
    let start = Instant::now();
    for _ in 0..iters {
        f();
    }
    let elapsed_ns = start.elapsed().as_nanos() as f64;
    let per_op = elapsed_ns / (iters as f64);
    let pass = per_op <= budget_ns;
    println!(
        "  [{status}] {name:<26}: {per_op:>8.1} ns/op  (budget <= {budget_ns:.0} ns)",
        status = if pass { "PASS" } else { "FAIL" }
    );
    pass
}

fn main() {
    println!("=== [Gate G7 — M1 Kernel Performance Benchmark (Release)] ===");
    let a = Dec24::parse_str("123456.789012345").unwrap();
    let b = Dec24::parse_str("987.654321098765").unwrap();
    let x = Dec24::parse_str("1.23456789012345").unwrap();

    let mut all_ok = true;
    all_ok &= bench_ns("Dec24::add", 2_000_000, 100.0, || {
        black_box(black_box(a).add(black_box(b)).unwrap());
    });
    all_ok &= bench_ns("Dec24::sub", 2_000_000, 100.0, || {
        black_box(black_box(a).sub(black_box(b)).unwrap());
    });
    all_ok &= bench_ns("Dec24::mul", 2_000_000, 100.0, || {
        black_box(black_box(a).mul(black_box(b)).unwrap());
    });
    all_ok &= bench_ns("Dec24::div", 1_000_000, 200.0, || {
        black_box(black_box(a).div(black_box(b)).unwrap());
    });
    all_ok &= bench_ns("transcendental::sqrt", 200_000, 5_000.0, || {
        black_box(transcendental::sqrt(black_box(a)).unwrap());
    });
    all_ok &= bench_ns("transcendental::exp", 100_000, 10_000.0, || {
        black_box(transcendental::exp(black_box(x)).unwrap());
    });
    all_ok &= bench_ns("transcendental::ln", 100_000, 10_000.0, || {
        black_box(transcendental::ln(black_box(a)).unwrap());
    });
    all_ok &= bench_ns("transcendental::sin_cos", 100_000, 10_000.0, || {
        black_box(transcendental::sin_cos(black_box(x), AngleUnit::Radian).unwrap());
    });
    all_ok &= bench_ns("FACT(9999999967 prime)", 2_000, 500_000.0, || {
        black_box(prime_factorize(black_box(9_999_999_967)).unwrap());
    });

    if !all_ok {
        eprintln!("FAIL: One or more M1 performance budgets were exceeded.");
        std::process::exit(1);
    }
    println!("PASSED: All M1 kernel benchmarks are within Gate G7 budgets.");
}
