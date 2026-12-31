# PLAN-001: Kế hoạch Thực thi Backend Engine Đa Nền tảng Hiệu năng Cao & Kiểm thử Nghiêm ngặt (Casio fx-580VN X)

- **Mã tài liệu:** `PLAN-001` (v1.1 — Đồng bộ với `DES-001 v1.1`: Rust Core + WASM + Native FFI + Gate `G7`)
- **Ngày tạo:** `2026-12-31`
- **Trạng thái:** `READY` (Chưa triển khai code; chờ lệnh bắt đầu thực thi)
- **Thiết kế nguồn bắt buộc:** [`DES-001-2026-12-31-backend-engine-and-strict-testing.md`](../design/DES-001-2026-12-31-backend-engine-and-strict-testing.md)
- **Đánh giá bắt buộc sau khi hoàn tất:** `docs/reviews/REV-<STT>-<YYYY-MM-DD>-<slug>.md` (theo quy tắc [`AGENTS.md`](../../AGENTS.md))
- **Nguyên tắc phạm vi:** Backend-First 100% viết bằng **Rust (`casio-core`)** xuất **WASM** (Web) + **Native C ABI / FFI** (Android, iOS, Windows, Linux, macOS); tạm thời **không** xây dựng frontend sản phẩm, chỉ dùng `casio-cli` REPL và tùy chọn 1 tệp HTML debug thô sau khi pass toàn bộ `G1 → G7`.

### Lịch sử hiệu đính kế hoạch
| Phiên bản | Ngày | Nội dung thay đổi |
| :---: | :---: | --- |
| `v1.0` | `2026-12-31` | Kế hoạch 8 mốc (`M0 → M7`) cho lõi TypeScript + kiểm thử `G1–G6`. |
| `v1.1` | `2026-12-31` | Chuyển toàn bộ lộ trình sang Cargo workspace (`casio-core`, `casio-ffi`, `casio-wasm`, `casio-cli`, `@casio/web-sdk`), bổ sung benchmark `Criterion`, kiểm tra kích thước WASM và đối chiếu bit-for-bit parity Native ↔ WASM (`Gate G7`). |

---

## 1. Tổng quan Lộ trình 8 Mốc Thực thi (`M0 → M7`)

```text
M0 (Cargo Workspace, build.rs SSOT Codegen & CI Khung Kiểm thử)
  └─► M1 (Dec24 Stack-Only Kernel, Transcendental, Exact & Formatter) ──► Pass Benchmark & Unit Kernel
        └─► M2 (Arena Pratt Parser 13 mức, Stack, Mode 1 Calculate/CALC/SOLVE) ──► Pass Suites 01–05, 12 + REV-001
              └─► M3 (Modes 2–5: Complex, Base-N, Matrix, Vector)              ──► Pass Suites 06–08
                    └─► M4 (Modes 6–C: Stat, Dist, Table, Eqn, Ineq, Verify, Ratio) ──► Pass 12/12 Suites (161/161) + REV-002
                          └─► M5 (Keystroke Controller, Editor, Menu FSM)      ──► Pass 36/36 Golden Tests
                                └─► M6 (WASM + Web SDK + C ABI FFI + Native↔WASM Parity + Proptest/Fuzz 50k + Criterion G7)
                                      └─► M7 (casio-cli REPL + Optional Mini WASM Harness + REV-003 Final Audit)
```

---

## 2. Chi tiết Từng Mốc, Đầu ra & Cổng Kiểm định Bắt buộc

### Mốc M0 — Khởi tạo Cargo Workspace, SSOT Codegen (`build.rs`) & Khung Kiểm thử
- **Công việc cụ thể:**
  1. Khởi tạo `Cargo.toml` (workspace gồm `crates/casio-core`, `crates/casio-ffi`, `crates/casio-wasm`, `crates/casio-cli`) với profile `[profile.release]` (`opt-level = 3`, `lto = "fat"`, `codegen-units = 1`) và `[profile.wasm-release]` (`opt-level = "z"`).
  2. Bật lint an toàn nghiêm ngặt trong `crates/casio-core/src/lib.rs`: `#![deny(clippy::unwrap_used, clippy::panic)]` cho mã runtime.
  3. Viết `crates/casio-core/build.rs` đọc 7 tệp JSON từ `casio-fx580vnx-kb/02-core-data/` và sinh bảng `const`/`static` Rust tại thời điểm biên dịch (kiểm tra đủ `50` phím, `12` chế độ, `47` hằng số CODATA 2014, `40` đơn vị NIST SP 811, `10` mã lỗi, `17` chỉ báo LCD).
  4. Tạo `types.rs`, `state/setup.rs`, `state/memory.rs`, `state/reset_policy.rs`, bộ khung `conformance.rs` và `tests/conformance_native.rs`.
  5. Tạo `package.json` gốc làm bộ lệnh điều phối CI thống nhất (`test:ssot`, `test:rust`, `test:wasm`, `test:conformance`, `test:golden`, `test:parity`, `bench`, `test:all`).
- **Tiêu chí hoàn thành (Exit Criteria):**
  - `cargo check --workspace` và `cargo clippy --workspace -- -D warnings` pass `0` lỗi, `0` cảnh báo.
  - Gate `G1` (`validate-schemas.mjs`, `verify-key-tokens.mjs`, `runner.mjs --validate`) xanh `100%`.
  - Unit tests cho `ssot` và `state` pass `100%`.

---

### Mốc M1 — Lõi Toán học Hiệu năng Cao (`Dec24`, Exact & Formatter)
- **Công việc cụ thể:**
  1. `kernel/dec24.rs`: cài đặt kiểu số thập phân đặt trên stack **`Dec24` (`Copy`, `i128` mantissa 24 chữ số + `i16` exp, `0` heap alloc)**, cộng/trừ/nhân/chia, chuẩn hóa 15 chữ số `ROUND_HALF_UP`, loại `-0`, underflow `< 10⁻⁹⁹ → 0`, overflow `≥ 10¹⁰⁰ → Math ERROR`.
  2. `kernel/transcendental.rs`: cài đặt các hàm siêu việt thuần thập phân tất định trên `Dec24` (`sqrt`, `exp`, `ln`, `log10`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`) — **không phụ thuộc `f64`/`libm` OS**, kiểm chứng chéo với reference 50 chữ số trong `dev-dependencies`.
  3. `kernel/exact_rational.rs` & `exact_surd.rs`: phân số tối giản `i128` (fallback big-int), hỗn số `ab/c` vs `d/c`, quy tắc `≤ 10` ký tự, đóng đại số `(a√b + c√d)/e`, bội `π` (`|x| < 10⁶`), hạ cấp mượt sang `Dec24`.
  4. `kernel/exact_trig.rs`, `power_root.rs`, `arithmetic_ext.rs`, `domain_guard.rs`, `rng.rs`: góc đặc biệt bội `15°`, cơ số âm mũ hữu tỷ mẫu lẻ, `%`, `FACT`, `GCD/LCM`, `÷R`, `nPr/nCr`, `x!`, `Int/Intg`, `°′″`, số thập phân tuần hoàn, `Pol`/`Rec`, PRNG có seed.
  5. `formatter/output.rs` & `status_bar.rs`: `MathO`/`DecimalO`/`LineO`, chu trình `S⇔D`, `Fix`/`Sci`/`Norm 1/2`, `Rnd`, `Decimal Mark`, `Digit Separator`, `Engineer Symbol`, 17 chỉ báo LCD.
  6. Viết benchmark đầu tiên `benches/kernel_bench.rs` đo tốc độ `Dec24` (`< 100 ns` cho `+ − × ÷`).
- **Tiêu chí hoàn thành (Exit Criteria):**
  - Toàn bộ unit tests + differential tests 50 chữ số cho `kernel/` & `formatter/` pass `100%`.
  - Độ phủ mã nguồn `kernel/` đạt **`≥ 95%` lines / `≥ 90%` branches**.
  - Benchmark `Dec24` đạt ngân sách `< 100 ns`, `0` heap alloc trên hot path.

---

### Mốc M2 — Arena Pratt Parser 13 Mức, Stack Tracker & Chế độ `1: Calculate`
- **Công việc cụ thể:**
  1. `parser/lexer.rs`: nhận diện `SCI_LITERAL` (`×10^x` gắn literal), tự chèn `IMPLICIT_MUL`, hậu tố, `CONV`, `CONST`, tiền tố `Base-N`, đa câu lệnh `:`, gán `=`.
  2. `parser/ast.rs`, `parser.rs`, `stack_tracker.rs`: Flat Arena AST (`Vec<ExprNode>`), Pratt Parser chính xác 13 mức ưu tiên, 4 bộ đếm ngăn xếp (`Numeric 10 / Complex 5`, `Command 24`, `Matrix 3`, `Vector 5`), báo lỗi theo thứ tự chuẩn kèm `error_span`.
  3. `kernel/numerical.rs`: `∫` (Gauss-Kronrod G7-K15, `tol=1e-5`, min `1e-14`, `max_evals = 15_000 → Time Out`), `d/dx` (Richardson stack-only `8×8`), `Σ`, `∏`, cấm lồng hàm, `SOLVE` (Damped Newton + Secant/Brent, trả `L−R`, `Variable ERROR`, `Cannot Solve`).
  4. `modes/01_calculate.rs`: đánh giá biểu thức, `CALC` (gán biến + đa câu lệnh), `SOLVE`, tích hợp bộ nhớ `Ans`/`PreAns`/`A–F, x, y, z`/`M`.
  5. Nối `casio-cli` adapter tạm thời để chạy ngay qua `node tests/conformance/runner.mjs --adapter ...`.
- **Tiêu chí hoàn thành (Exit Criteria):**
  - Pass **100%** trên **6/12 Conformance Suites**: `01`, `02`, `03`, `04`, `05`, `12` (cả `conformance_native.rs` lẫn `runner.mjs`).
  - Benchmark `∫` / `d/dx` / `SOLVE` đạt **`< 2 ms`** trên native.
  - **Review bắt buộc 1:** Lập [`docs/reviews/REV-001-<YYYY-MM-DD>-core-kernel-parser-calc-review.md`](../reviews/) trước khi sang M3.

---

### Mốc M3 — Các Chế độ Đại số (`2: Complex`, `3: Base-N`, `4: Matrix`, `5: Vector`)
- **Công việc cụ thể:**
  1. `modes/02_complex.rs`: `a+bi` ↔ `r∠θ`, `Arg`, `Conjg`, `ReP`, `ImP`, `Abs`, `▶r∠θ`, `▶a+bi`, stack số hiệu dụng 5 mức, giới hạn lũy thừa bậc `≤ 3` & `√(âm)`.
  2. `modes/03_base_n.rs`: số nguyên có dấu **32-bit bù 2 (`i32`)**, `DEC`/`HEX`/`BIN`/`OCT`, tiền tố `d/h/b/o`, `and`/`or`/`xor`/`xnor`/`Not`/`Neg`, chia nguyên cắt về `0`, kiểm tra tràn 32-bit → `Math ERROR`.
  3. `modes/04_matrix.rs`: `MatA–D` (`1×1 .. 4×4`), `MatAns`, `Det`, `Trn`, `Identity`, `Mat⁻¹`, `Mat²`/`Mat³`, `Dimension ERROR`, `Stack ERROR` (3 mức).
  4. `modes/05_vector.rs`: `VctA–D` (2D/3D), `VctAns`, `•` (Mức 9), `×` (Mức 10, 2D mở rộng 3D), `Abs`, `Angle`, `UnitV`, `Stack ERROR` (5 mức).
- **Tiêu chí hoàn thành (Exit Criteria):**
  - Pass **100%** trên Suites **`06-complex-mode`**, **`07-base-n-mode`**, **`08-matrix-and-vector`** (tích lũy **9/12 suites**).
  - Benchmark `Matrix 4×4` đạt **`< 200 µs`** trên native.

---

### Mốc M4 — 7 Chế độ Còn lại (`6: Statistics` → `C: Ratio`) & Hoàn thành 100% Conformance
- **Công việc cụ thể:**
  1. `modes/06_statistics.rs`: 1-Var (`160/80` dòng, tứ phân vị **Moore & McCabe**) + 7 mô hình hồi quy (`80/53` dòng, `a, b, c, r`, `x̂, ŷ, x̂₁, x̂₂` Mức 6), `Insufficient MEM`.
  2. `modes/07_distribution.rs`: 7 phân phối (`Normal PD/CD`, `Inverse Normal` đạt 15 chữ số bằng Acklam + tinh chỉnh Halley trên `Dec24`, `Binomial PD/CD`, `Poisson PD/CD`, `List ≤ 45` & `Variable`).
  3. `modes/08_table.rs`: `f(x)` (`≤ 45` dòng), `f(x), g(x)` (`≤ 30` dòng), `Range ERROR`, ô `"ERROR"`, sửa trực tiếp `x`.
  4. `modes/09_equation_func.rs`: Hệ PT tuyến tính `2–4` ẩn (`Unique`/`No Solution`/`Infinite Sol`), đa thức bậc `2–4` (Aberth-Ehrlich trên `Complex<Dec24>`, cờ `eqnComplexRoots`), cực trị bậc 2 & bậc 3.
  5. `modes/10_inequality.rs`: Bất phương trình bậc `2–4` bằng thuật toán bảng xét dấu (`All Real Numbers`, `No Solution`, `x ≠ r`, `x = r`, các khoảng nghiệm).
  6. `modes/11_verify.rs`: 6 toán tử quan hệ, bất đẳng thức liên hoàn, kiểm tra lỗi cú pháp.
  7. `modes/12_ratio.rs`: 2 dạng `A:B = X:D` và `A:B = C:X`, chia 0 → `Math ERROR`.
- **Tiêu chí hoàn thành (Exit Criteria):**
  - Đạt **100% PASS TOÀN BỘ 12/12 Conformance Suites (`161/161` cases — Gate G3 XANH HOÀN TOÀN)**.
  - Benchmark `Poly4` `< 200 µs`, `Table 45 rows` `< 1 ms`.
  - **Review bắt buộc 2:** Lập `docs/reviews/REV-002-<YYYY-MM-DD>-all-12-modes-conformance-review.md`.

---

### Mốc M5 — Keystroke Controller, 2D/1D Editor, Menu FSM & Golden Keystroke Tests
- **Công việc cụ thể:**
  1. `controller/keymap.rs`: đọc 50 phím × 5 lớp từ SSOT, quản lý `SHIFT`, `ALPHA`, `STO`, `RECALL`.
  2. `controller/editor.rs`: bộ soạn thảo khuôn mẫu 2D (`MathI`) & 1D (`LineI`), hỗ trợ `◀/▶/▲/▼`, `DEL`, `INS`, `UNDO`, nhảy con trỏ khi có lỗi.
  3. `controller/menu_fsm.rs`: điều hướng `MENU` (12 chế độ), `SETUP` (4 trang), `OPTN` (theo ngữ cảnh), nhập bảng/hệ số cho Modes 4–C.
  4. `controller/engine.rs` + `tests/golden_native.rs` + `scripts/run-golden-tests.mjs`: chạy tự động toàn bộ `casio-fx580vnx-kb/05-golden-tests/*.json` (`36` ca).
- **Tiêu chí hoàn thành (Exit Criteria):**
  - Gate `G4` đạt **100% PASS (`36/36` Golden Keystroke Tests)**.
  - Gate `G3` giữ nguyên **100% PASS**.

---

### Mốc M6 — Đóng gói Đa Nền tảng (`casio-wasm`, `@casio/web-sdk`, `casio-ffi`), Kiểm thử Khắc nghiệt & Gate `G7`
- **Công việc cụ thể:**
  1. **`crates/casio-wasm` & `packages/web-sdk`:**
     - Biên dịch `wasm32-unknown-unknown` tối ưu (`wasm-opt -Oz`), tạo wrapper TypeScript hỗ trợ chạy cả **Main Thread** và **Web Worker**, kèm `conformance-adapter.mjs` & `golden-adapter.mjs`.
     - Kiểm tra kích thước WASM nén gzip/brotli **`< 250 KB`**.
  2. **`crates/casio-ffi` (Android / iOS / PC / macOS):**
     - Xuất C ABI (`casio_new`, `casio_free`, `casio_reset_all`, `casio_dispatch_json`, `casio_press_key`, `casio_string_free`) + header `include/casio_core.h`.
     - Viết C smoke test (biên dịch bằng `gcc` có sẵn trên VM) gọi trực tiếp thư viện động/tĩnh `libcasio_ffi` kiểm tra memory safety (`0` leak / crash) và đối chiếu kết quả.
  3. **Kiểm thử tương đương đa nền tảng (`scripts/check-parity.mjs`):**
     - Chạy toàn bộ `161+` conformance + `36` golden tests trên **cả Native và WASM**, khẳng định **100% bit-for-bit parity**!
  4. **Property-Based, Fuzzing & Edge-Case Hardening:**
     - `proptest` cho 12 nhóm bất biến đại số + Fuzzer `50,000+` biểu thức & chuỗi phím ngẫu nhiên (`< 3 s`, `0` panic, `0` `NaN`/`Infinity`/`-0`).
     - Bổ sung ca biên mới phát hiện vào `tests/conformance/suites/` (mục tiêu `≥ 220` ca).
  5. **Criterion Benchmark Gate (`G7`):**
     - Xác nhận toàn bộ chỉ tiêu hiệu năng trong Mục 6.1 của `DES-001` đạt chuẩn.
- **Tiêu chí hoàn thành (Exit Criteria):**
  - Toàn bộ **7 cổng kiểm thử (`G1 → G7`) đạt 100% PASS** qua 1 lệnh tổng hợp.
  - Coverage `kernel/` & `parser/` đạt `≥ 95%` lines / `≥ 90%` branches; toàn bộ `casio-core/src/` đạt `≥ 90%` lines.

---

### Mốc M7 — Công cụ Kiểm thử Tối giản & Báo cáo Đánh giá Tổng kết (`REV-003`)
- **Công việc cụ thể:**
  1. Hoàn thiện `crates/casio-cli`: REPL terminal hỗ trợ `eval`, `keys`, `setup`, `mem`, `bench-quick`.
  2. *(Tùy chọn, chỉ tạo nếu người dùng muốn test nhanh trên trình duyệt)* Tạo 1 tệp HTML thuần `tools/debug-shell/mini-harness.html` (`< 200` dòng, không framework UI) nạp `@casio/web-sdk` (WASM) để xác nhận khả năng tích hợp web trực tiếp.
  3. **Review bắt buộc 3 (Tổng kết kế hoạch theo `AGENTS.md`):** Viết `docs/reviews/REV-003-<YYYY-MM-DD>-backend-final-strict-audit.md` gồm:
     - Bằng chứng chạy thực tế đầy đủ 7 cổng `G1 → G7` (Native, WASM, C ABI FFI, Parity, Fuzz 50k, Criterion latency & WASM size).
     - Bảng độ phủ mã nguồn theo từng module.
     - Danh sách 17 mục `NEEDS_HARDWARE_CHECK` và trạng thái cô lập.
     - Kết luận chính thức **GO / NO-GO** cho giai đoạn tiếp theo (chọn UI shell đa nền tảng như Flutter / Tauri v2 / Web Embed).

---

## 3. Lịch trình Đánh giá Bắt buộc (`docs/reviews/`)

1. **Sau Mốc M2** → `docs/reviews/REV-001-<YYYY-MM-DD>-core-kernel-parser-calc-review.md`
2. **Sau Mốc M4** → `docs/reviews/REV-002-<YYYY-MM-DD>-all-12-modes-conformance-review.md`
3. **Sau Mốc M7** → `docs/reviews/REV-003-<YYYY-MM-DD>-backend-final-strict-audit.md`

---

## 4. Điều kiện Không được Vi phạm Khi Thực thi
- Không chuyển sang mốc kế tiếp khi bất kỳ cổng nào của mốc hiện tại còn FAIL.
- Cấm tuyệt đối `unwrap()`, `expect()`, `panic!()` trong mã runtime của `casio-core` và `casio-ffi` (mọi lỗi phải là `Result<_, CasioError>`).
- Không cài đặt bất kỳ framework UI sản phẩm nào (React, Next.js, Flutter UI, Tailwind...) trong suốt `PLAN-001`.
- Mọi bug phát hiện trong quá trình kiểm thử/review bắt buộc có regression test riêng trước khi đóng.
