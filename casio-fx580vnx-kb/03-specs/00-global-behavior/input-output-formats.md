# Hành vi Toàn cục: Định dạng Nhập/Xuất (`Input/Output`) & Hiển thị Kết quả

> Trạng thái xác thực: `VERIFIED_OFFICIAL` (theo tài liệu chính hãng Casio fx-580VN X).

## 1. Bốn chế độ Nhập/Xuất (`[SHIFT] [MENU] (SETUP)` → `1: Input/Output`)

| Tùy chọn | Chỉ báo LCD | Nhập liệu | Xuất kết quả mặc định | Trạng thái |
| -------- | :---------: | --------- | --------------------- | ---------- |
| `1: MathI/MathO` ◆ | `√` | Khuôn mẫu 2D sách giáo khoa | Phân số, căn thức (`√`), `π` nếu thỏa điều kiện; ngược lại thập phân | `VERIFIED_OFFICIAL` |
| `2: MathI/DecimalO` | `√` | Khuôn mẫu 2D sách giáo khoa | Luôn xuất số thập phân (vẫn bấm `[S⇔D]` đổi lại phân số/vô tỷ được) | `VERIFIED_OFFICIAL` |
| `3: LineI/LineO` | *(tắt `√`)* | Một dòng tuyến tính (`a┘b`, hàm có ngoặc) | Phân số tuyến tính `a┘b` hoặc thập phân (không xuất `√`/`π`) | `VERIFIED_OFFICIAL` |
| `4: LineI/DecimalO` | *(tắt `√`)* | Một dòng tuyến tính | Luôn xuất số thập phân | `VERIFIED_OFFICIAL` |

## 2. Điều hướng & chỉnh sửa biểu thức

- **Khuôn mẫu 2D (`MathI`)**:
  - `[◀]` / `[▶]`: di chuyển qua từng ô slot; `[▲]` / `[▼]`: chuyển nhanh tử/mẫu hoặc cận trên/dưới.
  - `[SHIFT] [▶]` (`KEY_SHIFT` `KEY_RIGHT`): nhảy ra ngay sau toàn bộ khuôn mẫu (`■ □/□`, `∫`, `Σ`, `∏`).
  - `[SHIFT] [◀]` (`KEY_SHIFT` `KEY_LEFT`): nhảy ra ngay trước khuôn mẫu.
  - `[ALPHA] [DEL]` (`UNDO`): hoàn tác/làm lại thao tác xóa hoặc sửa (chỉ hoạt động ở `MathI`).
- **Tuyến tính 1D (`LineI`)**:
  - `[SHIFT] [DEL]` (`INS`): chuyển qua lại giữa chế độ Chèn (con trỏ `|`) và Ghi đè (con trỏ `_`).
  - Hiển thị tối đa **4 dòng** (`Normal Font`) hoặc **6 dòng** (`Small Font`).
  - Cho phép nhập tham số dung sai `tol` cho `∫` và `d/dx`.
- **Giản lược dấu đóng ngoặc**: Mọi dấu `)` còn thiếu ở cuối biểu thức tự động được đóng ngầm khi nhấn `[=]` hoặc trước `:`.

## 3. Quy tắc hiển thị Dạng số vô tỷ (`√`, `π`), Phân số & Tuần hoàn

| Dạng xuất | Điều kiện áp dụng | Giới hạn cứng | Trạng thái |
| --------- | ----------------- | ------------- | ---------- |
| Phân số / Hỗn số | `MathI/MathO` hoặc `LineI/LineO` | Tổng số ký tự (phần nguyên + tử + mẫu + ký hiệu tách) **`≤ 10`**; vượt 10 → thập phân | `VERIFIED_OFFICIAL` |
| Dạng căn thức `√` | Chỉ `MathI/MathO` | Dạng `±a√b/c` hoặc `(a√b ± c√d)/e` (bội góc `15°`, phép cộng/nhân/trục căn thức sơ cấp) | `VERIFIED_OFFICIAL` |
| Dạng chứa `π` | Chỉ `MathI/MathO` | Dạng `nπ`, `(d/c)π`, `(a b/c)π` với **`|x| < 10⁶`** | `VERIFIED_OFFICIAL` |
| Thập phân tuần hoàn | `SETUP → Recurring Dec: On` | Hỗn số tương đương `≤ 10` ký tự và mẫu tối giản có ước nguyên tố khác `2, 5` | `VERIFIED_OFFICIAL` |

## 4. Quy tắc phím `[S⇔D]`, `[SHIFT] [S⇔D]` và `[SHIFT] [=]` (`≈`)

- `[SHIFT] [=]` (`≈`): Ép kết quả xuất thẳng dạng thập phân ngay cả khi đang ở `MathI/MathO`.
- `[S⇔D]`:
  - Nếu là phân số tuần hoàn & `Recurring Dec: On`: xoay vòng `Phân số → Thập phân tuần hoàn → Thập phân → Phân số`.
  - Nếu là dạng `√` hoặc `π`: xoay vòng `Dạng vô tỷ ↔ Thập phân`.
- `[SHIFT] [S⇔D]` (`a b/c ⇔ d/c`): Đổi trực tiếp giữa hỗn số và phân số thường.

## 5. Quy tắc Dấu thập phân (`Decimal Mark`) & Dấu tách kết quả

- Trong khi **nhập liệu**, màn hình luôn hiển thị dấu chấm `.`.
- `Decimal Mark: Dot` ◆: Kết quả dùng dấu `.`, nhiều kết quả (vd `Pol`, `Inequality`) tách bằng dấu phẩy `,`.
- `Decimal Mark: Comma`: Kết quả dùng dấu `,`, nhiều kết quả tách bằng dấu chấm phẩy `;`.
