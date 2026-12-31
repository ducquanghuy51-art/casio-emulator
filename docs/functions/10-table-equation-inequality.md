# 10. Chế độ `8: Table`, `9: Equation/Func` & `A: Inequality`

## 1. Phương thức `8: Table` (Bảng giá trị hàm số)

Tạo bảng giá trị của hàm `f(x)` hoặc đồng thời cả hai hàm `f(x)` và `g(x)`.

### Cài đặt số hàm
- Vào `SHIFT` + `MENU` (`SETUP`) → Trang 2 → `4: Table`:
  - `1: f(x)` — 1 hàm số.
  - `2: f(x), g(x)` — 2 hàm số (mặc định).

### Giới hạn số dòng
| Chế độ | Số dòng tối đa |
| ------ | :------------: |
| Chỉ `f(x)` | **45 dòng** |
| Cả `f(x)` và `g(x)` | **30 dòng** |

### Quy trình
1. Nhập biểu thức `f(x)` (và `g(x)` nếu bật). Nếu không cần `g(x)` có thể nhấn `=` bỏ qua.
2. Nhập phạm vi bảng:
   - `Start`: Giá trị bắt đầu của `x`.
   - `End`: Giá trị kết thúc của `x`.
   - `Step`: Bước nhảy của `x`.
3. Nhấn `=` để tạo bảng. Vượt quá giới hạn số dòng sẽ báo **`Range ERROR`** hoặc **`Insufficient MEM Error`**.
4. Có thể sửa trực tiếp giá trị `x` trong cột `x` của bảng kết quả để tính nhanh điểm rời rạc.

---

## 2. Phương thức `9: Equation/Func` (Phương trình & Hệ phương trình)

Gồm hai nhóm chính:

### `1: Simul Equation` (Hệ phương trình tuyến tính)
Hỗ trợ chọn số ẩn **`2`**, **`3`**, hoặc **`4`**:
- 2 ẩn: `a₁x + b₁y = c₁`
- 3 ẩn: `a₁x + b₁y + c₁z = d₁`
- 4 ẩn: `a₁x + b₁y + c₁z + d₁t = e₁`

Kết quả có thể là:
- Nghiệm duy nhất (`x = ...`, `y = ...`, `z = ...`, `t = ...`).
- **`No Solution`** (Vô nghiệm).
- **`Infinite Sol`** (Vô số nghiệm).

### `2: Polynomial` (Phương trình đa thức)
Hỗ trợ chọn bậc **`2`**, **`3`**, hoặc **`4`**:
- Bậc 2: `ax² + bx + c = 0`
- Bậc 3: `ax³ + bx² + cx + d = 0`
- Bậc 4: `ax⁴ + bx³ + cx² + dx + e = 0`

Tính năng nổi bật trên fx-580VN X:
- Hiển thị cả **nghiệm thực** và **nghiệm phức** (`a+bi`, ví dụ khi `Δ < 0`).
- Đối với phương trình **bậc 2**: tự động tính thêm **cực tiểu/cực đại** (`Minimum` / `Maximum` gồm `x` và `y` của đỉnh parabol).
- Đối với phương trình **bậc 3**: tự động tính thêm **tọa độ điểm cực đại / cực tiểu địa phương** (`Local Max` / `Local Min`) nếu tồn tại.
- Dùng phím `▲` / `▼` để lần lượt xem các nghiệm và cực trị.

---

## 3. Phương thức `A: Inequality` (Bất phương trình)

Giải bất phương trình đa thức bậc **`2`**, **`3`**, hoặc **`4`**.

### 4 dạng bất phương trình
| Phím | Dạng |
| :--: | ---- |
| `1` | `P(x) > 0` |
| `2` | `P(x) < 0` |
| `3` | `P(x) ≥ 0` |
| `4` | `P(x) ≤ 0` |

### Kết quả hiển thị
- Các khoảng/đoạn nghiệm (ví dụ `x < -1, 2 < x`, hoặc `-1 ≤ x ≤ 3`, hoặc `x ≠ 2`).
- Các trường hợp nghiệm đặc biệt:
  - **`All Real Numbers`**: Nghiệm đúng với mọi số thực `ℝ`.
  - **`No Solution`**: Vô nghiệm.
