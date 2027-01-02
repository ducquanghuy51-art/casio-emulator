//! Gate G5 — Property-Based Testing: 12 Algebraic & Numerical Invariant Groups
//!
//! Uses a deterministic, zero-dependency SplitMix64 PRNG so the workspace remains
//! 100% offline-buildable while testing thousands of randomized inputs across all
//! mathematical subsystems of `casio-core`.

use casio_core::kernel::arithmetic_ext::{
    div_rem, factorial, gcd_casio, lcm_casio, ncr, npr, pol, prime_factorize, rec,
};
use casio_core::kernel::dec24::Dec24;
use casio_core::kernel::exact_rational::ExactRational;
use casio_core::kernel::transcendental::{
    acos, acosh, asin, asinh, atan, atanh, cbrt, cos, cosh, exp, ln, log10, sin, sinh, sqrt, tan,
    tanh,
};
use casio_core::modes::m01_calculate::eval_expression;
use casio_core::modes::m02_complex::ComplexVal;
use casio_core::modes::m03_base_n::{eval_base_n_expression, format_base_n};
use casio_core::modes::m04_matrix::MatVal;
use casio_core::modes::m05_vector::VctVal;
use casio_core::modes::m06_statistics::compute_one_var;
use casio_core::modes::m07_distribution::{binomial_pd, inverse_normal, normal_cd};
use casio_core::modes::m09_equation_func::{
    SimulSolution, eval_poly_real, solve_polynomial, solve_simul,
};
use casio_core::modes::m12_ratio::{RatioType, solve_ratio};
use casio_core::state::MachineState;
use casio_core::types::{AngleUnit, BaseNRadix, CalcMode};

struct Rng(u64);

impl Rng {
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
    fn range_i64(&mut self, lo: i64, hi: i64) -> i64 {
        let span = (hi - lo + 1) as u64;
        lo + (self.next_u64() % span) as i64
    }
    fn dec_in(&mut self, lo: f64, hi: f64) -> Dec24 {
        let u = ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64);
        let v = lo + u * (hi - lo);
        Dec24::parse_str(&format!("{v:.10}")).unwrap()
    }
}

fn d_int(v: i64) -> Dec24 {
    Dec24::from_i128(i128::from(v)).unwrap()
}

fn assert_dec_close(actual: Dec24, expected: Dec24, rel_tol: f64, abs_tol: f64, ctx: &str) {
    let a = actual.to_f64();
    let e = expected.to_f64();
    assert!(
        a.is_finite() && e.is_finite(),
        "{ctx}: non-finite ({a}, {e})"
    );
    let diff = (a - e).abs();
    let scale = e.abs().max(1.0);
    assert!(
        diff <= abs_tol || diff <= rel_tol * scale,
        "{ctx}: actual={a} ({actual:?}), expected={e} ({expected:?}), diff={diff}"
    );
}

fn assert_no_neg_zero(d: Dec24, ctx: &str) {
    let s = d.to_plain_string(15);
    assert_ne!(s, "-0", "{ctx}: produced negative zero string");
    if d.is_zero() {
        assert!(!d.is_negative(), "{ctx}: Dec24 zero had negative sign");
    }
}

// =========================================================================
// Group 1: Dec24 Field Axioms, Identities & Zero Sign Hygiene
// =========================================================================
#[test]
fn inv01_dec24_field_axioms_and_zero_hygiene() {
    let mut rng = Rng::new(0x0005_8001);
    for _ in 0..300 {
        let a = rng.dec_in(-1e6, 1e6);
        let b = rng.dec_in(-1e6, 1e6);
        let c = rng.dec_in(-1e4, 1e4);

        // Commutativity
        assert_eq!(a.add(b).unwrap(), b.add(a).unwrap(), "add commutativity");
        assert_eq!(a.mul(b).unwrap(), b.mul(a).unwrap(), "mul commutativity");

        // Additive inverse -> exact +0 (never -0)
        let zero = a.add(a.neg()).unwrap();
        assert!(zero.is_zero());
        assert_no_neg_zero(zero, "a + (-a)");

        // Cancellation: (a + b) - b == a
        let back_add = a.add(b).unwrap().sub(b).unwrap();
        assert_dec_close(back_add, a, 1e-18, 1e-14, "(a+b)-b == a");

        // Multiplicative inverse: (a * b) / b == a for non-tiny b
        if b.abs().to_f64() > 1e-2 {
            let back_mul = a.mul(b).unwrap().div(b).unwrap();
            assert_dec_close(back_mul, a, 1e-18, 1e-14, "(a*b)/b == a");
        }

        // Distributivity: a*(b+c) == a*b + a*c
        let lhs = a.mul(b.add(c).unwrap()).unwrap();
        let rhs = a.mul(b).unwrap().add(a.mul(c).unwrap()).unwrap();
        assert_dec_close(lhs, rhs, 1e-18, 1e-12, "distributivity");
    }
}

// =========================================================================
// Group 2: Powers, Square/Cube Roots & Pol/Rec Roundtrip
// =========================================================================
#[test]
fn inv02_roots_and_polar_rectangular_roundtrip() {
    let mut rng = Rng::new(0x0005_8002);
    for _ in 0..200 {
        let x = rng.dec_in(1e-4, 1e5);
        let sq = sqrt(x).unwrap();
        assert_dec_close(sq.mul(sq).unwrap(), x, 1e-18, 1e-14, "(sqrt x)^2 == x");

        let signed = rng.dec_in(-1e4, 1e4);
        let cb = cbrt(signed).unwrap();
        let cb3 = cb.mul(cb).unwrap().mul(cb).unwrap();
        assert_dec_close(cb3, signed, 1e-18, 1e-13, "(cbrt x)^3 == x");

        // Pol <-> Rec roundtrip across Degree, Radian, Gradian
        let px = rng.dec_in(-100.0, 100.0);
        let py = rng.dec_in(-100.0, 100.0);
        if px.abs().to_f64() + py.abs().to_f64() > 1e-2 {
            for unit in [AngleUnit::Degree, AngleUnit::Radian, AngleUnit::Gradian] {
                let (r, th) = pol(px, py, unit).unwrap();
                let (rx, ry) = rec(r, th, unit).unwrap();
                assert_dec_close(rx, px, 1e-14, 1e-12, "Rec(Pol).x");
                assert_dec_close(ry, py, 1e-14, 1e-12, "Rec(Pol).y");
            }
        }
    }
}

// =========================================================================
// Group 3: Trigonometric Identities Across Degree / Radian / Gradian
// =========================================================================
#[test]
fn inv03_trigonometric_identities() {
    let mut rng = Rng::new(0x0005_8003);
    let one = Dec24::ONE;
    for unit in [AngleUnit::Degree, AngleUnit::Radian, AngleUnit::Gradian] {
        for _ in 0..80 {
            let theta = rng.dec_in(-200.0, 200.0);
            let s = sin(theta, unit).unwrap();
            let c = cos(theta, unit).unwrap();

            // Pythagorean identity: sin^2 + cos^2 == 1
            let pyth = s.mul(s).unwrap().add(c.mul(c).unwrap()).unwrap();
            assert_dec_close(pyth, one, 1e-16, 1e-16, "sin^2+cos^2=1");

            // Parity: sin(-x) == -sin(x), cos(-x) == cos(x)
            assert_dec_close(sin(theta.neg(), unit).unwrap(), s.neg(), 1e-16, 1e-16, "sin odd");
            assert_dec_close(cos(theta.neg(), unit).unwrap(), c, 1e-16, 1e-16, "cos even");

            // tan(x) == sin(x)/cos(x) away from poles
            if c.abs().to_f64() > 0.05 {
                let t = tan(theta, unit).unwrap();
                let ratio = s.div(c).unwrap();
                assert_dec_close(t, ratio, 1e-15, 1e-15, "tan = sin/cos");
            }

            // Inverse trig principal domain roundtrips
            let u = rng.dec_in(-0.999, 0.999);
            assert_dec_close(sin(asin(u, unit).unwrap(), unit).unwrap(), u, 1e-15, 1e-15, "sin(asin)");
            assert_dec_close(cos(acos(u, unit).unwrap(), unit).unwrap(), u, 1e-15, 1e-15, "cos(acos)");
            let w = rng.dec_in(-20.0, 20.0);
            assert_dec_close(tan(atan(w, unit).unwrap(), unit).unwrap(), w, 1e-14, 1e-14, "tan(atan)");
        }
    }
}

// =========================================================================
// Group 4: Exponential & Logarithmic Identities
// =========================================================================
#[test]
fn inv04_exp_and_log_identities() {
    let mut rng = Rng::new(0x0005_8004);
    for _ in 0..200 {
        let x = rng.dec_in(-40.0, 40.0);
        let ex = exp(x).unwrap();
        assert_dec_close(ln(ex).unwrap(), x, 1e-16, 1e-15, "ln(exp(x)) == x");

        let a = rng.dec_in(1e-3, 1e5);
        let b = rng.dec_in(1e-3, 1e5);
        assert_dec_close(exp(ln(a).unwrap()).unwrap(), a, 1e-16, 1e-14, "exp(ln(a)) == a");

        // Product rule: ln(a*b) == ln(a) + ln(b)
        let ln_ab = ln(a.mul(b).unwrap()).unwrap();
        let ln_sum = ln(a).unwrap().add(ln(b).unwrap()).unwrap();
        assert_dec_close(ln_ab, ln_sum, 1e-16, 1e-15, "ln(ab) = ln(a)+ln(b)");

        // log10(a*b) == log10(a) + log10(b)
        let l10_ab = log10(a.mul(b).unwrap()).unwrap();
        let l10_sum = log10(a).unwrap().add(log10(b).unwrap()).unwrap();
        assert_dec_close(l10_ab, l10_sum, 1e-16, 1e-15, "log10(ab) = log10(a)+log10(b)");
    }
}

// =========================================================================
// Group 5: Hyperbolic & Inverse Hyperbolic Identities
// =========================================================================
#[test]
fn inv05_hyperbolic_identities() {
    let mut rng = Rng::new(0x0005_8005);
    for _ in 0..150 {
        let x = rng.dec_in(-10.0, 10.0);
        let sh = sinh(x).unwrap();
        let ch = cosh(x).unwrap();
        let th = tanh(x).unwrap();

        // Factored identity: (cosh - sinh)(cosh + sinh) == 1 (at |x|=10, e^10 vs e^-10 loses ~8.7 of 24 digits)
        let factored = ch.sub(sh).unwrap().mul(ch.add(sh).unwrap()).unwrap();
        assert_dec_close(factored, Dec24::ONE, 1e-13, 1e-13, "(cosh-sinh)(cosh+sinh)=1");

        // Expanded identity: cosh^2 - sinh^2 == 1 (cosh^2 ~ 1.2e8 at |x|=10 -> ~8 digits cancellation on Dec24)
        let diff = ch.mul(ch).unwrap().sub(sh.mul(sh).unwrap()).unwrap();
        assert_dec_close(diff, Dec24::ONE, 1e-11, 1e-11, "cosh^2 - sinh^2 = 1");

        // tanh == sinh/cosh
        assert_dec_close(th, sh.div(ch).unwrap(), 1e-16, 1e-16, "tanh = sinh/cosh");

        // Inverse roundtrips
        assert_dec_close(asinh(sh).unwrap(), x, 1e-15, 1e-14, "asinh(sinh)");
        assert_dec_close(acosh(ch).unwrap(), x.abs(), 1e-14, 1e-13, "acosh(cosh) == |x|");
        let u = rng.dec_in(-0.99, 0.99);
        assert_dec_close(tanh(atanh(u).unwrap()).unwrap(), u, 1e-15, 1e-15, "tanh(atanh)");
    }
}

// =========================================================================
// Group 6: Discrete Arithmetic (GCD/LCM, ÷R, FACT, nPr/nCr)
// =========================================================================
#[test]
fn inv06_discrete_number_theory_invariants() {
    let mut rng = Rng::new(0x0005_8006);
    for _ in 0..150 {
        let a = rng.range_i64(1, 50_000);
        let b = rng.range_i64(1, 50_000);
        let da = d_int(a);
        let db = d_int(b);

        // gcd(a,b) * lcm(a,b) == a * b
        let g = gcd_casio(da, db).unwrap().dec;
        let l = lcm_casio(da, db).unwrap().dec;
        assert_dec_close(g.mul(l).unwrap(), da.mul(db).unwrap(), 1e-18, 1e-12, "gcd*lcm == a*b");

        // a ÷R b: a == q*b + r, 0 < r < b; an ordinary division without quotient or remainder (p. 44)
        let int = |n: i64| ExactRational::from_int(n.into());
        match div_rem(int(a), int(b)) {
            Some((q, r)) => {
                let r = r.num() as i64;
                assert_eq!(q * b + r, a, "div_rem identity");
                assert!(r > 0 && r < b, "div_rem remainder bounds");
            }
            None => assert!(a < b || a % b == 0, "{a} ÷R {b}"),
        }

        // Prime factorization reconstructs n and every factor is prime
        let n = rng.range_i64(2, 500_000) as u64;
        let factors = prime_factorize(n).unwrap();
        let mut prod = 1u64;
        for &(p, e) in &factors {
            assert!(p >= 2 && e >= 1);
            let mut d = 2u64;
            while d * d <= p {
                assert_ne!(p % d, 0, "factor {p} of {n} is not prime");
                d += 1;
            }
            prod *= p.pow(e);
        }
        assert_eq!(prod, n, "FACT product must reconstruct n");
    }

    // Combinatorics: nPr == nCr * r!
    for n in 0..=15 {
        for r in 0..=n {
            let dn = d_int(n);
            let dr = d_int(r);
            let p = npr(dn, dr).unwrap().dec;
            let c = ncr(dn, dr).unwrap().dec;
            let rf = factorial(dr).unwrap().dec;
            assert_dec_close(p, c.mul(rf).unwrap(), 1e-18, 1e-12, "nPr == nCr * r!");
        }
    }
}

// =========================================================================
// Group 7: Complex Arithmetic & Polar/Rectangular Roundtrip
// =========================================================================
#[test]
fn inv07_complex_algebra_invariants() {
    let mut rng = Rng::new(0x0005_8007);
    for _ in 0..150 {
        let z1 = ComplexVal::new(rng.dec_in(-50.0, 50.0), rng.dec_in(-50.0, 50.0));
        let z2 = ComplexVal::new(rng.dec_in(-50.0, 50.0), rng.dec_in(-50.0, 50.0));

        // |z1 * z2| == |z1| * |z2|
        let prod = z1.mul(z2).unwrap();
        let lhs_abs = prod.abs_mod().unwrap();
        let rhs_abs = z1.abs_mod().unwrap().mul(z2.abs_mod().unwrap()).unwrap();
        assert_dec_close(lhs_abs, rhs_abs, 1e-15, 1e-13, "|z1*z2| == |z1||z2|");

        // z + conjg(z) == 2*Re(z)
        let sum_c = z1.add(z1.conjg()).unwrap();
        assert_dec_close(sum_c.re, z1.re.mul(d_int(2)).unwrap(), 1e-18, 1e-14, "z+conj re");
        assert!(sum_c.im.is_zero(), "z+conj im must be 0");

        // (z1 / z2) * z2 == z1
        if z2.abs_mod().unwrap().to_f64() > 0.1 {
            let back = z1.div(z2).unwrap().mul(z2).unwrap();
            assert_dec_close(back.re, z1.re, 1e-15, 1e-12, "(z1/z2)*z2 re");
            assert_dec_close(back.im, z1.im, 1e-15, 1e-12, "(z1/z2)*z2 im");
        }

        // Polar roundtrip
        if z1.abs_mod().unwrap().to_f64() > 0.05 {
            let r = z1.abs_mod().unwrap();
            let ang = z1.arg(AngleUnit::Degree).unwrap();
            let rec_z = ComplexVal::from_polar(r, ang, AngleUnit::Degree).unwrap();
            assert_dec_close(rec_z.re, z1.re, 1e-14, 1e-12, "polar->rect re");
            assert_dec_close(rec_z.im, z1.im, 1e-14, 1e-12, "polar->rect im");
        }
    }
}

// =========================================================================
// Group 8: Base-N 32-Bit Two's Complement & Bitwise Boolean Laws
// =========================================================================
#[test]
fn inv08_base_n_twos_complement_and_demorgan() {
    let mut rng = Rng::new(0x0005_8008);
    let mut state = MachineState::new();
    state.switch_mode(CalcMode::BaseN);

    for _ in 0..150 {
        let a = rng.next_u64() as i32;
        let b = rng.next_u64() as i32;
        let hex_a = format!("h{}", format_base_n(a, BaseNRadix::Hex));
        let hex_b = format!("h{}", format_base_n(b, BaseNRadix::Hex));

        // Double Not: Not(Not(a)) == a
        let nn = eval_base_n_expression(
            &mut state,
            &format!("Not(Not({hex_a}))"),
            BaseNRadix::Dec,
            None,
        )
        .unwrap();
        assert_eq!(nn.value, a, "Not(Not(a)) == a");

        // De Morgan: Not(a and b) == (Not(a)) or (Not(b))
        let lhs = eval_base_n_expression(
            &mut state,
            &format!("Not({hex_a} and {hex_b})"),
            BaseNRadix::Dec,
            None,
        )
        .unwrap();
        let rhs = eval_base_n_expression(
            &mut state,
            &format!("Not({hex_a}) or Not({hex_b})"),
            BaseNRadix::Dec,
            None,
        )
        .unwrap();
        assert_eq!(lhs.value, rhs.value, "De Morgan law");

        // XOR involution: (a xor b) xor b == a
        let xback = eval_base_n_expression(
            &mut state,
            &format!("({hex_a} xor {hex_b}) xor {hex_b}"),
            BaseNRadix::Dec,
            None,
        )
        .unwrap();
        assert_eq!(xback.value, a, "(a xor b) xor b == a");

        // Radix roundtrip across DEC/HEX/BIN/OCT
        for (radix, prefix) in [
            (BaseNRadix::Hex, "h"),
            (BaseNRadix::Bin, "b"),
            (BaseNRadix::Oct, "o"),
        ] {
            let repr = format_base_n(a, radix);
            let parsed = eval_base_n_expression(
                &mut state,
                &format!("{prefix}{repr}"),
                BaseNRadix::Dec,
                None,
            )
            .unwrap();
            assert_eq!(parsed.value, a, "radix roundtrip {prefix}{repr}");
        }
    }
}

// =========================================================================
// Group 9: Matrix 2x2..4x4 Algebraic Laws (Det, Trn, Inv, Identity)
// =========================================================================
#[test]
fn inv09_matrix_algebra_invariants() {
    let mut rng = Rng::new(0x0005_8009);
    for dim in 2..=4usize {
        let eye = MatVal::identity(dim as u8).unwrap();
        for _ in 0..30 {
            let mut a = MatVal::new(dim as u8, dim as u8).unwrap();
            let mut b = MatVal::new(dim as u8, dim as u8).unwrap();
            for r in 0..dim {
                for c in 0..dim {
                    a.set(r, c, d_int(rng.range_i64(-5, 5)));
                    b.set(r, c, d_int(rng.range_i64(-5, 5)));
                }
            }

            // (A^T)^T == A and det(A^T) == det(A)
            let at = a.transpose().unwrap();
            assert_eq!(at.transpose().unwrap(), a, "(A^T)^T == A");
            let det_a = a.determinant().unwrap();
            let det_at = at.determinant().unwrap();
            assert_dec_close(det_at, det_a, 1e-14, 1e-12, "det(A^T) == det(A)");

            // det(A * B) == det(A) * det(B)
            let ab = a.mat_mul(b).unwrap();
            let det_ab = ab.determinant().unwrap();
            let det_b = b.determinant().unwrap();
            assert_dec_close(
                det_ab,
                det_a.mul(det_b).unwrap(),
                1e-13,
                1e-11,
                "det(AB)=det(A)det(B)",
            );

            // A * I == A
            assert_eq!(a.mat_mul(eye).unwrap(), a, "A * I == A");

            // If non-singular, A * A^-1 == I
            if det_a.abs().to_f64() >= 1.0 {
                let inv = a.inverse().unwrap();
                let prod = a.mat_mul(inv).unwrap();
                for r in 0..dim {
                    for c in 0..dim {
                        let exp_v = if r == c { Dec24::ONE } else { Dec24::ZERO };
                        assert_dec_close(prod.get(r, c), exp_v, 1e-12, 1e-11, "A * A^-1 == I");
                    }
                }
            }
        }
    }
}

// =========================================================================
// Group 10: Vector 2D/3D Dot, Cross, Orthogonality, UnitV & Cauchy-Schwarz
// =========================================================================
#[test]
fn inv10_vector_geometry_invariants() {
    let mut rng = Rng::new(0x0005_800A);
    for _ in 0..120 {
        let mut u = VctVal::new(3).unwrap();
        let mut v = VctVal::new(3).unwrap();
        for i in 0..3 {
            u.data[i] = rng.dec_in(-20.0, 20.0);
            v.data[i] = rng.dec_in(-20.0, 20.0);
        }

        // Commutative dot product
        let uv = u.dot(v).unwrap();
        let vu = v.dot(u).unwrap();
        assert_dec_close(uv, vu, 1e-18, 1e-14, "u.v == v.u");

        // Cauchy-Schwarz: |u.v| <= |u| * |v|
        let nu = u.norm().unwrap();
        let nv = v.norm().unwrap();
        assert!(
            uv.abs().to_f64() <= nu.mul(nv).unwrap().to_f64() + 1e-12,
            "Cauchy-Schwarz violation"
        );

        // Anti-symmetric cross product & orthogonality
        let c_uv = u.cross(v).unwrap();
        let c_vu = v.cross(u).unwrap();
        for i in 0..3 {
            assert_dec_close(
                c_uv.data[i],
                c_vu.data[i].neg(),
                1e-16,
                1e-14,
                "u x v == -(v x u)",
            );
        }
        assert_dec_close(c_uv.dot(u).unwrap(), Dec24::ZERO, 1e-12, 1e-11, "(u x v).u == 0");
        assert_dec_close(c_uv.dot(v).unwrap(), Dec24::ZERO, 1e-12, 1e-11, "(u x v).v == 0");

        // |UnitV(u)| == 1
        if nu.to_f64() > 0.1 {
            let unit_u = u.unit().unwrap();
            assert_dec_close(unit_u.norm().unwrap(), Dec24::ONE, 1e-15, 1e-14, "|UnitV(u)| == 1");
        }
    }
}

// =========================================================================
// Group 11: Solvers (Simul, Poly2..4), Ratio & Definite Integral Linearity
// =========================================================================
#[test]
fn inv11_solvers_ratio_and_integral_invariants() {
    let mut rng = Rng::new(0x0005_800B);

    // Linear systems: construct diagonally dominant A so unique solution always exists
    for n in 2..=4usize {
        for _ in 0..20 {
            let mut x_true = Vec::with_capacity(n);
            for _ in 0..n {
                x_true.push(d_int(rng.range_i64(-8, 8)));
            }
            let mut aug = Vec::with_capacity(n);
            for r in 0..n {
                let mut row = Vec::with_capacity(n + 1);
                let mut rhs = Dec24::ZERO;
                for (c, &xt) in x_true.iter().enumerate() {
                    let v = if r == c {
                        d_int(rng.range_i64(15, 25))
                    } else {
                        d_int(rng.range_i64(-3, 3))
                    };
                    rhs = rhs.add(v.mul(xt).unwrap()).unwrap();
                    row.push(v);
                }
                row.push(rhs);
                aug.push(row);
            }
            let sol = solve_simul(n, &aug).unwrap();
            match sol {
                SimulSolution::Unique(xs) => {
                    for i in 0..n {
                        assert_dec_close(xs[i], x_true[i], 1e-11, 1e-10, "simul unique root");
                    }
                }
                other => panic!(
                    "expected unique solution for diagonally dominant system, got {other:?}"
                ),
            }
        }
    }

    // Polynomial roots: build factored real polynomials of degree 2..4 and verify P(r) == 0
    for deg in 2..=4usize {
        for _ in 0..15 {
            let mut roots_in = Vec::with_capacity(deg);
            for _ in 0..deg {
                roots_in.push(d_int(rng.range_i64(-6, 6)));
            }
            let mut coeffs = vec![Dec24::ONE];
            for &r in &roots_in {
                let mut next = vec![Dec24::ZERO; coeffs.len() + 1];
                for (i, &c) in coeffs.iter().enumerate() {
                    next[i] = next[i].add(c).unwrap();
                    next[i + 1] = next[i + 1].sub(c.mul(r).unwrap()).unwrap();
                }
                coeffs = next;
            }
            let sol = solve_polynomial(deg, &coeffs, true).unwrap();
            assert!(!sol.roots.is_empty());
            for rt in &sol.roots {
                if rt.im.is_zero() {
                    let residual = eval_poly_real(&coeffs, rt.re).unwrap();
                    assert_dec_close(residual, Dec24::ZERO, 1e-8, 1e-7, "P(root) == 0");
                }
            }
        }
    }

    // Ratio cross-multiplication invariant
    let mut ratio_state = MachineState::new();
    for _ in 0..40 {
        let ai = rng.range_i64(1, 50);
        let bi = rng.range_i64(1, 50);
        let di = rng.range_i64(1, 50);
        let a = d_int(ai);
        let b = d_int(bi);
        let d = d_int(di);
        let (as_, bs_, ds_) = (ai.to_string(), bi.to_string(), di.to_string());
        let r1 = solve_ratio(&mut ratio_state, RatioType::UnknownC, &as_, &bs_, &ds_).unwrap();
        assert_dec_close(
            a.mul(d).unwrap(),
            b.mul(r1.value.dec).unwrap(),
            1e-13,
            1e-11,
            "Ratio Type 1 A*D == B*X",
        );
        let r2 = solve_ratio(&mut ratio_state, RatioType::UnknownD, &as_, &bs_, &ds_).unwrap();
        assert_dec_close(
            a.mul(r2.value.dec).unwrap(),
            b.mul(d).unwrap(),
            1e-13,
            1e-11,
            "Ratio Type 2 A*X == B*C",
        );
    }

    // Integral orientation & additivity: ∫_a^b = -∫_b^a and ∫_a^c + ∫_c^b = ∫_a^b
    let mut state = MachineState::new();
    let i_02 = eval_expression(&mut state, "integrate(x^2+1, 0, 2)", None)
        .unwrap()
        .value
        .dec;
    let i_20 = eval_expression(&mut state, "integrate(x^2+1, 2, 0)", None)
        .unwrap()
        .value
        .dec;
    let i_01 = eval_expression(&mut state, "integrate(x^2+1, 0, 1)", None)
        .unwrap()
        .value
        .dec;
    let i_12 = eval_expression(&mut state, "integrate(x^2+1, 1, 2)", None)
        .unwrap()
        .value
        .dec;
    assert_dec_close(i_02, i_20.neg(), 1e-11, 1e-11, "integral reversal");
    assert_dec_close(
        i_02,
        i_01.add(i_12).unwrap(),
        1e-11,
        1e-11,
        "integral additivity",
    );
}

// =========================================================================
// Group 12: Statistics Order Bounds & Probability Distribution Laws
// =========================================================================
#[test]
fn inv12_statistics_and_distribution_invariants() {
    let mut rng = Rng::new(0x0005_800C);

    // 1-Var order statistics & variance ordering: min <= Q1 <= Med <= Q3 <= max, sigma^2 <= s^2
    for _ in 0..40 {
        let len = rng.range_i64(4, 30) as usize;
        let mut xs = Vec::with_capacity(len);
        for _ in 0..len {
            xs.push(rng.dec_in(-100.0, 100.0));
        }
        let st = compute_one_var(&xs, None, false).unwrap();
        let q1 = st.q1.unwrap();
        let med = st.med.unwrap();
        let q3 = st.q3.unwrap();
        let s2 = st.s2_x.unwrap();
        assert!(st.min_x.to_f64() <= q1.to_f64() + 1e-12);
        assert!(q1.to_f64() <= med.to_f64() + 1e-12);
        assert!(med.to_f64() <= q3.to_f64() + 1e-12);
        assert!(q3.to_f64() <= st.max_x.to_f64() + 1e-12);
        assert!(st.sigma2_x.to_f64() <= s2.to_f64() + 1e-12);
    }

    // Normal CD symmetry & Inverse Normal roundtrip
    let lower_inf = Dec24::parse_str("-1e10").unwrap();
    for _ in 0..40 {
        let p = rng.dec_in(0.001, 0.999);
        let sigma = rng.dec_in(0.5, 5.0);
        let mu = rng.dec_in(-10.0, 10.0);
        let x = inverse_normal(p, sigma, mu).unwrap();
        let p_back = normal_cd(lower_inf, x, sigma, mu).unwrap();
        assert_dec_close(p_back, p, 1e-10, 1e-10, "NormalCD(InvNorm(p)) == p");
    }

    // Binomial PD probabilities sum to 1
    for n in [1, 5, 10, 15] {
        let p = rng.dec_in(0.1, 0.9);
        let dn = d_int(n);
        let mut total = Dec24::ZERO;
        for k in 0..=n {
            let pk = binomial_pd(d_int(k), dn, p).unwrap();
            assert!(pk.to_f64() >= 0.0 && pk.to_f64() <= 1.0 + 1e-12);
            total = total.add(pk).unwrap();
        }
        assert_dec_close(total, Dec24::ONE, 1e-12, 1e-12, "sum BinomialPD == 1");
    }
}
