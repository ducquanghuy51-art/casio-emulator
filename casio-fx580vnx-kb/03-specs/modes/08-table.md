# Chế độ 8: `Table` (Bảng giá trị)

> Trạng thái xác thực: `VERIFIED_OFFICIAL`.

## 1. Định danh & Truy cập
- **`mode_id`:** `MODE_8_TABLE`
- **Mã `MENU`:** `8` (Hàng 2, Cột 4)
- **Chuỗi phím chuẩn:** `[MENU] [8]` (`KEY_MENU`, `KEY_8`)
- **Tên giao diện:** EN: `Table` | VI: `Bảng giá trị` (`NEEDS_HARDWARE_CHECK` nhãn ngắn trên LCD: `Bảng giá trị` vs `Bảng số`)

## 2. Tiền điều kiện & Cài đặt ảnh hưởng (`SETUP`)
- **`Trang 3 → 1: Table`:**
  - `1: f(x)` — bật chế độ 1 hàm số (mở rộng giới hạn lên **45 dòng**).
  - `2: f(x), g(x)` ◆ — bật chế độ 2 hàm số (giới hạn **30 dòng** ngay cả khi bỏ trống `g(x)`).
- `2: Angle Unit` (`Deg`/`Rad`/`Gra`) ảnh hưởng trực tiếp nếu `f(x)`/`g(x)` chứa hàm lượng giác.
- `3: Number Format`, `Decimal Mark` ảnh hưởng hiển thị cột kết quả.

## 3. Phạm vi & Giới hạn cứng
- **Số dòng tối đa:**
  - `45` dòng khi `SETUP → Table` = `f(x)`.
  - `30` dòng khi `SETUP → Table` = `f(x), g(x)`.
- Công thức số dòng sinh ra: $N = \lfloor (\text{End} - \text{Start}) / \text{Step} \rfloor + 1$.
- **Chỉnh sửa trực tiếp trong bảng:** Có thể di chuyển con trỏ đến bất kỳ ô nào ở cột `x`, gõ giá trị mới rồi bấm `[=]` để cập nhật ngay `f(x)` (và `g(x)`) tại dòng đó.
- Nếu không cần hàm thứ hai khi đang ở `f(x), g(x)`, để trống `g(x)` và bấm `[=]` để bỏ qua.

## 4. Cây menu phụ `OPTN`
- Khi đang nhập biểu thức `f(x)` hoặc `g(x)`:
  - `1: Hyperbolic Func`
  - `2: Angle Unit` (`°`, `r`, `g`)
  - `3: Engineer Symbol`

## 5. Tương tác bộ nhớ & biến
- Biến độc lập là **`x`** (nhập nhanh bằng `[x]`); mọi biến khác (`A–F, y, z, M`) giữ vai trò tham số hằng.
- Việc tạo bảng **không** phá hủy giá trị cũ của biến `x`.
- **Xóa khi thoát:** Rời `MODE_8_TABLE` hoặc tắt nguồn sẽ xóa biểu thức `f(x)`, `g(x)` và bảng giá trị.

## 6. Các trường hợp biên & Mã lỗi đặc thù (Edge Cases)
- Sinh quá 45 dòng (`f(x)`) hoặc quá 30 dòng (`f(x), g(x)`) → **`Range ERROR`**.
- `Step = 0`, hoặc `Step` ngược dấu với chiều từ `Start` đến `End` (vd `Start = 1, End = 5, Step = -1`) → **`Range ERROR`** / **`Math ERROR`**.
- **Lỗi cục bộ trên từng ô (Per-Cell ERROR):** Nếu `f(x)` không xác định tại một điểm $x_i$ (vd `1/x` tại `x = 0`, `√x` tại `x = -1`), ô đó hiển thị **`ERROR`** và **không hủy** các dòng hợp lệ khác trong bảng!
- Các lệnh không dùng được trong `f(x)`/`g(x)`: đa câu lệnh `:`, `Pol`, `Rec`, `÷R`, `SOLVE`, `CALC`.

## 7. Ví dụ thao tác chuẩn hóa

### Ví dụ 1 — Bảng giá trị có điểm gián đoạn cục bộ (`f(x) = 1/x` trên `[-1, 1]`, bước `1`)
```text
Preconditions:
- Mode: MODE_8_TABLE (8: Table)
- Angle Unit: Deg
- Input/Output: MathI/MathO
- Extra SETUP: Table = f(x)
```
- **Chuỗi phím:** `[MENU]` `[8]` `[1]` `[■/□]` `[x]` `[=]` `[(-)]` `[1]` `[=]` `[1]` `[=]` `[1]` `[=]` `[=]`
  - Tokens: `KEY_MENU`, `KEY_8`, `KEY_1`, `KEY_FRAC`, `KEY_X`, `KEY_EQ`, `KEY_NEG`, `KEY_1`, `KEY_EQ`, `KEY_1`, `KEY_EQ`, `KEY_1`, `KEY_EQ`, `KEY_EQ`
- **Màn hình trung gian:** `f(x) = 1/x` → `Start=-1`, `End=1`, `Step=1`.
- **Kết quả:** Dòng 1: `x=-1, f(x)=-1`; Dòng 2: `x=0, f(x)=ERROR`; Dòng 3: `x=1, f(x)=1`.

### Ví dụ 2 — Bảng 2 hàm `f(x) = x²` và `g(x) = 2x + 1` trên `[0, 3]` bước `1`
```text
Preconditions:
- Mode: MODE_8_TABLE (8: Table)
- Angle Unit: Deg
- Input/Output: MathI/MathO
- Extra SETUP: Table = f(x), g(x)
```
- **Chuỗi phím:** `[MENU]` `[8]` `[x]` `[x²]` `[=]` `[2]` `[x]` `[+]` `[1]` `[=]` `[0]` `[=]` `[3]` `[=]` `[1]` `[=]` `[=]`
- **Màn hình trung gian:** `f(x)=x²` → `g(x)=2x+1` → `Table Range: 0, 3, 1`.
- **Kết quả:** `(0: 0, 1)`, `(1: 1, 3)`, `(2: 4, 5)`, `(3: 9, 7)`.
