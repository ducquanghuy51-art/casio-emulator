# 03. Nhập liệu, Hiển thị & Hệ thống Bộ nhớ

## 1. Chế độ nhập và xuất biểu thức

- **Natural Textbook Display (`MathI/MathO`, `MathI/DecimalO`)**:
  - Phân số, căn bậc hai/n, lũy thừa, tích phân, vi phân, `Σ`, `∏`, logarit cơ số bất kỳ, giá trị tuyệt đối được hiển thị trực quan đúng cấu trúc toán học sách giáo khoa.
  - Tự động chèn dấu đóng ngoặc còn thiếu ở cuối biểu thức khi nhấn `=`.
  - Hỗ trợ **kết hợp giá trị vào hàm** (bọc biểu thức đã nhập bằng một hàm).
- **Line Display (`LineI/LineO`, `LineI/DecimalO`)**:
  - Nhập và xuất trên một dòng ký tự.
  - Hỗ trợ chế độ nhập **ghi đè (Overwrite)** bằng phím `SHIFT` + `DEL` (`INS`).

## 2. Hoàn tác (`UNDO`) & Chỉnh sửa

- `DEL`: Xóa ký tự trước con trỏ hoặc xóa khung hàm.
- `SHIFT` + `DEL` (`UNDO` trong ngữ cảnh nhập biểu thức trên ClassWiz / tùy phiên bản) — hoàn tác thao tác xóa/sửa gần nhất (`AC`, `DEL`, ...).
- Khi xảy ra lỗi (`Math ERROR`, `Syntax ERROR`, ...): nhấn `◀` hoặc `▶` để quay về biểu thức ngay tại vị trí phát sinh lỗi.

## 3. Lịch sử tính toán & Hiển thị lại (Replay / Multi-replay)

- Sau khi thực hiện phép tính, kết quả và biểu thức được lưu vào **Lịch sử tính toán (Calculation History)**.
- Dùng phím `▲` / `▼` để duyệt lại các phép tính trước đó.
- Nhấn `◀` / `▶` ngay sau khi hiển thị kết quả để đưa con trỏ vào biểu thức vừa tính và chỉnh sửa.
- **Tính toán liên tục (Continuous Calculation)**: Sau khi ra kết quả, nếu nhấn trực tiếp toán tử (`+`, `−`, `×`, `÷`, `x²`, ...), máy tự động chèn `Ans` phía trước toán tử.

## 4. Đa câu lệnh (Multi-statement `:`)

- Cho phép ghép nhiều phép tính trên cùng một dòng bằng dấu `:` (`ALPHA` + `∫`).
- Khi nhấn `=`, máy thực thi lần lượt từng câu lệnh từ trái sang phải; chỉ báo `Disp` hiện lên giữa các bước trung gian.
- Nhấn `=` tiếp để chuyển sang câu lệnh kế tiếp.

## 5. Chuyển đổi dạng kết quả

- **`S⇔D`**: Chuyển đổi luân phiên giữa:
  - Dạng chuẩn (phân số, căn thức, `π`) ↔ Dạng số thập phân ↔ Dạng số thập phân tuần hoàn (khi thỏa điều kiện).
- **`SHIFT` + `S⇔D`** (`a b/c ⇔ d/c`): Chuyển đổi giữa hỗn số và phân số thường.
- **`SHIFT` + `=` (`≈`)**: Ép trả về giá trị thập phân ngay lập tức ngay cả khi đang ở `MathI/MathO`.
- **Điều kiện hiển thị dạng vô tỷ (`√`, `π`)**: Áp dụng cho các biểu thức có chứa căn bậc hai, `π`, hoặc kết quả hàm lượng giác tại các góc đặc biệt (bội số của `15°`, `π/12`, ...), trong phạm vi giới hạn nội bộ của ClassWiz.

## 6. Ký pháp & ký hiệu kỹ thuật (`ENG` / `Engineer Symbol`)

- `ENG`: Tăng số mũ `10^{3k}` mỗi lần `3` đơn vị (ví dụ `1234 → 1.234 × 10³`).
- `SHIFT` + `ENG` (`←`): Giảm số mũ `3` đơn vị.
- Khi bật `Engineer Symbol: On` trong `SETUP`, máy cho phép nhập và hiển thị các tiền tố SI:
  - Nhỏ: `f` (`10⁻¹⁵`), `p` (`10⁻¹²`), `n` (`10⁻⁹`), `μ` (`10⁻⁶`), `m` (`10⁻³`)
  - Lớn: `k` (`10³`), `M` (`10⁶`), `G` (`10⁹`), `T` (`10¹²`), `P` (`10¹⁵`), `E` (`10¹⁸`)

## 7. Hệ thống Bộ nhớ (Memory)

| Loại bộ nhớ | Ký hiệu | Số lượng | Cách truy cập / Ghi chú |
| ----------- | :-----: | :------: | ----------------------- |
| Bộ nhớ trả lời | `Ans` | 1 | Tự động cập nhật sau mỗi phép tính thành công; gọi bằng phím `Ans` |
| Bộ nhớ trả lời trước đó | `PreAns` | 1 | Lưu giá trị của `Ans` ngay trước phép tính gần nhất; gọi bằng `ALPHA` + `Ans` (chỉ trong `Calculate` / hỗ trợ) |
| Biến nhớ người dùng | `A, B, C, D, E, F, x, y, z` | 9 | Gán: `<giá trị>` → `STO` → `<biến>`. Gọi: `ALPHA` + `<biến>` (riêng `x` có phím độc lập) |
| Bộ nhớ độc lập | `M` | 1 | Cộng dồn: `M+`. Trừ dồn: `SHIFT` + `M+` (`M−`). Gọi: `ALPHA` + `M+` |
| Danh sách biến | Variable List | — | Nhấn `SHIFT` + `STO` (`RECALL`) để xem toàn bộ giá trị `A, B, C, D, E, F, x, y, z, M` trên một màn hình |
| Bảo vệ bộ nhớ | Memory Protection | — | Giữ nguyên giá trị biến khi tắt nguồn; chỉ xóa khi thực hiện `RESET` hoặc ghi đè |
