# REV-009: Báo cáo mốc M1 của PLAN-006 — Giá trị sai không báo lỗi

- **Mã báo cáo:** `REV-009` · **Ngày:** `2027-01-02`
- **Kế hoạch:** [`PLAN-006`](../plans/PLAN-006-2027-01-02-lcd-symbols-and-operations-fix.md) mốc M1 và việc T5.8 · **Thiết kế:** [`DES-006`](../design/DES-006-2027-01-02-engine-screen-view-contract.md)
- **Kết luận:** M1 xong, 17/17 kiểm tra đạt. T5.8 xong, 4/4. Không mốc nào giảm số kiểm tra đạt.

## 1. Đã sửa

| Thao tác | Trước | Sau | Nguồn |
| --- | --- | --- | --- |
| `3+5` `STO` `A` | Lưu `Ans` cũ | Lưu `8`, dòng nhập `3+5→A`; biểu thức lỗi thì báo lỗi, không ghi biến | PDF tr. 49 |
| `4×6` `STO` phím `x` | Không lưu | Lưu `24` vào `x` | PDF tr. 49 |
| `7` `STO` `M+` khi `M = 5` | `M = 12` | `M = 7` | KB `memory-and-variables.md` |
| `RECALL` `A` rồi `STO` `B` | `B` nhận `Ans` | `B` nhận giá trị của `A` | Giá trị đang hiện |
| `SHIFT` phân số, `2 1/3` | `213` | `7/3`, khuôn ba ô | PDF tr. 34, ảnh `01-shift-mixed-fraction.png` |
| LineI: `2⌟1⌟3` | `2/3` | `7/3` | PDF tr. 34 |
| Menu Engineer Symbol, `5𝐌`, Engineer Symbol tắt | `5 × biến M` | `5000000` | PDF tr. 41, ảnh `22-optn-engineer-symbol.png` |
| `2M` với biến `M = 5`, Engineer Symbol bật | `2` mêga | `10` | Chữ đậm và chữ thường là hai ký hiệu khác nhau |
| `123` `=` `SHIFT` `ENG` | `123×10⁰` | `0.123×10³` | Ảnh của chủ dự án, PDF tr. 40 |
| `999𝐤+25𝐤` `=` `ENG` | `1.024M` | `1024𝐤` | PDF tr. 41 |

Menu Engineer Symbol nay một trang, chọn bằng `1`–`9`, `A`, `B` như máy thật.

## 2. Glyph mới

- 10 chữ đậm `𝐦 𝛍 𝐧 𝐩 𝐟 𝐌 𝐆 𝐓 𝐏 𝐄` lấy từ ảnh Tier A; `𝐤` ở menu trùng khớp `𝐤` đã có.
- `→` và `⌟` không có trong kho ảnh Tier A. Lấy từ ảnh LCD trong PDF chính hãng (phóng 1,675 lần) bằng cách đọc điểm ở tâm ô; các chữ đã biết đứng cạnh ra đúng 100%.

## 3. Bằng chứng

| Cổng | Kết quả |
| --- | --- |
| `test:ssot`, `test:conformance:validate` | Đạt |
| `cargo clippy -D warnings`, `cargo test --workspace` | Đạt, có 13 ca mới trong `tests/silent_wrong_values.rs` |
| Conformance | 225/225 native, 225/225 WASM |
| Golden, parity native/WASM | 36/36 ở cả hai bản, trùng từng bit |
| `test:coverage` | Đạt ngưỡng |
| `test:ui:lcd` | 194 màn hình, 256 thanh chỉ báo, 0 pixel lệch |
| `test:platform` | Đạt, gồm Chrome |
| WASM | 216,46 KB gzip, ngân sách 250 KB |
| Trình duyệt | Bấm `3+5 STO A`, `2 1/3 =`, `123 = SHIFT ENG` trên live preview: hiện đúng |

Kỳ vọng đổi vì hành vi cũ sai: ca `FMT-005` thêm `5.0005𝐤`; hai ca trong `kernel_and_formatter.rs` chuyển `k`, `μ` sang chữ đậm. Nguồn: ảnh `30-result-eng-symbol-1200-comma.png`.

## 4. Còn tồn

- **Cần máy thật:** `x²` ngay sau phân số đang áp vào mẫu số (`(2)/(3)²` = 2/9); phần nguyên âm trong khuôn hỗn số được hiểu là −(2⅓); `STO` ngay sau khi có kết quả có đổi dòng nhập hay không.
- **Chưa vẽ:** menu Engineer Symbol trên LCD Pixel-Exact (T2.2); bố cục LineI, gồm ảnh của chủ dự án (T4.5); hỗn số trên LCD Classic và Math2D còn là chữ thô (T4.7).
- **Hoãn:** menu tiếng Việt (T5.7), theo yêu cầu của chủ dự án.
