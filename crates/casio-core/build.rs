use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Minimal self-contained RFC 8259 JSON value for compile-time SSOT codegen (0 external crates).
#[derive(Debug, Clone)]
enum JVal {
    Null,
    Bool,
    Num(String),
    Str(String),
    Arr(Vec<JVal>),
    Obj(BTreeMap<String, JVal>),
}

impl JVal {
    fn as_obj(&self) -> &BTreeMap<String, JVal> {
        match self {
            JVal::Obj(m) => m,
            other => panic!("Expected JSON object, found {other:?}"),
        }
    }

    fn as_arr(&self) -> &[JVal] {
        match self {
            JVal::Arr(a) => a,
            other => panic!("Expected JSON array, found {other:?}"),
        }
    }

    fn as_str(&self) -> &str {
        match self {
            JVal::Str(s) => s,
            other => panic!("Expected JSON string, found {other:?}"),
        }
    }

    fn as_opt_str(&self) -> Option<&str> {
        match self {
            JVal::Null => None,
            JVal::Str(s) => Some(s),
            other => panic!("Expected JSON string or null, found {other:?}"),
        }
    }

    fn as_u8(&self) -> u8 {
        match self {
            JVal::Num(n) => n.parse::<u8>().expect("valid u8"),
            other => panic!("Expected JSON u8, found {other:?}"),
        }
    }

    fn as_usize(&self) -> usize {
        match self {
            JVal::Num(n) => n.parse::<usize>().expect("valid usize"),
            other => panic!("Expected JSON usize, found {other:?}"),
        }
    }

    fn as_num_str(&self) -> &str {
        match self {
            JVal::Num(n) => n,
            JVal::Str(s) => s,
            other => panic!("Expected JSON number/string, found {other:?}"),
        }
    }

    fn get(&self, key: &str) -> &JVal {
        self.as_obj()
            .get(key)
            .unwrap_or_else(|| panic!("Missing JSON key '{key}'"))
    }

    fn get_opt(&self, key: &str) -> Option<&JVal> {
        self.as_obj().get(key)
    }
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            bytes: input.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b' ' | b'\t' | b'\r' | b'\n' => self.pos += 1,
                _ => break,
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_val(&mut self) -> JVal {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_obj(),
            Some(b'[') => self.parse_arr(),
            Some(b'"') => JVal::Str(self.parse_str()),
            Some(b't') => {
                assert!(self.bytes[self.pos..].starts_with(b"true"));
                self.pos += 4;
                JVal::Bool
            }
            Some(b'f') => {
                assert!(self.bytes[self.pos..].starts_with(b"false"));
                self.pos += 5;
                JVal::Bool
            }
            Some(b'n') => {
                assert!(self.bytes[self.pos..].starts_with(b"null"));
                self.pos += 4;
                JVal::Null
            }
            Some(b'-' | b'0'..=b'9') => self.parse_num(),
            other => panic!("Unexpected byte {other:?} at pos {}", self.pos),
        }
    }

    fn parse_obj(&mut self) -> JVal {
        self.pos += 1; // '{'
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return JVal::Obj(map);
        }
        loop {
            self.skip_ws();
            let key = self.parse_str();
            self.skip_ws();
            assert_eq!(self.peek(), Some(b':'), "Expected ':' at {}", self.pos);
            self.pos += 1;
            let val = self.parse_val();
            map.insert(key, val);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    break;
                }
                other => panic!("Expected ',' or '}}' at {}, found {other:?}", self.pos),
            }
        }
        JVal::Obj(map)
    }

    fn parse_arr(&mut self) -> JVal {
        self.pos += 1; // '['
        let mut out = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return JVal::Arr(out);
        }
        loop {
            out.push(self.parse_val());
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    break;
                }
                other => panic!("Expected ',' or ']' at {}, found {other:?}", self.pos),
            }
        }
        JVal::Arr(out)
    }

    fn parse_str(&mut self) -> String {
        assert_eq!(self.peek(), Some(b'"'));
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            if b == b'"' {
                self.pos += 1;
                return out;
            }
            if b == b'\\' {
                self.pos += 1;
                let esc = self.bytes[self.pos];
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000C}'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4])
                            .expect("utf8 hex");
                        let code = u32::from_str_radix(hex, 16).expect("valid hex");
                        self.pos += 4;
                        out.push(char::from_u32(code).expect("valid unicode scalar"));
                    }
                    other => panic!("Invalid escape \\{}", other as char),
                }
            } else {
                let rest = std::str::from_utf8(&self.bytes[self.pos..]).expect("valid utf8");
                let ch = rest.chars().next().expect("non-empty char");
                out.push(ch);
                self.pos += ch.len_utf8();
            }
        }
        panic!("Unterminated JSON string");
    }

    fn parse_num(&mut self) -> JVal {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.pos += 1;
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos]).expect("ascii num");
        JVal::Num(s.to_string())
    }
}

fn read_json(path: &Path) -> JVal {
    println!("cargo:rerun-if-changed={}", path.display());
    let content = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("Failed to read SSOT file {}: {e}", path.display()));
    let mut p = Parser::new(&content);
    let val = p.parse_val();
    p.skip_ws();
    assert_eq!(
        p.pos,
        p.bytes.len(),
        "Trailing characters in JSON file {}",
        path.display()
    );
    val
}

fn quote(s: &str) -> String {
    format!("{s:?}")
}

fn quote_opt(s: Option<&str>) -> String {
    match s {
        Some(v) => format!("Some({v:?})"),
        None => "None".to_string(),
    }
}

fn layer_action(layers: &JVal, field: &str) -> Option<String> {
    match layers.get_opt(field) {
        None | Some(JVal::Null) => None,
        Some(obj) => Some(obj.get("action").as_str().to_string()),
    }
}

fn is_hw_check(item: &JVal) -> bool {
    item.get("verification").get("status").as_str() == "NEEDS_HARDWARE_CHECK"
}

/// `STAT_SELECT_TYPE` -> `StatSelectType`, so a misspelt id in the JSON fails to compile.
fn variant(id: &str) -> String {
    id.split('_')
        .map(|w| w[..1].to_string() + &w[1..].to_lowercase())
        .collect()
}

/// Text shown on the LCD: `lcd` when the plain label cannot spell it, else `fallback`.
fn lcd_text<'a>(item: &'a JVal, fallback: &str) -> &'a str {
    item.get_opt("lcd").unwrap_or_else(|| item.get(fallback)).as_str()
}

/// One `MenuSpec` literal from the `pages` of an `OPTN` context or submenu.
fn menu_spec(title: &str, pages: &JVal, submenus: &BTreeMap<String, JVal>) -> String {
    let mut out = format!("MenuSpec {{ title: {}, pages: &[", quote(title));
    for page in pages.as_arr() {
        let items = page.get("items").as_arr();
        let rows: Vec<usize> = match page.get_opt("rows") {
            Some(r) => r.as_arr().iter().map(JVal::as_usize).collect(),
            None => vec![1; items.len()],
        };
        assert_eq!(rows.iter().sum::<usize>(), items.len(), "rows of '{title}' must cover every item");
        assert!(rows.len() <= 4, "'{title}' has more rows than the LCD");
        out.push_str(&format!("MenuPage {{ rows: &{rows:?}, items: &["));
        for item in items {
            let text = |key| item.get_opt(key).map(JVal::as_str);
            let choice = match (text("token"), text("submenu"), text("action")) {
                (Some(t), None, None) => format!("MenuChoice::Token({})", quote(t)),
                (None, Some(id), None) => {
                    assert!(submenus.contains_key(id), "unknown OPTN submenu '{id}'");
                    format!("MenuChoice::Submenu(&SUBMENU_{id})")
                }
                (None, None, Some(a)) => format!("MenuChoice::Action(MenuAction::{})", variant(a)),
                _ => panic!("'{title}': an item needs exactly one of token, submenu, action"),
            };
            out.push_str(&format!(
                "MenuItem {{ label: {}, choice: {choice} }}, ",
                quote(lcd_text(item, "label_en")),
            ));
        }
        out.push_str("] }, ");
    }
    out.push_str("] }");
    out
}

fn parse_rational(s: &str) -> (i64, i64) {
    let mut parts = s.split('/');
    let num = parts
        .next()
        .expect("numerator")
        .trim()
        .parse::<i64>()
        .expect("valid i64 num");
    let den = parts
        .next()
        .expect("denominator")
        .trim()
        .parse::<i64>()
        .expect("valid i64 den");
    assert!(parts.next().is_none() && den > 0);
    (num, den)
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let ssot_dir = manifest_dir.join("../../casio-fx580vnx-kb/02-core-data");

    let keymap = read_json(&ssot_dir.join("keymap.json"));
    let modes = read_json(&ssot_dir.join("modes-index.json"));
    let const_units = read_json(&ssot_dir.join("constants-and-units.json"));
    let errors = read_json(&ssot_dir.join("error-codes.json"));
    let indicators = read_json(&ssot_dir.join("status-indicators.json"));
    let setup = read_json(&ssot_dir.join("setup-menu.json"));
    let optn = read_json(&ssot_dir.join("optn-menus.json"));

    // Compile-time SSOT hardware-lock invariants for Casio fx-580VN X
    let key_items = keymap.get("keys").as_arr();
    assert_eq!(keymap.get("total_keys").as_usize(), 50);
    assert_eq!(key_items.len(), 50, "Casio fx-580VN X must have 50 physical keys");

    let mode_items = modes.get("modes").as_arr();
    assert_eq!(modes.get("total_modes").as_usize(), 12);
    assert_eq!(mode_items.len(), 12, "Casio fx-580VN X must have exactly 12 MENU modes");

    let sc_obj = const_units.get("scientific_constants");
    let sc_items = sc_obj.get("items").as_arr();
    assert_eq!(sc_obj.get("total_count").as_usize(), 47);
    assert_eq!(sc_items.len(), 47, "Must have 47 CODATA 2014 scientific constants");

    let mc_obj = const_units.get("metric_conversions");
    let mc_items = mc_obj.get("items").as_arr();
    assert_eq!(mc_obj.get("total_count").as_usize(), 40);
    assert_eq!(mc_items.len(), 40, "Must have 40 NIST SP 811 metric conversions");

    let err_items = errors.get("errors").as_arr();
    assert_eq!(errors.get("total_errors").as_usize(), 10);
    assert_eq!(err_items.len(), 10, "Must have 10 official Casio error codes");

    let ind_items = indicators.get("indicators").as_arr();
    assert_eq!(indicators.get("total_indicators").as_usize(), 17);
    assert_eq!(ind_items.len(), 17, "Must have 17 official LCD status indicators");

    let setup_pages = setup.get("pages").as_arr();
    assert_eq!(setup_pages.len(), 4, "SETUP menu must have 4 pages");
    let setup_item_count: usize = setup_pages
        .iter()
        .map(|p| p.get("items").as_arr().len())
        .sum();
    assert_eq!(setup_item_count, 15, "SETUP menu must have 15 total options (including Contrast)");

    let optn_modes = optn.get("by_mode").as_obj();
    assert_eq!(optn_modes.len(), 12, "OPTN menu map must cover all 12 modes");

    let mut out = String::with_capacity(64 * 1024);
    out.push_str("// AUTO-GENERATED BY crates/casio-core/build.rs FROM casio-fx580vnx-kb/02-core-data/\n");
    out.push_str("// DO NOT EDIT MANUALLY. Edit SSOT JSON files and rebuild.\n\n");

    out.push_str("pub const SSOT_MODEL: &str = \"Casio fx-580VN X\";\n");
    out.push_str(&format!("pub const SETUP_PAGE_COUNT: usize = {};\n", setup_pages.len()));
    out.push_str(&format!("pub const SETUP_ITEM_COUNT: usize = {setup_item_count};\n"));
    out.push_str(&format!("pub const OPTN_MODE_COUNT: usize = {};\n\n", optn_modes.len()));

    // 1. KEYS[50]
    out.push_str("pub const KEYS: [KeySpec; 50] = [\n");
    for (idx, k) in key_items.iter().enumerate() {
        let layers = k.get("layers");
        let main_act = layer_action(layers, "main");
        let shift_act = layer_action(layers, "shift_yellow");
        let alpha_act = layer_action(layers, "alpha_red");
        let cplx_act = layer_action(layers, "complex_purple");
        let base_act = layer_action(layers, "base_n_blue");
        let menu_sc = k.get_opt("menu_shortcut").and_then(|v| v.as_opt_str());
        out.push_str(&format!(
            "    KeySpec {{ enum_code: {idx}, key_id: {}, row: {}, col: {}, zone: {}, label_primary: {}, main_action: {}, shift_action: {}, alpha_action: {}, complex_action: {}, base_n_action: {}, menu_shortcut: {}, needs_hardware_check: {} }},\n",
            quote(k.get("key_id").as_str()),
            k.get("row").as_u8(),
            k.get("col").as_u8(),
            quote(k.get("zone").as_str()),
            quote(k.get("label_primary").as_str()),
            quote_opt(main_act.as_deref()),
            quote_opt(shift_act.as_deref()),
            quote_opt(alpha_act.as_deref()),
            quote_opt(cplx_act.as_deref()),
            quote_opt(base_act.as_deref()),
            quote_opt(menu_sc),
            is_hw_check(k),
        ));
    }
    out.push_str("];\n\n");

    // 2. MODES[12]
    out.push_str("pub const MODES: [ModeSpec; 12] = [\n");
    for m in mode_items {
        out.push_str(&format!(
            "    ModeSpec {{ mode_id: {}, menu_code: {}, shortcut_key_id: {}, grid_row: {}, grid_col: {}, name_en: {}, name_vi: {}, status_indicator: {} }},\n",
            quote(m.get("mode_id").as_str()),
            quote(m.get("menu_code").as_str()),
            quote(m.get("shortcut_key_id").as_str()),
            m.get("grid_row").as_u8(),
            m.get("grid_col").as_u8(),
            quote(m.get("name_en").as_str()),
            quote(m.get("name_vi").as_str()),
            quote_opt(m.get("status_indicator").as_opt_str()),
        ));
    }
    out.push_str("];\n\n");

    // 3. SCIENTIFIC_CONSTANTS[47]
    out.push_str("pub const SCIENTIFIC_CONSTANTS: [ScientificConstant; 47] = [\n");
    for c in sc_items {
        out.push_str(&format!(
            "    ScientificConstant {{ index: {}, category: {}, symbol: {}, lcd: {}, name_en: {}, name_vi: {}, value_str: {}, unit: {} }},\n",
            c.get("index").as_u8(),
            quote(c.get("category").as_str()),
            quote(c.get("symbol").as_str()),
            quote(lcd_text(c, "symbol")),
            quote(c.get("name_en").as_str()),
            quote(c.get("name_vi").as_str()),
            quote(c.get("value").as_num_str()),
            quote(c.get("unit").as_str()),
        ));
    }
    out.push_str("];\n\n");

    // 4. METRIC_CONVERSIONS[40]
    out.push_str("pub const METRIC_CONVERSIONS: [MetricConversion; 40] = [\n");
    for cv in mc_items {
        let kind_str = cv.get("kind").as_str();
        let kind_code = if kind_str == "linear" {
            let factor = cv.get("factor").as_num_str();
            let exact = match cv.get_opt("exact_rational").and_then(|v| v.as_opt_str()) {
                Some(r) => {
                    let (n, d) = parse_rational(r);
                    format!("Some(({n}, {d}))")
                }
                None => "None".to_string(),
            };
            format!("ConversionKind::Linear {{ factor_str: {}, exact_rational: {exact} }}", quote(factor))
        } else {
            let formula = cv.get("formula").as_str();
            format!("ConversionKind::Affine {{ formula: {} }}", quote(formula))
        };
        out.push_str(&format!(
            "    MetricConversion {{ index: {}, category: {}, code: {}, label: {}, kind: {kind_code} }},\n",
            cv.get("index").as_u8(),
            quote(cv.get("category").as_str()),
            quote(cv.get("code").as_str()),
            quote(cv.get("label").as_str()),
        ));
    }
    out.push_str("];\n\n");

    // 5. ERROR_SPECS[10]
    out.push_str("pub const ERROR_SPECS: [ErrorSpec; 10] = [\n");
    for e in err_items {
        out.push_str(&format!(
            "    ErrorSpec {{ code: {}, label_vi: {}, needs_hardware_check: {} }},\n",
            quote(e.get("code").as_str()),
            quote(e.get("vi").as_str()),
            is_hw_check(e),
        ));
    }
    out.push_str("];\n\n");

    // 6. STATUS_INDICATORS[17]
    out.push_str("pub const STATUS_INDICATORS: [StatusIndicatorSpec; 17] = [\n");
    for ind in ind_items {
        out.push_str(&format!(
            "    StatusIndicatorSpec {{ id: {}, symbol: {}, meaning_en: {}, meaning_vi: {} }},\n",
            quote(ind.get("id").as_str()),
            quote(ind.get("symbol").as_str()),
            quote(ind.get("meaning_en").as_str()),
            quote(ind.get("meaning_vi").as_str()),
        ));
    }
    out.push_str("];\n");

    // 7. SETUP menu: 4 pages, items not seen on the calculator are marked `hidden`
    out.push_str("\npub static SETUP_MENU: [&[SetupItem]; 4] = [\n");
    for page in setup_pages {
        out.push_str("    &[\n");
        for item in page.get("items").as_arr() {
            if item.get_opt("hidden").is_some() {
                continue;
            }
            let id = item.get("id").as_str().strip_prefix("SETUP_").expect("SETUP_ prefix");
            out.push_str(&format!(
                "        SetupItem {{ id: SetupId::{}, label: {}, question: {}, options: &[",
                variant(id),
                quote(item.get("label_en").as_str()),
                quote_opt(item.get_opt("question_en").map(JVal::as_str)),
            ));
            for o in item.get("options").as_arr() {
                out.push_str(&format!(
                    "SetupOption {{ label: {}, prompt: {} }}, ",
                    quote(lcd_text(o, "label_en")),
                    quote_opt(o.get_opt("prompt_en").map(JVal::as_str)),
                ));
            }
            out.push_str("] },\n");
        }
        out.push_str("    ],\n");
    }
    out.push_str("];\n\n");

    // 8. OPTN menus
    let submenus = optn.get("submenus").as_obj();
    for (id, sub) in submenus {
        out.push_str(&format!(
            "pub static SUBMENU_{id}: MenuSpec = {};\n",
            menu_spec(sub.get("label_en").as_str(), sub.get("pages"), submenus),
        ));
    }
    out.push_str("pub static OPTN_MENUS: &[(&str, MenuSpec)] = &[\n");
    for (mode_id, mode) in optn_modes {
        for ctx in mode.get("contexts").as_arr() {
            let name = ctx.get("context_name").as_str();
            out.push_str(&format!(
                "    ({}, {}),\n",
                quote(&format!("{mode_id}/{name}")),
                menu_spec("OPTN", ctx.get("pages"), submenus),
            ));
        }
    }
    out.push_str("];\n");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    fs::write(out_dir.join("ssot_generated.rs"), out).expect("write ssot_generated.rs");
}
