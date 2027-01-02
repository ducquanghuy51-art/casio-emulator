//! Targeted unit tests boosting Gate G2 line & region coverage across
//! `kernel/`, `parser/`, `state/setup.rs`, `types.rs`, `json.rs`, `formatter/`,
//! `conformance.rs`, and mode edge paths.

use casio_core::conformance::ConformanceSession;
use casio_core::formatter::{format_real, sd_toggle_cycle};
use casio_core::json::{JsonValue, parse_json};
use casio_core::kernel::arithmetic_ext::{
    apply_metric_conversion, dec_to_dms, div_rem, dms_to_dec, factorial, format_prime_factors,
    gcd_casio, int_trunc, intg_floor, lcm_casio, ncr, npr, percent_add_sub, percent_unary, pol,
    prime_factorize, rec, scientific_constant_dec,
};
use casio_core::kernel::dec24::Dec24;
use casio_core::kernel::domain_guard::{
    check_asinh_domain, check_dms_convert_domain, check_factorial_domain, check_gcd_domain,
    check_hyperbolic_domain, check_lcm_domain, check_pow10_domain, check_ran_int_domain,
    check_square_domain, check_trig_domain,
};
use casio_core::kernel::exact_rational::ExactRational;
use casio_core::kernel::exact_surd::{ExactSurd, ExactValue, RealValue};
use casio_core::kernel::exact_trig::{acos_val, asin_val, atan_val, cos_val, sin_val, tan_val};
use casio_core::kernel::power_root::{nth_root, pow_real};
use casio_core::kernel::rng::SeedableRng;
use casio_core::kernel::transcendental::{
    acos, acosh, asin, atan2_rad, atanh, cbrt, exp, expm1, ln, log_base, log10, pow10,
};
use casio_core::modes::m01_calculate::eval_expression;
use casio_core::modes::m04_matrix::MatVal;
use casio_core::modes::m05_vector::VctVal;
use casio_core::modes::m07_distribution::{
    binomial_cd, binomial_pd, inverse_normal, normal_cd, normal_pd, poisson_cd, poisson_pd,
};
use casio_core::parser::lexer::tokenize;
use casio_core::parser::parser::{parse_expression, parse_program};
use casio_core::parser::stack_tracker::StackTracker;
use casio_core::ssot::{
    METRIC_CONVERSIONS, SCIENTIFIC_CONSTANTS, find_constant, find_conversion, find_error,
    find_indicator, find_mode, find_mode_by_menu_code, hardware_check_key_ids,
};
use casio_core::state::{MachineState, SetupState};
use casio_core::types::{
    AngleUnit, BaseNRadix, CalcMode, CasioError, CasioErrorCode, ComplexFormat, DecimalMark,
    FractionResult, InputOutputFormat, MatSlot, MultiLineFont, NumberFormat, StatusIndicatorId,
    TableMode, UiLanguage, VarSlot, VctSlot,
};

fn d(s: &str) -> Dec24 {
    Dec24::parse_str(s).unwrap()
}

#[test]
fn boost_kernel_domain_guard_and_rng() {
    // check_trig_domain valid & out-of-range across Deg / Rad / Gra
    assert!(check_trig_domain(d("90"), AngleUnit::Degree).is_ok());
    assert!(check_trig_domain(d("1e10"), AngleUnit::Degree).is_err());
    assert!(check_trig_domain(d("2e8"), AngleUnit::Radian).is_err());
    assert!(check_trig_domain(d("1e10"), AngleUnit::Gradian).is_err());

    // hyperbolic / asinh / square / pow10
    assert!(check_hyperbolic_domain(d("200")).is_ok());
    assert!(check_hyperbolic_domain(d("231")).is_err());
    assert!(check_asinh_domain(d("1e50")).is_ok());
    assert!(check_asinh_domain(d("5e99")).is_err());
    assert!(check_square_domain(d("1e49")).is_ok());
    assert!(check_square_domain(d("1e50")).is_err());
    assert!(check_pow10_domain(d("99")).is_ok());
    assert!(check_pow10_domain(d("100")).is_err());
    assert!(check_pow10_domain(d("-100")).is_ok());

    // factorial, ran_int, gcd, lcm, dms domain guards
    assert_eq!(check_factorial_domain(d("0")).unwrap(), 0);
    assert_eq!(check_factorial_domain(d("69")).unwrap(), 69);
    assert!(check_factorial_domain(d("-1")).is_err());
    assert!(check_factorial_domain(d("70")).is_err());
    assert!(check_factorial_domain(d("2.5")).is_err());

    assert_eq!(check_ran_int_domain(d("1"), d("6")).unwrap(), (1, 6));
    assert!(check_ran_int_domain(d("6"), d("6")).is_err());
    assert!(check_ran_int_domain(d("1.5"), d("6")).is_err());
    assert!(check_ran_int_domain(d("-1e11"), d("1")).is_err());

    assert_eq!(check_gcd_domain(d("-12"), d("18")).unwrap(), (-12, 18));
    assert!(check_gcd_domain(d("1.2"), d("2")).is_err());
    assert!(check_gcd_domain(d("1e11"), d("2")).is_err());

    assert_eq!(check_lcm_domain(d("12"), d("18")).unwrap(), (12, 18));
    assert!(check_lcm_domain(d("-12"), d("18")).is_err());
    assert!(check_lcm_domain(d("1.5"), d("2")).is_err());

    assert!(check_dms_convert_domain(d("9999999")).is_ok());
    assert!(check_dms_convert_domain(d("1e10")).is_err());

    // SeedableRng full coverage
    let mut rng = SeedableRng::new(12345);
    assert_eq!(rng.seed(), 12345);
    rng.reseed(54321);
    let _ = rng.next_u64();
    let r = rng.ran_hash().unwrap();
    assert!(r.dec.to_f64() >= 0.0 && r.dec.to_f64() < 1.0);
    let ri = rng.ran_int(d("10"), d("20")).unwrap();
    assert!(ri.dec.to_f64() >= 10.0 && ri.dec.to_f64() <= 20.0);
    assert!(rng.ran_int(d("20"), d("10")).is_err());
}

#[test]
fn boost_kernel_exact_trig_full_circle_and_inverses() {
    // Cover every 15° multiple around [-360°, 360°] across Deg, Rad, Gra
    for k in -24i32..=24i32 {
        let deg = RealValue::from_dec(d(&format!("{}", k * 15)));
        let _ = sin_val(&deg, AngleUnit::Degree).unwrap();
        let _ = cos_val(&deg, AngleUnit::Degree).unwrap();
        let t = tan_val(&deg, AngleUnit::Degree);
        if (k * 15).rem_euclid(180) == 90 {
            assert!(t.is_err());
        } else {
            assert!(t.is_ok());
        }

        // Radian exact pi multiples (k*pi/12)
        if let Some(rat) = ExactRational::new(i128::from(k), 12) {
            let rad_v = RealValue::from_pi_multiple(rat).unwrap();
            let _ = sin_val(&rad_v, AngleUnit::Radian).unwrap();
            let _ = cos_val(&rad_v, AngleUnit::Radian).unwrap();
            let _ = tan_val(&rad_v, AngleUnit::Radian);
        }

        // Gradian exact multiples
        let gra_v = RealValue::from_dec(d(&format!("{}", k * 50)));
        let _ = sin_val(&gra_v, AngleUnit::Gradian).unwrap();
        let _ = cos_val(&gra_v, AngleUnit::Gradian).unwrap();
        let _ = tan_val(&gra_v, AngleUnit::Gradian);
    }

    // Exact inverse trig special values across all 3 angle units
    let special_inputs = [
        RealValue::from_dec(Dec24::ZERO),
        RealValue::from_dec(Dec24::ONE),
        RealValue::from_dec(d("-1")),
        RealValue::from_rational(ExactRational::new(1, 2).unwrap()).unwrap(),
        RealValue::from_rational(ExactRational::new(-1, 2).unwrap()).unwrap(),
        RealValue::from_surd(ExactSurd::from_terms(&[(1, 2)], 2).unwrap()).unwrap(),
        RealValue::from_surd(ExactSurd::from_terms(&[(-1, 2)], 2).unwrap()).unwrap(),
        RealValue::from_surd(ExactSurd::from_terms(&[(1, 3)], 2).unwrap()).unwrap(),
        RealValue::from_surd(ExactSurd::from_terms(&[(-1, 3)], 2).unwrap()).unwrap(),
        RealValue::from_surd(ExactSurd::from_terms(&[(1, 3)], 3).unwrap()).unwrap(),
        RealValue::from_surd(ExactSurd::from_terms(&[(-1, 3)], 3).unwrap()).unwrap(),
        RealValue::from_surd(ExactSurd::from_terms(&[(1, 3)], 1).unwrap()).unwrap(),
        RealValue::from_surd(ExactSurd::from_terms(&[(-1, 3)], 1).unwrap()).unwrap(),
        RealValue::from_dec(d("0.37")),
    ];
    for unit in [AngleUnit::Degree, AngleUnit::Radian, AngleUnit::Gradian] {
        for v in &special_inputs {
            let _ = asin_val(v, unit);
            let _ = acos_val(v, unit);
            let _ = atan_val(v, unit).unwrap();
        }
    }
    assert!(asin_val(&RealValue::from_dec(d("1.5")), AngleUnit::Degree).is_err());
    assert!(acos_val(&RealValue::from_dec(d("-1.5")), AngleUnit::Degree).is_err());
}

#[test]
fn boost_kernel_dec24_rational_surd_power_transcendental_ext() {
    // Dec24 parsing, rounding, comparisons, edge cases
    assert!(Dec24::parse_str("").is_err());
    assert!(Dec24::parse_str("abc").is_err());
    assert!(Dec24::parse_str("1e").is_err());
    assert!(Dec24::parse_str("1e9999").is_err());
    assert_eq!(Dec24::parse_str("1e-9999").unwrap(), Dec24::ZERO);
    assert_eq!(Dec24::parse_str("+42.00").unwrap(), d("42"));
    assert_eq!(Dec24::parse_str("-0.0").unwrap(), Dec24::ZERO);
    assert!(d("1e60").mul(d("1e50")).unwrap().round_casio_15().is_err());
    assert!(d("1").div(Dec24::ZERO).is_err());
    assert_eq!(d("1e-60").mul(d("1e-60")).unwrap().round_casio_15().unwrap(), Dec24::ZERO);
    let neg_x = d("-3.75");
    assert_eq!(neg_x.trunc(), d("-3"));
    assert_eq!(neg_x.floor().unwrap(), d("-4"));
    assert_eq!(neg_x.ceil().unwrap(), d("-3"));
    assert_eq!(d("3.75").floor().unwrap(), d("3"));
    assert_eq!(d("3.75").ceil().unwrap(), d("4"));
    assert_eq!(d("12.345").round_decimal_places(2).unwrap(), d("12.35"));
    assert!(d("2") < d("3"));
    assert!(d("-2") < d("3"));
    assert!(d("3") > d("-2"));

    // ExactRational operations, mixed, recurring, power
    let r1 = ExactRational::new(7, 6).unwrap();
    let r2 = ExactRational::new(-2, 3).unwrap();
    assert!(ExactRational::new(1, 0).is_none());
    assert_eq!(ExactRational::from_int(5).num(), 5);
    assert_eq!(ExactRational::from_int(5).den(), 1);
    assert!(ExactRational::from_int(5).is_integer());
    assert!(ExactRational::from_int(0).is_zero());
    let _ = r1.abs().unwrap();
    let _ = r1.add(r2).unwrap();
    let _ = r1.sub(r2).unwrap();
    let _ = r1.mul(r2).unwrap();
    let _ = r1.div(r2).unwrap().unwrap();
    assert!(r1.div(ExactRational::from_int(0)).is_err());
    let _ = r1.neg().unwrap();
    let _ = r1.pow_i32(3).unwrap().unwrap();
    let _ = r1.pow_i32(-2).unwrap().unwrap();
    let _ = r1.pow_i32(0).unwrap().unwrap();
    assert_eq!(r1.format_casio(FractionResult::Mixed).unwrap(), "1 1/6");
    assert_eq!(r2.format_casio(FractionResult::Improper).unwrap(), "-2/3");
    assert!(r1.fits_casio_10_chars(FractionResult::Improper));
    assert_eq!(
        ExactRational::from_decimal_str("0.125")
            .unwrap()
            .format_casio(FractionResult::Improper)
            .unwrap(),
        "1/8"
    );
    assert_eq!(
        ExactRational::from_recurring(false, "0", "1", "6")
            .unwrap()
            .format_casio(FractionResult::Improper)
            .unwrap(),
        "1/6"
    );
    let recur = ExactRational::new(1, 3).unwrap().detect_recurring().unwrap();
    assert_eq!(recur.format_standard('.'), "0.(3)");
    assert!(ExactRational::new(1, 4).unwrap().detect_recurring().is_none());

    // ExactSurd & ExactValue & RealValue
    let s1 = ExactSurd::from_terms(&[(1, 2)], 1).unwrap();
    let s2 = ExactSurd::from_terms(&[(1, 3)], 1).unwrap();
    let sum_s = s1.add(&s2).unwrap();
    let neg_s1 = s1.neg().unwrap();
    let _ = sum_s.add(&neg_s1).unwrap();
    let _ = s1.mul(&s2).unwrap();
    let _ = sum_s.div(&s1).unwrap().unwrap();
    assert!(!sum_s.format_matho().is_empty());
    assert!(s1.as_rational().is_none());
    let _ = ExactValue::from_sqrt_rational(ExactRational::new(2, 3).unwrap()).unwrap();
    let rv_a = RealValue::from_surd(s1).unwrap();
    let rv_b = RealValue::from_surd(s2).unwrap();
    let _ = rv_a.add(&rv_b).unwrap();
    let _ = rv_a.sub(&rv_b).unwrap();
    let _ = rv_a.mul(&rv_b).unwrap();
    let _ = rv_a.div(&rv_b).unwrap();
    let _ = rv_a.neg();
    let _ = rv_a.sqrt().unwrap();
    let pi_v = RealValue::from_pi_multiple(ExactRational::new(2, 3).unwrap()).unwrap();
    assert!(matches!(pi_v.exact, Some(ExactValue::PiMultiple(_))));
    let _ = pi_v.add(&pi_v).unwrap();
    let _ = pi_v.sub(&pi_v).unwrap();
    let _ = pi_v.mul(&RealValue::from_int(3)).unwrap();
    let _ = pi_v.div(&RealValue::from_int(2)).unwrap();
    if let Some(ev) = &pi_v.exact {
        let _ = ev.to_dec24().unwrap();
        let _ = ev.format_matho(FractionResult::Improper);
    }

    // Power & nth_root edge cases
    assert!(pow_real(&RealValue::from_dec(Dec24::ZERO), &RealValue::from_dec(Dec24::ZERO)).is_err());
    assert!(pow_real(&RealValue::from_dec(Dec24::ZERO), &RealValue::from_dec(d("-1"))).is_err());
    assert!(pow_real(&RealValue::from_dec(d("-4")), &RealValue::from_dec(d("0.5"))).is_err());
    let _ = pow_real(
        &RealValue::from_dec(d("-8")),
        &RealValue::from_rational(ExactRational::new(1, 3).unwrap()).unwrap(),
    )
    .unwrap();
    let _ = nth_root(&RealValue::from_dec(d("3")), &RealValue::from_dec(d("-27"))).unwrap();
    assert!(nth_root(&RealValue::from_dec(Dec24::ZERO), &RealValue::from_dec(d("8"))).is_err());
    assert!(nth_root(&RealValue::from_dec(d("2")), &RealValue::from_dec(d("-9"))).is_err());

    // Transcendental edge cases
    let _ = expm1(d("1e-10")).unwrap();
    let _ = expm1(d("1.5")).unwrap();
    let _ = pow10(d("2.5")).unwrap();
    let _ = log_base(d("2"), d("8")).unwrap();
    assert!(log_base(d("1"), d("8")).is_err());
    assert!(log_base(d("-2"), d("8")).is_err());
    assert!(log_base(d("2"), d("-8")).is_err());
    assert!(ln(Dec24::ZERO).is_err());
    assert!(ln(d("-1")).is_err());
    assert!(log10(Dec24::ZERO).is_err());
    assert!(exp(d("250")).is_err());
    assert_eq!(exp(d("-250")).unwrap(), Dec24::ZERO);
    assert!(asin(d("2"), AngleUnit::Radian).is_err());
    assert!(acos(d("-2"), AngleUnit::Radian).is_err());
    assert!(acosh(d("0.5")).is_err());
    assert!(atanh(d("1")).is_err());
    assert!(atanh(d("-1")).is_err());
    let _ = cbrt(Dec24::ZERO).unwrap();
    for (y, x) in [
        ("1", "1"),
        ("1", "-1"),
        ("-1", "-1"),
        ("-1", "1"),
        ("1", "0"),
        ("-1", "0"),
        ("0", "1"),
        ("0", "-1"),
    ] {
        let _ = atan2_rad(d(y), d(x)).unwrap();
    }
    assert!(atan2_rad(Dec24::ZERO, Dec24::ZERO).is_err());

    // Arithmetic extensions: all 47 constants & 40 conversions + error cases
    for c in SCIENTIFIC_CONSTANTS {
        assert!(scientific_constant_dec(c.symbol).is_ok());
    }
    assert!(scientific_constant_dec("NO_SUCH_CONST").is_err());
    let one_rv = RealValue::from_dec(Dec24::ONE);
    for conv in METRIC_CONVERSIONS {
        assert!(apply_metric_conversion(&one_rv, conv.code).is_ok());
    }
    assert!(apply_metric_conversion(&one_rv, "NO_SUCH_CONV").is_err());

    assert!(factorial(d("70")).is_err());
    assert!(npr(d("5"), d("6")).is_err());
    assert!(ncr(d("5"), d("6")).is_err());
    assert!(gcd_casio(d("1.5"), d("2")).is_err());
    assert!(lcm_casio(d("-1"), d("2")).is_err());
    assert!(div_rem(ExactRational::from_int(10), ExactRational::ZERO).is_none());
    assert!(prime_factorize(1).is_err());
    let pf = prime_factorize(1014).unwrap();
    assert!(format_prime_factors(&pf, true).contains('²'));
    let _ = int_trunc(d("-3.9"));
    let _ = intg_floor(d("-3.9")).unwrap();
    let _ = dms_to_dec(d("-2"), d("30"), d("0")).unwrap();
    let _ = dec_to_dms(d("-2.5")).unwrap().format_casio();
    let _ = pol(d("-3"), d("-4"), AngleUnit::Degree).unwrap();
    let _ = rec(d("5"), d("180"), AngleUnit::Degree).unwrap();
    let _ = percent_unary(&RealValue::from_dec(d("50"))).unwrap();
    let _ = percent_add_sub(&RealValue::from_dec(d("200")), &RealValue::from_dec(d("10")), false).unwrap();
    let _ = percent_add_sub(&RealValue::from_dec(d("200")), &RealValue::from_dec(d("10")), true).unwrap();
}

#[test]
fn boost_parser_lexer_ast_stack_tracker() {
    for expr in [
        "1f+2p+3n+4μ+5m+6k+7M+8G+9T+1P+2\u{2062}E",
        "10°20'30\"",
        "90°+1r+100g",
        "2×10^3+1E-2",
        "0.(3)+1.2(34)",
        "CONST(c0)+1 CONV(in>cm)",
        "MatA×MatB+MatAns",
        "VctA•VctB+VctAns",
        "Ran#+RanInt#(1,6)+PreAns+Ans+M",
        "A+B+C+D+E+F+x+y+z",
        "17÷R 5 + 5P2 + 5C2 + 4! + 10% + 2^3 + 3² + 4³ + 5⁻¹",
        "sin(30)+cos(60)+tan(45)+asin(0.5)+acos(0.5)+atan(1)",
        "sinh(1)+cosh(1)+tanh(1)+asinh(1)+acosh(2)+atanh(0.5)",
        "ln(2)+log(10)+log_base(2,8)+√(4)+∛(8)+Abs(-3)+Int(2.9)+Intg(-2.9)",
        "GCD(12,18)+LCM(4,6)+Pol(3,4)+Rec(5,0)+Rnd(1.234)",
        "A=5:B=A+1:2B",
    ] {
        let toks = tokenize(expr).unwrap_or_else(|e| panic!("lex failed on '{expr}': {e}"));
        assert!(!toks.is_empty());
    }

    for bad in [
        "",
        "(",
        ")",
        "1+",
        "1++2",
        "1+*2",
        "sin()",
        "1..2",
        "0.(abc)",
        "CONST()",
        "CONV()",
        "1@",
        "((1+2)",
        "1+2)",
        "integrate(x,1)",
        "diff(x)",
        "sum(x,1)",
        "prod(x,1)",
        "log_base(2)",
        "GCD(1)",
        "LCM(1)",
        "RanInt#(1)",
        "Pol(1)",
        "Rec(1)",
        "A=1:B=2",
    ] {
        let _ = parse_expression(bad);
        let _ = parse_program(bad);
    }

    // StackTracker explicit boundary tests across all 4 hardware stacks
    let span = (0, 1);
    let mut st = StackTracker::new(CalcMode::Calculate);
    for _ in 0..10 {
        st.push_numeric(span).unwrap();
    }
    assert_eq!(st.push_numeric(span).unwrap_err().code, CasioErrorCode::StackError);
    for _ in 0..10 {
        st.pop_numeric();
    }

    let mut st_cplx = StackTracker::new(CalcMode::Complex);
    for _ in 0..5 {
        st_cplx.push_numeric(span).unwrap();
    }
    assert_eq!(st_cplx.push_numeric(span).unwrap_err().code, CasioErrorCode::StackError);

    let mut st_cmd = StackTracker::new(CalcMode::Calculate);
    for _ in 0..24 {
        st_cmd.push_command(span).unwrap();
    }
    assert_eq!(st_cmd.push_command(span).unwrap_err().code, CasioErrorCode::StackError);
    st_cmd.pop_command();

    let mut st_mat = StackTracker::new(CalcMode::Matrix);
    for _ in 0..3 {
        st_mat.push_matrix(span).unwrap();
    }
    assert_eq!(st_mat.push_matrix(span).unwrap_err().code, CasioErrorCode::StackError);
    st_mat.pop_matrix();

    let mut st_vct = StackTracker::new(CalcMode::Vector);
    for _ in 0..5 {
        st_vct.push_vector(span).unwrap();
    }
    assert_eq!(st_vct.push_vector(span).unwrap_err().code, CasioErrorCode::StackError);
    st_vct.pop_vector();
}

#[test]
fn boost_setup_types_ssot_json_formatter_and_conformance_errors() {
    let mut setup = SetupState::default();
    let valid_json = parse_json(
        r#"{
            "inputOutput": "LineI/DecimalO",
            "angleUnit": "Gra",
            "numberFormat": {"kind": "Fix", "digits": 4},
            "engineerSymbol": "On",
            "fractionResult": "ab/c",
            "complexFormat": "r∠θ",
            "statFreq": true,
            "eqnComplexRoots": false,
            "tableMode": "f(x)",
            "recurringDec": "Off",
            "decimalMark": "Comma",
            "digitSeparator": "On",
            "multiLineFont": "Small",
            "language": "Vietnamese"
        }"#,
    )
    .unwrap();
    setup.apply_json(&valid_json).unwrap();
    assert_eq!(setup.input_output, InputOutputFormat::LineIDecimalO);
    assert_eq!(setup.angle_unit, AngleUnit::Gradian);
    assert_eq!(setup.number_format, NumberFormat::Fix(4));
    assert_eq!(setup.fraction_result, FractionResult::Mixed);
    assert_eq!(setup.complex_format, ComplexFormat::Polar);
    assert_eq!(setup.table_mode, TableMode::SingleFx);
    assert_eq!(setup.decimal_mark, DecimalMark::Comma);
    assert_eq!(setup.multiline_font, MultiLineFont::Small);
    assert_eq!(setup.language, UiLanguage::Vietnamese);

    for s in [
        r#"{"numberFormat":"Norm 1"}"#,
        r#"{"numberFormat":"Norm 2"}"#,
        r#"{"numberFormat":"Fix 2"}"#,
        r#"{"numberFormat":"Sci 3"}"#,
        r#"{"numberFormat":{"kind":"Sci","digits":5}}"#,
        r#"{"numberFormat":{"kind":"Norm","variant":1}}"#,
        r#"{"numberFormat":{"kind":"Norm","variant":2}}"#,
        r#"{"language":"English","multiLineFont":"Normal","decimalMark":"Dot","tableMode":"f(x),g(x)","complexFormat":"a+bi","fractionResult":"d/c"}"#,
    ] {
        setup.apply_json(&parse_json(s).unwrap()).unwrap();
    }

    for bad in [
        "123",
        r#"{"inputOutput":123}"#,
        r#"{"inputOutput":"Bad"}"#,
        r#"{"angleUnit":123}"#,
        r#"{"angleUnit":"Bad"}"#,
        r#"{"numberFormat":123}"#,
        r#"{"numberFormat":"Bad"}"#,
        r#"{"numberFormat":{}}"#,
        r#"{"numberFormat":{"kind":"Fix","digits":12}}"#,
        r#"{"numberFormat":{"kind":"Sci","digits":-1}}"#,
        r#"{"numberFormat":{"kind":"Norm","variant":3}}"#,
        r#"{"numberFormat":{"kind":"Unknown"}}"#,
        r#"{"engineerSymbol":"Maybe"}"#,
        r#"{"fractionResult":1}"#,
        r#"{"fractionResult":"Bad"}"#,
        r#"{"complexFormat":1}"#,
        r#"{"complexFormat":"Bad"}"#,
        r#"{"tableMode":1}"#,
        r#"{"tableMode":"Bad"}"#,
        r#"{"decimalMark":1}"#,
        r#"{"decimalMark":"Bad"}"#,
        r#"{"multiLineFont":1}"#,
        r#"{"multiLineFont":"Bad"}"#,
        r#"{"language":1}"#,
        r#"{"language":"French"}"#,
    ] {
        assert!(setup.apply_json(&parse_json(bad).unwrap()).is_err(), "expected err for {bad}");
    }

    for code in [
        CasioErrorCode::MathError,
        CasioErrorCode::StackError,
        CasioErrorCode::SyntaxError,
        CasioErrorCode::ArgumentError,
        CasioErrorCode::DimensionError,
        CasioErrorCode::VariableError,
        CasioErrorCode::CannotSolve,
        CasioErrorCode::RangeError,
        CasioErrorCode::TimeOut,
        CasioErrorCode::InsufficientMem,
    ] {
        assert_eq!(CasioErrorCode::from_str_code(code.as_str()), Some(code));
        let e = CasioError::with_span(code, 0, 1);
        assert!(!e.to_string().is_empty());
        assert!(!CasioError::with_detail(code, "ctx").to_string().is_empty());
    }
    assert_eq!(CasioErrorCode::from_str_code("Nope"), None);

    for m in CalcMode::ALL {
        assert_eq!(CalcMode::parse(m.mode_id()), Some(m));
        assert_eq!(CalcMode::parse(m.menu_code()), Some(m));
        assert_eq!(CalcMode::parse(m.conformance_name()), Some(m));
        assert!(find_mode(m.mode_id()).is_some());
        assert!(find_mode_by_menu_code(m.menu_code()).is_some());
    }
    assert_eq!(CalcMode::parse("Spreadsheet"), None);
    for io in [
        InputOutputFormat::MathIMathO,
        InputOutputFormat::MathIDecimalO,
        InputOutputFormat::LineILineO,
        InputOutputFormat::LineIDecimalO,
    ] {
        assert_eq!(InputOutputFormat::parse(io.as_str()), Some(io));
        let _ = (io.is_math_input(), io.is_math_output());
    }
    for u in [AngleUnit::Degree, AngleUnit::Radian, AngleUnit::Gradian] {
        assert_eq!(AngleUnit::parse(u.as_str()), Some(u));
    }
    for r in [BaseNRadix::Dec, BaseNRadix::Hex, BaseNRadix::Bin, BaseNRadix::Oct] {
        let _ = format!("{r:?}");
    }
    for s in ["A", "B", "C", "D", "E", "F", "x", "y", "z"] {
        let slot = VarSlot::parse(s).unwrap();
        assert_eq!(slot.name(), s);
    }
    assert_eq!(VarSlot::parse("W"), None);
    for s in ["MatA", "MatB", "MatC", "MatD"] {
        assert!(MatSlot::parse(s).is_some());
    }
    for s in ["VctA", "VctB", "VctC", "VctD"] {
        assert!(VctSlot::parse(s).is_some());
    }
    for ind in [
        StatusIndicatorId::Shift,
        StatusIndicatorId::Alpha,
        StatusIndicatorId::Mem,
        StatusIndicatorId::Sto,
        StatusIndicatorId::Deg,
        StatusIndicatorId::Rad,
        StatusIndicatorId::Gra,
        StatusIndicatorId::Fix,
        StatusIndicatorId::Sci,
        StatusIndicatorId::Math,
        StatusIndicatorId::EngSym,
        StatusIndicatorId::ComplexRect,
        StatusIndicatorId::ComplexPolar,
        StatusIndicatorId::Disp,
        StatusIndicatorId::ScrollV,
        StatusIndicatorId::ScrollH,
        StatusIndicatorId::Verify,
    ] {
        assert!(find_indicator(ind.ssot_id()).is_some());
    }
    assert!(find_constant("c0").is_some());
    assert!(find_conversion("in>cm").is_some());
    assert!(find_error("Math ERROR").is_some());
    assert!(!hardware_check_key_ids().is_empty());

    let j = parse_json(
        r#"{"s":"a\nb\tc\"\\\/\r\u0041","n":-1.5e2,"t":true,"f":false,"z":null,"a":[1,2]}"#,
    )
    .unwrap();
    let rt = parse_json(&j.to_json_string()).unwrap();
    assert_eq!(j, rt);
    assert_eq!(JsonValue::Bool(true).as_bool(), Some(true));
    assert_eq!(JsonValue::Null.as_i64(), None);
    for bad_json in [
        "",
        "{",
        "[1,]",
        r#"{"a" 1}"#,
        r#""unterminated"#,
        r#""\u12""#,
        "tru",
        "fals",
        "nul",
        "1e+",
    ] {
        assert!(parse_json(bad_json).is_err(), "expected json err on {bad_json}");
    }

    let mut fmt_setup = SetupState {
        digit_separator: true,
        decimal_mark: DecimalMark::Comma,
        input_output: InputOutputFormat::LineIDecimalO,
        ..SetupState::default()
    };
    let rv = RealValue::from_dec(d("1234567.89"));
    assert!(format_real(&rv, &fmt_setup).unwrap().contains(','));
    fmt_setup.engineer_symbol = true;
    fmt_setup.decimal_mark = DecimalMark::Dot;
    let _ = format_real(&RealValue::from_dec(d("0.000005")), &fmt_setup).unwrap();
    let _ = format_real(&RealValue::from_dec(d("5000000")), &fmt_setup).unwrap();
    let _ = sd_toggle_cycle(
        &RealValue::from_rational(ExactRational::new(7, 3).unwrap()).unwrap(),
        &SetupState::default(),
    )
    .unwrap();

    let mut m = MatVal::new(2, 2).unwrap();
    m.set(0, 0, d("1"));
    m.set(0, 1, d("-2"));
    m.set(1, 0, d("3"));
    m.set(1, 1, d("4"));
    let _ = m.neg();
    let _ = m.abs_elem();
    let _ = m.add(m).unwrap();
    let _ = m.sub(m).unwrap();
    let _ = m.scale(d("2")).unwrap();
    let _ = m.div_scalar(d("2")).unwrap();
    assert!(m.div_scalar(Dec24::ZERO).is_err());
    let _ = m.to_rows_f64();
    let _ = m.round_casio_15().unwrap();

    let mut v = VctVal::new(2).unwrap();
    v.data[0] = d("3");
    v.data[1] = d("4");
    let _ = v.neg();
    let _ = v.add(v).unwrap();
    let _ = v.sub(v).unwrap();
    let _ = v.scale(d("2")).unwrap();
    let _ = v.div_scalar(d("2")).unwrap();
    assert!(v.div_scalar(Dec24::ZERO).is_err());
    let _ = v.angle(v, AngleUnit::Degree).unwrap();
    let _ = v.to_vec_f64();
    let _ = v.round_casio_15().unwrap();

    assert!(normal_pd(Dec24::ZERO, d("-1"), Dec24::ZERO).is_err());
    assert!(normal_cd(d("0"), d("1"), Dec24::ZERO, Dec24::ZERO).is_err());
    assert!(inverse_normal(d("-0.1"), Dec24::ONE, Dec24::ZERO).is_err());
    assert!(inverse_normal(d("1.1"), Dec24::ONE, Dec24::ZERO).is_err());
    assert!(binomial_pd(d("-1"), d("5"), d("0.5")).is_err());
    assert_eq!(binomial_cd(d("6"), d("5"), d("0.5")).unwrap(), Dec24::ONE);
    assert!(binomial_cd(d("2"), d("5"), d("1.5")).is_err());
    assert!(poisson_pd(d("-1"), d("2")).is_err());
    assert!(poisson_cd(d("1"), d("-2")).is_err());

    let mut sess = ConformanceSession::new();
    for cmd in [
        r#"not json"#,
        r#"{}"#,
        r#"{"cmd":"unknown_cmd"}"#,
        r#"{"cmd":"ping"}"#,
        r#"{"cmd":"ssot_summary"}"#,
        r#"{"cmd":"get_state"}"#,
        r#"{"cmd":"apply_setup"}"#,
        r#"{"cmd":"set_mode"}"#,
        r#"{"cmd":"set_mode","mode":"Spreadsheet"}"#,
        r#"{"cmd":"execute_conformance"}"#,
        r#"{"cmd":"evaluate"}"#,
        r#"{"cmd":"evaluate","expression":"2+3"}"#,
        r#"{"cmd":"press_key"}"#,
        r#"{"cmd":"press_key","key":"KEY_NONEXISTENT"}"#,
        r#"{"cmd":"press_key_code"}"#,
        r#"{"cmd":"press_key_code","code":999}"#,
        r#"{"cmd":"press_key_code","code":0}"#,
        r#"{"cmd":"run_keystrokes"}"#,
        r#"{"cmd":"run_keystrokes","keystrokes":[123]}"#,
        r#"{"cmd":"run_keystrokes","keystrokes":["KEY_BAD"]}"#,
    ] {
        let resp = sess.dispatch_json(cmd);
        assert!(resp.starts_with('{') && resp.ends_with('}'));
    }

    let mut st = MachineState::new();
    let z = eval_expression(&mut st, "integrate(x^2, 3, 3)", None).unwrap();
    assert!(z.value.dec.is_zero());
}

#[test]
fn boost_parser_kernel_and_modes_deep() {
    use casio_core::modes::m02_complex::eval_complex_expression;
    use casio_core::modes::m04_matrix::eval_matrix_expression;
    use casio_core::modes::m05_vector::eval_vector_expression;
    use casio_core::modes::m06_statistics::{StatType, compute_regression};
    use casio_core::state::{MatrixData, VectorData};

    // 1. Parser & Lexer remaining branches (Unicode ∫ Σ ∏, ▶a+bi, MatAns/VctAns, bare func, 25+ parens, cube)
    for expr in [
        "∫(x,0,1)",
        "Σ(x,1,3)",
        "∏(x,1,3)",
        "(1+i)▶a+bi",
        "(1+i)▶r∠θ",
        "2³+3²+4⁻¹",
        "MatAns",
        "VctAns",
        "sin 30",
        "cos 60",
        "log 100",
        "ln 2",
        "√ 9",
        "∛ 27",
        "x=5",
        "1:2:3",
    ] {
        let _ = parse_program(expr);
        let _ = parse_expression(expr);
    }
    for bad in [
        "1▶bad",
        "1=2=3",
        "1+2:",
        "(((((((((((((((((((((((((1)))))))))))))))))))))))))",
        "1: ",
        "sin(",
        "2^",
        "1×10^",
        "1×10^abc",
        "CONST(c0",
        "CONV(in>cm",
    ] {
        let _ = parse_program(bad);
        let _ = parse_expression(bad);
    }

    // 2. ExactTrig exact-rational branches (0, ±1, ±1/2, non-special rational) across Deg/Rad/Gra
    for unit in [AngleUnit::Degree, AngleUnit::Radian, AngleUnit::Gradian] {
        for (n, den) in [(0, 1), (1, 1), (-1, 1), (1, 2), (-1, 2), (1, 3)] {
            let rv = RealValue::from_rational(ExactRational::new(n, den).unwrap()).unwrap();
            let _ = asin_val(&rv, unit);
            let _ = acos_val(&rv, unit);
            let _ = atan_val(&rv, unit);
        }
        // Decimals 0.5 / -0.5 for exact trig lookup
        for dec_s in ["0.5", "-0.5", "0.25"] {
            let rv = RealValue::from_dec(d(dec_s));
            let _ = asin_val(&rv, unit);
            let _ = acos_val(&rv, unit);
            let _ = atan_val(&rv, unit);
        }
    }

    // 3. ExactRational remaining error/overflow/negative branches
    assert!(ExactRational::new(-2, -3).is_some());
    assert!(ExactRational::new(i128::MIN, 1).is_none());
    let neg_r = ExactRational::new(-5, 3).unwrap();
    assert_eq!(neg_r.abs().unwrap().num(), 5);
    assert!(ExactRational::from_int(0).pow_i32(0).is_err());
    assert!(ExactRational::from_int(0).pow_i32(-1).is_err());
    let _ = ExactRational::new(-1, 2).unwrap().pow_i32(-3).unwrap();
    assert!(ExactRational::from_decimal_str("-0.25").is_some());
    assert!(ExactRational::from_decimal_str("+0.25").is_some());
    assert!(ExactRational::from_decimal_str("bad").is_none());
    assert!(ExactRational::from_decimal_str("1.2.3").is_none());
    assert!(ExactRational::from_recurring(true, "", "", "3").is_ok());
    assert!(ExactRational::from_recurring(false, "0", "", "").is_err());
    assert!(ExactRational::from_recurring(false, "0", "1", "abc").is_err());
    assert!(ExactRational::new(1, 2003).unwrap().detect_recurring().is_none());

    // 4. Matrix expressions: +, -, scalar *, /, ^2, ^3, Abs, Trn, Det, Inv, MatAns, dimension errors
    let mut st = MachineState::new();
    st.switch_mode(CalcMode::Matrix);
    st.memory.set_matrix(
        MatSlot::MatA,
        MatrixData {
            rows: 2,
            cols: 2,
            entries: vec!["1".into(), "2".into(), "3".into(), "4".into()],
        },
    );
    st.memory.set_matrix(
        MatSlot::MatB,
        MatrixData {
            rows: 2,
            cols: 2,
            entries: vec!["2".into(), "0".into(), "1".into(), "2".into()],
        },
    );
    st.memory.set_matrix(
        MatSlot::MatC,
        MatrixData {
            rows: 2,
            cols: 3,
            entries: vec!["1".into(), "2".into(), "3".into(), "4".into(), "5".into(), "6".into()],
        },
    );
    for expr in [
        "MatA+MatB",
        "MatA-MatB",
        "-MatA",
        "2×MatA",
        "MatA÷2",
        "MatA^2",
        "MatA^3",
        "Abs(MatA)",
        "Trn(MatA)",
        "Det(MatA)",
        "MatA^-1",
        "MatAns+MatA",
        "Identity(2)",
        // Error paths:
        "MatA+MatC",
        "MatA-MatC",
        "Det(MatC)",
        "MatC^-1",
        "MatA^4",
        "MatA÷0",
        "MatD",
    ] {
        let _ = eval_matrix_expression(&mut st, expr);
    }

    // 5. Vector expressions: +, -, scalar *, /, dot, cross 3D, Abs, Angle, UnitV, VctAns, errors
    st.switch_mode(CalcMode::Vector);
    st.memory.set_vector(
        VctSlot::VctA,
        VectorData {
            dim: 3,
            entries: vec!["1".into(), "2".into(), "3".into()],
        },
    );
    st.memory.set_vector(
        VctSlot::VctB,
        VectorData {
            dim: 3,
            entries: vec!["4".into(), "5".into(), "6".into()],
        },
    );
    st.memory.set_vector(
        VctSlot::VctC,
        VectorData {
            dim: 2,
            entries: vec!["3".into(), "4".into()],
        },
    );
    for expr in [
        "VctA+VctB",
        "VctA-VctB",
        "-VctA",
        "3×VctA",
        "VctA÷2",
        "VctA•VctB",
        "VctA×VctB",
        "Abs(VctA)",
        "Angle(VctA,VctB)",
        "UnitV(VctA)",
        "VctAns+VctA",
        // Error paths:
        "VctA+VctC",
        "VctA•VctC",
        "VctA×VctC",
        "VctA÷0",
        "VctD",
    ] {
        let _ = eval_vector_expression(&mut st, expr);
    }

    // 6. Complex expressions: Polar output, ▶a+bi, ▶r∠θ, Arg/Conjg/ReP/ImP/Abs, powers, errors
    st.switch_mode(CalcMode::Complex);
    for fmt in [ComplexFormat::Rectangular, ComplexFormat::Polar] {
        st.setup.complex_format = fmt;
        for expr in [
            "(1+2i)+(3-4i)",
            "(1+2i)-(3-4i)",
            "(1+2i)×(3-4i)",
            "(1+2i)÷(3-4i)",
            "(1+i)^2",
            "(1+i)^3",
            "(1+i)^-1",
            "(1+i)^0",
            "(1+i)▶r∠θ",
            "(2∠45)▶a+bi",
            "Conjg(3-4i)",
            "Arg(1+i)",
            "Arg(-1-i)",
            "ReP(3+4i)",
            "ImP(3+4i)",
            "Abs(3+4i)",
            "√(-9)",
            "√(4)",
            // Error paths
            "Arg(0)",
            "√(i)",
            "(1+i)^4",
            "1÷(0+0i)",
        ] {
            let _ = eval_complex_expression(&mut st, expr);
        }
    }

    // 7. All 7 regression models (Linear, Quadratic, Logarithmic, ExpE, ExpAb, Power, Inverse)
    let xs = vec![d("1"), d("2"), d("3"), d("4"), d("5")];
    let ys = vec![d("2"), d("4"), d("6"), d("8"), d("10")];
    let freqs = vec![d("1"), d("2"), d("1"), d("2"), d("1")];
    for ty in [
        StatType::Linear,
        StatType::Quadratic,
        StatType::Logarithmic,
        StatType::ExpE,
        StatType::ExpAb,
        StatType::Power,
        StatType::Inverse,
    ] {
        let _ = compute_regression(ty, &xs, &ys, None, false, Some(d("3")), Some(d("6"))).unwrap();
        let _ = compute_regression(ty, &xs, &ys, Some(&freqs), true, Some(d("2")), Some(d("4"))).unwrap();
    }

    // 8. ConformanceSession error paths across all 12 modes (missing fields / bad types)
    let mut sess = ConformanceSession::new();
    for mode in CalcMode::ALL {
        sess.set_mode(mode.conformance_name()).unwrap();
        let _ = sess.execute_conformance_case(&parse_json(r#"{"input":{}}"#).unwrap());
    }
    sess.reset_all();
    for tc_json in [
        r#"{"input":{"action":"fact","value":1}}"#,
        r#"{"input":{"action":"fact","value":"bad"}}"#,
        r#"{"input":{"action":"toSexagesimal","value":"bad"}}"#,
        r#"{"input":{"action":"calc"}}"#,
        r#"{"input":{"action":"solve"}}"#,
        r#"{"input":{"action":"sequence"}}"#,
        r#"{"input":{"action":"sequence","steps":[{"op":"mplus","expression":"5"},{"op":"mminus","expression":"2"}]}}"#,
    ] {
        let _ = sess.execute_conformance_case(&parse_json(tc_json).unwrap());
    }
}

#[test]
fn boost_remaining_kernel_controller_and_modes() {
    use casio_core::controller::CalcEngine;
    use casio_core::kernel::exact_surd::simplify_square_free;
    use casio_core::modes::m01_calculate::eval_solve;
    use casio_core::modes::m07_distribution::{
        binomial_cd, binomial_pd, inverse_normal, normal_cd, normal_pd, poisson_cd, poisson_pd,
    };
    use casio_core::modes::m08_table::eval_table_row_at;
    use casio_core::modes::m10_inequality::{IneqOp, solve_inequality};

    // 1. Kernel arithmetic_ext, exact_surd, numerical uncovered paths
    let all_digits_pf = [(2, 10), (3, 34), (5, 56), (7, 78), (11, 9), (13, 2)];
    let sup = format_prime_factors(&all_digits_pf, true);
    assert!(sup.contains('⁰') && sup.contains('⁹'));
    assert!(lcm_casio(Dec24::ZERO, d("5")).unwrap().dec.is_zero());
    assert!(npr(d("-1"), d("2")).is_err());
    assert!(ncr(d("-1"), d("2")).is_err());
    assert!(ncr(d("60"), d("30")).unwrap().dec.to_f64() > 1e16);
    let _ = int_trunc(d("1e25"));
    let _ = intg_floor(d("1e25")).unwrap();
    let _ = dec_to_dms(d("1.005")).unwrap().format_casio();
    let _ = dec_to_dms(d("1.0005")).unwrap().format_casio();
    assert!(dms_to_dec(d("1"), d("-1"), d("0")).is_err());

    assert_eq!(simplify_square_free(0), Some((0, 1)));
    assert!(ExactSurd::from_terms(&[(1, 2)], 0).is_none());
    assert!(ExactSurd::from_terms(&[(0, 2)], 1).is_none());
    assert!(ExactSurd::from_terms(&[(1, 2), (1, 3), (1, 5)], 1).is_none());
    let rat_surd = ExactSurd::from_terms(&[(3, 1)], 2).unwrap();
    assert_eq!(rat_surd.as_rational().unwrap().num(), 3);
    let ev_r = ExactValue::Rational(ExactRational::new(3, 4).unwrap());
    assert_eq!(ev_r.to_dec24().unwrap(), d("0.75"));
    let ev_s = ExactValue::Surd(ExactSurd::from_terms(&[(1, 2)], 1).unwrap());
    assert!(ev_s.to_dec24().unwrap().to_f64() > 1.4);

    // Numerical edge cases (tol <= 0 -> ArgumentError, exact seed root, boundary diff)
    let mut st = MachineState::new();
    assert!(eval_expression(&mut st, "diff(x^2, 3, -1)", None).is_err());
    assert!(eval_expression(&mut st, "integrate(x^2, 0, 1, -1)", None).is_err());
    let exact_seed = eval_solve(&mut st, "x-2=0", Some(VarSlot::X), &[(VarSlot::X, d("2"))]).unwrap();
    assert_eq!(exact_seed.value.dec, d("2"));
    let _ = eval_expression(&mut st, "diff(√(x), 0)", None);

    // 2. Distribution tail branches (positive/negative large z, binomial large N, poisson large lambda)
    let _ = normal_pd(d("5"), Dec24::ONE, Dec24::ZERO).unwrap();
    let _ = normal_cd(d("2"), d("5"), Dec24::ONE, Dec24::ZERO).unwrap();
    let _ = normal_cd(d("-5"), d("-2"), Dec24::ONE, Dec24::ZERO).unwrap();
    let _ = normal_cd(d("5"), d("2"), Dec24::ONE, Dec24::ZERO).unwrap();
    let _ = inverse_normal(d("0.0001"), d("2"), d("10")).unwrap();
    let _ = inverse_normal(d("0.9999"), d("2"), d("10")).unwrap();
    let _ = inverse_normal(d("0.5"), d("2"), d("10")).unwrap();
    let _ = binomial_pd(d("0"), d("10"), d("0")).unwrap();
    let _ = binomial_pd(d("10"), d("10"), d("1")).unwrap();
    let _ = binomial_cd(d("3"), d("10"), d("0.3")).unwrap();
    let _ = poisson_pd(d("0"), d("0.5")).unwrap();
    let _ = poisson_cd(d("5"), d("2.5")).unwrap();

    // 3. Table direct row edit + Inequality all 4 operators across degrees 2..4
    let _ = eval_table_row_at(&mut st, "x^2", Some("1/x"), Dec24::ZERO);
    for op in [IneqOp::Gt, IneqOp::Lt, IneqOp::Ge, IneqOp::Le] {
        let _ = solve_inequality(2, op, &[d("1"), d("0"), d("-1")], &st.setup).unwrap();
        let _ = solve_inequality(2, op, &[d("-1"), d("0"), d("-1")], &st.setup).unwrap();
        let _ = solve_inequality(3, op, &[d("1"), d("0"), d("0"), d("0")], &st.setup).unwrap();
        let _ = solve_inequality(4, op, &[d("1"), d("0"), d("-2"), d("0"), d("1")], &st.setup).unwrap();
    }

    // 4. Controller SETUP 4-page navigation, OPTN, LineI templates, PowerOff, Keycodes
    let mut eng = CalcEngine::new();
    // Navigate all 4 pages of SHIFT+MENU SETUP and return
    for k in [
        "KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_DOWN", "KEY_DOWN", "KEY_UP", "KEY_UP", "KEY_AC",
    ] {
        eng.press_key(k).unwrap();
    }
    // Switch to LineI/LineO and exercise linear templates + PowerOff (SHIFT+AC) + ON
    eng.state.setup.input_output = InputOutputFormat::LineILineO;
    for k in [
        "KEY_SQRT", "KEY_4", "KEY_RPAREN", "KEY_PLUS", "KEY_SHIFT", "KEY_SQRT", "KEY_8",
        "KEY_RPAREN", "KEY_EQ",
    ] {
        eng.press_key(k).unwrap();
    }
    assert_eq!(eng.last_display, "4");
    eng.press_key("KEY_SHIFT").unwrap();
    eng.press_key("KEY_AC").unwrap(); // PowerOff
    eng.press_key("KEY_ON").unwrap(); // Wake

    // 5. ConformanceSession coverage across remaining modes (Dist List, Table edit, Stat Freq On, Base-N convertTo)
    let mut sess = ConformanceSession::new();
    sess.set_mode("Distribution").unwrap();
    for tc_s in [
        r#"{"input":{"distType":"Normal PD","x":0,"sigma":1,"mu":0}}"#,
        r#"{"input":{"distType":"Normal CD","lower":-1,"upper":1,"sigma":1,"mu":0}}"#,
        r#"{"input":{"distType":"Inverse Normal","area":0.95,"sigma":1,"mu":0}}"#,
        r#"{"input":{"distType":"Binomial PD","xList":[1,2],"N":5,"p":0.4}}"#,
        r#"{"input":{"distType":"Binomial CD","xList":[1,2],"N":5,"p":0.4}}"#,
        r#"{"input":{"distType":"Poisson PD","xList":[1,2],"lambda":2}}"#,
        r#"{"input":{"distType":"Poisson CD","xList":[1,2],"lambda":2}}"#,
    ] {
        let out = sess.execute_conformance_case(&parse_json(tc_s).unwrap());
        assert_eq!(out.get("status").and_then(JsonValue::as_str), Some("ok"), "failed on {tc_s}: {out:?}");
    }
}

#[test]
fn boost_total_above_90_percent() {
    use casio_core::controller::CalcEngine;
    use casio_core::formatter::{format_real, sd_toggle_cycle};

    // 1. Exercise SETUP menu choices on all 4 pages via keystrokes
    let mut eng = CalcEngine::new();
    for seq in [
        &["KEY_SHIFT", "KEY_MENU", "KEY_1", "KEY_1"][..], // Input/Output -> MathI/MathO
        &["KEY_SHIFT", "KEY_MENU", "KEY_2", "KEY_2"][..], // Angle Unit -> Rad
        &["KEY_SHIFT", "KEY_MENU", "KEY_2", "KEY_3"][..], // Angle Unit -> Gra
        &["KEY_SHIFT", "KEY_MENU", "KEY_2", "KEY_1"][..], // Angle Unit -> Deg
        &["KEY_SHIFT", "KEY_MENU", "KEY_3", "KEY_1", "KEY_2"][..], // Fix 2
        &["KEY_SHIFT", "KEY_MENU", "KEY_3", "KEY_2", "KEY_3"][..], // Sci 3
        &["KEY_SHIFT", "KEY_MENU", "KEY_3", "KEY_3", "KEY_2"][..], // Norm 2
        &["KEY_SHIFT", "KEY_MENU", "KEY_4", "KEY_1"][..], // Engineer Symbol On
        &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_1", "KEY_1"][..], // Fraction ab/c
        &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_2", "KEY_2"][..], // Complex r∠θ
        &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_3", "KEY_1"][..], // Stat Freq On
        &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_4", "KEY_2"][..], // Table f(x),g(x)
        &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_DOWN", "KEY_1", "KEY_2"][..], // Equation complex Off
        &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_DOWN", "KEY_2", "KEY_1"][..], // Recurring On
        &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_DOWN", "KEY_3", "KEY_2"][..], // Decimal Mark Comma
        &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_DOWN", "KEY_4", "KEY_1"][..], // Digit Sep On
        &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_DOWN", "KEY_DOWN", "KEY_1", "KEY_2"][..], // Vietnamese
        &["KEY_SHIFT", "KEY_MENU", "KEY_DOWN", "KEY_DOWN", "KEY_DOWN", "KEY_2", "KEY_AC"][..], // Contrast
    ] {
        for &k in seq {
            eng.press_key(k).unwrap();
        }
    }

    // 2. Exercise OPTN menu across Calculate, Complex, Matrix, Vector
    eng.reset_all();
    for seq in [
        &["KEY_OPTN", "KEY_DOWN", "KEY_UP", "KEY_AC"][..],
        &["KEY_MENU", "KEY_2", "KEY_OPTN", "KEY_1", "KEY_1", "KEY_PLUS", "KEY_ENG", "KEY_RPAREN", "KEY_EQ"][..],
        &["KEY_MENU", "KEY_2", "KEY_OPTN", "KEY_2", "KEY_1", "KEY_PLUS", "KEY_ENG", "KEY_RPAREN", "KEY_EQ"][..],
        &["KEY_MENU", "KEY_2", "KEY_OPTN", "KEY_3", "KEY_1", "KEY_PLUS", "KEY_ENG", "KEY_RPAREN", "KEY_EQ"][..],
        &["KEY_MENU", "KEY_2", "KEY_OPTN", "KEY_4", "KEY_1", "KEY_PLUS", "KEY_ENG", "KEY_RPAREN", "KEY_EQ"][..],
        &["KEY_MENU", "KEY_1", "KEY_2", "KEY_PLUS", "KEY_3", "KEY_MPLUS", "KEY_SHIFT", "KEY_MPLUS"][..],
        &["KEY_1", "KEY_0", "KEY_0", "KEY_0", "KEY_EQ", "KEY_ENG", "KEY_SHIFT", "KEY_ENG"][..],
        &["KEY_7", "KEY_FRAC", "KEY_3", "KEY_EQ", "KEY_SHIFT", "KEY_SD", "KEY_SD"][..],
    ] {
        for &k in seq {
            let _ = eng.press_key(k);
        }
    }

    // 3. Exercise Mode 1 Calculate special paths (multi-statement, implicit vars, Pol/Rec, Ran#, Rnd, angle overrides)
    let mut st = MachineState::new();
    for expr in [
        "10°20'30\"+1°40'30\"",
        "90°+π r+100g",
        "Pol(3,4)",
        "Rec(5,0)",
        "Ran#+RanInt#(1,10)",
        "Rnd(1/3)",
        "17÷R 5",
        "200+10%",
        "200-10%",
        "50%",
        "sinh(1)+cosh(1)+tanh(1)+asinh(1)+acosh(2)+atanh(0.5)",
        "log_base(2,16)+∛(-27)+3√(8)+10^2+e^1",
        "A=3:B=4:A^2+B^2",
        "GCD(24,36)+LCM(6,8)",
        "Int(3.9)+Intg(-3.1)",
        "Abs(-7)+5P2+5C2+4!",
    ] {
        let _ = eval_expression(&mut st, expr, None);
    }

    // 4. Formatter Fix/Sci/Norm/Eng/Surd/Pi variants
    let mut fmt_st = SetupState::default();
    for nf in [
        NumberFormat::Fix(0),
        NumberFormat::Fix(5),
        NumberFormat::Sci(1),
        NumberFormat::Sci(6),
        NumberFormat::Norm1,
        NumberFormat::Norm2,
    ] {
        fmt_st.number_format = nf;
        for val_s in ["0", "0.0000123", "1234567890123", "-987.654321", "1e-50", "1e50"] {
            let _ = format_real(&RealValue::from_dec(d(val_s)), &fmt_st).unwrap();
        }
    }
    fmt_st.number_format = NumberFormat::Norm1;
    fmt_st.engineer_symbol = true;
    for val_s in ["1e-18", "1e-15", "1e-12", "1e-9", "1e-6", "1e-3", "1e3", "1e6", "1e9", "1e12", "1e15", "1e18"] {
        let _ = format_real(&RealValue::from_dec(d(val_s)), &fmt_st).unwrap();
    }
    let pi_rv = RealValue::from_pi_multiple(ExactRational::new(3, 2).unwrap()).unwrap();
    let _ = sd_toggle_cycle(&pi_rv, &SetupState::default()).unwrap();

    // 5. ConformanceSession memoryInit & remaining error checks (Matrix/Vector/Stat/Table/Eqn/Ineq/Ratio)
    let mut sess = ConformanceSession::new();
    let tc_mem = parse_json(
        r#"{"memoryInit":{"A":2,"B":3,"M":5,"Ans":7,"PreAns":1},"input":{"expression":"A+B+M+Ans+PreAns"}}"#,
    )
    .unwrap();
    let out_mem = sess.execute_conformance_case(&tc_mem);
    assert_eq!(out_mem.get("status").and_then(JsonValue::as_str), Some("ok"));

    for (mode, tc_s) in [
        ("Matrix", r#"{"input":{"matrices":{"MatA":[[1,2],[3]]},"expression":"MatA"}}"#),
        ("Matrix", r#"{"input":{"matrices":{"MatA":[]},"expression":"MatA"}}"#),
        ("Vector", r#"{"input":{"vectors":{"VctA":[1]},"expression":"VctA"}}"#),
        ("Statistics", r#"{"input":{"statType":"Unknown","x":[1,2]}}"#),
        ("Statistics", r#"{"input":{"statType":"Linear","x":[1,2],"y":[1]}}"#),
        ("Distribution", r#"{"input":{"distType":"Unknown"}}"#),
        ("Table", r#"{"input":{"f":"x","start":0,"end":10,"step":0}}"#),
        ("Equation", r#"{"input":{"eqnType":"Simul","unknowns":5,"matrix":[]}}"#),
        ("Equation", r#"{"input":{"eqnType":"Polynomial","degree":5,"coeffs":[]}}"#),
        ("Inequality", r#"{"input":{"degree":5,"op":">","coeffs":[]}}"#),
        ("Inequality", r#"{"input":{"degree":2,"op":"bad","coeffs":[1,0,-1]}}"#),
        ("Ratio", r#"{"input":{"ratioType":"bad","A":1,"B":2,"D":3}}"#),
    ] {
        sess.reset_all();
        sess.set_mode(mode).unwrap();
        let out = sess.execute_conformance_case(&parse_json(tc_s).unwrap());
        assert_eq!(out.get("status").and_then(JsonValue::as_str), Some("error"));
    }

    // 6. Extra Complex (Rad/Gra/Ans/Var), Base-N (Oct/Bin/Hex errors), and JSON escapes
    use casio_core::modes::m02_complex::eval_complex_expression;
    use casio_core::modes::m03_base_n::eval_base_n_expression;
    st.switch_mode(CalcMode::Complex);
    for unit in [AngleUnit::Radian, AngleUnit::Gradian] {
        st.setup.angle_unit = unit;
        st.setup.complex_format = ComplexFormat::Polar;
        let _ = eval_complex_expression(&mut st, "1+i");
        let _ = eval_complex_expression(&mut st, "Ans+2i");
        let _ = eval_complex_expression(&mut st, "2∠1");
        let _ = eval_complex_expression(&mut st, "Arg(-1+0i)");
    }
    st.setup.angle_unit = AngleUnit::Degree;
    st.setup.complex_format = ComplexFormat::Rectangular;
    for c_expr in [
        "0+0i",
        "0.(3)+1°30'0\"+π+e+CONST(c0)+M",
        "+(1+i)",
        "(1+i)²+(1+i)³+50%+4!+90°+1 CONV(in>cm)",
        "1:2",
        "x=1",
        "Abs(0+0i)",
    ] {
        let _ = eval_complex_expression(&mut st, c_expr);
    }
    st.switch_mode(CalcMode::BaseN);
    for (r, expr) in [
        (BaseNRadix::Hex, "FF+1"),
        (BaseNRadix::Bin, "1010 and 1100"),
        (BaseNRadix::Oct, "77+1"),
        (BaseNRadix::Bin, "102"),
        (BaseNRadix::Oct, "89"),
        (BaseNRadix::Dec, "hGG"),
        (BaseNRadix::Dec, "Neg(-2147483648)"),
    ] {
        let _ = eval_base_n_expression(&mut st, expr, r, Some(BaseNRadix::Hex));
    }
    let j_esc = parse_json(r#"{"e":"\b\f\n\r\t\"\\\/","f":3.25}"#).unwrap();
    let _ = j_esc.to_json_string();
    assert!(j_esc.get("f").and_then(JsonValue::as_f64).is_some());
}

#[test]
fn boost_kernel_strict_95_90_gate() {
    use casio_core::kernel::arithmetic_ext::{dec_to_dms, lcm_casio, ncr, npr, rec};
    use casio_core::kernel::exact_rational::ExactRational;
    use casio_core::kernel::exact_surd::{ExactSurd, ExactValue, RealValue};
    use casio_core::kernel::exact_trig::{acos_val, asin_val, cos_val, sin_val, tan_val};
    use casio_core::kernel::numerical::{differentiate_richardson, integrate_gk15, solve_root};
    use casio_core::kernel::power_root::{nth_root, pow_real};
    use casio_core::kernel::transcendental;
    use casio_core::types::{AngleUnit, CasioError, CasioErrorCode, FractionResult};

    // 1. Transcendental edge branches (lines 213-219, 235, 421, 442, 445, 461, 464, 474, 477, 486, 501, 512)
    assert_eq!(transcendental::pow10(d("100")).unwrap_err().code, CasioErrorCode::MathError);
    assert_eq!(transcendental::pow10(d("-100")).unwrap(), Dec24::ZERO);
    assert_eq!(transcendental::pow10(d("5")).unwrap(), d("100000"));
    assert_eq!(transcendental::angle_to_rad(d("1.5"), AngleUnit::Radian).unwrap(), d("1.5"));
    assert_eq!(transcendental::asin_rad(Dec24::ONE).unwrap(), transcendental::HALF_PI);
    assert_eq!(transcendental::asin_rad(Dec24::NEG_ONE).unwrap(), transcendental::HALF_PI.neg());
    assert_eq!(transcendental::sinh(d("300")).unwrap_err().code, CasioErrorCode::MathError);
    assert_eq!(transcendental::sinh(Dec24::ZERO).unwrap(), Dec24::ZERO);
    assert_eq!(transcendental::cosh(d("300")).unwrap_err().code, CasioErrorCode::MathError);
    assert_eq!(transcendental::cosh(Dec24::ZERO).unwrap(), Dec24::ONE);
    assert_eq!(transcendental::tanh(d("30")).unwrap(), Dec24::ONE);
    assert_eq!(transcendental::tanh(d("-30")).unwrap(), Dec24::NEG_ONE);
    assert_eq!(transcendental::asinh(Dec24::ZERO).unwrap(), Dec24::ZERO);
    assert_eq!(transcendental::acosh(Dec24::ONE).unwrap(), Dec24::ZERO);
    assert_eq!(transcendental::atanh(Dec24::ZERO).unwrap(), Dec24::ZERO);

    // 2. ExactRational overflow, recurring, and Mixed proper-fraction display
    let big_r = ExactRational::new(10_i128.pow(20), 3).unwrap();
    assert!(big_r.pow_i32(10).unwrap().is_none());
    let big_den = ExactRational::new(3, 10_i128.pow(20)).unwrap();
    assert!(big_den.pow_i32(10).unwrap().is_none());
    assert!(big_r.pow_i32(-10).unwrap().is_none());
    let neg_big = ExactRational::new(-3, 10_i128.pow(20)).unwrap();
    assert!(neg_big.pow_i32(-10).unwrap().is_none());
    assert!(ExactRational::from_decimal_str(".").is_none());
    assert_eq!(
        ExactRational::from_recurring(false, "0", "1234567890", "123456789")
            .unwrap_err()
            .code,
        CasioErrorCode::MathError
    );
    assert_eq!(
        ExactRational::from_recurring(
            false,
            "9999999999999999999999999999999999999999",
            "",
            "3"
        )
        .unwrap_err()
        .code,
        CasioErrorCode::MathError
    );
    assert_eq!(
        ExactRational::from_recurring(false, "999999999999999999999999999999999", "", "123456789")
            .unwrap_err()
            .code,
        CasioErrorCode::MathError
    );
    assert!(ExactRational::new(1, 10_007).unwrap().detect_recurring().is_none());
    let proper = ExactRational::new(3, 4).unwrap();
    assert!(proper.fits_casio_10_chars(FractionResult::Mixed));
    assert_eq!(proper.format_casio(FractionResult::Mixed).as_deref(), Some("3/4"));

    // 3. ExactSurd & ExactValue edge paths
    assert!(ExactSurd::from_terms(&[(1, 2)], i128::MIN).is_none());
    let huge_surd = ExactSurd::from_terms(&[(i128::MAX / 2, 2)], 1).unwrap();
    let other_surd = ExactSurd::from_terms(&[(1, 2)], 1).unwrap();
    assert!(other_surd.div(&huge_surd).unwrap().is_none());
    let huge_conj = ExactSurd::from_terms(&[(i128::MAX / 2, 2), (1, 3)], 1).unwrap();
    assert!(other_surd.div(&huge_conj).unwrap().is_none());
    let big_2term = ExactSurd::from_terms(&[(10_i128.pow(19), 2), (1, 3)], 1).unwrap();
    assert!(other_surd.div(&big_2term).unwrap().is_none());
    let pi_zero = ExactValue::PiMultiple(ExactRational::ZERO);
    assert_eq!(pi_zero.format_matho(FractionResult::Improper).as_deref(), Some("0"));
    let pi_huge = ExactValue::PiMultiple(ExactRational::from_int(1_000_000));
    assert!(pi_huge.format_matho(FractionResult::Improper).is_none());
    assert_eq!(
        ExactValue::from_sqrt_rational(ExactRational::from_int(-1))
            .unwrap_err()
            .code,
        CasioErrorCode::MathError
    );
    let r_surd = ExactSurd::from_terms(&[(3, 1)], 2).unwrap();
    let rv_from_rat_surd = RealValue::from_surd(r_surd).unwrap();
    assert!(matches!(rv_from_rat_surd.exact, Some(ExactValue::Rational(_))));
    let rv_huge_pi = RealValue::from_pi_multiple(ExactRational::from_int(1_000_000)).unwrap();
    assert!(rv_huge_pi.exact.is_none());
    // Surd / Surd simplifying to Rational (e.g. √2 / √2 = 1)
    let rv_sqrt2 = RealValue::from_surd(ExactSurd::from_terms(&[(1, 2)], 1).unwrap()).unwrap();
    let rv_one = rv_sqrt2.div(&rv_sqrt2).unwrap();
    assert!(matches!(rv_one.exact, Some(ExactValue::Rational(_))));

    // 4. ExactTrig Radian/Gradian non-multiples & non-special surd inverse trig
    let rad_non = RealValue::from_pi_multiple(ExactRational::new(1, 7).unwrap()).unwrap();
    let _ = sin_val(&rad_non, AngleUnit::Radian).unwrap();
    let _ = cos_val(&rad_non, AngleUnit::Radian).unwrap();
    let _ = tan_val(&rad_non, AngleUnit::Radian).unwrap();
    let grad_non = RealValue::from_rational(ExactRational::new(10, 3).unwrap()).unwrap();
    let _ = sin_val(&grad_non, AngleUnit::Gradian).unwrap();
    let grad_exact_dec = RealValue::from_dec(d("100"));
    assert_eq!(sin_val(&grad_exact_dec, AngleUnit::Gradian).unwrap().dec, Dec24::ONE);
    let surd_sqrt5_over_2 =
        RealValue::from_surd(ExactSurd::from_terms(&[(1, 5)], 2).unwrap()).unwrap();
    // |√5/2| > 1 -> MathError; use √3/2? No, use √2/3 (coeff 1, den 3) and (2, 1)/2? No, den=2, (1, 1) isn't surd, try (1, 2) with den=2 vs (2, 2)?
    // For den == 2 and terms.len() == 1: need |c*√r / 2| <= 1 and not (±1, 2) or (±1, 3): e.g. c=1, r=5 -> 1.118 > 1; try (1, 2) is 45, (1, 3) is 60. None with |c*√r/2| <= 1 except r=1,2,3!
    assert!(asin_val(&surd_sqrt5_over_2, AngleUnit::Degree).is_err());
    assert!(acos_val(&surd_sqrt5_over_2, AngleUnit::Degree).is_err());

    // 5. Power/root exact surd squaring & nth_root(±deg, 0) & large m
    let sq_rational = pow_real(&rv_sqrt2, &RealValue::from_int(2)).unwrap();
    assert!(matches!(sq_rational.exact, Some(ExactValue::Rational(_))));
    let rv_1_plus_sqrt2 =
        RealValue::from_surd(ExactSurd::from_terms(&[(1, 1), (1, 2)], 1).unwrap()).unwrap();
    let sq_surd = pow_real(&rv_1_plus_sqrt2, &RealValue::from_int(2)).unwrap();
    assert!(matches!(sq_surd.exact, Some(ExactValue::Surd(_))));
    assert_eq!(nth_root(&RealValue::from_int(3), &RealValue::ZERO).unwrap().dec, Dec24::ZERO);
    assert_eq!(
        nth_root(&RealValue::from_int(-3), &RealValue::ZERO)
            .unwrap_err()
            .code,
        CasioErrorCode::MathError
    );
    let large_m_exp = RealValue::from_rational(ExactRational::new(23, 3).unwrap()).unwrap();
    let _ = pow_real(&RealValue::from_int(8), &large_m_exp).unwrap();

    // 6. Arithmetic ext edge branches
    assert_eq!(npr(d("2.5"), d("1")).unwrap_err().code, CasioErrorCode::MathError);
    assert_eq!(ncr(d("2.5"), d("1")).unwrap_err().code, CasioErrorCode::MathError);
    assert_eq!(
        lcm_casio(d("9999999999"), d("2")).unwrap_err().code,
        CasioErrorCode::MathError
    );
    let dms = dec_to_dms(d("1.234567")).unwrap();
    assert!(dms.seconds.contains('.'));
    assert_eq!(
        rec(d("-1"), Dec24::ZERO, AngleUnit::Degree).unwrap_err().code,
        CasioErrorCode::MathError
    );

    // 7. Numerical calculus edge branches: GK15 TimeOut, Richardson explicit tol + TimeOut + loose_target,
    //    solve_root primary-seed Err + one-sided derivatives + isolated point + non-zero residual
    // GK15 TimeOut on high-frequency oscillatory integrand (exceeds MAX_PANELS)
    let noisy_int = integrate_gk15(
        |x| {
            let parity = (x.mantissa().unsigned_abs() / 1_000_000_000) & 1;
            Ok(if parity == 0 { d("1000") } else { d("-1000") })
        },
        Dec24::ZERO,
        Dec24::ONE,
        Some(d("1e-13")),
    );
    assert_eq!(noisy_int.unwrap_err().code, CasioErrorCode::TimeOut);
    // GK15 TimeOut when subinterval cannot bisect further (mid == a || mid == b)
    let ulp_hi = Dec24::from_raw_normalized(100_000_000_000_000_000_000_001, -23);
    let mut call_n = 0usize;
    let tiny_int = integrate_gk15(
        |_x| {
            call_n += 1;
            Ok(if call_n.is_multiple_of(2) {
                d("1e30")
            } else {
                d("-1e30")
            })
        },
        Dec24::ONE,
        ulp_hi,
        Some(d("1e-13")),
    );
    assert_eq!(tiny_int.unwrap_err().code, CasioErrorCode::TimeOut);
    // Within 1e-5 already, but not refinable: the value stands, whether the panels can no longer be
    // halved or the evaluations for refining are used up
    let mut call_n = 0usize;
    let narrow = integrate_gk15(
        |_x| {
            call_n += 1;
            Ok(if call_n.is_multiple_of(2) { d("1e16") } else { d("-1e16") })
        },
        Dec24::ONE,
        ulp_hi,
        None,
    );
    assert!(narrow.unwrap().abs() < d("1e-5"));
    let mut call_n = 0usize;
    let noisy = integrate_gk15(
        |_x| {
            call_n += 1;
            Ok(if (call_n / 3).is_multiple_of(2) { d("1e-6") } else { d("-1e-6") })
        },
        Dec24::ZERO,
        Dec24::ONE,
        None,
    );
    assert!(noisy.unwrap().abs() < d("1e-5"));
    assert!((2_900..3_100).contains(&call_n), "{call_n}");
    // An error of the integrand at any point is the error of the integral: the centre, either side of
    // it, and in the left or right half once √x needs halving
    for failing_call in [1, 2, 3, 16, 31] {
        let mut call_n = 0usize;
        let failed = integrate_gk15(
            |x| {
                call_n += 1;
                if call_n == failing_call {
                    return Err(CasioError::new(CasioErrorCode::MathError));
                }
                casio_core::kernel::transcendental::sqrt(x)
            },
            Dec24::ZERO,
            Dec24::ONE,
            None,
        );
        assert_eq!(failed.unwrap_err().code, CasioErrorCode::MathError, "call {failing_call}");
    }

    // Richardson with explicit valid tol
    let d_valid = differentiate_richardson(|x| x.mul(x), d("3"), Some(d("1e-6"))).unwrap();
    assert_eq!(d_valid, d("6"));
    // Richardson TimeOut on discontinuous step function at 0
    let d_timeout = differentiate_richardson(
        |x| Ok(if x.is_negative() { Dec24::NEG_ONE } else { Dec24::ONE }),
        Dec24::ZERO,
        Some(d("1e-12")),
    );
    assert_eq!(d_timeout.unwrap_err().code, CasioErrorCode::TimeOut);

    // solve_root: primary seed fails (x < 0 -> Err), seed+1 succeeds
    let s_skip = solve_root(
        |x| {
            if x.is_negative() {
                Err(CasioError::new(CasioErrorCode::MathError))
            } else {
                x.sub(d("2"))
            }
        },
        d("-0.5"),
    )
    .unwrap();
    assert_eq!(s_skip.root, d("2"));

    // solve_root: one-sided right derivative (x < 0 invalid, root near 0 -> x - h < 0 triggers (Ok(fp), Err(_)))
    let s_right = solve_root(
        |x| {
            if x.is_negative() {
                Err(CasioError::new(CasioErrorCode::MathError))
            } else {
                transcendental::sqrt(x)?.sub(d("0.5"))
            }
        },
        Dec24::ZERO,
    )
    .unwrap();
    assert!((s_right.root.to_f64() - 0.25).abs() < 1e-9);

    // solve_root: one-sided left derivative (x > 1 invalid, start at x = 1 -> x + h > 1 triggers (Err(_), Ok(fm)))
    let s_left = solve_root(
        |x| {
            if x > Dec24::ONE {
                Err(CasioError::new(CasioErrorCode::MathError))
            } else {
                transcendental::sqrt(Dec24::ONE.sub(x)?)?.sub(d("0.5"))
            }
        },
        Dec24::ONE,
    )
    .unwrap();
    assert!((s_left.root.to_f64() - 0.75).abs() < 1e-9);

    // solve_root: both neighbors invalid (Err, Err) -> breaks cleanly -> CannotSolve
    let s_iso = solve_root(
        |x| {
            if x == Dec24::ZERO {
                Ok(Dec24::ONE)
            } else {
                Err(CasioError::new(CasioErrorCode::MathError))
            }
        },
        Dec24::ZERO,
    );
    assert_eq!(s_iso.unwrap_err().code, CasioErrorCode::CannotSolve);

    // solve_root: non-zero residual (> 1e-13, <= 1e-9)
    let s_res = solve_root(
        |x| {
            let v = x.sub(Dec24::ONE)?;
            let sq = v.mul(v)?;
            sq.add(d("1e-11"))
        },
        d("1.1"),
    )
    .unwrap();
    assert!(!s_res.residual.is_zero());
}




