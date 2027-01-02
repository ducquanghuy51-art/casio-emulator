# PLAN-007: Sửa các lỗi đã biết trong sổ lỗi

- **Mã kế hoạch:** `PLAN-007` · **Ngày lập:** `2027-01-02`
- **Nguồn:** [`docs/known-issues.md`](../known-issues.md) mục 2 · **Thiết kế liên quan:** [`DES-001`](../design/DES-001-2026-12-31-backend-engine-and-strict-testing.md), [`DES-006`](../design/DES-006-2027-01-02-engine-screen-view-contract.md)
- **Trạng thái:** Hoàn thành 2027-01-02, báo cáo [`REV-015`](../reviews/REV-015-2027-01-02-plan-007-known-issues-fix.md)
- **Ngoài phạm vi:** K-01 và mục 3 của sổ lỗi, vì cần ảnh máy thật; menu tiếng Việt (T5.7).

## 1. Việc

Sáu nhóm làm song song, mỗi nhóm trên một nhánh riêng, sau đó ghép lại.

| Nhóm | Lỗi | Tiêu chí nghiệm thu |
| --- | --- | --- |
| A | K-02, K-26 | `-5÷R2` ra `-2.5`, `20000000000÷R17` tính như phép chia thường (tr. 44). Ngoặc đơn chiếm chồng lệnh (tr. 185) |
| B | K-03, K-04 | `∫(sin(x)+cos(x))²` từ 0 đến π hiện `π` (tr. 63). `e−Σ(1/x!)` ra `2.731267×10⁻⁸` (tr. 66) |
| C | K-05, K-06, K-07, K-27 | `INS` bọc giá trị sau con trỏ vào khuôn ở MathI (tr. 24). Con trỏ chỉ rời khuôn khi bấm phím mũi tên (tr. 23). Không tự hiện `)`. Dòng nhập có giới hạn, con trỏ đổi hình khi còn từ 10 byte |
| D | K-08 | `Contrast` đổi độ đậm trên mọi LCD |
| E | K-25 | Engine dự phòng làm thêm được biến nhớ, `STO`, `M±`, `log■□`, hỗn số, `▲` `▼`; phần còn lại vẫn báo `Not Supported` |
| F | K-09 | WASM dưới 250 KB gzip, không giảm tốc độ quá ngân sách `bench:g7` |

## 2. Nghiệm thu chung

- Mỗi lỗi có test tự động lấy từ ví dụ trong sách.
- `npm run test:everything` đạt sau khi ghép; 314/314 kiểm tra của PLAN-006 không giảm.
- Báo cáo `REV-015`, kèm danh sách ảnh cần từ máy thật.
