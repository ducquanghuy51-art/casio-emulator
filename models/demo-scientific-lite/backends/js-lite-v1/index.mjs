/**
 * Plugin: demo-scientific-lite/backend/js-lite-v1
 * Completely isolated sample Model #2 backend (zero imports from any other model).
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";

export const PLUGIN_ID = "demo-scientific-lite/backend/js-lite-v1";
export const MODEL_ID = "demo-scientific-lite";
export const CONTRACT = CONTRACT_VERSION;

function evalSimple(expr) {
  const s = expr.replace(/×/g, "*").replace(/÷/g, "/").replace(/−/g, "-").trim();
  if (!s) return 0;
  const tokens = [];
  let i = 0;
  while (i < s.length) {
    const c = s[i];
    if (c === " ") { i += 1; continue; }
    if ((c >= "0" && c <= "9") || c === ".") {
      let st = i;
      while (i < s.length && ((s[i] >= "0" && s[i] <= "9") || s[i] === ".")) i += 1;
      tokens.push({ t: "N", v: Number(s.slice(st, i)) });
      continue;
    }
    if ("+-*/^()".includes(c)) {
      tokens.push({ t: "O", v: c });
      i += 1;
      continue;
    }
    throw new Error("Syntax ERROR");
  }
  let p = 0;
  const peek = () => tokens[p] || null;
  const next = () => tokens[p++];
  function add() {
    let l = mul();
    while (peek()?.t === "O" && (peek().v === "+" || peek().v === "-")) {
      const op = next().v;
      const r = mul();
      l = op === "+" ? l + r : l - r;
    }
    return l;
  }
  function mul() {
    let l = unary();
    while (peek()?.t === "O" && (peek().v === "*" || peek().v === "/")) {
      const op = next().v;
      const r = unary();
      if (op === "/" && r === 0) throw new Error("Math ERROR");
      l = op === "*" ? l * r : l / r;
    }
    return l;
  }
  function unary() {
    if (peek()?.t === "O" && (peek().v === "+" || peek().v === "-")) {
      const op = next().v;
      const v = unary();
      return op === "-" ? -v : v;
    }
    let b = primary();
    if (peek()?.t === "O" && peek().v === "^") {
      next();
      b = Math.pow(b, unary());
    }
    return b;
  }
  function primary() {
    const tk = peek();
    if (!tk) throw new Error("Syntax ERROR");
    if (tk.t === "N") { next(); return tk.v; }
    if (tk.t === "O" && tk.v === "(") {
      next();
      const v = add();
      if (peek()?.t === "O" && peek().v === ")") next();
      return v;
    }
    throw new Error("Syntax ERROR");
  }
  const res = add();
  if (p < tokens.length || !Number.isFinite(res)) throw new Error("Math ERROR");
  return Number(res.toPrecision(10));
}

const KEY_MAP = {
  LITE_0: "0", LITE_1: "1", LITE_2: "2", LITE_3: "3", LITE_4: "4",
  LITE_5: "5", LITE_6: "6", LITE_7: "7", LITE_8: "8", LITE_9: "9",
  LITE_DOT: ".", LITE_ADD: "+", LITE_SUB: "−", LITE_MUL: "×", LITE_DIV: "÷",
  LITE_LP: "(", LITE_RP: ")", LITE_POW: "^",
};

export function createBackend() {
  let input = "";
  let display = "0";
  let showingResult = false;
  let errorCode = null;
  let ans = 0;

  const frame = () =>
    errorCode
      ? {
          screen: "ErrorScreen",
          mode: "Lite",
          modeCode: "1",
          inputLine: input,
          errorCode,
          display: errorCode,
          indicators: ["LITE_DEG"],
          outputLines: [],
        }
      : {
          screen: "NormalInput",
          mode: "Lite",
          modeCode: "1",
          inputLine: input,
          cursorIndex: input.length,
          showingResult,
          display,
          indicators: ["LITE_DEG"],
          outputLines: showingResult ? [display] : [],
        };

  return {
    id: PLUGIN_ID,
    modelId: MODEL_ID,
    pressKey(keyId) {
      errorCode = null;
      if (keyId === "LITE_AC") {
        input = "";
        display = "0";
        showingResult = false;
        return frame();
      }
      if (keyId === "LITE_DEL") {
        showingResult = false;
        input = input.slice(0, -1);
        return frame();
      }
      if (keyId === "LITE_SQRT") {
        try {
          const val = input ? evalSimple(input) : ans;
          if (val < 0) throw new Error("Math ERROR");
          ans = Number(Math.sqrt(val).toPrecision(10));
          input = `√(${input || val})`;
          display = String(ans);
          showingResult = true;
        } catch (err) {
          errorCode = err.message || "Math ERROR";
        }
        return frame();
      }
      if (keyId === "LITE_SQ") {
        try {
          const val = input ? evalSimple(input) : ans;
          ans = Number((val * val).toPrecision(10));
          input = `(${input || val})²`;
          display = String(ans);
          showingResult = true;
        } catch (err) {
          errorCode = err.message || "Math ERROR";
        }
        return frame();
      }
      if (keyId === "LITE_ANS") {
        if (showingResult) { input = ""; showingResult = false; }
        input += String(ans);
        return frame();
      }
      if (keyId === "LITE_EQ") {
        try {
          ans = evalSimple(input || String(ans));
          display = String(ans);
          showingResult = true;
        } catch (err) {
          errorCode = err.message || "Syntax ERROR";
        }
        return frame();
      }
      const ch = KEY_MAP[keyId];
      if (ch) {
        if (showingResult) {
          input = /^[+−×÷^]$/.test(ch) ? `${ans}${ch}` : ch;
          showingResult = false;
        } else {
          input += ch;
        }
      }
      return frame();
    },
    setMode() {
      return frame();
    },
    getFrame() {
      return frame();
    },
    exportState() {
      return { input, display, showingResult, errorCode, ans };
    },
    importState(snap) {
      if (!snap) return;
      input = snap.input ?? "";
      display = snap.display ?? "0";
      showingResult = Boolean(snap.showingResult);
      errorCode = snap.errorCode ?? null;
      ans = Number(snap.ans ?? 0);
    },
    resetAll() {
      input = "";
      display = "0";
      showingResult = false;
      errorCode = null;
      ans = 0;
      return frame();
    },
    dispose() {},
  };
}

export default createBackend;
