//! Complete 14-item Casio fx-580VN X `SETUP` (`SHIFT + MENU`) configuration state.

use crate::json::JsonValue;
use crate::types::{
    AngleUnit, CasioError, CasioErrorCode, ComplexFormat, DecimalMark, FractionResult,
    InputOutputFormat, MultiLineFont, NumberFormat, TableMode, UiLanguage,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetupState {
    pub input_output: InputOutputFormat,
    pub angle_unit: AngleUnit,
    pub number_format: NumberFormat,
    pub engineer_symbol: bool,
    pub fraction_result: FractionResult,
    pub complex_format: ComplexFormat,
    pub stat_freq: bool,
    pub eqn_complex_roots: bool,
    pub table_mode: TableMode,
    pub recurring_dec: bool,
    pub decimal_mark: DecimalMark,
    pub digit_separator: bool,
    pub multiline_font: MultiLineFont,
    pub language: UiLanguage,
    /// `SETUP` › Contrast: steps from the factory level, negative is lighter.
    pub contrast: i8,
}

impl Default for SetupState {
    /// Factory defaults after `SHIFT + 9 -> 3: Initialize All` (verified against `setup-menu.json`).
    fn default() -> Self {
        Self {
            input_output: InputOutputFormat::MathIMathO,
            angle_unit: AngleUnit::Degree,
            number_format: NumberFormat::Norm1,
            engineer_symbol: false,
            fraction_result: FractionResult::Improper,
            complex_format: ComplexFormat::Rectangular,
            stat_freq: false,
            eqn_complex_roots: true,
            table_mode: TableMode::DualFxGx,
            recurring_dec: true,
            decimal_mark: DecimalMark::Dot,
            digit_separator: false,
            multiline_font: MultiLineFont::Normal,
            language: UiLanguage::English,
            contrast: 0,
        }
    }
}

impl SetupState {
    /// Steps of `contrast` in each direction. The manual does not give the number.
    pub const CONTRAST_LIMIT: i8 = 8;

    /// Level that `◀` (`steps` = -1) and `▶` (`steps` = 1) lead to on the Contrast screen.
    pub fn adjust_contrast(&mut self, steps: i8) {
        let level = self.contrast.saturating_add(steps);
        self.contrast = level.clamp(-Self::CONTRAST_LIMIT, Self::CONTRAST_LIMIT);
    }

    /// `RESET` › Setup Data and Initialize All leave Language and Contrast alone: manual, pp. 3, 16.
    pub fn reset(&mut self) {
        *self = Self {
            language: self.language,
            contrast: self.contrast,
            ..Self::default()
        };
    }

    /// Apply partial SETUP overrides from JSON (compatible with `tests/conformance/suites/*.json`).
    pub fn apply_json(&mut self, obj: &JsonValue) -> Result<(), CasioError> {
        let Some(map) = obj.as_object() else {
            return Err(CasioError::with_detail(
                CasioErrorCode::ArgumentError,
                "setup must be a JSON object",
            ));
        };

        for (key, val) in map {
            match key.as_str() {
                "inputOutput" | "io_format" => {
                    let s = val.as_str().ok_or_else(|| {
                        CasioError::with_detail(CasioErrorCode::ArgumentError, "invalid inputOutput")
                    })?;
                    self.input_output = InputOutputFormat::parse(s).ok_or_else(|| {
                        CasioError::with_detail(
                            CasioErrorCode::ArgumentError,
                            format!("unknown inputOutput '{s}'"),
                        )
                    })?;
                }
                "angleUnit" | "angle_unit" => {
                    let s = val.as_str().ok_or_else(|| {
                        CasioError::with_detail(CasioErrorCode::ArgumentError, "invalid angleUnit")
                    })?;
                    self.angle_unit = AngleUnit::parse(s).ok_or_else(|| {
                        CasioError::with_detail(
                            CasioErrorCode::ArgumentError,
                            format!("unknown angleUnit '{s}'"),
                        )
                    })?;
                }
                "numberFormat" | "number_format" => {
                    if let Some(s) = val.as_str() {
                        self.number_format = NumberFormat::parse(s).ok_or_else(|| {
                            CasioError::with_detail(
                                CasioErrorCode::ArgumentError,
                                format!("unknown numberFormat '{s}'"),
                            )
                        })?;
                    } else if let Some(obj) = val.as_object() {
                        let kind = obj
                            .get("kind")
                            .and_then(JsonValue::as_str)
                            .ok_or_else(|| {
                                CasioError::with_detail(
                                    CasioErrorCode::ArgumentError,
                                    "numberFormat object missing 'kind'",
                                )
                            })?;
                        self.number_format = match kind {
                            "Fix" => {
                                let d = obj
                                    .get("digits")
                                    .and_then(JsonValue::as_i64)
                                    .filter(|&v| (0..=9).contains(&v))
                                    .ok_or_else(|| {
                                        CasioError::with_detail(
                                            CasioErrorCode::ArgumentError,
                                            "Fix digits must be 0..=9",
                                        )
                                    })?;
                                NumberFormat::Fix(d as u8)
                            }
                            "Sci" => {
                                let d = obj
                                    .get("digits")
                                    .and_then(JsonValue::as_i64)
                                    .filter(|&v| (0..=9).contains(&v))
                                    .ok_or_else(|| {
                                        CasioError::with_detail(
                                            CasioErrorCode::ArgumentError,
                                            "Sci digits must be 0..=9",
                                        )
                                    })?;
                                NumberFormat::Sci(d as u8)
                            }
                            "Norm" => {
                                let v = obj
                                    .get("variant")
                                    .and_then(JsonValue::as_i64)
                                    .unwrap_or(1);
                                match v {
                                    1 => NumberFormat::Norm1,
                                    2 => NumberFormat::Norm2,
                                    _ => {
                                        return Err(CasioError::with_detail(
                                            CasioErrorCode::ArgumentError,
                                            "Norm variant must be 1 or 2",
                                        ));
                                    }
                                }
                            }
                            other => {
                                return Err(CasioError::with_detail(
                                    CasioErrorCode::ArgumentError,
                                    format!("unknown numberFormat kind '{other}'"),
                                ));
                            }
                        };
                    } else {
                        return Err(CasioError::with_detail(
                            CasioErrorCode::ArgumentError,
                            "invalid numberFormat",
                        ));
                    }
                }
                "engineerSymbol" | "engineer_symbol" => {
                    self.engineer_symbol = parse_on_off(val, "engineerSymbol")?;
                }
                "fractionResult" | "fraction_result" => {
                    let s = val.as_str().ok_or_else(|| {
                        CasioError::with_detail(
                            CasioErrorCode::ArgumentError,
                            "invalid fractionResult",
                        )
                    })?;
                    self.fraction_result = match s {
                        "d/c" | "Improper" => FractionResult::Improper,
                        "ab/c" | "a b/c" | "Mixed" => FractionResult::Mixed,
                        _ => {
                            return Err(CasioError::with_detail(
                                CasioErrorCode::ArgumentError,
                                format!("unknown fractionResult '{s}'"),
                            ));
                        }
                    };
                }
                "complexFormat" | "complex_format" | "complex_roots" => {
                    let s = val.as_str().ok_or_else(|| {
                        CasioError::with_detail(
                            CasioErrorCode::ArgumentError,
                            "invalid complexFormat",
                        )
                    })?;
                    self.complex_format = match s {
                        "a+bi" | "Rectangular" => ComplexFormat::Rectangular,
                        "r∠θ" | "Polar" => ComplexFormat::Polar,
                        _ => {
                            return Err(CasioError::with_detail(
                                CasioErrorCode::ArgumentError,
                                format!("unknown complexFormat '{s}'"),
                            ));
                        }
                    };
                }
                "statFreq" | "stat_freq" | "statistics_freq" => {
                    self.stat_freq = parse_on_off(val, "statFreq")?;
                }
                "eqnComplexRoots" | "eqn_complex_roots" | "equation_complex" => {
                    self.eqn_complex_roots = parse_on_off(val, "eqnComplexRoots")?;
                }
                "tableMode" | "table_mode" => {
                    let s = val.as_str().ok_or_else(|| {
                        CasioError::with_detail(CasioErrorCode::ArgumentError, "invalid tableMode")
                    })?;
                    self.table_mode = match s {
                        "f(x)" | "SingleFx" => TableMode::SingleFx,
                        "f(x), g(x)" | "f(x),g(x)" | "DualFxGx" => TableMode::DualFxGx,
                        _ => {
                            return Err(CasioError::with_detail(
                                CasioErrorCode::ArgumentError,
                                format!("unknown tableMode '{s}'"),
                            ));
                        }
                    };
                }
                "recurringDec" | "recurring_dec" => {
                    self.recurring_dec = parse_on_off(val, "recurringDec")?;
                }
                "decimalMark" | "decimal_mark" => {
                    let s = val.as_str().ok_or_else(|| {
                        CasioError::with_detail(CasioErrorCode::ArgumentError, "invalid decimalMark")
                    })?;
                    self.decimal_mark = match s {
                        "Dot" | "." => DecimalMark::Dot,
                        "Comma" | "," => DecimalMark::Comma,
                        _ => {
                            return Err(CasioError::with_detail(
                                CasioErrorCode::ArgumentError,
                                format!("unknown decimalMark '{s}'"),
                            ));
                        }
                    };
                }
                "digitSeparator" | "digit_separator" => {
                    self.digit_separator = parse_on_off(val, "digitSeparator")?;
                }
                "multiLineFont" | "multiline_font" => {
                    let s = val.as_str().ok_or_else(|| {
                        CasioError::with_detail(
                            CasioErrorCode::ArgumentError,
                            "invalid multiLineFont",
                        )
                    })?;
                    self.multiline_font = match s {
                        "Normal" | "Normal Font" => MultiLineFont::Normal,
                        "Small" | "Small Font" => MultiLineFont::Small,
                        _ => {
                            return Err(CasioError::with_detail(
                                CasioErrorCode::ArgumentError,
                                format!("unknown multiLineFont '{s}'"),
                            ));
                        }
                    };
                }
                "language" => {
                    let s = val.as_str().ok_or_else(|| {
                        CasioError::with_detail(CasioErrorCode::ArgumentError, "invalid language")
                    })?;
                    self.language = match s {
                        "EN" | "English" => UiLanguage::English,
                        "VI" | "Vietnamese" | "Tiếng Việt" => UiLanguage::Vietnamese,
                        _ => {
                            return Err(CasioError::with_detail(
                                CasioErrorCode::ArgumentError,
                                format!("unknown language '{s}'"),
                            ));
                        }
                    };
                }
                _ => {
                    return Err(CasioError::with_detail(
                        CasioErrorCode::ArgumentError,
                        format!("unknown SETUP key '{key}'"),
                    ));
                }
            }
        }
        Ok(())
    }

    pub const fn result_separator(&self) -> char {
        match self.decimal_mark {
            DecimalMark::Dot => ',',
            DecimalMark::Comma => ';',
        }
    }

    pub const fn table_max_rows(&self) -> usize {
        match self.table_mode {
            TableMode::SingleFx => 45,
            TableMode::DualFxGx => 30,
        }
    }
}

fn parse_on_off(val: &JsonValue, field: &str) -> Result<bool, CasioError> {
    if let Some(b) = val.as_bool() {
        return Ok(b);
    }
    if let Some(s) = val.as_str() {
        return match s {
            "On" | "on" | "ON" | "true" => Ok(true),
            "Off" | "off" | "OFF" | "false" => Ok(false),
            _ => Err(CasioError::with_detail(
                CasioErrorCode::ArgumentError,
                format!("invalid boolean/On-Off for '{field}': '{s}'"),
            )),
        };
    }
    Err(CasioError::with_detail(
        CasioErrorCode::ArgumentError,
        format!("invalid value type for '{field}'"),
    ))
}
