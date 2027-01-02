/** What the keys of the fallback engine type, and the lists of SETUP. Anything not here is refused. */

/** What each key types, in the spelling of the Rust engine. */
export const TYPED = {
  main: {
    ...Object.fromEntries(Array.from("0123456789", (digit) => [`KEY_${digit}`, digit])),
    KEY_DOT: ".",
    KEY_PLUS: "+",
    KEY_MINUS: "-",
    KEY_MUL: "×",
    KEY_DIV: "÷",
    KEY_LPAREN: "(",
    KEY_RPAREN: ")",
    KEY_NEG: "−",
    KEY_X: "x",
    KEY_FRAC: "⌟",
    KEY_SQRT: "√(",
    KEY_SQR: "²",
    KEY_POW: "^(",
    KEY_INV: "⁻¹",
    KEY_LOG_BASE: "log(",
    KEY_LN: "ln(",
    KEY_SIN: "sin(",
    KEY_COS: "cos(",
    KEY_TAN: "tan(",
    KEY_EXP: "ᴇ",
    KEY_ANS: "Ans",
  },
  shift: {
    KEY_FRAC: "⌟",
    KEY_SQRT: "∛(",
    KEY_SQR: "³",
    KEY_POW: "ˣ√(",
    KEY_LOG_BASE: "⏨^(",
    KEY_LN: "e^(",
    KEY_NEG: "log(",
    KEY_INV: "!",
    KEY_SIN: "asin(",
    KEY_COS: "acos(",
    KEY_TAN: "atan(",
    KEY_LPAREN: "Abs(",
    KEY_RPAREN: ",",
    KEY_0: "Rnd(",
    KEY_MUL: "𝑷",
    KEY_DIV: "𝑪",
    KEY_EXP: "π",
    KEY_ANS: "%",
  },
  alpha: {
    KEY_NEG: "A",
    KEY_DMS: "B",
    KEY_INV: "C",
    KEY_SIN: "D",
    KEY_COS: "E",
    KEY_TAN: "F",
    KEY_LPAREN: "x",
    KEY_RPAREN: "y",
    KEY_SD: "z",
    KEY_MPLUS: "M",
    KEY_ANS: "PreAns",
    KEY_EXP: "e",
    KEY_MUL: "GCD(",
    KEY_DIV: "LCM(",
    KEY_PLUS: "Int(",
    KEY_MINUS: "Intg(",
  },
};

/** After a result these go on from `Ans`; anything else starts a new line. SHIFT ■⌟□ starts one too. */
export const CONTINUES_ANS = new Set(["+", "-", "×", "÷", "²", "³", "⁻¹", "^("]);

/** Keys that open a template in MathI, where ▶ leaves it. Nothing on a line corresponds to that. */
export const TEMPLATES = new Set(["√(", "∛(", "^(", "ˣ√(", "⏨^(", "e^(", "Abs(", "log("]);

/** These depend on the template or the value before them in MathI. */
export const DIFFERENT_IN_MATHI = new Set([...TEMPLATES, "⌟", "²", "³", "⁻¹"]);

/** The variable that a key names after STO and RECALL. */
export const VARIABLE_OF_KEY = {
  KEY_NEG: "A",
  KEY_DMS: "B",
  KEY_INV: "C",
  KEY_SIN: "D",
  KEY_COS: "E",
  KEY_TAN: "F",
  KEY_LPAREN: "x",
  KEY_X: "x",
  KEY_RPAREN: "y",
  KEY_SD: "z",
  KEY_MPLUS: "M",
};
export const VARIABLES = [..."ABCDEFxyzM"];

/** SETUP → Input/Output → LineI/LineO. */
export const LINE_INPUT = ["KEY_SHIFT", "KEY_MENU", "KEY_1", "KEY_3"];

/** An item is the setting it makes, or a question for a digit. `math` needs the templates of MathI. */
const INPUT_OUTPUT = {
  title: "Input/Output",
  items: [
    { label: "MathI/MathO", math: true, set: { output: "LineO" } },
    { label: "MathI/DecimalO", math: true, set: { output: "DecimalO" } },
    { label: "LineI/LineO", set: { output: "LineO" } },
    { label: "LineI/DecimalO", set: { output: "DecimalO" } },
  ],
};
const ANGLE_UNIT = {
  title: "Angle Unit",
  items: [
    { label: "Degree", set: { unit: "DEG" } },
    { label: "Radian", set: { unit: "RAD" } },
    { label: "Gradian", set: { unit: "GRA" } },
  ],
};
const NUMBER_FORMAT = {
  title: "Number Format",
  items: [
    { label: "Fix", prompt: "Fix:Select 0~9", from: 0, to: 9 },
    { label: "Sci", prompt: "Sci:Select 0~9", from: 0, to: 9 },
    { label: "Norm", prompt: "Norm:Select 1~2", from: 1, to: 2 },
  ],
};
const FRACTION_RESULT = {
  title: "Fraction Result",
  items: [{ label: "ab/c", set: { mixed: true } }, { label: "d/c", set: { mixed: false } }],
};
const RECURRING_DEC = {
  title: "Recurring Dec",
  question: "Recurring Dec?",
  items: [{ label: "On", set: { recurring: true } }, { label: "Off", set: { recurring: false } }],
};
const DECIMAL_MARK = {
  title: "Decimal Mark",
  items: [{ label: "Dot", set: { comma: false } }, { label: "Comma", set: { comma: true } }],
};
const DIGIT_SEPARATOR = {
  title: "Digit Separator",
  question: "Digit Separator?",
  items: [{ label: "On", set: { separator: true } }, { label: "Off", set: { separator: false } }],
};

/** Pages of SETUP. An item without a list of its own is refused when it is chosen. */
export const SETUP_PAGES = [
  [INPUT_OUTPUT, ANGLE_UNIT, NUMBER_FORMAT, { title: "Engineer Symbol" }],
  [FRACTION_RESULT, { title: "Complex" }, { title: "Statistics" }, { title: "Equation/Func" }],
  [{ title: "Table" }, RECURRING_DEC, DECIMAL_MARK, DIGIT_SEPARATOR],
  [{ title: "Language" }, { title: "Contrast" }],
];

export const INITIAL_SETUP = {
  output: "LineO",
  unit: "DEG",
  number: { kind: "Norm", digits: 1 },
  mixed: false,
  recurring: true,
  comma: false,
  separator: false,
};
