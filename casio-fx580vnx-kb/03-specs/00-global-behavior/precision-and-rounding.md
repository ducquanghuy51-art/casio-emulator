# Hành vi Toàn cục: Độ chính xác Nội bộ, Thứ tự Ưu tiên, Ngăn xếp & Làm tròn

> Trạng thái xác thực: `VERIFIED_OFFICIAL` (đối chiếu trực tiếp trang Thông tin kỹ thuật chính thức Casio fx-580VN X).

## 1. Mô hình Số học Thập phân Nội bộ

| Thông số | Giá trị chính thức | Trạng thái |
| -------- | ------------------ | ---------- |
| Miền tính toán | `±1 × 10⁻⁹⁹` đến `±9.999999999 × 10⁹⁹` hoặc `0` | `VERIFIED_OFFICIAL` |
| Số chữ số nội bộ | **15 chữ số** thập phân có nghĩa | `VERIFIED_OFFICIAL` |
| Số chữ số hiển thị | **10 chữ số định trị + 2 chữ số mũ** (`10 + 2`) | `VERIFIED_OFFICIAL` |
| Underflow (`|x| < 10⁻⁹⁹`) | Đưa về `0` (không báo lỗi) | `VERIFIED_OFFICIAL` |
| Overflow (`|x| ≥ 10¹⁰⁰`) | Báo **`Math ERROR`** | `VERIFIED_OFFICIAL` |
| Độ chính xác chuẩn | `±1` ở chữ số thứ 10 cho phép tính đơn; tích lũy trong phép tính nối tiếp | `VERIFIED_OFFICIAL` |

## 2. Thứ tự Ưu tiên Phép tính Chính thức (13 Mức)

Cùng mức ưu tiên thực hiện từ trái sang phải (trừ dấu âm tiền tố và lũy thừa theo khuôn mẫu).

| Mức | Phép toán / Ký hiệu | Ví dụ chuẩn hóa |
| :-: | ------------------- | --------------- |
| 1 | Biểu thức trong ngoặc đơn `(...)` | `(2 + 3) × 4 = 20` |
| 2 | Hàm có dấu ngoặc mở: `sin(`, `cos(`, `log(`, `ln(`, `Abs(`, `Pol(`, `Det(`, `Not(`, `Neg(`... | `sin(30) = 0.5` |
| 3 | Hàm hậu tố (`x²`, `x³`, `x⁻¹`, `x!`, `°′″`, `°`, `r`, `g`, `%`, `▶r∠θ`, `▶a+bi`), **ký hiệu kỹ thuật** (`f..E`), **lũy thừa** (`x^■`), **căn** (`■√□`) | `-2² = -4` *(cao hơn dấu âm mức 5!)* |
| 4 | Phân số (`■/□`, `a┘b`) | `1/2 + 1/3 = 5/6` |
| 5 | Dấu âm đơn ngôi `(-)`, tiền tố cơ số Base-N (`d`, `h`, `b`, `o`) | `-3² = -9`; `(-3)² = 9` |
| 6 | Lệnh chuyển đổi đơn vị (`cm▸in`, `°C▸°F`...), ước lượng thống kê (`x̂`, `ŷ`, `x̂₁`, `x̂₂`) | `-40 °C▸°F = -40` |
| 7 | **Phép nhân ngầm** (bỏ dấu `×`: `2π`, `2(1+2)`, `2sin(30)`, `2A`) | **`6 ÷ 2(1 + 2) = 1`** |
| 8 | Hoán vị (`nPr`), Tổ hợp (`nCr`), Ký hiệu cực số phức (`∠`) | `2∠30 × 3∠60 = 6∠90` |
| 9 | Tích vô hướng vectơ (`•`) | `VctA • VctB` |
| 10 | Nhân tường minh (`×`), Chia (`÷`), Chia có dư (`÷R`), Tích có hướng (`×`) | `6 ÷ 2 × (1 + 2) = 9` |
| 11 | Cộng (`+`), Trừ (`−`) | `2 + 3 × 4 = 14` |
| 12 | Toán tử logic `and` (Base-N) | `1010 or 1100 and 0101 = 1110` |
| 13 | Toán tử logic `or`, `xor`, `xnor` (Base-N) | Trái sang phải |

> **Lưu ý đặc biệt cho `×10^x`:** Ký hiệu `×10^x` gắn vào literal số (`1 ÷ 2×10^3 = 0.0005`).

## 3. Giới hạn Ngăn xếp (Stack Limits)

| Ngăn xếp | Số mức | Ghi chú theo chế độ |
| -------- | :----: | ------------------- |
| Ngăn xếp số (Numeric) | **10** | Trong `MODE_2_COMPLEX`, mỗi giá trị dùng **2 mức** → hiệu dụng còn **5 mức** |
| Ngăn xếp lệnh (Command) | **24** | Vượt quá → **`Stack ERROR`** |
| Ngăn xếp ma trận (Matrix) | **3** | Riêng cho `MODE_4_MATRIX`; bình phương/lập phương/nghịch đảo/chuyển vị chiếm 1 mức |
| Ngăn xếp vectơ (Vector) | **5** | Riêng cho `MODE_5_VECTOR` |

## 4. Định dạng Làm tròn Hiển thị (`Fix` / `Sci` / `Norm`) & Hàm `Rnd`

- **`Fix n` (`0..9`)**: Làm tròn hiển thị đúng `n` chữ số sau dấu thập phân (`100÷7 → 14.286` ở `Fix 3`).
- **`Sci n` (`1..9`; `0` = 10)**: Hiển thị `n` chữ số có nghĩa ở dạng `m × 10^e` (`1÷7 → 1.4286×10⁻¹` ở `Sci 5`).
- **`Norm 1` ◆**: Dạng mũ khi `|x| < 10⁻²` hoặc `|x| ≥ 10¹⁰` (`1÷200 → 5×10⁻³`).
- **`Norm 2`**: Dạng mũ khi `|x| < 10⁻⁹` hoặc `|x| ≥ 10¹⁰` (`1÷200 → 0.005`).
- **Hàm `Rnd(x)` (`[SHIFT] [0]`)**: Khác với `Fix`/`Sci` chỉ đổi hiển thị, `Rnd(x)` **làm tròn trực tiếp giá trị nội bộ** theo cài đặt `Fix`/`Sci` đang bật (hoặc về 10 chữ số có nghĩa nếu đang ở `Norm`).
