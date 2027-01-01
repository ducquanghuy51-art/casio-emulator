# REV-002: Báo cáo Đánh giá & Kiểm định Toàn bộ 12 Chế độ (`M3 → M4` & 100% Gate G3 Conformance)

- **Mã báo cáo:** `REV-002`
- **Ngày đánh giá:** `2027-01-01`
- **Kế hoạch nguồn:** [`PLAN-001-2026-12-31-backend-engine-implementation.md`](../plans/PLAN-001-2026-12-31-backend-engine-implementation.md) (Mốc `M3`, `M4`)
- **Thiết kế đối chiếu:** [`DES-001-2026-12-31-backend-engine-and-strict-testing.md`](../design/DES-001-2026-12-31-backend-engine-and-strict-testing.md) (`v1.1`)
- **Báo cáo trước đó:** [`REV-001-2027-01-01-core-kernel-parser-calc-review.md`](./REV-001-2027-01-01-core-kernel-parser-calc-review.md)
- **Kết luận chính thức:** **`GO`** — Đạt **100% PASS TOÀN BỘ 12/12 Conformance Suites (`161/161` ca — Gate G3 XANH HOÀN TOÀN)** và vượt chuẩn hiệu năng Gate G7 trên tất cả chế độ; đủ điều kiện mở khóa **Mốc M5** (`Keystroke Controller`, `2D/1D Editor`, `Menu FSM` & `36 Golden Keystroke Tests`).

---

## 1. Phạm vi Kiểm định

Kiểm toán toàn bộ 11 chế độ bổ sung trong Mốc `M3` (`ba41e6e`) và `M4` (nâng tổng lên đủ **12/12 chế độ `MENU 1–9, A–C`** của Casio fx-580VN X):
- **M3 — 4 Chế độ Đại số:**
  - `2: Complex` (`m02_complex.rs`): `ComplexVal` thuần stack, phép chia Smith chống tràn, `a+bi` ↔ `r∠θ`, `Arg`/`Conjg`/`ReP`/`ImP`/`Abs`, `▶r∠θ`/`▶a+bi`, `√(âm)` hợp lệ / `√(i)` → `Math ERROR`, lũy thừa phức giới hạn `n ∈ {-1, 0, 1, 2, 3}`, ngăn xếp số hiệu dụng 5 mức, không ghi `PreAns`.
  - `3: Base-N` (`m03_base_n.rs`): số nguyên 32-bit bù 2 (`i32`), `DEC`/`HEX`/`BIN`/`OCT`, tiền tố `d`/`h`/`b`/`o`, ưu tiên logic `and` (Mức 12) trước `or`/`xor`/`xnor` (Mức 13), `Not`/`Neg`, chia nguyên cắt về `0`, kiểm tra tràn 32-bit → `Math ERROR`, chữ số sai hệ → `Syntax ERROR`.
  - `4: Matrix` (`m04_matrix.rs`): `MatVal` thuần stack (`[Dec24; 16]`), `MatA–D` (`1×1..4×4`), `MatAns`, `Det` & `Mat⁻¹` (Gauss/Gauss-Jordan chọn trụ từng phần), `Trn`, `Identity(1..4)`, `Abs`, `Mat²`/`Mat³`, ngăn xếp ma trận 3 mức (`Stack ERROR`).
  - `5: Vector` (`m05_vector.rs`): `VctVal` thuần stack 2D/3D, `VctA–D`, `VctAns`, `•` (Mức 9) cao hơn `×` (Mức 10, tự mở rộng `2D × 2D → 3D`), `Abs`, `Angle`, `UnitV`, ngăn xếp vectơ 5 mức.
- **M4 — 7 Chế độ Còn lại:**
  - `6: Statistics` (`m06_statistics.rs`): 1-Variable (`160/80` dòng, tứ phân vị **Moore & McCabe** tính trực tiếp theo tần số tích lũy không trải mảng) + đủ 7 mô hình hồi quy (`80/53` dòng, `a, b, c, r`, `ŷ, x̂, x̂₂`), `Insufficient MEM`.
  - `7: Distribution` (`m07_distribution.rs`): đủ 7 phân phối (`Normal PD/CD` với chuỗi dương `erf` + phân số liên tục Lentz `erfc` đạt 22 chữ số, `Inverse Normal` khởi tạo Acklam + tinh chỉnh bậc 3 Halley trên `Dec24`, `Binomial PD/CD`, `Poisson PD/CD`, `List ≤ 45` & `Variable`).
  - `8: Table` (`m08_table.rs`): `f(x)` (`≤ 45` dòng), `f(x), g(x)` (`≤ 30` dòng), `Range ERROR`, cô lập lỗi cục bộ `"ERROR"` trên từng ô, sửa trực tiếp `x`, bảo toàn biến `x`.
  - `9: Equation/Func` (`m09_equation_func.rs`): hệ PT tuyến tính `2–4` ẩn (`Unique`/`No Solution`/`Infinite Sol` bằng Gauss-Jordan RREF), đa thức bậc `2–4` (công thức kín bậc 2 + Aberth-Ehrlich khởi tạo ấm `f64` đánh bóng `Dec24` cho bậc 3–4, lọc `eqnComplexRoots`, khử trùng nghiệm kép, cực trị parabol & bậc 3).
  - `A: Inequality` (`m10_inequality.rs`): bất phương trình bậc `2–4` bằng bảng xét dấu, gom cụm bội nghiệm & tinh chỉnh đạo hàm cấp `m-1`, xuất chuẩn Casio (`All Real Numbers`, `No Solution`, `x≠r`, `x=r`, hợp khoảng/đoạn).
  - `B: Verify` (`m11_verify.rs`): 6 toán tử quan hệ, chuỗi bất đẳng thức liên hoàn cùng chiều, bắt `Syntax ERROR` khi thiếu toán tử / ngược chiều / lồng trong ngoặc, không ghi đè `Ans`.
  - `C: Ratio` (`m12_ratio.rs`): 2 dạng `A:B = X:D` và `A:B = C:X`, bảo toàn phân số chính xác `MathO`, đúng luật chia `0` (`B=0` lỗi ở dạng 1 nhưng hợp lệ trả `0` ở dạng 2).

---

## 2. Bằng chứng Chạy Kiểm định Thực tế (`npm run test:m4`)

| Cổng / Hạng mục | Lệnh tái lập | Kết quả thực tế | Trạng thái |
| --- | --- | --- | :---: |
| **G1 — SSOT Integrity** | `npm run test:ssot && npm run test:conformance:validate` | `50/50` phím, `12/12` chế độ, `47/47` hằng số, `40/40` đơn vị, `161` conformance cases, `36` golden tests, `0` rò rỉ dòng máy | **PASS** |
| **G2 — Static Safety & Zero-Panic** | `npm run clippy` (`-D warnings`) + `rg` audit | `0` cảnh báo, `0` `unwrap`/`expect`/`panic!`/`unreachable!` trong toàn bộ mã runtime `casio-core` & `casio-ffi` | **PASS** |
| **G2 — Rust Unit & Integration Tests** | `npm run test:rust` | **37/37 test targets PASS** (gồm `conformance_m4` chạy trọn 161 ca native + kiểm thử ca biên mở rộng cho đủ 12 chế độ) | **PASS** |
| **G3 — Conformance (Toàn bộ 12/12 Suites qua Node.js `runner.mjs`)** | `npm run test:conformance:all` | **161 / 161 cases PASS (100%)** trên đủ 12 suites (`01` → `12`) | **PASS** |
| **G7 — Performance Benchmark M3 + M4** | `npm run bench:m3 && npm run bench:m4` (`--release` LTO) | **13/13** phép toán đại số, giải phương trình, bảng giá trị & thống kê vượt ngưỡng ngân sách từ **3.5× đến 55×** | **PASS** |

### Chi tiết 12/12 Conformance Suites (Gate G3 — 161/161 PASS)

| Suite | Nội dung | Kết quả |
| --- | --- | :---: |
| `01-precedence-and-arithmetic` | 13 bậc ưu tiên, nhân ẩn L7, `×10^x`, `FACT`, `÷R`, `GCD/LCM`, `nPr/nCr`, `%` | **27 / 27** |
| `02-fractions-recurring-sexagesimal` | Phân số hỗn số, thập phân tuần hoàn, lục thập phân `°′″`, `S⇔D` | **10 / 10** |
| `03-scientific-and-exact-matho` | Lượng giác góc đặc biệt `MathO`, hyperbolic, lũy thừa, logarit, `Pol`/`Rec` | **20 / 20** |
| `04-calculus-calc-solve` | `∫` GK15, `d/dx` Richardson, `Σ`, `∏`, `CALC`, `SOLVE` | **14 / 14** |
| `05-constants-and-conversions` | 47 hằng số CODATA 2014 & 40 đơn vị NIST SP 811 | **12 / 12** |
| `06-complex-mode` | Mode 2: Số phức, tọa độ cực `∠`, `▶r∠θ`, giới hạn mũ & `√` | **10 / 10** |
| `07-base-n-mode` | Mode 3: 32-bit bù 2, `DEC`/`HEX`/`BIN`/`OCT`, `and`/`or`/`xor`/`xnor`/`Not` | **8 / 8** |
| `08-matrix-and-vector` | Mode 4 (`4×4`, `Det`, `Inv`, `Trn`) & Mode 5 (`×` 2D→3D, `•`, `Angle`, `UnitV`) | **11 / 11** |
| `09-statistics-and-distribution` | Mode 6 (tứ phân vị Moore-McCabe, hồi quy) & Mode 7 (Normal/InvNorm/Binomial/Poisson) | **12 / 12** |
| `10-table-equation-inequality` | Mode 8 (45/30 dòng, ô `ERROR`), Mode 9 (Simul 4 ẩn, Poly 2–4), Mode A (BPT 2–4) | **16 / 16** |
| `11-verify-and-ratio` | Mode B (`TRUE`/`FALSE`, chuỗi liên hoàn) & Mode C (Tỉ lệ thức `MathO`) | **9 / 9** |
| `12-memory-setup-errors-stacks` | `Ans`/`PreAns`/`M`, `:`, `Fix`/`Sci`/`Norm`, `Rnd`, tràn/tụt số, Stack 10/5 | **12 / 12** |
| **Tổng cộng** | **12 / 12 chế độ Casio fx-580VN X** | **161 / 161 (100%)** |

### Bảng số liệu Benchmark Hiệu năng Gate G7 (`--release`, LTO fat)

| Phép toán / Tác vụ | Thực đo (`--release`) | Ngân sách Gate G7 | Hệ số dư hiệu năng |
| --- | :---: | :---: | :---: |
| `Base-N`: `hFF+b1010+o10+d5` | `1.16 µs/op` | `≤ 50 µs` | `43.1×` |
| `Equation`: `Simul 4×4` (Gauss-Jordan RREF) | **`3.61 µs/op`** | `≤ 200 µs` | **`55.4×`** |
| `Matrix 4×4`: `Det(MatA)` | `6.03 µs/op` | `≤ 200 µs` | `33.2×` |
| `Complex`: `(2∠30×3∠60)▶r∠θ` | `6.49 µs/op` | `≤ 200 µs` | `30.8×` |
| `Vector 3D`: `Angle(VctA, VctB)` | `8.44 µs/op` | `≤ 200 µs` | `23.7×` |
| `Inequality`: Bất phương trình bậc 4 | **`15.72 µs/op`** | `≤ 200 µs` | **`12.7×`** |
| `Matrix 4×4`: `MatA × MatB` | `19.70 µs/op` | `≤ 200 µs` | `10.2×` |
| `Distribution`: `Normal CD [-1, 1]` | `20.57 µs/op` | `≤ 200 µs` | `9.7×` |
| `Matrix 4×4`: `MatA⁻¹` (Gauss-Jordan) | `23.05 µs/op` | `≤ 200 µs` | `8.7×` |
| `Equation`: `Poly4` (Aberth-Ehrlich `f64` + `Dec24`) | **`24.14 µs/op`** | `≤ 200 µs` | **`8.3×`** |
| `Distribution`: `Inverse Normal (0.975)` | `36.22 µs/op` | `≤ 500 µs` | `13.8×` |
| `Statistics`: 1-Var `160` dòng + tứ phân vị | `74.88 µs/op` | `≤ 500 µs` | `6.7×` |
| `Table`: `45` dòng `f(x) = x² + sin(x)` | **`287.27 µs/op`** | `≤ 1,000 µs` | **`3.5×`** |

---

## 3. Các Phát hiện Kỹ thuật Đã Xử lý Trong Quá trình Thực thi

1. **Tối ưu hiệu năng `Poly4` & `Inequality Deg 4` vượt ngưỡng Gate G7 (tăng tốc `16.5×–24×`):**
   - Bản nháp đầu chạy Aberth-Ehrlich thuần `Dec24` từ vòng tròn Cauchy kèm gọi `abs_mod()` (chứa `sqrt`) trong vòng lặp trong mất `398.30 µs/op` (vượt ngân sách `200 µs`).
   - Sau khi bổ sung khởi tạo ấm bằng Aberth-Ehrlich `f64` (`< 1 µs` đạt 14–15 chữ số) + chuyển kiểm tra hội tụ nội vòng sang chuẩn `L∞` (`max(|re|, |im|)`) + đánh bóng hội tụ bậc 3 trên `Dec24` 24 chữ số (fallback hoàn toàn về `Dec24` nếu hệ số `> 1e60`), thời gian giảm từ `398.30 µs` → **`24.14 µs/op`** (`Poly4`) và `380.35 µs` → **`15.72 µs/op`** (`Inequality Deg 4`).
2. **Tuân thủ tuyệt đối chính sách Zero-Panic:**
   - Rà soát loại bỏ mọi `unreachable!()` tiềm ẩn trong `m03_base_n.rs` và toàn bộ 12 module chế độ. Mọi lỗi biên (tràn 32-bit, suy biến ma trận, quá 160/80/53 dòng thống kê, vượt 45/30 dòng bảng, toán tử ngược chiều `Verify`, chia 0 `Ratio`) đều trả `Result<_, CasioError>`.
3. **Độ chính xác đuôi phân phối chuẩn & nghiệm bội bất phương trình:**
   - `Normal CD` tách nhánh `erfc` khi cả hai cận cùng dấu để tránh triệt tiêu chữ số ở vùng đuôi xa; `Inverse Normal` giải đối xứng trên nhánh `min(p, 1-p)` với bước Halley trên `Dec24` đạt sai số `< 1e-13`.
   - `Inequality` gom cụm nghiệm thực gần nhau và đánh bóng bằng đạo hàm cấp `m-1` (`P^{(m-1)}(r) = 0`), bảo đảm chính xác tuyệt đối cho các nghiệm bội chẵn (`x² > 0 → x≠0`, `x² ≤ 0 → x=0`).

---

## 4. Điểm Lưu ý Đẩy Sang M5–M6

1. **Mốc M5 (`Keystroke Controller`, `2D/1D Editor`, `Menu FSM` & Gate G4):** Toàn bộ 12 chế độ đã sẵn sàng API toán học thuần; M5 chỉ cần xây dựng tầng điều phối chuỗi phím vật lý (`50` phím × `5` lớp từ SSOT), bộ soạn thảo `MathI`/`LineI`, máy trạng thái `MENU`/`SETUP`/`OPTN` và chạy pass `36/36` ca `05-golden-tests/*.json`.
2. **Mốc M6 (Đa nền tảng & Stress Test):** Kiểm tra cài đặt target `wasm32-unknown-unknown` (hoặc biên dịch WASM tương ứng), hoàn thiện `@casio/web-sdk`, kiểm thử `Native ↔ WASM` bit-for-bit parity, Fuzzing `50,000+` biểu thức, mở rộng bộ Conformance lên `≥ 220` ca, và đo độ phủ mã nguồn.
3. **17 mục `NEEDS_HARDWARE_CHECK` trong SSOT:** Tiếp tục được cô lập nguyên trạng, không thay đổi cờ khi chưa có xác thực từ máy thật.

---

## 5. Kết luận & Bước tiếp theo

- **Verdict:** **`GO`** cho **Mốc M5** (`controller/{keymap,editor,menu_fsm,engine}.rs` + `tests/golden_native.rs` + `scripts/run-golden-tests.mjs`, mục tiêu Gate G4 **36/36 Golden Keystroke Tests PASS**).
