# REV-013: Báo cáo mốc M5 của PLAN-006 — Phím và phép toán còn thiếu

- **Mã báo cáo:** `REV-013` · **Ngày:** `2027-01-02`
- **Kế hoạch:** [`PLAN-006`](../plans/PLAN-006-2027-01-02-lcd-symbols-and-operations-fix.md) mốc M5 · **Thiết kế:** [`DES-006`](../design/DES-006-2027-01-02-engine-screen-view-contract.md)
- **Kết luận:** M5 xong, 7/7 việc, 26/26 kiểm tra đạt. Cả kế hoạch: 34/36 việc, 309/314 kiểm tra. Không mốc nào giảm. T5.7 (menu tiếng Việt) vẫn tạm hoãn.
- **Lỗi để lại:** [`docs/known-issues.md`](../known-issues.md)

Số trang là số in trên sách `fx-580VNX_VI.pdf`.

## 1. Đã sửa

| Việc | Sau khi sửa |
| --- | --- |
| T5.1 | `2°20°30°+0°39°30°` ra `3°0'0"`; phím `°'"` sau kết quả đổi qua lại `2.255` ⇔ `2°15'18"` (tr. 38) |
| T5.2 | Số tuần hoàn nhập ở `ALPHA` `√` theo ảnh mặt máy chính hãng và tr. 25; `ALPHA` `x²` không còn tác dụng. `keymap.json` sửa theo, giữ `NEEDS_HARDWARE_CHECK` |
| T5.3 | `3+3:3×3` dừng sau từng câu, `Disp` chỉ sáng khi còn câu sau; LineI xếp các kết quả chồng nhau (tr. 39) |
| T5.4 | `=` sau kết quả `CALC` hỏi lại giá trị; nhận `y=x+2A` và nhiều câu lệnh; `CALC`, `M+`, `M−` chạy trong Complex (tr. 74–77) |
| T5.5 | `Σx`, `x̄`, `σx`, `a`, `b`, `r`, `x̂`, `ŷ`, `P(`, `Q(`, `R(`, `▸t`… dùng được trong biểu thức; màn hình Statistics giữ phép tính trước đó (tr. 130–136) |
| T5.6 | Tách nhóm chữ số cho số nguyên: `1,234,568` |

Trong CALC, `=` ở biến cuối chỉ ghi giá trị; bấm `=` lần nữa mới tính. Cách này theo tr. 75–76 và theo chuỗi phím trong `03-specs/00-global-behavior/calc-and-solve.md`. Engine trước đây tính ngay ở lần `=` đầu.

## 2. Lỗi do M5 gây ra, đã bắt và sửa trong mốc

| Lỗi | Kiểm tra bắt được |
| --- | --- |
| `2` `=` rồi `SHIFT` `AC` (OFF) làm engine sập | `test:fuzz` |
| Vị trí con trỏ vượt quá câu lệnh đang hiện | `test:fuzz` |
| `𝑥` đứng riêng mất kiểu nghiêng | `test:ui:lcd` |
| `P(3▸t)` ra `0.22295`, sách in `0.22296` | Unit test theo ví dụ tr. 131 |

Ca cuối: giá trị chính xác là `0.2229549`. Công thức xấp xỉ Abramowitz–Stegun 26.2.16 cho `0.2229592` và `0.2452128`, khớp cả hai ví dụ trong sách, nên engine dùng công thức đó cho `P(` `Q(` `R(` của Statistics (K-19). Chế độ Distribution không đổi.

## 3. Bằng chứng

| Lệnh | Kết quả |
| --- | --- |
| `npm run plan:006` | M5 26/26, tổng 309/314 |
| `npm run test:ui:lcd` | 194 màn hình 582×219 và 259 thanh trạng thái, lệch 0 pixel |
| So với hình in tr. 25–26, 38–39, 75–77, 130–136 | 41 hình: 19 trùng khít; 22 lệch 1–36 điểm ở mép nét |
| So lại 78 hình của M4 | 71 khớp, 7 lệch giống REV-012 |
| `cargo test --workspace`, `cargo clippy --all-targets` | Đạt, 0 cảnh báo |
| Conformance, Native và WASM | 225/225 mỗi bên |
| Golden, Native và WASM | 36/36 mỗi bên |
| `test:ssot`, `test:parity`, `test:ffi`, `test:fuzz`, `bench:g7` | Đạt |
| `test:coverage` | Đạt; `parser/` 96,49% |
| `test:ui:integrity`, `test:ui:collision`, `visual-diff`, `test:platform:*` | Đạt |
| Trình duyệt, LCD Classic và Math2D | 10 ca mỗi LCD, đúng nội dung |
| `npm run build:wasm` | 258,75 KB gzip, ngân sách 300 KB |

Trong 22 hình lệch, các hình đã xem từng điểm đều chỉ dày hoặc mỏng hơn một cột ở mép nét, do ảnh in bị thu nhỏ; nội dung và vị trí chữ giống nhau. Phép so này chạy bằng công cụ tạm, chưa nằm trong bộ test của kho mã.

Test mới: `crates/casio-core/tests/keys_and_operations.rs` (11 ca, phần lớn lấy từ ví dụ trong sách).

## 4. Thay đổi kỳ vọng của test có sẵn

- **T3.1, T5.4 trong `rev008-checks.mjs`; `grids_and_results.rs`:** thêm một lần `=` khi dùng `CALC`, lý do ở mục 1.
- **T5.1 trong `rev008-checks.mjs`:** giá trị engine viết bằng `'` và `"` như các bộ test khác của kho; khi vẽ vẫn là `′` `″` theo ảnh `27`.

## 5. Còn tồn

- K-19 đến K-24 trong sổ lỗi: các chỗ của M5 suy từ sách, cần máy thật để chắc.
- Mốc M6 (engine dự phòng viết bằng JavaScript): 2 việc, 5 kiểm tra.
