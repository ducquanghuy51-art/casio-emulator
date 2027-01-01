//! Gate G7 release micro-benchmark for M3 algebraic modes (`Complex`, `Base-N`, `Matrix 4x4`, `Vector`).
//! Target from DES-001 §6.1 / PLAN-001 M3: Matrix 4x4 operations < 200 µs on native.

use std::hint::black_box;
use std::time::Instant;

use casio_core::kernel::dec24::Dec24;
use casio_core::modes::m02_complex::eval_complex_expression;
use casio_core::modes::m03_base_n::eval_base_n_expression;
use casio_core::modes::m04_matrix::{MatVal, eval_matrix_expression};
use casio_core::modes::m05_vector::{VctVal, eval_vector_expression};
use casio_core::state::MachineState;
use casio_core::types::{BaseNRadix, CalcMode, MatSlot, VctSlot};

fn bench<F: FnMut()>(name: &str, iters: u32, budget_us: f64, mut f: F) -> bool {
    for _ in 0..10 {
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
        "{name:<42} | {avg_us:>8.2} µs/op | budget <= {budget_us:>6.0} µs | {}",
        if pass { "PASS" } else { "FAIL" }
    );
    pass
}

fn main() {
    println!("=== CASIO fx-580VN X — Gate G7 M3 Release Benchmark ===");

    let mut st_mat = MachineState::new();
    st_mat.switch_mode(CalcMode::Matrix);
    let mut a = MatVal::new(4, 4).unwrap();
    let a_vals: [i64; 16] = [
        4, 1, -2, 2,
        1, 2, 0, 1,
        -2, 0, 3, -2,
        2, 1, -2, -1,
    ];
    for (i, &v) in a_vals.iter().enumerate() {
        a.data[i] = Dec24::from_i64(v);
    }
    let mut b = MatVal::new(4, 4).unwrap();
    let b_vals: [i64; 16] = [
        2, 3, 1, -1,
        0, 5, -2, 4,
        1, -1, 6, 2,
        3, 2, 0, -3,
    ];
    for (i, &v) in b_vals.iter().enumerate() {
        b.data[i] = Dec24::from_i64(v);
    }
    st_mat.memory.set_matrix(MatSlot::MatA, a.to_matrix_data());
    st_mat.memory.set_matrix(MatSlot::MatB, b.to_matrix_data());

    let mut st_vct = MachineState::new();
    st_vct.switch_mode(CalcMode::Vector);
    let va = VctVal {
        dim: 3,
        data: [Dec24::from_i64(3), Dec24::from_i64(-4), Dec24::from_i64(12)],
    };
    let vb = VctVal {
        dim: 3,
        data: [Dec24::from_i64(-5), Dec24::from_i64(2), Dec24::from_i64(7)],
    };
    st_vct.memory.set_vector(VctSlot::VctA, va.to_vector_data());
    st_vct.memory.set_vector(VctSlot::VctB, vb.to_vector_data());

    let mut st_cplx = MachineState::new();
    st_cplx.switch_mode(CalcMode::Complex);

    let mut st_base = MachineState::new();
    st_base.switch_mode(CalcMode::BaseN);

    let mut ok = true;
    ok &= bench("Matrix 4×4: MatA×MatB", 5_000, 200.0, || {
        let out = eval_matrix_expression(&mut st_mat, "MatA×MatB").unwrap();
        black_box(out);
    });
    ok &= bench("Matrix 4×4: Det(MatA)", 5_000, 200.0, || {
        let out = eval_matrix_expression(&mut st_mat, "Det(MatA)").unwrap();
        black_box(out);
    });
    ok &= bench("Matrix 4×4: MatA^-1 (Gauss-Jordan)", 5_000, 200.0, || {
        let out = eval_matrix_expression(&mut st_mat, "MatA^-1").unwrap();
        black_box(out);
    });
    ok &= bench("Vector 3D: Angle(VctA,VctB)", 5_000, 200.0, || {
        let out = eval_vector_expression(&mut st_vct, "Angle(VctA,VctB)").unwrap();
        black_box(out);
    });
    ok &= bench("Complex: (2∠30×3∠60)▶r∠θ", 5_000, 200.0, || {
        let out = eval_complex_expression(&mut st_cplx, "(2∠30×3∠60)▶r∠θ").unwrap();
        black_box(out);
    });
    ok &= bench("Base-N: hFF+b1010+o10+d5", 10_000, 50.0, || {
        let out = eval_base_n_expression(&mut st_base, "hFF+b1010+o10+d5", BaseNRadix::Dec, None)
            .unwrap();
        black_box(out);
    });

    if !ok {
        eprintln!("One or more M3 G7 benchmarks FAILED budget!");
        std::process::exit(1);
    }
    println!("All 6 M3 Gate G7 benchmarks PASSED.");
}
