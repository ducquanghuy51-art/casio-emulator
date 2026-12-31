# Chế độ 4: `Matrix` (Ma trận)

> Trạng thái xác thực: `VERIFIED_OFFICIAL` (phân trang menu `OPTN` 4 hay 6 mục đánh dấu `NEEDS_HARDWARE_CHECK` trong `optn-menus.json`).

## 1. Định danh & Truy cập
- **`mode_id`:** `MODE_4_MATRIX`
- **Mã `MENU`:** `4` (Hàng 1, Cột 4)
- **Chuỗi phím chuẩn:** `[MENU] [4]` (`KEY_MENU`, `KEY_4`)
- **Tên giao diện:** EN: `Matrix` | VI: `Ma trận`
- **Chỉ báo trạng thái:** `Mat`.

## 2. Tiền điều kiện & Cài đặt ảnh hưởng (`SETUP`)
- `3: Number Format` (`Fix` / `Sci` / `Norm`), `Decimal Mark`, `Digit Separator` ảnh hưởng hiển thị từng phần tử ma trận kết quả (ô đang đặt con trỏ hiện đầy đủ giá trị ở dòng dưới cùng).
- `1: Input/Output`: phần tử nhập vào bảng ma trận hỗ trợ biểu thức thực sơ cấp (vd `1/2`, `√2`), hiển thị dạng rút gọn khi chọn ô.

## 3. Phạm vi & Giới hạn cứng
- **4 biến ma trận người dùng:** `MatA`, `MatB`, `MatC`, `MatD` + 1 bộ nhớ trả lời **`MatAns`**.
- **Kích thước tối đa:** `4 × 4` (số dòng `1..4`, số cột `1..4`).
- **Ngăn xếp ma trận:** **3 mức** riêng biệt (kết hợp ngăn xếp số 10 mức). Các phép `MatA²`, `MatA³`, `MatA⁻¹`, `Trn(MatA)` mỗi phép chiếm 1 mức chồng ma trận.
- **Lũy thừa ma trận hỗ trợ:** Chỉ `²`, `³`, `⁻¹` trên ma trận vuông.
- **Phần tử:** Số thực 15 chữ số (không hỗ trợ phần tử số phức).

## 4. Cây menu phụ `OPTN`
- Sau khi tạo ma trận và bấm `[AC]` sang màn hình tính toán `Mat`:
  - `Define Matrix` (Tạo ma trận mới cho `MatA–MatD`, chọn dòng `1..4` và cột `1..4`)
  - `Edit Matrix` (Chỉnh sửa ma trận đã định nghĩa)
  - `MatA`, `MatB`, `MatC`, `MatD`, `MatAns`
  - `Determinant` (`Det(`) — tính định thức ma trận vuông (trả về số vô hướng)
  - `Transposition` (`Trn(`) — chuyển vị `m×n → n×m`
  - `Identity` (`Identity(`) — tạo ma trận đơn vị bậc `n ∈ {1, 2, 3, 4}`

## 5. Tương tác bộ nhớ & biến
- Kết quả dạng ma trận tự động lưu vào **`MatAns`**.
- Kết quả vô hướng (như `Det(MatA)`) lưu vào **`Ans`** (không ghi đè `MatAns`).
- Có thể dùng biến vô hướng `A–F, x, y, z, M` để nhân vô hướng với ma trận (`2MatA`, `A×MatB`).
- **Xóa khi thoát:** Rời `MODE_4_MATRIX` hoặc tắt nguồn sẽ **xóa sạch `MatA–MatD` và `MatAns`**.

## 6. Các trường hợp biên & Mã lỗi đặc thù (Edge Cases)
- Dùng ma trận chưa định nghĩa hoặc cộng/trừ/nhân/tính `Det`/lũy thừa/nghịch đảo sai kích thước → **`Dimension ERROR`**.
- Nghịch đảo ma trận suy biến (`Det(A) = 0`) → **`Math ERROR`**.
- Nhập `MatA^4` bằng phím `[x^■]` → **`Syntax ERROR`** / **`Math ERROR`** (chỉ hỗ trợ `[x²]`, `[SHIFT] [x²]` (`x³`), `[x⁻¹]`).
- `Identity(5)` hoặc `Identity(0)` → **`Argument ERROR`** / **`Math ERROR`**.
- Biểu thức ma trận lồng quá 3 mức trung gian → **`Stack ERROR`**.
- `Abs(MatA)` lấy trị tuyệt đối từng phần tử (hợp lệ trên mọi kích thước `m×n`).

## 7. Ví dụ thao tác chuẩn hóa

### Ví dụ 1 — Nhân hai ma trận 2×2 (`MatA × MatB`)
```text
Preconditions:
- Mode: MODE_4_MATRIX (4: Matrix)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- **Chuỗi phím:**
  - Tạo `MatA` (`[[1,2],[3,4]]`): `[MENU]` `[4]` `[1] (MatA)` `[2]` `[2]` `[1]` `[=]` `[2]` `[=]` `[3]` `[=]` `[4]` `[=]`
  - Tạo `MatB` (`[[5,6],[7,8]]`): `[OPTN]` `[1] (Define)` `[2] (MatB)` `[2]` `[2]` `[5]` `[=]` `[6]` `[=]` `[7]` `[=]` `[8]` `[=]`
  - Nhân `MatA × MatB`: `[AC]` `[OPTN]` `[3] (MatA)` `[×]` `[OPTN]` `[4] (MatB)` `[=]`
- **Màn hình trung gian:** Lưới nhập `MatA`, lưới nhập `MatB`, màn hình `MatA×MatB`.
- **Kết quả:** `MatAns = [[19, 22], [43, 50]]`.

### Ví dụ 2 — Tính nghịch đảo ma trận 2×2 (`MatA⁻¹`)
```text
Preconditions:
- Mode: MODE_4_MATRIX (4: Matrix)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- **Chuỗi phím:** Nhập `MatA = [[4, 7], [2, 6]]` → `[AC]` `[OPTN]` `[3] (MatA)` `[x⁻¹]` `[=]`
  - Tokens thực thi: `KEY_AC`, `KEY_OPTN`, `KEY_3`, `KEY_INV`, `KEY_EQ`
- **Màn hình trung gian:** `MatA⁻¹`.
- **Kết quả:** `[[0.6, -0.7], [-0.2, 0.4]]` (khi chọn từng ô hiển thị dạng phân số `3/5`, `-7/10`, `-1/5`, `2/5`).
