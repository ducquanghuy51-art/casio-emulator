/**
 * Plugin: casio-fx580vnx/backend/js-preview-v1
 *
 * Fallback for hosts that block WebAssembly: plain JavaScript, no eval, no Function, no WASM.
 * Calculate mode only, in LineI, where every key types one symbol and nothing depends on the 2D
 * templates. A key or a calculation outside that shows `Not Supported`; it is never skipped, so a
 * result on the screen always belongs to the keys that were pressed.
 * `packages/composer/test/js-preview-vs-wasm.test.mjs` compares it with the Rust engine.
 *
 * keys.mjs: what keys type, SETUP · calculator.mjs: reads a line · values.mjs, functions.mjs,
 * decimal.mjs: numbers · format.mjs: results as text.
 */

import { CONTRACT_VERSION } from "../../../../packages/contracts/src/index.mjs";
import { NotSupported, evaluate, hasFraction } from "./calculator.mjs";
import { CalcError, ZERO, same, stored } from "./decimal.mjs";
import {
  decimalText, engineeringPower, otherFraction, recallText, resultForms, resultText, scrollSteps, shiftedText,
} from "./format.mjs";
import {
  CONTINUES_ANS, DIFFERENT_IN_MATHI, INITIAL_SETUP, LINE_INPUT, SETUP_PAGES, TEMPLATES, TYPED, VARIABLES,
  VARIABLE_OF_KEY,
} from "./keys.mjs";
import { add, memorized, neg, plain, remembered } from "./values.mjs";

export const PLUGIN_ID = "casio-fx580vnx/backend/js-preview-v1";
export const MODEL_ID = "casio-fx580vnx";
export const CONTRACT = CONTRACT_VERSION;
export const NOT_SUPPORTED = "Not Supported";

const MENU_ORDER = "123456789ABC";
const MENU_COLUMNS = 4;
const MENU_KEYS = { KEY_NEG: "A", KEY_DMS: "B", KEY_INV: "C" };
/** Former calculations that ▲ goes back through. */
const CALCULATIONS_KEPT = 50;
/** The Rust plugin keeps this many keys; the ones before them are lost. */
const FOREIGN_KEYS_KEPT = 512;
const WIDE_LINE = 16;
/** Same limits as the Rust engine. Every key of LineI takes one byte. */
const LINE_BYTES = 199;
const LOW_BYTES = 10;

/** Replaced, never changed in place: a refused key goes back to the state before it. */
const initialState = () => ({
  /** "line", "menu", "setup", "recall" or "error" */
  screen: "line",
  layer: "main",
  error: null,
  /** Where ◀ and ▶ put the caret after an error, when it is known. */
  errorAt: undefined,
  menuIndex: 0,
  /** Open list of SETUP: its page, the item chosen on it, and the option that asks for a digit. */
  page: 0,
  item: null,
  asking: null,
  setup: INITIAL_SETUP,
  /** What each key typed, and the caret between two of them. */
  line: [],
  caret: 0,
  /** What is shown under the line, or null while it is being typed. */
  result: null,
  sto: false,
  /** Ans, PreAns and the variables, each `memorized`. Null: this engine cannot be sure of the value. */
  memory: Object.fromEntries(["Ans", "PreAns", ...VARIABLES].map((name) => [name, plain(ZERO)])),
  /** Former calculations `{ line, display, value }`, and the one on the screen. */
  calculations: [],
  calculationIndex: null,
  /** The other engine has older ones, of lines with templates. */
  olderInDoubt: false,
  /** Every key so far, for another engine to replay. */
  keys: LINE_INPUT,
  /** While the keys of another engine are replayed: they were typed in MathI. */
  mathInput: false,
  /** The line has keys that do something else in MathI, and was typed there. */
  foreignLine: false,
  /** Such a line was calculated: the other engine may show an error instead, until AC. */
  inDoubt: false,
});

/** Keeps two typed parts apart that would read as something else. */
const INVISIBLE_TIMES = "\u2062";

/** Stands before a bracket that the Rust engine closes by itself at the end of a template. */
const IMPLIED_PARENTHESIS = "\u2063";

/** Same spelling as the Rust engine: `E` after a number is its exponent. And where the caret is in it. */
function written(line, caret) {
  let text = "";
  let cursorIndex = 0;
  for (const [at, typed] of line.entries()) {
    if (at === caret) cursorIndex = Array.from(text).length;
    const afterNumber = /[\d.]$/.test(text);
    if (typed === "ᴇ") text += afterNumber ? "E" : typed;
    else if (["e", "E"].includes(typed) && afterNumber) text += INVISIBLE_TIMES + typed;
    else if (typed === "(" && /\.\d*$/.test(text)) text += INVISIBLE_TIMES + typed;
    // A product: the combinations of 3 and 2 are 3𝑪2
    else if (typed === "C" && text && /^[\d(]/.test(line[at + 1] ?? "")) text += INVISIBLE_TIMES + typed;
    else text += typed;
  }
  return { text, cursorIndex: caret < line.length ? cursorIndex : Array.from(text).length };
}

/** Brackets open at the end of a line, from the first one of a template on. */
function openTemplate(line) {
  const open = [];
  for (const typed of line) {
    if (typed === ")") open.pop();
    else if (typed.endsWith("(")) open.push(TEMPLATES.has(typed));
  }
  const first = open.indexOf(true);
  return first < 0 ? 0 : open.length - first;
}

/** Splits `3+5→A` into the expression and the variable it is stored in. */
function splitTarget(line) {
  const arrow = line.lastIndexOf("→");
  const target = arrow >= 0 && arrow === line.length - 2 && VARIABLES.includes(line.at(-1)) ? line.at(-1) : null;
  return [target ? line.slice(0, arrow) : line, target];
}

export function createBackend() {
  let state = initialState();
  let replaying = false;
  let disposed = false;

  const assertAlive = () => {
    if (disposed) throw new Error(`${PLUGIN_ID} has been disposed`);
  };

  const set = (changes) => {
    state = { ...state, ...changes };
    return true;
  };
  const remember = (values) => set({ memory: { ...state.memory, ...values } });

  function indicators(scroll) {
    const { kind } = state.setup.number;
    return Object.entries({
      IND_SHIFT: state.layer === "shift",
      IND_ALPHA: state.layer === "alpha",
      IND_MEM: state.memory.M?.dec.m !== 0n,
      IND_STO: state.sto,
      [`IND_${state.setup.unit}`]: true,
      IND_FIX: kind === "Fix",
      IND_SCI: kind === "Sci",
      IND_SCROLL_V: scroll.up || scroll.down,
      IND_SCROLL_H: scroll.left || scroll.right,
    }).filter(([, on]) => on).map(([name]) => name);
  }

  function screenOf(content) {
    const scroll = { up: false, down: false, left: false, right: false, ...content.scroll };
    return {
      mode: "Calculate",
      modeCode: "1",
      ioFormat: `LineI/${state.setup.output}`,
      cursorIndex: 0,
      overwrite: false,
      lineNearlyFull: state.line.length >= LINE_BYTES - LOW_BYTES,
      showingResult: state.result !== null,
      resultScroll: 0,
      display: null,
      outputLines: [],
      error: null,
      baseNRadix: null,
      ...content,
      scroll,
      indicators: indicators(scroll),
    };
  }

  function setupFrame() {
    const { page, item, asking } = state;
    const list = item === null ? null : SETUP_PAGES[page][item];
    const labels = list ? list.items.map(({ label }) => label) : SETUP_PAGES[page].map(({ title }) => title);
    const rows = labels.map((label, i) => [`${i + 1}:${label}`]);
    if (list?.question) rows.unshift([list.question]);
    const pages = list ? 1 : SETUP_PAGES.length;
    const prompt = asking === null ? undefined : list.items[asking].prompt;
    return screenOf({
      screen: list ? "SetupSubMenu" : "SetupMenu",
      inputLine: list ? list.title : `SETUP (${page + 1}/${pages})`,
      outputLines: [...rows.flat(), ...(prompt ? [prompt] : [])],
      scroll: list ? {} : { up: page > 0, down: page + 1 < pages },
      view: {
        kind: "list", rows, columns: 1, page: list ? 0 : page, pages, small: false, canGoBack: list !== null,
        ...(prompt && { prompt }),
      },
    });
  }

  function recallFrame() {
    const values = VARIABLES.map((name) => [name, recallText(state.memory[name], state.setup)]);
    const lines = [values.slice(0, 3), values.slice(3, 6), values.slice(6)];
    return screenOf({
      screen: "RecallScreen",
      inputLine: "RECALL",
      outputLines: lines.map((line) => line.map((pair) => pair.join("=")).join("  ")),
      view: { kind: "recall", vars: Object.fromEntries(values) },
    });
  }

  function frame() {
    if (state.screen === "menu") {
      const selectedIndex = state.menuIndex;
      const view = { kind: "menu", selected: MENU_ORDER[selectedIndex] };
      return screenOf({ screen: "MainMenu", inputLine: "MENU", selectedIndex, view });
    }
    if (state.screen === "setup") return setupFrame();
    if (state.screen === "recall") return recallFrame();

    const { text, cursorIndex } = written(state.line, state.caret);
    const inputLine = text + (state.result?.suffix ?? "");
    if (state.screen === "error") {
      return screenOf({
        screen: "ErrorScreen",
        inputLine,
        cursorIndex,
        errorCode: state.error,
        error: { code: state.error, actions: ["[AC]:Cancel", ...(state.refusedOn ? [] : ["[◀][▶]:Goto"])] },
        display: state.error,
      });
    }
    const { result, calculations, calculationIndex } = state;
    const wide = Array.from(inputLine).length > WIDE_LINE;
    return screenOf({
      screen: "NormalInput",
      inputLine,
      cursorIndex,
      resultScroll: result?.scroll ?? 0,
      display: result?.display ?? "0",
      outputLines: result ? [result.display] : [],
      scroll: {
        up: calculations.length > 0 && calculationIndex !== 0,
        down: calculationIndex !== null && calculationIndex + 1 < calculations.length,
        left: wide && cursorIndex > 0,
        right: wide,
      },
    });
  }

  const clearLine = () => set({
    screen: "line", error: null, line: [], caret: 0, result: null, foreignLine: false, inDoubt: false,
  });

  /** A former calculation leaves the screen with the others. */
  const eraseCalculations = () => {
    if (state.calculationIndex !== null) clearLine();
    return set({ calculations: [], calculationIndex: null, olderInDoubt: false });
  };

  /** `STO` and `M+` take the shown result of a former calculation, and change `Ans` (manual, p. 47). */
  function answerFromHistory() {
    const former = state.result && state.calculations[state.calculationIndex]?.answer;
    const { Ans } = state.memory;
    if (former === undefined || former === null || former === Ans) return;
    remember({ Ans: former, PreAns: Ans });
  }

  function show(line, value, display, { suffix = "", fresh = false } = {}) {
    const forms = resultForms(value, state.setup);
    const form = Math.max(0, forms.indexOf(display));
    const result = { display, forms, form, value, mixed: state.setup.mixed, power: null, suffix, scroll: 0, fresh };
    return set({ screen: "line", line, caret: Math.min(state.caret, line.length), result });
  }

  /**
   * Carries out a calculation of the line, and shows an error on it. False when this engine cannot
   * do it the same as the calculator.
   */
  function attempt(calculate) {
    try {
      calculate();
    } catch (error) {
      if (error instanceof NotSupported) return false;
      if (!(error instanceof CalcError)) throw error;
      set({ screen: "error", error: error.message, errorAt: error.at, result: null });
    }
    if (!state.foreignLine || !state.mathInput) return true;
    // The same keys may have given something else there, or an error
    const target = splitTarget(state.line)[1];
    remember({ Ans: null, PreAns: null, ...(target && { [target]: null }) });
    return set({ calculations: [], calculationIndex: null, olderInDoubt: true, inDoubt: true });
  }

  /** Calculates an expression, which becomes `Ans`. Returns what to show. */
  function answer(expression, approximate = false) {
    const { memory, setup, mathInput } = state;
    const value = evaluate(expression, memory, setup);
    const decimalFirst = !mathInput && !hasFraction(expression, memory);
    remember({ Ans: memorized(decimalFirst ? plain(value.dec) : value), PreAns: memory.Ans });
    return { value, display: decimalFirst || approximate ? decimalText(value.dec, setup) : resultText(value, setup) };
  }

  function keepCalculation() {
    const { line, result } = state;
    const calculation = { line, display: result.display, value: result.value, answer: state.memory.Ans };
    set({ calculations: [...state.calculations, calculation].slice(-CALCULATIONS_KEPT), calculationIndex: null });
  }

  function execute(approximate) {
    return attempt(() => {
      const [expression, target] = splitTarget(state.line);
      const { value, display } = answer(expression, approximate);
      show(state.line, value, display, { fresh: true });
      keepCalculation();
      if (target) remember({ [target]: state.memory.Ans });
    });
  }

  /** `STO` and a variable: a shown result is stored as is, a line becomes `3+5→A` and is calculated. */
  function storeIn(name) {
    answerFromHistory();
    const { line, result, memory: { Ans } } = state;
    if (result || line.length === 0) {
      if (!Ans || (result && !same(Ans.dec, stored(result.value.dec)))) return false;
      return remember({ [name]: Ans });
    }
    const assignment = [...splitTarget(line)[0], "→", name];
    set({ line: assignment, caret: assignment.length });
    return execute(false);
  }

  /** `M+`, `M−`: a shown result is added as it is (manual, p. 51), a line is calculated first. */
  function addToMemory(suffix) {
    return attempt(() => {
      answerFromHistory();
      const { value, display } = state.result ?? answer(splitTarget(state.line)[0]);
      const { M, Ans } = state.memory;
      if (!M || !Ans || (state.result && !same(Ans.dec, stored(state.result.value.dec)))) throw new NotSupported();
      const number = remembered(Ans);
      const sum = memorized(add(remembered(M), suffix === "M+" ? number : neg(number)));
      remember({ M: Ans.exact ? sum : plain(sum.dec) });
      show(state.line, value, display, { suffix });
      keepCalculation();
      if (state.foreignLine && state.mathInput) remember({ M: null });
    });
  }

  function openRecall() {
    const shown = VARIABLES.map((name) => state.memory[name] && recallText(state.memory[name], state.setup));
    return !shown.includes(null) && set({ screen: "recall" });
  }

  /** The variable is calculated, and becomes `Ans` (manual, p. 47). */
  function recall(name) {
    set({ screen: "line", line: [name], caret: 1, foreignLine: false });
    return execute(false);
  }

  function showCalculation(index) {
    const { line, value, display } = state.calculations[index];
    const foreignLine = state.mathInput && line.some((typed) => DIFFERENT_IN_MATHI.has(typed));
    set({ calculationIndex: index, caret: line.length, foreignLine });
    return show(line, value, display);
  }

  function formerCalculation(key) {
    const { calculations, calculationIndex: index, olderInDoubt, foreignLine } = state;
    if (foreignLine) return false; // ▲ and ▼ move inside a template
    if (key === "KEY_UP") {
      if (calculations.length === 0 || index === 0) {
        if (olderInDoubt) return false;
        return index === 0 ? showCalculation(0) : true;
      }
      return showCalculation((index ?? calculations.length) - 1);
    }
    if (index === null) return true;
    if (index + 1 < calculations.length) return showCalculation(index + 1);
    clearLine();
    return set({ calculationIndex: null });
  }

  function type(text, continuesAns) {
    if (state.result) {
      clearLine();
      set({ calculationIndex: null });
      if (continuesAns) set({ line: ["Ans"], caret: 1 });
      // Rounds the shown result (manual, p. 73)
      if (text === "Rnd(") return set({ line: [text, "Ans"], caret: 2 });
    }
    const { line, caret } = state;
    if (line.length >= LINE_BYTES) return true;
    return set({
      line: [...line.slice(0, caret), text, ...line.slice(caret)],
      caret: caret + 1,
      foreignLine: state.foreignLine || (state.mathInput && DIFFERENT_IN_MATHI.has(text)),
    });
  }

  /** Goes back from a result to its line. False when its templates are not here to go back to. */
  const edit = () => (state.foreignLine && !state.mathInput ? false : set({ result: null }));

  /** At the end of the line ▶ would leave a template in MathI: `log₂8` must not go on as `log(28`. */
  const atOpenTemplate = () => state.caret === state.line.length && openTemplate(state.line) > 0;

  function moveCaret(key) {
    const { result, line, caret } = state;
    const right = key === "KEY_RIGHT";
    if (!result) {
      if (right && atOpenTemplate()) return false;
      // From either end of the line the caret goes on at the other one
      const places = line.length + 1;
      return set({ caret: (caret + (right ? 1 : places - 1)) % places });
    }
    const steps = scrollSteps(result.display);
    if (steps === 0) return edit() && set({ caret: right ? 0 : line.length });
    const scroll = Math.min(Math.max(result.scroll + (right ? 1 : -1), 0), steps);
    return set({ result: { ...result, scroll } });
  }

  function jump(key) {
    if (!edit()) return false;
    set({ caret: key === "KEY_RIGHT" ? state.line.length : 0 });
    return !atOpenTemplate();
  }

  function deleteBack() {
    if (!edit()) return false;
    const { line, caret } = state;
    return caret === 0 || set({ line: [...line.slice(0, caret - 1), ...line.slice(caret)], caret: caret - 1 });
  }

  /** Writes the shown result another way. Without one the key does nothing. */
  function rewrite(change) {
    const { result } = state;
    return !result || set({ result: { ...result, ...change(result) } });
  }

  const nextForm = ({ forms, form }) => {
    if (forms.length < 2) return {};
    const next = (form + 1) % forms.length;
    return { form: next, display: forms[next], power: null };
  };

  const otherMixedForm = ({ value, mixed }) => {
    const display = otherFraction(value, !mixed);
    return display === null ? {} : { display, mixed: !mixed, power: null };
  };

  /** ENG: the power of ten goes down by 3; the first time it only becomes a multiple of 3. */
  const shiftPower = (step) => ({ value: { dec }, power }) => {
    if (dec.m === 0n) return {};
    const natural = engineeringPower(dec);
    const next = power === null ? natural + Math.max(step, 0) : power + step;
    return Math.abs(next) > 99 ? {} : { power: next, display: shiftedText(dec, next, state.setup) };
  };

  function pressInMenu(key, layer) {
    const index = state.menuIndex;
    if (layer === "main") {
      if (key === "KEY_RIGHT") return set({ menuIndex: (index + 1) % MENU_ORDER.length });
      if (key === "KEY_LEFT") return set({ menuIndex: (index + MENU_ORDER.length - 1) % MENU_ORDER.length });
    }
    if (key === "KEY_DOWN") return set({ menuIndex: index + MENU_COLUMNS < MENU_ORDER.length ? index + MENU_COLUMNS : index });
    if (key === "KEY_UP") return set({ menuIndex: index >= MENU_COLUMNS ? index - MENU_COLUMNS : index });
    const digit = key.match(/^KEY_([1-9])$/)?.[1];
    const mode = key === "KEY_EQ" ? MENU_ORDER[index] : digit ?? MENU_KEYS[key];
    return mode === "1" && startCalculate();
  }

  /** MENU 1 */
  function startCalculate() {
    clearLine();
    return set({ calculations: [], calculationIndex: null, olderInDoubt: false, sto: false });
  }

  function pressInSetup(key) {
    const { page, item, asking } = state;
    const digit = Number(key.match(/^KEY_(\d)$/)?.[1] ?? NaN);
    if (key === "KEY_LEFT") return set(asking === null ? { item: null } : { asking: null });
    if (item === null) {
      const turn = { KEY_DOWN: 1, KEY_UP: SETUP_PAGES.length - 1 }[key];
      if (turn) return set({ page: (page + turn) % SETUP_PAGES.length });
      const chosen = SETUP_PAGES[page][digit - 1];
      return !chosen || (Boolean(chosen.items) && set({ item: digit - 1 }));
    }
    const { items } = SETUP_PAGES[page][item];
    if (asking !== null) {
      const { label, from, to } = items[asking];
      return !(digit >= from && digit <= to) || change({ number: { kind: label, digits: digit } });
    }
    const option = items[digit - 1];
    if (!option) return true;
    if (option.prompt) return set({ asking: digit - 1 });
    if (option.set.output) {
      const mathInput = Boolean(option.math);
      if (mathInput && !replaying) return false;
      if (mathInput !== state.mathInput || option.set.output !== state.setup.output) eraseCalculations();
      set({ mathInput });
    }
    return change(option.set);
  }

  const change = (setting) => set({ setup: { ...state.setup, ...setting }, screen: "line" });

  /** Carries out one key. False when this engine has nothing to do the same as the calculator. */
  function press(key, layer) {
    if (key === "KEY_ON") {
      clearLine();
      set({ sto: false });
      return eraseCalculations();
    }
    if (key === "KEY_AC" && layer === "alpha") return false; // the Rust engine ignores it
    if (key === "KEY_AC" && layer === "shift") return startCalculate(); // OFF
    if (key === "KEY_MENU") {
      if (layer === "alpha") return false;
      const open = layer === "shift" ? { screen: "setup", page: 0, item: null, asking: null } : { screen: "menu", menuIndex: 0 };
      return set({ ...open, error: null, sto: false });
    }
    if (key === "KEY_AC" && state.screen !== "line") {
      return state.screen === "error" ? clearLine() : set({ screen: "line" });
    }
    if (state.screen === "error") {
      if (layer !== "main" || (key !== "KEY_LEFT" && key !== "KEY_RIGHT")) return true;
      return set({ screen: "line", error: null, caret: state.errorAt ?? state.caret });
    }
    if (state.screen === "menu") return pressInMenu(key, layer);
    if (state.screen === "setup") return pressInSetup(key);
    if (state.screen === "recall") return !(key in VARIABLE_OF_KEY) || recall(VARIABLE_OF_KEY[key]);

    if (state.sto) {
      set({ sto: false });
      if (key in VARIABLE_OF_KEY) return storeIn(VARIABLE_OF_KEY[key]);
    }
    const typed = TYPED[layer][key];
    if (typed) return type(typed, CONTINUES_ANS.has(typed) || (typed === "⌟" && layer === "main"));
    return ACTIONS[layer][key]?.(key) ?? false;
  }

  const clear = () => clearLine() && set({ calculationIndex: null, sto: false });
  const ACTIONS = {
    main: {
      KEY_AC: clear,
      KEY_DEL: deleteBack,
      KEY_LEFT: moveCaret,
      KEY_RIGHT: moveCaret,
      KEY_UP: formerCalculation,
      KEY_DOWN: formerCalculation,
      KEY_EQ: () => execute(false),
      KEY_STO: () => set({ sto: true }),
      KEY_MPLUS: () => addToMemory("M+"),
      KEY_SD: () => rewrite(nextForm),
      KEY_ENG: () => rewrite(shiftPower(-3)),
    },
    shift: {
      KEY_LEFT: jump,
      KEY_RIGHT: jump,
      KEY_UP: formerCalculation,
      KEY_DOWN: formerCalculation,
      KEY_EQ: () => execute(true),
      KEY_STO: openRecall,
      KEY_MPLUS: () => addToMemory("M-"),
      KEY_SD: () => rewrite(otherMixedForm),
      KEY_ENG: () => rewrite(shiftPower(3)),
    },
    alpha: {},
  };

  /** Shows that the key has no effect here. The state before it stays for another engine to take. */
  function refuse(before) {
    state = { ...before, screen: "error", error: NOT_SUPPORTED, layer: "main", refusedOn: before };
  }

  function pressKey(key) {
    const before = state;
    if (state.refusedOn) {
      // Not even ◀ and ▶ close the notice: they may be part of what is being typed
      if (key !== "KEY_ON" && key !== "KEY_AC") return frame();
      const { refusedOn, ...own } = state;
      state = { ...own, screen: "line" };
      // The other engine may still be on a list: one AC to leave it, one to clear the line
      if (refusedOn.screen !== "line") set({ keys: [...state.keys, "KEY_AC"] });
    }

    const layer = { KEY_SHIFT: "shift", KEY_ALPHA: "alpha" }[key];
    if (layer) {
      set({ layer: state.layer === layer ? "main" : layer });
      return frame();
    }
    const pressed = state.layer;
    set({ layer: "main" });
    if (!press(key, pressed)) {
      refuse({ ...before, layer: "main" });
      return frame();
    }
    set({ keys: [...state.keys, ...(pressed === "main" ? [] : [`KEY_${pressed.toUpperCase()}`]), key] });
    return frame();
  }

  /**
   * Another engine's state arrives as its keys. They count only when replaying them here needs no
   * refused key and ends on the same line; then the results on the way were the same too, except for
   * lines with templates, whose values `attempt` forgets.
   */
  function takeOver({ modeCode = "1", keyHistory: keys = [], lastFrame }) {
    if (String(modeCode) !== "1" || keys.length >= FOREIGN_KEYS_KEPT) return false;
    set({ keys: [], mathInput: true });
    for (const key of keys) {
      if (state.inDoubt && !["KEY_AC", "KEY_ON", "KEY_SD"].includes(key)) return false;
      pressKey(key);
      if (state.refusedOn) return false;
    }
    const { mathInput, result, foreignLine } = state;
    if (state.screen !== "line" || state.sto || !state.memory.M || (foreignLine && !(result && lastFrame))) return false;
    if (lastFrame) {
      const own = frame();
      const ending = mathInput ? ")".repeat(openTemplate(state.line)) : "";
      const settings = (list) => (list ?? []).filter((name) => /DEG|RAD|GRA|FIX|SCI|MEM|STO/.test(name)).join();
      if (lastFrame.screen !== own.screen || Boolean(lastFrame.showingResult) !== own.showingResult) return false;
      if (lastFrame.inputLine.replaceAll(IMPLIED_PARENTHESIS, "") !== own.inputLine + ending) return false;
      if (!foreignLine && lastFrame.cursorIndex !== own.cursorIndex) return false;
      if (settings(lastFrame.indicators) !== settings(own.indicators)) return false;
    }
    // Both calculated the line on the screen alike
    if (foreignLine && result.fresh) remember({ Ans: memorized(result.value) });
    if (mathInput) {
      eraseCalculations();
      set({ keys: [...state.keys, ...LINE_INPUT], mathInput: false });
    }
    return set({ inDoubt: false });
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
      const { refusedOn, ...own } = state;
      state = { ...own, layer: "main", keys: [...state.keys, "KEY_MENU", "KEY_1"] };
      startCalculate();
      if (String(nextModeCode) !== "1") refuse(state);
      return frame();
    },

    getFrame() {
      assertAlive();
      return frame();
    },

    exportState() {
      assertAlive();
      return {
        modelId: MODEL_ID,
        sourceBackend: PLUGIN_ID,
        modeCode: "1",
        keyHistory: [...state.keys],
        internal: structuredClone(state.refusedOn ?? state),
      };
    },

    importState(snapshot) {
      assertAlive();
      if (!snapshot || typeof snapshot !== "object") return;
      state = initialState();
      if (snapshot.sourceBackend === PLUGIN_ID && snapshot.internal) {
        state = structuredClone(snapshot.internal);
        return;
      }
      replaying = true;
      const taken = takeOver(snapshot);
      replaying = false;
      if (taken) return;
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
