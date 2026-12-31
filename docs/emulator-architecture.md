# Kiến trúc Trình giả lập (`casio-emulator`) & Chiến lược Kiểm thử

Tài liệu này định nghĩa **kiến trúc kỹ thuật đề xuất** cho ứng dụng mô phỏng **CASIO fx-580VN X** (dựa trên bộ tri thức chuẩn SSOT tại [`casio-fx580vnx-kb/`](../casio-fx580vnx-kb/README.md)) và hướng dẫn sử dụng **Bộ Kiểm thử Tuân thủ (Conformance Test Suite)** tại [`tests/conformance/`](../tests/conformance/README.md).

---

## 1. Kiến trúc phân lớp đa nền tảng & hiệu năng cao cho `casio-emulator`

Để ứng dụng vừa **tích hợp trực tiếp lên Web**, vừa chạy **ứng dụng độc lập tốc độ mã máy trên Android, iOS, PC (Windows/Linux) và macOS**, đồng thời kiểm thử tự động nghiêm ngặt không phụ thuộc giao diện, toàn bộ tầng lõi (`Module 1 → 6`) được cài đặt **1 lần duy nhất bằng Rust (`casio-core`)** và biên dịch sang **WebAssembly (`wasm32`)** + **Native FFI (`C ABI`)**:

```text
+-----------------------------------------------------------------------------+
|  7. Multi-Platform UI Shells (tạm hoãn đến khi Backend pass 100% G1–G7)     |
|     • Web Embed SDK (JS/TS + WebWorker) ──► WASM (casio-wasm)               |
|     • Android / iOS / PC / macOS App    ──► Native FFI (casio-ffi / C ABI)  |
|       (Flutter FFI / Tauri v2 / Native Kotlin & Swift)                      |
+-----------------------------------------------------------------------------+
         | KeyEvent (KeyId) / Command              ^ VirtualDisplayFrame
         v                                         | (StatusBar + Main)
+-----------------------------------------------------------------------------+
|  6. Controller & Mode State Machine (12 Modes, MENU, SETUP, OPTN)   [Rust]  |
+-----------------------------------------------------------------------------+
         |                                         ^
         v                                         |
+------------------------------+     +----------------------------------------+
|  1. MathEditor (2D Box Tree  |     |  5. Output Formatter           [Rust]  |
|     & 1D Line Buffer, UNDO)  |     |     (Exact √/π/Frac, S⇔D, Fix/         |
+------------------------------+     |      Sci/Norm, ENG, Recurring)         |
         | TokenStream               +----------------------------------------+
         v                                         ^ CalcResult
+------------------------------+                   |
|  2. Lexer & Pratt Parser     |     +----------------------------------------+
|     (13-level precedence     | --> |  4. 12 Mode Engines & Solvers  [Rust]  |
|      + Explicit StackCheck)  | AST |     (Calc, Complex, Base-N, Mat, Vct,  |
+------------------------------+     |      Stat, Dist, Table, Eqn, Ineq,     |
                                     |      Verify, Ratio)                    |
                                     +----------------------------------------+
                                                   |
                                                   v
                                     +----------------------------------------+
                                     |  3. High-Performance Math Kernel [Rust]|
                                     |     - Dec24 (stack-only i128, zero-GC) |
                                     |     - ExactRational & Surd(√, π)       |
                                     |     - Numerical (GK15, Richardson,     |
                                     |       Damped Newton/Brent)             |
                                     |     - 47 Constants / 40 Convs (SSOT)   |
                                     +----------------------------------------+
```

### Nguyên tắc vàng khi cài đặt lõi toán học hiệu năng cao
1. **Số học thập phân tốc độ mã máy (`Dec24`, zero-allocation, không dùng `float64`)**: Dùng kiểu `Copy` đặt hoàn toàn trên stack (`i128` định trị `24–28` chữ số nội bộ + `i16` số mũ), chuẩn hóa về **15 chữ số nội bộ** (`10` chữ số hiển thị + `5` chữ số bảo vệ, làm tròn `ROUND_HALF_UP`). Nhanh hơn thư viện thập phân trên JS hàng chục lần, loại bỏ hoàn toàn GC pause và lỗi nhị phân (`0.1 + 0.2`).
2. **Mô hình Giá trị Kép (Dual Representation — Exact + Dec24)**:
   - Khi ở `MathI/MathO`, giữ song song dạng biểu diễn chính xác (`ExactValue = Rational | SurdLinear(a√b + c√d)/e | PiMultiple(p/q · π)`) dùng `i128` đường nhanh (chỉ rơi sang big-integer khi tràn 128-bit); ngay khi phép toán thoát lớp chính xác (vd `ln(2)`, `∫`, `SOLVE`, vượt giới hạn 10 ký tự phân số, vượt `|x| ≥ 10⁶` cho `π`), hạ cấp mượt xuống `Dec24`.
3. **Bộ đếm ngăn xếp tường minh (Explicit Stack Depth Tracker)**:
   - Parser/Evaluator theo dõi chiều sâu `numericStackDepth` (`≤ 10`, hoặc `≤ 5` trong `Complex`), `commandStackDepth` (`≤ 24`), `matrixStackDepth` (`≤ 3`), `vectorStackDepth` (`≤ 5`) để ném đúng `Stack ERROR` giống phần cứng.
4. **Nạp toàn bộ dữ liệu phần cứng từ SSOT (`casio-fx580vnx-kb/02-core-data/`)**:
   - Đọc/nhúng trực tiếp tại thời điểm biên dịch (`build.rs`) từ bàn phím ([`keymap.json`](../casio-fx580vnx-kb/02-core-data/keymap.json)), cây `MENU`/`SETUP`/`OPTN` ([`modes-index.json`](../casio-fx580vnx-kb/02-core-data/modes-index.json), [`setup-menu.json`](../casio-fx580vnx-kb/02-core-data/setup-menu.json), [`optn-menus.json`](../casio-fx580vnx-kb/02-core-data/optn-menus.json)), 47 hằng số & 40 chuyển đổi đơn vị ([`constants-and-units.json`](../casio-fx580vnx-kb/02-core-data/constants-and-units.json)), mã lỗi ([`error-codes.json`](../casio-fx580vnx-kb/02-core-data/error-codes.json)) và chỉ báo LCD ([`status-indicators.json`](../casio-fx580vnx-kb/02-core-data/status-indicators.json)) — đạt 0% sai lệch và 0ms chi phí parse JSON lúc khởi chạy.
5. **Tương đương tuyệt đối giữa Native và Web (Bit-for-Bit Parity)**:
   - Mọi kết quả từ bản Native (Android/iOS/Windows/macOS/Linux) và bản WASM (Web/Node.js) đều sinh từ cùng một mã nguồn Rust tất định, được kiểm chứng chéo tự động trên toàn bộ `161` conformance tests + `36` golden tests.

> Xem chi tiết thiết kế backend & kiểm thử 7 tầng (`G1 → G7`) tại [`docs/design/DES-001-2026-12-31-backend-engine-and-strict-testing.md`](./design/DES-001-2026-12-31-backend-engine-and-strict-testing.md).

---

## 2. Giao diện chuẩn `CasioEmulatorAdapter` cho kiểm thử tự động

Mọi phiên bản cài đặt của `casio-emulator` (bằng TypeScript, JavaScript, WebAssembly, Python/CLI wrapper, v.v.) chỉ cần xuất một adapter tuân theo hợp đồng sau để chạy toàn bộ 12 bộ kiểm thử:

```ts
export interface CasioEmulatorAdapter {
  /** Khởi tạo lại trạng thái máy (tương đương SHIFT+9 -> 3: Initialize All) */
  resetAll(): void;

  /** Áp dụng cấu hình SETUP trước test case */
  applySetup(setup: Partial<SetupConfig>): void;

  /** Chuyển phương thức tính toán (1..12) */
  setMode(mode: CalcMode): void;

  /** Thực thi một test case theo loại hành động (expr, sequence, matrix, stat, dist, equation, inequality, table, verify, ratio...) */
  execute(testCase: ConformanceTestCase): ConformanceActualResult;
}

export interface ConformanceActualResult {
  status: "ok" | "error";
  errorCode?: CasioErrorCode;         // "Math ERROR" | "Syntax ERROR" | ...
  display?: string;                   // Chuỗi hiển thị chính (MathO hoặc Decimal)
  decimal?: number | string;          // Giá trị thập phân 10-15 chữ số
  exact?: string;                     // Dạng chính xác (nếu có)
  toggledDisplays?: string[];         // Kết quả các lần bấm S⇔D liên tiếp
  outputs?: Record<string, unknown>;  // Cho chế độ trả nhiều trường (Pol, ÷R, STAT, EQN, INEQ, TABLE, SOLVE, MAT, VCT)
  memory?: Record<string, unknown>;   // Snapshot bộ nhớ sau khi chạy (Ans, PreAns, A-F, x, y, z, M)
}
```

---

## 3. Ma trận bao phủ kiểm thử (Test Coverage Matrix)

Hệ thống kiểm thử gồm 2 tầng bổ trợ nhau:
- **Tầng 1 — Golden Keystroke Tests ([`casio-fx580vnx-kb/05-golden-tests/`](../casio-fx580vnx-kb/05-golden-tests/))**: 5 bộ (`36` ca) kiểm tra end-to-end theo chuỗi phím vật lý `key_id`, màn hình trung gian và trạng thái xác thực phần cứng.
- **Tầng 2 — Conformance Test Suite ([`tests/conformance/suites/`](../tests/conformance/suites/))**: **12 bộ vector kiểm chuẩn (`161` ca)** phủ kín toàn bộ đặc tả toán học & trạng thái:

| Suite | Tệp JSON | Nội dung kiểm chứng trọng tâm |
| :---: | -------- | ----------------------------- |
| 01 | `01-precedence-and-arithmetic.json` | 13 mức ưu tiên (`-2²=-4`, `6÷2(1+2)=1`, `6÷2×(1+2)=9`), `%` kiểu Casio, `x!`, `nPr`/`nCr`, `GCD`/`LCM`, `Int`/`Intg`, `÷R`, `FACT`, `Abs`, `Ran#`/`RanInt#` |
| 02 | `02-fractions-recurring-sexagesimal.json` | Phân số rút gọn, hỗn số `ab/c` vs `d/c`, giới hạn 10 ký tự, số thập phân tuần hoàn `0.(3)+0.(45)`, chu trình `S⇔D`, lục thập phân `°′″` |
| 03 | `03-scientific-and-exact-matho.json` | Lượng giác `DEG`/`RAD`/`GRA`, góc đặc biệt bội `15°` ở `MathO`, `sin⁻¹`/`cos⁻¹`/`tan⁻¹`, hyperbolic, cơ số âm mũ hữu tỷ mẫu lẻ `(-8)^(1/3)`, `Pol`/`Rec` & tác dụng phụ biến `x, y` |
| 04 | `04-calculus-calc-solve.json` | `∫`, `d/dx`, `Σ`, `∏`, cấm lồng hàm, `CALC` (kể cả gán `Y=X²+1` và `Complex`), `SOLVE` (`L−R`, `Variable ERROR`, `Cannot Solve`) |
| 05 | `05-constants-and-conversions.json` | Kiểm tra biểu thức dùng hằng số CODATA 2014 (vd `1/√(ε₀μ₀) ≈ c₀`, `h/(2π) ≈ ħ`) và đủ 9 nhóm chuyển đổi đơn vị (kể cả `5 cm▸in = 250/127`, `1 m²▸acre`, `1 J▸cal`, `-40 °C▸°F = -40`) |
| 06 | `06-complex-mode.json` | `a+bi` ↔ `r∠θ`, `Arg`, `Conjg`, `ReP`, `ImP`, `Abs`, `▶r∠θ`, `▶a+bi`, `√(-4)=2i`, `(1+i)³`, cấm `(1+i)^4` và `√(i)`, ưu tiên `∠` |
| 07 | `07-base-n-mode.json` | `DEC`/`HEX`/`BIN`/`OCT`, bù 2 32-bit, `and`/`or`/`xor`/`xnor`/`Not`/`Neg`, tiền tố `d`/`h`/`b`/`o`, chia nguyên cắt về 0, tràn 32-bit → `Math ERROR` |
| 08 | `08-matrix-and-vector.json` | `MatA–D` (đến 4×4), `Det`, `Trn`, `Identity`, `Mat⁻¹`, `Mat²`/`Mat³`, ma trận suy biến, `Dimension ERROR`; `VctA–D`, `•`, `×` (kể cả 2D mở rộng 3D), `Angle`, `UnitV` |
| 09 | `09-statistics-and-distribution.json` | Thống kê 1 biến (`x̄, σx, sx, Q1, Med, Q3` cho `n` chẵn/lẻ & `Freq On`), 7 mô hình hồi quy + `x̂`/`ŷ`/`r`; 7 phân phối xác suất (`Normal`, `Binomial`, `Poisson`) |
| 10 | `10-table-equation-inequality.json` | `Table` (45/30 dòng, `Range ERROR`, ô `ERROR`), `Simul Equation` 2–4 ẩn (`Unique`/`No Solution`/`Infinite Sol`), `Polynomial` bậc 2–4 (nghiệm phức On/Off, cực trị bậc 2 & 3), `Inequality` bậc 2–4 (`All Real Numbers`, `No Solution`, `x ≠ r`, `x = r`) |
| 11 | `11-verify-and-ratio.json` | `Verify` 6 toán tử quan hệ, bất đẳng thức liên hoàn, chuỗi lỗi cú pháp; `Ratio` dạng 1 & 2, chia cho 0 |
| 12 | `12-memory-setup-errors-stacks.json` | `Ans`/`PreAns`, `STO`, `M+`/`M−`, đa câu lệnh `:`, `Fix`/`Sci`/`Norm 1/2`, `Rnd`, `Decimal Mark` (`.` vs `,`), `Engineer Symbol`, `Stack ERROR` (10 số / 5 Complex / 3 Matrix / 5 Vector), `RESET` |

---

## 4. Quy trình chạy kiểm thử (CI & phát triển)

1. **Kiểm định toàn bộ kho tri thức SSOT (`casio-fx580vnx-kb/`)**:
   ```bash
   node casio-fx580vnx-kb/scripts/validate-schemas.mjs
   node casio-fx580vnx-kb/scripts/verify-key-tokens.mjs
   ```
2. **Kiểm tra tính toàn vẹn của bộ kiểm thử tuân thủ** (không cần emulator):
   ```bash
   node tests/conformance/runner.mjs --validate
   ```
3. **Chạy toàn bộ bộ kiểm thử đối chiếu với trình giả lập của bạn**:
   ```bash
   node tests/conformance/runner.mjs --adapter ./path/to/your-adapter.mjs
   ```
4. **Lọc chạy theo từng chế độ / suite trong quá trình phát triển từng phần**:
   ```bash
   node tests/conformance/runner.mjs --adapter ./path/to/your-adapter.mjs --suite 01-precedence-and-arithmetic
   ```
5. **Quy định sai số số học (Tolerance Policy)**:
   - Kết quả chính xác (`exact`, `display` trong `MathO`, số nguyên `Base-N`, `Verify`, mã lỗi): **khớp chính xác 100%**.
   - Kết quả số thực thập phân (`decimal`): khớp đến **10 chữ số có nghĩa** (`relTol ≤ 1e-9` cho hàm sơ cấp, `relTol ≤ 1e-7` cho giải tích số `∫`/`d/dx` và phân phối `Inverse Normal`, hoặc dung sai riêng `tolerance` ghi trực tiếp trong test case).
