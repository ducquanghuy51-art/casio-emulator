use casio_core::formatter::{
    format_decimal, format_real, format_status_symbols, rnd_value, sd_toggle_cycle,
};
use casio_core::kernel::arithmetic_ext::{
    apply_metric_conversion, dec_to_dms, div_rem, dms_to_dec, factorial, format_prime_factors,
    gcd_casio, int_trunc, intg_floor, lcm_casio, ncr, npr, percent_add_sub, percent_unary, pol,
    prime_factorize, rec, scientific_constant_dec,
};
use casio_core::kernel::dec24::Dec24;
use casio_core::kernel::exact_rational::ExactRational;
use casio_core::kernel::exact_surd::{ExactSurd, RealValue};
use casio_core::kernel::exact_trig::{acos_val, asin_val, atan_val, cos_val, sin_val, tan_val};
use casio_core::kernel::power_root::{nth_root, pow_real};
use casio_core::kernel::rng::SeedableRng;
use casio_core::kernel::transcendental;
use casio_core::state::SetupState;
use casio_core::types::{
    AngleUnit, CasioErrorCode, DecimalMark, FractionResult, InputOutputFormat, NumberFormat,
    StatusIndicatorId,
};

fn assert_dec_rel_close(actual: Dec24, expected_str: &str, max_rel_err: f64) {
    let expected = Dec24::parse_str(expected_str).unwrap();
    if expected.is_zero() {
        assert!(
            actual.abs().to_f64() <= max_rel_err,
            "expected ~0, got {actual}"
        );
        return;
    }
    let rel = actual.sub(expected).unwrap().abs().div(expected.abs()).unwrap();
    assert!(
        rel.to_f64() <= max_rel_err,
        "actual={actual} (sci={}) vs expected={expected_str}, rel_err={}",
        actual.to_sci_string(20),
        rel.to_sci_string(6)
    );
}

#[test]
fn dec24_zero_binary_error_and_range_limits() {
    // Classic IEEE-754 trap: 0.1 + 0.2 == 0.3 exactly!
    let a = Dec24::parse_str("0.1").unwrap();
    let b = Dec24::parse_str("0.2").unwrap();
    let c = Dec24::parse_str("0.3").unwrap();
    assert_eq!(a.add(b).unwrap(), c);

    // No signed zero -0
    let neg_zero = Dec24::parse_str("-0.0").unwrap();
    assert_eq!(neg_zero, Dec24::ZERO);
    assert!(!neg_zero.is_negative());
    assert_eq!(Dec24::ZERO.neg(), Dec24::ZERO);

    // Casio range limits: underflow < 1e-99 -> 0; overflow >= 1e100 -> Math ERROR
    let tiny = Dec24::parse_str("1e-100").unwrap();
    assert_eq!(tiny.check_casio_range().unwrap(), Dec24::ZERO);

    let min_ok = Dec24::parse_str("1e-99").unwrap();
    assert_eq!(min_ok.check_casio_range().unwrap(), min_ok);

    let max_ok = Dec24::parse_str("9.999999999e99").unwrap();
    assert_eq!(max_ok.check_casio_range().unwrap(), max_ok);

    let overflow = Dec24::parse_str("1e100").unwrap();
    assert_eq!(
        overflow.check_casio_range().unwrap_err().code,
        CasioErrorCode::MathError
    );

    // Division by zero -> Math ERROR
    assert_eq!(
        Dec24::ONE.div(Dec24::ZERO).unwrap_err().code,
        CasioErrorCode::MathError
    );
}

#[test]
fn dec24_round_half_up_exact() {
    let x = Dec24::parse_str("2.345").unwrap();
    assert_eq!(
        x.round_decimal_places(2).unwrap(),
        Dec24::parse_str("2.35").unwrap()
    );
    let y = Dec24::parse_str("-2.345").unwrap();
    assert_eq!(
        y.round_decimal_places(2).unwrap(),
        Dec24::parse_str("-2.35").unwrap()
    );
    let z = Dec24::parse_str("9.999").unwrap();
    assert_eq!(
        z.round_decimal_places(2).unwrap(),
        Dec24::parse_str("10").unwrap()
    );
}

#[test]
fn transcendental_high_precision_differential_20_digits() {
    // Ground-truth 25-digit reference values (verified against 50-digit decimal math)
    assert_dec_rel_close(
        transcendental::sqrt(Dec24::TWO).unwrap(),
        "1.414213562373095048801689",
        1e-21,
    );
    assert_dec_rel_close(
        transcendental::cbrt(Dec24::from_i64(-27)).unwrap(),
        "-3",
        1e-22,
    );
    assert_dec_rel_close(
        transcendental::cbrt(Dec24::TWO).unwrap(),
        "1.259921049894873164767211",
        1e-21,
    );
    assert_dec_rel_close(
        transcendental::exp(Dec24::ONE).unwrap(),
        "2.718281828459045235360287",
        1e-21,
    );
    assert_dec_rel_close(
        transcendental::exp(Dec24::from_i64(10)).unwrap(),
        "22026.46579480671651695790",
        1e-20,
    );
    assert_dec_rel_close(
        transcendental::ln(Dec24::TWO).unwrap(),
        "0.693147180559945309417232",
        1e-21,
    );
    assert_dec_rel_close(
        transcendental::ln(Dec24::parse_str("12345.6789").unwrap()).unwrap(),
        "9.421061394191835297121968",
        1e-20,
    );
    assert_eq!(
        transcendental::log10(Dec24::from_i64(1000)).unwrap(),
        Dec24::from_i64(3)
    );
    assert_dec_rel_close(
        transcendental::log_base(Dec24::TWO, Dec24::from_i64(8)).unwrap(),
        "3",
        1e-21,
    );

    // Exact quadrant zeros & poles
    assert_eq!(
        transcendental::sin(Dec24::from_i64(180), AngleUnit::Degree).unwrap(),
        Dec24::ZERO
    );
    assert_eq!(
        transcendental::cos(Dec24::from_i64(90), AngleUnit::Degree).unwrap(),
        Dec24::ZERO
    );
    assert_eq!(
        transcendental::tan(Dec24::from_i64(90), AngleUnit::Degree)
            .unwrap_err()
            .code,
        CasioErrorCode::MathError
    );
    assert_eq!(
        transcendental::sin(Dec24::from_i64(200), AngleUnit::Gradian).unwrap(),
        Dec24::ZERO
    );
    assert_eq!(
        transcendental::cos(Dec24::from_i64(100), AngleUnit::Gradian).unwrap(),
        Dec24::ZERO
    );

    // Trig arbitrary angles (20+ digit precision)
    assert_dec_rel_close(
        transcendental::sin(Dec24::ONE, AngleUnit::Radian).unwrap(),
        "0.841470984807896506652502",
        1e-21,
    );
    assert_dec_rel_close(
        transcendental::cos(Dec24::ONE, AngleUnit::Radian).unwrap(),
        "0.540302305868139717400937",
        1e-21,
    );
    assert_dec_rel_close(
        transcendental::tan(Dec24::ONE, AngleUnit::Radian).unwrap(),
        "1.557407724654902230506975",
        1e-20,
    );

    // Inverse trig
    assert_dec_rel_close(
        transcendental::atan_rad(Dec24::parse_str("0.5").unwrap()).unwrap(),
        "0.463647609000806116214256",
        1e-20,
    );
    assert_dec_rel_close(
        transcendental::asin_rad(Dec24::parse_str("0.6").unwrap()).unwrap(),
        "0.643501108793284386802809",
        1e-20,
    );
    assert_dec_rel_close(
        transcendental::acos_rad(Dec24::parse_str("0.6").unwrap()).unwrap(),
        "0.927295218001612232428512",
        1e-20,
    );

    // Hyperbolic + inverse hyperbolic
    assert_dec_rel_close(
        transcendental::sinh(Dec24::ONE).unwrap(),
        "1.175201193643801456882382",
        1e-20,
    );
    assert_dec_rel_close(
        transcendental::cosh(Dec24::ONE).unwrap(),
        "1.543080634815243778477906",
        1e-20,
    );
    assert_dec_rel_close(
        transcendental::tanh(Dec24::ONE).unwrap(),
        "0.761594155955764888119458",
        1e-20,
    );
    assert_dec_rel_close(
        transcendental::asinh(Dec24::ONE).unwrap(),
        "0.881373587019543025232609",
        1e-20,
    );
    assert_dec_rel_close(
        transcendental::acosh(Dec24::TWO).unwrap(),
        "1.316957896924816708625046",
        1e-20,
    );
    assert_dec_rel_close(
        transcendental::atanh(Dec24::HALF).unwrap(),
        "0.549306144334054845697623",
        1e-20,
    );
    assert_eq!(
        transcendental::atanh(Dec24::ONE).unwrap_err().code,
        CasioErrorCode::MathError
    );
    assert_eq!(
        transcendental::acosh(Dec24::HALF).unwrap_err().code,
        CasioErrorCode::MathError
    );
}

#[test]
fn exact_trig_15_degree_table_and_inverse_exact() {
    let setup = SetupState::default(); // MathI/MathO, Degree

    let cases = [
        (0, "0", "1", Some("0")),
        (15, "(√6-√2)/4", "(√6+√2)/4", Some("2-√3")),
        (30, "1/2", "√3/2", Some("√3/3")),
        (45, "√2/2", "√2/2", Some("1")),
        (60, "√3/2", "1/2", Some("√3")),
        (75, "(√6+√2)/4", "(√6-√2)/4", Some("2+√3")),
        (90, "1", "0", None),
    ];
    for (deg, exp_sin, exp_cos, exp_tan) in cases {
        let angle = RealValue::from_int(deg);
        assert_eq!(
            format_real(&sin_val(&angle, AngleUnit::Degree).unwrap(), &setup).unwrap(),
            exp_sin,
            "sin({deg}°)"
        );
        assert_eq!(
            format_real(&cos_val(&angle, AngleUnit::Degree).unwrap(), &setup).unwrap(),
            exp_cos,
            "cos({deg}°)"
        );
        match exp_tan {
            Some(t) => assert_eq!(
                format_real(&tan_val(&angle, AngleUnit::Degree).unwrap(), &setup).unwrap(),
                t,
                "tan({deg}°)"
            ),
            None => assert_eq!(
                tan_val(&angle, AngleUnit::Degree).unwrap_err().code,
                CasioErrorCode::MathError
            ),
        }
    }

    // Radian exact π/6 -> sin = 1/2, asin(1/2) = π/6
    let pi_6 = RealValue::from_pi_multiple(ExactRational::new(1, 6).unwrap()).unwrap();
    let s = sin_val(&pi_6, AngleUnit::Radian).unwrap();
    assert_eq!(format_real(&s, &setup).unwrap(), "1/2");
    let inv = asin_val(&s, AngleUnit::Radian).unwrap();
    assert_eq!(format_real(&inv, &setup).unwrap(), "(1/6)π");

    let half_s2 = RealValue::from_surd(ExactSurd::from_terms(&[(1, 2)], 2).unwrap()).unwrap();
    assert_eq!(
        format_real(&acos_val(&half_s2, AngleUnit::Degree).unwrap(), &setup).unwrap(),
        "45"
    );
    assert_eq!(
        format_real(&atan_val(&RealValue::ONE, AngleUnit::Radian).unwrap(), &setup).unwrap(),
        "(1/4)π"
    );
}

#[test]
fn exact_surd_conjugate_division_and_recurring_decimals() {
    let setup = SetupState::default();
    // 1 / (√3 - √2) == √3 + √2
    let denom = RealValue::from_surd(ExactSurd::from_terms(&[(1, 3), (-1, 2)], 1).unwrap()).unwrap();
    let inv = RealValue::ONE.div(&denom).unwrap();
    assert_eq!(format_real(&inv, &setup).unwrap(), "√3+√2");

    // Recurring decimal parsing & detection: 0.(3) + 0.(45) = 1/3 + 5/11 = 26/33 = 0.(78)
    let r1 = ExactRational::from_recurring(false, "0", "", "3").unwrap();
    let r2 = ExactRational::from_recurring(false, "0", "", "45").unwrap();
    assert_eq!(r1, ExactRational::new(1, 3).unwrap());
    assert_eq!(r2, ExactRational::new(5, 11).unwrap());
    let sum = r1.add(r2).unwrap();
    assert_eq!(sum, ExactRational::new(26, 33).unwrap());
    let rv = RealValue::from_rational(sum).unwrap();
    let cycle = sd_toggle_cycle(&rv, &setup).unwrap();
    assert_eq!(cycle, vec!["26/33", "0.(78)", "0.7878787879"]);

    // 7/12 = 0.58(3)
    let r7_12 = ExactRational::new(7, 12).unwrap();
    assert_eq!(
        r7_12.detect_recurring().unwrap().format_standard('.'),
        "0.58(3)"
    );

    // 10-character fraction rule: 123456/78901 (6 + 1 + 5 = 12 > 10) downgrades to decimal
    let huge_frac = ExactRational::new(123_456, 78_901).unwrap();
    assert!(huge_frac.format_casio(FractionResult::Improper).is_none());
    let ok_frac = ExactRational::new(7, 3).unwrap();
    assert_eq!(ok_frac.format_casio(FractionResult::Improper).as_deref(), Some("7/3"));
    assert_eq!(ok_frac.format_casio(FractionResult::Mixed).as_deref(), Some("2 1/3"));
}

#[test]
fn power_root_negative_base_and_extended_arithmetic() {
    let setup = SetupState::default();
    // (-8)^(1/3) = -2, (-8)^(2/3) = 4, (-4)^(1/2) -> Math ERROR, 0^0 -> Math ERROR
    let neg8 = RealValue::from_int(-8);
    let one_third = RealValue::from_rational(ExactRational::new(1, 3).unwrap()).unwrap();
    let two_thirds = RealValue::from_rational(ExactRational::new(2, 3).unwrap()).unwrap();
    let half = RealValue::from_rational(ExactRational::new(1, 2).unwrap()).unwrap();

    assert_eq!(
        format_real(&pow_real(&neg8, &one_third).unwrap(), &setup).unwrap(),
        "-2"
    );
    assert_eq!(
        format_real(&pow_real(&neg8, &two_thirds).unwrap(), &setup).unwrap(),
        "4"
    );
    assert_eq!(
        pow_real(&RealValue::from_int(-4), &half).unwrap_err().code,
        CasioErrorCode::MathError
    );
    assert_eq!(
        pow_real(&RealValue::ZERO, &RealValue::ZERO).unwrap_err().code,
        CasioErrorCode::MathError
    );
    assert_eq!(
        format_real(
            &nth_root(&RealValue::from_int(3), &RealValue::from_int(-27)).unwrap(),
            &setup
        )
        .unwrap(),
        "-3"
    );

    // FACT(1014) = 2×3×13²
    let fac = prime_factorize(1014).unwrap();
    assert_eq!(fac, vec![(2, 1), (3, 1), (13, 2)]);
    assert_eq!(format_prime_factors(&fac, true), "2×3×13²");

    // ÷R, GCD, LCM, nPr, nCr, factorial, Int vs Intg
    let int = ExactRational::from_int;
    assert_eq!(div_rem(int(17), int(5)), Some((3, int(2))));
    assert_eq!(
        gcd_casio(Dec24::from_i64(48), Dec24::from_i64(18)).unwrap().dec,
        Dec24::from_i64(6)
    );
    assert_eq!(
        lcm_casio(Dec24::from_i64(12), Dec24::from_i64(18)).unwrap().dec,
        Dec24::from_i64(36)
    );
    assert_eq!(
        npr(Dec24::from_i64(10), Dec24::from_i64(3)).unwrap().dec,
        Dec24::from_i64(720)
    );
    assert_eq!(
        ncr(Dec24::from_i64(10), Dec24::from_i64(3)).unwrap().dec,
        Dec24::from_i64(120)
    );
    assert_eq!(factorial(Dec24::from_i64(5)).unwrap().dec, Dec24::from_i64(120));
    assert!(factorial(Dec24::from_i64(69)).is_ok());
    assert_eq!(
        factorial(Dec24::from_i64(70)).unwrap_err().code,
        CasioErrorCode::MathError
    );

    let neg37 = Dec24::parse_str("-3.7").unwrap();
    assert_eq!(int_trunc(neg37).dec, Dec24::from_i64(-3));
    assert_eq!(intg_floor(neg37).unwrap().dec, Dec24::from_i64(-4));

    // DMS, Pol/Rec, %, CONST, CONV
    let dms_dec = dms_to_dec(Dec24::from_i64(2), Dec24::from_i64(30), Dec24::ZERO).unwrap();
    assert_eq!(dms_dec.dec, Dec24::parse_str("2.5").unwrap());
    assert_eq!(dec_to_dms(dms_dec.dec).unwrap().format_casio(), "2°30'0\"");

    let (r, th) = pol(Dec24::from_i64(3), Dec24::from_i64(4), AngleUnit::Degree).unwrap();
    assert_eq!(r, Dec24::from_i64(5));
    assert_dec_rel_close(th, "53.13010235415597870314", 1e-18);
    let (rx, ry) = rec(r, th, AngleUnit::Degree).unwrap();
    assert_dec_rel_close(rx, "3", 1e-18);
    assert_dec_rel_close(ry, "4", 1e-18);
    assert_eq!(
        pol(Dec24::ZERO, Dec24::ZERO, AngleUnit::Degree)
            .unwrap_err()
            .code,
        CasioErrorCode::MathError
    );

    // 200 + 15% = 230; 50% = 0.5
    assert_eq!(
        percent_add_sub(&RealValue::from_int(200), &RealValue::from_int(15), false)
            .unwrap()
            .dec,
        Dec24::from_i64(230)
    );
    assert_eq!(
        percent_unary(&RealValue::from_int(50)).unwrap().dec,
        Dec24::HALF
    );

    // SSOT constants & conversions: 5 cm▸in == 250/127, -40 °C▸°F == -40
    assert_eq!(
        scientific_constant_dec("c0").unwrap(),
        Dec24::from_i64(299_792_458)
    );
    let five_cm = apply_metric_conversion(&RealValue::from_int(5), "cm>in").unwrap();
    assert_eq!(format_real(&five_cm, &setup).unwrap(), "250/127");
    let minus40 = apply_metric_conversion(&RealValue::from_int(-40), "C>F").unwrap();
    assert_eq!(format_real(&minus40, &setup).unwrap(), "-40");

    // Deterministic SeedableRng
    let mut rng1 = SeedableRng::new(12345);
    let mut rng2 = SeedableRng::new(12345);
    for _ in 0..20 {
        let a = rng1.ran_int(Dec24::ONE, Dec24::from_i64(6)).unwrap();
        let b = rng2.ran_int(Dec24::ONE, Dec24::from_i64(6)).unwrap();
        assert_eq!(a.dec, b.dec);
        assert!(a.dec >= Dec24::ONE && a.dec <= Dec24::from_i64(6));
        let h1 = rng1.ran_hash().unwrap();
        let h2 = rng2.ran_hash().unwrap();
        assert_eq!(h1.dec, h2.dec);
        assert!(h1.dec >= Dec24::ZERO && h1.dec < Dec24::ONE);
    }
    assert_eq!(
        rng1.ran_int(Dec24::from_i64(5), Dec24::from_i64(2))
            .unwrap_err()
            .code,
        CasioErrorCode::ArgumentError
    );
}

#[test]
fn formatter_fix_sci_norm_rnd_eng_decimal_mark_and_status_bar() {
    let mut setup = SetupState::default();
    let val = Dec24::parse_str("0.005").unwrap();
    assert_eq!(format_decimal(val, &setup).unwrap(), "5×10^-3"); // Norm 1

    setup.number_format = NumberFormat::Norm2;
    assert_eq!(format_decimal(val, &setup).unwrap(), "0.005"); // Norm 2

    setup.number_format = NumberFormat::Fix(3);
    let hundred_div_7 = Dec24::from_i64(100).div(Dec24::from_i64(7)).unwrap();
    assert_eq!(format_decimal(hundred_div_7, &setup).unwrap(), "14.286");
    assert_eq!(
        rnd_value(hundred_div_7, &setup).unwrap(),
        Dec24::parse_str("14.286").unwrap()
    );

    setup.number_format = NumberFormat::Sci(5);
    let one_div_7 = Dec24::ONE.div(Dec24::from_i64(7)).unwrap();
    assert_eq!(format_decimal(one_div_7, &setup).unwrap(), "1.4286×10^-1");

    // DecimalMark::Comma + DigitSeparator
    setup.number_format = NumberFormat::Norm1;
    setup.decimal_mark = DecimalMark::Comma;
    setup.digit_separator = true;
    let big = Dec24::parse_str("1234567.89").unwrap();
    assert_eq!(format_decimal(big, &setup).unwrap(), "1.234.567,89");

    // Engineer Symbol: 2500 -> 2.5𝐤, 0.0000047 -> 4.7𝛍 (bold on the LCD)
    setup.decimal_mark = DecimalMark::Dot;
    setup.digit_separator = false;
    setup.engineer_symbol = true;
    assert_eq!(
        format_decimal(Dec24::from_i64(2500), &setup).unwrap(),
        "2.5𝐤"
    );
    assert_eq!(
        format_decimal(Dec24::parse_str("0.0000047").unwrap(), &setup).unwrap(),
        "4.7𝛍"
    );

    // DecimalO disables exact √/fraction display
    setup.engineer_symbol = false;
    setup.input_output = InputOutputFormat::MathIDecimalO;
    let half = RealValue::from_rational(ExactRational::new(1, 2).unwrap()).unwrap();
    assert_eq!(format_real(&half, &setup).unwrap(), "0.5");

    // Status bar symbol rendering
    let bar = format_status_symbols(&[
        StatusIndicatorId::Shift,
        StatusIndicatorId::Deg,
        StatusIndicatorId::Math,
    ]);
    assert_eq!(bar, "S D √");
}
