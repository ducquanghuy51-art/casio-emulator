# 12. Đặc tả Kỹ thuật Cốt lõi: Trình tự Ưu tiên, Ngăn xếp, Độ chính xác & Mã lỗi

Tài liệu này được đối chiếu trực tiếp với phần **Thông tin kỹ thuật** trong Hướng dẫn sử dụng chính thức CASIO fx-580VN X và là đặc tả bắt buộc cho bộ Parser, Evaluator và Error Handler của `casio-emulator`.

---

## 1. Trình tự Ưu tiên Tính toán Chính thức (13 mức)

Về cơ bản, các phép toán cùng mức ưu tiên được đánh giá **từ trái sang phải** (trừ dấu âm tiền tố và lũy thừa phải-sang-trái theo khuôn mẫu).

| Mức | Nhóm toán tử / Lệnh | Tính kết hợp & Ví dụ phân giải |
| :-: | ------------------- | ------------------------------ |
| **1** | Biểu thức trong dấu ngoặc đơn `(...)` | Trong ra ngoài |
| **2** | Hàm có dấu ngoặc mở đi kèm: `sin(`, `cos(`, `log(`, `ln(`, `Abs(`, `Pol(`, `Rec(`, `Det(`, `Trn(`, `Not(`, `Neg(`, ... | Đối số nằm trong `(...)` |
| **3** | Hàm đứng sau giá trị nhập (`x²`, `x³`, `x⁻¹`, `x!`, `°′″`, `°`, `r`, `g`, `%`, `▶r∠θ`, `▶a+bi`), **ký hiệu kỹ thuật** (`f, p, n, μ, m, k, M, G, T, P, E`), **lũy thừa** (`x^■`), **căn bậc `n`** (`■√□`) | **Quan trọng**: Cao hơn dấu âm Mức 5!<br>• `-2² = -(2²) = -4`<br>• `(-2)² = 4`<br>• `2k² = 2 × (10³)²`? Chú ý: `(2k)²` vs `2k²` — trong cùng mức 3 đánh giá trái→phải: `2k` = `2000`, rồi `²` → `4×10⁶` |
| **4** | Phân số (`■/□`, `a ┘ b`) | `1┘2 + 1┘3` |
| **5** | Dấu âm đơn ngôi `(-)`, tiền tố cơ số trong Base-N (`d`, `h`, `b`, `o`) | `-3² = -9`, `-(3²) = -9`, `hFF + d1` |
| **6** | Lệnh chuyển đổi đơn vị (`cm▸in`, `°C▸°F`, ...), ước lượng thống kê (`x̂`, `ŷ`, `x̂₁`, `x̂₂`) | `-10 °C▸°F = (-10)°C▸°F = 14`; `5ŷ = ŷ(5)` |
| **7** | **Phép nhân ngầm** (bỏ dấu `×`): `2π`, `2(3+4)`, `2sin(30)`, `2A`, `2MatA`, `2√3` | **Cao hơn `÷` (Mức 10)!**<br>• **`6 ÷ 2(1 + 2) = 6 ÷ (2 × 3) = 1`**<br>• **`1 ÷ 2π = 1 ÷ (2π)`**<br>• **`1 ÷ 2A = 1 ÷ (2A)`** |
| **8** | Hoán vị (`nPr`), Tổ hợp (`nCr`), Ký hiệu tọa độ cực số phức (`∠`) | `2∠30 × 3∠60 = (2∠30) × (3∠60) = 6∠90` |
| **9** | Tích vô hướng véc-tơ (`•`) | Cao hơn `×`/`÷` |
| **10** | Phép nhân tường minh (`×`), phép chia (`÷`), phép chia có dư (`÷R`), tích có hướng véc-tơ (`×`) | Trái sang phải: `6 ÷ 2 × (1 + 2) = 9` |
| **11** | Phép cộng (`+`), phép trừ (`−`) | Trái sang phải |
| **12** | Toán tử logic **`and`** (Base-N) | Cao hơn `or`/`xor`/`xnor` |
| **13** | Toán tử logic **`or`**, **`xor`**, **`xnor`** (Base-N) | Trái sang phải |

> **Chú thích đặc biệt cho `×10^x`**: Trên fx-580VN X (ClassWiz EX), ký hiệu `×10^x` (nhập số dạng khoa học, vd `1.2×10^3`) gắn chặt với chữ số như một literal số (tức là `1 ÷ 2×10^3 = 1 ÷ 2000 = 5×10⁻⁴`, **khác** với fx-880BTG CW nơi `×10^x` tách thành phép nhân thông thường!).

---

## 2. Giới hạn Ngăn xếp (Stack Architecture)

Bộ đánh giá biểu thức trên fx-580VN X dùng kiến trúc ngăn xếp cố định; vượt quá bất kỳ giới hạn nào sẽ phát sinh **`Stack ERROR`**:

| Ngăn xếp | Dung lượng tối đa | Ghi chú theo chế độ |
| -------- | :---------------: | ------------------- |
| **Ngăn xếp số (Numeric Stack)** | **10 mức** | • Trong `Calculate`: tối đa 10 giá trị chờ.<br>• Trong **`Complex`**: mỗi giá trị (kể cả số thực) chiếm **2 mức** → hiệu dụng còn **5 mức**! |
| **Ngăn xếp lệnh (Command Stack)** | **24 mức** | Lưu toán tử, dấu `(` và lời gọi hàm chờ xử lý |
| **Ngăn xếp ma trận (Matrix Stack)** | **3 mức** | Dùng riêng trong `Matrix` (kết hợp ngăn xếp số). Các phép `MatA²`, `MatA³`, `MatA⁻¹`, `Trn` cũng chiếm 1 mức |
| **Ngăn xếp véc-tơ (Vector Stack)** | **5 mức** | Dùng riêng trong `Vector` (kết hợp ngăn xếp số), tuân cùng quy tắc với ngăn xếp ma trận |

**Ví dụ kích hoạt `Stack ERROR`**:
- `1 + (2 + (3 + (4 + (5 + (6 + (7 + (8 + (9 + (10 + 11)))))))))` → 11 mức ngăn xếp số → **`Stack ERROR`**.
- Trong `Complex`: `1 + (2 + (3 + (4 + (5 + 6))))` → 6 giá trị × 2 = 12 > 10 → **`Stack ERROR`**.

---

## 3. Miền Tính toán, Độ chính xác & Miền Đầu vào của Mọi Hàm

### 3.1 Mô hình số học dấu phẩy động thập phân
| Thông số | Giá trị chính thức |
| -------- | ------------------ |
| Miền giá trị số thực | `±1 × 10⁻⁹⁹` đến `±9.999999999 × 10⁹⁹`, và `0` |
| Số chữ số tính toán nội bộ | **15 chữ số thập phân có nghĩa** (10 chữ số hiển thị + 5 chữ số bảo vệ) |
| Số chữ số hiển thị | **10 chữ số định trị + 2 chữ số mũ** (`10 + 2`) |
| Underflow | Giá trị có `|x| < 1 × 10⁻⁹⁹` được đưa về **`0`** (không báo lỗi) |
| Overflow | Giá trị có `|x| ≥ 1 × 10¹⁰⁰` → **`Math ERROR`** |
| Độ chính xác tiêu chuẩn | `±1` ở chữ số thứ 10 cho phép tính đơn; `±1` ở chữ số cuối phần định trị cho hiển thị mũ; sai số có thể tích lũy trong phép tính liên tiếp |

> **Yêu cầu cài đặt số học cho Emulator**: Nên dùng thư viện thập phân độ chính xác cao (như `decimal.js` cấu hình `precision: 15` trở lên, `maxE: 99`, `minE: -99`, `rounding: ROUND_HALF_UP`) thay vì `Number` (IEEE-754 binary64) để tránh lỗi `0.1 + 0.2 = 0.30000000000000004` và sai lệch làm tròn `Fix`/`Sci`/`Rnd`.

### 3.2 Bảng Miền Đầu vào Chính thức của Toàn bộ Hàm

| Hàm | Miền đầu vào hợp lệ |
| --- | ------------------- |
| `sin(x)`, `cos(x)` | **DEG**: `0 ≤ |x| < 9 × 10⁹`<br>**RAD**: `0 ≤ |x| < 157079632.7` (`5 × 10⁷ π`)<br>**GRA**: `0 ≤ |x| < 1 × 10¹⁰` |
| `tan(x)` | Như `sin(x)`, loại trừ `|x| = (2n − 1) × 90` (DEG), `(2n − 1) × π/2` (RAD), `(2n − 1) × 100` (GRA) |
| `sin⁻¹(x)`, `cos⁻¹(x)` | `0 ≤ |x| ≤ 1` |
| `tan⁻¹(x)` | `0 ≤ |x| ≤ 9.999999999 × 10⁹⁹` |
| `sinh(x)`, `cosh(x)` | `0 ≤ |x| ≤ 230.2585092` |
| `sinh⁻¹(x)` | `0 ≤ |x| ≤ 4.999999999 × 10⁹⁹` |
| `cosh⁻¹(x)` | `1 ≤ x ≤ 4.999999999 × 10⁹⁹` |
| `tanh(x)` | `0 ≤ |x| ≤ 9.999999999 × 10⁹⁹` |
| `tanh⁻¹(x)` | `0 ≤ |x| ≤ 9.999999999 × 10⁻¹` (`|x| < 1`) |
| `log(x)`, `ln(x)` | `0 < x ≤ 9.999999999 × 10⁹⁹` |
| `10^x` | `-9.999999999 × 10⁹⁹ ≤ x ≤ 99.99999999` |
| `e^x` | `-9.999999999 × 10⁹⁹ ≤ x ≤ 230.2585092` |
| `√x` | `0 ≤ x < 1 × 10¹⁰⁰` *(trong `Calculate`; `Complex` cho phép số thực âm)* |
| `x²` | `|x| < 1 × 10⁵⁰` |
| `x⁻¹` | `|x| < 1 × 10¹⁰⁰`, `x ≠ 0` |
| `∛x` | `|x| < 1 × 10¹⁰⁰` |
| `x!` | Số nguyên `0 ≤ x ≤ 69` |
| `nPr` | Số nguyên `0 ≤ r ≤ n < 1 × 10¹⁰` và `1 ≤ n!/(n−r)! < 1 × 10¹⁰⁰` |
| `nCr` | Số nguyên `0 ≤ r ≤ n < 1 × 10¹⁰` và (`1 ≤ n!/r! < 10¹⁰⁰` hoặc `1 ≤ n!/(n−r)! < 10¹⁰⁰`) |
| `Pol(x, y)` | `|x|, |y| ≤ 9.999999999 × 10⁹⁹`, `√(x² + y²) ≤ 9.999999999 × 10⁹⁹`, `(x, y) ≠ (0, 0)` |
| `Rec(r, θ)` | `0 ≤ r ≤ 9.999999999 × 10⁹⁹`; `θ` như miền `sin(x)` |
| `°′″` (nhập) | `a°b′c″`: `|a|, b, c < 1 × 10¹⁰⁰`, `b, c ≥ 0` |
| `°′″` (chuyển đổi) | `0°0′0″ ≤ |x| ≤ 9999999°59′59″` |
| `x^y` | • `x > 0`: `-10¹⁰⁰ < y·log₁₀(x) < 100`<br>• `x = 0`: `y > 0`<br>• `x < 0`: `y = n` hoặc `y = m/(2n+1)` (`m, n ∈ ℤ`) và `-10¹⁰⁰ < y·log₁₀|x| < 100` |
| `x√y` | • `y > 0`: `x ≠ 0`, `-10¹⁰⁰ < (1/x)·log₁₀(y) < 100`<br>• `y = 0`: `x > 0`<br>• `y < 0`: `x = 2n+1` hoặc `x = (2n+1)/m` (`m ≠ 0; m, n ∈ ℤ`) và `-10¹⁰⁰ < (1/x)·log₁₀|y| < 100` |
| `a b/c` | Tổng số ký tự (phần nguyên + tử + mẫu + phân tách) `≤ 10` |
| `RanInt#(a, b)` | Số nguyên `a < b`, `|a|, |b| < 1 × 10¹⁰`, `b − a < 1 × 10¹⁰` |
| `GCD(a, b)` | Số nguyên `|a|, |b| < 1 × 10¹⁰` |
| `LCM(a, b)` | Số nguyên `0 ≤ a, b < 1 × 10¹⁰` (kết quả `< 1 × 10¹⁰`) |
| Dạng `π` (`MathO`) | `|x| < 10⁶` |

---

## 4. Danh mục 10 Thông báo Lỗi & Hành vi Khôi phục

| Mã lỗi chuẩn (EN) | Tên Tiếng Việt (gợi ý UI) | Điều kiện phát sinh | Phạm vi chế độ |
| ----------------- | ------------------------- | ------------------- | -------------- |
| **`Syntax ERROR`** | Lỗi cú pháp | Cú pháp biểu thức sai, thiếu toán hạng, ngoặc thừa/không khớp, lồng hàm cấm | Tất cả |
| **`Math ERROR`** | Lỗi phép tính | Chia 0, tràn `≥ 10¹⁰⁰`, ngoài miền hàm, `0^0`, ma trận suy biến, `a = 0` trong đa thức | Tất cả |
| **`Stack ERROR`** | Lỗi tràn chồng | Vượt 10 mức số (5 ở Complex), 24 mức lệnh, 3 mức ma trận, 5 mức véc-tơ | Calculate, Complex, Matrix, Vector |
| **`Argument ERROR`** | Lỗi đối số | Thiếu/thừa đối số, `RanInt#(5, 2)`, `tol < 10⁻¹⁴`, `Identity(5)` | Tất cả hàm nhiều đối số |
| **`Dimension ERROR`** | Lỗi kích thước | Chưa định nghĩa hoặc không khớp chiều ma trận / véc-tơ | Chỉ `Matrix`, `Vector` |
| **`Variable ERROR`** | Lỗi biến | Gọi `SOLVE` cho biểu thức không có biến nào | Chỉ `SOLVE` |
| **`Cannot Solve`** | Không thể giải | `SOLVE` không hội tụ tới nghiệm | Chỉ `SOLVE` |
| **`Range ERROR`** | Lỗi phạm vi | Số dòng bảng `Table` vượt 45 (`f(x)`) hoặc 30 (`f(x), g(x)`), hoặc `Step` sai chiều | Chỉ `Table` |
| **`Time Out`** | Hết thời gian | `∫`, `d/dx` hoặc `Distribution` kết thúc mà chưa đạt tiêu chuẩn hội tụ | `∫`, `d/dx`, `Distribution` |
| **`Insufficient MEM`** | Không đủ bộ nhớ | Dữ liệu vượt bộ nhớ bảng/thống kê khả dụng | `Statistics`, `Table` |

### Thứ tự ưu tiên báo lỗi & khôi phục
1. Lỗi cú pháp (**`Syntax ERROR`**) được kiểm tra trước khi đánh giá toán học.
2. Lỗi số lượng/ràng buộc đối số (**`Argument ERROR`**) kiểm tra trước tính toán lõi.
3. Khi màn hình hiển thị thông báo lỗi:
   - Nhấn **`◀`** hoặc **`▶`**: đóng thông báo lỗi, quay về biểu thức nhập và **đặt con trỏ ngay tại token gây lỗi**.
   - Nhấn **`AC`**: xóa thông báo lỗi và xóa sạch biểu thức hiện tại (nhưng **không** xóa `Ans`, biến nhớ, hay lịch sử trước đó).
