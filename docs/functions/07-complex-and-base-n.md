# 07. Chế độ `2: Complex` (Số phức) & `3: Base-N` (Cơ số n)

## 1. Phương thức `2: Complex` (Số phức)

Chỉ báo trên màn hình: **`i`**.

### Nhập số phức
- Đơn vị ảo `i`: phím `ENG` (khi đang ở chế độ `Complex`).
- Dạng đại số: `a + bi` (ví dụ `3 + 4i`).
- Dạng lượng giác/cực: `r∠θ` (nhập ký hiệu `∠` bằng `SHIFT` + `ENG`). Giá trị `θ` tuân theo đơn vị góc hiện tại (`Deg`/`Rad`/`Gra`).

### Menu `OPTN` trong `Complex`
| Mục | Tên | Chức năng |
| :-: | --- | --------- |
| `1` | `Argument` (`Arg`) | Tính đối số (argument) `θ` của số phức |
| `2` | `Conjugate` (`Conjg`) | Tính số phức liên hợp `a − bi` |
| `3` | `Real Part` (`ReP`) | Trích xuất phần thực `a` |
| `4` | `Imaginary Part` (`ImP`) | Trích xuất phần ảo `b` |
| Trang 2: `1` | `▶r∠θ` | Ép hiển thị kết quả ở dạng cực |
| Trang 2: `2` | `▶a+bi` | Ép hiển thị kết quả ở dạng đại số |

### Giới hạn & lưu ý
- Hỗ trợ phép tính cơ bản (`+`, `−`, `×`, `÷`), lũy thừa nguyên (`x²`, `x³`, `x⁻¹`), `Abs` (mô-đun), biến nhớ.
- Kết quả dạng căn thức chỉ hỗ trợ với các trường hợp đặc biệt trong phạm vi `MathO`.
- Không hỗ trợ các hàm vượt ngoài miền thực như `sin(i)`, `log(i)`, `∫`, `d/dx`, `Σ`, `∏`, `SOLVE`, `FACT`, `÷R`, `nPr`, `nCr`, `Pol`, `Rec`, `Ran#`.
- Cài đặt định dạng xuất mặc định nằm tại `SETUP` → `Complex` (`a+bi` / `r∠θ`).

---

## 2. Phương thức `3: Base-N` (Cơ số n)

Chỉ báo cơ số hiện tại trên màn hình: **`Dec`**, **`Hex`**, **`Bin`**, **`Oct`**.

### Phím chuyển cơ số nhanh
| Phím | Hệ cơ số | Chữ số hợp lệ |
| :--: | -------- | -------------- |
| `x²` (`DEC`) | Thập phân (10) | `0–9` |
| `x^■` (`HEX`) | Thập lục phân (16) | `0–9`, `A–F` (dùng trực tiếp phím có chữ đỏ `A–F`, không cần nhấn `ALPHA`) |
| `log` (`BIN`) | Nhị phân (2) | `0`, `1` |
| `ln` (`OCT`) | Bát phân (8) | `0–7` |

### Miền giá trị số nguyên (32-bit có dấu — Bù 2)
| Hệ | Dương tối đa | Âm tối thiểu |
| -- | ------------ | ------------ |
| `BIN` (2) | `0111 1111 1111 1111 1111 1111 1111 1111` (32 bit) | `1000 0000 0000 0000 0000 0000 0000 0000` |
| `OCT` (8) | `17777777777` | `20000000000` |
| `DEC` (10) | `2147483647` (`2³¹ − 1`) | `-2147483648` (`−2³¹`) |
| `HEX` (16) | `7FFFFFFF` | `80000000` |

### Tiền tố ép cơ số cho một toán hạng (`OPTN`)
Có thể nhập lẫn nhiều cơ số trong cùng một biểu thức bằng cách thêm tiền tố từ `OPTN`:
- `d`: thập phân
- `h`: thập lục phân
- `b`: nhị phân
- `o`: bát phân

### Phép toán logic bit (`OPTN`)
| Toán tử | Mô tả |
| :-----: | ----- |
| `and` | Bitwise AND |
| `or` | Bitwise OR |
| `xor` | Bitwise XOR |
| `xnor` | Bitwise XNOR |
| `Not(` | Phủ định từng bit (bù 1) |
| `Neg(` | Số đối bù 2 |

### Lưu ý
- Chỉ hỗ trợ số nguyên (phần thập phân bị cắt bỏ khi chia nguyên).
- Không hỗ trợ các hàm khoa học (lượng giác, log, căn, giai thừa, v.v.).
