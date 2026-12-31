# Chế độ 2: `Complex` (Số phức)

> Trạng thái xác thực: `VERIFIED_OFFICIAL`.

## 1. Định danh & Truy cập
- **`mode_id`:** `MODE_2_COMPLEX`
- **Mã `MENU`:** `2` (Hàng 1, Cột 2)
- **Chuỗi phím chuẩn:** `[MENU] [2]` (`KEY_MENU`, `KEY_2`)
- **Tên giao diện:** EN: `Complex` | VI: `Số phức`
- **Chỉ báo trạng thái:** `i` (khi `SETUP → Complex: a+bi`) hoặc `∠` (khi `SETUP → Complex: r∠θ`).

## 2. Tiền điều kiện & Cài đặt ảnh hưởng (`SETUP`)
- `Trang 2 → 2: Complex`: `1: a+bi` ◆ (tọa độ chữ nhật) hoặc `2: r∠θ` (tọa độ cực).
- `1: Angle Unit`: `Degree` ◆ / `Radian` / `Gradian` (quyết định đơn vị góc `θ` cho `r∠θ` và `Arg`).
- `1: Input/Output`: `MathI/MathO` ◆ cho phép hiển thị phần thực/ảo hoặc mô-đun dạng phân số/căn thức (`√`).

## 3. Phạm vi & Giới hạn cứng
- Nhập đơn vị ảo `i`: phím **`[ENG]`** (`KEY_ENG`, nhãn tím `i`).
- Nhập ký hiệu góc cực `∠`: **`[SHIFT] [ENG]`** (`KEY_SHIFT`, `KEY_ENG`). Độ ưu tiên `∠` là **Mức 8**.
- Miền chính của `Arg(z)`: `(−180°, 180°]` (`Deg`), `(−π, π]` (`Rad`), `(−200g, 200g]` (`Gra`).
- **Ngăn xếp số:** Mỗi toán hạng (kể cả số thực) chiếm **2 mức** trên ngăn xếp số 10 mức → độ sâu hiệu dụng tối đa **5 mức**!
- **Lũy thừa số phức hỗ trợ:** Chỉ `z²`, `z³`, `z⁻¹`.

## 4. Cây menu phụ `OPTN`
- **Trang 1:**
  - `1: Argument` (`Arg(`) — góc pha `θ`
  - `2: Conjugate` (`Conjg(`) — liên hợp `a − bi`
  - `3: Real Part` (`ReP(`) — phần thực `a`
  - `4: Imaginary Part` (`ImP(`) — phần ảo `b`
- **Trang 2:**
  - `1: ▶r∠θ` — hậu tố (Mức 3) ép xuất dạng cực
  - `2: ▶a+bi` — hậu tố (Mức 3) ép xuất dạng đại số

## 5. Tương tác bộ nhớ & biến
- `Ans`, 9 biến `A–F, x, y, z`, và `M` đều lưu được số phức.
- Hỗ trợ **`CALC`** trên biến phức.
- **Không** hỗ trợ `PreAns`.
- Khi chuyển về `MODE_1_CALCULATE`: lịch sử bị xóa; biến chứa giá trị phức có phần ảo khác `0` sẽ không dùng trực tiếp trong phép toán thực thuần túy (`NEEDS_HARDWARE_CHECK` hành vi gọi biến phức từ `Calculate`).

## 6. Các trường hợp biên & Mã lỗi đặc thù (Edge Cases)
- `√(-4) = 2i` **hợp lệ** (căn bậc hai số thực âm), nhưng `√(i)` → **`Math ERROR`**.
- `(1+i)³ = -2+2i` **hợp lệ**, nhưng **`(1+i)^4` → `Math ERROR`** (không hỗ trợ mũ `> 3` cho số phức!).
- Hàm siêu việt trên số phức có phần ảo khác `0` (`sin(i)`, `ln(i)`, `e^i`) → **`Math ERROR`**.
- `Arg(0)` → **`Math ERROR`**.
- Biểu thức lồng 6 tầng ngoặc số (vd `1+(2+(3+(4+(5+6))))`) → **`Stack ERROR`** (do hiệu dụng 5 mức).
- Không hỗ trợ `∫`, `d/dx`, `Σ`, `∏`, `SOLVE`, `Pol`, `Rec`, `÷R`, `FACT`, `nPr`, `nCr`, `GCD`, `LCM`, `Ran#`.

## 7. Ví dụ thao tác chuẩn hóa

### Ví dụ 1 — Chia số phức & đổi sang dạng cực
```text
Preconditions:
- Mode: MODE_2_COMPLEX (2: Complex)
- Angle Unit: Deg
- Input/Output: MathI/MathO
- Extra SETUP: Complex = a+bi
```
- **Chuỗi phím:** `[(]` `[1]` `[+]` `[3]` `[ENG] (i)` `[)]` `[÷]` `[(]` `[2]` `[ENG] (i)` `[)]` `[=]`
  - Tokens: `KEY_LPAREN`, `KEY_1`, `KEY_PLUS`, `KEY_3`, `KEY_ENG`, `KEY_RPAREN`, `KEY_DIV`, `KEY_LPAREN`, `KEY_2`, `KEY_ENG`, `KEY_RPAREN`, `KEY_EQ`
- **Màn hình trung gian:** `(1+3i)÷(2i)` với chỉ báo `i` và `D`.
- **Kết quả:** `3/2 − (1/2)i`.

### Ví dụ 2 — Nhân hai số phức dạng cực (`∠` mức 8 trước `×` mức 10)
```text
Preconditions:
- Mode: MODE_2_COMPLEX (2: Complex)
- Angle Unit: Deg
- Input/Output: MathI/MathO
- Extra SETUP: Complex = a+bi
```
- **Chuỗi phím:** `[2]` `[SHIFT] [ENG] (∠)` `[3]` `[0]` `[×]` `[3]` `[SHIFT] [ENG] (∠)` `[6]` `[0]` `[=]`
  - Tokens: `KEY_2`, `KEY_SHIFT`, `KEY_ENG`, `KEY_3`, `KEY_0`, `KEY_MUL`, `KEY_3`, `KEY_SHIFT`, `KEY_ENG`, `KEY_6`, `KEY_0`, `KEY_EQ`
- **Màn hình trung gian:** `2∠30×3∠60`.
- **Kết quả:** `6i` (nếu thêm `[OPTN] [▼] [1] (▶r∠θ)` sẽ xuất `6∠90`).
