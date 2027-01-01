# REV-001: Báo cáo Đánh giá & Kiểm định Mốc M0 → M2 (Lõi Toán học, Parser 13 Mức, Ngăn xếp & Chế độ `1: Calculate`)

- **Mã báo cáo:** `REV-001`
- **Ngày đánh giá:** `2027-01-01`
- **Kế hoạch nguồn:** [`PLAN-001-2026-12-31-backend-engine-implementation.md`](../plans/PLAN-001-2026-12-31-backend-engine-implementation.md) (Mốc `M0`, `M1`, `M2`)
- **Thiết kế đối chiếu:** [`DES-001-2026-12-31-backend-engine-and-strict-testing.md`](../design/DES-001-2026-12-31-backend-engine-and-strict-testing.md) (`v1.1`)
- **Kết luận chính thức:** **`GO`** — Đạt 100% tiêu chí thoát Mốc M0–M2, đủ điều kiện mở khóa Mốc M3 (`Complex`, `Base-N`, `Matrix`, `Vector`).

---

## 1. Phạm vi Kiểm định

Kiểm tra chéo toàn diện 4 crate Rust (`casio-core`, `casio-ffi`, `casio-wasm`, `casio-cli`) sau khi hoàn thành:
- **M0:** Cargo workspace 0 dependency ngoài, `build.rs` compile-time SSOT codegen (7 tệp JSON), `SetupState` (15 mục), `MemoryStore`, `ResetPolicy`, khung C ABI (`casio_core.h`), WASM linear-memory ABI, và CLI `--json-rpc`.
- **M1:** Kiểu số thập phân trên stack `Dec24`, toàn bộ hàm siêu việt thuần thập phân, `ExactRational`/`ExactSurd`/`ExactTrig` (bảng góc đặc biệt bội `15°`), `PowerRoot`, `ArithmeticExt` (`FACT`, `÷R`, `GCD/LCM`, `nPr/nCr`, `Pol/Rec`, `°′″`, `%`, `CONST`, `CONV`), `DomainGuard`, `SeedableRng`, `OutputFormatter`, `StatusBar`.
- **M2:** Lexer (hỗ trợ `×10^x`/`E` gắn literal, nhân ngầm L7, hậu tố SI, ghi đè đơn vị góc, tuần hoàn, lục thập phân), Flat Arena AST, Pratt Parser 13 mức, `StackTracker` tường minh, `NumericalEngine` (`∫` Gauss-Kronrod G7-K15, `d/dx` Richardson stack-only `8×8`, `SOLVE` Damped Newton), chế độ `1: Calculate`, và `scripts/cli-conformance-adapter.mjs`.

---

## 2. Bằng chứng Chạy Kiểm định Thực tế (`npm run test:m2`)

| Cổng / Hạng mục | Lệnh tái lập | Kết quả thực tế | Trạng thái |
| --- | --- | --- | :---: |
| **G1 — SSOT Integrity** | `npm run test:ssot && npm run test:conformance:validate` | `50/50` phím, `12/12` chế độ, `47/47` hằng số, `40/40` đơn vị, `161` conformance cases, `36` golden tests, `0` lỗi rò rỉ dòng máy | **PASS** |
| **G2 — Static Safety & Clippy** | `npm run clippy` (`-D warnings`) | `0` lỗi, `0` cảnh báo; khóa cứng `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]` trên toàn bộ mã runtime | **PASS** |
| **G2 — Unit & Native Integration** | `npm run test:rust` | **21/21 test targets PASS** (`ssot_and_state`: 10, `kernel_and_formatter`: 7 gồm đối chiếu 20+ chữ số so với Python 50 chữ số, `conformance_m2`: 2 gồm 95 ca conformance native + nesting/span, `casio-ffi`: 1, `casio-wasm`: 1) | **PASS** |
| **G3 — Conformance (6/12 Suites qua Node.js `runner.mjs`)** | `npm run test:conformance:m2` | **95 / 95 cases PASS (100%)**: Suite 01 (`27/27`), Suite 02 (`10/10`), Suite 03 (`20/20`), Suite 04 (`14/14`), Suite 05 (`12/12`), Suite 12 (`12/12`) | **PASS** |
| **G7 — Performance Benchmark M1** | `npm run bench:m1` (`--release` LTO) | `9/9` phép toán vượt ngưỡng ngân sách cứng | **PASS** |
| **G7 — Performance Benchmark M2** | `npm run bench:m2` (`--release` LTO) | `5/5` bộ phân tích & giải tích số vượt ngưỡng ngân sách cứng từ **6× đến 49×** | **PASS** |

### Bảng số liệu Benchmark Hiệu năng Gate G7 (`--release`, LTO fat)

| Phép toán / Tác vụ | Thực đo (`--release`) | Ngân sách Gate G7 | Hệ số dư hiệu năng |
| --- | :---: | :---: | :---: |
| `Dec24::mul` (24 chữ số, chia hằng `5^23`) | `37.1 ns/op` | `≤ 100 ns` | `2.7×` |
| `Dec24::sub` / `Dec24::add` | `69.9` / `72.4 ns/op` | `≤ 100 ns` | `1.4×` |
| `Dec24::div` (Knuth base-`2^64`) | `105.8 ns/op` | `≤ 200 ns` | `1.9×` |
| `transcendental::sqrt` (24 chữ số) | `371.5 ns/op` | `≤ 5,000 ns` | `13.5×` |
| `transcendental::ln` / `exp` / `sin_cos` | `2.99` / `3.20` / `4.61 µs/op` | `≤ 10 µs` | `2.2×–3.3×` |
| `Parse+Eval` biểu thức khoa học (`sin(30)+2×(3+4)^2-√(2)`) | **`8.01 µs/op`** | `≤ 50 µs` | **`6.2×`** |
| `d/dx(sin(x))|_{π/3}` (Richardson `8×8` stack-only) | **`40.81 µs/op`** | `≤ 2,000 µs` | **`49.0×`** |
| `∫_1^e ln(x) dx` (Gauss-Kronrod G7-K15) | **`56.35 µs/op`** | `≤ 2,000 µs` | **`35.5×`** |
| `∫_1^5 (1/x²) tol=1e-7` (GK15 thích nghi) | **`84.02 µs/op`** | `≤ 2,000 µs` | **`23.8×`** |
| `SOLVE(e^x = 2, seed=1)` (Damped Newton) | **`107.86 µs/op`** | `≤ 2,000 µs` | **`18.5×`** |

---

## 3. Các Phát hiện Kỹ thuật Đã Xử lý Trong Quá trình Thực thi

1. **Môi trường không truy cập `crates.io` (`HTTP 403`):**
   - Toàn bộ workspace được kiến trúc **0 dependency ngoài** (thuần Rust `std` + codec JSON RFC 8259 tự viết + codegen `build.rs` không cần crate ngoài). Kết quả: biên dịch sạch offline trong `< 3s`, không rủi ro chuỗi cung ứng, dung lượng binary & WASM tối thiểu.
2. **Kiểm chứng cứng SSOT tại thời điểm biên dịch phát hiện sai lệch đếm `SETUP`:**
   - `build.rs` bắt ngay `setup-menu.json` có **15** mục (gồm `SETUP_CONTRAST` ở trang 4) thay vì `14`. Đã chuẩn hóa hằng số `SETUP_ITEM_COUNT = 15`.
3. **Tối ưu hiệu năng `Dec24::mul` & `Dec24::div`:**
   - Bản nháp đầu dùng chia bit-by-bit (160 vòng lặp → `746 ns/op` cho `mul`, không đạt ngân sách `100 ns`). Sau khi thay bằng chia hằng `5^23` (2 lệnh `u128/u64`) và Knuth base-`2^64` (2 bước limb) + seed `sqrt`/`cbrt` không cấp phát heap, `mul` giảm **20×** xuống `37.1 ns`, kéo theo `exp`/`ln`/`sin_cos` giảm **7×**.
4. **Sửa treo event loop ở `scripts/cli-conformance-adapter.mjs`:**
   - Thêm cơ chế `ref()` khi có lệnh đang chạy và `unref()` khi hàng đợi rỗng để `node tests/conformance/runner.mjs` thoát tức thời ngay sau test cuối.

---

## 4. Các Điểm Cần Lưu ý / Nợ Kỹ thuật Đẩy Sang M3–M6

1. **Lưu trữ biến `MemoryStore` dạng `String` trung gian:** Hiện biến nhớ `A–F, x, y, z, M, Ans, PreAns` vẫn lưu `StoredScalar { re: String, im: String }` (parse về `Dec24` khi đọc). Khi cài `Complex` ở M3, nên nâng cấp lưu trực tiếp `Dec24` (hoặc `(Dec24, Dec24)`) để bỏ hoàn toàn chi phí parse chuỗi ở vòng lặp biến.
2. **Mở rộng `Lexer` / `Parser` cho M3–M4:** Cần bổ sung toán tử `∠` (Mức 8), tích vô hướng `•` (Mức 9), logic `and` (Mức 12), `or`/`xor`/`xnor` (Mức 13), tiền tố `d`/`h`/`b`/`o` trong `Base-N`, biến `MatA–D`/`VctA–D`, và toán tử quan hệ `=, ≠, >, <, ≥, ≤` cho `Verify`.
3. **Kiểm tra độ phủ mã nguồn (`cargo-llvm-cov`) & Fuzzing 50,000 ca:** Sẽ thực hiện tập trung ở Mốc M6 cùng bộ đóng gói `wasm32` và `check-parity.mjs`.
4. **17 mục `NEEDS_HARDWARE_CHECK` trong SSOT:** Đều được cô lập hoàn toàn trong bảng SSOT sinh bởi `build.rs`, không ảnh hưởng bất kỳ phép tính lõi nào của M0–M2.

---

## 5. Kết luận & Khuyến nghị Bước tiếp theo

- **Verdict:** **`GO`** cho **Mốc M3** (`2: Complex`, `3: Base-N`, `4: Matrix`, `5: Vector` — mục tiêu pass 100% Suites `06`, `07`, `08`, nâng tổng tuân thủ lên `9/12` suites).
