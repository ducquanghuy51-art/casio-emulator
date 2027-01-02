# REV-012: Báo cáo mốc M4 của PLAN-006 — Ký hiệu toán 2D

- **Mã báo cáo:** `REV-012` · **Ngày:** `2027-01-02`
- **Kế hoạch:** [`PLAN-006`](../plans/PLAN-006-2027-01-02-lcd-symbols-and-operations-fix.md) mốc M4 · **Thiết kế:** [`DES-006`](../design/DES-006-2027-01-02-engine-screen-view-contract.md)
- **Kết luận:** M4 xong, 7/7 việc, 90/90 kiểm tra đạt. Cả kế hoạch: 28/36 việc, 293/314 kiểm tra. Không mốc nào giảm.
- **Lỗi để lại:** [`docs/known-issues.md`](../known-issues.md)

## 1. Đã sửa

| Việc | Sau khi sửa |
| --- | --- |
| T4.1 | `∫` `d/d𝑥` `Σ` `∏` vẽ dạng 2D, con trỏ vào từng ô; cận nhận cả `π`, `𝑒` và phân số |
| T4.2 | `log₂`, `∛`, `ⁿ√`, `10^■`, `𝑒^■`, `□²`, `□⁻¹`; ngoặc cao theo nội dung |
| T4.3 | `sin⁻¹`, `×₁₀`, `𝑷` `𝑪` đậm, biến nghiêng, dấu âm ngắn, hằng số và phép đổi đơn vị theo ký hiệu |
| T4.4 | Kết quả dài cuộn bằng `◀` `▶`; dòng nhập dài hơn màn hình có `▷` khi đang hiện kết quả |
| T4.5 | LineI viết trên nhiều dòng, 17 ký tự một dòng, kết quả ngay bên dưới; `_` chỉ hiện khi ghi đè |
| T4.6 | `÷R`, `1M+`, `r=` `θ=`, tiền tố kỹ thuật |
| T4.7 | LCD Classic và Math2D dùng chung ma trận điểm của engine pixel; bỏ phần dàn chữ riêng gây đè số mũ và cắt mép |

Các lỗi cho giá trị sai hoặc làm hỏng biểu thức được sửa luôn trong mốc này, liệt kê ở mục 4 của sổ lỗi. Trình soạn biểu thức (`controller/editor.rs`) được viết lại: dòng nhập là danh sách phần tử, nên `◀` `▶` `DEL` đi theo từng ký hiệu và vào lại được khuôn đã nhập.

Ba ảnh máy thật mới (`32`, `33`, `34` trong `lcd-references/calc-results-and-errors/`):

- Chữ hex `00ABCDEF` và các số mũ `0`–`9`: glyph đã vẽ trùng khít.
- `xInv=` với `Area = 0`: máy thật ra `−9.99×10⁹⁹`, engine trước đó báo Math ERROR.

## 2. Bằng chứng

| Lệnh | Kết quả |
| --- | --- |
| `npm run plan:006` | M4 90/90, tổng 293/314 |
| `npm run test:ui:lcd` | 194 màn hình 582×219 và 259 thanh trạng thái, lệch 0 pixel |
| So với hình in trong sách (tr. 20–71) | 78 ca: 71 khớp; 5 lệch do sai số lấy mẫu ảnh in; 2 lệch ở giá trị kết quả (K-03, K-04) |
| `cargo test --workspace`, `cargo clippy --all-targets` | Đạt, 0 cảnh báo |
| Conformance, Native và WASM | 225/225 mỗi bên |
| Golden, Native và WASM | 36/36 mỗi bên |
| `test:parity`, `test:ffi`, `test:fuzz`, `bench:g7` | Đạt |
| `test:coverage` | Đạt; `parser/` 96,03% |
| `test:ui:integrity`, `test:ui:collision`, `test:platform:*` | Đạt |
| Trình duyệt, LCD Classic và Math2D | 12 ca mỗi LCD, không chữ thô, không cắt mép |
| `npm run build:wasm` | 251,57 KB gzip, ngân sách 300 KB |

Phép so với hình in chạy bằng công cụ tạm, chưa nằm trong bộ test của kho mã.

## 3. Thay đổi kỳ vọng của test có sẵn

- **Conformance `DIST-006`:** đổi `Area = 1` thành `1.1`. Trước đây ca này đòi `Area = 1` báo lỗi; theo ảnh `Area = 0` thì hai đầu mút cho `±9.99×10⁹⁹`.
- **`coverage_boost.rs`:** hai khẳng định về `inverse_normal` tại 0 và 1, cùng lý do.
- **`menus_and_lists.rs`:** hằng số và phép đổi chèn theo ký hiệu trên LCD (`c₀`, `in▸cm`).
- **T4.5, ảnh `05`:** thêm phím `INS`, vì `_` là con trỏ ghi đè (PDF tr. 20). Ảnh `31`: thêm `▲` để khớp thanh trạng thái của ảnh.

## 4. Quyết định của chủ dự án

- Ngân sách WASM nâng từ 250 KB lên 300 KB, tinh gọn lại sau (K-09).
- Mâu thuẫn thứ tự nghiệm bậc ba và các lỗi không nghiêm trọng: ghi sổ, sửa sau.

## 5. Còn tồn

Xem [`docs/known-issues.md`](../known-issues.md): 1 mâu thuẫn tài liệu, 8 lỗi chưa sửa, 9 chỗ vẽ theo suy đoán. Việc kế tiếp là mốc M5.
