# Chế độ C: `Ratio` (Tỉ lệ thức)

> Trạng thái xác thực: `VERIFIED_OFFICIAL`.

## 1. Định danh & Truy cập
- **`mode_id`:** `MODE_C_RATIO`
- **Mã `MENU`:** `C` (Hàng 3, Cột 4 — phím tắt `[x⁻¹]`)
- **Chuỗi phím chuẩn:** `[MENU] [x⁻¹] (C)` (`KEY_MENU`, `KEY_INV`)
- **Tên giao diện:** EN: `Ratio` | VI: `Tỉ lệ thức` (`NEEDS_HARDWARE_CHECK` nhãn ngắn trên LCD: `Tỉ lệ thức` vs `Tỷ lệ`)

## 2. Tiền điều kiện & Cài đặt ảnh hưởng (`SETUP`)
- `1: Input/Output`: `MathI/MathO` ◆ xuất `X` dưới dạng phân số tối giản / căn thức / `π` nếu thỏa điều kiện (nhấn `[S⇔D]` đổi sang thập phân).
- `Trang 2 → 1: Fraction Result` (`ab/c` hoặc `d/c` ◆) áp dụng cho nghiệm `X`.
- `3: Number Format`, `Decimal Mark` áp dụng khi hiển thị thập phân.

## 3. Phạm vi & Giới hạn cứng
- **2 dạng tỉ lệ thức:**
  - `1`: **`A : B = X : D`** → $X = \frac{A \times D}{B}$ (yêu cầu $B \ne 0$).
  - `2`: **`A : B = C : X`** → $X = \frac{B \times C}{A}$ (yêu cầu $A \ne 0$).
- Mỗi ô hệ số `A, B, C, D` chấp nhận giá trị số thực và biểu thức sơ cấp (vd `1/2`, `√2`, `3+1`) trong miền `±9.999999999×10⁹⁹`.

## 4. Cây menu phụ `OPTN`
- `1: Select Type` — đổi giữa dạng `1: A:B = X:D` và `2: A:B = C:X`.

## 5. Tương tác bộ nhớ & biến
- Có thể đọc biến nhớ khi nhập hệ số; nghiệm `X` cập nhật `Ans` và có thể lưu bằng `[STO]` (`NEEDS_HARDWARE_CHECK` xác nhận bấm `[STO]` trực tiếp từ màn hình `X = ...` trên máy thật).
- **Xóa khi thoát:** Rời `MODE_C_RATIO` hoặc đổi loại tỉ lệ thức sẽ đặt lại các hệ số `A, B, C, D` về `0`.

## 6. Các trường hợp biên & Mã lỗi đặc thù (Edge Cases)
- Dạng 1 (`A:B = X:D`) với **`B = 0`** → **`Math ERROR`**.
- Dạng 2 (`A:B = C:X`) với **`A = 0`** → **`Math ERROR`**.
- Dạng 2 (`A:B = C:X`) với `A = 3, B = 0, C = 6` → **Hợp lệ**, trả về `X = (0 × 6) / 3 = 0`!
- Dạng 1 (`A:B = X:D`) với `A = 0, B = 5, D = 3` → **Hợp lệ**, trả về `X = 0`.
- Kết quả `|X| ≥ 10¹⁰⁰` → **`Math ERROR`**.

## 7. Ví dụ thao tác chuẩn hóa

### Ví dụ 1 — Giải tỉ lệ thức dạng 1: `3 : 5 = X : 10`
```text
Preconditions:
- Mode: MODE_C_RATIO (C: Ratio)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- **Chuỗi phím:** `[MENU]` `[x⁻¹] (C)` `[1] (A:B=X:D)` `[3]` `[=]` `[5]` `[=]` `[1]` `[0]` `[=]` `[=]`
  - Tokens: `KEY_MENU`, `KEY_INV`, `KEY_1`, `KEY_3`, `KEY_EQ`, `KEY_5`, `KEY_EQ`, `KEY_1`, `KEY_0`, `KEY_EQ`, `KEY_EQ`
- **Màn hình trung gian:** `3 : 5 = X : 10`.
- **Kết quả:** `X = 6`.

### Ví dụ 2 — Giải tỉ lệ thức dạng 2 xuất phân số chính xác: `3 : 4 = 5 : X`
```text
Preconditions:
- Mode: MODE_C_RATIO (C: Ratio)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- **Chuỗi phím:** `[MENU]` `[x⁻¹] (C)` `[2] (A:B=C:X)` `[3]` `[=]` `[4]` `[=]` `[5]` `[=]` `[=]`
  - Tokens: `KEY_MENU`, `KEY_INV`, `KEY_2`, `KEY_3`, `KEY_EQ`, `KEY_4`, `KEY_EQ`, `KEY_5`, `KEY_EQ`, `KEY_EQ`
- **Màn hình trung gian:** `3 : 4 = 5 : X`.
- **Kết quả:** `X = 20/3` (bấm `[S⇔D]` → `6.666666667`).
