# 01. Tổng quan Phần cứng, Màn hình LCD & Ma trận Bàn phím — CASIO fx-580VN X

## 1. Thông số phần cứng & hệ thống

| Thông số | Đặc tả chính thức | Ghi chú cho Emulator |
| -------- | ----------------- | -------------------- |
| Model | **CASIO fx-580VN X** (ClassWiz EX family) | Firmware đặc thù thị trường Việt Nam |
| Vi điều khiển gốc | Dòng nX-U16/100 (OKI/LAPIS ML620Q906) | Không cần mô phỏng ở mức thanh ghi trừ khi làm ROM-level; ưu tiên mô phỏng mức hành vi toán học + UI |
| Phân loại | Non-Programmable, Non-Graphing | Không chạy chương trình người dùng, không vẽ đồ thị |
| Số chức năng | **521 tính năng** | |
| Màn hình LCD | Ma trận điểm đơn sắc **`192 × 63` pixel** + dải biểu tượng trạng thái phía trên | Tỷ lệ xấp xỉ `3 : 1`; hiển thị biểu thức tự nhiên 2D (Natural Textbook Display) |
| Phông nhiều dòng (`LineI`) | Normal Font: tối đa **4 dòng**; Small Font: tối đa **6 dòng** | Cấu hình tại `SETUP → MultiLine Font` |
| Độ chính xác số học | Nội bộ **15 chữ số thập phân**; hiển thị **`10 + 2`** chữ số | Dùng số học dấu phẩy động thập phân (decimal float / BCD), **không** dùng trực tiếp IEEE-754 binary64 cho làm tròn hiển thị |
| Ngôn ngữ giao diện | **Tiếng Việt** (mặc định) và **English** | Chuyển đổi thời gian thực tại `SETUP → Language` |
| Bàn phím | **50 phím vật lý** (gồm cụm phím điều hướng 4 chiều) + **2-key rollover** | Hỗ trợ bấm nhanh nối tiếp không mất phím |
| Nguồn & tự tắt | 1 pin AAA (R03), tuổi thọ ~2 năm, **Auto Power Off sau ~10 phút** không thao tác | Khi bật lại bằng `ON`, giữ nguyên chế độ, `SETUP` và bộ nhớ biến |

---

## 2. Điểm khác biệt cốt lõi của fx-580VN X so với các dòng CASIO khác

| Tiêu chí | fx-570VN PLUS (ES PLUS) | **fx-580VN X (ClassWiz EX)** | fx-991EX (ClassWiz EX QT) | fx-880BTG (ClassWiz CW) |
| -------- | :---------------------: | :--------------------------: | :-----------------------: | :---------------------: |
| Màn hình | 96×31 | **192×63 (đơn sắc)** | 192×63 (đơn sắc) | 192×63 (4 mức xám) |
| Giao diện Tiếng Việt | Không | **Có (mặc định)** | Không | Có |
| Phím `ALPHA` / `STO` / `:` | Có | **Có** | Có | Không (dùng `CATALOG`/`VARIABLE`) |
| Phím `x` riêng | Không | **Có** | Có | Có |
| Chế độ `Spreadsheet` | Không | **Không có** | Có | Có |
| Xuất `QR Code` | Không | **Không có** | Có | Có |
| Chế độ `Verify` | Có | **Có (`B`)** | Không | Có |
| Ma trận / Hệ PT / Đa thức | 3×3 / 3 ẩn / Bậc 3 | **4×4 / 4 ẩn / Bậc 4** | 4×4 / 4 ẩn / Bậc 4 | 4×4 / 4 ẩn / Bậc 4 |
| Tứ phân vị (`Q1, Med, Q3`) | Không | **Có** | Có | Có |
| Độ chính xác nội bộ | 15 chữ số | **15 chữ số** | 15 chữ số | 23 chữ số |

---

## 3. Cấu trúc màn hình LCD (`192 × 63`)

Màn hình chia làm hai vùng logic:

1. **Thanh chỉ báo trạng thái (Status Bar — hàng biểu tượng cố định phía trên cùng)**
2. **Vùng hiển thị chính (`192 × 63` dot-matrix)**:
   - Trong `Calculate`/`Complex`: vùng biểu thức nhập (căn trái trên) + vùng kết quả (căn phải dưới).
   - Trong `Menu` chính: lưới biểu tượng `4 cột × 3 hàng` + tên chế độ đang chọn ở thanh trên.
   - Trong `Menu phụ` (`OPTN`, `SETUP`, `CONST`, `CONV`): danh sách đánh số `1..4` (tối đa 4 mục/trang), có **thanh cuộn dọc bên phải** nếu còn trang dưới và **mũi tên trái `◀`** ở góc trên nếu là menu con (nhấn `◀` để quay lại menu cha, `AC` để đóng menu).

### Bảng đầy đủ các chỉ báo trạng thái (Status Indicators)

| Ký hiệu | Điều kiện hiển thị | Hành vi tắt |
| :-----: | ------------------ | ----------- |
| **`S`** | Vừa nhấn `SHIFT` | Tự tắt ngay sau phím kế tiếp hoặc nhấn lại `SHIFT` |
| **`A`** | Vừa nhấn `ALPHA` | Tự tắt ngay sau phím kế tiếp hoặc nhấn lại `ALPHA` |
| **`M`** | Bộ nhớ độc lập `M ≠ 0` | Tắt khi `M = 0` hoặc xóa bộ nhớ |
| **`STO`** | Vừa nhấn `STO` (chờ chọn phím biến) | Tự tắt sau khi chọn biến hoặc nhấn `STO`/`AC` |
| **`D` / `R` / `G`** | Đơn vị góc hiện hành (`Degree` / `Radian` / `Gradian`) | Luôn sáng một trong ba |
| **`FIX`** | `Number Format` đang là `Fix 0..9` | Tắt khi chuyển sang `Sci` hoặc `Norm` |
| **`SCI`** | `Number Format` đang là `Sci 0..9` | Tắt khi chuyển sang `Fix` hoặc `Norm` |
| **`√` (Math)** | `Input/Output` là `MathI/MathO` hoặc `MathI/DecimalO` | Tắt khi dùng `LineI/*` |
| **`i`** | Chế độ `Complex` với `SETUP → Complex: a+bi` | Đổi sang `∠` khi chọn `r∠θ`, tắt ngoài `Complex` |
| **`∠`** | Chế độ `Complex` với `SETUP → Complex: r∠θ` | Đổi sang `i` khi chọn `a+bi` |
| **`E`** | `SETUP → Engineer Symbol: On` | Tắt khi `Off` |
| **`Disp`** | Đang dừng ở kết quả trung gian của đa câu lệnh (`:`) | Tắt sau khi hiển thị câu lệnh cuối cùng |
| **`▲` / `▼`** | Còn mục ở trên/dưới (lịch sử phép tính, kết quả nhiều nghiệm, menu) | Tự cập nhật theo vị trí cuộn |
| **`◀` / `▶`** | Dòng biểu thức hoặc dòng kết quả vượt quá độ rộng `192 px` | Cuộn bằng `◀` / `▶` (nếu cả hai dòng cùng tràn, nhấn `AC`? Không — nhấn `◀`/`▶` để sửa biểu thức trước) |
| **`VERIFY`** | Đang ở chế độ `B: Verify` | Tắt khi rời chế độ |
| **Biểu tượng pin yếu** | Điện áp pin xuống dưới ngưỡng | Chỉ dùng trong mô phỏng phần cứng (tùy chọn) |

---

## 4. Quy ước màu nhãn phím

| Màu nhãn | Cách kích hoạt | Ví dụ |
| -------- | -------------- | ----- |
| **Trắng / Đen (in trên mặt phím)** | Nhấn trực tiếp phím | `sin`, `7`, `x`, `=`, `OPTN` |
| **Vàng (in phía trên phím)** | Nhấn `SHIFT` rồi nhấn phím | `sin⁻¹`, `π`, `SOLVE`, `SETUP`, `CONST`, `CONV` |
| **Đỏ (in phía trên phím)** | Nhấn `ALPHA` rồi nhấn phím | `A–F`, `x, y, z`, `=`, `:`, `PreAns`, `e`, `GCD`, `LCM`, `÷R`, `Int`, `Intg` |
| **Tím (hoặc ngoặc tím)** | Tự động hiệu lực trong chế độ `Complex` | `i` trên phím `ENG` |
| **Xanh dương (hoặc ngoặc xanh)** | Tự động hiệu lực trong chế độ `Base-N` | `DEC`, `HEX`, `BIN`, `OCT` trên `x²`, `x^■`, `log`, `ln` |

---

## 5. Ma trận bàn phím đầy đủ 50 phím của CASIO fx-580VN X

Bảng này là bản đồ phím chuẩn để ánh xạ UI và mã phím (`KeyCode`) trong trình giả lập.

### Hàng 1 — Hàng điều khiển trên cùng + Cụm điều hướng (D-pad)

| Vị trí | `KeyCode` | Nhãn chính | `SHIFT` (Vàng) | `ALPHA` (Đỏ) | Ghi chú |
| :----: | --------- | ---------- | -------------- | ------------ | ------- |
| R1C1 | `KEY_SHIFT` | `SHIFT` | — | — | Bật/tắt trạng thái `S` |
| R1C2 | `KEY_ALPHA` | `ALPHA` | — | — | Bật/tắt trạng thái `A` |
| R1C3–4 | `KEY_UP/DOWN/LEFT/RIGHT` | `▲` `▼` `◀` `▶` | `SHIFT+◀/▶`: nhảy ra đầu/cuối khung mẫu (template) | — | Cụm điều hướng 4 phím vật lý |
| R1C5 | `KEY_MENU` | `MENU` | `SETUP` | — | Mở Menu 12 chế độ / Menu cài đặt |
| R1C6 | `KEY_ON` | `ON` | — | — | Bật nguồn / thoát về màn hình tính toán |

### Hàng 2 — Hàng chức năng đặc biệt

| Vị trí | `KeyCode` | Nhãn chính | `SHIFT` (Vàng) | `ALPHA` (Đỏ) | Ghi chú |
| :----: | --------- | ---------- | -------------- | ------------ | ------- |
| R2C1 | `KEY_OPTN` | `OPTN` | — | — | Menu tùy chọn theo chế độ |
| R2C2 | `KEY_CALC` | `CALC` | `SOLVE` | `=` (dấu bằng phương trình) | |
| R2C5 | `KEY_INT` | `∫dx` | `d/dx` | `:` (đa câu lệnh) | |
| R2C6 | `KEY_X` | `x` | `Σ` | `∏` *(hoặc gọi `Σ`/`∏` theo phím `x`)* | Phím biến `x` độc lập |

*(Lưu ý: Cụm D-pad 4 chiều chiếm khoảng không gian giữa R2C3–R2C4 và R1C3–R1C4.)*

### Hàng 3 — Hàng hàm toán học 1 (6 phím)

| Vị trí | `KeyCode` | Nhãn chính | `SHIFT` (Vàng) | `ALPHA` (Đỏ) | Chế độ đặc biệt |
| :----: | --------- | ---------- | -------------- | ------------ | --------------- |
| R3C1 | `KEY_FRAC` | `■/□` | `■ □/□` (hỗn số) | `÷R` (chia có dư) | |
| R3C2 | `KEY_SQRT` | `√■` | `∛■` | `Dec` *(không)* | |
| R3C3 | `KEY_SQR` | `x²` | `x³` | `0.□` *(số thập phân tuần hoàn `(( ))`)* | `Base-N`: **`DEC`** |
| R3C4 | `KEY_POW` | `x^■` | `■√□` (căn bậc n) | — | `Base-N`: **`HEX`** |
| R3C5 | `KEY_LOG` | `log_■(□)` | `10^■` | — | `Base-N`: **`BIN`** |
| R3C6 | `KEY_LN` | `ln` | `e^■` | `log` *(lôgarit cơ số 10)* | `Base-N`: **`OCT`** |

> **Kiểm tra quan trọng cho bố cục ClassWiz fx-580VN X**:
> - Trên fx-580VN X, phím `log_■(□)` nằm ở R3C5, phím `SHIFT`+`log_■(□)` là `10^■`, phím `log` cơ số 10 (ký hiệu `log(`) là `SHIFT`+`(-)` hay nằm trên hàng 4? Hãy chú ý chuẩn ClassWiz: trên hàng 3 cột 5 là `log_■(□)` (vàng: `10^■`, xanh: `BIN`), cột 6 là `ln` (vàng: `e^■`, xanh: `OCT`); còn ở hàng 4 cột 1 là `(-)` (vàng: `FACT`? Không, `°′″` có vàng `FACT`!). Hãy kiểm kê thật kỹ hàng 4 và hàng 5 theo đúng mặt máy vật lý fx-580VN X:

### Hàng 4 — Hàng hàm toán học 2 (6 phím — Biến `A–F` đỏ + chế độ `A–C`)

| Vị trí | `KeyCode` | Nhãn chính | `SHIFT` (Vàng) | `ALPHA` (Đỏ) | Ghi chú |
| :----: | --------- | ---------- | -------------- | ------------ | ------- |
| R4C1 | `KEY_NEG` | `(-)` | `log` *(hoặc `A` cho MENU)* | `A` | `Base-N`: nhập `A` trực tiếp; `MENU`: chọn `A: Inequality` |
| R4C2 | `KEY_DMS` | `°′″` | `FACT` | `B` | `Base-N`: nhập `B`; `MENU`: chọn `B: Verify` |
| R4C3 | `KEY_INV` | `x⁻¹` | `x!` | `C` | `Base-N`: nhập `C`; `MENU`: chọn `C: Ratio` |
| R4C4 | `KEY_SIN` | `sin` | `sin⁻¹` | `D` | `Base-N`: nhập `D` |
| R4C5 | `KEY_COS` | `cos` | `cos⁻¹` | `E` | `Base-N`: nhập `E` |
| R4C6 | `KEY_TAN` | `tan` | `tan⁻¹` | `F` | `Base-N`: nhập `F` |

### Hàng 5 — Hàng bộ nhớ, ngoặc & chuyển đổi (6 phím)

| Vị trí | `KeyCode` | Nhãn chính | `SHIFT` (Vàng) | `ALPHA` (Đỏ) | Chế độ đặc biệt |
| :----: | --------- | ---------- | -------------- | ------------ | --------------- |
| R5C1 | `KEY_STO` | `STO` | `RECALL` | — | Lưu biến / Xem danh sách biến |
| R5C2 | `KEY_ENG` | `ENG` | `←` (dịch kỹ thuật ngược) / `∠` (trong Complex) | — | `Complex`: nhập **`i`** trực tiếp (`ENG`), **`∠`** (`SHIFT+ENG`) |
| R5C3 | `KEY_LPAREN` | `(` | `Abs` (giá trị tuyệt đối) | `x` | Hoặc `SHIFT+(` = `Abs` / `%` tùy in mặt phím; xem chú thích bên dưới |
| R5C4 | `KEY_RPAREN` | `)` | `,` (dấu phẩy đối số) | `y` | |
| R5C5 | `KEY_SD` | `S⇔D` | `a b/c ⇔ d/c` | `z` | |
| R5C6 | `KEY_MPLUS` | `M+` | `M−` | `M` | |

### Hàng 6–9 — Bàn phím số & toán tử (4 hàng × 5 cột = 20 phím)

| Hàng | Cột 1 | Cột 2 | Cột 3 | Cột 4 | Cột 5 |
| :--: | ----- | ----- | ----- | ----- | ----- |
| **R6** | `7` (`SHIFT`: `CONST`) | `8` (`SHIFT`: `CONV`) | `9` (`SHIFT`: `RESET`) | `DEL` (`SHIFT`: `INS`, `ALPHA`: `UNDO`) | `AC` (`SHIFT`: `OFF`) |
| **R7** | `4` | `5` | `6` | `×` (`SHIFT`: `nPr`, `ALPHA`: `GCD`) | `÷` (`SHIFT`: `nCr`, `ALPHA`: `LCM`) |
| **R8** | `1` | `2` | `3` | `+` (`SHIFT`: `Pol`, `ALPHA`: `Int`) | `−` (`SHIFT`: `Rec`, `ALPHA`: `Intg`) |
| **R9** | `0` (`SHIFT`: `Rnd`) | `.` (`SHIFT`: `Ran#`, `ALPHA`: `RanInt#`) | `×10^x` (`SHIFT`: `π`, `ALPHA`: `e`) | `Ans` (`SHIFT`: `%`, `ALPHA`: `PreAns`) | `=` (`SHIFT`: `≈`) |

> **Lưu ý triển khai cho Emulator UI**:
> - Một số bố cục in trên thân máy fx-580VN X (so với fx-991EX) có vài vị trí nhãn phụ đặc trưng (ví dụ `Abs` ở `SHIFT + (` trong khi `log(` có thể gọi trực tiếp từ phím `log` hoặc `SHIFT + (-)`). Trình giả lập nên tách biệt rõ lớp **Semantic Command ID** (ví dụ `CMD_ABS`, `CMD_LOG10`, `CMD_FACT`, `CMD_RECURRING_DEC`, `CMD_MOD_DIV`) khỏi lớp **Physical Keymap JSON** để có thể hiệu chỉnh đúng từng nhãn vật lý mà không ảnh hưởng tới lõi tính toán.
