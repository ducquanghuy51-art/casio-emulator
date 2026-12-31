# Chế độ 1: `Calculate` (Tính toán thường)

> Trạng thái xác thực: `VERIFIED_OFFICIAL` (một số nhãn phụ phím ghi chú rõ theo `02-core-data/keymap.json`).

## 1. Định danh & Truy cập
- **`mode_id`:** `MODE_1_CALCULATE`
- **Mã `MENU`:** `1` (Hàng 1, Cột 1)
- **Chuỗi phím chuẩn:** `[MENU] [1]` (`KEY_MENU`, `KEY_1`)
- **Tên giao diện:** EN: `Calculate` | VI: `Tính toán thường` (`NEEDS_HARDWARE_CHECK` nhãn ngắn trên LCD)

## 2. Tiền điều kiện & Cài đặt ảnh hưởng (`SETUP`)
- `1: Input/Output`: `MathI/MathO` ◆, `MathI/DecimalO`, `LineI/LineO`, `LineI/DecimalO` (quyết định hiển thị 2D, `√`/`π`/phân số, và cho phép truyền `tol` cho `∫`/`d/dx` chỉ ở `LineI`).
- `2: Angle Unit`: `Degree` ◆ / `Radian` / `Gradian` (ảnh hưởng `sin/cos/tan`, hàm ngược, `Pol`/`Rec`, tích phân/vi phân lượng giác).
- `3: Number Format`: `Fix 0..9` / `Sci 0..9` / `Norm 1` ◆ / `Norm 2` (và điều khiển `Rnd`).
- `4: Engineer Symbol`: `On` / `Off` ◆.
- `Trang 2 → 1: Fraction Result`: `ab/c` / `d/c` ◆.
- `Trang 3 → 2: Recurring Dec`: `On` ◆ / `Off`; `3: Decimal Mark`: `Dot` ◆ / `Comma`; `4: Digit Separator`: `On` / `Off` ◆.

## 3. Phạm vi & Giới hạn cứng
- Miền giá trị thực: `±1×10⁻⁹⁹` đến `±9.999999999×10⁹⁹` hoặc `0`; tính nội bộ 15 chữ số, hiển thị `10+2`.
- Ngăn xếp: `10` mức số, `24` mức lệnh.
- `x!`: số nguyên `0 ≤ x ≤ 69`.
- `nPr`, `nCr`: số nguyên `0 ≤ r ≤ n < 10¹⁰`, kết quả `< 10¹⁰⁰`.
- `FACT`: số nguyên dương tối đa 10 chữ số (`2 ≤ n ≤ 9,999,999,999`).
- `GCD(a, b)`: số nguyên `|a|, |b| < 10¹⁰`; `LCM(a, b)`: số nguyên `0 ≤ a, b < 10¹⁰`.
- `RanInt#(a, b)`: số nguyên `a < b`, `|a|, |b| < 10¹⁰`, `b − a < 10¹⁰`.
- `∫`: dung sai mặc định `tol = 10⁻⁵`, tối thiểu `10⁻¹⁴`; `d/dx`: dung sai mặc định `tol = 10⁻¹⁰`, tối thiểu `10⁻¹⁴`.
- `Σ`, `∏`: cận dưới `a` và cận trên `b` là số nguyên, `a ≤ b`, `|a|, |b| < 10¹⁰`.
- Chức năng đặc biệt khác: phân số/hỗn số (`≤ 10` ký tự), số thập phân tuần hoàn, `%` (`A ± B% = A(1 ± B/100)`), lục thập phân `°′″`, `÷R` (chia có dư), `Pol`/`Rec`, 47 hằng số `CONST` (`[SHIFT] [7]`), 40 đổi đơn vị `CONV` (`[SHIFT] [8]`), `CALC`, `SOLVE`.
- **Bảng giá trị chính xác (`MathI/MathO`) cho góc đặc biệt (bội `15°` / `π/12`):**

  | Góc (`Deg`) | Góc (`Rad`) | `sin` | `cos` | `tan` |
  | :---: | :---: | :---: | :---: | :---: |
  | `0°` | `0` | `0` | `1` | `0` |
  | `15°` | `π/12` | `(√6 − √2)/4` | `(√6 + √2)/4` | `2 − √3` |
  | `30°` | `π/6` | `1/2` | `√3/2` | `√3/3` |
  | `45°` | `π/4` | `√2/2` | `√2/2` | `1` |
  | `60°` | `π/3` | `√3/2` | `1/2` | `√3` |
  | `75°` | `5π/12` | `(√6 + √2)/4` | `(√6 − √2)/4` | `2 + √3` |
  | `90°` | `π/2` | `1` | `0` | `Math ERROR` |

- **Quy tắc cơ số âm & số mũ hữu tỷ:**
  - `x^y` với `x < 0`: hợp lệ khi `y = n` (nguyên) hoặc `y = m / (2n + 1)` (phân số tối giản mẫu lẻ, vd `(-8)^(1/3) = -2`, `(-8)^(2/3) = 4`); mẫu chẵn → `Math ERROR`.
  - `x√y` với `y < 0`: hợp lệ khi `x = 2n + 1` hoặc `x = (2n + 1)/m` (`m ≠ 0`, vd `³√(-27) = -3`).
- **Tọa độ cực / Đề-các:**
  - `Pol(x, y)`: `r = √(x² + y²)`, `θ = atan2(y, x)` (`−180° < θ ≤ 180°`), `(0, 0) → Math ERROR`; gán `x ← r`, `y ← θ`; trả về `r` trong biểu thức lớn.
  - `Rec(r, θ)`: `x = r·cos(θ)`, `y = r·sin(θ)` (`r ≥ 0`; `r < 0 → Math ERROR`); gán `x ← x_res`, `y ← y_res`; trả về `x_res` trong biểu thức lớn.

## 4. Cây menu phụ `OPTN`
- Trang 1:
  - `1: Hyperbolic Func` → `1: sinh`, `2: cosh`, `3: tanh`, `4: sinh⁻¹`, `5: cosh⁻¹`, `6: tanh⁻¹`
  - `2: Angle Unit` → `1: °`, `2: r`, `3: g`
  - `3: Engineer Symbol` → `m, μ, n, p, f, k, M, G, T, P, E`

## 5. Tương tác bộ nhớ & biến
- Hỗ trợ đầy đủ: `Ans`, `PreAns` (chỉ có ở `MODE_1_CALCULATE`), 9 biến `A–F, x, y, z`, bộ nhớ độc lập `M`, và `RECALL` (`[SHIFT] [STO]`).
- `Pol(x, y)` / `Rec(r, θ)` tự động ghi đè `x` và `y`.
- `÷R` chỉ lưu **thương** vào `Ans`.
- `∫`, `d/dx`, `Σ`, `∏` giữ nguyên giá trị cũ của biến `x`.
- Khi thoát sang chế độ khác: **xóa lịch sử phép tính**, giữ nguyên biến nhớ, `M`, `Ans`.

## 6. Các trường hợp biên & Mã lỗi đặc thù (Edge Cases)
- **`-2² = -4`** (lũy thừa mức 3 cao hơn dấu âm mức 5), `(-2)² = 4`.
- **`6 ÷ 2(1+2) = 1`** (nhân ngầm mức 7 cao hơn chia mức 10), còn `6 ÷ 2 × (1+2) = 9`.
- **`0^0` → `Math ERROR`**; **`(-8)^(1/3) = -2`** (mẫu lẻ hợp lệ), `(-4)^(1/2)` → `Math ERROR`.
- **`Int(-3.7) = -3`** (cắt về 0) khác **`Intg(-3.7) = -4`** (hàm sàn).
- Không được lồng `∫`, `d/dx`, `Σ`, `∏` bên trong nhau hoặc dùng `Pol`/`Rec`/`÷R` trong biểu thức `f(x)` của chúng.
- `∫` / `d/dx` hàm gián đoạn hoặc dao động mạnh có thể báo **`Time Out`**; nhấn `[AC]` để ngắt phép tính đang chạy.
- `RanInt#(5, 2)` hoặc `sum(x, 5, 1)` → **`Argument ERROR`**.
- `Pol(3, 4) + 1 = 6` (dùng trong biểu thức lớn chỉ trả về giá trị đầu tiên `r`).

## 7. Ví dụ thao tác chuẩn hóa

### Ví dụ 1 — Tích phân xác định hàm lượng giác
```text
Preconditions:
- Mode: MODE_1_CALCULATE (1: Calculate)
- Angle Unit: Rad
- Input/Output: MathI/MathO
```
- **Chuỗi phím:** `[∫dx]` `[sin]` `[x]` `[)]` `[▶]` `[0]` `[▶]` `[SHIFT] [×10^x] (π)` `[=]`
  - Tokens: `KEY_INT`, `KEY_SIN`, `KEY_X`, `KEY_RPAREN`, `KEY_RIGHT`, `KEY_0`, `KEY_RIGHT`, `KEY_SHIFT`, `KEY_EXP`, `KEY_EQ`
- **Màn hình trung gian:** Khuôn mẫu `∫_0^π (sin(x)) dx`.
- **Kết quả:** `2`.

### Ví dụ 2 — Phân tích thừa số nguyên tố (`FACT`) & Chia có dư (`÷R`)
```text
Preconditions:
- Mode: MODE_1_CALCULATE (1: Calculate)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- **Chuỗi phím (FACT 1014):** `[1]` `[0]` `[1]` `[4]` `[=]` `[SHIFT] [°′″] (FACT)`
  - Tokens: `KEY_1`, `KEY_0`, `KEY_1`, `KEY_4`, `KEY_EQ`, `KEY_SHIFT`, `KEY_DMS`
- **Màn hình trung gian:** `1014` → bấm `[SHIFT] [°′″]`.
- **Kết quả:** `2×3×13²`.
- **Chuỗi phím (`17 ÷R 5`):** `[1]` `[7]` `[ALPHA] [■/□] (÷R)` `[5]` `[=]`
  - Tokens: `KEY_1`, `KEY_7`, `KEY_ALPHA`, `KEY_FRAC`, `KEY_5`, `KEY_EQ`
- **Kết quả:** `3, R=2` (`Ans = 3`).
