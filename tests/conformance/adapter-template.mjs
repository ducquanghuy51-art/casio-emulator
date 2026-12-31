/**
 * Template adapter for plugging any CASIO fx-580VN X emulator implementation
 * into `tests/conformance/runner.mjs`.
 *
 * Copy this file, wire it to your emulator engine, and run:
 *   node tests/conformance/runner.mjs --adapter ./path/to/your-adapter.mjs
 */

export function createAdapter() {
  return {
    resetAll() {
      // TODO: Reset SETUP to defaults, clear memory, switch mode to Calculate
    },

    applySetup(_setup) {
      // TODO: Apply partial SETUP overrides (inputOutput, angleUnit, numberFormat,
      //       fractionResult, complexFormat, statFreq, eqnComplexRoots, tableMode,
      //       recurringDec, decimalMark, engineerSymbol)
    },

    setMode(_mode) {
      // TODO: Switch active calculation mode (Calculate, Complex, Base-N, Matrix,
      //       Vector, Statistics, Distribution, Table, Equation, Inequality, Verify, Ratio)
    },

    execute(testCase) {
      throw new Error(`Not implemented yet for case ${testCase.id} (mode=${testCase.mode})`);
    },
  };
}
