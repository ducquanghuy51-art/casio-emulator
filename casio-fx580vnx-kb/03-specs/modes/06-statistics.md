# Chế độ 6: `Statistics` (Thống kê)

> Trạng thái xác thực: `VERIFIED_OFFICIAL` (chi tiết menu `OPTN` hai ngữ cảnh Editor/Calc gắn cờ `NEEDS_HARDWARE_CHECK` trong `optn-menus.json`).

## 1. Định danh & Truy cập
- **`mode_id`:** `MODE_6_STATISTICS`
- **Mã `MENU`:** `6` (Hàng 2, Cột 2)
- **Chuỗi phím chuẩn:** `[MENU] [6]` (`KEY_MENU`, `KEY_6`)
- **Tên giao diện:** EN: `Statistics` | VI: `Thống kê`

## 2. Tiền điều kiện & Cài đặt ảnh hưởng (`SETUP`)
- **`Trang 2 → 3: Statistics`:**
  - `1: On`: Hiển thị cột tần số `Freq` (giá trị mặc định mỗi dòng là `1`).
  - `2: Off` ◆: Ẩn cột `Freq` (mọi dòng có tần số bằng `1`).
- `3: Number Format`, `Decimal Mark`, `Digit Separator` ảnh hưởng hiển thị bảng kết quả thống kê/hồi quy.

## 3. Phạm vi & Giới hạn cứng
- **8 kiểu thống kê / hồi quy:**
  - Trang 1: `1: 1-Variable`, `2: y = a + bx` (Tuyến tính), `3: y = a + bx + cx²` (Bậc hai), `4: y = a + b·ln(x)` (Lôgarit).
  - Trang 2: `1: y = a·e^(bx)` (Mũ `e`), `2: y = a·b^x` (Mũ `ab`), `3: y = a·x^b` (Lũy thừa), `4: y = a + b/x` (Nghịch đảo).
- **Số dòng tối đa:**
  - 1 biến (`Freq Off` / `Freq On`): **`160`** / **`80`** dòng.
  - 2 biến (`Freq Off` / `Freq On`): **`80`** / **`53`** dòng.
- **Thuật toán Tứ phân vị (`Q1`, `Med`, `Q3`) của fx-580VN X (Moore & McCabe):**
  1. Khai triển dãy sắp xếp không giảm `d[1..n]` (tần số nguyên dương; nếu `n = 1` thì `Q1 = Med = Q3 = d[1]`).
  2. `Med`: nếu `n = 2k + 1` → `d[k + 1]`; nếu `n = 2k` → `(d[k] + d[k + 1]) / 2`.
  3. Tách hai nửa **không gồm phần tử trung vị khi `n` lẻ**: nửa dưới `L = d[1..⌊n/2⌋]`, nửa trên `U = d[n − ⌊n/2⌋ + 1..n]`.
  4. `Q1 = median(L)`, `Q3 = median(U)`.
- **Công thức hồi quy 2 biến:**
  - Tuyến tính cơ sở `y = a + bx`: `Sxx = Σx² − (Σx)²/n`, `Syy = Σy² − (Σy)²/n`, `Sxy = Σxy − (Σx)(Σy)/n`; `b = Sxy/Sxx`, `a = ȳ − b·x̄`, `r = Sxy/√(Sxx·Syy)`.
  - 5 mô hình tuyến tính hóa qua biến đổi `(X, Y)` → giải tuyến tính `(A, B, r)` rồi ánh xạ ngược:
    - `y = a + b·ln(x)`: `X = ln(x), Y = y` → `a = A, b = B`
    - `y = a·e^(bx)`: `X = x, Y = ln(y)` → `a = e^A, b = B`
    - `y = a·b^x`: `X = x, Y = ln(y)` → `a = e^A, b = e^B`
    - `y = a·x^b`: `X = ln(x), Y = ln(y)` → `a = e^A, b = B`
    - `y = a + b/x`: `X = 1/x, Y = y` → `a = A, b = B`
  - Bậc hai `y = a + bx + cx²`: giải hệ chuẩn 3×3 theo `(n, Σx, Σx², Σx³, Σx⁴, Σy, Σxy, Σx²y)`; không xuất `r`; ước lượng ngược `x̂₁`, `x̂₂` là 2 nghiệm của `cx² + bx + (a − y₀) = 0`.
- **Độ ưu tiên ước lượng:** `x̂`, `ŷ`, `x̂₁`, `x̂₂` thuộc **Mức 6** (ví dụ `10ŷ` tính `ŷ` tại `x = 10`).

## 4. Cây menu phụ `OPTN`
Menu khác nhau giữa bảng dữ liệu và màn hình tính toán. Nhãn đầy đủ nằm trong `02-core-data/optn-menus.json`.

**Khi đứng ở bảng dữ liệu** (PDF tr. 122):
- `1: Select Type` — đổi kiểu thống kê/hồi quy (xóa dữ liệu bảng hiện tại).
- `2: Editor` — `1: Insert Row` (chèn dòng phía trên con trỏ), `2: Delete All`.
- `3: 1-Variable Calc` (hoặc `2-Variable Calc`).
- `4: Statistics Calc` (1 biến) hoặc `4: Regression Calc` (2 biến, `Statistics Calc` sang trang 2). `Statistics Calc` mở màn hình tính toán, giống `[AC]`.

**Khi đứng ở màn hình tính toán** (sau `[AC]`, dữ liệu vẫn giữ):
- Trang 1: `1: Select Type`, `2: 1-Variable Calc`, `3: Data`; với 2 biến: `2: 2-Variable Calc`, `3: Regression Calc`, `4: Data`.
- Trang 2: `1: Summation`, `2: Variable`, `3: Min/Max`, `4: Regression` (hoặc `4: Norm Dist`: `P(`, `Q(`, `R(`, `▸t` cho 1 biến).

**Kết quả:**
- `1-Variable Calc` — `x̄`, `Σx`, `Σx²`, `σ²x`, `σx`, `s²x`, `sx`, `n`, `min(x)`, `Q1`, `Med`, `Q3`, `max(x)`. `2-Variable Calc` có thêm các đại lượng của `y` và `Σxy`, `Σx²y`, `Σx³`, `Σx⁴`.
- `Regression Calc` — `a`, `b`, `c` (nếu bậc hai) và `r` (trừ bậc hai).
- `Data` — quay lại bảng soạn thảo dữ liệu.

## 5. Tương tác bộ nhớ & biến
- Các đại lượng thống kê có thể gọi vào biểu thức ở màn hình tính toán `Statistics` và gán vào biến `A–F, x, y, z, M` bằng `[STO]`.
- **Xóa khi thoát:** Rời `MODE_6_STATISTICS`, tắt nguồn hoặc đổi `Select Type` sẽ **xóa sạch bảng dữ liệu thống kê**.

## 6. Các trường hợp biên & Mã lỗi đặc thù (Edge Cases)
- Dữ liệu rỗng (`n = 0`) hoặc `Freq < 0` → **`Math ERROR`**.
- `n = 1`: `s²x` và `sx` chia cho `n − 1 = 0` → hiển thị lỗi / **`Math ERROR`** khi gọi riêng `sx`.
- Tần số `Freq` không nguyên: `Q1`, `Med`, `Q3` không xác định (báo lỗi hoặc bỏ qua — `NEEDS_HARDWARE_CHECK`).
- Hồi quy lôgarit (`x ≤ 0`), mũ (`y ≤ 0`), lũy thừa (`x ≤ 0` hoặc `y ≤ 0`), nghịch đảo (`x = 0`) → **`Math ERROR`**.
- Nhập quá số dòng tối đa cho phép → **`Insufficient MEM`**.

## 7. Ví dụ thao tác chuẩn hóa

### Ví dụ 1 — Thống kê 1 biến (cỡ mẫu lẻ `n = 9`) tính `Q1`, `Med`, `Q3`
```text
Preconditions:
- Mode: MODE_6_STATISTICS (6: Statistics)
- Angle Unit: Deg
- Input/Output: MathI/MathO
- Extra SETUP: Statistics (Freq) = Off
```
- **Chuỗi phím:** `[MENU]` `[6]` `[1] (1-Variable)` `[4]` `[=]` `[5]` `[=]` `[6]` `[=]` `[7]` `[=]` `[7]` `[=]` `[8]` `[=]` `[9]` `[=]` `[9]` `[=]` `[1]` `[0]` `[=]` `[OPTN]` `[3] (1-Variable Calc)`
- **Màn hình trung gian:** Bảng `x` 9 dòng → màn hình kết quả 1 biến (nhấn `[▼]` cuộn xem trang 2–3).
- **Kết quả:** `x̄ ≈ 7.222222222`, `n = 9`, `min(x) = 4`, **`Q1 = 5.5`**, **`Med = 7`**, **`Q3 = 9`**, `max(x) = 10`.

### Ví dụ 2 — Hồi quy tuyến tính `y = a + bx` và dự đoán `ŷ(10)`
```text
Preconditions:
- Mode: MODE_6_STATISTICS (6: Statistics)
- Angle Unit: Deg
- Input/Output: MathI/MathO
- Extra SETUP: Statistics (Freq) = Off
```
- **Chuỗi phím:** `[MENU]` `[6]` `[2] (y=a+bx)` → nhập cột `x = [1, 2, 3, 4]`, cột `y = [3, 5, 7, 9]` → `[OPTN]` `[4] (Regression Calc)`.
- **Màn hình trung gian:** Bảng `x | y` 4 dòng.
- **Kết quả:** `a = 1`, `b = 2`, `r = 1`. Nhấn `[AC]` rồi tính `10ŷ` → `21`.
