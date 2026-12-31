# 08. Chế độ `4: Matrix` (Ma trận) & `5: Vector` (Véc-tơ)

## 1. Phương thức `4: Matrix` (Ma trận)

Chỉ báo trên màn hình: **`Mat`**.

### Lưu trữ ma trận
- Hỗ trợ tối đa **4 biến ma trận người dùng**: `MatA`, `MatB`, `MatC`, `MatD`.
- Kích thước tối đa: **`4 × 4`** (số dòng từ `1` đến `4`, số cột từ `1` đến `4`).
- Bộ nhớ trả lời ma trận: **`MatAns`** (tự động lưu ma trận kết quả gần nhất).

### Menu `OPTN` trong `Matrix`
| Mục | Tên | Chức năng |
| :-: | --- | --------- |
| `1` | `Define Matrix` | Tạo mới ma trận và chọn kích thước `m × n` |
| `2` | `Edit Matrix` | Chỉnh sửa phần tử của `MatA–MatD` |
| `3` | `MatA` | Chèn biến `MatA` |
| `4` | `MatB` | Chèn biến `MatB` |
| `5` | `MatC` | Chèn biến `MatC` |
| `6` | `MatD` | Chèn biến `MatD` |
| Trang 2: `1` | `MatAns` | Chèn ma trận kết quả gần nhất |
| Trang 2: `2` | `Determinant` (`Det(`) | Tính định thức (chỉ ma trận vuông) |
| Trang 2: `3` | `Transposition` (`Trn(`) | Tính ma trận chuyển vị |
| Trang 2: `4` | `Identity` (`Identity(`) | Tạo ma trận đơn vị bậc `n` (`1 ≤ n ≤ 4`) |

### Các phép toán hỗ trợ
- Cộng, trừ hai ma trận cùng kích thước.
- Nhân hai ma trận tương thích (`m×k` × `k×n`).
- Nhân ma trận với một số vô hướng (`k × MatA`).
- Bình phương (`MatA²`), lập phương (`MatA³`), nghịch đảo (`MatA⁻¹`, chỉ khi `Det ≠ 0`).
- Trị tuyệt đối từng phần tử (`Abs(MatA)`).
- Định thức (`Det`), chuyển vị (`Trn`), ma trận đơn vị (`Identity`).

### Lỗi liên quan
- `Dimension ERROR`: Ma trận chưa được định nghĩa hoặc kích thước không tương thích với phép toán.
- `Math ERROR`: Nghịch đảo ma trận suy biến (`Det = 0`).
- `Stack ERROR`: Quá nhiều ma trận trung gian trong ngăn xếp ma trận.

---

## 2. Phương thức `5: Vector` (Véc-tơ)

Chỉ báo trên màn hình: **`Vct`**.

### Lưu trữ véc-tơ
- Hỗ trợ tối đa **4 biến véc-tơ người dùng**: `VctA`, `VctB`, `VctC`, `VctD`.
- Số chiều hỗ trợ: **`2` chiều** hoặc **`3` chiều**.
- Bộ nhớ trả lời véc-tơ: **`VctAns`**.

### Menu `OPTN` trong `Vector`
| Mục | Tên | Chức năng |
| :-: | --- | --------- |
| `1` | `Define Vector` | Tạo mới véc-tơ và chọn chiều (`2` hoặc `3`) |
| `2` | `Edit Vector` | Chỉnh sửa tọa độ của `VctA–VctD` |
| `3` | `VctA` | Chèn biến `VctA` |
| `4` | `VctB` | Chèn biến `VctB` |
| `5` | `VctC` | Chèn biến `VctC` |
| `6` | `VctD` | Chèn biến `VctD` |
| Trang 2: `1` | `VctAns` | Chèn véc-tơ kết quả gần nhất |
| Trang 2: `2` | `Dot Product` (`•`) | Tích vô hướng hai véc-tơ cùng chiều |
| Trang 2: `3` | `Angle(` | Góc giữa hai véc-tơ (tuân theo `Deg`/`Rad`/`Gra`) |
| Trang 2: `4` | `Unit Vector(` | Véc-tơ đơn vị cùng hướng (`v / |v|`) |

### Các phép toán hỗ trợ
- Cộng, trừ hai véc-tơ cùng chiều.
- Nhân véc-tơ với số vô hướng (`k × VctA`).
- **Tích có hướng** (Cross product): dùng phím nhân `×` (`VctA × VctB`). Nếu là véc-tơ 2D, máy tự xem thành phần `z = 0`.
- **Tích vô hướng** (Dot product): `VctA • VctB`.
- **Độ dài véc-tơ** (Norm/Magnitude): `Abs(VctA)`.
- **Góc giữa hai véc-tơ**: `Angle(VctA, VctB)`.
- **Véc-tơ đơn vị**: `UnitV(VctA)`.
