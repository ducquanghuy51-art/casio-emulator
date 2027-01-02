# Ảnh cần chụp từ máy thật

Danh sách đầy đủ các chỗ trình mô phỏng đang đoán. Mỗi ảnh ghi chuỗi phím cần bấm, kết quả mô phỏng đang hiện và điều ảnh đó chốt. Khi một ảnh đã có, ghi kết quả vào cột cuối và cập nhật [`known-issues.md`](known-issues.md).

## Cách chụp

1. **Trước mỗi nhóm**, đưa cài đặt về mặc định: `SHIFT` `9` `1` `=` `AC` (Setup Data, không xóa biến nhớ). Mặc định là MathI/MathO, Degree.
2. Chụp thẳng, gần, đủ cả màn hình. Gửi bao nhiêu ảnh một lần cũng được, kèm mã ảnh (`A1`, `A2`…).
3. Nhóm A chỉ cần đọc được số: gửi chữ thay cho ảnh cũng được. Nhóm B và C cần ảnh rõ từng chấm.
4. Ảnh chụp từ ClassWiz Emulator chính hãng cũng dùng được.

`▭/▭` là phím phân số. `÷R` là `ALPHA` `▭/▭`. `π` là `SHIFT` `×10ˣ`. `𝑒` là `ALPHA` `×10ˣ`. `A` khi lưu là phím `(−)`.

## A. Kết quả tính (quan trọng nhất)

| Mã | Bấm | Mô phỏng đang hiện | Ảnh chốt điều gì |
| --- | --- | --- | --- |
| A2 | `5.5` `÷R` `2` `=` | `2, R=3/2` | Số dư không nguyên |
| A3 | `9999999999` `÷R` `7` `=`, rồi `10000000000` `÷R` `7` `=` (2 ảnh) | `1428571428, R=3` và `1428571429` | Số lớn từ đâu thì thành phép chia thường |
| A4 | `5` `÷R` `2` `=` `AC` `(−)` `5` `÷R` `2` `=` `SHIFT` `STO` | `E=2  F=1` | E, F có giữ giá trị cũ không |
| A7 | `SHIFT` `MENU` `2` `2`, rồi `∫` `1` `▭/▭` `1+x²` `▶` `▶` `0` `▶` `1` `=` | `(1/4)π` | Dạng π của tích phân |
| A8 | `SHIFT` `∫` `π` `x` `x²` `▶` `1` `=` | `2π` | Dạng π của đạo hàm |
| A9 | `π` `=` `Ans` `=`, rồi `π` `STO` `A` `SHIFT` `STO` (2 ảnh) | `3.141592654`, `A=3.14159265` | `Ans` và biến có giữ dạng π không. Căn và phân số thì có (sách tr. 49) |
| A10 | `𝑒` `−` `2.7182818284589` `=`, rồi `𝑒` `−` `2.718281828459` `=` (2 ảnh) | `1.5×10⁻¹³`, `0` | Số chữ số của `𝑒` và ngưỡng làm tròn về 0 |
| A11 | `π` `−` `3.14159265358` `=` | `9.8×10⁻¹²` | Số chữ số của π |
| A12 | `10` `x^■` `15` `▶` `+` `1` `−` `10` `x^■` `15` `=` | `0` | Số nguyên dài hơn 15 chữ số |
| A13 | `SHIFT` `MENU` `2` `2`, rồi `π` `=` `sin` `Ans` `=` | `0` | `sin` của π đã làm tròn |
| A14 | `MENU` `2`, rồi `𝑒` `−` `2.7182818` `=` | `2.845904524×10⁻⁸` | Complex có làm tròn 15 chữ số không |
| A15 | `MENU` `B` (phím `°'"`), rồi `sin` `20` `)` `x²` `+` `cos` `20` `)` `x²` `ALPHA` `CALC` `1` `=` | `TRUE` | Verify so sánh số đã làm tròn |
| A16 | `𝑒` `x^■` `x` `▶` `ALPHA` `CALC` `2` `SHIFT` `CALC` `1` `=` `=` | `x=0.6931471806`, `L−R=0` | Nghiệm và `L−R` của SOLVE |
| A17 | `MENU` `7` `2`, nhập Lower `2`, Upper `1`, σ `1`, μ `0`, `=` | `0` | Normal CD khi Lower lớn hơn Upper |
| A18 | `MENU` `7` `3`, nhập Area `1`, σ `1`, μ `0`, `=` | `9.99×10⁹⁹` | Inverse Normal khi Area = 1 (K-11) |
| A19 | `SHIFT` `MENU` `▼` `3` `1`, `MENU` `6` `1`, nhập x `1 2 3`, Freq `1.5 2 1`, `OPTN` `3` `▼`, chụp `Q₁` `Med` `Q₃` | `ERROR` ở cả ba | Tần số lẻ có tính `Q₁` `Med` `Q₃` không |
| A20 | `MENU` `2`, `2+3` `ENG` `STO` `A`, `MENU` `1`, `ALPHA` `(−)` `=` | `2` | Gọi biến phức từ Calculate |
| A21 | `MENU` `2`, `1+2` `ENG` `M+` `AC` `ALPHA` `M+` `=` | `1+2𝑖` | `M+` với số phức (K-21) |
| A22 | `2` `°'"` `=`, rồi `2` `°'"` `20` `°'"` `30` `=` (2 ảnh) | `2`, `Syntax ERROR` | Nhập độ thiếu phút, thiếu dấu cuối (K-20) |
| A23 | `1+1` `ALPHA` `∫` `=` (dấu `:` ở cuối) | `Syntax ERROR` | Câu lệnh rỗng (K-23) |
| A24 | `MENU` `3` `log■□`, `1010` `OPTN` `4` `1100` `OPTN` `3` `0101` `=` | `1110` | `and` ưu tiên hơn `or` |
| A25 | Khuôn hỗn số `SHIFT` `▭/▭`, nhập `−2`, `1`, `3`, `=` | `-7/3` | Phần nguyên âm là −(2⅓) hay −2+⅓ |
| A26 | `1` `÷` `3` `=` `STO` `A`, `1.23456789×10⁻²⁰` `STO` `B`, `√2+√3` `STO` `C`, rồi `SHIFT` `STO` | `A=1⌟3`, `B=1.234×10⁻²⁰`, `C=√(3)+√(2)` | Giá trị dài bị cắt thế nào trên màn hình `RECALL` |
| A27 | `SHIFT` `MENU` `1` `3`, rồi `√` `2` `)` `STO` `A`, `SHIFT` `STO` | `A=1.41421356` | Ở LineI/LineO biến có giữ căn không |
| A28 | `∫` `√` `x` `▶` `▶` `0` `▶` `1` `=` | `0.666666877` | Giá trị đúng là 2/3. Máy thật sai số bao nhiêu, có ra phân số không |

## B. Nhập liệu và thao tác phím

| Mã | Bấm | Mô phỏng đang hiện | Ảnh chốt điều gì |
| --- | --- | --- | --- |
| B2 | `√` `▶` lặp lại tới khi con trỏ đổi hình, ghi số căn. Làm lại với `▭/▭` `▶` `▶` | 3 byte một căn, 5 byte một phân số | Mỗi khuôn chiếm bao nhiêu byte |
| B3 | `(` 24 lần `1` `=`, rồi `(` 25 lần `1` `=` (2 ảnh) | `1`, `Stack ERROR` | Chồng lệnh 24 mức |
| B4 | `√` `(` `4` `+` `5`, rồi bấm `=` (2 ảnh) | Không có `)` ở cả hai | Ngoặc chưa đóng trong khuôn (K-07) |
| B5 | `√` `2` `▶` `DEL`, rồi `1` `▭/▭` `2` `▶` `DEL` (2 ảnh) | `√▭`, `1/▭` | `DEL` ngay sau khuôn (K-10) |
| B6 | `1` `2` `SHIFT` `DEL`, rồi `1` `2` `▶` `SHIFT` `DEL` `▶` (2 ảnh) | Ảnh đầu: con trỏ thường. Ảnh sau: con trỏ thường, hết chờ bọc | `INS` khi không có gì để bọc |
| B7 | `2` `x²` `▶` `SHIFT` `DEL` `√` | `√2` rồi `²` ở ngoài căn | `INS` có bọc cả số mũ không |
| B8 | `8` `▶` `SHIFT` `DEL` `log■□`, rồi `8` `▶` `SHIFT` `DEL` `SHIFT` `x^■` (2 ảnh) | Số `8` vào ô thứ hai | `INS` với khuôn có hai ô |
| B9 | `2` `π` `▭/▭` `3` | `2` đứng ngoài, `π/3` là phân số | Phím phân số lấy bao nhiêu phía trước |
| B10 | `1` `2` `◀` `◀` `◀` | Con trỏ về cuối dòng | `◀` ở đầu dòng |
| B11 | `3` `+` `5` `=`, chụp, rồi `STO` `A`, chụp (2 ảnh) | Dòng nhập giữ `3+5` | `STO` sau khi có kết quả có đổi dòng nhập không |
| B12 | `SHIFT` `MENU` `1` `3`, rồi `ALPHA` `√` | Không có tác dụng | Số tuần hoàn ở LineI (K-22) |
| B13 | `MENU` `6` `1`, nhập `1=` `2=`, `AC`, `1+1=`, `2+2=`, rồi `▲` (1 ảnh), `AC` (1 ảnh) | `▲` không đổi gì, `AC` xóa màn hình | Gọi lại phép tính trong Statistics (K-24) |
| B14 | `MENU` `9` `2` `2`, nhập `1=` `0=` `−2=` `=`, rồi `S⇔D` (1 ảnh), `STO` `A` (1 ảnh) | `S⇔D` đổi `√2` thành `1.414213562` | `S⇔D` và `STO` trên màn hình nghiệm (K-17) |
| B15 | Ratio: `MENU` `C` (phím `x⁻¹`) `1`, nhập `3=` `8=` `12=` `=`, rồi `STO` `A` | Lưu được `9/2` | `STO` trên màn hình nghiệm của Ratio |
| B16 | `SHIFT` `MENU` `2` `2`, `MENU` `2`, `1+` `ENG` `OPTN` `▼` `1` `=` | `√2∠0.7853981634` | Góc dạng cực có ra `(1/4)π` không (K-17) |
| B17 | `9` `=` `√`, rồi `9` `=` `sin` (2 ảnh) | Dòng mới `√▭`, `sin(` | Hàm gõ sau kết quả có tự lấy `Ans` như `Rnd` không |
| B18 | `5` `ALPHA` `AC` | Không có tác dụng | `ALPHA` `AC` có xóa dòng không |
| B19 | `1+1` `=`, `SHIFT` `MENU` `1` `1` (chọn lại đúng cài đặt cũ), rồi `▲` | Vẫn gọi lại được `1+1` | Chọn lại cùng `Input/Output` có xóa lịch sử không |
| B20 | `1+1` `=`, `5` `=`, `▲` `▲`, rồi `+` `1` `=` | `6` | Tính tiếp trên phép tính gọi lại lấy `Ans` nào |

## C. Hình dạng trên màn hình

| Mã | Bấm | Ảnh chốt điều gì |
| --- | --- | --- |
| **C1** | Trang cuối của menu `OPTN`, sáu ảnh. Xem [mục riêng](#c1-trang-cuối-của-menu-optn) bên dưới | Mô phỏng đang dùng chung trang `Hyperbolic Func`, `Angle Unit`, `Engineer Symbol` (K-16) |
| C2 | `∫` `x` `x²` `▶` `0` `▶` `1` `▭/▭` `2` `=` | Cận của tích phân là phân số (K-14) |
| C3 | `SHIFT` `x` `x` `x²` `▶` `1` `▶` `6` `▭/▭` `2` `=` | Cận của `Σ` là phân số |
| C4 | `ALPHA` `x` `x` `▶` `1` `▶` `10` `▭/▭` `2` `=` | Cận của `∏` là phân số |
| C5 | `▭/▭` `∫` `x` `▶` `0` `▶` `1` `▶` `▼` `2` `=` | Tích phân trong tử số |
| C6 | `1234567890+1234567890+1234567890`, chụp lúc dòng vừa bắt đầu cuộn và một phím trước đó (2 ảnh) | Con trỏ ở mép phải (K-12) |
| C7 | `MENU` `4` `1` `2` `2`, nhập `1×10⁴⁵=` `1×10⁶⁷=` `1×10⁸⁹=` `1×10⁻¹⁰=` | Chữ số mũ nhỏ trong bảng (K-13) |
| C8 | `MENU` `4` `1` `2` `2`, rồi `ALPHA` `(−)` `ALPHA` `x⁻¹` `ALPHA` `sin`, chưa bấm `=` | Chữ đậm `A` `C` `D` trong ô đang gõ |
| C9 | `MENU` `7` `1` `▼` `2`, chưa bấm `=` | Con trỏ trong thanh đen của form (K-18) |
| C10 | `SHIFT` `7` `1`, chèn lần lượt các hằng số `1`–`9` vào một dòng (mỗi lần bấm lại `SHIFT` `7` `1`) | Chữ cỡ lớn `ħ` `ε₀` `μ₀` `Z₀`… (K-15) |
| C11 | Như C10 với nhóm `2` (bảy hằng số) | `μɴ` `μʙ` `Φ₀` `Kᴊ` `Rᴋ` |
| C12 | Như C10 với nhóm `3` (mười bảy hằng số, chia 2–3 ảnh) | `mₚ` `λᴄ` `γₚ` `R∞` `mτ`… |
| C13 | Như C10 với nhóm `4`, và `SHIFT` `7` `▼` `1` | `Nᴀ` `Vₘ` `c₁` `σ`, `Rᴋ₋₉₀` `Kᴊ₋₉₀` |
| C14 | `MENU` `6` `1`, nhập liên tục `1` `=` tới khi máy báo đầy | Câu báo đầy bộ nhớ (theo kho tri thức là hơn 160 dòng) |
| C15 | `SHIFT` `MENU` `1` `3`, rồi `SHIFT` `MENU` và cuộn hết các trang | Có mục `MultiLine Font` không |
| C16 | **Video ngắn:** `SHIFT` `MENU` `▲` `2`, giữ `◀` tới hết, rồi bấm `▶` từng cái tới hết và đếm | Số nấc và độ đậm của `Contrast`. Mô phỏng có 17 nấc |
| C17 | Để `Contrast` ở nấc đậm nhất, chụp; `AC`, chụp; `SHIFT` `AC` rồi `ON`, chụp | Độ đậm có giữ khi tắt máy không |
| C18 | `∫` `1` `▭/▭` `x` `▶` `▶` `1` `▶` `2` `=` | Phân số sau dấu `∫` nằm cao hay thấp so với hai cận |

### C1. Trang cuối của menu `OPTN`

Phím `OPTN` mở một danh sách lệnh. Ở nhiều chế độ danh sách dài hơn một màn hình; khi đó có một vạch đen ở mép phải và phím `▼` mở trang sau. Cần biết trang cuối có gì. Làm sáu lần như bảng, mỗi lần bấm `▼` để xem hết các trang rồi chụp trang cuối. Nếu `▼` đưa về trang đầu thì trang vừa xem là trang cuối.

| Ảnh | Chế độ | Bấm | Mô phỏng đang hiện ở trang cuối |
| --- | --- | --- | --- |
| C1a | Distribution | `MENU` `7` `2` `OPTN` `▼` | `Hyperbolic Func`, `Angle Unit`, `Engineer Symbol` |
| C1b | Equation | `MENU` `9` `2` `2` `OPTN` `▼` | Như trên |
| C1c | Inequality | `MENU` `(−)` `2` `1` `OPTN` `▼` | Như trên |
| C1d | Ratio | `MENU` `x⁻¹` `1` `OPTN` `▼` | Như trên |
| C1e | Bảng nhập Matrix | `MENU` `4` `1` `2` `2` `OPTN` `▼` | Như trên |
| C1f | Bảng nhập Statistics hai biến | `MENU` `6` `2` `OPTN` `▼` `▼` | Như trên |

Nếu không có vạch đen và `▼` không đổi gì thì chế độ đó chỉ có một trang: chụp luôn trang ấy.

## Đã có ảnh

| Mã | Ngày | Ảnh cho thấy |
| --- | --- | --- |
| A1 | 2027-01-02 | `6÷R2` hiện `3, R=0` |
| A5 | 2027-01-02 | Nghiệm theo thứ tự `-1.879385242`, `1.532088886`, `0.3472963553` |
| A6 | 2027-01-02 | `∫x²` từ 0 đến 1 hiện `1/3` |
| B1 | 2027-01-02 | Con trỏ thành khối sau 189 chữ số, 17 chữ số một hàng. Chưa biết gõ được tối đa bao nhiêu |
| D1 | 2027-01-02 | Mọi nhãn vàng, đỏ, xanh, tím trùng với mô phỏng |

## E. Chỉ cần khi làm menu tiếng Việt

Chọn `SHIFT` `MENU` `▲` `1`, đổi sang tiếng Việt, rồi chụp `MENU` (mọi ô) và các trang `SETUP`. Hiện chưa cần.
