# Chế độ 3: `Base-N` (Hệ đếm cơ số n)

> Trạng thái xác thực: `VERIFIED_OFFICIAL` (phân trang `OPTN` đánh dấu `NEEDS_HARDWARE_CHECK` trong `optn-menus.json`).

## 1. Định danh & Truy cập
- **`mode_id`:** `MODE_3_BASE_N`
- **Mã `MENU`:** `3` (Hàng 1, Cột 3)
- **Chuỗi phím chuẩn:** `[MENU] [3]` (`KEY_MENU`, `KEY_3`)
- **Tên giao diện:** EN: `Base-N` | VI: `Hệ đếm cơ số n` (`NEEDS_HARDWARE_CHECK` nhãn ngắn trên LCD)
- **Chỉ báo hệ đếm:** `Dec`, `Hex`, `Bin`, `Oct`.

## 2. Tiền điều kiện & Cài đặt ảnh hưởng (`SETUP`)
- Hệ cơ số mặc định khi vào `MODE_3_BASE_N` là **`DEC`** (thập phân).
- Đổi cơ số trực tiếp bằng 4 phím nhãn xanh dương:
  - `[x²]` (`KEY_SQR`): `DEC`
  - `[x^■]` (`KEY_POW`): `HEX`
  - `[log_■□]` (`KEY_LOG_BASE`): `BIN`
  - `[ln]` (`KEY_LN`): `OCT`
- Các mục `SETUP` như `Input/Output`, `Angle Unit`, `Number Format`, `Fraction Result` không áp dụng trong chế độ số nguyên `Base-N`.

## 3. Phạm vi & Giới hạn cứng
- Số nguyên **32-bit có dấu biểu diễn bù 2 (`int32`)**:
  - `DEC`: `-2,147,483,648` đến `2,147,483,647`
  - `HEX`: `80000000` (âm) .. `FFFFFFFF` (`-1`), `0` .. `7FFFFFFF` (dương). Nhập chữ số `A–F` trực tiếp bằng 6 phím `[(-)]`, `[°′″]`, `[x⁻¹]`, `[sin]`, `[cos]`, `[tan]` (không cần bấm `[ALPHA]`).
  - `BIN`: `10000000000000000000000000000000` .. `11111111111111111111111111111111` (`-1`), `0` .. `01111111111111111111111111111111`.
  - `OCT`: `20000000000` .. `37777777777` (`-1`), `0` .. `17777777777`.
- Phép chia là chia nguyên **cắt về 0** (`-7 ÷ 2 = -3`).

## 4. Cây menu phụ `OPTN`
- Trang 1: `1: Neg(` (bù 2, mức 2), `2: Not(` (bù 1 từng bit, mức 2), `3: and` (mức 12), `4: or`, `5: xor`, `6: xnor` (mức 13).
- Trang 2: `1: d` (tiền tố DEC), `2: h` (HEX), `3: b` (BIN), `4: o` (OCT), đều mức 5.

*(Nguồn: ảnh LCD `68-basen-optn-p1.png`, `69-basen-optn-p2.png`. Trạng thái trong `02-core-data/optn-menus.json` vẫn là `NEEDS_HARDWARE_CHECK` cho tới khi chủ dự án xác nhận.)*

## 5. Tương tác bộ nhớ & biến
- `Ans` lưu giá trị nguyên 32-bit trong ngữ cảnh `Base-N`.
- Hỗ trợ lưu và gọi biến `A–F, x, y, z, M` (giá trị số nguyên 32-bit).
- **Không** hỗ trợ `PreAns`.
- Đổi cơ số ngay sau khi có kết quả sẽ quy đổi trực tiếp giá trị đang hiển thị sang cơ số mới.

## 6. Các trường hợp biên & Mã lỗi đặc thù (Edge Cases)
- **Tràn 32-bit có dấu** (vd `2147483647 + 1` ở `DEC`) → **`Math ERROR`** (không tự quay vòng sang âm).
- Nhập chữ số ngoài hệ đếm hiện hành (vd số `8` trong `OCT`, chữ `A` trong `DEC`) → **`Syntax ERROR`**.
- Nhập dấu thập phân `.`, phân số, hàm khoa học hoặc phím `[(-)]` ở `HEX`/`BIN`/`OCT` → không cho phép / **`Syntax ERROR`** (muốn lấy số đối ở `HEX`/`BIN`/`OCT` phải dùng `Neg(`).
- Thứ tự ưu tiên logic: **`and` (Mức 12) cao hơn `or`/`xor`/`xnor` (Mức 13)**.
- Chia cho `0` → **`Math ERROR`**.

## 7. Ví dụ thao tác chuẩn hóa

### Ví dụ 1 — Chuyển `-1` (DEC) sang HEX bù 2 32-bit
```text
Preconditions:
- Mode: MODE_3_BASE_N (3: Base-N, hệ DEC)
- Angle Unit: Deg
- Input/Output: LineI/LineO (không áp dụng trong Base-N)
```
- **Chuỗi phím:** `[MENU]` `[3]` `[(-)]` `[1]` `[=]` `[x^■] (HEX)`
  - Tokens: `KEY_MENU`, `KEY_3`, `KEY_NEG`, `KEY_1`, `KEY_EQ`, `KEY_POW`
- **Màn hình trung gian:** `Dec: -1`.
- **Kết quả:** `Hex: FFFFFFFF`.

### Ví dụ 2 — Phép toán logic bit `1010 or 1100 and 0101` (BIN)
```text
Preconditions:
- Mode: MODE_3_BASE_N (3: Base-N, hệ BIN)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- **Chuỗi phím:** `[MENU]` `[3]` `[log_■□] (BIN)` `[1]` `[0]` `[1]` `[0]` `[OPTN]` `[4] (or)` `[1]` `[1]` `[0]` `[0]` `[OPTN]` `[3] (and)` `[0]` `[1]` `[0]` `[1]` `[=]`
  - Tokens: `KEY_MENU`, `KEY_3`, `KEY_LOG_BASE`, `KEY_1`, `KEY_0`, `KEY_1`, `KEY_0`, `KEY_OPTN`, `KEY_4`, `KEY_1`, `KEY_1`, `KEY_0`, `KEY_0`, `KEY_OPTN`, `KEY_3`, `KEY_0`, `KEY_1`, `KEY_0`, `KEY_1`, `KEY_EQ`
- **Màn hình trung gian:** `and` tính trước: `1100 and 0101 = 0100`, rồi `1010 or 0100`.
- **Kết quả:** `1110` (bằng `14` ở hệ `DEC`).
