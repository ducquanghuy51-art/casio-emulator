/**
 * Plugin: casio-fx580vnx/backend/js-preview-v1
 *
 * 100% CSP-safe pure JavaScript scientific calculator backend (ZERO eval, ZERO Function, ZERO WASM).
 * Uses a recursive-descent parser with authentic Casio fx-580VN X DisplayFrame state,
 * 12-mode MENU grid, SHIFT/ALPHA modifiers, S⇔D fraction toggle, and full state export/import.
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";

export const PLUGIN_ID = "casio-fx580vnx/backend/js-preview-v1";
export const MODEL_ID = "casio-fx580vnx";
export const CONTRACT = CONTRACT_VERSION;

const MODES = {
  "1": "Calculate",
  "2": "Complex",
  "3": "Base-N",
  "4": "Matrix",
  "5": "Vector",
  "6": "Statistics",
  "7": "Distribution",
  "8": "Table",
  "9": "Equation/Func",
  "A": "Inequality",
  "B": "Verify",
  "C": "Ratio",
};

const MODE_ORDER = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C"];

function tokenizeExpr(expr) {
  const tokens = [];
  let i = 0;
  const s = expr
    .replace(/×/g, "*")
    .replace(/÷/g, "/")
    .replace(/−/g, "-")
    .replace(/π/g, "pi");

  while (i < s.length) {
    const ch = s[i];
    if (ch === " ") {
      i += 1;
      continue;
    }
    if ((ch >= "0" && ch <= "9") || ch === ".") {
      let start = i;
      while (i < s.length && ((s[i] >= "0" && s[i] <= "9") || s[i] === ".")) i += 1;
      if (i < s.length && (s[i] === "E" || s[i] === "e") && (s[i + 1] === "+" || s[i + 1] === "-" || (s[i + 1] >= "0" && s[i + 1] <= "9"))) {
        i += 1;
        if (s[i] === "+" || s[i] === "-") i += 1;
        while (i < s.length && s[i] >= "0" && s[i] <= "9") i += 1;
      }
      tokens.push({ type: "NUM", value: Number(s.slice(start, i)) });
      continue;
    }
    if (ch === "√") {
      tokens.push({ type: "IDENT", value: "sqrt" });
      i += 1;
      continue;
    }
    if ((ch >= "a" && ch <= "z") || (ch >= "A" && ch <= "Z")) {
      let start = i;
      while (i < s.length && ((s[i] >= "a" && s[i] <= "z") || (s[i] >= "A" && s[i] <= "Z") || s[i] === "⁻" || s[i] === "¹")) {
        i += 1;
      }
      tokens.push({ type: "IDENT", value: s.slice(start, i) });
      continue;
    }
    if ("+-*/^()!".includes(ch)) {
      tokens.push({ type: "OP", value: ch });
      i += 1;
      continue;
    }
    throw new Error("Syntax ERROR");
  }
  return tokens;
}

function evaluatePureExpression(expr, ansValue, angleUnit = "DEG") {
  const tokens = tokenizeExpr(expr);
  if (tokens.length === 0) return 0;
  let pos = 0;

  const peek = () => tokens[pos] || null;
  const consume = () => tokens[pos++];
  const toRad = (v) => (angleUnit === "DEG" ? (v * Math.PI) / 180 : angleUnit === "GRA" ? (v * Math.PI) / 200 : v);
  const fromRad = (v) => (angleUnit === "DEG" ? (v * 180) / Math.PI : angleUnit === "GRA" ? (v * 200) / Math.PI : v);

  function parseAdd() {
    let left = parseMul();
    while (peek()?.type === "OP" && (peek().value === "+" || peek().value === "-")) {
      const op = consume().value;
      const right = parseMul();
      left = op === "+" ? left + right : left - right;
    }
    return left;
  }

  function parseMul() {
    let left = parseUnary();
    while (true) {
      const t = peek();
      if (!t) break;
      if (t.type === "OP" && (t.value === "*" || t.value === "/")) {
        const op = consume().value;
        const right = parseUnary();
        if (op === "/") {
          if (right === 0) throw new Error("Math ERROR");
          left = left / right;
        } else {
          left = left * right;
        }
      } else if (t.type === "IDENT" || (t.type === "OP" && t.value === "(")) {
        // Implicit multiplication (e.g. 2pi, 3(4+5), 2sin(30))
        left = left * parseUnary();
      } else {
        break;
      }
    }
    return left;
  }

  function parseUnary() {
    if (peek()?.type === "OP" && (peek().value === "+" || peek().value === "-")) {
      const op = consume().value;
      const val = parseUnary();
      return op === "-" ? -val : val;
    }
    return parsePow();
  }

  function parsePow() {
    let base = parsePostfix();
    if (peek()?.type === "OP" && peek().value === "^") {
      consume();
      const exp = parseUnary();
      const res = Math.pow(base, exp);
      if (!Number.isFinite(res)) throw new Error("Math ERROR");
      return res;
    }
    return base;
  }

  function parsePostfix() {
    let val = parsePrimary();
    while (peek()?.type === "OP" && peek().value === "!") {
      consume();
      if (val < 0 || !Number.isInteger(val) || val > 170) throw new Error("Math ERROR");
      let f = 1;
      for (let k = 2; k <= val; k += 1) f *= k;
      val = f;
    }
    return val;
  }

  function parsePrimary() {
    const t = peek();
    if (!t) throw new Error("Syntax ERROR");
    if (t.type === "NUM") {
      consume();
      return t.value;
    }
    if (t.type === "OP" && t.value === "(") {
      consume();
      const val = parseAdd();
      if (peek()?.type === "OP" && peek().value === ")") consume();
      return val;
    }
    if (t.type === "IDENT") {
      const name = consume().value;
      if (name === "pi") return Math.PI;
      if (name === "e") return Math.E;
      if (name === "Ans") return ansValue;

      const arg = peek()?.type === "OP" && peek().value === "(" ? parsePrimary() : parseUnary();
      switch (name) {
        case "sqrt":
          if (arg < 0) throw new Error("Math ERROR");
          return Math.sqrt(arg);
        case "sin":
          return Math.sin(toRad(arg));
        case "cos":
          return Math.cos(toRad(arg));
        case "tan": {
          const c = Math.cos(toRad(arg));
          if (Math.abs(c) < 1e-12) throw new Error("Math ERROR");
          return Math.sin(toRad(arg)) / c;
        }
        case "asin":
        case "sin⁻¹":
          if (arg < -1 || arg > 1) throw new Error("Math ERROR");
          return fromRad(Math.asin(arg));
        case "acos":
        case "cos⁻¹":
          if (arg < -1 || arg > 1) throw new Error("Math ERROR");
          return fromRad(Math.acos(arg));
        case "atan":
        case "tan⁻¹":
          return fromRad(Math.atan(arg));
        case "log":
          if (arg <= 0) throw new Error("Math ERROR");
          return Math.log10(arg);
        case "ln":
          if (arg <= 0) throw new Error("Math ERROR");
          return Math.log(arg);
        case "abs":
          return Math.abs(arg);
        default:
          throw new Error("Syntax ERROR");
      }
    }
    throw new Error("Syntax ERROR");
  }

  const out = parseAdd();
  if (pos < tokens.length) throw new Error("Syntax ERROR");
  if (!Number.isFinite(out)) throw new Error("Math ERROR");
  return Math.abs(out) < 1e-14 ? 0 : out;
}

function formatNumber(n) {
  if (!Number.isFinite(n)) return "Math ERROR";
  const rounded = Math.abs(n) < 1e-13 ? 0 : Number(n.toPrecision(10));
  return String(rounded);
}

function toSimpleFraction(n) {
  if (!Number.isFinite(n) || Number.isInteger(n)) return null;
  const sign = n < 0 ? "-" : "";
  const x = Math.abs(n);
  let bestNum = 1;
  let bestDen = 1;
  let bestErr = Infinity;
  for (let d = 2; d <= 1000; d += 1) {
    const num = Math.round(x * d);
    const err = Math.abs(x - num / d);
    if (err < 1e-9 && err < bestErr) {
      bestNum = num;
      bestDen = d;
      bestErr = err;
      break;
    }
  }
  if (bestErr < 1e-9) return `${sign}${bestNum}/${bestDen}`;
  return null;
}

const KEY_INSERT_MAP = {
  KEY_0: "0",
  KEY_1: "1",
  KEY_2: "2",
  KEY_3: "3",
  KEY_4: "4",
  KEY_5: "5",
  KEY_6: "6",
  KEY_7: "7",
  KEY_8: "8",
  KEY_9: "9",
  KEY_DOT: ".",
  KEY_PLUS: "+",
  KEY_MINUS: "−",
  KEY_MUL: "×",
  KEY_DIV: "÷",
  KEY_LPAREN: "(",
  KEY_RPAREN: ")",
  KEY_NEG: "-",
  KEY_SQRT: "√(",
  KEY_SQR: "^2",
  KEY_POW: "^",
  KEY_RECIP: "^(-1)",
  KEY_FRAC: "/",
  KEY_SIN: "sin(",
  KEY_COS: "cos(",
  KEY_TAN: "tan(",
  KEY_LN: "ln(",
  KEY_LOG: "log(",
  KEY_LOG_BASE: "log(",
  KEY_X10X: "×10^",
  KEY_ANS: "Ans",
  KEY_X: "x",
};

const SHIFT_INSERT_MAP = {
  KEY_X10X: "π",
  KEY_SIN: "sin⁻¹(",
  KEY_COS: "cos⁻¹(",
  KEY_TAN: "tan⁻¹(",
  KEY_SQR: "^3",
  KEY_RECIP: "!",
  KEY_LN: "e^",
  KEY_LOG: "10^",
  KEY_LPAREN: "abs(",
};

export function createBackend() {
  let state = {
    screen: "NormalInput",
    modeCode: "1",
    inputLine: "",
    cursorIndex: 0,
    showingResult: false,
    display: "0",
    lastNum: 0,
    ans: 0,
    showFraction: false,
    shift: false,
    alpha: false,
    angleUnit: "DEG",
    selectedIndex: 0,
    error: null,
    keyHistory: [],
  };

  let disposed = false;

  function buildFrame() {
    const indicators = ["IND_MATH"];
    if (state.shift) indicators.push("IND_SHIFT");
    if (state.alpha) indicators.push("IND_ALPHA");
    indicators.push(
      state.angleUnit === "RAD" ? "IND_RAD" : state.angleUnit === "GRA" ? "IND_GRA" : "IND_DEG"
    );
    if (state.modeCode === "2") indicators.push("IND_COMPLEX_RECT");
    if (state.modeCode === "B") indicators.push("IND_VERIFY");

    if (state.screen === "MainMenu") {
      return {
        screen: "MainMenu",
        mode: MODES[state.modeCode] || "Calculate",
        modeCode: state.modeCode,
        inputLine: `${state.selectedIndex + 1}:${MODES[MODE_ORDER[state.selectedIndex]]}`,
        selectedIndex: state.selectedIndex,
        indicators,
        display: null,
        outputLines: [],
      };
    }

    if (state.screen === "SetupMenu") {
      return {
        screen: "SetupMenu",
        mode: "SETUP",
        modeCode: state.modeCode,
        inputLine: "1:Input/Output",
        outputLines: [
          "1:Input/Output (MathI/MathO)",
          `2:Angle Unit (${state.angleUnit})`,
          "3:Number Format (Norm 1)",
          "4:Engineer Symbol (Off)",
        ],
        view: {
          kind: "list",
          rows: [["1:Input/Output"], ["2:Angle Unit"], ["3:Number Format"], ["4:Engineer Symbol"]],
          columns: 1,
          page: 0,
          pages: 1,
        },
        indicators,
        display: null,
      };
    }

    if (state.screen === "ErrorScreen") {
      return {
        screen: "ErrorScreen",
        mode: MODES[state.modeCode] || "Calculate",
        modeCode: state.modeCode,
        inputLine: state.inputLine,
        errorCode: state.error?.code || "Syntax ERROR",
        error: state.error,
        indicators,
        display: state.error?.code || "Syntax ERROR",
        outputLines: [],
      };
    }

    return {
      screen: "NormalInput",
      mode: MODES[state.modeCode] || "Calculate",
      modeCode: state.modeCode,
      inputLine: state.inputLine,
      cursorIndex: state.cursorIndex,
      overwrite: false,
      showingResult: state.showingResult,
      display: state.display,
      outputLines: state.showingResult ? [state.display] : [],
      indicators,
      error: null,
      baseNRadix: state.modeCode === "3" ? "DEC" : null,
    };
  }

  function insertText(str) {
    if (state.showingResult) {
      if (/^[+−×÷^]/.test(str)) {
        state.inputLine = `Ans${str}`;
      } else {
        state.inputLine = str;
      }
      state.cursorIndex = state.inputLine.length;
      state.showingResult = false;
      state.showFraction = false;
      return;
    }
    state.inputLine =
      state.inputLine.slice(0, state.cursorIndex) + str + state.inputLine.slice(state.cursorIndex);
    state.cursorIndex += str.length;
  }

  return {
    id: PLUGIN_ID,
    modelId: MODEL_ID,

    pressKey(keyId) {
      if (disposed) throw new Error(`${PLUGIN_ID} has been disposed`);
      state.keyHistory.push(keyId);
      if (state.keyHistory.length > 512) state.keyHistory = state.keyHistory.slice(-512);

      if (keyId === "KEY_ON" || keyId === "KEY_AC") {
        state.screen = "NormalInput";
        state.inputLine = "";
        state.cursorIndex = 0;
        state.showingResult = false;
        state.display = "0";
        state.shift = false;
        state.alpha = false;
        state.error = null;
        return buildFrame();
      }

      if (state.screen === "ErrorScreen") {
        if (keyId === "KEY_LEFT" || keyId === "KEY_RIGHT") {
          state.screen = "NormalInput";
          state.error = null;
          state.showingResult = false;
        }
        return buildFrame();
      }

      if (keyId === "KEY_SHIFT") {
        state.shift = !state.shift;
        state.alpha = false;
        return buildFrame();
      }
      if (keyId === "KEY_ALPHA") {
        state.alpha = !state.alpha;
        state.shift = false;
        return buildFrame();
      }

      if (keyId === "KEY_MENU") {
        if (state.shift) {
          state.shift = false;
          state.screen = "SetupMenu";
        } else {
          state.screen = state.screen === "MainMenu" ? "NormalInput" : "MainMenu";
        }
        return buildFrame();
      }

      if (state.screen === "SetupMenu") {
        if (keyId === "KEY_2") {
          state.angleUnit = state.angleUnit === "DEG" ? "RAD" : state.angleUnit === "RAD" ? "GRA" : "DEG";
          state.screen = "NormalInput";
        } else if (keyId === "KEY_1" || keyId === "KEY_3" || keyId === "KEY_4") {
          state.screen = "NormalInput";
        }
        return buildFrame();
      }

      if (state.screen === "MainMenu") {
        if (keyId === "KEY_RIGHT") state.selectedIndex = (state.selectedIndex + 1) % 12;
        else if (keyId === "KEY_LEFT") state.selectedIndex = (state.selectedIndex + 11) % 12;
        else if (keyId === "KEY_DOWN") state.selectedIndex = (state.selectedIndex + 4) % 12;
        else if (keyId === "KEY_UP") state.selectedIndex = (state.selectedIndex + 8) % 12;
        else if (keyId === "KEY_EQ") {
          state.modeCode = MODE_ORDER[state.selectedIndex];
          state.screen = "NormalInput";
          state.inputLine = "";
          state.cursorIndex = 0;
          state.showingResult = false;
          state.display = "0";
        } else if (/^KEY_[1-9]$/.test(keyId)) {
          state.modeCode = keyId.slice(4);
          state.selectedIndex = MODE_ORDER.indexOf(state.modeCode);
          state.screen = "NormalInput";
        }
        return buildFrame();
      }

      // NormalInput editing
      if (keyId === "KEY_LEFT") {
        state.showingResult = false;
        state.cursorIndex = Math.max(0, state.cursorIndex - 1);
        return buildFrame();
      }
      if (keyId === "KEY_RIGHT") {
        state.showingResult = false;
        state.cursorIndex = Math.min(state.inputLine.length, state.cursorIndex + 1);
        return buildFrame();
      }
      if (keyId === "KEY_DEL") {
        state.showingResult = false;
        if (state.cursorIndex > 0) {
          state.inputLine =
            state.inputLine.slice(0, state.cursorIndex - 1) + state.inputLine.slice(state.cursorIndex);
          state.cursorIndex -= 1;
        }
        return buildFrame();
      }
      if (keyId === "KEY_SD" && state.showingResult) {
        const frac = toSimpleFraction(state.lastNum);
        if (frac) {
          state.showFraction = !state.showFraction;
          state.display = state.showFraction ? frac : formatNumber(state.lastNum);
        }
        return buildFrame();
      }
      if (keyId === "KEY_EQ") {
        state.shift = false;
        state.alpha = false;
        if (state.inputLine.trim().length === 0) {
          state.showingResult = true;
          state.display = formatNumber(state.ans);
          return buildFrame();
        }
        try {
          const val = evaluatePureExpression(state.inputLine, state.ans, state.angleUnit);
          state.lastNum = val;
          state.ans = val;
          const frac = toSimpleFraction(val);
          state.showFraction = Boolean(frac);
          state.display = frac || formatNumber(val);
          state.showingResult = true;
        } catch (err) {
          state.screen = "ErrorScreen";
          state.error = {
            code: err.message || "Syntax ERROR",
            actions: ["[AC] :Cancel", "[◀][▶]:Goto"],
          };
        }
        return buildFrame();
      }

      if (state.shift) {
        state.shift = false;
        const tok = SHIFT_INSERT_MAP[keyId];
        if (tok) insertText(tok);
        return buildFrame();
      }

      const tok = KEY_INSERT_MAP[keyId];
      if (tok) insertText(tok);
      return buildFrame();
    },

    setMode(nextModeCode) {
      if (disposed) throw new Error(`${PLUGIN_ID} has been disposed`);
      const code = String(nextModeCode).toUpperCase();
      if (MODES[code]) {
        state.modeCode = code;
        state.selectedIndex = MODE_ORDER.indexOf(code);
        state.screen = "NormalInput";
        state.inputLine = "";
        state.cursorIndex = 0;
        state.showingResult = false;
        state.display = "0";
      }
      return buildFrame();
    },

    getFrame() {
      if (disposed) throw new Error(`${PLUGIN_ID} has been disposed`);
      return buildFrame();
    },

    exportState() {
      if (disposed) throw new Error(`${PLUGIN_ID} has been disposed`);
      return {
        modelId: MODEL_ID,
        sourceBackend: PLUGIN_ID,
        modeCode: state.modeCode,
        keyHistory: [...state.keyHistory],
        internal: { ...state, keyHistory: [...state.keyHistory] },
      };
    },

    importState(snapshot) {
      if (disposed) throw new Error(`${PLUGIN_ID} has been disposed`);
      if (!snapshot || typeof snapshot !== "object") return;
      if (snapshot.sourceBackend === PLUGIN_ID && snapshot.internal) {
        state = { ...snapshot.internal, keyHistory: [...(snapshot.internal.keyHistory || [])] };
        return;
      }
      // Cross-backend import via deterministic key replay
      this.resetAll();
      if (snapshot.modeCode) this.setMode(snapshot.modeCode);
      if (Array.isArray(snapshot.keyHistory)) {
        for (const k of snapshot.keyHistory) {
          this.pressKey(k);
        }
      }
    },

    resetAll() {
      if (disposed) throw new Error(`${PLUGIN_ID} has been disposed`);
      state = {
        screen: "NormalInput",
        modeCode: "1",
        inputLine: "",
        cursorIndex: 0,
        showingResult: false,
        display: "0",
        lastNum: 0,
        ans: 0,
        showFraction: false,
        shift: false,
        alpha: false,
        angleUnit: "DEG",
        selectedIndex: 0,
        error: null,
        keyHistory: [],
      };
      return buildFrame();
    },

    dispose() {
      disposed = true;
    },
  };
}

export default createBackend;
