# 04. Tính toán Cơ bản & Số học

Áp dụng chủ yếu trong phương thức `1: Calculate`.

## 1. Phép toán số học cơ bản

- Cộng `+`, trừ `−`, nhân `×`, chia `÷`, dấu âm đơn ngôi `(-)`.
- Dấu ngoặc `(` `)` lồng nhau (có thể giản lược dấu ngoặc đóng cuối biểu thức trước `=`).
- Nhân ngầm (Implied multiplication): Ví dụ `2π`, `2(3+4)`, `2sin(30)`, `3x`. (Xem thứ tự ưu tiên tại [12-technical-specs-and-errors.md](./12-technical-specs-and-errors.md).)

## 2. Phân số & Hỗn số

- Nhập phân số bằng phím `■/□`.
- Nhập hỗn số bằng phím `SHIFT` + `■/□` (`■ □/□`).
- Giới hạn tổng số ký tự của phân số (tử số + mẫu số + phần nguyên + vạch phân số): tối đa `10` ký tự; vượt quá sẽ tự chuyển sang số thập phân.
- Kết quả phân số tự động rút gọn về dạng tối giản.

## 3. Phần trăm (`%`)

- Nhấn `SHIFT` + `Ans` (`%`).
- Ý nghĩa:
  - `x%` → `x / 100`
  - `A + B%` → `A + A × (B/100)`
  - `A − B%` → `A − A × (B/100)`
  - `A × B%` → `A × (B/100)`
  - `A ÷ B%` → `A ÷ (B/100)`

## 4. Độ, phút, giây (Hệ lục thập phân — Sexagesimal)

- Nhập giá trị bằng phím `°′″` (ví dụ `12° 34′ 56″`).
- Thực hiện cộng, trừ, nhân, chia trực tiếp giữa các giá trị hệ lục thập phân.
- Nhấn `°′″` sau khi có kết quả để chuyển đổi qua lại giữa dạng `d° m′ s″` và số thập phân.

## 5. Phép tính số thập phân tuần hoàn (Recurring Decimal)

- Khi `Recurring Dec: On`:
  - Nhập số thập phân tuần hoàn bằng phím `ALPHA` + `x²` (`0.□`).
  - Ví dụ: `0.(3) = 1/3`, `1.2(34) = 1222/990 = 611/495`.
  - Hỗ trợ chuyển đổi kết quả phân số sang dạng chu kỳ lặp bằng `S⇔D` (khi chu kỳ nằm trong giới hạn hiển thị).

## 6. Nghịch đảo, Giai thừa & Giá trị tuyệt đối

| Phép tính | Phím / Ký hiệu | Miền xác định / Ghi chú |
| --------- | :-------------: | ----------------------- |
| Nghịch đảo | `x⁻¹` | `x ≠ 0` |
| Giai thừa | `SHIFT` + `x⁻¹` (`x!`) | Số nguyên `0 ≤ x ≤ 69` |
| Giá trị tuyệt đối | `SHIFT` + `(` (`Abs`) | Hỗ trợ cả số thực và số phức (mô-đun) |

## 7. Phân tích thừa số nguyên tố (`FACT`)

- Sau khi tính ra một số nguyên dương tối đa 10 chữ số, nhấn `SHIFT` + `°′″` (`FACT`).
- Ví dụ: `1014 =` → `FACT` → `2 × 3 × 13²`.
- Nếu có thừa số nguyên tố quá lớn không thể phân tích trong thời gian/giới hạn cho phép, máy sẽ bọc thừa số đó trong ngoặc đơn `(…)`.

## 8. Phép chia có dư (`÷R`)

- Nhấn `ALPHA` + `■/□` (`÷R`).
- Cú pháp: `<Số bị chia> ÷R <Số chia>`.
- Trả về thương và số dư (ví dụ `17 ÷R 5` → `3, R=2`).
- Hỗ trợ chỉ trong chế độ `Calculate` với toán hạng phù hợp.

## 9. Hoán vị (`nPr`) & Tổ hợp (`nCr`)

- `nPr`: `SHIFT` + `×` — số chỉnh hợp chập `r` của `n` phần tử.
- `nCr`: `SHIFT` + `÷` — số tổ hợp chập `r` của `n` phần tử.
- Điều kiện: `n, r` là số nguyên, `0 ≤ r ≤ n < 10¹⁰`.

## 10. Số học rời rạc & Làm tròn

| Hàm | Cách gọi | Mô tả |
| --- | -------- | ----- |
| `GCD(a, b)` | `ALPHA` + `×` | Ước chung lớn nhất của hai số nguyên |
| `LCM(a, b)` | `ALPHA` + `÷` | Bội chung nhỏ nhất của hai số nguyên |
| `Int(x)` | `ALPHA` + `+` | Phần nguyên cắt bỏ phần thập phân (hướng về 0) |
| `Intg(x)` | `ALPHA` + `−` | Số nguyên lớn nhất không vượt quá `x` (hàm sàn `⌊x⌋`) |
| `Rnd(x)` | `SHIFT` + `0` | Làm tròn `x` theo thiết lập `Fix` / `Sci` / `Norm` hiện tại |

## 11. Số ngẫu nhiên

| Hàm | Cách gọi | Kết quả |
| --- | -------- | ------- |
| `Ran#` | `SHIFT` + `.` | Số thực giả ngẫu nhiên trong khoảng `[0.000, 0.999]` |
| `RanInt#(a, b)` | `ALPHA` + `.` | Số nguyên giả ngẫu nhiên trong đoạn `[a, b]` (`a, b` nguyên, `a < b`, `|a|, |b| < 10¹⁰`) |
