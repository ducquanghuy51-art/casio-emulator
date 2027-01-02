//! 50-key SSOT keymap resolver for Casio fx-580VN X (5 hardware layers:
//! `main`, `shift_yellow`, `alpha_red`, `complex_purple`, `base_n_blue`).

use crate::ssot::{KEYS, KeySpec, find_key, find_key_by_code};
use crate::types::{
    BaseNRadix, CalcMode, CasioError, CasioErrorCode, EXPONENT_MARK, VarSlot,
};

/// Normalized 2D template kinds inserted into the `MathI` editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateKind {
    Sqrt,
    Cbrt,
    Pow,
    ExpE,
    Exp10,
    Frac,
    MixedFrac,
    LogBase,
    NthRoot,
    Integrate,
    Diff,
    Sum,
    Prod,
    Abs,
    /// Repeating digits of a decimal, `0.₍3₎`.
    Recurring,
}

/// Semantic keystroke action after resolving active modifiers (`SHIFT`, `ALPHA`, `STO`)
/// and active calculator mode (`Complex`, `Base-N`, etc.).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyAction {
    // Modifiers
    ToggleShift,
    ToggleAlpha,
    ToggleSto,
    RecallPrompt,

    // Navigation & editing
    Up,
    Down,
    Left,
    Right,
    JumpLeft,
    JumpRight,
    Del,
    ToggleIns,
    Undo,
    Ac,
    On,
    PowerOff,

    // Menus & mode controls
    OpenMenu,
    OpenSetup,
    OpenOptn,
    OpenReset,
    OpenConstMenu,
    OpenConvMenu,

    // Execution & post-result commands
    Execute,
    ApproxExecute,
    SdToggle,
    MixedImproperToggle,
    FactPrime,
    CalcPrompt,
    SolvePrompt,
    MPlus,
    MMinus,
    EngShiftRight,
    EngShiftLeft,

    // Mode-specific commands
    SwitchBaseNRadix(BaseNRadix),
    InsertHexDigit(char),

    // Expression content insertion
    InsertText(&'static str),
    InsertTemplate(TemplateKind),
    InsertVar(VarSlot),
}

/// Looks up a physical key strictly in the compile-time SSOT 50-key table.
pub fn resolve_key_spec(key_id: &str) -> Result<&'static KeySpec, CasioError> {
    find_key(key_id).ok_or_else(|| {
        CasioError::with_detail(
            CasioErrorCode::ArgumentError,
            format!("unknown Casio fx-580VN X key_id '{key_id}'"),
        )
    })
}

/// Looks up a physical key by its generated SSOT enum code (`0..50`).
pub fn resolve_key_code(code: u8) -> Result<&'static KeySpec, CasioError> {
    find_key_by_code(code).ok_or_else(|| {
        CasioError::with_detail(
            CasioErrorCode::ArgumentError,
            format!("unknown Casio fx-580VN X key code {code}"),
        )
    })
}

/// Returns total number of hardware keys locked in SSOT (`50`).
pub const fn hardware_key_count() -> usize {
    KEYS.len()
}

/// Resolves a physical key press into a `KeyAction` given active modifiers and mode.
pub fn resolve_action(
    spec: &KeySpec,
    mode: CalcMode,
    shift: bool,
    alpha: bool,
) -> KeyAction {
    // Modifier keys always toggle themselves cleanly
    match spec.key_id {
        "KEY_SHIFT" => return KeyAction::ToggleShift,
        "KEY_ALPHA" => return KeyAction::ToggleAlpha,
        "KEY_ON" => return KeyAction::On,
        _ => {}
    }

    // 1. SHIFT layer (yellow print)
    if shift {
        return match spec.key_id {
            "KEY_MENU" => KeyAction::OpenSetup,
            "KEY_9" => KeyAction::OpenReset,
            "KEY_AC" => KeyAction::PowerOff,
            "KEY_STO" => KeyAction::RecallPrompt,
            "KEY_CALC" => KeyAction::SolvePrompt,
            "KEY_INT" => KeyAction::InsertTemplate(TemplateKind::Diff),
            "KEY_X" => KeyAction::InsertTemplate(TemplateKind::Sum),
            "KEY_FRAC" => KeyAction::InsertTemplate(TemplateKind::MixedFrac),
            "KEY_SQRT" => KeyAction::InsertTemplate(TemplateKind::Cbrt),
            "KEY_SQR" => KeyAction::InsertText("³"),
            "KEY_POW" => KeyAction::InsertTemplate(TemplateKind::NthRoot),
            "KEY_LOG_BASE" => KeyAction::InsertTemplate(TemplateKind::Exp10),
            "KEY_LN" => KeyAction::InsertTemplate(TemplateKind::ExpE),
            "KEY_NEG" => KeyAction::InsertText("log("),
            "KEY_DMS" => KeyAction::FactPrime,
            "KEY_INV" => KeyAction::InsertText("!"),
            "KEY_SIN" => KeyAction::InsertText("asin("),
            "KEY_COS" => KeyAction::InsertText("acos("),
            "KEY_TAN" => KeyAction::InsertText("atan("),
            "KEY_ENG" => {
                if mode == CalcMode::Complex {
                    KeyAction::InsertText("∠")
                } else {
                    KeyAction::EngShiftLeft
                }
            }
            "KEY_LPAREN" => KeyAction::InsertTemplate(TemplateKind::Abs),
            "KEY_RPAREN" => KeyAction::InsertText(","),
            "KEY_SD" => KeyAction::MixedImproperToggle,
            "KEY_MPLUS" => KeyAction::MMinus,
            "KEY_7" => KeyAction::OpenConstMenu,
            "KEY_8" => KeyAction::OpenConvMenu,
            "KEY_DEL" => KeyAction::ToggleIns,
            "KEY_MUL" => KeyAction::InsertText("𝑷"),
            "KEY_DIV" => KeyAction::InsertText("𝑪"),
            "KEY_PLUS" => KeyAction::InsertText("Pol("),
            "KEY_MINUS" => KeyAction::InsertText("Rec("),
            "KEY_0" => KeyAction::InsertText("Rnd("),
            "KEY_DOT" => KeyAction::InsertText("Ran#"),
            "KEY_EXP" => KeyAction::InsertText("π"),
            "KEY_ANS" => KeyAction::InsertText("%"),
            "KEY_EQ" => KeyAction::ApproxExecute,
            "KEY_LEFT" => KeyAction::JumpLeft,
            "KEY_RIGHT" => KeyAction::JumpRight,
            "KEY_UP" => KeyAction::Up,
            "KEY_DOWN" => KeyAction::Down,
            _ => KeyAction::InsertText(""),
        };
    }

    // 2. ALPHA layer (red print)
    if alpha {
        return match spec.key_id {
            "KEY_CALC" => KeyAction::InsertText("="),
            "KEY_INT" => KeyAction::InsertText(":"),
            "KEY_X" => KeyAction::InsertTemplate(TemplateKind::Prod),
            "KEY_FRAC" => KeyAction::InsertText("÷R"),
            "KEY_SQRT" => KeyAction::InsertTemplate(TemplateKind::Recurring),
            "KEY_NEG" => KeyAction::InsertVar(VarSlot::A),
            "KEY_DMS" => KeyAction::InsertVar(VarSlot::B),
            "KEY_INV" => KeyAction::InsertVar(VarSlot::C),
            "KEY_SIN" => KeyAction::InsertVar(VarSlot::D),
            "KEY_COS" => KeyAction::InsertVar(VarSlot::E),
            "KEY_TAN" => KeyAction::InsertVar(VarSlot::F),
            "KEY_LPAREN" => KeyAction::InsertVar(VarSlot::X),
            "KEY_RPAREN" => KeyAction::InsertVar(VarSlot::Y),
            "KEY_SD" => KeyAction::InsertVar(VarSlot::Z),
            "KEY_MPLUS" => KeyAction::InsertText("M"),
            "KEY_DEL" => KeyAction::Undo,
            "KEY_MUL" => KeyAction::InsertText("GCD("),
            "KEY_DIV" => KeyAction::InsertText("LCM("),
            "KEY_PLUS" => KeyAction::InsertText("Int("),
            "KEY_MINUS" => KeyAction::InsertText("Intg("),
            "KEY_DOT" => KeyAction::InsertText("RanInt#("),
            "KEY_EXP" => KeyAction::InsertText("e"),
            "KEY_ANS" => KeyAction::InsertText("PreAns"),
            _ => KeyAction::InsertText(""),
        };
    }

    // 3. Base-N blue layer (active directly without SHIFT/ALPHA in Mode 3)
    if mode == CalcMode::BaseN {
        match spec.key_id {
            "KEY_SQR" => return KeyAction::SwitchBaseNRadix(BaseNRadix::Dec),
            "KEY_POW" => return KeyAction::SwitchBaseNRadix(BaseNRadix::Hex),
            "KEY_LOG_BASE" => return KeyAction::SwitchBaseNRadix(BaseNRadix::Bin),
            "KEY_LN" => return KeyAction::SwitchBaseNRadix(BaseNRadix::Oct),
            _ => {}
        }
    }

    // 4. Complex purple layer (`KEY_ENG` -> `i` directly in Mode 2)
    if mode == CalcMode::Complex && spec.key_id == "KEY_ENG" {
        return KeyAction::InsertText("i");
    }

    // 5. Primary (main) layer
    match spec.key_id {
        "KEY_UP" => KeyAction::Up,
        "KEY_DOWN" => KeyAction::Down,
        "KEY_LEFT" => KeyAction::Left,
        "KEY_RIGHT" => KeyAction::Right,
        "KEY_MENU" => KeyAction::OpenMenu,
        "KEY_OPTN" => KeyAction::OpenOptn,
        "KEY_CALC" => KeyAction::CalcPrompt,
        "KEY_INT" => KeyAction::InsertTemplate(TemplateKind::Integrate),
        "KEY_X" => KeyAction::InsertVar(VarSlot::X),
        "KEY_FRAC" => KeyAction::InsertTemplate(TemplateKind::Frac),
        "KEY_SQRT" => KeyAction::InsertTemplate(TemplateKind::Sqrt),
        "KEY_SQR" => KeyAction::InsertText("²"),
        "KEY_POW" => KeyAction::InsertTemplate(TemplateKind::Pow),
        "KEY_LOG_BASE" => KeyAction::InsertTemplate(TemplateKind::LogBase),
        "KEY_LN" => KeyAction::InsertText("ln("),
        "KEY_NEG" => KeyAction::InsertText("−"),
        "KEY_DMS" => KeyAction::InsertText("◦"),
        "KEY_INV" => KeyAction::InsertText("⁻¹"),
        "KEY_SIN" => KeyAction::InsertText("sin("),
        "KEY_COS" => KeyAction::InsertText("cos("),
        "KEY_TAN" => KeyAction::InsertText("tan("),
        "KEY_STO" => KeyAction::ToggleSto,
        "KEY_ENG" => KeyAction::EngShiftRight,
        "KEY_LPAREN" => KeyAction::InsertText("("),
        "KEY_RPAREN" => KeyAction::InsertText(")"),
        "KEY_SD" => KeyAction::SdToggle,
        "KEY_MPLUS" => KeyAction::MPlus,
        "KEY_DEL" => KeyAction::Del,
        "KEY_AC" => KeyAction::Ac,
        "KEY_MUL" => KeyAction::InsertText("×"),
        "KEY_DIV" => KeyAction::InsertText("÷"),
        "KEY_PLUS" => KeyAction::InsertText("+"),
        "KEY_MINUS" => KeyAction::InsertText("-"),
        "KEY_0" => KeyAction::InsertText("0"),
        "KEY_1" => KeyAction::InsertText("1"),
        "KEY_2" => KeyAction::InsertText("2"),
        "KEY_3" => KeyAction::InsertText("3"),
        "KEY_4" => KeyAction::InsertText("4"),
        "KEY_5" => KeyAction::InsertText("5"),
        "KEY_6" => KeyAction::InsertText("6"),
        "KEY_7" => KeyAction::InsertText("7"),
        "KEY_8" => KeyAction::InsertText("8"),
        "KEY_9" => KeyAction::InsertText("9"),
        "KEY_DOT" => KeyAction::InsertText("."),
        "KEY_EXP" => KeyAction::InsertText(EXPONENT_MARK),
        "KEY_ANS" => KeyAction::InsertText("Ans"),
        "KEY_EQ" => KeyAction::Execute,
        _ => KeyAction::InsertText(""),
    }
}

/// Resolves a key press inside Base-N HEX mode for direct A..F hex digits (`(-)`..`tan`).
pub fn base_n_hex_digit(key_id: &str) -> Option<char> {
    match key_id {
        "KEY_NEG" => Some('A'),
        "KEY_DMS" => Some('B'),
        "KEY_INV" => Some('C'),
        "KEY_SIN" => Some('D'),
        "KEY_COS" => Some('E'),
        "KEY_TAN" => Some('F'),
        _ => None,
    }
}

/// Resolves a `KEY_MENU` shortcut key (`1..9`, `(-)`=A, `°′″`=B, `x⁻¹`=C) into a `CalcMode`.
pub fn menu_shortcut_to_mode(key_id: &str) -> Option<CalcMode> {
    match key_id {
        "KEY_1" => Some(CalcMode::Calculate),
        "KEY_2" => Some(CalcMode::Complex),
        "KEY_3" => Some(CalcMode::BaseN),
        "KEY_4" => Some(CalcMode::Matrix),
        "KEY_5" => Some(CalcMode::Vector),
        "KEY_6" => Some(CalcMode::Statistics),
        "KEY_7" => Some(CalcMode::Distribution),
        "KEY_8" => Some(CalcMode::Table),
        "KEY_9" => Some(CalcMode::Equation),
        "KEY_NEG" => Some(CalcMode::Inequality),
        "KEY_DMS" => Some(CalcMode::Verify),
        "KEY_INV" => Some(CalcMode::Ratio),
        _ => None,
    }
}

/// Resolves a digit key `KEY_0..KEY_9` to `0..=9`.
pub fn digit_key_value(key_id: &str) -> Option<u8> {
    match key_id {
        "KEY_0" => Some(0),
        "KEY_1" => Some(1),
        "KEY_2" => Some(2),
        "KEY_3" => Some(3),
        "KEY_4" => Some(4),
        "KEY_5" => Some(5),
        "KEY_6" => Some(6),
        "KEY_7" => Some(7),
        "KEY_8" => Some(8),
        "KEY_9" => Some(9),
        _ => None,
    }
}
