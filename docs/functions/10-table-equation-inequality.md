# 10. Chế độ `8: Table`, `9: Equation/Func` & `A: Inequality`

## 1. Phương thức `8: Table` (Bảng giá trị hàm số)

### 1.1 Quy trình & cấu hình
- Cấu hình tại `SETUP → Table`: `1: f(x)` (chỉ 1 hàm) hoặc `2: f(x), g(x)` (2 hàm, mặc định).
- Nhập `f(x)` (bắt buộc) và `g(x)` (tùy chọn — nhấn `=` khi ô trống để bỏ qua `g(x)`).
- Nhập `Table Range`: `Start`, `End`, `Step` (mặc định `Start = 1`, `End = 5`, `Step = 1`).

### 1.2 Giới hạn & kiểm tra điều kiện
| Cài đặt `SETUP → Table` | Số dòng tối đa (`maxRows`) | Công thức số dòng |
| ----------------------- | :------------------------: | ----------------- |
| `f(x)` | **45** | `N = floor((End − Start) / Step) + 1` |
| `f(x), g(x)` *(dù bỏ trống `g(x)`)* | **30** | `N = floor((End − Start) / Step) + 1` |

- **Kiểm tra lỗi `Table Range`**:
  - `Step = 0` → `Math ERROR` hoặc `Range ERROR` (không hợp lệ).
  - `(End − Start) × Step < 0` (vd `Start = 1, End = 5, Step = -1`): chỉ sinh 1 dòng tại `Start` hoặc báo `Range ERROR` — trên fx-580VN X: nếu `Start < End` với `Step < 0` (hoặc `Start > End` với `Step > 0`) → **`Range ERROR`**!
  - `N > maxRows` → **`Range ERROR`**.
- **Lỗi tại từng ô (Per-Cell Error Handling)**:
  - Nếu tại một điểm `xᵢ`, biểu thức `f(xᵢ)` gặp lỗi miền xác định (vd `1/x` tại `x = 0`, `√x` tại `x = -1`), **không dừng toàn bộ bảng** — ô đó hiển thị **`ERROR`** và tiếp tục tính các dòng còn lại!
- **Chỉnh sửa trực tiếp trong bảng kết quả**:
  - Đặt con trỏ vào bất kỳ ô `x` nào trong bảng, nhập giá trị mới rồi nhấn `=` → tính lại `f(x)` (và `g(x)`) ngay tại dòng đó.
- **Lưu ý**: Biến `x` gốc không bị phá hủy sau khi rời `Table`; các biến khác (`A–F, y, z, M`) đóng vai trò tham số hằng.

---

## 2. Phương thức `9: Equation/Func` (Hệ phương trình & Phương trình đa thức)

### 2.1 `1: Simul Equation` (Hệ phương trình tuyến tính `2`–`4` ẩn)
- Chọn số ẩn `n ∈ {2, 3, 4}`:
  - Dạng ma trận mở rộng `[A | b]` kích thước `n × (n + 1)`:
    $$\sum_{j=1}^{n} a_{ij} x_j = b_i \quad (i = 1 \dots n)$$
  - Tên ẩn hiển thị: `(x, y)` cho 2 ẩn; `(x, y, z)` cho 3 ẩn; `(x, y, z, t)` cho 4 ẩn.
- **Thuật toán & phân loại nghiệm**:
  - Dùng khử Gauss–Jordan có chọn trụ từng phần (partial pivoting) trên độ chính xác 15 chữ số (hoặc rút gọn phân số chính xác khi mọi hệ số đều hữu tỷ!).
  - Nếu `rank(A) = rank([A|b]) = n`: **Nghiệm duy nhất** (hỗ trợ xuất phân số/căn thức trong `MathO`, bấm `▲`/`▼` xem từng ẩn).
  - Nếu `rank(A) < rank([A|b])`: hiển thị **`No Solution`** (`Vô nghiệm`).
  - Nếu `rank(A) = rank([A|b]) < n`: hiển thị **`Infinite Sol`** (`Vô số nghiệm`).

### 2.2 `2: Polynomial` (Phương trình đa thức bậc `2`, `3`, `4`)
- Chọn bậc `d ∈ {2, 3, 4}`:
  - Bậc 2: $ax^2 + bx + c = 0$
  - Bậc 3: $ax^3 + bx^2 + cx + d = 0$
  - Bậc 4: $ax^4 + bx^3 + cx^2 + dx + e = 0$
- **Điều kiện hệ số bậc cao nhất**: Nếu `a = 0` → **`Math ERROR`** (hoặc `Argument ERROR` — fx-580VN X yêu cầu `a ≠ 0`, nếu `a = 0` báo **`Math ERROR`**!).
- **Tùy chọn `SETUP → Equation/Func`** (`Complex Roots`):
  - `On` ◆: hiển thị đầy đủ cả nghiệm thực và cặp nghiệm phức liên hợp (dạng `a+bi` hoặc `r∠θ` theo `SETUP → Complex`).
  - `Off`: bỏ qua nghiệm phức; nếu phương trình không có nghiệm thực nào → hiển thị **`No Real Roots`** (hoặc `No Solution`).
- **Tính năng cực trị tích hợp (đặc trưng ClassWiz)**:
  - **Bậc 2 (`y = ax² + bx + c`)**: Sau khi hiển thị các nghiệm `x₁`, `x₂` (hoặc nghiệm kép `x`), bấm `▼` hiển thị tiếp:
    - Nếu `a > 0`: **`Minimum of y = ax²+bx+c`** → `x = -b/(2a)`, `y = c - b²/(4a)`.
    - Nếu `a < 0`: **`Maximum of y = ax²+bx+c`** → `x = -b/(2a)`, `y = c - b²/(4a)`.
  - **Bậc 3 (`y = ax³ + bx² + cx + d`)**: Xét đạo hàm $y' = 3ax^2 + 2bx + c$ có biệt thức $\Delta' = b^2 - 3ac$:
    - Nếu $\Delta' > 0$: hiển thị **`Local Max`** `(x_max, y_max)` và **`Local Min`** `(x_min, y_min)` sau danh sách nghiệm!
    - Nếu $\Delta' \le 0$: không có cực trị địa phương → không hiển thị màn hình cực trị.
  - **Bậc 4**: Chỉ hiển thị tối đa 4 nghiệm `x₁..x₄` (không hiển thị cực trị).
- **Thuật toán giải đề xuất cho Emulator**:
  - **Bậc 2**: Công thức nghiệm chính xác (giữ dạng căn thức `(-b ± √Δ)/(2a)` ở `MathO` khi `a, b, c` hữu tỷ!).
  - **Bậc 3**: Công thức Cardano / giải lượng giác (cho trường hợp 3 nghiệm thực phân biệt `Casus Irreducibilis`) + 2–3 bước tinh chỉnh Newton/Halley trên `Decimal15` để triệt tiêu sai số triệt tiêu (catastrophic cancellation).
  - **Bậc 4**: Phương pháp **Ferrari** hoặc **Aberth–Ehrlich / Durand–Kerner** trên số phức 15+ chữ số + tinh chỉnh Newton-Raphson + ghép cặp nghiệm phức liên hợp chính xác (`|Im(z)| < 10⁻¹²` làm sạch về nghiệm thực).
  - **Nghiệm bội**: Nếu hai nghiệm trùng nhau trong ngưỡng độ chính xác, gộp hiển thị dạng nghiệm đơn (`x = ...`) thay vì lặp cùng một giá trị, hoặc theo đúng hành vi hiển thị của fx-580VN X (vd `x² - 2x + 1 = 0` hiển thị duy nhất `x = 1`, không hiển thị `x₁ = 1, x₂ = 1`).

---

## 3. Phương thức `A: Inequality` (Bất phương trình đa thức bậc `2`, `3`, `4`)

- Chọn bậc `d ∈ {2, 3, 4}` và chọn 1 trong 4 dạng dấu:
  - `1`: $P(x) > 0$
  - `2`: $P(x) < 0$
  - `3`: $P(x) \ge 0$
  - `4`: $P(x) \le 0$
- Yêu cầu `a ≠ 0` (nếu `a = 0` → `Math ERROR`).

### Thuật toán Bảng xét dấu (Sign-Chart Interval Solver)
1. Tìm toàn bộ **nghiệm thực** phân biệt của $P(x) = 0$ và sắp xếp tăng dần: $r_1 < r_2 < \dots < r_k$ ($0 \le k \le d$).
2. Chia trục số $\mathbb{R}$ thành $k + 1$ khoảng mở: $(-\infty, r_1), (r_1, r_2), \dots, (r_k, +\infty)$ và $k$ điểm nghiệm $\{r_1, \dots, r_k\}$.
3. Xét dấu của $P(x)$ trên mỗi khoảng mở (bằng dấu của $a$ tại $+\infty$ kết hợp bội số của từng nghiệm, hoặc đánh giá điểm giữa $m_j$ trên mỗi khoảng và điểm kiểm tra $r_1 - 1$, $r_k + 1$).
4. Chọn các khoảng mở thỏa dấu bất phương trình (`>` / `<`).
5. **Xử lý đầu mút & nghiệm bội chẵn** (cực kỳ quan trọng!):
   - Với `≥` hoặc `≤`: mọi điểm nghiệm $r_i$ đều thỏa mãn ($P(r_i) = 0$):
     - Nếu cả hai khoảng kề $r_i$ đều thỏa → gộp hai khoảng thành một khoảng liên tục (vd $(-\infty, 1) \cup \{1\} \cup (1, +\infty) = \mathbb{R}$ → **`All Real Numbers`**).
     - Nếu không có khoảng kề nào thỏa → điểm cô lập **`x = rᵢ`** (vd `x² ≤ 0` → `x = 0`!).
   - Với `>` hoặc `<`: mọi điểm nghiệm $r_i$ đều bị loại:
     - Nếu cả hai khoảng kề $r_i$ đều thỏa và bao phủ toàn trục trừ một điểm → hiển thị dạng loại trừ **`x ≠ rᵢ`** (vd `x² > 0` → `x ≠ 0`!).
6. **Các trường hợp đặc biệt**:
   - Tập nghiệm bằng $\mathbb{R}$ → hiển thị **`All Real Numbers`** (`Mọi số thực`).
   - Tập nghiệm bằng $\emptyset$ → hiển thị **`No Solution`** (`Vô nghiệm`).
- Ngăn cách nhiều khoảng nghiệm bằng `,` (khi `Decimal Mark: Dot`) hoặc `;` (khi `Decimal Mark: Comma`).
