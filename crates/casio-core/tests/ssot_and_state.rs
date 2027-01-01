use casio_core::conformance::ConformanceSession;
use casio_core::json::{JsonValue, parse_json};
use casio_core::ssot::{
    ConversionKind, ERROR_SPECS, KEYS, METRIC_CONVERSIONS, MODES, OPTN_MODE_COUNT,
    SCIENTIFIC_CONSTANTS, SETUP_ITEM_COUNT, SETUP_PAGE_COUNT, SSOT_MODEL, STATUS_INDICATORS,
    find_constant, find_conversion, find_error, find_indicator, find_key, find_mode_by_menu_code,
    hardware_check_key_ids,
};
use casio_core::state::{MachineState, MatrixData, ResetKind, SetupState, StoredScalar, VectorData};
use casio_core::types::{
    AngleUnit, CalcMode, CasioErrorCode, ComplexFormat, DecimalMark, FractionResult,
    InputOutputFormat, NumberFormat, StatusIndicatorId, TableMode, VarSlot,
};

#[test]
fn ssot_compile_time_counts_match_fx580vnx() {
    assert_eq!(SSOT_MODEL, "Casio fx-580VN X");
    assert_eq!(KEYS.len(), 50);
    assert_eq!(MODES.len(), 12);
    assert_eq!(SCIENTIFIC_CONSTANTS.len(), 47);
    assert_eq!(METRIC_CONVERSIONS.len(), 40);
    assert_eq!(ERROR_SPECS.len(), 10);
    assert_eq!(STATUS_INDICATORS.len(), 17);
    assert_eq!(SETUP_PAGE_COUNT, 4);
    assert_eq!(SETUP_ITEM_COUNT, 15);
    assert_eq!(OPTN_MODE_COUNT, 12);
}

#[test]
fn ssot_modes_locked_order_1_to_c_no_spreadsheet() {
    let expected = [
        ("1", "MODE_1_CALCULATE", "Calculate"),
        ("2", "MODE_2_COMPLEX", "Complex"),
        ("3", "MODE_3_BASE_N", "Base-N"),
        ("4", "MODE_4_MATRIX", "Matrix"),
        ("5", "MODE_5_VECTOR", "Vector"),
        ("6", "MODE_6_STATISTICS", "Statistics"),
        ("7", "MODE_7_DISTRIBUTION", "Distribution"),
        ("8", "MODE_8_TABLE", "Table"),
        ("9", "MODE_9_EQUATION_FUNC", "Equation/Func"),
        ("A", "MODE_A_INEQUALITY", "Inequality"),
        ("B", "MODE_B_VERIFY", "Verify"),
        ("C", "MODE_C_RATIO", "Ratio"),
    ];
    for (idx, (code, mode_id, name_en)) in expected.iter().enumerate() {
        let m = &MODES[idx];
        assert_eq!(m.menu_code, *code);
        assert_eq!(m.mode_id, *mode_id);
        assert_eq!(m.name_en, *name_en);
        assert_eq!(find_mode_by_menu_code(code).unwrap().mode_id, *mode_id);
        assert!(!m.name_en.contains("Spreadsheet"));
    }
}

#[test]
fn ssot_keys_verify_fx580vnx_distinctive_keys() {
    let sto = find_key("KEY_STO").expect("KEY_STO exists");
    assert_eq!(sto.label_primary, "STO");
    assert_eq!(sto.shift_action, Some("RECALL"));

    assert!(find_key("KEY_MENU").is_some());
    assert!(find_key("KEY_OPTN").is_some());
    assert!(find_key("KEY_X").is_some());
    assert!(find_key("KEY_MODE").is_none());
    assert!(find_key("KEY_HOME").is_none());
    assert!(find_key("KEY_CATALOG").is_none());
    assert!(find_key("KEY_EXE").is_none());

    // Flagged hardware check keys remain explicitly tracked
    let hw_keys = hardware_check_key_ids();
    assert!(!hw_keys.is_empty());
    assert!(hw_keys.contains(&"KEY_X"));
}

#[test]
fn ssot_constants_codata2014_physics_identities() {
    let c0: f64 = find_constant("c0").unwrap().value_str.parse().unwrap();
    let eps0: f64 = find_constant("ε0").unwrap().value_str.parse().unwrap();
    let mu0: f64 = find_constant("μ0").unwrap().value_str.parse().unwrap();
    let c_em = 1.0 / (eps0 * mu0).sqrt();
    assert!(((c_em - c0) / c0).abs() < 1e-8);

    let h: f64 = find_constant("h").unwrap().value_str.parse().unwrap();
    let hbar: f64 = find_constant("ħ").unwrap().value_str.parse().unwrap();
    assert!(((h / (2.0 * std::f64::consts::PI) - hbar) / hbar).abs() < 1e-8);
}

#[test]
fn ssot_conversions_nist_sp811_rationals_and_inverse_pairs() {
    let cm_in = find_conversion("cm>in").expect("cm>in");
    assert_eq!(
        cm_in.kind,
        ConversionKind::Linear {
            factor_str: "0.3937007874015748",
            exact_rational: Some((50, 127)),
        }
    );

    let kmh_ms = find_conversion("kmh>ms").expect("kmh>ms");
    match kmh_ms.kind {
        ConversionKind::Linear { exact_rational, .. } => {
            assert_eq!(exact_rational, Some((5, 18)));
        }
        ConversionKind::Affine { .. } => panic!("kmh>ms must be linear"),
    }

    for pair in METRIC_CONVERSIONS.as_chunks::<2>().0 {
        if let (
            ConversionKind::Linear { factor_str: fa, .. },
            ConversionKind::Linear { factor_str: fb, .. },
        ) = (pair[0].kind, pair[1].kind)
        {
            let a: f64 = fa.parse().unwrap();
            let b: f64 = fb.parse().unwrap();
            assert!(
                (a * b - 1.0).abs() < 1e-9,
                "Inverse pair {} * {} != 1",
                pair[0].code,
                pair[1].code
            );
        }
    }
}

#[test]
fn ssot_errors_and_indicators_match_enums() {
    for e in ERROR_SPECS {
        assert!(CasioErrorCode::from_str_code(e.code).is_some());
        assert!(find_error(e.code).is_some());
    }
    assert!(find_indicator(StatusIndicatorId::Deg.ssot_id()).is_some());
    assert!(find_indicator(StatusIndicatorId::Verify.ssot_id()).is_some());
}

#[test]
fn setup_defaults_and_partial_json_overrides() {
    let mut setup = SetupState::default();
    assert_eq!(setup.input_output, InputOutputFormat::MathIMathO);
    assert_eq!(setup.angle_unit, AngleUnit::Degree);
    assert_eq!(setup.number_format, NumberFormat::Norm1);
    assert!(!setup.engineer_symbol);
    assert_eq!(setup.fraction_result, FractionResult::Improper);
    assert_eq!(setup.complex_format, ComplexFormat::Rectangular);
    assert!(!setup.stat_freq);
    assert!(setup.eqn_complex_roots);
    assert_eq!(setup.table_mode, TableMode::DualFxGx);
    assert_eq!(setup.table_max_rows(), 30);
    assert!(setup.recurring_dec);
    assert_eq!(setup.decimal_mark, DecimalMark::Dot);
    assert_eq!(setup.result_separator(), ',');

    let patch = parse_json(
        r#"{
            "angleUnit": "Rad",
            "numberFormat": "Fix 3",
            "fractionResult": "ab/c",
            "complexFormat": "r∠θ",
            "tableMode": "f(x)",
            "decimalMark": "Comma",
            "engineerSymbol": "On"
        }"#,
    )
    .unwrap();
    setup.apply_json(&patch).unwrap();
    assert_eq!(setup.angle_unit, AngleUnit::Radian);
    assert_eq!(setup.number_format, NumberFormat::Fix(3));
    assert_eq!(setup.fraction_result, FractionResult::Mixed);
    assert_eq!(setup.complex_format, ComplexFormat::Polar);
    assert_eq!(setup.table_max_rows(), 45);
    assert_eq!(setup.decimal_mark, DecimalMark::Comma);
    assert_eq!(setup.result_separator(), ';');
    assert!(setup.engineer_symbol);
}

#[test]
fn reset_policy_and_mode_switch_retention_rules() {
    let mut st = MachineState::new();
    st.memory.set_var(VarSlot::A, StoredScalar::real("42"));
    st.memory.independent_m = StoredScalar::real("7");
    st.memory.push_ans_calculate(StoredScalar::real("10"));
    st.memory.push_ans_calculate(StoredScalar::real("20"));
    assert_eq!(st.memory.ans.re_string(), "20");
    assert_eq!(st.memory.pre_ans.re_string(), "10");

    // Matrix data is cleared on leaving Matrix, while variables & M survive
    st.switch_mode(CalcMode::Matrix);
    st.memory.matrices[0] = Some(MatrixData {
        rows: 2,
        cols: 2,
        entries: vec!["1".into(), "2".into(), "3".into(), "4".into()],
    });
    st.switch_mode(CalcMode::Vector);
    assert!(st.memory.matrices[0].is_none());
    assert_eq!(st.memory.get_var(VarSlot::A).re_string(), "42");
    assert_eq!(st.memory.independent_m.re_string(), "7");

    // Vector data cleared on leaving Vector
    st.memory.vectors[0] = Some(VectorData {
        dim: 3,
        entries: vec!["1".into(), "0".into(), "0".into()],
    });
    st.switch_mode(CalcMode::Complex);
    assert!(st.memory.vectors[0].is_none());
    let inds = st.active_indicators();
    assert!(inds.contains(&StatusIndicatorId::Mem));
    assert!(inds.contains(&StatusIndicatorId::ComplexRect));

    // Reset SetupData keeps variables & M, resets mode to Calculate and angle to Degree
    st.setup.angle_unit = AngleUnit::Radian;
    st.reset(ResetKind::SetupData);
    assert_eq!(st.mode, CalcMode::Calculate);
    assert_eq!(st.setup.angle_unit, AngleUnit::Degree);
    assert_eq!(st.memory.get_var(VarSlot::A).re_string(), "42");
    assert_eq!(st.memory.independent_m.re_string(), "7");

    // Reset Memory clears variables & M, keeps SETUP
    st.setup.angle_unit = AngleUnit::Gradian;
    st.reset(ResetKind::Memory);
    assert_eq!(st.setup.angle_unit, AngleUnit::Gradian);
    assert_eq!(st.memory.get_var(VarSlot::A).re_string(), "0");
    assert!(st.memory.independent_m.is_zero());

    // Initialize All resets both SETUP & Memory
    st.reset(ResetKind::InitializeAll);
    assert_eq!(st.setup.angle_unit, AngleUnit::Degree);
    assert_eq!(st.mode, CalcMode::Calculate);
}

#[test]
fn json_codec_roundtrip_and_malformed_rejection() {
    let raw = r#"{"a":1,"b":[true,false,null,"x\n\"π\""],"c":{"nested":-3.5}}"#;
    let parsed = parse_json(raw).unwrap();
    let encoded = parsed.to_json_string();
    let reparsed = parse_json(&encoded).unwrap();
    assert_eq!(parsed, reparsed);

    assert!(parse_json("").is_err());
    assert!(parse_json("{bad}").is_err());
    assert!(parse_json("[1,2,]").is_err());
    assert!(parse_json("123 trailing").is_err());
}

#[test]
fn conformance_session_dispatch_is_panic_free() {
    let mut session = ConformanceSession::new();
    let ping = parse_json(&session.dispatch_json(r#"{"cmd":"ping"}"#)).unwrap();
    assert_eq!(ping.get("status").and_then(JsonValue::as_str), Some("ok"));
    assert_eq!(
        ping.get("model").and_then(JsonValue::as_str),
        Some("Casio fx-580VN X")
    );

    let summary = parse_json(&session.dispatch_json(r#"{"cmd":"ssot_summary"}"#)).unwrap();
    assert_eq!(summary.get("keys").and_then(JsonValue::as_i64), Some(50));
    assert_eq!(summary.get("modes").and_then(JsonValue::as_i64), Some(12));
    assert_eq!(
        summary.get("constants").and_then(JsonValue::as_i64),
        Some(47)
    );
    assert_eq!(
        summary.get("conversions").and_then(JsonValue::as_i64),
        Some(40)
    );

    let bad = parse_json(&session.dispatch_json("not json")).unwrap();
    assert_eq!(bad.get("status").and_then(JsonValue::as_str), Some("error"));
    assert_eq!(
        bad.get("errorCode").and_then(JsonValue::as_str),
        Some("Syntax ERROR")
    );
}
