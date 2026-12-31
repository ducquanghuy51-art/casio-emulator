# Hành vi Toàn cục: Cơ chế `CALC` và Thuật toán `SOLVE`

> Trạng thái xác thực: `VERIFIED_OFFICIAL`.

## 1. Cơ chế `CALC` (`KEY_CALC`)

- **Chế độ hỗ trợ:** `MODE_1_CALCULATE` và `MODE_2_COMPLEX`.
- **Biểu thức hợp lệ:**
  1. Biểu thức thông thường có biến: `2x² + 3y − 1`.
  2. Biểu thức gán dùng dấu `=` đỏ (`[ALPHA] [CALC]`): `y = x² + 2A`.
  3. Đa câu lệnh nối bằng `:` (`[ALPHA] [∫dx]`): `A = x + 1 : B = A²`.
- **Quy trình thực thi:**
  1. Quét các biến xuất hiện trong biểu thức theo thứ tự từ trái sang phải (nếu là câu lệnh gán `V = expr`, không hỏi giá trị cho `V` trừ khi `V` cũng xuất hiện trong `expr`).
  2. Lần lượt hiển thị màn hình hỏi `<Biến>?` kèm giá trị hiện tại đang lưu; nhấn `[=]` để giữ nguyên hoặc nhập giá trị mới rồi `[=]`.
  3. Cập nhật giá trị các biến vào bộ nhớ, tính kết quả và cập nhật `Ans`.
  4. Nhấn `[=]` ngay sau kết quả để lặp lại chu trình `CALC` với bộ giá trị mới.

## 2. Cơ chế & Thuật toán `SOLVE` (`[SHIFT] [CALC]`)

- **Chế độ hỗ trợ:** Chỉ `MODE_1_CALCULATE`.
- **Cú pháp phương trình:**
  - `LHS = RHS` (nhập dấu `=` bằng `[ALPHA] [CALC]`).
  - Nếu bỏ qua dấu `=`, máy tự hiểu là `Biểu thức = 0`.
- **Các toán tử bị cấm trong `SOLVE`:** `∫`, `d/dx`, `Σ`, `∏`, `Pol`, `Rec`, `÷R`, đa câu lệnh `:`.
- **Thuật toán số (Newton-Raphson):**
  - Đặt $F(x) = \text{LHS}(x) - \text{RHS}(x)$.
  - Xuất phát từ giá trị khởi tạo $x_0$ (seed), máy lặp theo xấp xỉ tiếp tuyến $x_{k+1} = x_k - \frac{F(x_k)}{F'(x_k)}$ (dùng đạo hàm số sai phân trung tâm) kết hợp giảm bước khi cần.
  - Khi đạt điều kiện hội tụ, màn hình xuất 2 dòng:
    - Dòng 1: `<Biến> = <Nghiệm tìm được>` (lưu trực tiếp vào biến tương ứng).
    - Dòng 2: **`L − R = <Sai số dư>`** (càng gần `0` độ tin cậy càng cao).
- **Điều kiện lỗi đặc thù:**
  - **`Variable ERROR`**: Biểu thức không chứa biến nào.
  - **`Cannot Solve`**: Không hội tụ sau giới hạn vòng lặp (phương trình vô nghiệm thực như `x² + 1 = 0`, gặp cực trị khiến $F'(x) = 0$, hoặc seed nằm ngoài miền xác định).
- **Lưu ý nhiều nghiệm:** `SOLVE` chỉ trả về **một** nghiệm gần giá trị khởi tạo $x_0$. Để tìm nghiệm khác, chia biểu thức cho `(x − r₁)` hoặc đổi seed $x_0$.

## 3. Ví dụ chuẩn hóa

### Ví dụ 1 — `CALC` biểu thức gán
```text
Preconditions:
- Mode: MODE_1_CALCULATE (1: Calculate)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- Chuỗi phím: `[ALPHA] [)] (y)` `[ALPHA] [CALC] (=)` `[x]` `[x²]` `[+]` `[2]` `[ALPHA] [(-)] (A)` `[CALC]` `[3]` `[=]` `[5]` `[=]` `[=]`
- Màn hình trung gian: `x?` (nhập `3`) → `A?` (nhập `5`).
- Kết quả: `19` (đồng thời lưu `x = 3`, `A = 5`, `y = 19`, `Ans = 19`).

### Ví dụ 2 — `SOLVE` phương trình siêu việt
```text
Preconditions:
- Mode: MODE_1_CALCULATE (1: Calculate)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- Chuỗi phím: `[SHIFT] [ln] (e^■)` `[x]` `[▶]` `[ALPHA] [CALC] (=)` `[2]` `[SHIFT] [CALC] (SOLVE)` `[1]` `[=]` `[=]`
- Màn hình trung gian: `x` (nhập seed `1`) → nhấn `[=]` bắt đầu giải.
- Kết quả: `x = 0.6931471806`, `L - R = 0`.
