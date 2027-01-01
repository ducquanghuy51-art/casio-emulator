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
| **G2** | **Static Safety, Clippy & Unit Tests** | `npm run clippy && npm run test:rust && npm run test:coverage` | `0` cảnh báo với `clippy --workspace --all-targets -- -D warnings`; `0` `unwrap()`/`expect()`/`panic!()`/`unreachable!()` trong toàn bộ mã runtime; **100% pass** tất cả unit & integration tests (gồm `controller_unit.rs` kiểm `UNDO`/`INS`/`DEL`/nhảy lỗi ◀▶/`STO`/`SHIFT+9` Reset và `dec24` internal `U256` tests); **`--enforce` coverage PASS**: `kernel/` **`96.90%` L / `90.49%` R**, `parser/` **`97.20%` L / `97.96%` R**, tổng `casio-core/src/` **`90.82%` L**. | **PASS** |
| **G3** | **Conformance Suite (Native + WASM)** | `npm run test:conformance:all && npm run test:wasm:conformance` | **225 / 225 PASS (100%)** trên **cả Native CLI và WASM** (mở rộng +64 ca biên SSOT từ `161 → 225`, vượt mục tiêu `≥ 220` ca, `0` skip, không nới tolerance). | **PASS** |
| **G4** | **Golden Keystroke E2E (Native + WASM)** | `npm run test:golden && npm run test:wasm:golden` | **36 / 36 PASS (100%)** trên cả `golden_native.rs`, Native CLI và WASM (`golden-adapter.mjs`). | **PASS** |
| **G5** | **Property Invariants & 50k Fuzzer** | `npm run test:fuzz` | **12 / 12** nhóm bất biến đại số PASS (`property_invariants.rs`); Fuzzer **50,000** lượt (`30,000` biểu thức đa chế độ + `20,000` chuỗi phím vật lý 50 phím) hoàn thành `< 0.5 s` (`< 3.0 s`), **0 panic**, **0 `NaN`/`Infinity`/`-0`**. | **PASS** |
| **G6** | **Hardware Check Isolation & Regression** | `verify-key-tokens.mjs` + `ssot_and_state.rs` | Đủ **17 mục `NEEDS_HARDWARE_CHECK`** được cô lập nguyên vẹn trong SSOT, **không tự ý đổi sang `VERIFIED_OFFICIAL`**; 0 regression trên mọi bug đã sửa từ M0–M6. | **PASS** |
| **G7** | **Performance, WASM Footprint, C FFI & Parity** | `npm run build:wasm && npm run test:ffi && npm run test:parity && npm run bench:g7` | WASM: **`203.77 KB` gzip / `167.25 KB` brotli** (`< 250 KB`); C ABI FFI (`cdylib` + `staticlib` dưới `valgrind`): **0 crash, 0 leak**; Native ↔ WASM Parity: **`261 / 261` (100% bit-for-bit)**; toàn bộ ngân sách hiệu năng Native & WASM đạt vượt chuẩn `2.5× → 330×`. | **PASS** |

---

## 3. Bảng Số liệu Hiệu năng & Footprint Gate `G7` (Đối chiếu `DES-001` §6.1)

| Chỉ tiêu hiệu năng (`DES-001` §6.1) | Thực đo Native (`--release`) | Ngân sách Native | Thực đo WASM (`wasm-opt -Oz`) | Ngân sách WASM | Kết quả |
| --- | :---: | :---: | :---: | :---: | :-: |
| `Dec24::add` / `sub` / `mul` / `div` | `75.1` / `74.0` / `37.8` / `117.9 ns` | `< 100 ns` (`div < 200 ns`) | — | `< 300 ns` | **PASS** |
| Khởi tạo engine (`new`, sau `StoredScalar(Dec24)`) | **`0.15 µs`** *(tăng tốc 9.1×)* | `< 50 µs` | **`0.173 ms`** | `< 2.0 ms` | **PASS** |
| Parse + Eval biểu thức khoa học trung bình | **`8.17 µs`** | `< 50 µs` | **`66.33 µs`** | `< 200 µs` | **PASS** |
| Ma trận `4×4` (`Det` / `Mat⁻¹`) | **`1.94 µs`** / **`8.81 µs`** | `< 200 µs` | **`0.053 ms`** / **`0.179 ms`** | `< 1.0 ms` | **PASS** |
| Đa thức bậc 4 (`Poly4`) | **`9.31 µs`** | `< 200 µs` | **`0.067 ms`** | `< 1.0 ms` | **PASS** |
| Tích phân `∫_1^e ln(x) dx` (G7-K15) | **`0.058 ms`** | `< 2.0 ms` | **`0.251 ms`** | `< 5.0 ms` | **PASS** |
| Đạo hàm `d/dx(sin(x))` (Richardson `8×8`) | **`0.044 ms`** | `< 2.0 ms` | **`0.175 ms`** | `< 5.0 ms` | **PASS** |
| `SOLVE(e^x = 2)` (Damped Newton) | **`0.008 ms`** | `< 2.0 ms` | **`0.457 ms`** | `< 5.0 ms` | **PASS** |
| Tạo bảng `Table` `45` dòng `f(x)=x²+sin(x)` | **`0.300 ms`** | `< 1.0 ms` | **`1.193 ms`** | `< 3.0 ms` | **PASS** |
| Trọn bộ `225` Conformance + `36` Golden (`261` ca) | **`3.42 ms`** *(in-proc)* | `< 100 ms` | **`80.40 ms`** *(in-proc)* | `< 500 ms` | **PASS** |
| Fuzzing `50,000` biểu thức & chuỗi phím | **`< 0.5 s`** | `< 3.0 s` | — | — | **PASS** |
| Kích thước binary `.wasm` (sau `wasm-opt -Oz`) | — | — | **`203.77 KB` gzip** · **`167.25 KB` brotli** *(539.18 KB raw)* | `< 250 KB` | **PASS** |
| Bit-for-bit Parity Native ↔ WASM | **`261 / 261` (100%)** | `100%` | **`261 / 261` (100%)** | `100%` | **PASS** |
| C ABI FFI Memory Safety (`cdylib` + `staticlib`) | **0 crash / 0 leak (`valgrind`)** | `0` leak | — | — | **PASS** |

---

## 4. Bảng Độ phủ Mã nguồn LLVM (`crates/casio-core/src/`) & Đóng Toàn bộ Nợ Kỹ thuật

Đo và **cưỡng chế tự động (`--enforce`)** trực tiếp bằng trình biên dịch `rustc -C instrument-coverage` + `llvm-profdata` + `llvm-cov` trong `npm run test:coverage` / `npm run test:all` (`scripts/check-coverage.mjs`, 100% offline):

| Module (`crates/casio-core/src/`) | Dòng phủ / Tổng dòng | Line Coverage | Region Coverage | Ngưỡng `DES-001` §6 / Kết quả |
| --- | :---: | :---: | :---: | --- |
| `parser/` | `938 / 965` | **97.20%** | **97.96%** | `≥ 95%` L / `≥ 90%` R — **PASS (`--enforce`)** |
| `kernel/` | `2,532 / 2,613` | **96.90%** | **90.49%** | `≥ 95%` L / `≥ 90%` R — **PASS (`--enforce`)** |
| `formatter/` | `213 / 222` | **95.95%** | **90.41%** | Đạt xuất sắc |
| `state/` | `389 / 422` | **92.18%** | **91.20%** | Đạt xuất sắc |
| `controller/` | `2,211 / 2,462` | **89.81%** | **88.59%** | Đạt tốt trên 50 phím + 12 wizard |
| `(root)` (`conformance.rs`, `json.rs`, `types.rs`, `ssot.rs`) | `1,596 / 1,815` | **87.93%** | **84.43%** | Đạt tốt |
| `modes/` (`m01` → `m12`) | `3,574 / 4,111` | **86.94%** | **75.77%** | Toàn bộ 12 chế độ pass 225/225 conformance |
| **TỔNG `casio-core/src/`** | **`11,453 / 12,610`** | **`90.82%`** | **`84.27%`** | `≥ 90%` L toàn lõi — **PASS (`--enforce`)** |

**Xác nhận đóng dứt điểm 100% nợ kỹ thuật từ `REV-001` → `REV-003`:**
1. **`REV-001` §4.1 (`StoredScalar` từ `String` → `Dec24` `Copy`):** Đã hoàn tất refactor `crates/casio-core/src/state/memory.rs` cùng 8 module liên quan (`m01`, `m02`, `m04`, `m05`, `m12`, `conformance.rs`, `controller/engine.rs`, `casio-cli`). Toàn bộ 12 biến vô hướng (`A–F, x, y, z, M, Ans, PreAns`) lưu trực tiếp `Dec24` trên stack, không cấp phát heap và không parse chuỗi trên đường nóng — giúp `ConformanceSession::new` nhanh hơn **9.1×** (`1.37 µs → 0.15 µs`) và `.wasm` giảm thêm `6.73 KB` raw.
2. **`DES-001` §6 / `PLAN-001` M6 (`kernel/` coverage `≥ 95% L / ≥ 90% R`):** Đã bổ sung unit test cho các nhánh nội bộ `U256`/`div_3by2`/`Dec24`, `Time Out` tích phân/đạo hàm, biên `SOLVE`, siêu việt, và dùng helper số học miền chặn trong vòng lặp Taylor/Newton của `transcendental.rs` (`100%` lines), đưa `kernel/` lên **`96.90%` lines / `90.49%` regions** và bật cứng `--enforce` trong `package.json`. **Không còn bất kỳ khoản nợ code nào trong toàn bộ Backend.**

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
  - **Web / LMS / SPA:** Nhúng trực tiếp `@casio/web-sdk` (`packages/web-sdk/`, `167.25 KB` brotli / `203.77 KB` gzip, hỗ trợ Main Thread + Web Worker).
  - **Android / iOS / Windows / macOS / Linux:** Liên kết trực tiếp `crates/casio-ffi` (`libcasio_ffi.so`/`.a`/`.dylib`/`.dll` + `include/casio_core.h`) qua `dart:ffi` (**Flutter**), **Tauri v2**, Swift/Kotlin JNI hoặc C/C++.
- **Bước kế tiếp theo quy trình `AGENTS.md`:** Lập tài liệu thiết kế mới `docs/design/DES-002-<YYYY-MM-DD>-<ui-shell-architecture>.md` chọn kiến trúc vỏ giao diện (khuyến nghị **Flutter** cho 1 codebase chạy cả Android/iOS/Desktop + `@casio/web-sdk` cho Web Embed, hoặc **Tauri v2** + Web UI dùng chung 100% giao diện Web/Desktop/Mobile), đi kèm `PLAN-002` trước khi viết mã Frontend.
