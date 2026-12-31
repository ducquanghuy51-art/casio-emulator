# PLAN-001: Kế hoạch Thực thi Backend Engine & Kiểm thử Nghiêm ngặt (Casio fx-580VN X)

- **Mã tài liệu:** `PLAN-001`
- **Ngày tạo:** `2026-12-31`
- **Trạng thái:** `READY` (Chưa triển khai code; chờ lệnh bắt đầu thực thi)
- **Thiết kế nguồn bắt buộc:** [`DES-001-2026-12-31-backend-engine-and-strict-testing.md`](../design/DES-001-2026-12-31-backend-engine-and-strict-testing.md)
- **Đánh giá bắt buộc sau khi hoàn tất:** `docs/reviews/REV-<STT>-<YYYY-MM-DD>-<slug>.md` (theo quy tắc [`AGENTS.md`](../../AGENTS.md))
- **Nguyên tắc phạm vi:** Backend-First 100%; tạm thời **không** xây dựng frontend sản phẩm, tối đa chỉ cung cấp CLI REPL / trang debug tối giản sau khi lõi pass hoàn toàn.

---

## 1. Tổng quan Lộ trình 8 Mốc Thực thi (`M0 → M7`)

```text
M0 (Hạ tầng & SSOT Loader)
  └─► M1 (Math Kernel & Formatter)
        └─► M2 (Parser 13 mức, Stack, Mode 1 Calculate/CALC/SOLVE) ──► Pass Suites 01–05, 12
              └─► M3 (Modes 2–5: Complex, Base-N, Matrix, Vector)  ──► Pass Suites 06–08
                    └─► M4 (Modes 6–C: Stat, Dist, Table, Eqn, Ineq, Verify, Ratio) ──► Pass 12/12 Suites (161/161)
                          └─► M5 (Keystroke Controller, Editor, Menu FSM) ──► Pass 36/36 Golden Tests
                                └─► M6 (Property, Differential, Fuzz & Edge-Case Hardening) ──► Pass Gates G1–G6
                                      └─► M7 (CLI Debug Shell + Báo cáo Review bắt buộc REV-xxx)
```

---

## 2. Chi tiết Từng Mốc, Đầu ra & Cổng Kiểm định Bắt buộc

### Mốc M0 — Khởi tạo Hạ tầng Dự án, SSOT Loader & Khung Kiểm thử
- **Công việc cụ thể:**
  1. Khởi tạo `package.json` (ESM, Node `>= 22`, scripts: `build`, `typecheck`, `test:ssot`, `test:unit`, `test:conformance`, `test:golden`, `test:property`, `test:fuzz`, `test:coverage`, `test:all`), `tsconfig.json` (strict mode), `vitest.config.ts`.
  2. Cài đặt đúng phạm vi phụ thuộc tối thiểu: runtime chỉ dùng `decimal.js`; devDependencies gồm `typescript`, `vitest`, `@vitest/coverage-v8`, `fast-check`, `@types/node`.
  3. Tạo `packages/core/src/types/` (kiểu `CasioError`, `CalcMode`, `ModeId`, `KeyId`, `SetupState`, `CalcValue`, `VirtualDisplayFrame`).
  4. Tạo `packages/core/src/ssot/` nạp trực tiếp 7 tệp JSON từ `casio-fx580vnx-kb/02-core-data/` kèm runtime assertion đảm bảo đủ 50 phím, 12 chế độ, 47 hằng số, 40 chuyển đổi, 10 mã lỗi, 17 chỉ báo.
  5. Tạo `packages/core/src/state/` (`setup-state.ts`, `memory-store.ts`, `reset-policy.ts`) và bộ khung `packages/core/src/adapters/conformance-adapter.ts`.
- **Tiêu chí hoàn thành (Exit Criteria):**
  - `npm run typecheck` và `npm run build` pass `0` lỗi.
  - Gate `G1` (`validate-schemas.mjs`, `verify-key-tokens.mjs`, `runner.mjs --validate`) xanh `100%`.
  - Unit tests cho `ssot/` và `state/` pass `100%`.

---

### Mốc M1 — Lõi Toán học Chính xác (`kernel/`) & Định dạng Xuất (`formatter/`)
- **Công việc cụ thể:**
  1. `decimal15.ts`: số học thập phân chuẩn 15 chữ số nội bộ (`precision = 22` trung gian, chuẩn hóa 15 chữ số, `ROUND_HALF_UP`), loại `-0`, underflow `< 1e-99 → 0`, overflow `≥ 1e100 → Math ERROR`.
  2. `exact-rational.ts` & `exact-surd.ts`: số hữu tỷ tối giản `BigInt`, hỗn số `ab/c` vs `d/c`, quy tắc giới hạn `≤ 10` ký tự, đóng đại số `(a√b + c√d)/e`, bội `π` (`|x| < 10⁶`), hạ cấp mượt sang `Decimal15`.
  3. `exact-trig.ts` & `power-root.ts`: argument reduction chính xác, bảng góc đặc biệt bội `15°`, hàm ngược & hyperbolic, quy tắc cơ số âm mũ hữu tỷ mẫu lẻ (`(-8)^(1/3) = -2`, `0^0 → Math ERROR`).
  4. `arithmetic-ext.ts`, `domain-guard.ts`, `rng.ts`: `%` kiểu Casio, `FACT`, `GCD/LCM`, `÷R`, `nPr/nCr`, `x!`, `Int/Intg`, `°′″`, số thập phân tuần hoàn (`0.(3)`), `Pol`/`Rec`, PRNG có seed.
  5. `output-formatter.ts` & `status-bar.ts`: `MathO`/`DecimalO`/`LineO`, chu trình `S⇔D`, `Fix`/`Sci`/`Norm 1/2`, `Rnd`, `Decimal Mark` (`.` vs `,`), `Digit Separator`, `Engineer Symbol`, 17 chỉ báo LCD.
- **Tiêu chí hoàn thành (Exit Criteria):**
  - Unit tests cho mọi module trong `kernel/` & `formatter/` pass `100%`.
  - Độ phủ mã nguồn `kernel/` đạt **`≥ 95%` lines và `≥ 90%` branches**.
  - `0` trường hợp trả về `NaN`, `Infinity`, hoặc `-0`.

---

### Mốc M2 — Lexer, Pratt Parser 13 Mức, Stack Tracker & Chế độ `1: Calculate`
- **Công việc cụ thể:**
  1. `lexer.ts`: nhận diện `SCI_LITERAL` (`×10^x` gắn chặt số), tự chèn `IMPLICIT_MUL`, hậu tố, chuyển đổi đơn vị `CONV`, hằng số `CONST`, tiền tố `Base-N`, đa câu lệnh `:`, gán `=`.
  2. `parser.ts` & `stack-tracker.ts`: cài đặt chính xác 13 mức ưu tiên và 4 bộ đếm ngăn xếp (`Numeric 10 / Complex 5`, `Command 24`, `Matrix 3`, `Vector 5`), báo lỗi kèm `errorSpan` (đúng thứ tự `Syntax ERROR` → `Argument ERROR` → `Math/Stack ERROR`).
  3. `numerical.ts`: `∫` (Gauss-Kronrod G7-K15, `tol=1e-5`, min `1e-14`, `Time Out`), `d/dx` (Richardson, `tol=1e-10`, min `1e-14`), `Σ`, `∏`, cấm lồng hàm, `SOLVE` (damped Newton + Secant/Brent, trả `L−R`, `Variable ERROR`, `Cannot Solve`).
  4. `01-calculate.ts`: đánh giá biểu thức, `CALC` (gán biến + đa câu lệnh), `SOLVE`, tích hợp bộ nhớ `Ans`/`PreAns`/`A–F, x, y, z`/`M`.
  5. Nối `conformance-adapter.ts` cho các suite của Mode 1 & bộ nhớ/SETUP.
- **Tiêu chí hoàn thành (Exit Criteria):**
  - Chạy `node tests/conformance/runner.mjs --adapter ... --suite <id>` đạt **100% PASS** trên **6/12 suites**:
    - `01-precedence-and-arithmetic`
    - `02-fractions-recurring-sexagesimal`
    - `03-scientific-and-exact-matho`
    - `04-calculus-calc-solve`
    - `05-constants-and-conversions`
    - `12-memory-setup-errors-stacks`
  - **Review trung gian khuyến nghị:** Tạo `docs/reviews/REV-001-...` kiểm tra độ chắc chắn của lõi trước khi mở rộng sang 11 chế độ còn lại.

---

### Mốc M3 — Các Chế độ Đại số (`2: Complex`, `3: Base-N`, `4: Matrix`, `5: Vector`)
- **Công việc cụ thể:**
  1. `02-complex.ts`: `a+bi` ↔ `r∠θ`, `Arg`, `Conjg`, `ReP`, `ImP`, `Abs`, `▶r∠θ`, `▶a+bi`, ngăn xếp số hiệu dụng 5 mức, giới hạn lũy thừa bậc ≤ 3 & `√(âm)`.
  2. `03-base-n.ts`: số nguyên bù 2 32-bit, `DEC`/`HEX`/`BIN`/`OCT`, tiền tố `d/h/b/o`, `and`/`or`/`xor`/`xnor`/`Not`/`Neg`, chia nguyên cắt về `0`, kiểm tra tràn 32-bit → `Math ERROR`.
  3. `04-matrix.ts`: `MatA–D` (đến 4×4), `MatAns`, `Det`, `Trn`, `Identity`, `Mat⁻¹`, `Mat²`/`Mat³`, `Dimension ERROR`, `Stack ERROR` (3 mức).
  4. `05-vector.ts`: `VctA–D` (2D/3D), `VctAns`, `•` (Mức 9), `×` (Mức 10, 2D tự mở rộng 3D), `Abs`, `Angle`, `UnitV`, `Stack ERROR` (5 mức).
- **Tiêu chí hoàn thành (Exit Criteria):**
  - Đạt **100% PASS** trên Suites **`06-complex-mode`**, **`07-base-n-mode`**, **`08-matrix-and-vector`** (tích lũy **9/12 suites**).

---

### Mốc M4 — 7 Chế độ Còn lại (`6: Statistics` → `C: Ratio`) & Hoàn thành 100% Conformance
- **Công việc cụ thể:**
  1. `06-statistics.ts`: 1-Var (`160/80` dòng, tứ phân vị Moore & McCabe) + 7 mô hình hồi quy (`80/53` dòng, `a, b, c, r`, ước lượng `x̂, ŷ, x̂₁, x̂₂` ở Mức 6), `Insufficient MEM`.
  2. `07-distribution.ts`: 7 phân phối (`Normal PD/CD`, `Inverse Normal` độ chính xác 15 chữ số, `Binomial PD/CD`, `Poisson PD/CD`, `List ≤ 45` & `Variable`).
  3. `08-table.ts`: `f(x)` (`≤ 45` dòng), `f(x), g(x)` (`≤ 30` dòng), `Range ERROR`, ô `"ERROR"`, sửa trực tiếp `x`.
  4. `09-equation-func.ts`: Hệ PT tuyến tính `2–4` ẩn (`Unique`/`No Solution`/`Infinite Sol`), đa thức bậc `2–4` (`eqnComplexRoots` On/Off), cực trị bậc 2 & bậc 3.
  5. `10-inequality.ts`: Bất phương trình bậc `2–4` bằng thuật toán bảng xét dấu (`All Real Numbers`, `No Solution`, `x ≠ r`, `x = r`, khoảng nghiệm).
  6. `11-verify.ts`: 6 toán tử quan hệ, bất đẳng thức liên hoàn, kiểm tra lỗi cú pháp.
  7. `12-ratio.ts`: 2 dạng `A:B = X:D` và `A:B = C:X`, chia 0 → `Math ERROR`.
- **Tiêu chí hoàn thành (Exit Criteria):**
  - Chạy toàn bộ `node tests/conformance/runner.mjs --adapter ...` đạt **100% PASS (`161/161` cases, `12/12` modes — Gate G3 HOÀN THÀNH)**.

---

### Mốc M5 — Keystroke Controller, Bộ Soạn thảo 2D/1D, Menu FSM & Golden Keystroke Tests
- **Công việc cụ thể:**
  1. `keymap-resolver.ts`: đọc 50 phím × 5 lớp từ `keymap.json`, quản lý trạng thái `SHIFT`, `ALPHA`, `STO`, `RECALL`.
  2. `editor-buffer.ts`: bộ soạn thảo khuôn mẫu 2D (`MathI`: phân số, căn, mũ, tích phân, đạo hàm, tổng/tích, log cơ số) & 1D (`LineI`), hỗ trợ `◀/▶/▲/▼`, `DEL`, `INS`, `UNDO`, nhảy con trỏ khi có lỗi.
  3. `menu-fsm.ts`: điều hướng `MENU` (12 chế độ), `SETUP` (4 trang), `OPTN` (theo ngữ cảnh từng chế độ), màn hình nhập bảng/hệ số cho Modes 4–C.
  4. `calculator-engine.ts` + `golden-adapter.ts` + `scripts/run-golden-tests.mjs`: chạy tự động toàn bộ 5 tệp JSON trong `casio-fx580vnx-kb/05-golden-tests/`.
- **Tiêu chí hoàn thành (Exit Criteria):**
  - Gate `G4` đạt **100% PASS (`36/36` Golden Keystroke Tests)**.
  - Gate `G3` giữ nguyên **100% PASS**.

---

### Mốc M6 — Kiểm thử Khắc nghiệt (Property-Based, Differential, Fuzzing & Edge-Case Expansion)
- **Công việc cụ thể:**
  1. `packages/core/tests/property/`: dùng `fast-check` kiểm chứng tối thiểu 12 nhóm bất biến đại số (`sin²+cos²=1`, `A·A⁻¹=I`, `Det(AB)=Det(A)Det(B)`, `Pol↔Rec`, `a+bi↔r∠θ`, `DEC↔HEX↔BIN↔OCT`, `S⇔D` chu trình khép kín, nghiệm đa thức thỏa `P(xᵢ) ≈ 0`, nghiệm hệ PT thỏa `Ax = b`, bất đẳng thức đúng tại mọi điểm thử trong/ngoài khoảng nghiệm, `FACT` nhân lại đúng `n`, `a = q·b + r` cho `÷R`).
  2. `packages/core/tests/fuzz/`: sinh `10,000+` biểu thức ngẫu nhiên và `10,000+` chuỗi `key_id` ngẫu nhiên chạy qua `CalculatorEngine`, khẳng định:
     - **0** uncaught JavaScript exception.
     - **0** chuỗi chứa `NaN`, `Infinity`, `undefined`, `[object Object]`, `-0` trên màn hình kết quả.
     - Thời gian đánh giá mỗi biểu thức nằm trong giới hạn (không treo vô hạn).
  3. Bổ sung thêm các test case ca biên khó vào `tests/conformance/suites/` (mục tiêu nâng từ `161` lên `≥ 220` ca).
- **Tiêu chí hoàn thành (Exit Criteria):**
  - Toàn bộ 6 cổng kiểm thử **G1, G2, G3, G4, G5, G6** đạt **100% PASS** qua một lệnh duy nhất `npm run test:all`.
  - Độ phủ mã nguồn: `kernel/` & `parser/` đạt `≥ 95%` lines / `≥ 90%` branches; toàn bộ `packages/core/src/` đạt `≥ 90%` lines.

---

### Mốc M7 — Công cụ Kiểm thử Tối giản & Báo cáo Đánh giá Tổng thể (`REV-xxx`)
- **Công việc cụ thể:**
  1. Tạo `tools/debug-shell/cli-repl.mjs` (~100 dòng): chạy trực tiếp trên terminal để kiểm tra nhanh biểu thức, chuỗi phím `key_id`, chuyển đổi `SETUP`, xem bộ nhớ và chỉ báo LCD.
  2. *(Tùy chọn, chỉ tạo nếu người dùng yêu cầu bấm thử trực quan)* Tạo 1 tệp HTML siêu tối giản `tools/debug-shell/mini-harness.html` không dùng framework frontend.
  3. **Bắt buộc theo `AGENTS.md`:** Viết báo cáo kiểm định cuối cùng tại `docs/reviews/REV-<STT>-<YYYY-MM-DD>-backend-engine-final-review.md` gồm:
     - Bảng kết quả thực chạy từng cổng `G1 → G6` kèm lệnh tái lập & log tóm tắt.
     - Thống kê độ phủ mã nguồn (`coverage`) theo từng thư mục.
     - Danh sách mọi mục còn gắn cờ `NEEDS_HARDWARE_CHECK` và cách chúng được cô lập.
     - Kết luận chính thức: **GO / NO-GO** cho giai đoạn phát triển Frontend sau này.

---

## 3. Lịch trình Đánh giá Bắt buộc (`docs/reviews/`)

Để đảm bảo không để lỗi tích tụ giữa các mốc, áp dụng **3 điểm Review bắt buộc**:
1. **Sau Mốc M2** → `docs/reviews/REV-001-<YYYY-MM-DD>-core-kernel-parser-calc-review.md` (kiểm định lõi toán học, parser 13 mức, stack và Mode 1 trước khi làm 11 chế độ còn lại).
2. **Sau Mốc M4** → `docs/reviews/REV-002-<YYYY-MM-DD>-all-12-modes-conformance-review.md` (kiểm định đạt 100% 12/12 conformance suites).
3. **Sau Mốc M7** → `docs/reviews/REV-003-<YYYY-MM-DD>-backend-final-strict-audit.md` (kiểm định tổng thể cả 6 tầng test G1–G6 trước khi đánh dấu `PLAN-001` hoàn tất).

---

## 4. Điều kiện Không được Vi phạm Khi Thực thi
- Không chuyển sang mốc kế tiếp khi cổng kiểm định của mốc hiện tại còn bất kỳ test nào FAIL.
- Không cài đặt bất kỳ thư viện UI/Frontend nào vào `package.json` trong suốt `PLAN-001`.
- Mọi bug phát hiện trong quá trình kiểm thử/review phải được thêm ít nhất 1 regression test trước khi đánh dấu đã sửa.
