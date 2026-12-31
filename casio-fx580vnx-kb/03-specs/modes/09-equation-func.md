# Chế độ 9: `Equation/Func` (Phương trình / Hệ phương trình)

> Trạng thái xác thực: `VERIFIED_OFFICIAL`.

## 1. Định danh & Truy cập
- **`mode_id`:** `MODE_9_EQUATION_FUNC`
- **Mã `MENU`:** `9` (Hàng 3, Cột 1)
- **Chuỗi phím chuẩn:** `[MENU] [9]` (`KEY_MENU`, `KEY_9`)
- **Tên giao diện:** EN: `Equation/Func` | VI: `Phương trình/Hệ PT` (`NEEDS_HARDWARE_CHECK` nhãn ngắn trên LCD)

## 2. Tiền điều kiện & Cài đặt ảnh hưởng (`SETUP`)
- **`Trang 2 → 4: Equation/Func` (Nghiệm phức):**
  - `1: On` ◆: Xuất cả nghiệm thực và cặp nghiệm phức liên hợp cho phương trình đa thức.
  - `2: Off`: Chỉ xuất nghiệm thực (nếu không có nghiệm thực → báo vô nghiệm thực).
- **`Trang 2 → 2: Complex`:** Chọn định dạng hiển thị nghiệm phức (`a+bi` ◆ hoặc `r∠θ`).
- `1: Input/Output`: `MathI/MathO` ◆ xuất nghiệm dạng phân số/căn thức chính xác khi có thể (nhất là hệ PT và PT bậc 2).

## 3. Phạm vi & Giới hạn cứng
- **`1: Simul Equation` (Hệ phương trình bậc nhất):** Hỗ trợ **`2`**, **`3`**, hoặc **`4` ẩn** (`x, y`, `x, y, z`, `x, y, z, t`) theo dạng chuẩn $\sum a_{ij} x_j = b_i$.
  - Phân loại nghiệm: Nghiệm duy nhất, **`No Solution`** (Vô nghiệm), hoặc **`Infinite Sol`** (Vô số nghiệm).
- **`2: Polynomial` (Phương trình đa thức):** Hỗ trợ bậc **`2`**, **`3`**, hoặc **`4`**:
  - Bậc 2 ($ax^2 + bx + c = 0$): Xuất các nghiệm `x₁, x₂` (hoặc nghiệm kép `x`), sau đó bấm `[▼]` hiển thị **`Minimum`** (`a > 0`) hoặc **`Maximum`** (`a < 0`) gồm `x` và `y` của đỉnh parabol.
  - Bậc 3 ($ax^3 + bx^2 + cx + d = 0$): Xuất 1–3 nghiệm, sau đó nếu $b^2 - 3ac > 0$ hiển thị thêm tọa độ **`Local Max`** và **`Local Min`** (`Cực đại` / `Cực tiểu` `x, y`).
  - Bậc 4 ($ax^4 + bx^3 + cx^2 + dx + e = 0$): Xuất tối đa 4 nghiệm `x₁..x₄` (không hiển thị cực trị).

## 4. Cây menu phụ `OPTN`
- `1: Simul Equation` — chuyển sang / chọn lại số ẩn hệ phương trình (`2~4`).
- `2: Polynomial` — chuyển sang / chọn lại bậc đa thức (`2~4`).

## 5. Tương tác bộ nhớ & biến
- Có thể bấm `[STO]` ngay trên màn hình nghiệm hoặc tọa độ cực trị đang hiển thị để lưu giá trị đó vào biến `A–F, x, y, z, M` (`NEEDS_HARDWARE_CHECK` thao tác `STO` trực tiếp từ màn hình nghiệm trên máy thật).
- **Xóa khi thoát:** Rời `MODE_9_EQUATION_FUNC` hoặc đổi số ẩn/bậc đa thức sẽ xóa toàn bộ hệ số đã nhập.

## 6. Các trường hợp biên & Mã lỗi đặc thù (Edge Cases)
- Hệ số bậc cao nhất **`a = 0`** trong `Polynomial` → **`Math ERROR`**.
- Hệ số hằng tự do trong `Simul Equation` nằm ở **vế phải** (`ax + by = c`), KHÔNG nhập theo dạng `ax + by + c = 0`!
- Nghiệm kép (vd `x² − 2x + 1 = 0`): hiển thị duy nhất `x = 1` (không tách `x₁ = 1, x₂ = 1`).
- Bậc 3 không có cực trị ($b^2 - 3ac \le 0$, vd $x^3 + x = 0$): bỏ qua hoàn toàn màn hình cực trị.

## 7. Ví dụ thao tác chuẩn hóa

### Ví dụ 1 — Giải phương trình bậc 3 & tìm cực trị: `x³ − 3x + 1 = 0`
```text
Preconditions:
- Mode: MODE_9_EQUATION_FUNC (9: Equation/Func)
- Angle Unit: Deg
- Input/Output: MathI/MathO
- Extra SETUP: Equation/Func (Complex) = On, Complex = a+bi
```
- **Chuỗi phím:** `[MENU]` `[9]` `[2] (Polynomial)` `[3] (Bậc 3)` `[1]` `[=]` `[0]` `[=]` `[−]` `[3]` `[=]` `[1]` `[=]` `[=]`
  - Tokens: `KEY_MENU`, `KEY_9`, `KEY_2`, `KEY_3`, `KEY_1`, `KEY_EQ`, `KEY_0`, `KEY_EQ`, `KEY_MINUS`, `KEY_3`, `KEY_EQ`, `KEY_1`, `KEY_EQ`, `KEY_EQ`
- **Màn hình trung gian:** `ax³+bx²+cx+d=0` với `a=1, b=0, c=-3, d=1`.
- **Kết quả (cuộn `[▼]`):** `x₁ ≈ 1.532088886`, `x₂ ≈ -1.879385242`, `x₃ ≈ 0.3472963556`, Cực đại `x = -1`, `y = 3`, Cực tiểu `x = 1`, `y = -1`.

### Ví dụ 2 — Giải hệ phương trình 4 ẩn
```text
Preconditions:
- Mode: MODE_9_EQUATION_FUNC (9: Equation/Func)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- **Chuỗi phím:** `[MENU]` `[9]` `[1] (Simul)` `[4]` → nhập 4 dòng: `(1, 1, 1, 1, 10)`, `(2, -1, 1, 0, 3)`, `(1, 2, -1, 1, 6)`, `(0, 1, 2, -1, 4)` → `[=]`.
- **Màn hình trung gian:** Ma trận hệ số `4 × 5`.
- **Kết quả:** `x = 1`, `y = 2`, `z = 3`, `t = 4`.
