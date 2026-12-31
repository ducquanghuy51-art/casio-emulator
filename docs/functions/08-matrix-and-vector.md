# 08. Chế độ `4: Matrix` (Ma trận) & `5: Vector` (Véc-tơ)

## 1. Phương thức `4: Matrix` (Ma trận)

- **Biến lưu trữ**: 4 ma trận người dùng `MatA`, `MatB`, `MatC`, `MatD` + 1 ma trận trả lời **`MatAns`**.
- **Kích thước**: `m × n` với `1 ≤ m ≤ 4` và `1 ≤ n ≤ 4`. Phần tử là số thực 15 chữ số nội bộ (không hỗ trợ phần tử số phức).
- **Ngăn xếp ma trận (Matrix Stack)**: **3 mức** riêng biệt kết hợp với ngăn xếp số 10 mức.
  - Phép tính giữa ma trận hoặc các phép một ngôi (`MatA²`, `MatA³`, `MatA⁻¹`, `Trn(MatA)`) mỗi bước chiếm 1 mức ngăn xếp ma trận; vượt 3 mức → **`Stack ERROR`**.

### 1.1 Menu `OPTN` trong `Matrix`

| Trang | Phím | Lệnh | Mô tả |
| :---: | :--: | ---- | ----- |
| 1 | `1` | `Define Matrix` | Chọn `MatA–D`, chọn số dòng (`1–4`), số cột (`1–4`), mở lưới nhập liệu (khởi tạo các ô `0`) |
| 1 | `2` | `Edit Matrix` | Chỉnh sửa phần tử ma trận đã định nghĩa |
| 1 | `3` | `MatA` | Chèn tham chiếu `MatA` |
| 1 | `4` | `MatB` | Chèn tham chiếu `MatB` |
| 1 | `5` *(cuộn)* | `MatC` | Chèn tham chiếu `MatC` *(tr.2: `1` hoặc liệt kê tiếp tùy phân trang 4 mục)* |
| 1 | `6` | `MatD` | Chèn tham chiếu `MatD` |
| 2 | `1` | `MatAns` | Chèn ma trận kết quả gần nhất |
| 2 | `2` | `Determinant` (`Det(`) | Định thức ma trận vuông `n × n` (`n ∈ {1,2,3,4}`). Trả về **số vô hướng** (không cập nhật `MatAns`, cập nhật `Ans`) |
| 2 | `3` | `Transposition` (`Trn(`) | Ma trận chuyển vị `Aᵀ` (`m×n → n×m`) |
| 2 | `4` | `Identity` (`Identity(`) | Tạo ma trận đơn vị `Iₙ` với `n ∈ {1, 2, 3, 4}` (`n` ngoài miền → `Argument ERROR` / `Math ERROR`) |

### 1.2 Quy tắc toán học & điều kiện lỗi cho từng phép toán

| Phép toán | Điều kiện kích thước | Kết quả / Lỗi |
| --------- | -------------------- | ------------- |
| `A + B`, `A − B` | `rows(A) = rows(B)` và `cols(A) = cols(B)` | Không khớp → **`Dimension ERROR`** |
| `A × B` | `cols(A) = rows(B)` | Ra ma trận `rows(A) × cols(B)`; không khớp → **`Dimension ERROR`** |
| `k × A`, `A × k` | `k` vô hướng | Nhân từng phần tử; hỗ trợ nhân ngầm `2MatA` |
| `A²`, `A³` | `A` vuông (`m = n`) | Không vuông → **`Dimension ERROR`**. *(Lưu ý: `A^4` dùng phím `x^■` → **`Syntax ERROR`** hoặc **`Math ERROR`**; chỉ hỗ trợ `x²`, `x³`, `x⁻¹`!)* |
| `A⁻¹` | `A` vuông và `det(A) ≠ 0` | Không vuông → **`Dimension ERROR`**; suy biến (`|det(A)| = 0` trong độ chính xác nội bộ) → **`Math ERROR`** |
| `Det(A)` | `A` vuông | Không vuông → **`Dimension ERROR`** |
| `Trn(A)` | Bất kỳ `m × n` | Ra `n × m` |
| `Abs(A)` | Bất kỳ `m × n` | Trị tuyệt đối từng phần tử `|Aᵢⱼ|` |
| Gán kết quả | `MatA × MatB → STO → MatC` *(nếu dùng `STO` không áp dụng trực tiếp vào Mat)* | Kết quả phép tính ma trận tự động lưu vào `MatAns`; có thể gọi `MatAns` ở phép tính tiếp theo |

### 1.3 Thuật toán khuyến nghị cho Emulator
- **`Det(A)`**: Khử Gauss với chọn trụ từng phần (partial pivoting) trên số thực thập phân 15 chữ số (hoặc khai triển chính xác cho 1×1, 2×2, 3×3, 4×4 để tránh sai số làm tròn tích lũy).
- **`A⁻¹`**: Khử Gauss-Jordan với partial pivoting; kiểm tra phần tử trụ `|pivot| ≤ 10⁻¹³ × ||A||∞` để phát hiện ma trận suy biến và báo `Math ERROR`.

---

## 2. Phương thức `5: Vector` (Véc-tơ)

- **Biến lưu trữ**: 4 véc-tơ người dùng `VctA`, `VctB`, `VctC`, `VctD` + 1 véc-tơ trả lời **`VctAns`**.
- **Số chiều**: **`2`** hoặc **`3`** (tọa độ số thực 15 chữ số).
- **Ngăn xếp véc-tơ (Vector Stack)**: **5 mức** riêng biệt kết hợp với ngăn xếp số 10 mức.

### 2.1 Menu `OPTN` trong `Vector`

| Trang | Phím | Lệnh | Mô tả |
| :---: | :--: | ---- | ----- |
| 1 | `1` | `Define Vector` | Chọn `VctA–D`, chọn chiều (`2` hoặc `3`), nhập tọa độ |
| 1 | `2` | `Edit Vector` | Sửa tọa độ véc-tơ đã định nghĩa |
| 1 | `3`–`6` | `VctA`..`VctD` | Chèn biến véc-tơ |
| 2 | `1` | `VctAns` | Chèn véc-tơ kết quả gần nhất |
| 2 | `2` | `Dot Product` (`•`) | Tích vô hướng (độ ưu tiên **Mức 9**, cao hơn `×`/`÷` Mức 10!) |
| 2 | `3` | `Angle` (`Angle(`) | Góc giữa hai véc-tơ: `Angle(VctA, VctB)` |
| 2 | `4` | `Unit Vector` (`UnitV(`) | Véc-tơ đơn vị cùng hướng: `UnitV(VctA)` |

### 2.2 Công thức & điều kiện lỗi cho từng phép toán

| Phép toán | Điều kiện | Công thức & Ghi chú |
| --------- | --------- | ------------------- |
| `u + v`, `u − v` | `dim(u) = dim(v)` | Cộng/trừ từng thành phần; khác chiều → **`Dimension ERROR`** |
| `k × u`, `u × k`, `k u` | `k` vô hướng | Nhân từng thành phần với `k` |
| `u • v` (Dot Product) | `dim(u) = dim(v)` | `∑ uᵢvᵢ` → trả về **số vô hướng**; khác chiều → **`Dimension ERROR`** |
| `u × v` (Cross Product) | `dim(u) = dim(v)` | **Quan trọng**: <br>• Nếu 3D: `(u₂v₃ − u₃v₂, u₃v₁ − u₁v₃, u₁v₂ − u₂v₁)` (véc-tơ 3D).<br>• Nếu **2D**: CASIO tự mở rộng thành `(u₁, u₂, 0) × (v₁, v₂, 0) = (0, 0, u₁v₂ − u₂v₁)` và **trả về véc-tơ 3D**!<br>• Khác chiều (`2D × 3D`) → **`Dimension ERROR`** |
| `Abs(u)` | Bất kỳ `u` | Độ dài Euclid `√(∑ uᵢ²)` → trả về **số vô hướng** |
| `Angle(u, v)` | `dim(u) = dim(v)`, `|u| > 0`, `|v| > 0` | `cos⁻¹(clamp((u • v)/(|u||v|), −1, 1))` theo `Deg`/`Rad`/`Gra` (`[0°, 180°]`). Véc-tơ `0` → **`Math ERROR`**; khác chiều → **`Dimension ERROR`** |
| `UnitV(u)` | `|u| > 0` | `u / |u|` (cùng chiều với `u`). Véc-tơ `0` → **`Math ERROR`** |
