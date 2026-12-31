# 05. Hàm Khoa học, Giải tích & Công cụ Tính toán (`CALC`, `SOLVE`)

## 1. Hằng số toán học cơ bản

| Hằng số | Cách gọi | Giá trị nội bộ (15 chữ số) |
| :-----: | -------- | -------------------------- |
| `π` | `SHIFT` + `×10^x` | `3.14159265358980` |
| `e` | `ALPHA` + `×10^x` | `2.71828182845904` |

## 2. Hàm lượng giác & lượng giác nghịch đảo

- Phụ thuộc đơn vị góc hiện tại (`Deg`, `Rad`, `Gra`).
- Hàm xuôi: `sin`, `cos`, `tan`.
- Hàm nghịch đảo: `sin⁻¹` (`SHIFT`+`sin`), `cos⁻¹` (`SHIFT`+`cos`), `tan⁻¹` (`SHIFT`+`tan`).
- Có thể ghi đè đơn vị góc cho một giá trị cụ thể bằng `OPTN` → `Angle Unit` (`°`, `r`, `g`) — máy tự chuyển đổi sang đơn vị góc mặc định của máy.

## 3. Hàm Hyperbolic & Hyperbolic nghịch đảo

Truy cập qua `OPTN` → `Hyperbolic Func`:
- `sinh`, `cosh`, `tanh`
- `sinh⁻¹`, `cosh⁻¹`, `tanh⁻¹`

## 4. Hàm lũy thừa, căn, số mũ & lôgarit

| Hàm | Phím / Cách gọi | Ghi chú |
| --- | --------------- | ------- |
| Bình phương | `x²` | |
| Lập phương | `SHIFT` + `x²` (`x³`) | |
| Lũy thừa bất kỳ | `x^■` | |
| Căn bậc hai | `√■` | |
| Căn bậc ba | `SHIFT` + `√■` (`∛■`) | |
| Căn bậc `n` | `SHIFT` + `x^■` (`■√□`) | |
| `10^x` | `SHIFT` + `log` | |
| `e^x` | `SHIFT` + `ln` | |
| Lôgarit thập phân | `log(x)` | Cơ số 10 |
| Lôgarit tự nhiên | `ln(x)` | Cơ số `e` |
| Lôgarit cơ số bất kỳ | `log_■(□)` | |

## 5. Chuyển đổi tọa độ cực ↔ chữ nhật

| Hàm | Cách gọi | Cú pháp | Kết quả |
| --- | -------- | ------- | ------- |
| `Pol(x, y)` | `SHIFT` + `+` | `Pol(x, y)` | Tính `(r, θ)`; tự động lưu `r → x`, `θ → y` |
| `Rec(r, θ)` | `SHIFT` + `−` | `Rec(r, θ)` | Tính `(x, y)`; tự động lưu `x → x`, `y → y` |

- `θ` tuân theo đơn vị góc hiện tại (`D` / `R` / `G`), nằm trong khoảng `−180° < θ ≤ 180°` (hoặc tương đương rad/grad).

## 6. Tính toán giải tích số

### Tích phân xác định (`∫`)
- Phím: `∫dx`
- Cú pháp tự nhiên: `∫_a^b f(x) dx`
- Cú pháp dòng: `∫(f(x), a, b[, tol])` (`tol` là sai số tùy chọn, mặc định nội bộ).
- Phương pháp: Tích phân số (Gauss-Kronrod).
- Lưu ý: Hàm gián đoạn, dao động mạnh hoặc tích phân suy rộng dễ dẫn đến `Time Out` hoặc sai số lớn.

### Đạo hàm tại một điểm (`d/dx`)
- Phím: `SHIFT` + `∫dx`
- Cú pháp tự nhiên: `d/dx(f(x)) |_{x=a}`
- Cú pháp dòng: `d/dx(f(x), a[, tol])`
- Sử dụng sai phân trung tâm; tránh các điểm không khả vi hoặc điểm kỳ dị.

### Tính tổng (`Σ`) & Tính tích (`∏`)
- `Σ`: `SHIFT` + `x` → `Σ_{x=a}^{b} f(x)` (với `a, b` nguyên, `a ≤ b`).
- `∏`: `ALPHA` + `x` (hoặc `OPTN` trên một số bản) → `∏_{x=a}^{b} f(x)` (với `a, b` nguyên, `a ≤ b`).
- Trong các biểu thức `∫`, `d/dx`, `Σ`, `∏`, biến lặp mặc định là **`x`**. Không cho phép lồng hai biểu thức cùng loại vượt quá giới hạn ngăn xếp.

## 7. Công cụ `CALC`

- Dùng để gán nhanh giá trị cho một hoặc nhiều biến trong biểu thức (`A–F, x, y, z, M`) và tính giá trị mà không làm mất biểu thức gốc.
- Hỗ trợ tính cả **biểu thức gán** dạng `Y = X² + 1` hoặc nhiều câu lệnh nối bằng `:`.
- Khi nhấn `CALC`, máy lần lượt hỏi giá trị từng biến xuất hiện trong biểu thức; nhấn `=` để chấp nhận giá trị mặc định đang lưu.

## 8. Công cụ `SOLVE` (`SHIFT` + `CALC`)

- Giải phương trình một ẩn (mặc định là `x`, hoặc biến chỉ định) bằng phương pháp số (**Newton-Raphson**).
- Quy trình:
  1. Nhập phương trình dạng `Vế trái = Vế phải` (dùng `ALPHA` + `CALC` để nhập dấu `=`). Nếu không nhập dấu `=`, máy ngầm hiểu `Biểu thức = 0`.
  2. Nhấn `SHIFT` + `CALC` (`SOLVE`).
  3. Nhập giá trị khởi tạo (seed value) cho biến cần giải và các biến tham số khác (nếu có).
  4. Chọn biến cần giải (nếu phương trình có nhiều biến) rồi nhấn `=`.
- Đầu ra hiển thị:
  - Nghiệm tìm được (`X = ...`).
  - **`L − R`** (sai số dư `Vế trái − Vế phải`): càng gần `0` thì nghiệm càng chính xác.
- Các lỗi đặc thù của `SOLVE`:
  - `Variable ERROR`: biểu thức không chứa biến nào.
  - `Cannot Solve`: không hội tụ tới nghiệm sau số vòng lặp giới hạn.
- Không thể dùng `SOLVE` trong biểu thức chứa các hàm như `∫`, `d/dx`, `Σ`, `∏`, `Pol`, `Rec`, hoặc đa câu lệnh `:`.
