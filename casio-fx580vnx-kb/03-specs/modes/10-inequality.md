# Chế độ A: `Inequality` (Bất phương trình)

> Trạng thái xác thực: `VERIFIED_OFFICIAL`.

## 1. Định danh & Truy cập
- **`mode_id`:** `MODE_A_INEQUALITY`
- **Mã `MENU`:** `A` (Hàng 3, Cột 2 — phím tắt `[(-)]`)
- **Chuỗi phím chuẩn:** `[MENU] [(-)] (A)` (`KEY_MENU`, `KEY_NEG`)
- **Tên giao diện:** EN: `Inequality` | VI: `Bất phương trình`

## 2. Tiền điều kiện & Cài đặt ảnh hưởng (`SETUP`)
- `1: Input/Output`: `MathI/MathO` ◆ hỗ trợ hiển thị đầu mút tập nghiệm ở dạng phân số / căn thức chính xác (bấm `[S⇔D]` đổi thập phân).
- `Trang 3 → 3: Decimal Mark`:
  - `Dot` ◆: nhiều khoảng nghiệm tách bằng dấu phẩy `,` (vd `x < -1, 2 < x`).
  - `Comma`: nhiều khoảng nghiệm tách bằng dấu chấm phẩy `;`.

## 3. Phạm vi & Giới hạn cứng
- **Bậc đa thức hỗ trợ:** Bậc **`2`**, **`3`**, hoặc **`4`**.
- **4 dạng bất phương trình:**
  - `1`: $P(x) > 0$
  - `2`: $P(x) < 0$
  - `3`: $P(x) \ge 0$
  - `4`: $P(x) \le 0$
- **Các dạng tập nghiệm hiển thị:**
  - Khoảng/đoạn đơn hoặc hợp nhiều khoảng (vd `1 < x < 2`, `-2 ≤ x ≤ -1, 1 ≤ x ≤ 2`).
  - Điểm cô lập khi nghiệm bội chẵn với `≥`/`≤` (vd `x² ≤ 0` → **`x = 0`**).
  - Tập loại trừ điểm khi nghiệm bội chẵn với `>`/`<` (vd `x² > 0` → **`x ≠ 0`**).
  - Nghiệm đúng mọi số thực → **`All Real Numbers`** (`Mọi số thực`).
  - Vô nghiệm → **`No Solution`** (`Vô nghiệm`).

## 4. Cây menu phụ `OPTN`
- `1: Select Type` — chọn lại bậc `2~4` và dấu bất phương trình `1~4`.

## 5. Tương tác bộ nhớ & biến
- Không ghi đè biến `x` trong bộ nhớ người dùng.
- **Xóa khi thoát:** Rời `MODE_A_INEQUALITY` hoặc đổi loại bất phương trình sẽ xóa toàn bộ hệ số đã nhập.

## 6. Các trường hợp biên & Mã lỗi đặc thù (Edge Cases)
- Hệ số bậc cao nhất **`a = 0`** → **`Math ERROR`**.
- Đa thức vô nghiệm thực (vd `x² + 1 > 0` → `All Real Numbers`; `x² + 1 < 0` → `No Solution`).
- Nghiệm bội chẵn tiếp xúc trục hoành (vd `x² > 0` → `x ≠ 0`; `x² ≥ 0` → `All Real Numbers`; `x² ≤ 0` → `x = 0`; `x² < 0` → `No Solution`).
- Tập nghiệm dài tràn màn hình: dùng `[◀]` / `[▶]` để cuộn xem đầy đủ các khoảng nghiệm.

## 7. Ví dụ thao tác chuẩn hóa

### Ví dụ 1 — Bất phương trình bậc 2 có nghiệm bội chẵn: `x² > 0`
```text
Preconditions:
- Mode: MODE_A_INEQUALITY (A: Inequality)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- **Chuỗi phím:** `[MENU]` `[(-)] (A)` `[2] (Bậc 2)` `[1] (ax²+bx+c > 0)` `[1]` `[=]` `[0]` `[=]` `[0]` `[=]` `[=]`
  - Tokens: `KEY_MENU`, `KEY_NEG`, `KEY_2`, `KEY_1`, `KEY_1`, `KEY_EQ`, `KEY_0`, `KEY_EQ`, `KEY_0`, `KEY_EQ`, `KEY_EQ`
- **Màn hình trung gian:** `ax²+bx+c > 0` với `a=1, b=0, c=0`.
- **Kết quả:** `x ≠ 0`.

### Ví dụ 2 — Bất phương trình bậc 4: `x⁴ − 5x² + 4 ≤ 0`
```text
Preconditions:
- Mode: MODE_A_INEQUALITY (A: Inequality)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- **Chuỗi phím:** `[MENU]` `[(-)] (A)` `[4] (Bậc 4)` `[4] (≤ 0)` `[1]` `[=]` `[0]` `[=]` `[−]` `[5]` `[=]` `[0]` `[=]` `[4]` `[=]` `[=]`
- **Màn hình trung gian:** `ax⁴+bx³+cx²+dx+e ≤ 0` với `a=1, b=0, c=-5, d=0, e=4`.
- **Kết quả:** `-2 ≤ x ≤ -1, 1 ≤ x ≤ 2`.
