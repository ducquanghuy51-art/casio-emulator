# 04. Tính toán Cơ bản, Số học & Số học Rời rạc

Áp dụng chính trong chế độ `1: Calculate` (một số hàm khả dụng thêm ở `Complex`, `Table`, `Verify`, v.v.).

## 1. Phân số & Hỗn số

- **Nhập liệu**:
  - Phân số thường: `■/□` (mẫu `MathI`) hoặc `a ┘ b` (`LineI`).
  - Hỗn số: `SHIFT` + `■/□` (`■ □/□` trong `MathI`, `a ┘ b ┘ c` trong `LineI`).
- **Rút gọn & giới hạn**:
  - Mẫu số bằng `0` → **`Math ERROR`**.
  - Kết quả phân số tự động rút gọn về dạng tối giản với mẫu dương (`−2/4 → −1/2`).
  - **Giới hạn 10 ký tự**: Nếu tổng số ký tự của dạng phân số/hỗn số (gồm phần nguyên, tử, mẫu và các ký hiệu phân tách) `> 10`, kết quả tự động xuất dạng thập phân và `S⇔D` sẽ không chuyển được về hỗn số.
  - Phép tính trộn phân số với số thập phân: nếu số thập phân biểu diễn được chính xác dưới dạng phân số ngắn thì máy vẫn có thể rút gọn về phân số; nếu vượt giới hạn sẽ xuất thập phân.

## 2. Số thập phân tuần hoàn (Recurring Decimals)

### Nhập liệu
- Nhấn `ALPHA` + `x²` (`(( ))` — khung chu kỳ tuần hoàn) ngay tại vị trí bắt đầu phần tuần hoàn sau dấu thập phân.
- Ví dụ:
  - `0.(3)` = `1/3`
  - `0.(90)` = `90/99 = 10/11`
  - `1.2(34)` = `(1234 − 12) / 990 = 1222/990 = 611/495`
  - `0.(9)` = `1`
- **Công thức chuyển đổi chính xác** (cho emulator):
  Cho số không âm dạng `I . N (R)` trong đó `N` có `m` chữ số phần thập phân không lặp và `R` có `k ≥ 1` chữ số lặp:
  $$x = I + \frac{N \cdot (10^k - 1) + R}{10^m (10^k - 1)}$$
  Sau đó rút gọn bằng `GCD`.
- Nhập `0.(3) + 0.(45)` → kết quả `26/33` (`MathO`), nhấn `S⇔D` → `0.(78)` (khi `Recurring Dec: On`), nhấn `S⇔D` lần nữa → `0.7878787879`.

### Điều kiện hiển thị kết quả dạng tuần hoàn
Kết quả phân số `p/q` (tối giản) chỉ hiển thị được ở dạng tuần hoàn khi đồng thời thỏa:
1. `SETUP → Recurring Dec` đang là **`On`**.
2. Tổng số chữ số của dạng hỗn số (gồm phần nguyên, tử, mẫu và ký hiệu phân tách) **`≤ 10`**.
3. `q` có ước nguyên tố khác `2` và `5` (tức là số thập phân vô hạn tuần hoàn thực sự).
4. Chuỗi hiển thị (phần nguyên + dấu thập phân + phần không lặp + phần lặp) vừa trong độ rộng hiển thị của dòng kết quả (tối đa khoảng 14 chữ số thập phân hiển thị chu kỳ).

## 3. Phép tính Phần trăm (`%`)

Gọi bằng `SHIFT` + `Ans` (`%`). Độ ưu tiên: **Mức 3** (hậu tố).

| Biểu thức nhập | Diễn giải toán học chính xác trên CASIO fx-580VN X | Ví dụ |
| -------------- | -------------------------------------------------- | ----- |
| `x%` | `x / 100` | `2% = 1/50 = 0.02` |
| `A × B%` | `A × (B / 100)` | `150 × 20% = 30` |
| `A ÷ B%` | `A ÷ (B / 100)` | `660 ÷ 880% = 75` |
| `A + B%` | **`A + A × (B / 100)`** *(tăng thêm `B%` của `A`)* | `2500 + 15% = 2875` |
| `A − B%` | **`A − A × (B / 100)`** *(giảm đi `B%` của `A`)* | `3500 − 25% = 2625` |

> **Cảnh báo quan trọng cho Emulator**: Không được dịch máy móc `A + B%` thành `A + (B/100)`! Trên máy CASIO (cả ES PLUS và ClassWiz), phép cộng/trừ một hạng tử kết thúc bằng `%` cộng/trừ **phần trăm của toán hạng bên trái** (`A × (1 ± B/100)`). Riêng `2500 + (15%)` có ngoặc thì `15%` được tính độc lập thành `0.15` → `2500.15`.

## 4. Hệ lục thập phân (Độ, Phút, Giây — `° ′ ″`)

- **Nhập liệu**: Nhấn `°′″` sau mỗi thành phần: `a ° b ′ c ″` (nếu bỏ qua giây thì `a° b′`; nếu bỏ qua phút thì `a° 0′ c″`).
- **Quy đổi giá trị**:
  $$\text{val} = \text{sign}(a)\left(|a| + \frac{b}{60} + \frac{c}{3600}\right)$$
  (Nếu `a < 0`, toàn bộ giá trị là âm; `b, c ≥ 0`).
- **Miền đầu vào**: `|a|, b, c < 10¹⁰⁰`, `b, c ≥ 0`.
- **Chuyển đổi kết quả**:
  - Sau khi có kết quả, nhấn `°′″` để chuyển qua lại giữa dạng `d° m′ s″` và số thập phân.
  - Miền chuyển đổi sang lục thập phân: `0°0′0″ ≤ |x| ≤ 9999999°59′59″`. Ngoài miền này giữ nguyên dạng thập phân.
  - Phần giây `s` làm tròn đến **2 chữ số thập phân** (`±0.01″`).

## 5. Phân tích thừa số nguyên tố (`FACT`)

- Gọi bằng `SHIFT` + `°′″` (`FACT`) ngay sau khi có kết quả số nguyên dương `n`.
- **Miền hỗ trợ**: Số nguyên dương `2 ≤ n ≤ 9,999,999,999` (tối đa **10 chữ số**).
- **Quy tắc hiển thị**:
  - Xuất tích các thừa số nguyên tố theo thứ tự tăng dần: `p₁^{e₁} × p₂^{e₂} × ...` (bỏ mũ nếu `eᵢ = 1`).
  - Nếu `n` là số nguyên tố (hoặc `n = 1`, `n ≤ 0`, không nguyên): hiển thị lại chính số đó.
  - **Thừa số nguyên tố lớn**: Trên phần cứng thật, máy thử chia các số nguyên tố đến giới hạn (thường đến `1000` hoặc `√n` trong giới hạn thời gian); nếu phần dư không phân tích tiếp được, máy bọc trong ngoặc đơn `(q)` (vd `1014000017`). Trên emulator hiện đại có thể phân tích đầy đủ 10 chữ số (vì `√10¹⁰ = 10⁵`, chỉ mất `< 1 ms`), nhưng nên ghi chú hành vi `(q)` nếu muốn mô phỏng sát phần cứng 100%.
- Nhấn `FACT` lần nữa hoặc `S⇔D` để quay lại dạng số nguyên ban đầu.

## 6. Phép chia có dư (`÷R`)

- Gọi bằng `ALPHA` + `■/□` (`÷R`). Độ ưu tiên: **Mức 10** (ngang hàng với `×`, `÷`).
- Cú pháp: `a ÷R b` (chỉ được dùng **một** phép `÷R` ở cấp ngoài cùng, không kết hợp phức tạp hoặc lồng trong `∫`/`d/dx`/`SOLVE`/`Verify`).
- **Điều kiện đầu vào**:
  - `a` và `b` phải là số nguyên dương (hoặc nguyên không âm với `a ≥ 0`, `b > 0`, `a, b < 10¹⁰`; trên fx-580VN X: `b = 0` → `Math ERROR`, số âm hoặc không nguyên → `Math ERROR` hoặc `Argument ERROR` — cụ thể theo tài liệu: chỉ dùng cho số nguyên dương, nếu thương/dư không nguyên hoặc vượt 10 chữ số sẽ chuyển về phép chia thường hoặc báo lỗi).
  - Kết quả hiển thị: `Q, R=r` với `a = b·Q + r`, `0 ≤ r < b`.
  - **Cập nhật `Ans`**: Chỉ lưu giá trị **thương `Q`** vào `Ans`!

## 7. Giai thừa, Hoán vị, Tổ hợp & Giá trị tuyệt đối

| Hàm | Cách gọi | Công thức & Miền xác định |
| --- | -------- | ------------------------- |
| `x⁻¹` | `x⁻¹` | `1 / x`; `|x| < 10¹⁰⁰`, `x ≠ 0` |
| `x!` | `SHIFT`+`x⁻¹` | `x!`; số nguyên `0 ≤ x ≤ 69` (`0! = 1`; `70! ≥ 10¹⁰⁰` → `Math ERROR`; số âm hoặc không nguyên → `Math ERROR`) |
| `Abs(x)` | `SHIFT`+`(` | `|x|` (thực) hoặc `√(a² + b²)` (phức) |
| `nPr` | `SHIFT`+`×` | `n! / (n − r)!`; `n, r` nguyên, `0 ≤ r ≤ n < 10¹⁰`, kết quả `< 10¹⁰⁰` |
| `nCr` | `SHIFT`+`÷` | `n! / (r!(n − r)!)`; `n, r` nguyên, `0 ≤ r ≤ n < 10¹⁰`, và `n!/r! < 10¹⁰⁰` hoặc `n!/(n−r)! < 10¹⁰⁰` |

## 8. Số học rời rạc & Hàm làm tròn

| Hàm | Cách gọi | Đặc tả chính xác |
| --- | -------- | ---------------- |
| `GCD(a, b)` | `ALPHA`+`×` | Ước chung lớn nhất không âm; `a, b` nguyên, `|a|, |b| < 10¹⁰`; `GCD(0, 0) = 0`, `GCD(a, 0) = |a|`, `GCD(-12, 18) = 6` |
| `LCM(a, b)` | `ALPHA`+`÷` | Bội chung nhỏ nhất; `a, b` nguyên, `0 ≤ a, b < 10¹⁰` (số âm → `Math ERROR`); `LCM(a, 0) = 0`; nếu kết quả `≥ 10¹⁰` → `Math ERROR` |
| `Int(x)` | `ALPHA`+`+` | Cắt bỏ phần thập phân về phía `0` (`trunc(x)`): `Int(3.7) = 3`, **`Int(-3.7) = -3`** |
| `Intg(x)` | `ALPHA`+`−` | Số nguyên lớn nhất `≤ x` (`floor(x)`): `Intg(3.7) = 3`, **`Intg(-3.7) = -4`** |
| `Rnd(x)` | `SHIFT`+`0` | Làm tròn **thực sự** giá trị nội bộ của `x` theo thiết lập `Number Format` hiện tại: <br>• `Fix n`: làm tròn đến `n` chữ số thập phân.<br>• `Sci n`: làm tròn đến `n` chữ số có nghĩa.<br>• `Norm 1/2`: làm tròn đến **10 chữ số có nghĩa** (cắt 5 chữ số bảo vệ nội bộ!). |

## 9. Sinh số ngẫu nhiên

| Hàm | Cách gọi | Đặc tả chính xác |
| --- | -------- | ---------------- |
| `Ran#` | `SHIFT`+`.` | Trả về số thực giả ngẫu nhiên dạng 3 chữ số thập phân trong `[0.000, 0.999]` (tức là `k / 1000` với `k ∈ {0..999}` đều nhau) |
| `RanInt#(a, b)` | `ALPHA`+`.` | Trả về số nguyên giả ngẫu nhiên phân phối đều trong đoạn đóng `[a, b]`. Điều kiện: `a, b` nguyên, **`a < b`** (nếu `a ≥ b` → `Argument ERROR`), `|a|, |b| < 10¹⁰`, `b − a < 10¹⁰` |
