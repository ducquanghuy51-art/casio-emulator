# 09. Chế độ `6: Statistics` (Thống kê) & `7: Distribution` (Phân phối)

## 1. Phương thức `6: Statistics` (Thống kê & Hồi quy)

### 1.1 8 kiểu thống kê / hồi quy & giới hạn bộ nhớ

| Trang | Phím | Kiểu | Số biến | Mô hình hồi quy | Dòng tối đa (`Freq Off` / `Freq On`) |
| :---: | :--: | ---- | :-----: | --------------- | :----------------------------------: |
| 1 | `1` | `1-Variable` | 1 (`x`) | — | `160` / `80` |
| 1 | `2` | `y = a + bx` | 2 (`x, y`) | Tuyến tính | `80` / `53` |
| 1 | `3` | `y = a + bx + cx²` | 2 (`x, y`) | Bậc hai | `80` / `53` |
| 1 | `4` | `y = a + b·ln(x)` | 2 (`x, y`) | Lôgarit (`x > 0`) | `80` / `53` |
| 2 | `1` | `y = a·e^(bx)` | 2 (`x, y`) | Hàm mũ `e` (`y > 0`) | `80` / `53` |
| 2 | `2` | `y = a·b^x` | 2 (`x, y`) | Hàm mũ `ab` (`y > 0`) | `80` / `53` |
| 2 | `3` | `y = a·x^b` | 2 (`x, y`) | Lũy thừa (`x > 0, y > 0`) | `80` / `53` |
| 2 | `4` | `y = a + b/x` | 2 (`x, y`) | Nghịch đảo (`x ≠ 0`) | `80` / `53` |

- Khi `SETUP → Statistics: On`, xuất hiện cột `Freq` (giá trị mặc định mỗi dòng là `1`; yêu cầu `Freq ≥ 0`, nếu `Freq < 0` → `Math ERROR`).
- Nếu không có dữ liệu (hoặc `n = 0`), gọi tính toán thống kê → **`Math ERROR`**.

---

### 1.2 Công thức chính xác cho `1-Variable Calc` (Thống kê 1 biến)

Gọi các dòng dữ liệu là `(xᵢ, fᵢ)` với `fᵢ = 1` nếu `Freq Off`, tổng tần số `n = ∑ fᵢ`:

| Ký hiệu | Công thức chính xác | Điều kiện lỗi |
| :-----: | ------------------- | ------------- |
| `n` | `∑ fᵢ` | `n = 0 → Math ERROR` |
| `Σx` | `∑ fᵢ xᵢ` | |
| `Σx²` | `∑ fᵢ xᵢ²` | |
| `x̄` | `(Σx) / n` | `n = 0 → Math ERROR` |
| `σ²x` | `∑ fᵢ (xᵢ − x̄)² / n = (Σx² − n·x̄²) / n` | Phương sai tổng thể (`≥ 0`) |
| `σx` | `√(σ²x)` | Độ lệch chuẩn tổng thể |
| `s²x` | `∑ fᵢ (xᵢ − x̄)² / (n − 1)` | Phương sai mẫu (`n ≤ 1 → Math ERROR`) |
| `sx` | `√(s²x)` | Độ lệch chuẩn mẫu (`n ≤ 1 → Math ERROR`) |
| `min(x)` | `min { xᵢ : fᵢ > 0 }` | |
| `max(x)` | `max { xᵢ : fᵢ > 0 }` | |

#### Thuật toán chính xác tính `Q1`, `Med`, `Q3` trên CASIO fx-580VN X
**Quan trọng**: Tứ phân vị có nhiều chuẩn khác nhau trên thế giới (Excel `QUARTILE.INC` ≠ `QUARTILE.EXC` ≠ R type 7 ≠ Casio). **CASIO fx-580VN X sử dụng phương pháp Moore & McCabe (loại trừ trung vị khi `n` lẻ)** — đồng nhất với SGK Toán THPT Việt Nam mới!

Giả sử tất cả `fᵢ` là số nguyên không âm (nếu có tần số không nguyên, `Q1`/`Med`/`Q3` không xác định hoặc làm tròn — theo chuẩn Casio ClassWiz, `Q1/Med/Q3` chỉ tính khi tần số nguyên dương; nếu `fᵢ` không nguyên → `Math ERROR` cho các đại lượng thứ tự). Khai triển dãy đã sắp xếp tăng dần `d[1..n]` (1-indexed):
1. Nếu `n = 1`: `Q1 = Med = Q3 = d[1]`.
2. **`Med` (Q2)**:
   - Nếu `n` lẻ (`n = 2k + 1`): `Med = d[k + 1]`.
   - Nếu `n` chẵn (`n = 2k`): `Med = (d[k] + d[k + 1]) / 2`.
3. Tách hai nửa (không bao gồm phần tử giữa khi `n` lẻ):
   - Nửa dưới `L`: `d[1 .. ⌊n/2⌋]` (độ dài `m = ⌊n/2⌋`).
   - Nửa trên `U`: `d[n − m + 1 .. n]` (độ dài `m = ⌊n/2⌋`).
4. **`Q1`** = trung vị của `L`; **`Q3`** = trung vị của `U`:
   - Ví dụ `n = 9`: `[4, 5, 6, 7, 7, 8, 9, 9, 10]` → `Med = 7`, `L = [4,5,6,7] → Q1 = 5.5`, `U = [8,9,9,10] → Q3 = 9`.
   - Ví dụ `n = 10`: `[30, 35, 40, 45, 50, 60, 65, 75, 80, 90]` → `Med = 55`, `L = [30,35,40,45,50] → Q1 = 40`, `U = [60,65,75,80,90] → Q3 = 75`.

---

### 1.3 Công thức chính xác cho 7 mô hình Hồi quy 2 biến

#### Hồi quy tuyến tính cơ sở (`y = a + bx`)
Đặt `Sxx = Σx² − (Σx)²/n`, `Syy = Σy² − (Σy)²/n`, `Sxy = Σxy − (Σx)(Σy)/n`:
$$b = \frac{S_{xy}}{S_{xx}}, \qquad a = \bar{y} - b\bar{x}, \qquad r = \frac{S_{xy}}{\sqrt{S_{xx} S_{yy}}}$$
- Ước lượng: `ŷ(X) = a + bX`, `x̂(Y) = (Y − a) / b` (độ ưu tiên **Mức 6** — ví dụ `5ŷ` nghĩa là `ŷ(5)`!).

#### 5 mô hình tuyến tính hóa qua phép biến đổi `(X, Y)`
Tất cả 5 mô hình sau biến đổi dữ liệu sang `(X, Y)`, giải hồi quy tuyến tính `(A, B, r)` trên `(X, Y)`, rồi ánh xạ ngược sang `(a, b, r)`:

| Mô hình | Biến đổi `(X, Y)` | Ánh xạ `(a, b)` | Ước lượng `ŷ(x₀)` & `x̂(y₀)` |
| ------- | ----------------- | --------------- | ---------------------------- |
| `y = a + b·ln(x)` | `X = ln(x)`, `Y = y` | `a = A`, `b = B` | `ŷ = a + b·ln(x₀)`; `x̂ = e^{(y₀ − a)/b}` |
| `y = a·e^{bx}` | `X = x`, `Y = ln(y)` | `a = e^A`, `b = B` | `ŷ = a·e^{b x₀}`; `x̂ = (ln(y₀) − ln(a))/b` |
| `y = a·b^x` | `X = x`, `Y = ln(y)` | `a = e^A`, `b = e^B` | `ŷ = a·b^{x₀}`; `x̂ = (ln(y₀) − ln(a))/ln(b)` |
| `y = a·x^b` | `X = ln(x)`, `Y = ln(y)` | `a = e^A`, `b = B` | `ŷ = a·x₀^b`; `x̂ = e^{(ln(y₀) − ln(a))/b}` |
| `y = a + b/x` | `X = 1/x`, `Y = y` | `a = A`, `b = B` | `ŷ = a + b/x₀`; `x̂ = b / (y₀ − a)` |

#### Hồi quy bậc hai (`y = a + bx + cx²`)
Giải hệ phương trình chuẩn 3×3:
$$\begin{pmatrix} n & \Sigma x & \Sigma x^2 \\ \Sigma x & \Sigma x^2 & \Sigma x^3 \\ \Sigma x^2 & \Sigma x^3 & \Sigma x^4 \end{pmatrix} \begin{pmatrix} a \\ b \\ c \end{pmatrix} = \begin{pmatrix} \Sigma y \\ \Sigma xy \\ \Sigma x^2 y \end{pmatrix}$$
- Không có hệ số `r` (trên fx-580VN X chỉ xuất `a, b, c`).
- Ước lượng: `ŷ(x₀) = a + b x₀ + c x₀²`; giải ngược `c x² + b x + (a − y₀) = 0` cho ra **`x̂₁`** và **`x̂₂`** (`(−b ± √(b² − 4c(a − y₀))) / (2c)`).

---

## 2. Phương thức `7: Distribution` (Phân phối Xác suất)

| Trang | Phím | Hàm | Tham số | Công thức toán học | Ràng buộc & Lỗi |
| :---: | :--: | --- | ------- | ------------------- | --------------- |
| 1 | `1` | `Normal PD` | `x, σ, μ` | $p = \frac{1}{\sigma\sqrt{2\pi}} e^{-\frac{(x-\mu)^2}{2\sigma^2}}$ | `σ ≤ 0 → Math ERROR` |
| 1 | `2` | `Normal CD` | `Lower, Upper, σ, μ` | $p = \Phi\!\left(\frac{\text{Upper}-\mu}{\sigma}\right) - \Phi\!\left(\frac{\text{Lower}-\mu}{\sigma}\right)$ | `σ ≤ 0 → Math ERROR`. Nếu `Lower > Upper` trả `0` (trên Casio: nếu `Lower > Upper` thì `p = 0` hoặc âm tùy phiên bản — chuẩn fx-580VN X: **trả `0`** khi `Lower ≥ Upper`!) |
| 1 | `3` | `Inverse Normal` | `Area, σ, μ` | Tìm $x$ sao cho $P(X \le x) = \text{Area}$ (**Left tail**): $x = \mu + \sigma \Phi^{-1}(\text{Area})$ | `σ ≤ 0` hoặc `Area ≤ 0` hoặc `Area ≥ 1` → `Math ERROR` |
| 1 | `4` | `Binomial PD` | `x` (List/Var), `N, p` | $P(X=x) = \binom{N}{x} p^x (1-p)^{N-x}$ | `N` nguyên `≥ 1`, `x` nguyên `0 ≤ x ≤ N`, `0 ≤ p ≤ 1` |
| 2 | `1` | `Binomial CD` | `x` (List/Var), `N, p` | $P(X \le x) = \sum_{k=0}^{x} \binom{N}{k} p^k (1-p)^{N-k}$ | `x < 0 → 0`, `x ≥ N → 1` (với `x` nguyên hoặc cắt sàn) |
| 2 | `2` | `Poisson PD` | `x` (List/Var), `λ` | $P(X=x) = \frac{\lambda^x e^{-\lambda}}{x!}$ | `λ > 0`, `x` nguyên `≥ 0` |
| 2 | `3` | `Poisson CD` | `x` (List/Var), `λ` | $P(X \le x) = \sum_{k=0}^{x} \frac{\lambda^k e^{-\lambda}}{k!}$ | `λ > 0`, `x` nguyên `≥ 0` |

- **Màn hình danh sách (`List`)** cho Binomial/Poisson: cho phép nhập tối đa **45** giá trị `x`, xuất kết quả song song dạng bảng `(x, P)`. Kết quả lưu tại `Ans` khi ở chế độ `Variable` (hoặc ô đang chọn).
- Nếu chuỗi hội tụ quá lâu (vd `N` rất lớn ở Binomial/Poisson) → **`Time Out`**.
