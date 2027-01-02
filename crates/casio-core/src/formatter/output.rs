//! Casio fx-580VN X output formatter: `MathO`, `DecimalO`, `LineO`, `Fix`/`Sci`/`Norm 1/2`,
//! `Rnd(x)`, `S⇔D` toggle cycle, `Recurring Dec`, `Decimal Mark`, `Digit Separator`, and `ENG`.

use crate::kernel::arithmetic_ext::dec_to_dms;
use crate::kernel::dec24::{CASIO_DISPLAY_DIGITS, Dec24};
use crate::kernel::exact_surd::{ExactValue, RealValue};
use crate::state::SetupState;
use crate::types::{
    CasioError, DecimalMark, InputOutputFormat, NumberFormat, engineer_symbol_suffix,
};

/// Implements Casio `Rnd(x)`: rounds the internal numeric value directly according to
/// active `NumberFormat` (`Fix n`, `Sci n`, or 10 significant digits in `Norm 1/2`).
pub fn rnd_value(x: Dec24, setup: &SetupState) -> Result<Dec24, CasioError> {
    let val = x.round_casio_15()?;
    match setup.number_format {
        NumberFormat::Fix(n) => val.round_decimal_places(n),
        NumberFormat::Sci(n) => {
            let sig = if n == 0 { 10 } else { u32::from(n) };
            val.round_sig_figs(sig)
        }
        NumberFormat::Norm1 | NumberFormat::Norm2 => val.round_sig_figs(CASIO_DISPLAY_DIGITS),
    }
}

/// Formats a `RealValue` according to active `SetupState` (`MathO` exact when eligible,
/// `LineO` rational fractions when eligible, else decimal).
pub fn format_real(val: &RealValue, setup: &SetupState) -> Result<String, CasioError> {
    let checked = val.dec.round_casio_15()?;
    let norm_no_eng = matches!(
        setup.number_format,
        NumberFormat::Norm1 | NumberFormat::Norm2
    ) && !setup.engineer_symbol;

    if norm_no_eng && let Some(exact) = &val.exact {
        if setup.input_output.is_math_output() {
            if let Some(exact_str) = exact.format_matho(setup.fraction_result) {
                return Ok(separate_whole_number(exact_str, setup));
            }
        } else if setup.input_output == InputOutputFormat::LineILineO
            && let ExactValue::Rational(r) = exact
            && let Some(frac_str) = r.format_casio(setup.fraction_result)
        {
            return Ok(separate_whole_number(frac_str, setup));
        }
    }

    format_decimal(checked, setup)
}

/// Computes the exact cycle of display strings produced by pressing `[S⇔D]` repeatedly.
/// - For `1/3` with `MathI/MathO` and `RecurringDec: On`: `["1/3", "0.(3)", "0.3333333333"]`.
/// - For `1/3` with `RecurringDec: Off`: `["1/3", "0.3333333333"]`.
/// - For `√2/2`: `["√2/2", "0.7071067812"]`.
pub fn sd_toggle_cycle(val: &RealValue, setup: &SetupState) -> Result<Vec<String>, CasioError> {
    let mut cycle = Vec::with_capacity(3);
    let primary = format_real(val, setup)?;
    cycle.push(primary.clone());

    let dec_sep = match setup.decimal_mark {
        DecimalMark::Dot => '.',
        DecimalMark::Comma => ',',
    };

    if setup.recurring_dec
        && let Some(ExactValue::Rational(r)) = &val.exact
        && let Some(rec) = r.detect_recurring()
    {
        let rec_str = rec.format_standard(dec_sep);
        if !cycle.contains(&rec_str) {
            cycle.push(rec_str);
        }
    }

    let dec_str = format_decimal(val.dec.round_casio_15()?, setup)?;
    if !cycle.contains(&dec_str) {
        cycle.push(dec_str);
    }
    Ok(cycle)
}

/// `°'"` form of a value, `2°15'18"`.
pub fn format_sexagesimal(val: Dec24, setup: &SetupState) -> Result<String, CasioError> {
    let text = dec_to_dms(val.round_casio_15()?)?.format_casio();
    Ok(match setup.decimal_mark {
        DecimalMark::Dot => text,
        DecimalMark::Comma => text.replace('.', ","),
    })
}

/// Formats a `Dec24` into its decimal/scientific/engineering display string.
pub fn format_decimal(raw: Dec24, setup: &SetupState) -> Result<String, CasioError> {
    let val = raw.round_casio_15()?;
    let dec_char = match setup.decimal_mark {
        DecimalMark::Dot => '.',
        DecimalMark::Comma => ',',
    };

    if setup.engineer_symbol
        && !val.is_zero()
        && let Some(eng) = try_format_engineer(val, setup, dec_char)?
    {
        return Ok(eng);
    }

    match setup.number_format {
        NumberFormat::Fix(n) => format_fix(val, n, setup, dec_char),
        NumberFormat::Sci(n) => {
            let sig = if n == 0 { 10 } else { u32::from(n) };
            format_sci(val, sig, dec_char)
        }
        NumberFormat::Norm1 => format_norm(val, -2, setup, dec_char),
        NumberFormat::Norm2 => format_norm(val, -9, setup, dec_char),
    }
}

fn try_format_engineer(
    val: Dec24,
    setup: &SetupState,
    dec_char: char,
) -> Result<Option<String>, CasioError> {
    let rounded = val.round_sig_figs(CASIO_DISPLAY_DIGITS)?;
    let se = rounded.sci_exp();
    let eng_exp = se.div_euclid(3) * 3;
    let Some(sym) = engineer_symbol_suffix(eng_exp) else {
        return Ok(None);
    };
    // Divide value by 10^eng_exp
    let scaled = Dec24::from_i128_exp(rounded.mantissa(), (rounded.exp() as i32) - eng_exp)?;
    let mut base = format_plain_sig(scaled, CASIO_DISPLAY_DIGITS, setup.digit_separator, dec_char)?;
    base.push_str(&sym);
    Ok(Some(base))
}

fn format_fix(
    val: Dec24,
    places: u8,
    setup: &SetupState,
    dec_char: char,
) -> Result<String, CasioError> {
    let rounded = val.round_decimal_places(places)?;
    if !rounded.is_zero() && rounded.sci_exp() >= 10 {
        return format_sci(rounded, CASIO_DISPLAY_DIGITS, dec_char);
    }
    let neg = rounded.is_negative();
    let sign = if neg { "-" } else { "" };
    if rounded.is_zero() {
        if places == 0 {
            return Ok("0".to_string());
        }
        return Ok(format!("0{dec_char}{}", "0".repeat(usize::from(places))));
    }

    let plain = rounded.abs().to_plain_string(CASIO_DISPLAY_DIGITS);
    let (int_raw, frac_raw) = match plain.split_once('.') {
        Some((i, f)) => (i, f),
        None => (plain.as_str(), ""),
    };
    let int_part = apply_digit_separator(int_raw, setup.digit_separator, setup.decimal_mark);
    if places == 0 {
        return Ok(format!("{sign}{int_part}"));
    }
    let target = usize::from(places);
    let mut frac = frac_raw.to_string();
    if frac.len() > target {
        frac.truncate(target);
    } else if frac.len() < target {
        frac.push_str(&"0".repeat(target - frac.len()));
    }
    Ok(format!("{sign}{int_part}{dec_char}{frac}"))
}

fn format_sci(val: Dec24, sig_figs: u32, dec_char: char) -> Result<String, CasioError> {
    let keep = sig_figs.clamp(1, CASIO_DISPLAY_DIGITS) as usize;
    if val.is_zero() {
        if keep == 1 {
            return Ok("0×10^0".to_string());
        }
        return Ok(format!("0{dec_char}{}×10^0", "0".repeat(keep - 1)));
    }
    let rounded = val.round_sig_figs(keep as u32)?;
    let neg = rounded.is_negative();
    let sign = if neg { "-" } else { "" };
    let se = rounded.sci_exp();
    let mut digits = format!("{:024}", rounded.mantissa().unsigned_abs());
    digits.truncate(keep);
    if keep == 1 {
        Ok(format!("{sign}{digits}×10^{se}"))
    } else {
        Ok(format!(
            "{sign}{}{dec_char}{}×10^{se}",
            &digits[..1],
            &digits[1..]
        ))
    }
}

fn format_norm(
    val: Dec24,
    min_plain_exp: i32,
    setup: &SetupState,
    dec_char: char,
) -> Result<String, CasioError> {
    if val.is_zero() {
        return Ok("0".to_string());
    }
    let rounded = val.round_sig_figs(CASIO_DISPLAY_DIGITS)?;
    let se = rounded.sci_exp();
    if se < min_plain_exp || se >= 10 {
        // Norm scientific trims trailing zeros (unlike Sci n)
        let neg = rounded.is_negative();
        let sign = if neg { "-" } else { "" };
        let mut digits = format!("{:024}", rounded.mantissa().unsigned_abs());
        digits.truncate(CASIO_DISPLAY_DIGITS as usize);
        let trimmed = digits.trim_end_matches('0');
        if trimmed.len() <= 1 {
            return Ok(format!("{sign}{}×10^{se}", &digits[..1]));
        }
        return Ok(format!(
            "{sign}{}{dec_char}{}×10^{se}",
            &trimmed[..1],
            &trimmed[1..]
        ));
    }
    format_plain_sig(rounded, CASIO_DISPLAY_DIGITS, setup.digit_separator, dec_char)
}

fn format_plain_sig(
    val: Dec24,
    sig_figs: u32,
    digit_sep: bool,
    dec_char: char,
) -> Result<String, CasioError> {
    if val.is_zero() {
        return Ok("0".to_string());
    }
    let rounded = val.round_sig_figs(sig_figs)?;
    let neg = rounded.is_negative();
    let sign = if neg { "-" } else { "" };
    let plain = rounded.abs().to_plain_string(sig_figs);
    let mark = if dec_char == ',' {
        DecimalMark::Comma
    } else {
        DecimalMark::Dot
    };
    let (int_raw, frac_opt) = match plain.split_once('.') {
        Some((i, f)) => (i, Some(f)),
        None => (plain.as_str(), None),
    };
    let int_part = apply_digit_separator(int_raw, digit_sep, mark);
    match frac_opt {
        Some(f) if !f.is_empty() => Ok(format!("{sign}{int_part}{dec_char}{f}")),
        _ => Ok(format!("{sign}{int_part}")),
    }
}

/// An exact result without a fraction or a root gets the separators a decimal result has.
fn separate_whole_number(exact: String, setup: &SetupState) -> String {
    let digits = exact.trim_start_matches('-');
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return exact;
    }
    let sign = &exact[..exact.len() - digits.len()];
    let digits = apply_digit_separator(digits, setup.digit_separator, setup.decimal_mark);
    format!("{sign}{digits}")
}

fn apply_digit_separator(int_digits: &str, enabled: bool, mark: DecimalMark) -> String {
    if !enabled || int_digits.len() <= 3 {
        return int_digits.to_string();
    }
    let sep = match mark {
        DecimalMark::Dot => ',',
        DecimalMark::Comma => '.',
    };
    let len = int_digits.len();
    let mut out = String::with_capacity(len + len / 3);
    for (i, ch) in int_digits.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(ch);
    }
    out
}
