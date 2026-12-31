# 05. Hàm Khoa học, Giải tích Số, `CALC` & `SOLVE`

## 1. Hằng số toán học tích hợp

| Ký hiệu | Phím | Giá trị nội bộ 15 chữ số | Giá trị hiển thị thập phân (10 chữ số) |
| :-----: | ---- | ------------------------ | -------------------------------------- |
| `π` | `SHIFT` + `×10^x` | `3.14159265358980` | `3.141592654` |
| `e` | `ALPHA` + `×10^x` | `2.71828182845904` | `2.718281828` |

## 2. Hàm lượng giác & Bảng góc đặc biệt (`MathO`)

### Đơn vị góc & ghi đè đơn vị góc
- Mọi hàm `sin`, `cos`, `tan`, `sin⁻¹`, `cos⁻¹`, `tan⁻¹` tuân theo `SETUP → Angle Unit` (`D`, `R`, `G`).
- Ghi đè đơn vị cho một toán hạng: `OPTN → Angle Unit` → `1: °`, `2: r`, `3: g` (độ ưu tiên **Mức 3**).
  - Ví dụ khi đang ở `Degree`: `sin(π/2 r) = 1`, `π/2 r = 90`.

### Bảng giá trị chính xác (`MathI/MathO`) cho góc đặc biệt
Trình giả lập cần hỗ trợ xuất dạng căn thức chính xác cho mọi góc là bội số của **`15°`** (`π/12 rad`, `50/3 grad` hoặc bội `50/3` không lặp):

| Góc (DEG) | Góc (RAD) | `sin` | `cos` | `tan` |
| :-------: | :-------: | :---: | :---: | :---: |
| `0°` | `0` | `0` | `1` | `0` |
| `15°` | `π/12` | `(√6 − √2)/4` | `(√6 + √2)/4` | `2 − √3` |
| `30°` | `π/6` | `1/2` | `√3/2` | `√3/3` |
| `45°` | `π/4` | `√2/2` | `√2/2` | `1` |
| `60°` | `π/3` | `√3/2` | `1/2` | `√3` |
| `75°` | `5π/12` | `(√6 + √2)/4` | `(√6 − √2)/4` | `2 + √3` |
| `90°` | `π/2` | `1` | `0` | `Math ERROR` |

- Miền giá trị chính xác của hàm nghịch đảo (`DEG` / `RAD` / `GRA`):
  - `sin⁻¹(x) ∈ [−90°, 90°]` (`[−π/2, π/2]`, `[−100, 100]`)
  - `cos⁻¹(x) ∈ [0°, 180°]` (`[0, π]`, `[0, 200]`)
  - `tan⁻¹(x) ∈ (−90°, 90°)` (`(−π/2, π/2)`, `(−100, 100)`)
- **Lưu ý độ chính xác tại góc lớn**: Dùng phép rút gọn chu kỳ chính xác (argument reduction mod `360°`, `2π`, `400g`) trước khi tính `sin/cos/tan` để đảm bảo `sin(180°) = 0`, `cos(90°) = 0`, `tan(90°) = Math ERROR` tuyệt đối chính xác.

## 3. Hàm Hyperbolic & Hyperbolic nghịch đảo

Truy cập qua `OPTN` → `1: Hyperbolic Func`:
- `1: sinh(`, `2: cosh(`, `3: tanh(`, `4: sinh⁻¹(`, `5: cosh⁻¹(`, `6: tanh⁻¹(`.
- Công thức & miền:
  - `sinh(x) = (e^x − e^{−x})/2`, `cosh(x) = (e^x + e^{−x})/2` (`|x| ≤ 230.2585092`, vì `e^{230.2585092}/2 ≈ 5×10⁹⁹`)
  - `tanh(x) = sinh(x)/cosh(x)` (`|x| < 10¹⁰⁰`; với `|x| > 20` trả `±1`)
  - `sinh⁻¹(x) = ln(x + √(x² + 1))` (`|x| ≤ 4.999999999×10⁹⁹`)
  - `cosh⁻¹(x) = ln(x + √(x² − 1))` (`1 ≤ x ≤ 4.999999999×10⁹⁹`)
  - `tanh⁻¹(x) = ½ ln((1+x)/(1−x))` (`|x| ≤ 0.999999999`, tại `±1` → `Math ERROR`)

## 4. Lũy thừa, Căn, Mũ & Lôgarit

### Quy tắc cơ số âm & số mũ hữu tỷ (`x^y` và `x√y`)
Đây là bài kiểm tra kinh điển phân biệt emulator chuẩn CASIO với `Math.pow()` thông thường:
- **`x^y`**:
  - `x > 0`: hợp lệ khi `−10¹⁰⁰ < y·log₁₀(x) < 100`.
  - `x = 0`: hợp lệ khi `y > 0` (trả `0`). **`0^0` → `Math ERROR`**, `0^{-1}` → `Math ERROR`.
  - **`x < 0`**: hợp lệ khi `y = n` (nguyên) **hoặc** `y = m / (2n + 1)` (phân số tối giản có mẫu lẻ!). Ví dụ `(-8)^(1/3) = -2`, `(-8)^(2/3) = 4`. Nếu mẫu chẵn (vd `(-4)^(1/2)`) → `Math ERROR` (trong chế độ `Calculate`).
- **`x√y`** (căn bậc `x` của `y`):
  - `y > 0`: `x ≠ 0` và `−10¹⁰⁰ < (1/x)·log₁₀(y) < 100`.
  - `y = 0`: `x > 0` (trả `0`).
  - **`y < 0`**: hợp lệ khi `x = 2n + 1` (số nguyên lẻ) hoặc `x = (2n + 1)/m` (`m ≠ 0`). Ví dụ `³√(-27) = -3`, `⁵√(-32) = -2`.
- **Lôgarit**:
  - `log(x)` (cơ số 10), `ln(x)` (cơ số `e`): `0 < x < 10¹⁰⁰`.
  - `log_a(b)`: `a > 0, a ≠ 1, b > 0` (nếu `a ≤ 0` hoặc `a = 1` hoặc `b ≤ 0` → `Math ERROR`).

## 5. Chuyển đổi tọa độ `Pol(x, y)` & `Rec(r, θ)`

| Hàm | Công thức | Tác dụng phụ lên biến | Giá trị trả về trong biểu thức lớn |
| --- | --------- | --------------------- | ---------------------------------- |
| `Pol(x, y)` | `r = √(x² + y²)`, `θ = atan2(y, x)` (theo `D`/`R`/`G`, `−180° < θ ≤ 180°`; `Pol(0, 0) → Math ERROR` hoặc `r=0, θ=0` — trên fx-580VN X: `Pol(0, 0)` cho `Math ERROR`!) | Gán `x ← r`, `y ← θ` | **Chỉ trả về `r`** (vd `Pol(3, 4) + 1 = 6`) |
| `Rec(r, θ)` | `x = r·cos(θ)`, `y = r·sin(θ)` (`r ≥ 0`; `r < 0` → `Math ERROR`) | Gán `x ← x_res`, `y ← y_res` | **Chỉ trả về `x_res`** |

- Khi chạy độc lập (không nằm trong biểu thức lớn), màn hình hiển thị cả hai kết quả: `r=..., θ=...` (hoặc `x=..., y=...`), ngăn cách bởi `,` (khi `Decimal Mark: Dot`) hoặc `;` (khi `Decimal Mark: Comma`).

## 6. Giải tích số & Tổng/Tích dãy số

### 6.1 Tích phân xác định (`∫`)
- Cú pháp `MathI`: `∫_a^b f(x) dx` (dùng `tol` mặc định).
- Cú pháp `LineI`: `∫(f(x), a, b)` hoặc `∫(f(x), a, b, tol)`.
- **Tham số dung sai `tol`**:
  - Mặc định: **`1 × 10⁻⁵`**.
  - Giới hạn nhỏ nhất cho phép: **`1 × 10⁻¹⁴`** (nhỏ hơn → `Argument ERROR`).
- **Thuật toán khuyến nghị cho Emulator**: **Gauss-Kronrod thích nghi (G7-K15 adaptive quadrature)** với giới hạn độ sâu chia khoảng; nếu không hội tụ trong ngân sách lặp → **`Time Out`**.
- **Ràng buộc**:
  - Biến tích phân cố định là `x`; mọi biến khác (`A–F, y, z, M`) xem như hằng số.
  - Không được lồng `∫`, `d/dx`, `Σ`, `∏` bên trong `f(x)`, `a`, `b`, `tol` → `Syntax ERROR` / `Stack ERROR`.
  - Không được dùng `Pol`, `Rec`, `÷R` bên trong `f(x)`.
  - `a > b` hợp lệ (đổi dấu kết quả); `a = b` trả `0`.

### 6.2 Đạo hàm tại một điểm (`d/dx`)
- Cú pháp `MathI`: `d/dx(f(x))|_{x=a}`.
- Cú pháp `LineI`: `d/dx(f(x), a)` hoặc `d/dx(f(x), a, tol)`.
- **Tham số dung sai `tol`**: Mặc định **`1 × 10⁻¹⁰`**, tối thiểu **`1 × 10⁻¹⁴`**.
- **Thuật toán khuyến nghị**: Sai phân trung tâm `(f(a+h) − f(a−h)) / (2h)` kết hợp **ngoại suy Richardson** giảm bước `h` thích nghi cho đến khi đạt `tol`; nếu không hội tụ → **`Time Out`**.
- Cùng ràng buộc không lồng `∫`, `d/dx`, `Σ`, `∏`, `Pol`, `Rec`, `÷R`.

### 6.3 Tổng (`Σ`) & Tích (`∏`)
- Cú pháp: `Σ(f(x), a, b)` và `∏(f(x), a, b)`.
- **Điều kiện**:
  - `a`, `b` phải là **số nguyên** và **`a ≤ b`** (nếu không nguyên hoặc `a > b` → `Argument ERROR` / `Math ERROR`), `|a|, |b| < 10¹⁰`.
  - Biến chạy là `x`, tăng từng `1` từ `a` đến `b`. (Lưu ý: giá trị cũ của biến nhớ `x` không bị phá hủy sau khi tính xong `Σ`/`∏`/`∫`/`d/dx`!)

## 7. Công cụ `CALC`

- Hỗ trợ trong cả **`1: Calculate`** và **`2: Complex`**.
- Nhận:
  - Biểu thức thông thường có biến (vd `2x² + 3y − 1`).
  - Biểu thức gán dạng `Y = X² + 1` (dấu `=` nhập bằng `ALPHA`+`CALC`): sau khi nhập `X`, tính vế phải và **tự động lưu vào biến `Y`**.
  - Đa câu lệnh ngăn cách bởi `:` (vd `A = B + 1 : C = A²`).
- Khi nhấn `CALC`, máy quét danh sách biến theo thứ tự xuất hiện (bỏ qua biến bên trái dấu `=` gán nếu không xuất hiện ở vế phải), hỏi giá trị từng biến (hiển thị giá trị đang lưu làm mặc định), cập nhật thẳng vào bộ nhớ biến và tính kết quả. Nhấn `=` sau kết quả để lặp lại vòng `CALC` mới.

## 8. Công cụ `SOLVE` (`SHIFT` + `CALC`)

- Chỉ hỗ trợ trong **`1: Calculate`**.
- **Cú pháp**:
  - Dạng đầy đủ: `LHS = RHS` (dấu `=` từ `ALPHA`+`CALC`).
  - Dạng rút gọn (không có `=`): tự hiểu là `Expr = 0`.
- **Quy trình máy trạng thái**:
  1. Nếu biểu thức không chứa biến nào → **`Variable ERROR`**.
  2. Hỏi giá trị cho từng biến xuất hiện; biến cần giải mặc định là `x` (nếu có `x`), hoặc biến đầu tiên; người dùng có thể di chuyển tới biến muốn giải và nhấn `=`.
  3. Chạy thuật toán tìm nghiệm số (**Newton-Raphson có bảo vệ bước / Secant / Brent fallback** quanh điểm khởi tạo `x₀`).
  4. Nếu hội tụ: lưu nghiệm vào biến tương ứng và hiển thị 2 dòng:
     - Dòng 1: `<Biến> = <Nghiệm>`
     - Dòng 2: **`L − R = <Sai số dư>`** (thường `0` hoặc rất nhỏ cỡ `10⁻¹⁴`).
  5. Nếu không hội tụ sau số vòng lặp tối đa (hoặc đạo hàm triệt tiêu/ngoài miền) → **`Cannot Solve`**.
- **Không cho phép trong `SOLVE`**: `∫`, `d/dx`, `Σ`, `∏`, `Pol`, `Rec`, `÷R`, đa câu lệnh `:`.
