# Chế độ B: `Verify` (Kiểm chứng Đúng/Sai)

> Trạng thái xác thực: `VERIFIED_OFFICIAL` (chế độ đặc thù có trên fx-580VN X; thứ tự đánh số trong `OPTN` gắn cờ `NEEDS_HARDWARE_CHECK` trong `optn-menus.json`).

## 1. Định danh & Truy cập
- **`mode_id`:** `MODE_B_VERIFY`
- **Mã `MENU`:** `B` (Hàng 3, Cột 3 — phím tắt `[°′″]`)
- **Chuỗi phím chuẩn:** `[MENU] [°′″] (B)` (`KEY_MENU`, `KEY_DMS`)
- **Tên giao diện:** EN: `Verify` | VI: `Kiểm chứng Đúng/Sai` (`NEEDS_HARDWARE_CHECK` nhãn ngắn trên LCD: `Đúng/Sai` vs `Kiểm tra`)
- **Chỉ báo trạng thái:** `VERIFY`.

## 2. Tiền điều kiện & Cài đặt ảnh hưởng (`SETUP`)
- `2: Angle Unit` (`Deg`/`Rad`/`Gra`): ảnh hưởng trực tiếp các biểu thức lượng giác hai vế (vd `sin(30) = 0.5` chỉ `TRUE` ở `Deg`).
- `1: Input/Output`: hỗ trợ nhập 2D (`MathI`) hoặc 1D (`LineI`).

## 3. Phạm vi & Giới hạn cứng
- **6 toán tử quan hệ:** `=`, `≠`, `>`, `<`, `≥`, `≤`.
- **Chuỗi bất đẳng thức liên hoàn (Chained Relations):** Cho phép nối nhiều quan hệ đồng hướng cùng nhóm:
  - Nhóm bằng: `A = B = C`
  - Nhóm tăng: `A < B < C`, `A ≤ B < C`, `A < B ≤ C`, `A ≤ B ≤ C`
  - Nhóm giảm: `A > B > C`, `A ≥ B > C`, `A > B ≥ C`, `A ≥ B ≥ C`
- Kết quả xuất ra là **`TRUE`** (`Đúng`) hoặc **`FALSE`** (`Sai`).

## 4. Cây menu phụ `OPTN`
- Trang 1, hai cột: `1: =`, `2: ≠`, `3: >`, `4: <`, `5: ≥`, `6: ≤`.
- Trang 2: `1: Hyperbolic Func`, `2: Angle Unit`, `3: Engineer Symbol`.

*(Nguồn: ảnh LCD `72-verify-optn-p1.png`. Trạng thái trong `02-core-data/optn-menus.json` vẫn là `NEEDS_HARDWARE_CHECK` cho tới khi chủ dự án xác nhận.)*

## 5. Tương tác bộ nhớ & biến
- Có thể **đọc** các biến đã lưu (`A–F, x, y, z, M`, `Ans`) trong hai vế biểu thức.
- **Không** cho phép gán biến (`[STO]`, `[M+]`, `[M−]`) và **không** ghi đè `Ans` bằng `TRUE`/`FALSE`.
- **Xóa khi thoát:** Rời `MODE_B_VERIFY` xóa biểu thức kiểm chứng hiện tại.

## 6. Các trường hợp biên & Mã lỗi đặc thù (Edge Cases)
- Biểu thức **không chứa** toán tử quan hệ nào (vd `2 + 3`) → **`Syntax ERROR`**.
- Chuỗi quan hệ **ngược chiều nhau** (vd `1 < 3 > 2`) hoặc ghép `≠` với `<`/`>` → **`Syntax ERROR`**.
- Đặt toán tử quan hệ bên trong ngoặc hoặc đối số hàm (vd `sin(1=1)`) → **`Syntax ERROR`**.
- Cấm dùng trong `Verify`: đa câu lệnh `:`, `Pol`, `Rec`, `÷R`, `FACT`, `CALC`, `SOLVE`, `PreAns`.
- Sai số làm tròn nội bộ 15 chữ số có thể làm một số đẳng thức siêu việt rất sát nhau lệch chữ số thứ 15 trả về `FALSE`.

## 7. Ví dụ thao tác chuẩn hóa

### Ví dụ 1 — Kiểm tra đẳng thức lượng giác `sin(30°) = 0.5`
```text
Preconditions:
- Mode: MODE_B_VERIFY (B: Verify)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- **Chuỗi phím:** `[MENU]` `[°′″] (B)` `[sin]` `[3]` `[0]` `[)]` `[OPTN]` `[1] (=)` `[0]` `[.]` `[5]` `[=]`
  - Tokens: `KEY_MENU`, `KEY_DMS`, `KEY_SIN`, `KEY_3`, `KEY_0`, `KEY_RPAREN`, `KEY_OPTN`, `KEY_1`, `KEY_0`, `KEY_DOT`, `KEY_5`, `KEY_EQ`
- **Màn hình trung gian:** `sin(30)=0.5` kèm chỉ báo `VERIFY` và `D`.
- **Kết quả:** `TRUE`.

### Ví dụ 2 — Bất đẳng thức liên hoàn `1 < √2 < 2`
```text
Preconditions:
- Mode: MODE_B_VERIFY (B: Verify)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- **Chuỗi phím:** `[MENU]` `[°′″] (B)` `[1]` `[OPTN]` `[4] (<)` `[√■]` `[2]` `[▶]` `[OPTN]` `[4] (<)` `[2]` `[=]`
  - Tokens: `KEY_MENU`, `KEY_DMS`, `KEY_1`, `KEY_OPTN`, `KEY_4`, `KEY_SQRT`, `KEY_2`, `KEY_RIGHT`, `KEY_OPTN`, `KEY_4`, `KEY_2`, `KEY_EQ`
- **Màn hình trung gian:** `1<√2<2`.
- **Kết quả:** `TRUE`.
