# 11. Chế độ `B: Verify` (Kiểm tra Đúng/Sai) & `C: Ratio` (Tỷ lệ thức)

## 1. Phương thức `B: Verify` (Kiểm tra tính đúng đắn của biểu thức)

- Chỉ báo trạng thái: **`VERIFY`**.
- Mục đích: Đánh giá biểu thức chứa toán tử quan hệ và trả về **`TRUE`** (`Đúng`) hoặc **`FALSE`** (`Sai`).

### 1.1 6 toán tử quan hệ (truy cập qua `OPTN`)

| Phím | Toán tử | Ý nghĩa |
| :--: | :-----: | ------- |
| `1` | `=` | Bằng |
| `2` | `≠` | Khác |
| `3` | `>` | Lớn hơn |
| `4` | `<` | Nhỏ hơn |
| `5` | `≥` | Lớn hơn hoặc bằng |
| `6` | `≤` | Nhỏ hơn hoặc bằng |

### 1.2 Biểu thức liên hoàn (Chained Relational Expressions)
- Cho phép chuỗi liên kết nhiều quan hệ cùng hướng hoặc hỗn hợp hợp lệ, ví dụ:
  - `a < b < c` ⇔ `(a < b) AND (b < c)`
  - `a ≤ b < c` ⇔ `(a ≤ b) AND (b < c)`
  - `a = b = c` ⇔ `(a = b) AND (b = c)`
  - `a > b ≥ c` ⇔ `(a > b) AND (b ≥ c)`
- **Trường hợp bị cấm (`Syntax ERROR`)**:
  - Biểu thức **không chứa** bất kỳ toán tử quan hệ nào (hoặc 2 toán tử quan hệ đặt cạnh nhau như `1 < > 2`).
  - Lẫn hướng mâu thuẫn trên một chuỗi (vd `1 < 3 > 2` hoặc chuỗi có `≠` kết hợp với `<` / `>` trên một số phiên bản → theo quy định CASIO: chỉ cho phép chuỗi thuộc một trong các nhóm nhất quán `{=}`, `{<, ≤}`, `{>, ≥}`, hoặc duy nhất một toán tử `≠`).
  - Đặt toán tử quan hệ bên trong dấu ngoặc hoặc bên trong đối số hàm (vd `sin(1=1)` → `Syntax ERROR`).

### 1.3 Độ chính xác so sánh & quy tắc kỹ thuật
- Hai vế được đánh giá độc lập theo độ chính xác nội bộ **15 chữ số** (chú ý sai số chữ số cuối: ví dụ `sin(30°) = 0.5` → `TRUE`; tuy nhiên `(√2)² = 2` phải được xử lý chuẩn xác theo số học nội bộ để trả `TRUE`).
- Các hàm **không khả dụng** trong `Verify`: đa câu lệnh (`:`), `Pol`, `Rec`, `÷R`, `FACT`, `CALC`, `SOLVE`, `STO`, `M+`, `M−`, `PreAns`.
- `Verify` **không** ghi đè `Ans` bằng `TRUE`/`FALSE`.

---

## 2. Phương thức `C: Ratio` (Giải tỷ lệ thức)

### 2.1 Hai dạng tỷ lệ thức

| Phím | Mẫu hiển thị | Công thức nghiệm | Điều kiện lỗi |
| :--: | ------------ | ---------------- | ------------- |
| `1` | `A : B = X : D` | $X = \frac{A \times D}{B}$ | `B = 0 → Math ERROR` |
| `2` | `A : B = C : X` | $X = \frac{B \times C}{A}$ | `A = 0 → Math ERROR` |

### 2.2 Hành vi nhập liệu & xuất kết quả
- Các ô hệ số `A, B, C, D` chấp nhận cả biểu thức số học đơn giản (vd `1/2`, `√2`, `3+1`) chứ không chỉ số nguyên thuần túy.
- Kết quả `X` hỗ trợ định dạng `MathO` (phân số tối giản, dạng căn thức `√`, `π` nếu thỏa điều kiện) và nút **`S⇔D`** để chuyển sang thập phân.
- Kết quả `X` được lưu vào `Ans` (trong ngữ cảnh Ratio) hoặc hiển thị `X = ...`; nhấn `=` tiếp để quay về bảng sửa hệ số, nhấn `OPTN` → `1: Select Type` để đổi giữa dạng 1 và dạng 2.
- Trường hợp biên:
  - `0 : 5 = X : 3` → `X = 0` (hợp lệ).
  - `0 : 5 = 3 : X` → **`Math ERROR`** (vì chia cho `A = 0`).
  - `3 : 0 = X : 5` → **`Math ERROR`** (vì chia cho `B = 0`).
  - `3 : 0 = 6 : X` → `X = 0` (hợp lệ theo công thức `X = (0 × 6) / 3 = 0`!).
