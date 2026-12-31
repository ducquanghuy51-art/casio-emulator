# 09. Chế độ `6: Statistics` (Thống kê) & `7: Distribution` (Phân phối)

## 1. Phương thức `6: Statistics` (Thống kê)

### 8 kiểu thống kê / hồi quy
| Phím | Kiểu | Mô hình / Phương trình |
| :--: | ---- | ---------------------- |
| `1` | `1-Variable` | Thống kê một biến (`x`) |
| `2` | `y = a + bx` | Hồi quy tuyến tính |
| `3` | `y = a + bx + cx²` | Hồi quy bậc hai |
| `4` | `y = a + b·ln(x)` | Hồi quy lôgarit |
| `Trang 2: 1` | `y = a·e^(bx)` | Hồi quy mũ cơ số `e` |
| `Trang 2: 2` | `y = a·b^x` | Hồi quy mũ `ab` |
| `Trang 2: 3` | `y = a·x^b` | Hồi quy lũy thừa |
| `Trang 2: 4` | `y = a + b/x` | Hồi quy nghịch đảo |

### Cột tần số (`Freq`)
- Bật/tắt tại `SHIFT` + `MENU` (`SETUP`) → Trang 2 → `3: Statistics` (`On`/`Off`).
- Khi bật `On`, bảng nhập liệu hiển thị thêm cột `Freq` (tần số xuất hiện của mỗi dòng dữ liệu).

### Giới hạn số dòng dữ liệu (tùy chế độ)
- Thống kê 1 biến (`Freq Off`): tối đa `160` dòng.
- Thống kê 1 biến (`Freq On`): tối đa `80` dòng.
- Thống kê 2 biến / Hồi quy (`Freq Off`): tối đa `80` dòng.
- Thống kê 2 biến / Hồi quy (`Freq On`): tối đa `53` dòng. *(Tùy theo định dạng bộ nhớ chung của ClassWiz.)*

### Menu `OPTN` trong `Statistics`
Sau khi nhập dữ liệu và nhấn `AC`:
- `1: Select Type` — Đổi kiểu thống kê/hồi quy (xóa dữ liệu hiện có).
- `2: 1-Variable Calc` (hoặc `2-Variable Calc`) — Hiển thị bảng tổng hợp chỉ số thống kê.
- `3: Regression Calc` — Hiển thị tham số hồi quy (`a`, `b`, `c`, hệ số tương quan `r`).
- `4: Data` — Quay lại bảng chỉnh sửa dữ liệu.
- *(Trong màn hình tính toán có thêm các nhóm: `Summation`, `Variable`, `Min/Max`, `Regression` để chèn từng đại lượng vào biểu thức.)*

### Các đại lượng đầu ra `1-Variable Calc`
Khác với đời cũ fx-570VN PLUS, **fx-580VN X hỗ trợ trực tiếp tứ phân vị**:
- `x̄`: Trung bình cộng mẫu
- `Σx`: Tổng các giá trị `x`
- `Σx²`: Tổng bình phương các giá trị `x`
- `σ²x`: Phương sai tổng thể
- `σx`: Độ lệch chuẩn tổng thể
- `s²x`: Phương sai mẫu
- `sx`: Độ lệch chuẩn mẫu
- `n`: Cỡ mẫu (tổng tần số)
- `min(x)`: Giá trị nhỏ nhất
- **`Q1`**: Tứ phân vị thứ nhất
- **`Med`**: Trung vị
- **`Q3`**: Tứ phân vị thứ ba
- `max(x)`: Giá trị lớn nhất

### Các đại lượng hồi quy
- Hệ số hồi quy: `a`, `b` (và `c` đối với bậc hai).
- Hệ số tương quan tuyến tính: `r` (trừ hồi quy bậc hai).
- Giá trị ước lượng: `x̂` (hoặc `x̂₁`, `x̂₂` cho bậc hai), `ŷ`.

---

## 2. Phương thức `7: Distribution` (Phân phối)

| Phím | Tên | Ý nghĩa | Tham số nhập |
| :--: | --- | ------- | ------------ |
| `1` | `Normal PD` | Mật độ xác suất chuẩn `f(x)` | `x`, `σ`, `μ` |
| `2` | `Normal CD` | Phân phối tích lũy chuẩn `P(Lower ≤ X ≤ Upper)` | `Lower`, `Upper`, `σ`, `μ` |
| `3` | `Inverse Normal` | Phân phối tích lũy chuẩn nghịch đảo | `Area`, `σ`, `μ` |
| `4` | `Binomial PD` | Xác suất nhị thức `P(X = x)` | `x` (List/Var), `N`, `p` |
| `Trang 2: 1` | `Binomial CD` | Tích lũy nhị thức `P(X ≤ x)` | `x` (List/Var), `N`, `p` |
| `Trang 2: 2` | `Poisson PD` | Xác suất Poisson `P(X = x)` | `x` (List/Var), `λ` |
| `Trang 2: 3` | `Poisson CD` | Tích lũy Poisson `P(X ≤ x)` | `x` (List/Var), `λ` |

- Đối với `Binomial` và `Poisson`, máy hỏi chọn kiểu nhập `x`:
  - `1: List`: Nhập danh sách nhiều giá trị `x` (hiển thị kết quả dạng bảng).
  - `2: Variable`: Nhập một giá trị `x` đơn lẻ.
