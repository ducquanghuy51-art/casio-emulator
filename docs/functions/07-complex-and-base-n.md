# 07. Chế độ `2: Complex` (Số phức) & `3: Base-N` (Cơ số n)

## 1. Phương thức `2: Complex` (Số phức)

- Chỉ báo trạng thái: **`i`** (khi `SETUP → Complex: a+bi`) hoặc **`∠`** (khi `SETUP → Complex: r∠θ`).
- **Giới hạn ngăn xếp (Stack)**: Mỗi toán hạng (dù thực hay phức) tiêu tốn **2 mức** trên ngăn xếp số 10 mức → độ sâu hiệu dụng còn **5 mức**!

### 1.1 Nhập số phức & Độ ưu tiên
- Đơn vị ảo **`i`**: nhấn trực tiếp phím **`ENG`**.
- Ký hiệu cực **`∠`**: nhấn **`SHIFT` + `ENG`**. Độ ưu tiên của `∠` là **Mức 8** (cùng mức `nPr`/`nCr`, cao hơn `×`/`÷` Mức 10, nhưng thấp hơn nhân ngầm Mức 7 — ví dụ `2∠30 × 3∠60 = 6∠90`).
- Tham số góc `θ` tuân theo `SETUP → Angle Unit` (`Deg`/`Rad`/`Gra`). Có thể ép đơn vị góc từng giá trị bằng `°`, `r`, `g`.

### 1.2 Menu `OPTN` trong `Complex`

| Trang | Phím | Lệnh | Định nghĩa toán học |
| :---: | :--: | ---- | ------------------- |
| 1 | `1` | `Argument` (`Arg(`) | `atan2(b, a)` trong miền chính `(−180°, 180°]` (hoặc `(−π, π]`, `(−200g, 200g]`). `Arg(0) → Math ERROR` |
| 1 | `2` | `Conjugate` (`Conjg(`) | `Conjg(a + bi) = a − bi` |
| 1 | `3` | `Real Part` (`ReP(`) | `ReP(a + bi) = a` |
| 1 | `4` | `Imaginary Part` (`ImP(`) | `ImP(a + bi) = b` |
| 2 | `1` | `▶r∠θ` | Hậu tố (Mức 3) — ép hiển thị kết quả của phép tính này dưới dạng tọa độ cực `r∠θ` |
| 2 | `2` | `▶a+bi` | Hậu tố (Mức 3) — ép hiển thị kết quả dưới dạng đại số `a+bi` |

### 1.3 Phép toán hỗ trợ & hạn chế quan trọng
- **Hỗ trợ**:
  - `+`, `−`, `×`, `÷` trên `ℂ`.
  - Lũy thừa nguyên: `z²`, `z³`, `z⁻¹`. (Lưu ý: **`z^n` với `n` không thuộc `{−1, 2, 3}` hoặc `z` phức mũ tùy ý → `Math ERROR` trên fx-580VN X!** Ví dụ `(1+i)^4 → Math ERROR`, trong khi `(1+i)² = 2i`, `(1+i)³ = -2+2i` hợp lệ!)
  - `Abs(a + bi) = √(a² + b²)` (trả về số thực không âm; hỗ trợ dạng căn thức `√` trong `MathO`, vd `Abs(1+i) = √2`).
  - `CALC`, `STO` (các biến `A–F, x, y, z, M` và `Ans` lưu được cả số phức!).
  - Dạng phân số/căn thức cho phần thực và phần ảo trong `MathO` (vd `1/(1+i) = 1/2 − 1/2 i`, `√2 ∠ 45° = 1 + i`).
- **Không hỗ trợ / gây `Math ERROR`**:
  - `√(−1)` trong `Complex`? **Hợp lệ**: `√(−1) = i`, `√(−4) = 2i` (căn bậc hai của số thực âm trả về số thuần ảo; nhưng căn bậc hai của số phức có phần ảo khác 0 như `√(i)` → **`Math ERROR`**!).
  - Hàm siêu việt trên số phức có phần ảo khác 0 (`sin(i)`, `e^i`, `ln(i)`, `log(i)`) → `Math ERROR`.
  - `∫`, `d/dx`, `Σ`, `∏`, `SOLVE`, `Pol`, `Rec`, `÷R`, `FACT`, `PreAns`, `nPr`, `nCr`, `GCD`, `LCM`, `Ran#`.

---

## 2. Phương thức `3: Base-N` (Tính toán Cơ số n)

- Chỉ báo cơ số ở góc dưới/trên: **`Dec`**, **`Hex`**, **`Bin`**, **`Oct`**.
- Biểu diễn nội bộ: **Số nguyên có dấu 32-bit bù 2 (`int32`)**.

### 2.1 Chuyển đổi cơ số & nhập liệu

| Phím | Hệ cơ số | Chữ số hợp lệ | Miền giá trị hợp lệ (32-bit bù 2) |
| :--: | -------- | -------------- | --------------------------------- |
| `x²` (`DEC`) | Thập phân (10) | `0–9` | `-2,147,483,648` đến `2,147,483,647` |
| `x^■` (`HEX`) | Thập lục phân (16) | `0–9`, `A–F` *(nhấn trực tiếp phím `(-), °′″, x⁻¹, sin, cos, tan`)* | `80000000` (âm) .. `FFFFFFFF` (`-1`), `0` .. `7FFFFFFF` (dương) |
| `log_■` (`BIN`) | Nhị phân (2) | `0`, `1` | `1000...0000` (32 bit) .. `1111...1111` (`-1`), `0` .. `0111...1111` |
| `ln` (`OCT`) | Bát phân (8) | `0–7` | `20000000000` .. `37777777777` (`-1`), `0` .. `17777777777` |

- Nhấn phím cơ số khác **sau khi có kết quả**: chuyển đổi ngay lập tức kết quả đang hiển thị sang cơ số mới.
- **Hiển thị `BIN` 32-bit**: Màn hình chia 32 bit thành 2 dòng × 4 nhóm 4 bit (hoặc 16 bit mỗi dòng) để dễ đọc.

### 2.2 Menu `OPTN` trong `Base-N`

| Trang | Phím | Lệnh | Độ ưu tiên | Mô tả |
| :---: | :--: | ---- | :--------: | ----- |
| 1 | `1` | `Neg(` | Mức 2 | Số đối bù 2: `(-x) mod 2³²` (`~x + 1`). Lưu ý: `Neg(-2147483648)` tràn dấu → `Math ERROR` ở DEC hoặc `80000000` ở HEX/BIN/OCT |
| 1 | `2` | `Not(` | Mức 2 | Phủ định từng bit (bù 1): `~x` (`Not(0) = -1 = FFFFFFFF`) |
| 1 | `3` | `and` | Mức 12 | Bitwise AND (`x & y`) |
| 1 | `4` | `or` | Mức 13 | Bitwise OR (`x | y`) |
| 2 | `1` | `xor` | Mức 13 | Bitwise XOR (`x ^ y`) |
| 2 | `2` | `xnor` | Mức 13 | Bitwise XNOR (`~(x ^ y)`) |
| 2 | `3` | `d` | Mức 5 | Tiền tố ép toán hạng tiếp theo hiểu theo hệ `DEC` |
| 2 | `4` | `h` | Mức 5 | Tiền tố ép toán hạng tiếp theo hiểu theo hệ `HEX` |
| 3 | `1` | `b` | Mức 5 | Tiền tố ép toán hạng tiếp theo hiểu theo hệ `BIN` |
| 3 | `2` | `o` | Mức 5 | Tiền tố ép toán hạng tiếp theo hiểu theo hệ `OCT` |

### 2.3 Quy tắc số học & tràn số trên `Base-N`
- **Phép chia**: Chia nguyên **cắt về phía 0** (`trunc(a / b)`): `7 ÷ 2 = 3`, `-7 ÷ 2 = -3`; chia cho `0` → **`Math ERROR`**.
- **Số âm**: Phím `(-)` chỉ dùng được trực tiếp ở hệ `DEC`; ở hệ `HEX`/`BIN`/`OCT` phải dùng `Neg(` để tạo số âm.
- **Tràn số 32-bit**: Khi kết quả phép toán số học `+`, `−`, `×` vượt ngoài `[-2³¹, 2³¹ − 1]` → **`Math ERROR`** (không âm thầm wrap-around như C `uint32`!).
- **Không hỗ trợ**: Số thập phân (`.`), phân số, số phức, hàm lượng giác/log/căn/lũy thừa, ký hiệu kỹ thuật.
