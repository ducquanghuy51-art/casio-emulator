# 12. Đặc tả Kỹ thuật, Thứ tự Ưu tiên, Ngăn xếp & Thông báo Lỗi

## 1. Thứ tự ưu tiên phép tính (Order of Operations)

Từ cao xuống thấp:

| Mức | Phép toán |
| :-: | --------- |
| `1` | Biểu thức trong ngoặc `(...)` |
| `2` | Hàm có dấu ngoặc đi kèm (`sin(`, `cos(`, `log(`, `Pol(`, `Det(`, `Abs(`, ...) |
| `3` | Hàm đứng sau đối số (`x²`, `x³`, `x⁻¹`, `x!`, `°′″`, `%`, `▶r∠θ`, `▶a+bi`) |
| `4` | Lũy thừa (`^`), căn bậc `n` (`■√□`) |
| `5` | Phân số (`■/□`) |
| `6` | Dấu âm đơn ngôi (`−`), ký pháp tiền tố cơ số trong Base-N (`d`, `h`, `b`, `o`) |
| `7` | Phép toán thống kê ước lượng (`x̂`, `ŷ`, `x̂₁`, `x̂₂`) |
| `8` | Nhân ngầm (Implied multiplication) không có dấu `×` (`2π`, `2(3)`, `2sin(30)`, `2A`) |
| `9` | Hoán vị (`nPr`), Tổ hợp (`nCr`), Tích có hướng véc-tơ |
| `10` | Tích vô hướng véc-tơ (`•`) |
| `11` | Phép nhân (`×`), phép chia (`÷`) |
| `12` | Phép cộng (`+`), phép trừ (`−`) |
| `13` | Phép toán logic `and` (Base-N) |
| `14` | Phép toán logic `or`, `xor`, `xnor` (Base-N) |

*(Lưu ý: Trên ClassWiz, `6÷2(1+2)` thực hiện nhân ngầm `2(1+2)` trước `÷`, cho kết quả `1`. Các phép cùng mức thực hiện từ trái sang phải, riêng lũy thừa `2^3^2` được xử lý từ phải sang trái `2^(3^2)` tùy cú pháp khung nhập.)*

## 2. Giới hạn ngăn xếp (Stack Limits)

Mỗi biểu thức được đánh giá qua hai ngăn xếp:
- **Ngăn xếp số (Numeric stack)**: tối đa **10 mức**.
- **Ngăn xếp lệnh/toán tử (Command stack)**: tối đa **24 mức**.
- **Ngăn xếp ma trận/véc-tơ (Matrix/Vector stack)**: giới hạn riêng tùy số phần tử (vượt quá gây `Stack ERROR`).

## 3. Miền tính toán & Độ chính xác

| Thông số | Giá trị |
| -------- | ------- |
| Độ chính xác tính toán nội bộ | **15 chữ số** có nghĩa |
| Số chữ số hiển thị | **10 chữ số** phần định trị + **2 chữ số** số mũ (`10 + 2`) |
| Miền giá trị số thực | `±1 × 10⁻⁹⁹` đến `±9.999999999 × 10⁹⁹`, và `0` |
| Sai số thường gặp | `±1` ở chữ số thứ 10 (cho phép tính đơn giản), `±1` ở chữ số mũ với hiển thị mũ |

### Miền đầu vào một số hàm chính
| Hàm | Miền đầu vào |
| --- | ------------ |
| `sin`, `cos` | `|x| < 9 × 10⁹°` (DEG) / `|x| < 157079632.7` (RAD) / `|x| < 1 × 10¹⁰` (GRA) |
| `tan` | Tương tự trên, loại trừ các giá trị làm mẫu số bằng `0` (`90° + k·180°`, ...) |
| `sin⁻¹`, `cos⁻¹` | `|x| ≤ 1` |
| `sinh`, `cosh` | `|x| ≤ 230.2585092` |
| `log`, `ln` | `0 < x ≤ 9.999999999 × 10⁹⁹` |
| `10^x` | `−9.999999999 × 10⁹⁹ ≤ x ≤ 99.99999999` |
| `e^x` | `−9.999999999 × 10⁹⁹ ≤ x ≤ 230.2585092` |
| `√x` | `0 ≤ x < 1 × 10¹⁰⁰` |
| `x!` | Số nguyên `0 ≤ x ≤ 69` |
| `nPr`, `nCr` | Số nguyên `0 ≤ r ≤ n < 1 × 10¹⁰` |

## 4. Toàn bộ thông báo lỗi trên CASIO fx-580VN X

| Thông báo lỗi | Nguyên nhân | Cách xử lý |
| ------------- | ----------- | ---------- |
| **`Math ERROR`** | Kết quả trung gian/cuối vượt `±10¹⁰⁰`, chia cho `0`, đầu vào ngoài miền xác định (vd `√(-1)` ở Calculate, `log(0)`), ma trận suy biến | Kiểm tra biểu thức và miền xác định |
| **`Syntax ERROR`** | Lỗi cú pháp biểu thức (thiếu toán hạng, đặt sai toán tử, thừa/sai ngoặc, ...) | Nhấn `◀`/`▶` để sửa tại vị trí con trỏ |
| **`Stack ERROR`** | Tràn ngăn xếp số (10), ngăn xếp lệnh (24) hoặc ngăn xếp ma trận/véc-tơ | Chia nhỏ biểu thức, lưu kết quả trung gian vào biến |
| **`Argument ERROR`** | Sai số lượng hoặc kiểu đối số truyền vào hàm (vd `Pol(1)`, `RanInt#(5, 2)`) | Kiểm tra cú pháp và thứ tự đối số |
| **`Dimension ERROR`** | *(Matrix / Vector)* Chưa định nghĩa chiều hoặc kích thước không tương thích khi cộng/trừ/nhân/tính `Det` | Định nghĩa lại ma trận/véc-tơ đúng kích thước |
| **`Variable ERROR`** | *(SOLVE)* Biểu thức không chứa biến nào | Bổ sung biến cần giải |
| **`Cannot Solve`** | *(SOLVE)* Thuật toán không hội tụ được nghiệm | Thay đổi giá trị khởi tạo (seed) hoặc biến đổi phương trình |
| **`Range ERROR`** | *(Table)* Kết hợp `Start`, `End`, `Step` tạo ra quá số dòng cho phép (45 hoặc 30) | Tăng `Step` hoặc thu hẹp khoảng `[Start, End]` |
| **`Time Out`** | *(∫ / d/dx)* Không đạt điều kiện hội tụ trong thời gian giới hạn | Tăng giá trị `tol` hoặc chia nhỏ cận tích phân |
| **`Insufficient MEM`** | Không đủ bộ nhớ khả dụng (vd dữ liệu Table/Statistics quá lớn) | Giảm số dòng/cỡ mẫu dữ liệu |

**Thao tác khi gặp lỗi**:
- Nhấn **`◀`** hoặc **`▶`** để quay về màn hình nhập ngay tại vị trí xảy ra lỗi.
- Nhấn **`AC`** để xóa thông báo lỗi và xóa biểu thức hiện tại.
