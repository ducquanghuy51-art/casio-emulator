/**
 * Acceptance checks for PLAN-006 (fixes for REV-008), grouped by plan task.
 *
 * Every check presses real keys on the engine. Kinds:
 *   img(png, keys…)          the Pixel-Exact LCD must equal the official 582x219 capture, 0 pixels off.
 *                            The caret may be in either blink phase. Several key sequences may be given
 *                            when the capture does not say which one was used; one of them must match.
 *   val(name, keys, want)    the last result line must equal `want` (string) or match it (RegExp).
 *   line(name, keys, want)   the input line sent by the engine must equal `want`.
 *   drawn(name, keys)        for screens without an official capture: the LCD must draw something other
 *                            than the unmapped-screen placeholder, with no missing glyph.
 *   sym(name, keys)          the expression must not show engine-internal names such as "integrate(".
 *   ind(name, keys, on, off) indicators that must be lit / unlit.
 *
 * Keys are KEY_ ids without the prefix; "RIGHT*3" repeats a key.
 */
const img = (png, ...keys) => ({ kind: "img", name: png, keys });
const val = (name, keys, want, extra = {}) => ({ kind: "val", name, keys: [keys], want, ...extra });
const line = (name, keys, want) => ({ kind: "line", name, keys: [keys], want });
const drawn = (name, keys) => ({ kind: "drawn", name, keys: [keys] });
const sym = (name, keys) => ({ kind: "sym", name, keys: [keys] });
const ind = (name, keys, on = [], off = []) => ({ kind: "ind", name, keys: [keys], on, off });
const js = { backend: "js-preview-v1" };

const MAT = "MENU 4 1 2 2 1 EQ 2 EQ 3 EQ 4 EQ AC";
const VCT = "MENU 5 1 3 1 EQ 2 EQ 3 EQ AC";
const STAT = "MENU 6 1 2 EQ 3 EQ AC";
const TABLE = "MENU 8 X PLUS 6 EQ X SQR MINUS X EQ";
const SIMUL = "MENU 9 1 2 1 EQ 2 EQ 3 EQ 1 EQ 1 EQ 1 EQ EQ";
const POLY2 = "MENU 9 2 2 1 EQ 3 EQ 2 EQ EQ";
const POLY3 = "MENU 9 2 3 1 EQ 3 EQ 2 EQ NEG 4 EQ EQ";
const INEQ2GE = "MENU NEG 2 3 1 EQ NEG 6 EQ 5 EQ";
const INEQ3 = "MENU NEG 3 1 1 EQ 3 EQ 1 EQ NEG 5 EQ";
// x⁴+2x³+3x²+4x−10 has exactly the captured roots −2.287909751 and 1.
const INEQ4 = "MENU NEG 4 1 1 EQ 2 EQ 3 EQ 4 EQ NEG 1 0 EQ EQ";
const SETUP = ["SHIFT MENU", "SHIFT MENU DOWN", "SHIFT MENU DOWN*2", "SHIFT MENU DOWN*3"];
const steps = (from, to, f) => Array.from({ length: to - from + 1 }, (_, i) => f(from + i));

/** Plan structure. `manual` tasks take their state from the checkbox in PLAN-006. */
export const MILESTONES = [
  ["M0", "Đo lường", [["T0.1", "Bộ đo tiến độ và baseline", "manual"]]],
  ["M1", "Giá trị sai không báo lỗi", [
    ["T1.1", "`STO` tính biểu thức trước khi lưu"],
    ["T1.2", "Khuôn nhập hỗn số"],
    ["T1.3", "Tách tiền tố kỹ thuật khỏi biến"],
  ]],
  ["M2", "Menu và danh sách", [
    ["T2.1", "Trường `view` trong khung hình engine"],
    ["T2.2", "Trích glyph còn thiếu, lưới menu nhỏ"],
    ["T2.3", "`SETUP` và `RESET`"],
    ["T2.4", "`OPTN` mọi chế độ"],
    ["T2.5", "`CONST`, `CONV`, `RECALL`"],
    ["T2.6", "Di chuyển trong `MENU`"],
    ["T2.7", "Màn hình vào chế độ, câu hỏi chọn cỡ"],
  ]],
  ["M3", "Lưới nhập, form, kết quả", [
    ["T3.1", "`CALC` và `SOLVE`"],
    ["T3.2", "Matrix và Vector"],
    ["T3.3", "Statistics"],
    ["T3.4", "Distribution"],
    ["T3.5", "Table"],
    ["T3.6", "Equation"],
    ["T3.7", "Inequality"],
    ["T3.8", "Ratio"],
    ["T3.9", "Base-N, Verify, Complex"],
  ]],
  ["M4", "Ký hiệu toán 2D", [
    ["T4.1", "`∫` `d/dx` `Σ` `∏`"],
    ["T4.2", "`log_a` `∛` `ⁿ√` và các khuôn mũ"],
    ["T4.3", "Ký hiệu một dòng trên từng phím"],
    ["T4.4", "Cuộn dòng dài"],
    ["T4.5", "Chế độ LineI"],
    ["T4.6", "Định dạng kết quả"],
    ["T4.7", "LCD Classic và Math2D", "manual"],
  ]],
  ["M5", "Phím và phép toán còn thiếu", [
    ["T5.1", "Độ phút giây `°′″`"],
    ["T5.2", "Số tuần hoàn"],
    ["T5.3", "Đa câu lệnh `:` và `Disp`"],
    ["T5.4", "Lặp lại `CALC`; `CALC`, `M±` trong Complex"],
    ["T5.5", "Biến thống kê trong biểu thức"],
    ["T5.6", "Tách nhóm chữ số"],
    ["T5.7", "Menu tiếng Việt", "manual"],
    ["T5.8", "`ENG←` lần bấm đầu"],
  ]],
  ["M6", "Engine dự phòng và nghiệm thu", [
    ["T6.1", "`js-preview-v1` không trả số sai"],
    ["T6.2", "Chạy đủ cổng kiểm định, viết báo cáo", "manual"],
  ]],
];

export const TASKS = {
  // ---- M1: wrong values --------------------------------------------------------------------
  "T1.1": [
    val("3+4 STO A rồi gọi A", "3 PLUS 4 STO NEG AC ALPHA NEG EQ", "7"),
    val("Ans cũ = 5, 3+4 STO A rồi gọi A", "5 EQ AC 3 PLUS 4 STO NEG AC ALPHA NEG EQ", "7"),
    val("3+4 STO x rồi gọi x", "3 PLUS 4 STO LPAREN AC X EQ", "7"),
    val("5 = STO A vẫn đúng", "5 EQ STO NEG AC ALPHA NEG EQ", "5"),
    val("4×6 STO phím x (PDF tr. 49)", "4 MUL 6 STO X AC X EQ", "24"),
    line("Dòng nhập 3+5→A (PDF tr. 49)", "3 PLUS 5 STO NEG", "3+5→A"),
    val("7 STO M ghi đè M = 5", "5 MPLUS AC 7 STO MPLUS AC ALPHA MPLUS EQ", "7"),
    val("RECALL A = 5 rồi STO B", "5 STO NEG AC 9 EQ SHIFT STO NEG STO DMS AC ALPHA DMS EQ", "5"),
  ],
  "T1.2": [
    img("shift-keys/01-shift-mixed-fraction.png", "SHIFT FRAC"),
    val("2 1/3 nhập bằng khuôn hỗn số", "SHIFT FRAC 2 RIGHT 1 RIGHT 3 EQ", "7/3"),
    val("2 1/3 + 1", "SHIFT FRAC 2 RIGHT 1 RIGHT 3 RIGHT PLUS 1 EQ", "10/3"),
    val("2⌟1⌟3 ở LineI (PDF tr. 34)", "SHIFT MENU 1 3 2 FRAC 1 FRAC 3 EQ", /^7[/⌟]3$/),
  ],
  "T1.3": [
    val("5M (mêga), Engineer Symbol Off", "5 OPTN 3 7 EQ", /^5000000$|^5×10\^6$/),
    val("5E (êxa), Engineer Symbol Off", "5 OPTN 3 DMS EQ", "5×10^18"),
    val("2M với biến M = 5, Engineer Symbol On", "5 EQ STO MPLUS SHIFT MENU 4 1 AC 2 ALPHA MPLUS EQ", "10"),
    val("2M với biến M = 5, Engineer Symbol Off", "5 EQ STO MPLUS AC 2 ALPHA MPLUS EQ", "10"),
    val("999k + 25k, Engineer Symbol On (PDF tr. 41)", "SHIFT MENU 4 1 9 9 9 OPTN 3 6 PLUS 2 5 OPTN 3 6 EQ", "1.024𝐌"),
  ],

  // ---- M2: menus and lists -----------------------------------------------------------------
  "T2.1": [
    drawn("Màn hình chọn loại Statistics", "MENU 6"),
    drawn("Kết quả 1-Variable", `${STAT} OPTN 2`),
    drawn("Danh sách Distribution", "MENU 7 DOWN 1"),
    drawn("Hệ số Simul", "MENU 9 1 2"),
  ],
  "T2.2": [
    img("shift-keys/33-shift-const-universal.png", "SHIFT 7 1"),
    img("shift-keys/34-shift-const-electromagnetic.png", "SHIFT 7 2"),
    img("shift-keys/35-shift-const-atomic-nuclear.png", "SHIFT 7 3"),
    img("shift-keys/36-shift-const-physico-chem.png", "SHIFT 7 4"),
    img("modes-and-editors/20-optn-angle-unit.png", "OPTN 2"),
    img("modes-and-editors/21-optn-hyperbolic-func.png", "OPTN 1"),
    img("modes-and-editors/22-optn-engineer-symbol.png", "OPTN 3"),
  ],
  "T2.3": [
    img("setup-and-indicators/01-setup-p1.png", SETUP[0]),
    img("setup-and-indicators/02-setup-p2.png", SETUP[1]),
    img("setup-and-indicators/03-setup-p3.png", SETUP[2]),
    img("setup-and-indicators/04-setup-p4.png", SETUP[3]),
    img("setup-and-indicators/06-setup-input-output.png", `${SETUP[0]} 1`),
    img("setup-and-indicators/07-setup-angle-unit.png", `${SETUP[0]} 2`),
    img("setup-and-indicators/12-setup-number-format.png", `${SETUP[0]} 3`),
    img("setup-and-indicators/13-setup-number-format-fix.png", `${SETUP[0]} 3 1`),
    img("setup-and-indicators/15-setup-number-format-sci.png", `${SETUP[0]} 3 2`),
    img("setup-and-indicators/17-setup-number-format-norm.png", `${SETUP[0]} 3 3`),
    img("setup-and-indicators/20-setup-engineer-symbol.png", `${SETUP[0]} 4`),
    img("setup-and-indicators/22-setup-fraction-result.png", `${SETUP[1]} 1`),
    img("setup-and-indicators/19-setup-complex-format.png", `${SETUP[1]} 2`),
    img("setup-and-indicators/23-setup-statistics-freq.png", `${SETUP[1]} 3`),
    img("setup-and-indicators/24-setup-equation-complex-result.png", `${SETUP[1]} 4`),
    img("setup-and-indicators/25-setup-table-funcs.png", `${SETUP[2]} 1`),
    img("setup-and-indicators/26-setup-recurring-dec.png", `${SETUP[2]} 2`),
    img("setup-and-indicators/27-setup-decimal-mark.png", `${SETUP[2]} 3`),
    img("setup-and-indicators/28-setup-digit-separator.png", `${SETUP[2]} 4`),
    img("setup-and-indicators/29-setup-language.png", `${SETUP[3]} 1`),
    img("setup-and-indicators/30-setup-contrast.png", `${SETUP[3]} 2`),
    img("shift-keys/22-shift-reset-menu.png", "SHIFT 9"),
    img("setup-and-indicators/31-reset-confirm-setup.png", "SHIFT 9 1"),
    img("setup-and-indicators/32-reset-done-setup.png", "SHIFT 9 1 EQ"),
    img("setup-and-indicators/33-reset-confirm-memory.png", "SHIFT 9 2"),
    img("setup-and-indicators/34-reset-done-memory.png", "SHIFT 9 2 EQ"),
    img("setup-and-indicators/35-reset-confirm-init-all.png", "SHIFT 9 3"),
    img("setup-and-indicators/36-reset-done-init-all.png", "SHIFT 9 3 EQ"),
  ],
  "T2.4": [
    img("primary-keys/01-primary-optn-calc.png", "OPTN"),
    img("modes-and-editors/64-complex-optn-p1.png", "MENU 2 OPTN"),
    img("modes-and-editors/65-complex-optn-p2.png", "MENU 2 OPTN DOWN"),
    img("modes-and-editors/68-basen-optn-p1.png", "MENU 3 OPTN"),
    img("modes-and-editors/69-basen-optn-p2.png", "MENU 3 OPTN DOWN"),
    img("modes-and-editors/05-matrix-optn-p1.png", `${MAT} OPTN`),
    img("modes-and-editors/06-matrix-optn-p2.png", `${MAT} OPTN DOWN`),
    img("modes-and-editors/07-matrix-optn-p3.png", `${MAT} OPTN DOWN*2`),
    img("modes-and-editors/70-vector-optn-p1.png", `${VCT} OPTN`),
    img("modes-and-editors/71-vector-optn-p2.png", `${VCT} OPTN DOWN`),
    img("modes-and-editors/12-stat-1var-optn-p1.png", `${STAT} OPTN`),
    img("modes-and-editors/67-stat-1var-optn-norm-dist.png", `${STAT} OPTN DOWN 4`),
    img("modes-and-editors/72-verify-optn-p1.png", "MENU DMS OPTN"),
    drawn("Statistics OPTN trang 2", `${STAT} OPTN DOWN`),
  ],
  "T2.5": [
    img("shift-keys/17-shift-const-p1.png", "SHIFT 7"),
    img("shift-keys/18-shift-const-p2.png", "SHIFT 7 DOWN"),
    img("shift-keys/37-shift-const-adopted-values.png", "SHIFT 7 DOWN 1"),
    img("shift-keys/38-shift-const-other.png", "SHIFT 7 DOWN 2"),
    img("shift-keys/19-shift-conv-p1.png", "SHIFT 8"),
    img("shift-keys/20-shift-conv-p2.png", "SHIFT 8 DOWN"),
    img("shift-keys/21-shift-conv-p3.png", "SHIFT 8 DOWN*2"),
    img("shift-keys/31-shift-conv-energy.png", "SHIFT 8 DOWN 3"),
    img("shift-keys/32-shift-conv-power.png", "SHIFT 8 DOWN 4"),
    img("shift-keys/14-shift-recall-vars.png", "SHIFT STO"),
  ],
  "T2.6": [
    ...["01-menu-1-calculate", "02-menu-2-complex", "03-menu-3-base-n", "04-menu-4-matrix", "05-menu-5-vector",
      "06-menu-6-statistics", "07-menu-7-distribution", "08-menu-8-table", "09-menu-9-equation-func",
      "10-menu-a-inequality", "11-menu-b-verify", "12-menu-c-ratio"]
      .map((n, i) => img(`menu/${n}.png`, i === 0 ? "MENU" : `MENU RIGHT*${i}`)),
    img("mode-entry/02-mode-2-complex.png", "MENU RIGHT EQ"),
  ],
  "T2.7": [
    img("mode-entry/01-mode-1-calculate.png", "AC"),
    img("mode-entry/02-mode-2-complex.png", "MENU 2"),
    img("mode-entry/03-mode-3-base-n.png", "MENU 3"),
    img("mode-entry/04-mode-4-matrix.png", "MENU 4"),
    img("mode-entry/05-mode-5-vector.png", "MENU 5"),
    img("mode-entry/06-mode-6-statistics-p1.png", "MENU 6"),
    img("mode-entry/07-mode-6-statistics-p2.png", "MENU 6 DOWN"),
    img("mode-entry/08-mode-7-distribution-p1.png", "MENU 7"),
    img("mode-entry/09-mode-7-distribution-p2.png", "MENU 7 DOWN"),
    img("mode-entry/10-mode-8-table.png", "MENU 8"),
    img("mode-entry/11-mode-9-equation-func.png", "MENU 9"),
    img("mode-entry/12-mode-a-inequality.png", "MENU NEG"),
    img("mode-entry/13-mode-b-verify.png", "MENU DMS"),
    img("mode-entry/14-mode-c-ratio.png", "MENU INV"),
    img("modes-and-editors/23-eqn-simul-unknowns-prompt.png", "MENU 9 1"),
    img("modes-and-editors/36-eqn-poly-degree-prompt.png", "MENU 9 2"),
    img("modes-and-editors/51-ineq-deg2-sign-select.png", "MENU NEG 2"),
    img("modes-and-editors/60-ineq-deg4-sign-select.png", "MENU NEG 4"),
  ],

  // ---- M3: editors, forms, results -----------------------------------------------------------
  "T3.1": [
    img("calc-results-and-errors/25-calc-var-prompt-x.png", "X PLUS ALPHA RPAREN CALC"),
    img("calc-results-and-errors/19-calc-result-with-scroll-up.png", "X SQR MINUS X CALC 6 EQ EQ"),
    img("calc-results-and-errors/16-solve-equation-input.png", "X SQR MINUS X ALPHA CALC 0"),
    img("calc-results-and-errors/17-solve-initial-value-prompt.png", "X SQR MINUS X ALPHA CALC 0 SHIFT CALC 5 EQ", "X SQR MINUS X ALPHA CALC 0 SHIFT CALC 5"),
    img("calc-results-and-errors/18-solve-result-lr-zero.png", "X SQR MINUS X ALPHA CALC 0 SHIFT CALC 5 EQ EQ"),
    img("calc-results-and-errors/21-error-variable-error.png", "5 SHIFT CALC"),
    img("calc-results-and-errors/22-error-cannot-solve.png", "X SQR PLUS 1 ALPHA CALC 0 SHIFT CALC 1 EQ EQ"),
  ],
  "T3.2": [
    img("modes-and-editors/01-matrix-rows-prompt.png", "MENU 4 1"),
    img("modes-and-editors/02-matrix-cols-prompt.png", "MENU 4 1 2"),
    img("modes-and-editors/03-matrix-editor-2x2.png", "MENU 4 1 2 2"),
    img("modes-and-editors/04-matrix-calc-idle.png", "MENU 4 1 2 2 AC"),
    img("modes-and-editors/89-matrix-result-matans-2x2.png", `${MAT} 2 MUL OPTN 3 EQ`),
    img("modes-and-editors/83-vector-dimension-prompt.png", "MENU 5 1"),
    img("modes-and-editors/84-vector-editor-vcta-3d.png", "MENU 5 1 3"),
    img("modes-and-editors/85-vector-result-vctans-3d.png", `${VCT} 2 MUL OPTN 3 EQ`),
    img("calc-results-and-errors/20-error-dimension-error.png", "MENU 4 1 2 2 AC OPTN 3 PLUS OPTN 4 EQ", "MENU 4 1 2 2 AC OPTN 4 EQ"),
  ],
  "T3.3": [
    img("modes-and-editors/08-stat-1var-table-empty.png", "MENU 6 1"),
    img("modes-and-editors/09-stat-1var-table-typing-2.png", "MENU 6 1 2"),
    img("modes-and-editors/10-stat-1var-table-row1-eq-2.png", "MENU 6 1 2 EQ"),
    img("modes-and-editors/11-stat-1var-calc-idle.png", STAT),
    img("modes-and-editors/13-stat-1var-calc-results-p1.png", `${STAT} OPTN 2`),
    drawn("Kết quả hồi quy y=a+bx", "MENU 6 2 1 EQ 2 EQ 3 EQ UP*3 RIGHT 2 EQ 4 EQ 7 EQ AC OPTN 3"),
  ],
  "T3.4": [
    img("modes-and-editors/86-dist-normal-pd-input.png", "MENU 7 1 2 EQ 3 EQ 4 EQ", "MENU 7 1 2 EQ 3 EQ 4"),
    img("modes-and-editors/87-dist-normal-pd-result.png", "MENU 7 1 2 EQ 3 EQ 4 EQ EQ"),
    img("calc-results-and-errors/33-dist-inverse-normal-area-0.png", "MENU 7 3 EQ*4", "MENU 7 3 0 EQ EQ*3"),
    drawn("Binomial PD: chọn List/Variable", "MENU 7 4"),
    drawn("Binomial PD: nhập List", "MENU 7 4 1"),
  ],
  "T3.5": [
    img("modes-and-editors/15-table-fx-input-x-plus-6.png", "MENU 8 X PLUS 6"),
    img("modes-and-editors/16-table-gx-prompt.png", "MENU 8 X PLUS 6 EQ"),
    img("modes-and-editors/17-table-gx-input-x2-minus-x.png", "MENU 8 X PLUS 6 EQ X SQR MINUS X"),
    img("modes-and-editors/18-table-range-dialog.png", TABLE),
    img("modes-and-editors/19-table-output-3col-grid.png", `${TABLE} EQ*4`, `${TABLE} 1 EQ 5 EQ 1 EQ EQ`),
    img("calc-results-and-errors/23-error-range-error.png", "MENU 8 X EQ EQ 1 EQ 1 0 0 EQ 1 EQ EQ"),
  ],
  "T3.6": [
    img("modes-and-editors/24-eqn-simul2-grid-init.png", "MENU 9 1 2"),
    img("modes-and-editors/25-eqn-simul2-typing-1.png", "MENU 9 1 2 1"),
    img("modes-and-editors/26-eqn-simul2-coeff-x1-eq-1.png", "MENU 9 1 2 1 EQ LEFT"),
    img("modes-and-editors/27-eqn-simul2-coeff-y1-eq-2.png", "MENU 9 1 2 1 EQ 2 EQ LEFT"),
    img("modes-and-editors/28-eqn-simul2-typing-rhs-3.png", "MENU 9 1 2 1 EQ 2 EQ 3"),
    img("modes-and-editors/29-eqn-simul2-root-x.png", SIMUL),
    img("modes-and-editors/30-eqn-simul2-root-y.png", `${SIMUL} DOWN`),
    img("modes-and-editors/31-eqn-simul3-grid-left.png", "MENU 9 1 3"),
    img("modes-and-editors/32-eqn-simul3-grid-right.png", "MENU 9 1 3 RIGHT*3"),
    img("modes-and-editors/33-eqn-simul4-grid-col1.png", "MENU 9 1 4"),
    img("modes-and-editors/34-eqn-simul4-grid-col2.png", "MENU 9 1 4 RIGHT*3"),
    img("modes-and-editors/35-eqn-simul4-grid-col3.png", "MENU 9 1 4 RIGHT*4"),
    img("modes-and-editors/37-eqn-poly2-editor-init.png", "MENU 9 2 2"),
    img("modes-and-editors/38-eqn-poly2-root-x1.png", POLY2),
    img("modes-and-editors/39-eqn-poly2-root-x2.png", `${POLY2} DOWN`),
    img("modes-and-editors/40-eqn-poly2-min-x.png", `${POLY2} DOWN*2`),
    img("modes-and-editors/41-eqn-poly2-min-y.png", `${POLY2} DOWN*3`),
    img("modes-and-editors/42-eqn-poly3-editor-init.png", "MENU 9 2 3"),
    img("modes-and-editors/43-eqn-poly3-root-x1.png", POLY3),
    img("modes-and-editors/44-eqn-poly3-root-x2-left.png", `${POLY3} DOWN`),
    img("modes-and-editors/45-eqn-poly3-root-x2-right.png", ...steps(1, 12, (n) => `${POLY3} DOWN RIGHT*${n}`)),
    img("modes-and-editors/46-eqn-poly3-root-x3-left.png", `${POLY3} DOWN*2`),
    img("modes-and-editors/47-eqn-poly3-local-max-x.png", `${POLY3} DOWN*3`),
    img("modes-and-editors/48-eqn-poly3-local-max-y.png", `${POLY3} DOWN*4`),
    img("modes-and-editors/49-eqn-poly3-local-min-x.png", `${POLY3} DOWN*5`),
    img("modes-and-editors/50-eqn-poly3-local-min-y.png", `${POLY3} DOWN*6`),
  ],
  "T3.7": [
    img("modes-and-editors/52-ineq-deg2-gt-editor-empty.png", "MENU NEG 2 1"),
    img("modes-and-editors/53-ineq-solution-all-real.png", "MENU NEG 2 1 1 EQ 0 EQ 1 EQ EQ"),
    img("modes-and-editors/54-ineq-deg2-gt-solution.png", "MENU NEG 2 1 1 EQ NEG 6 EQ 5 EQ EQ"),
    img("modes-and-editors/55-ineq-deg2-ge-editor-filled.png", INEQ2GE, `${INEQ2GE} LEFT*2`, `${INEQ2GE} UP`),
    img("modes-and-editors/56-ineq-deg2-ge-solution.png", `${INEQ2GE} EQ`),
    img("modes-and-editors/57-ineq-deg3-gt-editor-empty.png", "MENU NEG 3 1"),
    img("modes-and-editors/58-ineq-deg3-gt-editor-filled.png", INEQ3),
    img("modes-and-editors/59-ineq-deg3-gt-solution.png", `${INEQ3} EQ`),
    img("modes-and-editors/61-ineq-deg4-gt-editor-empty.png", "MENU NEG 4 1"),
    img("modes-and-editors/62-ineq-deg4-gt-solution-left.png", INEQ4),
    img("modes-and-editors/63-ineq-deg4-gt-solution-right.png", ...steps(1, 12, (n) => `${INEQ4} RIGHT*${n}`)),
  ],
  "T3.8": [
    img("modes-and-editors/76-ratio-editor-active-a.png", "MENU INV 1"),
    img("modes-and-editors/75-ratio-editor-active-d.png", "MENU INV 1 2 EQ 3 EQ 6 EQ"),
    img("modes-and-editors/88-ratio-result-x-4.png", "MENU INV 1 2 EQ 3 EQ 6 EQ EQ"),
  ],
  "T3.9": [
    img("modes-and-editors/79-basen-result-dec-255.png", "MENU 3 2 5 5 EQ"),
    img("modes-and-editors/80-basen-result-hex-ff.png", "MENU 3 2 5 5 EQ POW"),
    img("calc-results-and-errors/32-basen-hex-00abcdef.png", "MENU 3 1 1 2 5 9 3 7 5 EQ POW"),
    img("modes-and-editors/81-basen-result-bin-32bit.png", "MENU 3 2 5 5 EQ LOG_BASE"),
    img("modes-and-editors/82-basen-result-oct-377.png", "MENU 3 2 5 5 EQ LN"),
    img("modes-and-editors/73-verify-result-true.png", "MENU DMS 2 PLUS 3 OPTN 1 5 EQ"),
    img("modes-and-editors/74-verify-result-false.png", "MENU DMS 2 PLUS 3 OPTN 1 6 EQ"),
    img("modes-and-editors/77-complex-result-rect-2d.png", "MENU 2 LPAREN 1 PLUS ENG RPAREN DIV 2 EQ"),
    img("modes-and-editors/78-complex-result-polar-2d.png", "MENU 2 LPAREN 1 PLUS ENG RPAREN DIV 2 EQ OPTN DOWN 1 EQ"),
  ],

  // ---- M4: 2D notation -----------------------------------------------------------------------
  "T4.1": [
    img("primary-keys/02-primary-integral-2d.png", "INT"),
    img("shift-keys/07-shift-derivative.png", "SHIFT INT"),
    img("shift-keys/08-shift-summation.png", "SHIFT X"),
    img("alpha-keys/13-alpha-product-2d.png", "ALPHA X"),
    sym("∫ x² từ 0 đến 1", "INT X SQR RIGHT 0 RIGHT 1 EQ"),
    sym("d/dx x² tại 3", "SHIFT INT X SQR RIGHT 3 EQ"),
    sym("Σ x từ 1 đến 5", "SHIFT X X RIGHT 1 RIGHT 5 EQ"),
    sym("∏ x từ 1 đến 5", "ALPHA X X RIGHT 1 RIGHT 5 EQ"),
  ],
  "T4.2": [
    img("primary-keys/08-primary-log-base-2d.png", "LOG_BASE"),
    img("shift-keys/02-shift-cbrt.png", "SHIFT SQRT"),
    img("shift-keys/04-shift-nth-root.png", "SHIFT POW"),
    img("shift-keys/05-shift-pow10.png", "SHIFT LOG_BASE"),
    img("shift-keys/06-shift-exp-e.png", "SHIFT LN"),
    img("shift-keys/03-shift-cube.png", "SHIFT SQR"),
    img("primary-keys/06-primary-square-2d.png", "SQR"),
    img("primary-keys/12-primary-reciprocal-2d.png", "INV"),
    img("primary-keys/07-primary-power-2d.png", "POW"),
    img("primary-keys/04-primary-fraction-2d.png", "FRAC"),
    img("primary-keys/05-primary-sqrt-2d.png", "SQRT"),
    img("shift-keys/15-shift-abs-2d.png", "SHIFT LPAREN"),
    img("calc-results-and-errors/24-frac-2d-num-1-cursor.png", "FRAC 1"),
    img("calc-results-and-errors/34-superscript-digits-0-9.png", "1 POW 0 RIGHT 1 POW 1 RIGHT 1 POW 2 RIGHT 1 POW 3 RIGHT 1 POW 4 RIGHT 1 POW 5 RIGHT 1 POW 6 RIGHT 1 POW 7 RIGHT 1 POW 8 RIGHT 1 POW 9"),
    sym("log₂(8)", "LOG_BASE 2 RIGHT 8 EQ"),
    drawn("∛8", "SHIFT SQRT 8 EQ"),
  ],
  "T4.3": [
    img("shift-keys/11-shift-asin.png", "SHIFT SIN"),
    img("shift-keys/12-shift-acos.png", "SHIFT COS"),
    img("shift-keys/13-shift-atan.png", "SHIFT TAN"),
    img("primary-keys/19-primary-exp10.png", "EXP"),
    sym("1.5×10³ khi nhập", "1 DOT 5 EXP 3"),
    sym("Hằng số h", "SHIFT 7 1 1"),
    sym("5 in▸cm", "5 SHIFT 8 1 1"),
    sym("sinh⁻¹(1)", "OPTN 1 4 1 RPAREN EQ"),
    img("primary-keys/10-primary-negation.png", "NEG"),
    img("primary-keys/11-primary-dms-deg.png", "DMS"),
    img("shift-keys/23-shift-npr.png", "SHIFT MUL"),
    img("shift-keys/24-shift-ncr.png", "SHIFT DIV"),
    img("shift-keys/10-shift-factorial.png", "SHIFT INV"),
    img("alpha-keys/01-alpha-vars-abcdefmxyz.png", "ALPHA NEG ALPHA DMS ALPHA INV ALPHA SIN ALPHA COS ALPHA TAN ALPHA MPLUS ALPHA LPAREN ALPHA RPAREN ALPHA SD"),
    img("alpha-keys/02-alpha-gcd.png", "ALPHA MUL"),
    img("alpha-keys/03-alpha-lcm.png", "ALPHA DIV"),
    img("alpha-keys/04-alpha-int.png", "ALPHA PLUS"),
    img("alpha-keys/05-alpha-intg.png", "ALPHA MINUS"),
    img("alpha-keys/06-alpha-ranint.png", "ALPHA DOT"),
    img("alpha-keys/07-alpha-euler-e.png", "ALPHA EXP"),
    img("alpha-keys/08-alpha-preans.png", "ALPHA ANS"),
    img("alpha-keys/09-alpha-equals.png", "ALPHA CALC"),
    img("alpha-keys/10-alpha-div-remainder.png", "ALPHA FRAC"),
    img("alpha-keys/12-alpha-colon.png", "ALPHA INT"),
    img("primary-keys/03-primary-var-x.png", "X"),
    img("primary-keys/09-primary-ln.png", "LN"),
    img("primary-keys/13-primary-sin.png", "SIN"),
    img("primary-keys/14-primary-cos.png", "COS"),
    img("primary-keys/15-primary-tan.png", "TAN"),
    img("primary-keys/16-primary-sto.png", "STO"),
    img("primary-keys/17-primary-lparen.png", "LPAREN"),
    img("primary-keys/18-primary-rparen.png", "RPAREN"),
    img("primary-keys/20-primary-ans.png", "ANS"),
    img("shift-keys/09-shift-log10.png", "SHIFT NEG"),
    img("shift-keys/16-shift-comma.png", "SHIFT RPAREN"),
    img("shift-keys/25-shift-pol.png", "SHIFT PLUS"),
    img("shift-keys/26-shift-rec.png", "SHIFT MINUS"),
    img("shift-keys/27-shift-rnd.png", "SHIFT 0"),
    img("shift-keys/28-shift-ran.png", "SHIFT DOT"),
    img("shift-keys/29-shift-pi.png", "SHIFT EXP"),
    img("shift-keys/30-shift-percent.png", "SHIFT ANS"),
    img("modes-and-editors/66-complex-conjg-input.png", "MENU 2 OPTN 2"),
    img("chars-and-modifiers/01-digits-ops-normal.png", "0 1 2 3 4 5 6 7 8 9 MUL DIV MINUS PLUS DOT"),
    img("chars-and-modifiers/02-digits-ops-shift.png", "0 1 2 3 4 5 6 7 8 9 MUL DIV MINUS PLUS DOT SHIFT"),
    img("chars-and-modifiers/03-digits-ops-alpha.png", "0 1 2 3 4 5 6 7 8 9 MUL DIV MINUS PLUS DOT ALPHA"),
  ],
  "T4.4": [
    img("calc-results-and-errors/01-overflow-both-arrows-insert.png", "1 EQ AC 8 8 5 5 0 0 1 7 8 8 8 6 6 7 7 5 5 5 5 5 5 LEFT*5"),
    img("calc-results-and-errors/02-overflow-right-arrow-only.png", "1 EQ AC 8 8 5 5 0 0 1 7 8 8 8 6 6 7 7 5 5 5 5 5 5 LEFT*21"),
    img("calc-results-and-errors/03-overflow-left-arrow-only.png", "1 EQ AC 8 8 5 5 0 0 1 7 8 8 8 6 6 7 7 5 5 5 5 5 5"),
    img("calc-results-and-errors/04-overflow-both-arrows-overwrite.png", "1 EQ AC 8 8 5 5 0 0 1 7 8 8 8 6 6 7 7 5 5 5 5 5 5 LEFT*5 SHIFT DEL"),
    img("calc-results-and-errors/12-result-pol-3-4.png", "SHIFT PLUS 3 SHIFT RPAREN 4 RPAREN EQ"),
    img("calc-results-and-errors/28-result-rec-2-60.png", "SHIFT MINUS 2 SHIFT RPAREN 6 0 RPAREN EQ"),
  ],
  "T4.5": [
    img("calc-results-and-errors/31-result-lineio-eng-left-123.png", "SHIFT MENU 1 3 1 2 3 EQ UP SHIFT ENG"),
    // `_` is the overwrite cursor of LineI: manual, p. 20
    img("calc-results-and-errors/05-lineio-1div2-underscore-cursor.png", "SHIFT MENU 1 3 SHIFT DEL 1 DIV 2"),
    drawn("√(2) ở LineI", "SHIFT MENU 1 3 SQRT 2 RPAREN EQ"),
    drawn("∛(8) ở LineI", "SHIFT MENU 1 3 SHIFT SQRT 8 RPAREN EQ"),
  ],
  "T4.6": [
    img("calc-results-and-errors/07-result-scientific-2pow50.png", "2 POW 5 0 EQ"),
    img("calc-results-and-errors/08-result-2d-nested-sqrt-frac.png", "SQRT 2 PLUS 1 FRAC 2 EQ", "SQRT 2 PLUS FRAC 1 DOWN 2 EQ"),
    img("calc-results-and-errors/09-result-2d-sqrt-plus-frac.png", "SQRT 2 RIGHT PLUS 1 FRAC 2 EQ"),
    img("calc-results-and-errors/10-result-div-remainder.png", "1 7 ALPHA FRAC 5 EQ"),
    img("calc-results-and-errors/11-result-prime-fact-360.png", "3 6 0 EQ SHIFT DMS"),
    img("calc-results-and-errors/13-error-math-error.png", "1 DIV 0 EQ"),
    img("calc-results-and-errors/15-error-syntax-error.png", "1 MUL EQ"),
    img("calc-results-and-errors/26-result-mixed-fraction-2-1-3.png", "SHIFT MENU DOWN 1 1 7 DIV 3 EQ"),
    img("calc-results-and-errors/29-calc-idle-with-history-up.png", "1 EQ AC"),
    img("calc-results-and-errors/30-result-eng-symbol-1200-comma.png", "SHIFT MENU DOWN*2 3 2 SHIFT MENU 4 1 1 2 0 0 EQ"),
    img("setup-and-indicators/05-ind-mem-1mplus.png", "1 MPLUS"),
  ],

  // ---- M5: operations and keys -----------------------------------------------------------------
  "T5.1": [
    img("calc-results-and-errors/27-result-dms-1-30-0.png", "1 DOT 5 EQ DMS"),
    val("2°30′0″", "2 DMS 3 0 DMS 0 DMS EQ", `2°30'0"`),
    val("2°20′30″ + 0°39′30″", "2 DMS 2 0 DMS 3 0 DMS PLUS 0 DMS 3 9 DMS 3 0 DMS EQ", `3°0'0"`),
  ],
  "T5.2": [
    img("alpha-keys/11-alpha-recurring-block.png", "ALPHA SQRT"),
    img("calc-results-and-errors/06-result-recurring-1div7.png", "SHIFT MENU DOWN*2 2 1 1 DIV 7 EQ SD", "SHIFT MENU DOWN*2 2 1 1 DIV 7 EQ"),
    val("0.(3) nhập bằng ALPHA √", "0 DOT ALPHA SQRT 3 EQ", "1/3"),
  ],
  "T5.3": [
    img("calc-results-and-errors/14-ind-disp-multistatement-1colon2.png", "1 ALPHA INT 2 EQ"),
    val("1+1:3+3, lần = thứ nhất", "1 PLUS 1 ALPHA INT 3 PLUS 3 EQ", "2"),
    val("1+1:3+3, lần = thứ hai", "1 PLUS 1 ALPHA INT 3 PLUS 3 EQ EQ", "6"),
    ind("Disp không sáng ở nghiệm phương trình", SIMUL, [], ["IND_DISP"]),
    ind("Disp không sáng ở bảng kết quả", "MENU 8 X EQ EQ 1 EQ 3 EQ 1 EQ EQ", [], ["IND_DISP"]),
  ],
  // Manual, p. 75: `=` stores the last value, a second `=` calculates
  "T5.4": [
    val("CALC với y=x², x=3", "ALPHA RPAREN ALPHA CALC X SQR CALC 3 EQ EQ", "9"),
    val("CALC lặp lại: = rồi x=4", "ALPHA RPAREN ALPHA CALC X SQR CALC 3 EQ EQ EQ 4 EQ EQ", "16"),
    val("CALC lặp lại với x+1: = rồi x=6", "X PLUS 1 CALC 4 EQ EQ EQ 6 EQ EQ", "7"),
    val("CALC trong Complex: x+i, x=2", "MENU 2 X PLUS ENG CALC 2 EQ EQ", "2+i"),
    val("M+ trong Complex", "MENU 2 5 MPLUS AC ALPHA MPLUS EQ", "5"),
    val("M− trong Complex", "MENU 2 5 SHIFT MPLUS AC ALPHA MPLUS EQ", "-5"),
  ],
  "T5.5": [
    val("x̄ gọi trong biểu thức (dữ liệu 2, 3)", `${STAT} OPTN DOWN 2 1 EQ`, /^(2\.5|5\/2)$/),
    val("Σx gọi trong biểu thức (dữ liệu 2, 3)", `${STAT} OPTN DOWN 1 1 EQ`, "5"),
    val("P(0) ra 0.5", `${STAT} OPTN DOWN 4 1 0 RPAREN EQ`, /^(0\.5|1\/2)$/),
  ],
  "T5.6": [
    val("Tách nhóm số nguyên 1234567+1", "SHIFT MENU DOWN*2 4 1 1 2 3 4 5 6 7 PLUS 1 EQ", "1,234,568"),
    val("Tách nhóm không đổi khi tắt", "1 2 3 4 5 6 7 PLUS 1 EQ", "1234568"),
  ],
  "T5.8": [
    val("123 = SHIFT ENG (ảnh chụp, PDF tr. 40)", "1 2 3 EQ SHIFT ENG", "0.123×10^3"),
    val("123 = SHIFT ENG hai lần (PDF tr. 40)", "1 2 3 EQ SHIFT ENG SHIFT ENG", "0.000123×10^6"),
    val("1234 = ENG (PDF tr. 40)", "1 2 3 4 EQ ENG", "1.234×10^3"),
    val("999k + 25k = ENG, Engineer Symbol On (PDF tr. 41)", "SHIFT MENU 4 1 9 9 9 OPTN 3 6 PLUS 2 5 OPTN 3 6 EQ ENG", "1024𝐤"),
  ],

  // ---- M6: fallback engine ------------------------------------------------------------------
  "T6.1": [
    val("5! không ra 5", "5 SHIFT INV EQ", "120", { ...js, orUnsupported: true }),
    val("5P2 không ra 52", "5 SHIFT MUL 2 EQ", "20", { ...js, orUnsupported: true }),
    val("log₂8 không ra 1.447158031", "LOG_BASE 2 RIGHT 8 EQ", "3", { ...js, orUnsupported: true }),
    val("1×10³ không ra 13", "1 EXP 3 EQ", "1000", { ...js, orUnsupported: true }),
    val("5M+ không bị bỏ qua", "5 MPLUS AC ALPHA MPLUS EQ", "5", { ...js, orUnsupported: true }),
  ],
};
