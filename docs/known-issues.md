# Sổ lỗi và chỗ chưa có nguồn

Ghi các lỗi, mâu thuẫn và chỗ suy đoán gặp dọc đường nhưng chưa sửa ngay. Lỗi cho ra giá trị sai hoặc làm hỏng biểu thức thì sửa luôn và ghi ở mục 4. Khi sửa xong một mục ở trên, chuyển nó xuống mục 4.

PDF = `casio-fx580vnx-ui-spec/00-official-sources/manuals/fx-580VNX_VI.pdf`, số trang in trên sách.

## 1. Tài liệu mâu thuẫn

| Mã | Nội dung | Engine đang theo |
| --- | --- | --- |
| K-01 | Thứ tự nghiệm của x³ − 3x + 1 = 0. Kho tri thức (`05-golden-tests/equation-inequality.json`, `03-specs/modes/09-equation-func.md`, trạng thái `NEEDS_HARDWARE_CHECK`) ghi `1.532; -1.879; 0.347`. Ví dụ x³ − 3x = 0 ở PDF tr. 169 cho thứ tự `-√3; √3; 0`. Kho tri thức còn ghi nghiệm nhỏ là `0.3472963556`; giá trị đúng là `0.3472963553`. | PDF: `-1.879; 1.532; 0.347` |

## 2. Lỗi đã biết, chưa sửa

| Mã | Lỗi | Nguồn đối chiếu |
| --- | --- | --- |
| K-02 | `÷R` với số âm hoặc số quá lớn (`-5÷R2`, `20000000000÷R17`) báo Math ERROR; máy thật tính như phép chia thường (`-2.5`). | PDF tr. 44 |
| K-03 | Tích phân ra bội của π vẫn hiện số thập phân: `∫(sin(x)+cos(x))²` từ 0 đến π ra `3.141592654`, sách hiện `π`. | PDF tr. 63 |
| K-04 | Engine giữ nhiều chữ số hơn máy thật, nên hiệu của hai số gần nhau khác ở các chữ số cuối: `e−Σ(1/x!)` ra `2.731266076×10⁻⁸`, sách in `2.731267×10⁻⁸`. | PDF tr. 66 |
| K-05 | `INS` ở MathI đang bật chế độ ghi đè. Theo sách, ở MathI phím này để khuôn nhập kế tiếp nhận giá trị đứng sau con trỏ. | PDF tr. 24 |
| K-06 | Gõ `1` `▭/▭` `2` `+` ở MathI: con trỏ tự ra khỏi mẫu số. Trên máy thật phải bấm `▶`. | PDF tr. 23 |
| K-07 | Ngoặc mở chưa đóng trong một ô của khuôn hiện sẵn dấu `)`. | Chưa có ảnh |
| K-08 | `Contrast` không đổi độ đậm của màn hình. | REV-008 |
| K-09 | WASM 258,92 KB. Ngân sách tạm nâng lên 300 KB, cần tinh gọn về dưới 250 KB. | DES-001 §6.1 |
| K-25 | Engine dự phòng `js-preview-v1` chỉ có chế độ Calculate ở LineI/LineO. Nó báo `Not Supported` với: `log■□`, biến, `STO`, `M±`, hỗn số, tích phân, `▲` `▼`, các chế độ và menu khác, và phép tính mà số thực 64 bit không đủ 10 chữ số đúng. | REV-014 |
| K-26 | Ngoặc đơn không chiếm chỗ trong chồng lệnh 24 mức, nên `Stack ERROR` có thể đến muộn hơn máy thật. | PDF tr. 184 |
| K-27 | Chưa giới hạn độ dài dòng nhập, và con trỏ không đổi hình khi còn từ 10 byte trở xuống. | PDF, phần nhập biểu thức |

## 3. Đang vẽ theo suy đoán, cần ảnh máy thật

| Mã | Chỗ suy đoán |
| --- | --- |
| K-10 | `DEL` ngay sau một khuôn đã đóng: xóa dần trong ô cuối; ở đầu ô thứ nhất thì bỏ khuôn và giữ nội dung. |
| K-11 | Inverse Normal với `Area = 1` cho `9.99×10⁹⁹`, suy từ ảnh `Area = 0`. |
| K-12 | Con trỏ đặt sát mép phải: biểu thức bắt đầu cuộn khi con trỏ vượt cột 190. |
| K-13 | Chữ số mũ rất nhỏ trong ô bảng ngoài số `3`, và chữ hex đậm `A` `C` `D` trong ô đang gõ. |
| K-14 | Khuôn lồng nhau không có trong sách: cận của `∫` `Σ` `∏` là phân số, `∫` trong tử số. |
| K-15 | Ký hiệu hằng số còn thiếu chữ cỡ lớn (`ε`, `ħ`, chỉ số dưới). |
| K-16 | Trang cuối của `OPTN` trong Matrix, Vector, Statistics, Distribution. |
| K-17 | `S⇔D` trên màn hình nghiệm; góc dạng cực khi dùng Radian. |
| K-18 | Con trỏ khi đang gõ trong thanh đen của form. |
| K-19 | `P(` `Q(` `R(` trong Statistics dùng công thức xấp xỉ Abramowitz–Stegun 26.2.16. Suy từ hai ví dụ ở PDF tr. 131: `P(3▸t)` in `0.22296`, giá trị chính xác là `0.2229549`. |
| K-20 | Chỉ nhập độ, chưa có phút (`2°` rồi `=`): engine trả `2`. Thiếu dấu ở cuối (`2°20°30`) báo Syntax ERROR. |
| K-21 | `M+` `M−` trong Complex cộng dồn cả phần ảo vào M. |
| K-22 | `ALPHA` `√` (số tuần hoàn) không có tác dụng ở LineI. |
| K-23 | Câu lệnh rỗng khi dùng `:` (`1+1:`) báo Syntax ERROR. |
| K-24 | Trong Statistics, `▲` không gọi lại phép tính cũ, và `AC` xóa các phép tính trên màn hình. Suy từ các hình tr. 130–136 không có `▲`. |

## 4. Đã sửa

| Mốc | Lỗi | Trước khi sửa |
| --- | --- | --- |
| M4 | `2𝑒−3`, `2E−3` với 𝑒 và biến E | Đọc thành `2×10⁻³` |
| M4 | `2` rồi `10^■` `3` | Ghép thành `210³` thay vì `2×10³` |
| M4 | `5` `nPr` `x`, `5` `nCr` `x` | `P`, `C` lẫn với tiền tố peta và biến C |
| M4 | Sửa bên trong một khuôn đã nhập (`2^(1)`, `√(…)`) | Con trỏ làm hỏng biểu thức: `2^1(3)` |
| M4 | `Ans` rồi `x` | Syntax ERROR |
| M4 | `÷R` lưu thương vào E, số dư vào F (PDF tr. 43) | Không lưu |
| M4 | `5÷R2→x` chỉ hiện thương `2` (PDF tr. 43) | Hiện `2, R=1` |
| M4 | Khởi động lại máy khi đang ở chế độ ghi đè | Vẫn ghi đè |
| M4 | Inverse Normal với `Area = 0` (ảnh máy thật) | Math ERROR |
| M5 | Gọi lại phép tính cũ bằng `▲` rồi bấm `S⇔D`, `ENG`, `FACT` | Đổi dạng của kết quả mới nhất, không phải kết quả đang hiện |
| M5 | `1.5` rồi `(3)` | Dễ lẫn với số tuần hoàn `1.5₍3₎`; nay là phép nhân, ra `9/2` |
| M5 | Trong Statistics, `a` rồi `cos(` (cả `sin(`, `tan(`) | Đọc thành `cos⁻¹(` |
| M6 | Cộng, nhân liền hơn 25 số (`1+1+…+1`) | `Stack ERROR` |
| M6 | `2^(3)²`, `2^(3)⁻¹` ở LineI, hoặc bấm `▶` ra khỏi số mũ rồi bấm `x²` (PDF tr. 183: cùng mức, tính từ trái sang phải) | Tính thành `2^(3²)` = `512`; đúng là `64` |
| M6 | `2` `×10ˣ` `=` khi chưa nhập số mũ | Ra `0` vì đọc thành biến E; nay là Syntax ERROR |
| M6 | Màn hình lỗi trên LCD Classic và Math2D | Băng đen, chữ giữa; ảnh chính hãng là chữ thường căn trái |
