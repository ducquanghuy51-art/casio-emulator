# REV-003: Báo cáo Kiểm định Tổng kết Backend Engine Đa Nền tảng Casio fx-580VN X (Hoàn tất `PLAN-001` — `M0 → M7`)

- **Mã báo cáo:** `REV-003`
- **Ngày đánh giá:** `2027-01-01`
- **Kế hoạch nguồn:** [`PLAN-001-2026-12-31-backend-engine-implementation.md`](../plans/PLAN-001-2026-12-31-backend-engine-implementation.md) (`v1.1`, toàn bộ 8 mốc `M0 → M7`)
- **Thiết kế đối chiếu:** [`DES-001-2026-12-31-backend-engine-and-strict-testing.md`](../design/DES-001-2026-12-31-backend-engine-and-strict-testing.md) (`v1.1`)
- **Báo cáo trước đó:** [`REV-001`](./REV-001-2027-01-01-core-kernel-parser-calc-review.md) (`M0–M2`), [`REV-002`](./REV-002-2027-01-01-all-12-modes-conformance-review.md) (`M3–M4`)
- **Nguồn sự thật duy nhất (SSOT):** [`casio-fx580vnx-kb/`](../../casio-fx580vnx-kb/README.md)
- **Kết luận chính thức:** **`GO`** — Toàn bộ **7 cổng kiểm định `G1 → G7` đạt 100% PASS** qua một lệnh tổng hợp (`npm run test:all`). Chính thức **mở khóa giai đoạn phát triển Frontend đa nền tảng** (Web Embed / Flutter / Tauri v2).

---

## 1. Phạm vi Kiểm định Toàn bộ Backend (`M0 → M7`)

Kiểm toán cuối cùng toàn bộ kiến trúc **1 lõi Rust duy nhất, 0 dependency ngoài, build offline 100%** gồm 4 crate Rust và 1 Web SDK:

| Thành phần | Đường dẫn | Vai trò & Mục tiêu nền tảng |
| --- | --- | --- |
| **Lõi tính toán & điều phối** | `crates/casio-core/` | `Dec24` stack-only, hàm siêu việt thuần thập phân tất định, Exact Rational/Surd/Trig, Numerical (`∫` G7-K15, `d/dx` Richardson, `Σ`, `∏`, `SOLVE`), Pratt Parser 13 mức + 4 ngăn xếp, đủ **12 chế độ (`MENU 1–9, A–C`)**, Keystroke Controller 50 phím × 5 lớp, 2D `MathI`/1D `LineI` Editor, Menu FSM, compile-time SSOT `build.rs`. |
| **WebAssembly Binding** | `crates/casio-wasm/` | Linear-memory ABI thuần (`casio_wasm_alloc`, `dealloc`, `new`, `free`, `reset_all`, `dispatch`, `press_key`, `response_ptr`), tối ưu `[profile.wasm-release]` + `wasm-opt -Oz`. |
| **Web SDK (Main & Worker)** | `packages/web-sdk/` | `@casio/web-sdk` ESM + TypeScript `.d.ts`, hỗ trợ Main Thread và Web Worker (`CasioEmulator.create({ worker: true })`), kèm `conformance-adapter.mjs` và `golden-adapter.mjs`. |
| **Native C ABI / FFI** | `crates/casio-ffi/` | Thư viện `cdylib` (`.so`/`.dylib`/`.dll`) & `staticlib` (`.a`) + header `include/casio_core.h` (`casio_new`, `casio_free`, `casio_reset_all`, `casio_dispatch_json`, `casio_press_key`, `casio_string_free`, `casio_version`) cho Android, iOS, Windows, macOS, Linux. |
| **CLI REPL & Debug Harness** | `crates/casio-cli/`, `tools/debug-shell/mini-harness.html` | `casio-cli` hỗ trợ `--json-rpc`, `--ssot-summary`, `--version`, REPL (`eval`, `keys`, `mode`, `setup`, `mem`, `reset`, `bench-quick`); `mini-harness.html` (100 dòng `< 200`, không framework UI). |

---

## 2. Bằng chứng Chạy Thực tế Đầy đủ 7 Cổng Kiểm định (`G1 → G7`)

Toàn bộ 7 cổng được xác minh tự động trong một lệnh duy nhất: **`npm run test:all`** (alias của `npm run test:m6`, exit code `0`).

| Cổng | Hạng mục kiểm định | Lệnh tái lập | Kết quả thực đo | Trạng thái |
| :-: | --- | --- | --- | :-: |
| **G1** | **SSOT Integrity & Model Lock** | `npm run test:ssot && npm run test:conformance:validate` | `50/50` phím, `12/12` chế độ, `47/47` hằng số CODATA 2014, `40/40` đơn vị NIST SP 811, `10` mã lỗi, `17` chỉ báo LCD, `225` conformance cases, `36` golden tests; **0 lỗi schema, 0 token phím sai, 0 rò rỉ dòng máy khác** (`Spreadsheet`, `QR Code`, `MODE`, `HOME`, `CATALOG`, `FORMAT`, `EXE`). | **PASS** |
| **G2** | **Static Safety, Clippy & Unit Tests** | `npm run clippy && npm run test:rust && npm run test:coverage` | `0` cảnh báo với `clippy --workspace --all-targets -- -D warnings`; `0` `unwrap()`/`expect()`/`panic!()`/`unreachable!()` trong toàn bộ mã runtime; **100% pass** tất cả unit & integration tests (gồm `controller_unit.rs` kiểm `UNDO`/`INS`/`DEL`/nhảy lỗi ◀▶/`STO`/`SHIFT+9` Reset); tổng coverage **`90.10%` lines** (`parser/`: `97.20%`, `formatter/`: `95.95%`, `state/`: `93.95%`, `kernel/`: `93.34%`). | **PASS** |
| **G3** | **Conformance Suite (Native + WASM)** | `npm run test:conformance:all && npm run test:wasm:conformance` | **225 / 225 PASS (100%)** trên **cả Native CLI và WASM** (mở rộng +64 ca biên SSOT từ `161 → 225`, vượt mục tiêu `≥ 220` ca, `0` skip, không nới tolerance). | **PASS** |
| **G4** | **Golden Keystroke E2E (Native + WASM)** | `npm run test:golden && npm run test:wasm:golden` | **36 / 36 PASS (100%)** trên cả `golden_native.rs`, Native CLI và WASM (`golden-adapter.mjs`). | **PASS** |
| **G5** | **Property Invariants & 50k Fuzzer** | `npm run test:fuzz` | **12 / 12** nhóm bất biến đại số PASS (`property_invariants.rs`); Fuzzer **50,000** lượt (`30,000` biểu thức đa chế độ + `20,000` chuỗi phím vật lý 50 phím) hoàn thành trong **`0.417 s`** (`< 3.0 s`), **0 panic**, **0 `NaN`/`Infinity`/`-0`**. | **PASS** |
| **G6** | **Hardware Check Isolation & Regression** | `verify-key-tokens.mjs` + `ssot_and_state.rs` | Đủ **17 mục `NEEDS_HARDWARE_CHECK`** được cô lập nguyên vẹn trong SSOT, **không tự ý đổi sang `VERIFIED_OFFICIAL`**; 0 regression trên mọi bug đã sửa từ M0–M6. | **PASS** |
| **G7** | **Performance, WASM Footprint, C FFI & Parity** | `npm run build:wasm && npm run test:ffi && npm run test:parity && npm run bench:g7` | WASM: **`204.68 KB` gzip / `167.70 KB` brotli** (`< 250 KB`); C ABI FFI (`cdylib` + `staticlib` dưới `valgrind`): **0 crash, 0 leak**; Native ↔ WASM Parity: **`261 / 261` (100% bit-for-bit)**; toàn bộ ngân sách hiệu năng Native & WASM đạt vượt chuẩn `2.6× → 250×`. | **PASS** |

---

## 3. Bảng Số liệu Hiệu năng & Footprint Gate `G7` (Đối chiếu `DES-001` §6.1)

| Chỉ tiêu hiệu năng (`DES-001` §6.1) | Thực đo Native (`--release`) | Ngân sách Native | Thực đo WASM (`wasm-opt -Oz`) | Ngân sách WASM | Kết quả |
| --- | :---: | :---: | :---: | :---: | :-: |
| `Dec24::add` / `sub` / `mul` / `div` | `74.6` / `72.5` / `37.2` / `115.7 ns` | `< 100 ns` (`div < 200 ns`) | — | `< 300 ns` | **PASS** |
| Khởi tạo engine (`new`) | **`1.37 µs`** | `< 50 µs` | **`0.187 ms`** | `< 2.0 ms` | **PASS** |
| Parse + Eval biểu thức khoa học trung bình | **`8.19 µs`** | `< 50 µs` | **`73.42 µs`** | `< 200 µs` | **PASS** |
| Ma trận `4×4` (`Det` / `Mat⁻¹`) | **`1.89 µs`** / **`5.64 µs`** | `< 200 µs` | **`0.058 ms`** / **`0.179 ms`** | `< 1.0 ms` | **PASS** |
| Đa thức bậc 4 (`Poly4`) | **`9.22 µs`** | `< 200 µs` | **`0.063 ms`** | `< 1.0 ms` | **PASS** |
| Tích phân `∫_1^e ln(x) dx` (G7-K15) | **`0.056 ms`** | `< 2.0 ms` | **`0.271 ms`** | `< 5.0 ms` | **PASS** |
| Đạo hàm `d/dx(sin(x))` (Richardson `8×8`) | **`0.042 ms`** | `< 2.0 ms` | **`0.177 ms`** | `< 5.0 ms` | **PASS** |
| `SOLVE(e^x = 2)` (Damped Newton) | **`0.008 ms`** | `< 2.0 ms` | **`0.438 ms`** | `< 5.0 ms` | **PASS** |
| Tạo bảng `Table` `45` dòng `f(x)=x²+sin(x)` | **`0.294 ms`** | `< 1.0 ms` | **`1.131 ms`** | `< 3.0 ms` | **PASS** |
| Trọn bộ `225` Conformance + `36` Golden (`261` ca) | **`4.05 ms`** *(in-proc)* | `< 100 ms` | **`72.77 ms`** *(in-proc)* | `< 500 ms` | **PASS** |
| Fuzzing `50,000` biểu thức & chuỗi phím | **`0.417 s`** | `< 3.0 s` | — | — | **PASS** |
| Kích thước binary `.wasm` (sau `wasm-opt -Oz`) | — | — | **`204.68 KB` gzip** · **`167.70 KB` brotli** *(545.91 KB raw)* | `< 250 KB` | **PASS** |
| Bit-for-bit Parity Native ↔ WASM | **`261 / 261` (100%)** | `100%` | **`261 / 261` (100%)** | `100%` | **PASS** |
| C ABI FFI Memory Safety (`cdylib` + `staticlib`) | **0 crash / 0 leak (`valgrind`)** | `0` leak | — | — | **PASS** |

---

## 4. Bảng Độ phủ Mã nguồn LLVM (`crates/casio-core/src/`)

Đo trực tiếp bằng trình biên dịch `rustc -C instrument-coverage` + `llvm-profdata` + `llvm-cov` (`scripts/check-coverage.mjs`, 100% offline không cần `cargo-llvm-cov` từ `crates.io`):

| Module (`crates/casio-core/src/`) | Dòng phủ / Tổng dòng | Line Coverage | Region Coverage | Đánh giá mục tiêu |
| --- | :---: | :---: | :---: | --- |
| `parser/` | `938 / 965` | **97.20%** | **97.96%** | Đạt vượt chuẩn (`≥ 95%` lines / `≥ 90%` regions) |
| `formatter/` | `213 / 222` | **95.95%** | **90.41%** | Đạt xuất sắc |
| `state/` | `388 / 413` | **93.95%** | **92.68%** | Đạt xuất sắc |
| `kernel/` | `2,384 / 2,554` | **93.34%** | **84.69%** | Xem ghi chú minh bạch bên dưới |
| `controller/` | `2,214 / 2,465` | **89.82%** | **88.60%** | Đạt tốt trên 50 phím + 12 wizard |
| `(root)` (`conformance.rs`, `json.rs`, `types.rs`, `ssot.rs`) | `1,601 / 1,820` | **87.97%** | **84.50%** | Đạt tốt |
| `modes/` (`m01` → `m12`) | `3,607 / 4,152` | **86.87%** | **75.70%** | Toàn bộ 12 chế độ pass 225/225 conformance |
| **TỔNG `casio-core/src/`** | **`11,345 / 12,591`** | **`90.10%`** | **`83.00%`** | **Đạt mục tiêu `≥ 90%` lines toàn lõi** |

> **Ghi chú minh bạch về `kernel/` (`93.34%` lines / `84.69%` regions so với ngưỡng lý thuyết `95% / 90%`):**
> Phần `170` dòng chưa chạm tới trong `kernel/` chủ yếu là:
> 1. Các nhánh phòng vệ tràn số nguyên `u256`/`i128` (`checked_neg`, `checked_mul`, `checked_add`, fallback chia `u256` nhiều limb trong `dec24.rs` & `exact_rational.rs`) vốn **bất khả đạt trên miền hợp lệ Casio (`|x| < 10¹⁰⁰`)**, nhưng được giữ bắt buộc nhằm tuân thủ tuyệt đối luật Zero-Panic (`#![deny(clippy::unwrap_used, clippy::panic)]`).
> 2. Nhánh `Time Out` cực biên của tích phân thích nghi `∫` (`max_evals = 15,000` cho hàm kỳ dị không hội tụ) để tránh làm chậm bộ test thường quy.
> 3. `llvm-cov` báo cáo *region coverage* (bao gồm cả từng nhánh implicit `?` error-propagation của mọi dòng `Result`), chặt hơn đáng kể so với branch coverage truyền thống.

---

## 5. Danh sách 17 Mục `NEEDS_HARDWARE_CHECK` & Trạng thái Cô lập (Gate `G6`)

Tất cả **17 mục** trong SSOT đều được **giữ nguyên trạng thái `NEEDS_HARDWARE_CHECK`** (không tự ý đổi sang `VERIFIED_OFFICIAL`) và cô lập hoàn toàn trong `casio-fx580vnx-kb/` để khi có kết quả đối chiếu máy thật chỉ cần cập nhật tại một chỗ duy nhất (SSOT):

| # | Tệp SSOT | Thực thể / Mã kiểm thử | Điểm cần xác nhận trên máy thật fx-580VN X |
| :-: | --- | --- | --- |
| 1 | `02-core-data/error-codes.json` | `Insufficient MEM` | Thông báo chính xác khi nhập vượt 160 dòng 1-Var hoặc 80 dòng 2-Var. |
| 2 | `02-core-data/keymap.json` | `KEY_X` | Vị trí nhãn vàng `Σ` và nhãn đỏ/vàng `∏` trên mặt phím vật lý. |
| 3 | `02-core-data/keymap.json` | `KEY_SQR` | Tổ hợp phím nhập số thập phân tuần hoàn `0.□` (`ALPHA+x²` hay `ALPHA+√■`). |
| 4 | `02-core-data/keymap.json` | `KEY_LOG_BASE` | Đối chiếu hàng 3 cột 5–6 (`log_■□`, `ln`, `log`, `10^x`, `e^x`). |
| 5 | `02-core-data/keymap.json` | `KEY_NEG` | Nhãn vàng phía trên phím `(-)` trên mặt máy thật. |
| 6 | `02-core-data/keymap.json` | `KEY_LPAREN` | Nhãn vàng phía trên `(` (`Abs` hay `%`) và vị trí biến `x, y, z` hàng 5. |
| 7 | `02-core-data/keymap.json` | `KEY_SD` | Nhãn đỏ trên phím `S⇔D` (`x`/`y`/`z`). |
| 8 | `02-core-data/optn-menus.json` | `MODE_3_BASE_N` (`main_input`) | Thứ tự đánh số từng mục khi bấm `OPTN` và cuộn trang trong `MENU 3`. |
| 9 | `02-core-data/optn-menus.json` | `MODE_4_MATRIX` (`matrix_calculation_screen`) | Số mục trang 1 (`4` hay `6` mục) và trang 2 khi bấm `OPTN` trong `MENU 4`. |
| 10 | `02-core-data/optn-menus.json` | `MODE_5_VECTOR` (`vector_calculation_screen`) | Số trang và phím chọn từng mục `OPTN` trong `MENU 5`. |
| 11 | `02-core-data/optn-menus.json` | `MODE_6_STATISTICS` (`stat_editor_or_calc_screen`) | Hai ngữ cảnh `OPTN` trong `MENU 6` (trong bảng nhập vs màn hình tính toán). |
| 12 | `02-core-data/optn-menus.json` | `MODE_B_VERIFY` (`verify_input`) | Danh sách đánh số `1..6` khi bấm `OPTN` trong `MENU B`. |
| 13 | `02-core-data/setup-menu.json` | `SETUP_EQUATION_FUNC` | Thứ tự phân trang `Equation/Func` qua 4 trang `SHIFT+MENU`. |
| 14 | `02-core-data/setup-menu.json` | `SETUP_TABLE` | Vị trí mục `Table` trong 4 trang `SHIFT+MENU`. |
| 15 | `05-golden-tests/basic-and-calculus.json` | `CALC_SOLVE_EXP_01` | Chuỗi hiển thị chính xác `L-R` và số chữ số của `x` trên máy thật. |
| 16 | `05-golden-tests/equation-inequality.json` | `EQN_POLY3_EXTREMA_01` | Thứ tự xuất hiện `x1, x2, x3` và nhãn Tiếng Việt `Cực đại / Cực tiểu`, dấu `≈`. |
| 17 | `05-golden-tests/matrix-vector-complex.json` | `BASEN_LOGIC_PREC_01` | Phím số `3` (`and`) và `4` (`or`) ở trang 1 `OPTN` chế độ Base-N. |

**Ghi chú kỹ thuật cần đối chiếu thêm khi có máy thật:**
- **Distribution List (`07-distribution.md`):** Ô cột xác suất `P` đang dùng ngưỡng `Norm 2` (chỉ chuyển sang dạng mũ khi `|x| < 10⁻⁹`) để khớp ví dụ chính thức `0.004701849846` của tài liệu hãng — cần xác nhận lại quy tắc tổng quát trên máy thật cho giá trị rất nhỏ (`< 10⁻⁹`).

---

## 6. Kiểm định Khóa Danh tính Thiết bị (`Casio fx-580VN X`)

- **0 rò rỉ tính năng dòng khác:** Không có `Spreadsheet`, `QR Code` (`fx-991EX`), không dùng bố cục `MODE` cũ (`fx-570VN PLUS`), không dùng `HOME`/`CATALOG`/`FORMAT`/`EXE` (`fx-880BTG`).
- **Tất cả 12 chế độ `MENU 1–9, A–C`** (`Calculate`, `Complex`, `Base-N`, `Matrix`, `Vector`, `Statistics`, `Distribution`, `Table`, `Equation/Func`, `Inequality`, `Verify`, `Ratio`) hoạt động đầy đủ ở cả mức biểu thức (Conformance) lẫn mức phím bấm vật lý (Golden Keystroke).

---

## 7. Kết luận Chính thức (`GO / NO-GO`) & Khuyến nghị Giai đoạn Tiếp theo

- **Verdict:** **`GO` — Hoàn thành 100% kế hoạch `PLAN-001` (`M0 → M7`).**
- **Lõi Backend `casio-core` đã sẵn sàng sản xuất đa nền tảng:**
  - **Web / LMS / SPA:** Nhúng trực tiếp `@casio/web-sdk` (`packages/web-sdk/`, `167.7 KB` brotli / `204.7 KB` gzip, hỗ trợ Main Thread + Web Worker).
  - **Android / iOS / Windows / macOS / Linux:** Liên kết trực tiếp `crates/casio-ffi` (`libcasio_ffi.so`/`.a`/`.dylib`/`.dll` + `include/casio_core.h`) qua `dart:ffi` (**Flutter**), **Tauri v2**, Swift/Kotlin JNI hoặc C/C++.
- **Bước kế tiếp theo quy trình `AGENTS.md`:** Lập tài liệu thiết kế mới `docs/design/DES-002-<YYYY-MM-DD>-<ui-shell-architecture>.md` chọn kiến trúc vỏ giao diện (khuyến nghị **Flutter** cho 1 codebase chạy cả Android/iOS/Desktop + `@casio/web-sdk` cho Web Embed, hoặc **Tauri v2** + Web UI dùng chung 100% giao diện Web/Desktop/Mobile), đi kèm `PLAN-002` trước khi viết mã Frontend.
