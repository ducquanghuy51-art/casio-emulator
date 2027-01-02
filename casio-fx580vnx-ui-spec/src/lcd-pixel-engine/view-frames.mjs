/**
 * Maps the `view` of an engine frame (DES-006 Q1) to the frame of the renderer that draws it.
 * `view` says what is on the screen; this file says where it goes. No text is parsed here.
 */

import { ITALIC_VARIABLES, inputLineToMath2d, modeSymbols, resultToMath2d } from "./linear-math2d.mjs";

/** Left edge of each column, by character size and number of columns. */
const COLUMN_X = {
  full: { 1: [0], 2: [0, 99], 3: [0, 66, 132] },
  small: { 1: [1], 2: [1, 97], 3: [2, 62, 122] },
};
/** The relation signs of Verify sit one character closer together. */
const VERIFY_COLUMN_X = [0, 88];

/** Menus show no status symbols except a pending SHIFT or ALPHA. */
const menuIndicators = ({ indicators }) =>
  (indicators ?? []).filter((id) => id === "IND_SHIFT" || id === "IND_ALPHA");

function listFrame(view, frame) {
  const columnX =
    frame.mode === "Verify" && view.columns === 2
      ? VERIFY_COLUMN_X
      : COLUMN_X[view.small ? "small" : "full"][view.columns];
  return {
    screen: "ListMenu",
    font: view.small ? "compact" : "primary",
    rows: view.rows.map((cells) => cells.map((text, c) => ({ text, x: columnX[c] }))),
    inlinePrompt: view.prompt,
    pageIndex: view.page,
    totalPages: view.pages,
    canGoBack: view.canGoBack,
    indicators: menuIndicators(frame),
  };
}

const DIALOG_SCREENS = { confirm: "ResetConfirm", done: "ResetDone" };

function dialogFrame(view, frame) {
  return {
    screen: view.name === "contrast" ? "Contrast" : DIALOG_SCREENS[view.step],
    resetTarget: view.target,
    indicators: menuIndicators(frame),
  };
}

// ---- Cells -------------------------------------------------------------------------------------

/** Bottom line: text being typed, else the highlighted value in full. */
const bottomLine = (view, frame) => ({
  activeValue: view.value,
  typingText: view.typing,
  typingCursor: caret(view, frame),
  lineNearlyFull: frame.lineNearlyFull,
});

/** Caret position, or null in the dark half of its blinking. */
const caret = (view, frame) => (frame.cursorVisible === false ? null : view.cursor ?? null);

const VISIBLE_COLUMNS = 3;
/** Sign in front of a coefficient, per visible column. */
const SIGN_X = [10, 65, 127];
const SUFFIX_X = [52, 114, 176];

/** Coefficient at visible column `v`. Only one that follows another shows a "+". */
function coefficient(value, v, { first, suffix }) {
  const negative = value.startsWith("-");
  return {
    value: negative ? value.slice(1) : value,
    sign: negative || !first ? { x: SIGN_X[v], text: negative ? "−" : "+" } : null,
    suffix,
  };
}

const UNKNOWNS = ["x", "y", "z", "t"];
/** The glyphs of y and z start a column further right. */
const UNKNOWN_DX = { y: -1, z: -1 };

function simulFrame(view, frame) {
  const count = view.cells.length;
  const first = Math.max(0, view.col - VISIBLE_COLUMNS + 1);
  const cell = (value, v) => {
    const c = first + v;
    const suffix = [];
    if (c < count) suffix.push({ x: SUFFIX_X[v] + (UNKNOWN_DX[UNKNOWNS[c]] ?? 0), text: UNKNOWNS[c] });
    if (c === count - 1 && v < VISIBLE_COLUMNS - 1) suffix.push({ x: SUFFIX_X[v] + 7, text: "=" });
    return coefficient(value, v, { first: c === 0 || c === count, suffix });
  };
  return {
    screen: "SimulGrid",
    rows: view.cells.map((cells) => cells.slice(first, first + VISIBLE_COLUMNS).map(cell)),
    showBrace: first === 0,
    activeRow: view.row,
    activeCol: view.col - first,
    ...bottomLine(view, frame),
    indicators: frame.indicators,
  };
}

const POWERS = ["", "x", "x²", "x³", "x⁴"];
/** Relation sign and its "0" after the last coefficient, by visible column. */
const RELATION_X = [[65, 75], [127, 137], [178, 186]];

function polyFrame(view, frame) {
  const relation = view.labels[0];
  const count = view.cells.flat().length;
  const cell = (value, r, v) => {
    const index = r * VISIBLE_COLUMNS + v;
    const [relationX, zeroX] = RELATION_X[v];
    const last = index === count - 1;
    const suffix = last && relation
      ? [{ x: relationX, text: relation }, { x: zeroX, text: "0" }]
      : POWERS[count - 1 - index];
    return coefficient(value, v, { first: index === 0, suffix });
  };
  return {
    screen: "PolyEditor",
    template: relation ? `${view.title}${relation}0` : view.title,
    coeffRows: view.cells.map((cells, r) => ({ cols: cells.map((value, v) => cell(value, r, v)) })),
    activeRow: view.row,
    activeCol: view.col,
    ...bottomLine(view, frame),
    indicators: frame.indicators,
  };
}

const matrixFrame = (view, frame) => ({
  screen: "MatrixEditor",
  title: view.title,
  cells: view.cells,
  activeRow: view.row,
  activeCol: view.col,
  ...bottomLine(view, frame),
  indicators: frame.indicators,
});

const tableFrame = (view, frame) => ({
  screen: "TableGrid",
  headers: view.labels,
  sideLines: view.title ? view.title.split(" ") : [],
  rows: view.cells,
  startRowNum: view.start + 1,
  activeRow: view.row,
  activeCol: view.col,
  ...bottomLine(view, frame),
  indicators: frame.indicators,
});

const FORM_LABEL_WIDTH = 5;

/** A value being typed stands in the place of the old one. */
const formFrame = (view, frame) => ({
  screen: "ParamForm",
  title: view.title,
  fields: view.cells.map(([value], i) => {
    const typed = i === view.row ? view.typing : undefined;
    return [` ${view.labels[i].padEnd(FORM_LABEL_WIDTH)}:`, typed ?? value];
  }),
  activeIndex: view.row,
  cursor: caret(view, frame),
  lineNearlyFull: frame.lineNearlyFull,
  indicators: frame.indicators,
});

const ratioFrame = (view, frame) => ({
  screen: "RatioEditor",
  variant: view.title,
  cells: view.cells[0],
  activeIndex: view.col,
  ...bottomLine(view, frame),
  indicators: frame.indicators,
});

// ---- Prompts and results -----------------------------------------------------------------------

/** Expression at the top, in 2D when the MATH symbol is on. */
function expressionFields(text, frame) {
  const expression = modeSymbols(text, frame.mode);
  return frame.indicators?.includes("IND_MATH")
    ? { math2d: inputLineToMath2d(expression) }
    : { inputLine: expression };
}

const variable = (name) => ITALIC_VARIABLES[name] ?? name;

const promptFrame = (view, frame) => ({
  screen: "CalcPrompt",
  ...expressionFields(view.expression, frame),
  calcPrompt: {
    varName: variable(view.name),
    value: modeSymbols(view.value, frame.mode),
    cursor: caret(view, frame),
    block: frame.lineNearlyFull,
  },
  indicators: frame.indicators,
});

const solvedFrame = (view, frame) => ({
  screen: "SolveResult",
  ...expressionFields(view.expression, frame),
  solveResult: { varName: variable(view.name), value: view.value, residual: view.residual },
  indicators: frame.indicators,
});

const resultFrame = (view, frame) => ({
  screen: "EquationResult",
  headerLines: view.heading,
  resultMath2d: resultToMath2d(view.text),
  resultPan: view.pan,
  indicators: frame.indicators,
});

/** Regression: the formula above its coefficients. Otherwise labels and values are two columns. */
const VALUE_COLUMNS = {
  plain: { labelX: 37, eqX: 79 },
  formula: { headingX: 37, labelX: 67, eqX: 73 },
  bounds: { headingX: 1, labelX: 1, eqX: 7, valuesRight: true },
};

const valuesFrame = (view, frame) => ({
  screen: "StatCalcResults",
  // No 𝑒 in the small font
  heading: view.heading?.replace("𝑒", "e"),
  // The atlas has x̄ of the small font under one code point
  rows: view.rows.map(([label, value]) => ({ label: label.replace("x̄", "ẋ"), value })),
  pageIndex: view.page,
  totalPages: view.pages,
  ...VALUE_COLUMNS[view.layout],
  // Statistics are left with ◀ and scroll by their bar
  indicators: view.layout === "bounds" ? frame.indicators : [...menuIndicators(frame), "IND_SCROLL_LEFT"],
});

const MAPPERS = {
  menu: (view, frame) => ({ screen: "MainMenu", modeCode: view.selected, indicators: menuIndicators(frame) }),
  list: listFrame,
  dialog: dialogFrame,
  recall: (view, frame) => ({ screen: "RecallTable", recallVars: view.vars, indicators: menuIndicators(frame) }),
  simul: simulFrame,
  poly: polyFrame,
  matrix: matrixFrame,
  table: tableFrame,
  form: formFrame,
  ratio: ratioFrame,
  prompt: promptFrame,
  solved: solvedFrame,
  result: resultFrame,
  values: valuesFrame,
};

/** Renderer frame for `frame.view`, or null when the view is plain input or not known here. */
export function frameFromView(frame) {
  const map = MAPPERS[frame.view?.kind];
  return map ? map(frame.view, frame) : null;
}
