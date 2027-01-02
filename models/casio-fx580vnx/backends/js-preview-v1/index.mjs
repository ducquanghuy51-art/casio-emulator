/**
 * Plugin: casio-fx580vnx/backend/js-preview-v1
 *
 * Fallback for hosts that block WebAssembly: plain JavaScript, no eval, no Function, no WASM.
 * Calculate mode only, in LineI/LineO, where every key types one symbol and nothing depends on the
 * 2D templates. A key or a calculation outside that shows `Not Supported`; it is never skipped, so a
 * result on the screen always belongs to the keys that were pressed.
 * `packages/composer/test/js-preview-vs-wasm.test.mjs` compares it with the Rust engine.
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";
import { CalcError, NotSupported, ZERO, evaluate, resultForms } from "./calculator.mjs";

export const PLUGIN_ID = "casio-fx580vnx/backend/js-preview-v1";
export const MODEL_ID = "casio-fx580vnx";
export const CONTRACT = CONTRACT_VERSION;
export const NOT_SUPPORTED = "Not Supported";

/** SETUP → Input/Output → LineI/LineO, which another engine needs to replay keys typed here. */
const LINE_INPUT = ["KEY_SHIFT", "KEY_MENU", "KEY_1", "KEY_3"];

/** What each key types, in the spelling of the Rust engine. A key that is not here is refused. */
const TYPED = {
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
    KEY_FRAC: "⌟",
    KEY_SQRT: "√(",
    KEY_SQR: "²",
    KEY_POW: "^(",
    KEY_INV: "⁻¹",
    KEY_LN: "ln(",
    KEY_SIN: "sin(",
    KEY_COS: "cos(",
    KEY_TAN: "tan(",
    KEY_EXP: "ᴇ",
    KEY_ANS: "Ans",
  },
  shift: {
    KEY_SQRT: "∛(",
    KEY_SQR: "³",
    KEY_LOG_BASE: "⏨^(",
    KEY_LN: "e^(",
    KEY_NEG: "log(",
    KEY_INV: "!",
    KEY_SIN: "asin(",
    KEY_COS: "acos(",
    KEY_TAN: "atan(",
    KEY_LPAREN: "Abs(",
    KEY_MUL: "𝑷",
    KEY_DIV: "𝑪",
    KEY_EXP: "π",
    KEY_ANS: "%",
  },
  alpha: { KEY_EXP: "e" },
};

/** After a result these go on from `Ans`; anything else starts a new line. */
const CONTINUES_ANS = new Set(["+", "-", "×", "÷", "²", "³", "⁻¹", "^(", "⌟"]);

/** Same limits as the Rust engine. Every key of LineI takes one byte. */
const LINE_BYTES = 199;
const LOW_BYTES = 10;

const MENU_ORDER = "123456789ABC";
const MENU_KEYS = { KEY_NEG: "A", KEY_DMS: "B", KEY_INV: "C" };
const MENU_STEPS = { KEY_RIGHT: 1, KEY_LEFT: 11, KEY_DOWN: 4, KEY_UP: 8 };

/** The SETUP lists this engine can use, and what their items do. */
const LISTS = {
  setup: {
    screen: "SetupMenu",
    rows: ["1:Input/Output", "2:Angle Unit", "3:Number Format", "4:Engineer Symbol"],
    choose: { KEY_1: { list: "format" }, KEY_2: { list: "angle" } },
  },
  format: {
    screen: "SetupSubMenu",
    rows: ["1:MathI/MathO", "2:MathI/DecimalO", "3:LineI/LineO", "4:LineI/DecimalO"],
    choose: { KEY_3: {} },
  },
  angle: {
    screen: "SetupSubMenu",
    rows: ["1:Degree", "2:Radian", "3:Gradian"],
    choose: { KEY_1: { unit: "DEG" }, KEY_2: { unit: "RAD" }, KEY_3: { unit: "GRA" } },
  },
};

const initialState = () => ({
  /** "line", "menu", "list" or "error" */
  screen: "line",
  list: null,
  error: null,
  /** What each key typed, and the caret between two of them. */
  line: [],
  caret: 0,
  /** Forms of the result on the screen, or null while a line is being typed. */
  forms: null,
  form: 0,
  ans: ZERO,
  unit: "DEG",
  layer: "main",
  menuIndex: 0,
  history: [],
});

/** Keeps two typed parts apart that would read as something else. */
const INVISIBLE_TIMES = "\u2062";

/** Same spelling as the Rust engine: `E` after a number is its exponent. */
function lineText(line) {
  let text = "";
  for (const typed of line) {
    const afterNumber = /[\d.]$/.test(text);
    if (typed === "ᴇ") text += afterNumber ? "E" : typed;
    else if ((typed === "e" && afterNumber) || (typed === "(" && /\.\d*$/.test(text))) text += INVISIBLE_TIMES + typed;
    else text += typed;
  }
  return text;
}

/** Value of a displayed result, to compare two engines: `-4/3`, `0.(3)`, `1.5×10^12`. */
function displayedValue(text) {
  const plain = String(text).replace(/\((\d+)\)$/, (_, period) => period.repeat(Math.ceil(16 / period.length)));
  const match = plain.match(/^(-?[\d.]+)(?:\/(\d+)|×10\^(-?\d+))?$/);
  return match ? (Number(match[1]) / Number(match[2] ?? 1)) * 10 ** Number(match[3] ?? 0) : NaN;
}

function showsTheSame(frame, other) {
  if (frame.screen !== "NormalInput" || other.screen !== "NormalInput") return false;
  if (Boolean(other.showingResult) !== frame.showingResult) return false;
  if (!frame.showingResult) return other.inputLine === frame.inputLine;
  const [a, b] = [displayedValue(frame.display), displayedValue(other.display)];
  return Math.abs(a - b) <= 1e-9 * Math.abs(b);
}

export function createBackend() {
  let state = initialState();
  let disposed = false;

  const assertAlive = () => {
    if (disposed) throw new Error(`${PLUGIN_ID} has been disposed`);
  };

  function frame() {
    const indicators = [`IND_${state.unit}`];
    if (state.layer === "shift") indicators.push("IND_SHIFT");
    if (state.layer === "alpha") indicators.push("IND_ALPHA");
    const common = { mode: "Calculate", modeCode: "1", ioFormat: "LineI/LineO", indicators, error: null };

    if (state.screen === "menu") {
      return {
        ...common,
        screen: "MainMenu",
        inputLine: "",
        selectedIndex: state.menuIndex,
        view: { kind: "menu", selected: MENU_ORDER[state.menuIndex] },
        display: null,
        outputLines: [],
      };
    }
    if (state.screen === "list") {
      const { screen, rows } = LISTS[state.list];
      return {
        ...common,
        screen,
        inputLine: "SETUP",
        display: null,
        outputLines: rows,
        view: { kind: "list", rows: rows.map((row) => [row]), columns: 1, page: 0, pages: 1 },
      };
    }

    const inputLine = lineText(state.line);
    if (state.screen === "error") {
      return {
        ...common,
        screen: "ErrorScreen",
        inputLine,
        errorCode: state.error,
        error: { code: state.error, actions: ["[AC]:Cancel", ...(state.refusedOn ? [] : ["[◀][▶]:Goto"])] },
        display: state.error,
        outputLines: [],
      };
    }
    const display = state.forms?.[state.form] ?? "0";
    return {
      ...common,
      screen: "NormalInput",
      inputLine,
      cursorIndex: Array.from(lineText(state.line.slice(0, state.caret))).length,
      overwrite: false,
      lineNearlyFull: state.line.length >= LINE_BYTES - LOW_BYTES,
      showingResult: state.forms !== null,
      display,
      outputLines: state.forms ? [display] : [],
      baseNRadix: null,
    };
  }

  function clearLine() {
    Object.assign(state, { screen: "line", list: null, error: null, line: [], caret: 0, forms: null, form: 0 });
  }

  function showError(code) {
    state.error = code;
    state.screen = "error";
  }

  function execute(approximate) {
    try {
      if (state.line.length === 0) throw new CalcError("Syntax ERROR");
      const value = evaluate(state.line, state.ans, state.unit);
      const forms = resultForms(value);
      Object.assign(state, { ans: value, forms, form: approximate ? forms.length - 1 : 0 });
    } catch (error) {
      if (error instanceof NotSupported) return false;
      if (!(error instanceof CalcError)) throw error;
      state.forms = null;
      showError(error.message);
    }
    return true;
  }

  function type(text) {
    if (state.forms) {
      state.line = CONTINUES_ANS.has(text) ? ["Ans"] : [];
      state.caret = state.line.length;
      state.forms = null;
    }
    if (state.line.length >= LINE_BYTES) return;
    state.line.splice(state.caret, 0, text);
    state.caret += 1;
  }

  function moveCaret(key) {
    if (state.forms) {
      state.forms = null;
      state.caret = key === "KEY_LEFT" ? state.line.length : 0;
    } else {
      // From either end of the line the caret goes on at the other one
      const places = state.line.length + 1;
      state.caret = (state.caret + (key === "KEY_LEFT" ? places - 1 : 1)) % places;
    }
  }

  function pressInMenu(key) {
    if (key in MENU_STEPS) {
      state.menuIndex = (state.menuIndex + MENU_STEPS[key]) % 12;
      return true;
    }
    const digit = key.match(/^KEY_([1-9])$/)?.[1];
    const mode = key === "KEY_EQ" ? MENU_ORDER[state.menuIndex] : digit ?? MENU_KEYS[key];
    if (mode !== "1") return false;
    clearLine();
    return true;
  }

  function pressInList(key) {
    const item = LISTS[state.list].choose[key];
    if (!item) return false;
    if (item.unit) state.unit = item.unit;
    state.list = item.list ?? null;
    state.screen = item.list ? "list" : "line";
    return true;
  }

  /** Carries out one key. False when this engine has nothing to do the same as the calculator. */
  function press(key, layer) {
    if (key === "KEY_ON" || key === "KEY_AC") {
      clearLine();
      return true;
    }
    if (key === "KEY_MENU") {
      if (layer === "alpha") return false;
      if (layer === "shift") Object.assign(state, { screen: "list", list: "setup" });
      else Object.assign(state, { screen: "menu", list: null, menuIndex: 0 });
      return true;
    }
    if (state.screen === "menu") return pressInMenu(key);
    if (state.screen === "list") return pressInList(key);

    const typed = TYPED[layer][key];
    if (typed) {
      type(typed);
      return true;
    }
    if (layer === "alpha") return false;
    if (key === "KEY_EQ") return execute(layer === "shift");
    if (layer === "shift") return false;
    if (key === "KEY_LEFT" || key === "KEY_RIGHT") {
      moveCaret(key);
      return true;
    }
    if (key === "KEY_DEL") {
      state.forms = null;
      if (state.caret > 0) state.line.splice((state.caret -= 1), 1);
      return true;
    }
    if (key === "KEY_SD") {
      if (state.forms) state.form = (state.form + 1) % state.forms.length;
      return state.forms !== null;
    }
    return false;
  }

  /** Shows that the key has no effect here. The state before it stays for another engine to take. */
  function refuse(before) {
    state = { ...before, screen: "error", error: NOT_SUPPORTED, layer: "main", refusedOn: before };
  }

  function pressKey(key) {
    if (state.screen === "error") {
      if (key === "KEY_ON" || key === "KEY_AC") {
        clearLine();
        state.refusedOn = undefined;
      } else if (state.refusedOn || (key !== "KEY_LEFT" && key !== "KEY_RIGHT")) {
        // ▶ may be part of what is being typed: `log₂8` must not go on as `8`
        return frame();
      } else {
        Object.assign(state, { screen: "line", error: null, caret: state.line.length });
      }
      state.history.push(key);
      return frame();
    }

    const layer = { KEY_SHIFT: "shift", KEY_ALPHA: "alpha" }[key];
    if (layer) {
      state.layer = state.layer === layer ? "main" : layer;
      return frame();
    }

    const before = { ...state, line: [...state.line], history: [...state.history] };
    const pressed = state.layer;
    state.layer = "main";
    if (!press(key, pressed)) {
      refuse(before);
      return frame();
    }
    if (pressed !== "main") state.history.push(`KEY_${pressed.toUpperCase()}`);
    state.history.push(key);
    return frame();
  }

  return {
    id: PLUGIN_ID,
    modelId: MODEL_ID,

    pressKey(keyId) {
      assertAlive();
      return pressKey(keyId);
    },

    setMode(nextModeCode) {
      assertAlive();
      clearLine();
      if (String(nextModeCode) !== "1") refuse({ ...state });
      return frame();
    },

    getFrame() {
      assertAlive();
      return frame();
    },

    exportState() {
      assertAlive();
      const { refusedOn, ...own } = state;
      return {
        modelId: MODEL_ID,
        sourceBackend: PLUGIN_ID,
        modeCode: "1",
        keyHistory: [...LINE_INPUT, ...state.history],
        internal: structuredClone(refusedOn ?? own),
      };
    },

    /**
     * Another engine's state arrives as its keys. They count only when replaying them here needs no
     * refused key and ends on the same screen; otherwise this engine starts empty and says so.
     */
    importState(snapshot) {
      assertAlive();
      if (!snapshot || typeof snapshot !== "object") return;
      state = initialState();
      if (snapshot.sourceBackend === PLUGIN_ID && snapshot.internal) {
        state = structuredClone(snapshot.internal);
        return;
      }
      const keys = Array.isArray(snapshot.keyHistory) ? snapshot.keyHistory : [];
      let same = String(snapshot.modeCode ?? "1") === "1";
      for (const key of keys) {
        if (!same) break;
        pressKey(key);
        same = state.error !== NOT_SUPPORTED;
      }
      if (same && snapshot.lastFrame) same = showsTheSame(frame(), snapshot.lastFrame);
      if (same) return;
      state = initialState();
      refuse(state);
    },

    resetAll() {
      assertAlive();
      state = initialState();
      return frame();
    },

    dispose() {
      disposed = true;
    },
  };
}

export default createBackend;
