/**
 * Maps the `view` of an engine frame (DES-006 Q1) to the frame of the renderer that draws it.
 * `view` says what is on the screen; this file says where it goes. No text is parsed here.
 */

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

const UNKNOWNS = ["x", "y", "z", "t"];
/** Unknown and "+" after each visible column; "=" touches the unknown. */
const UNKNOWN_X = [52, 113, 175];
const PLUS_X = [65, 127];
const VISIBLE_COLUMNS = 3;

function simulFrame(view, frame) {
  const count = view.cells.length;
  const first = Math.max(0, view.col - VISIBLE_COLUMNS + 1);
  const suffix = (v) => {
    const c = first + v;
    const parts = v === 0 && first > 0 ? [{ x: 10, text: "+" }] : [];
    if (c < count) parts.push({ x: UNKNOWN_X[v], text: UNKNOWNS[c] });
    if (c === count - 1) parts.push({ x: UNKNOWN_X[v] + 8, text: "=" });
    else if (c < count && v < PLUS_X.length) parts.push({ x: PLUS_X[v], text: "+" });
    return parts;
  };
  return {
    screen: "SimulGrid",
    rows: view.cells.map((cells) =>
      cells.slice(first, first + VISIBLE_COLUMNS).map((value, v) => ({ value, suffix: suffix(v) }))),
    showBrace: first === 0,
    activeRow: view.row,
    activeCol: view.col - first,
    activeValue: view.cells[view.row][view.col],
    typingText: view.typing,
    typingCursor: frame.cursorVisible ?? true,
    indicators: frame.indicators,
  };
}

const MAPPERS = {
  menu: (view, frame) => ({ screen: "MainMenu", modeCode: view.selected, indicators: menuIndicators(frame) }),
  list: listFrame,
  dialog: dialogFrame,
  recall: (view, frame) => ({ screen: "RecallTable", recallVars: view.vars, indicators: menuIndicators(frame) }),
  simul: simulFrame,
  matrixEditor: (view, frame) => ({
    screen: "MatrixEditor",
    title: `${view.name}=`,
    cells: view.cells,
    activeRow: view.row,
    activeCol: view.col,
    indicators: frame.indicators,
  }),
};

/** Renderer frame for `frame.view`, or null when the view is plain input or not known here. */
export function frameFromView(frame) {
  const map = MAPPERS[frame.view?.kind];
  return map ? map(frame.view, frame) : null;
}
