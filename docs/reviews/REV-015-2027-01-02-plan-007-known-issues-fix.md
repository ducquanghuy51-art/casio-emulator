# REV-015 — Báo cáo PLAN-007: sửa các lỗi đã biết

- **Kế hoạch:** [`PLAN-007`](../plans/PLAN-007-2027-01-02-known-issues-fix.md)
- **Sổ lỗi:** [`known-issues.md`](../known-issues.md)
- **Ảnh cần từ máy thật:** [`hardware-photos-needed.md`](../hardware-photos-needed.md)

## 1. Kết luận

Mười trong mười một lỗi của PLAN-007 đã sửa. K-25 (engine dự phòng) làm thêm đúng phạm vi đã định, phần còn lại vẫn báo `Not Supported`. Trong lúc sửa và so hai engine còn tìm ra các lỗi khác với sách; những lỗi đó cũng đã sửa, xem mục 3.

Sáu agent làm song song, mỗi agent một bản sao riêng của kho mã, rồi ghép lần lượt.

## 2. Sáu nhóm việc

| Nhóm | Mã | Trước | Sau |
| --- | --- | --- | --- |
| A | K-02 | `−5÷R2` báo `Math ERROR` | `-5/2`, như phép chia thường (tr. 44) |
| A | K-26 | Cho tới 32 ngoặc | 24 ngoặc, ngoặc thứ 25 báo `Stack ERROR` (tr. 185) |
| B | K-03 | `∫(sin(x)+cos(x))²` từ 0 đến π ra `3.141592654` | `π` (tr. 63) |
| B | K-04 | `𝑒−Σ(1/x!)` ra `2.731266076×10⁻⁸` | `2.731267×10⁻⁸` (tr. 66) |
| C | K-05 | `INS` ở MathI bật ghi đè | Khuôn kế tiếp bọc giá trị sau con trỏ (tr. 23) |
| C | K-06 | `1` `▭/▭` `2` `+` `3` ra `7/2` | `1/5`; phải bấm `▶` mới ra khỏi mẫu số |
| C | K-07 | Tự hiện `)` | Chỉ hiện những gì đã gõ |
| C | K-27 | Dòng nhập không giới hạn | 199 byte, con trỏ thành khối khi còn từ 10 byte |
| D | K-08 | `Contrast` không đổi gì | 17 nấc, trên cả năm kiểu LCD |
| E | K-25 | Chưa có biến nhớ, `STO`, `M±`, `log■□`, hỗn số, lịch sử, `SETUP` | Đã có, tính cùng cách với engine chính |
| F | K-09 | WASM 258,92 KB | 222,50 KB sau khi ghép tất cả; ngân sách trở lại 250 KB |

## 3. Lỗi tìm thêm và đã sửa

Giá trị sai hoặc báo lỗi sai:

- `2/3` `▶` `x²` ra `2/9`, đúng là `4/9` (tr. 177).
- `3C(2)` với biến C đọc thành tổ hợp.
- `6÷Rnd(4)` đọc thành `÷R`.
- `(−8)^(1/3)` ở Complex, Matrix, Vector báo `Math ERROR` (tr. 208).
- `5 =` `+1 =` `M+` cộng `7` thay vì `6` (tr. 51).
- `M+`, `STO` trên phép tính gọi lại bằng `▲` lấy kết quả cuối cùng thay vì số đang hiện.
- `RECALL` với số âm 10 chữ số mất chữ số cuối.
- `RECALL` một biến không đổi `Ans` (tr. 47).

Cách hiện và thao tác:

- Biến nhớ và `Ans` giữ phân số, căn, độ phút giây; màn hình `RECALL` giống hình ở tr. 49.
- `1÷5` ở LineI/LineO hiện `0.2` trước (tr. 28, 29, 32).
- `Rnd` sau kết quả gõ `Rnd(Ans` (tr. 73).
- `UNDO` lần thứ hai làm lại phím vừa hoàn tác (tr. 23).
- `ON` và đổi `Input/Output` xóa lịch sử (tr. 45).
- `RESET` giữ ngôn ngữ (tr. 3, 16).
- Ký hiệu trạng thái không còn hiện trên menu của LCD SVG.

## 4. Kiểm tra

Chạy trên mã cuối cùng, ngày 2027-01-02. Mọi lệnh kết thúc với mã `0`.

| Kiểm tra | Kết quả |
| --- | --- |
| `cargo test --workspace` | 216 đạt, 0 lỗi |
| `cargo clippy --workspace --all-targets -- -D warnings` | Không cảnh báo |
| 19 cổng: SSOT, conformance, golden, parity, FFI, fuzz, UI, platform P1–P4, `plan:006:check`, `docs:axes:check` | Đạt cả 19 |
| Engine dự phòng so với engine chính, 3 × 12.000 chuỗi phím (seed 41, 52, 63) | 0 giá trị lệch |
| `test:coverage`, `bench:g7`, `visual-diff.mjs` | Đạt |
| WASM | 222,50 KB gzip, ngân sách 250 KB |

## 5. Còn lại

- K-25: phần engine dự phòng chưa hỗ trợ.
- K-28: Complex chưa làm tròn giá trị trung gian về 15 chữ số.
- K-29: bên trong `∫` `d/dx` `Σ` `∏` chồng lệnh bắt đầu lại từ đầu.
- Mục 3 của sổ lỗi: các chỗ suy đoán, chờ ảnh máy thật.
