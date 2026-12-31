# 03. Trình soạn thảo, Định dạng Hiển thị & Hệ thống Bộ nhớ

## 1. Trình soạn thảo biểu thức (`MathI` vs `LineI`)

### 1.1 Chế độ `MathI` (Natural Textbook Display — 2D)
Biểu thức được biểu diễn dưới dạng **cây hộp 2D (2D Box Tree)** gồm các ô nhập liệu (slots):
- Các khuôn mẫu (templates) hỗ trợ:
  - Phân số `■/□` (2 ô: tử, mẫu) và hỗn số `■ □/□` (3 ô: nguyên, tử, mẫu)
  - Căn bậc hai `√■`, căn bậc ba `∛■`, căn bậc `n` (`■√□`)
  - Lũy thừa `□^■`, logarit cơ số bất kỳ `log_■(□)`, `10^■`, `e^■`
  - Giá trị tuyệt đối `|■|`
  - Tích phân `∫_■^■(■)dx` (3 ô), vi phân `d/dx(■)|_{x=■}` (2 ô)
  - Tổng `Σ_{x=■}^{■}(■)` (3 ô), tích `∏_{x=■}^{■}(■)` (3 ô)
- **Điều hướng con trỏ trong khuôn mẫu**:
  - `◀` / `▶`: di chuyển tuần tự qua từng ký tự và từng ô slot (ví dụ tử → mẫu → ra ngoài phân số).
  - `▲` / `▼`: chuyển nhanh giữa tử số và mẫu số, hoặc cận trên và cận dưới của `∫`/`Σ`/`∏`.
  - **`SHIFT` + `▶`**: nhảy thẳng tới vị trí ngay sau toàn bộ khuôn mẫu đang đứng (rất quan trọng với hỗn số, `∫`, `Σ`, `∏`).
  - **`SHIFT` + `◀`**: nhảy thẳng tới vị trí ngay trước toàn bộ khuôn mẫu.
- **Tự động bọc giá trị vào khuôn mẫu**:
  - Nhập `2` rồi nhấn `■/□` → máy tự đưa `2` làm tử số và đặt con trỏ vào mẫu số.
  - Nhập biểu thức rồi đặt con trỏ và chèn `√` theo quy tắc kết hợp giá trị (chỉ bọc thành phần phía trước hoặc đặt mẫu trống tùy thao tác).
- **Hoàn tác (`UNDO` — chỉ `MathI`)**:
  - Nhấn `ALPHA` + `DEL` (`UNDO`) để hoàn tác thao tác xóa/nhập gần nhất (ví dụ lỡ bấm `AC` hoặc `DEL` nhầm cả phân số). Nhấn `ALPHA` + `DEL` lần nữa để làm lại (redo).
- **Giới hạn bộ đệm nhập liệu**:
  - Biểu thức có giới hạn độ dài ~99–199 byte nội bộ (tùy mẫu hàm 1-byte hay 2-byte trên ClassWiz EX); khi gần đầy (còn ≤10 byte), con trỏ đổi hình dạng cảnh báo (`■` thay vì `|`).

### 1.2 Chế độ `LineI` (Linear Display — 1D)
- Tất cả phân số và hàm nhập trên 1 dòng:
  - Phân số dùng ký hiệu `┘` (ví dụ `2┘3`, hỗn số `1┘2┘3`).
  - Các hàm nhận dấu ngoặc và dấu phẩy `,` ngăn cách tham số: `∫(f(x), a, b, tol)`, `d/dx(f(x), a, tol)`, `Σ(f(x), a, b)`, `∏(f(x), a, b)`, `log(a, b)`.
- **Chế độ chèn / ghi đè (`INS`)**:
  - Mặc định là chế độ Chèn (Insert), con trỏ dạng thanh dọc **`|`**.
  - Nhấn `SHIFT` + `DEL` (`INS`) để chuyển sang Ghi đè (Overwrite), con trỏ dạng gạch dưới **`_`**.
- **Lưu ý đặc biệt**: Chỉ `LineI` mới cho phép truyền tham số dung sai `tol` tùy chọn cho `∫` và `d/dx`!

### 1.3 Giản lược dấu đóng ngoặc
- Mọi dấu `)` chưa đóng ở cuối biểu thức sẽ được máy **tự động đóng ngầm** ngay trước khi nhấn `=` hoặc trước dấu `:` trong đa câu lệnh.
- Ví dụ: `sin(30` → hợp lệ, hiểu là `sin(30)`.
- Tuy nhiên, thừa dấu `)` không có `(` tương ứng sẽ gây **`Syntax ERROR`**.

---

## 2. Quy tắc Hiển thị Kết quả (Output Formatting Engine)

### 2.1 Dạng số vô tỷ & Chính xác (`MathI/MathO`)
Khi chọn `MathI/MathO` và nhấn `=` (không phải `SHIFT`+`=`):
1. **Số hữu tỷ (Phân số / Hỗn số)**:
   - Tự động rút gọn bằng `GCD`.
   - Điều kiện hiển thị dạng phân số/hỗn số: tổng số ký tự của dạng hỗn số/phân số (bao gồm phần nguyên, tử số, mẫu số và các dấu phân tách) **`≤ 10` ký tự**. Vượt quá 10 → tự động chuyển sang số thập phân.
   - Tôn trọng `SETUP → Fraction Result` (`d/c` hoặc `ab/c`).
2. **Dạng chứa căn bậc hai (`√`)**:
   - Hỗ trợ dạng chuẩn hóa tối đa 2 hạng tử căn thức hoặc tỷ số của chúng:
     - `± a√b / c`
     - `(a√b ± c√d) / e` (với số hạng không quá phức tạp và mẫu/hệ số trong giới hạn nội bộ, ví dụ `sin(15°) = (√6 − √2)/4`, `√2 + √8 = 3√2`, `1/(√3 − √2) = √3 + √2`).
   - Giới hạn độ lớn: kết quả rút gọn vượt quá giới hạn hệ số/căn thức nội bộ (ví dụ căn thức lồng phức tạp hoặc tích có số dưới dấu căn quá lớn) sẽ tự chuyển sang số thập phân.
3. **Dạng chứa `π`**:
   - Hỗ trợ dạng `nπ` (`n` nguyên) và `(d/c)π` hoặc `(a b/c)π` (theo cài đặt phân số).
   - **Điều kiện miền giá trị**: **`|x| < 10⁶`** (theo đặc tả chính thức của CASIO fx-580VN X). Ngoài phạm vi này tự chuyển sang số thập phân.
   - Áp dụng cho phép tính có `π` cũng như hàm lượng giác ngược tại góc đặc biệt khi đang ở `Radian` (vd `sin⁻¹(0.5) = π/6`).

### 2.2 Chu trình chuyển đổi `S⇔D` và `a b/c ⇔ d/c`
- Nhấn **`SHIFT` + `=` (`≈`)**: Ép kết quả xuất thẳng ra số thập phân ngay cả ở `MathI/MathO`.
- Nhấn **`S⇔D`**:
  - Nếu có dạng chính xác (`d/c`, `√`, `π`) và `Recurring Dec: Off`: luân phiên `Exact ⇔ Decimal`.
  - Nếu là phân số tuần hoàn và `Recurring Dec: On`: luân phiên **`Fraction → Recurring Decimal → Decimal → Fraction`**.
  - Nếu kết quả là số thập phân hữu hạn đổi được sang phân số (tổng ký tự `≤ 10`): `Decimal ⇔ Fraction`.
- Nhấn **`SHIFT` + `S⇔D`** (`a b/c ⇔ d/c`): Chuyển trực tiếp giữa hỗn số và phân số thường khi `|giá trị| > 1` và không nguyên.

### 2.3 Định dạng số (`Fix` / `Sci` / `Norm 1` / `Norm 2`)

Giả sử giá trị nội bộ 15 chữ số là `v`:

| Chế độ | Quy tắc định dạng hiển thị | Ví dụ |
| ------ | -------------------------- | ----- |
| **`Fix n`** (`0..9`) | Làm tròn nửa-lên (round half away from zero) đến đúng `n` chữ số sau dấu thập phân. Nếu `|v| ≥ 10¹⁰` hoặc vượt 10 chữ số màn hình, tự chuyển dạng `×10^k` | `100/7` → `14.286` (`Fix 3`), `14.29` (`Fix 2`) |
| **`Sci n`** (`1..9`, `0` = 10) | Biểu diễn `m × 10^e` với `1 ≤ |m| < 10` và đúng `n` chữ số có nghĩa (nếu `n = 0` hiển thị 10 chữ số có nghĩa) | `1/7` → `1.4286×10⁻¹` (`Sci 5`), `1.429×10⁻¹` (`Sci 4`) |
| **`Norm 1`** ◆ | Hiển thị bình thường (tối đa 10 chữ số có nghĩa, cắt số 0 vô nghĩa cuối) khi `10⁻² ≤ |v| < 10¹⁰` (hoặc `v = 0`); ngoài khoảng đó dùng dạng khoa học `×10^e` | `1/200` → `5×10⁻³` |
| **`Norm 2`** | Hiển thị bình thường khi `10⁻⁹ ≤ |v| < 10¹⁰` (hoặc `v = 0`); ngoài khoảng đó dùng dạng khoa học `×10^e` | `1/200` → `0.005` |

> **Lưu ý quan trọng**: `Fix`/`Sci` **chỉ ảnh hưởng đến hiển thị**, giá trị lưu trong `Ans` và dùng cho phép tính tiếp theo vẫn giữ nguyên độ chính xác nội bộ 15 chữ số — trừ khi người dùng gọi tường minh hàm **`Rnd(...)`**.

### 2.4 Ký pháp kỹ thuật (`ENG`) & Ký hiệu kỹ thuật (`Engineer Symbol`)
- Nhấn `ENG`: tăng bậc `10^{3k}` lên 3 đơn vị (dịch dấu thập phân sang trái 3 chữ số).
- Nhấn `SHIFT` + `ENG` (`←`): giảm bậc `10^{3k}` xuống 3 đơn vị (chỉ ngoài chế độ `Complex`).
- **11 tiền tố SI** (khi `Engineer Symbol: On` hoặc nhập qua `OPTN → Engineer Symbol`):

| Ký hiệu | Tên | Bội số | Ký hiệu | Tên | Bội số |
| :-----: | --- | :----: | :-----: | --- | :----: |
| `f` | femto | `10⁻¹⁵` | `k` | kilo | `10³` |
| `p` | pico | `10⁻¹²` | `M` | mega | `10⁶` |
| `n` | nano | `10⁻⁹` | `G` | giga | `10⁹` |
| `μ` | micro | `10⁻⁶` | `T` | tera | `10¹²` |
| `m` | milli | `10⁻³` | `P` | peta | `10¹⁵` |
| | | | `E` | exa | `10¹⁸` |

- Độ ưu tiên của ký hiệu kỹ thuật: **Mức 3** (gắn chặt vào số đứng ngay trước nó, ví dụ `5k` = `5000`, `1/2k` = `1/(2000) = 500μ`).

---

## 3. Lịch sử, Đa câu lệnh & Tính toán liên tục

- **Lịch sử tính toán (Calculation History)**: Lưu các cặp `(expression, result)` trong phiên của chế độ `Calculate` / `Complex` / `Base-N`. Duyệt bằng `▲` / `▼`. Bị xóa khi đổi chế độ, tắt nguồn, hoặc nhấn `RESET`.
- **Hiển thị lại (Replay)**: Ngay sau khi có kết quả, nhấn `◀` (đưa con trỏ về cuối biểu thức) hoặc `▶` (đưa con trỏ về đầu biểu thức) để sửa nhanh.
- **Tính toán liên tục**: Sau khi ra kết quả, nhấn ngay toán tử hai ngôi (`+`, `−`, `×`, `÷`, `x^■`, `nPr`, `nCr`, `÷R`) hoặc toán tử hậu tố (`x²`, `x³`, `x⁻¹`, `x!`) → máy tự động chèn `Ans` ở đầu.
- **Đa câu lệnh (`:`)**: Nhập `expr₁ : expr₂ : ... : exprₙ`. Khi nhấn `=`, tính `expr₁`, cập nhật `Ans`/`PreAns`, hiển thị kết quả kèm chỉ báo **`Disp`**; nhấn `=` tiếp cho đến câu lệnh cuối cùng.

---

## 4. Kiến trúc Bộ nhớ (Memory Architecture)

| Tên | Kiểu giá trị | Khởi tạo mặc định | Hành vi cập nhật & ghi chú |
| --- | ------------ | :---------------: | -------------------------- |
| **`Ans`** | Số thực / Số phức / Số nguyên Base-N | `0` | Tự động cập nhật mỗi khi nhấn `=` thành công (không cập nhật nếu lỗi). Trong `Matrix`/`Vector` dùng `MatAns`/`VctAns` riêng |
| **`PreAns`** | Số thực *(chỉ Calculate)* | `0` | Nhận giá trị cũ của `Ans` ngay trước khi `Ans` được cập nhật bởi phép tính mới. Không hỗ trợ trong `Complex`/`Base-N`/`Matrix`/`Vector` |
| **`A, B, C, D, E, F, x, y, z`** | 9 biến số thực/phức | `0` | Gán bằng `<biểu thức> → STO → <phím biến>` (không cần nhấn `=` sau `STO`). Phép `STO` đồng thời cập nhật `Ans`! Phép `Pol(x,y)`/`Rec(r,θ)` tự động ghi đè hai biến `x` và `y` |
| **`M`** | Bộ nhớ độc lập | `0` | `M+`: tính biểu thức rồi cộng vào `M`; `SHIFT+M+` (`M−`): trừ khỏi `M`. Khi `M ≠ 0`, bật chỉ báo `M`. Để xóa riêng `M`: `0 → STO → M` |
| **`RECALL` (Variable List)** | Chế độ xem | — | Nhấn `SHIFT` + `STO` (`RECALL`) để mở màn hình liệt kê đồng thời giá trị hiện tại của `A, B, C, D, E, F, x, y, z, M` |
