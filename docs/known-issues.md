# Sổ lỗi và chỗ chưa có nguồn

Ghi các lỗi, mâu thuẫn và chỗ suy đoán gặp dọc đường nhưng chưa sửa ngay. Lỗi cho ra giá trị sai hoặc làm hỏng biểu thức thì sửa luôn và ghi ở mục 4. Khi sửa xong một mục ở trên, chuyển nó xuống mục 4.

PDF = `casio-fx580vnx-ui-spec/00-official-sources/manuals/fx-580VNX_VI.pdf`, số trang in trên sách.

## 1. Tài liệu mâu thuẫn

Hiện không có mục nào.

## 2. Lỗi đã biết, chưa sửa

| Mã | Lỗi | Nguồn đối chiếu |
| --- | --- | --- |
| K-28 | Complex chưa làm tròn mọi giá trị trung gian về 15 chữ số, chỉ bỏ chữ số dư của phép cộng trừ, và dùng `𝑒` 15 chữ số. Phân số và căn ở Complex được nhận ra từ các chữ số cuối, nên làm tròn hết sẽ làm mất dạng đó. | Chưa có ví dụ cho kết quả sai |
| K-29 | Biểu thức bên trong `∫` `d/dx` `Σ` `∏` bắt đầu với chồng lệnh rỗng, nên `Stack ERROR` có thể đến muộn hơn máy thật. | PDF tr. 185 |
| K-25 | Engine dự phòng `js-preview-v1` (chỉ chạy khi trình duyệt không có WebAssembly) làm được Calculate ở LineI. Nó báo `Not Supported` với MathI, các chế độ khác, `÷R`, `:`, `°'"`, `FACT`, `Pol`, `Rec`, số ngẫu nhiên, `INS`, `UNDO`, `CALC`, `SOLVE`, `OPTN`, `CONST`, `CONV`, `RESET`, `Contrast`. | REV-015 |

## 3. Đang vẽ theo suy đoán, cần ảnh máy thật

| Mã | Chỗ suy đoán |
| --- | --- |
| K-07 | Ngoặc mở chưa đóng trong một ô của khuôn: không hiện `)`, cả trước và sau khi bấm `=`. |
| K-10 | `DEL` ngay sau một khuôn đã đóng: xóa dần trong ô cuối; ở đầu ô thứ nhất thì bỏ khuôn và giữ nội dung. |
| K-11 | Inverse Normal với `Area = 1` cho `9.99×10⁹⁹`, suy từ ảnh `Area = 0`. |
| K-12 | Con trỏ đặt sát mép phải: biểu thức bắt đầu cuộn khi con trỏ vượt cột 190. |
| K-13 | Chữ số mũ rất nhỏ trong ô bảng ngoài số `3`, và chữ hex đậm `A` `C` `D` trong ô đang gõ. |
| K-14 | Khuôn lồng nhau không có trong sách: cận của `∫` `Σ` `∏` là phân số, `∫` trong tử số. |
| K-15 | Ký hiệu hằng số còn thiếu chữ cỡ lớn (`ε`, `ħ`, chỉ số dưới). |
| K-17 | `S⇔D` trên màn hình nghiệm; góc dạng cực khi dùng Radian. |
| K-18 | Con trỏ khi đang gõ trong thanh đen của form. |
| K-19 | `P(` `Q(` `R(` trong Statistics dùng công thức xấp xỉ Abramowitz–Stegun 26.2.16. Suy từ hai ví dụ ở PDF tr. 131: `P(3▸t)` in `0.22296`, giá trị chính xác là `0.2229549`. |
| K-20 | Chỉ nhập độ, chưa có phút (`2°` rồi `=`): engine trả `2`. Thiếu dấu ở cuối (`2°20°30`) báo Syntax ERROR. |
| K-21 | `M+` `M−` trong Complex cộng dồn cả phần ảo vào M. |
| K-22 | `ALPHA` `√` (số tuần hoàn) không có tác dụng ở LineI. |
| K-23 | Câu lệnh rỗng khi dùng `:` (`1+1:`) báo Syntax ERROR. |
| K-24 | Trong Statistics, `▲` không gọi lại phép tính cũ, và `AC` xóa các phép tính trên màn hình. Suy từ các hình tr. 130–136 không có `▲`. |
| K-31 | Dòng nhập chứa 199 byte. Khuôn nhập chiếm 1 byte cộng 2 byte mỗi ô, phím khác chiếm 1 byte. Sách chỉ nói con trỏ đổi hình khi còn từ 10 byte trở xuống. |
| K-32 | `INS` ở MathI: với khuôn hai ô (`log■□`, `■√□`) giá trị vào ô thứ hai; không có giá trị sau con trỏ thì phím này không có tác dụng; số mũ phía sau không được bọc theo. |
| K-33 | `Σ` không có dạng phân số thì cộng các số hạng đã cắt còn 14 chữ số. Đây là cách duy nhất tìm được khớp cả PDF tr. 66 (`2.731267×10⁻⁸`) lẫn ảnh `𝑒−2.7182818`. Hiệu chỉ còn hai chữ số cuối (thứ 14, 15) thì thành `0`; ảnh có `1.4×10⁻¹³` thành `0`, `1.3096×10⁻¹⁰` thì giữ, chưa biết giữa hai mức đó. |
| K-34 | `∫` hiện phân số có mẫu tới 9999 hoặc bội của π khi 15 chữ số khớp; ảnh có `1/3`, `(1/4)π`, và `0.6666666667` cho `∫√x`. `d/dx` chỉ hiện phân số khi kết quả là số thập phân hữu hạn; ảnh có `1/2`, `-0.1111111111` và `6.283185307`. Biến nhớ và `Ans` giữ phân số và căn, còn π chỉ giữ số thập phân; suy từ hình PDF tr. 49 (`B=√(2)`, `C=3.14159265`). |
| K-35 | `Contrast` có 8 nấc mỗi bên; độ đậm của từng nấc là ước lượng. |
| K-36 | Màn hình `RECALL` cắt mỗi giá trị sau 10 ký tự, `×10` chiếm 2 ký tự. Chữ số mũ ngoài `0` và `1` vẽ theo nét của hai số đó. |
| K-37 | `ALPHA` `AC` không có tác dụng. Chọn lại đúng `Input/Output` cũ không xóa lịch sử. Hàm gõ sau kết quả không tự lấy `Ans`, trừ `Rnd`. |
| K-38 | `÷R` chỉ cho số dư khi cả hai số có phần thập phân hữu hạn và số dư có tối đa 10 chữ số. Ảnh có `5.5÷R2`, `1÷R(2/5)` và `1÷R(3/7)`; giới hạn 10 chữ số là suy đoán. |

Ảnh cần chụp cho từng mục: [`hardware-photos-needed.md`](hardware-photos-needed.md).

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
| PLAN-007 | K-02: `÷R` với số âm, số quá lớn hoặc số dư không nguyên (PDF tr. 44) | Math ERROR |
| PLAN-007 | K-03: `∫(sin(x)+cos(x))²` từ 0 đến π (PDF tr. 63) | `3.141592654`, nay `π` |
| PLAN-007 | K-04: `𝑒−Σ(1/x!)`, x = 0..10 (PDF tr. 66) | `2.731266076×10⁻⁸`, nay `2.731267×10⁻⁸` |
| PLAN-007 | K-05: `INS` ở MathI (PDF tr. 23) | Bật ghi đè; nay khuôn kế tiếp bọc giá trị sau con trỏ |
| PLAN-007 | K-06: `1` `▭/▭` `2` `+` `3` `=` | `7/2`, nay `1/5` |
| PLAN-007 | K-07: dấu `)` tự hiện trong khuôn | Hiện sẵn; nay chỉ hiện những gì đã gõ |
| PLAN-007 | K-08: `Contrast` | Không đổi độ đậm |
| PLAN-007 | K-09: dung lượng WASM | 258,92 KB; nay 222,50 KB, ngân sách trở lại 250 KB |
| PLAN-007 | K-25: engine dự phòng | Chưa có biến nhớ, `STO`, `M±`, `log■□`, hỗn số, `▲` `▼`, `SETUP`; nay đã có |
| PLAN-007 | K-26: ngoặc đơn chiếm chồng lệnh 24 mức (PDF tr. 185) | Bốn chế độ cho tới 32 ngoặc |
| PLAN-007 | K-27: dòng nhập có giới hạn, con trỏ đổi hình khi gần đầy | Không giới hạn |
| PLAN-007 | Phân số rồi `x²`: `2/3` `▶` `x²` (PDF tr. 177) | `2/9`, nay `4/9` |
| PLAN-007 | `UNDO` lần thứ hai (PDF tr. 23) | Hoàn tác thêm một bước; nay làm lại phím vừa hoàn tác |
| PLAN-007 | Số âm lũy thừa phân số khi số mũ gõ bằng `×10ˣ`, lấy từ `Ans`, hoặc ở Complex, Matrix, Vector (PDF tr. 208) | Math ERROR; nay `(−8)^(1/3)` = `-2` |
| PLAN-007 | Ngôn ngữ sau khi `RESET` (PDF tr. 3, 16) | Trở về tiếng Anh; nay giữ nguyên |
| PLAN-007 | Ký hiệu trạng thái (`D`, `Math`) trên các menu của LCD SVG | Vẫn hiện; nay ẩn |
| PLAN-007 | `3C(2)` với biến C (giá trị sai) | Đọc thành tổ hợp 3𝑪2 = `3`; nay là phép nhân |
| PLAN-007 | `6÷Rnd(4)` | Đọc thành `÷R`, Syntax ERROR |
| PLAN-007 | Biến nhớ và `Ans` giữ phân số, căn, độ phút giây (PDF tr. 49) | Chỉ giữ số thập phân; nay `√2 =` `Ans =` ra `√2` |
| PLAN-007 | Màn hình `RECALL` (PDF tr. 49, 50) | In 15 chữ số, thiếu ký hiệu; nay giống hình trong sách |
| PLAN-007 | `RECALL` một biến (PDF tr. 47) | Không đổi `Ans` |
| PLAN-007 | `M+` sau kết quả (PDF tr. 51): `5 =` `+1 =` `M+` | Tính lại `Ans+1` và cộng `7`; nay cộng `6` đang hiện |
| PLAN-007 | `Rnd` sau kết quả (PDF tr. 73) | Gõ `Rnd(`; nay gõ `Rnd(Ans` |
| PLAN-007 | `ON` hoặc đổi `Input/Output` (PDF tr. 45) | Vẫn còn lịch sử; nay xóa |
| PLAN-007 | `1÷5` ở LineI/LineO (PDF tr. 28, 29, 32) | Hiện `1⌟5` trước; nay hiện `0.2` trước, `1⌟5` chỉ hiện trước khi có gõ phân số |
| PLAN-007 | `M+`, `STO` trên phép tính gọi lại bằng `▲` (PDF tr. 47, 49, 51) | Cộng hoặc lưu kết quả cuối cùng, không phải số đang hiện |
| PLAN-007 | `RECALL` với số âm 10 chữ số | `-1234567890` hiện thành `-123456789` |
| PLAN-007 | `ˣ√` ở LineI/LineO (PDF tr. 28, 32) | Hiện phân số trước dù không gõ phân số |
| Ảnh 2027-01-02 | K-30: `6÷R2` | `3`; ảnh hiện `3, R=0` |
| Ảnh 2027-01-02 | `∫x²` từ 0 đến 1 | `0.3333333333`; ảnh hiện `1/3` |
| Ảnh 2027-01-02 | Vị trí `𝑥²` sau dấu `∫` (PDF tr. 63) | Thấp hơn 4 chấm |
| Ảnh 2027-01-02 | K-01: thứ tự nghiệm của x³ − 3x + 1 = 0 | Engine đúng, kho tri thức sai thứ tự và sai hai chữ số cuối của nghiệm nhỏ; đã sửa kho tri thức |
| Ảnh 2027-01-02 | K-16: trang cuối của `OPTN` | Mô phỏng đã đúng; 12 ảnh xác nhận |
| Ảnh 2027-01-02 | Độ chính xác của `∫`: `∫√x` từ 0 đến 1 | `0.666666877`; ảnh hiện `0.6666666667`. `∫√(1−x²)` cũng ra `0.7853984608`, nay `0.7853981634` |
| Ảnh 2027-01-02 | Dấu `∫` bên cạnh căn và phân số | Kéo dài, cận dưới thấp tới 13 chấm |
| Ảnh 2027-01-02 | `𝑒−2.7182818` ở Complex | `2.845904524×10⁻⁸`; ảnh hiện `2.845904×10⁻⁸` |
| Ảnh 2027-01-02 | Số mũ âm của `×10ⁿ` trên LCD | Dấu trừ chiếm hẳn một ô và chỉ dày một chấm; trong ảnh dấu trừ nằm trên số `10`, dày hai chấm, `×10` viết sát lại |
| Ảnh 2027-01-02 | `𝑒−2.7182818` ở Calculate | `2.845905×10⁻⁸`; ảnh hiện `2.845904×10⁻⁸` |
| Ảnh 2027-01-02 | Số dư không nguyên: `5.5÷R2` | `2, R=3/2`; ảnh hiện `2, R=1.5` |
| Ảnh 2027-01-02 | `1÷R(3/7)` | `2, R=0.1428571429`; ảnh hiện `7/3` |
| Ảnh 2027-01-02 | `d/dx(π𝑥²)` tại 1 | `2π`; ảnh hiện `6.283185307` |
| Ảnh 2027-01-02 | Vạch đứng của `d/dx` khi biểu thức có số mũ | Dài thêm 4 chấm phía trên |
| Ảnh 2027-01-02 | `𝑒−2.7182818284589` | `1.4×10⁻¹³`; ảnh hiện `0` |
| Ảnh 2027-01-02 | `d/dx(𝑥²÷4)` tại 1 | `0.5`; ảnh hiện `1/2` |
