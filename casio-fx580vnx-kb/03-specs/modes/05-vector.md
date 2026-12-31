# Chế độ 5: `Vector` (Vectơ)

> Trạng thái xác thực: `VERIFIED_OFFICIAL` (phân trang `OPTN` đánh dấu `NEEDS_HARDWARE_CHECK` trong `optn-menus.json`).

## 1. Định danh & Truy cập
- **`mode_id`:** `MODE_5_VECTOR`
- **Mã `MENU`:** `5` (Hàng 2, Cột 1)
- **Chuỗi phím chuẩn:** `[MENU] [5]` (`KEY_MENU`, `KEY_5`)
- **Tên giao diện:** EN: `Vector` | VI: `Vectơ`
- **Chỉ báo trạng thái:** `Vct`.

## 2. Tiền điều kiện & Cài đặt ảnh hưởng (`SETUP`)
- `2: Angle Unit`: `Degree` ◆ / `Radian` / `Gradian` — ảnh hưởng trực tiếp tới đầu ra của hàm `Angle(VctA, VctB)`.
- `3: Number Format`, `Decimal Mark`, `Digit Separator` ảnh hưởng hiển thị tọa độ vectơ kết quả.

## 3. Phạm vi & Giới hạn cứng
- **4 biến vectơ người dùng:** `VctA`, `VctB`, `VctC`, `VctD` + 1 bộ nhớ trả lời **`VctAns`**.
- **Số chiều hỗ trợ:** `2` (2D) hoặc `3` (3D).
- **Ngăn xếp vectơ:** **5 mức** riêng biệt (kết hợp ngăn xếp số 10 mức).
- **Độ ưu tiên đặc thù:** Tích vô hướng **`•` (Mức 9)** cao hơn tích có hướng **`×` (Mức 10)**.

## 4. Cây menu phụ `OPTN`
- `Define Vector` (Chọn `VctA–VctD`, chọn chiều `2` hoặc `3`, nhập tọa độ)
- `Edit Vector` (Chỉnh sửa tọa độ vectơ đã định nghĩa)
- `VctA`, `VctB`, `VctC`, `VctD`, `VctAns`
- `Dot Product` (`•`): tích vô hướng $\vec{u} \cdot \vec{v} = \sum u_i v_i$ (trả về số vô hướng)
- `Angle` (`Angle(`): góc giữa hai vectơ $\arccos\frac{\vec{u}\cdot\vec{v}}{|\vec{u}||\vec{v}|} \in [0^\circ, 180^\circ]$
- `Unit Vector` (`UnitV(`): vectơ đơn vị $\vec{u}/|\vec{u}|$

## 5. Tương tác bộ nhớ & biến
- Kết quả dạng vectơ tự động lưu vào **`VctAns`**.
- Kết quả vô hướng (`VctA • VctB`, `Abs(VctA)`, `Angle(VctA, VctB)`) lưu vào **`Ans`**.
- **Xóa khi thoát:** Rời `MODE_5_VECTOR` hoặc tắt nguồn sẽ **xóa sạch `VctA–VctD` và `VctAns`**.

## 6. Các trường hợp biên & Mã lỗi đặc thù (Edge Cases)
- **Tích có hướng 2D tự mở rộng sang 3D:** Khi nhân `[×]` hai vectơ 2D $(u_1, u_2)$ và $(v_1, v_2)$, máy xem là $(u_1, u_2, 0) \times (v_1, v_2, 0)$ và **trả về vectơ 3D** $(0, 0, u_1 v_2 - u_2 v_1)$.
- Cộng, trừ, nhân vô hướng (`•`), nhân có hướng (`×`), tính góc (`Angle`) giữa vectơ **2D và 3D** → **`Dimension ERROR`**.
- Dùng vectơ chưa định nghĩa → **`Dimension ERROR`**.
- `UnitV` hoặc `Angle` có vectơ không `(0, 0)` / `(0, 0, 0)` → **`Math ERROR`**.
- Vượt quá 5 mức chồng vectơ → **`Stack ERROR`**.

## 7. Ví dụ thao tác chuẩn hóa

### Ví dụ 1 — Tích có hướng 2D mở rộng sang 3D: `(2, 3) × (4, 5)`
```text
Preconditions:
- Mode: MODE_5_VECTOR (5: Vector)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- **Chuỗi phím:**
  - Định nghĩa `VctA = (2, 3)`: `[MENU]` `[5]` `[1] (VctA)` `[2]` `[2]` `[=]` `[3]` `[=]`
  - Định nghĩa `VctB = (4, 5)`: `[OPTN]` `[1] (Define)` `[2] (VctB)` `[2]` `[4]` `[=]` `[5]` `[=]`
  - Tính `VctA × VctB`: `[AC]` `[OPTN]` `[3] (VctA)` `[×]` `[OPTN]` `[4] (VctB)` `[=]`
- **Màn hình trung gian:** `VctA×VctB`.
- **Kết quả:** Vectơ 3D `[0, 0, -2]` (lưu vào `VctAns`).

### Ví dụ 2 — Tính góc giữa hai vectơ vuông góc `(3, 4)` và `(4, −3)`
```text
Preconditions:
- Mode: MODE_5_VECTOR (5: Vector)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- **Chuỗi phím:** Sau khi nhập `VctA = (3, 4)` và `VctB = (4, -3)`: `[AC]` `[OPTN]` `[▼]` `[▼]` `[1] (Angle)` `[OPTN]` `[3] (VctA)` `[SHIFT] [)] (,)` `[OPTN]` `[4] (VctB)` `[)]` `[=]`
- **Màn hình trung gian:** `Angle(VctA,VctB)` với chỉ báo `D`.
- **Kết quả:** `90` (độ).
