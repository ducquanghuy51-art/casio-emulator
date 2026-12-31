# Quy chuẩn Ký hiệu Phím (Keystroke Notation) — Casio fx-580VN X

> Trạng thái xác thực tài liệu: `VERIFIED_OFFICIAL` (chuẩn nội bộ SSOT đồng bộ với `02-core-data/keymap.json`).

Tài liệu này định nghĩa 3 chuẩn ký hiệu đồng bộ cho toàn bộ kho tri thức `casio-fx580vnx-kb`:
1. **Token chuẩn máy đọc được (`key_id`)** — dùng trong JSON (`02-core-data/`, `05-golden-tests/`) và kiểm định bởi `scripts/verify-key-tokens.mjs`.
2. **Ký hiệu đọc trực quan (Human-readable)** — dùng trong tài liệu hướng dẫn (`03-specs/`).
3. **Macro LaTeX** — dùng khi biên soạn giáo trình / tài liệu in ấn.

---

## 1. Quy tắc viết chuỗi phím

### 1.1 Quy tắc tổ hợp phím phụ
- Phím chức năng chính: `[KEY]` (ví dụ `[MENU]`, `[OPTN]`, `[sin]`, `[x]`, `[=]`).
- Phím phụ màu vàng (`SHIFT`): `[SHIFT] [KEY] (Chức năng)` — ví dụ `[SHIFT] [MENU] (SETUP)`, `[SHIFT] [STO] (RECALL)`, `[SHIFT] [sin] (sin⁻¹)`.
- Phím phụ màu đỏ (`ALPHA`): `[ALPHA] [KEY] (Ký hiệu)` — ví dụ `[ALPHA] [CALC] (=)`, `[ALPHA] [(-)] (A)`, `[ALPHA] [∫dx] (:)`.
- Chọn mục trong menu số: `[1] (Calculate)`, `[2] (Complex)`. Phần trong ngoặc đơn là **nhãn mô tả giúp người đọc hiểu**, không phải phím bấm thêm.
- Trong mảng JSON `keystrokes`: **CHỈ** dùng mã `key_id` chuẩn có trong `02-core-data/keymap.json` (ví dụ `["KEY_SHIFT", "KEY_MENU", "KEY_2", "KEY_1"]`), không viết chuỗi ghép kiểu `"SHIFT+MENU"`.

### 1.2 Quy tắc khai báo Tiền điều kiện bắt buộc (Mandatory Preconditions)
Mọi ví dụ trong `03-specs/` phải bắt đầu bằng khung chuẩn:
```text
Preconditions:
- Mode: MODE_1_CALCULATE (1: Calculate)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```

---

## 2. Bảng ánh xạ đầy đủ 50 `key_id` ↔ Human-readable ↔ LaTeX Macro

### 2.1 Nhóm điều khiển & điều hướng (`control_pad`, `dpad`)

| `key_id` | Human-readable | LaTeX Macro | Chức năng chính |
| -------- | -------------- | ----------- | --------------- |
| `KEY_SHIFT` | `[SHIFT]` | `\casioKey{SHIFT}` | Bật lớp chức năng vàng |
| `KEY_ALPHA` | `[ALPHA]` | `\casioKey{ALPHA}` | Bật lớp ký hiệu đỏ |
| `KEY_UP` | `[▲]` | `\casioKey{\blacktriangle}` | Cuộn / di chuyển lên |
| `KEY_DOWN` | `[▼]` | `\casioKey{\blacktriangledown}` | Cuộn / di chuyển xuống |
| `KEY_LEFT` | `[◀]` | `\casioKey{\blacktriangleleft}` | Di chuyển trái (`SHIFT+◀`: đầu khung mẫu) |
| `KEY_RIGHT` | `[▶]` | `\casioKey{\blacktriangleright}` | Di chuyển phải (`SHIFT+▶`: cuối khung mẫu) |
| `KEY_MENU` | `[MENU]` | `\casioKey{MENU}` | Mở menu 12 chế độ (`SHIFT`: `SETUP`) |
| `KEY_ON` | `[ON]` | `\casioKey{ON}` | Bật nguồn |
| `KEY_OPTN` | `[OPTN]` | `\casioKey{OPTN}` | Mở menu tùy chọn theo chế độ |
| `KEY_CALC` | `[CALC]` | `\casioKey{CALC}` | Tính giá trị biểu thức (`SHIFT`: `SOLVE`, `ALPHA`: `=`) |
| `KEY_INT` | `[∫dx]` | `\casioKey{\int\square}` | Tích phân (`SHIFT`: `d/dx`, `ALPHA`: `:`) |
| `KEY_X` | `[x]` | `\casioKey{x}` | Nhập biến `x` độc lập |

### 2.2 Nhóm hàm khoa học & biến (`function_pad`)

| `key_id` | Human-readable | LaTeX Macro | Chức năng chính |
| -------- | -------------- | ----------- | --------------- |
| `KEY_FRAC` | `[■/□]` | `\casioKey{\frac{\square}{\square}}` | Phân số (`SHIFT`: hỗn số, `ALPHA`: `÷R`) |
| `KEY_SQRT` | `[√■]` | `\casioKey{\sqrt{\square}}` | Căn bậc hai (`SHIFT`: `∛■`) |
| `KEY_SQR` | `[x²]` | `\casioKey{x^2}` | Bình phương (`SHIFT`: `x³`, `ALPHA`: `0.□`, Base-N: `DEC`) |
| `KEY_POW` | `[x^■]` | `\casioKey{x^\square}` | Lũy thừa (`SHIFT`: `■√□`, Base-N: `HEX`) |
| `KEY_LOG_BASE` | `[log_■□]` | `\casioKey{\log_\square\square}` | Lôgarit cơ số tùy chọn (`SHIFT`: `10^■`, Base-N: `BIN`) |
| `KEY_LN` | `[ln]` | `\casioKey{\ln}` | Lôgarit tự nhiên (`SHIFT`: `e^■`, Base-N: `OCT`) |
| `KEY_NEG` | `[(-)]` | `\casioKey{(-)}` | Dấu âm đơn ngôi (`ALPHA`: `A`, MENU: `A`) |
| `KEY_DMS` | `[°′″]` | `\casioKey{^\circ\,'\,"}` | Độ/phút/giây (`SHIFT`: `FACT`, `ALPHA`: `B`, MENU: `B`) |
| `KEY_INV` | `[x⁻¹]` | `\casioKey{x^{-1}}` | Nghịch đảo (`SHIFT`: `x!`, `ALPHA`: `C`, MENU: `C`) |
| `KEY_SIN` | `[sin]` | `\casioKey{\sin}` | Sin (`SHIFT`: `sin⁻¹`, `ALPHA`: `D`) |
| `KEY_COS` | `[cos]` | `\casioKey{\cos}` | Cos (`SHIFT`: `cos⁻¹`, `ALPHA`: `E`) |
| `KEY_TAN` | `[tan]` | `\casioKey{\tan}` | Tan (`SHIFT`: `tan⁻¹`, `ALPHA`: `F`) |
| `KEY_STO` | `[STO]` | `\casioKey{STO}` | Lưu vào biến (`SHIFT`: `RECALL`) |
| `KEY_ENG` | `[ENG]` | `\casioKey{ENG}` | Ký pháp kỹ thuật (`SHIFT`: `←`/`∠`, Complex: `i`) |
| `KEY_LPAREN` | `[(]` | `\casioKey{(}` | Mở ngoặc (`SHIFT`: `Abs`, `ALPHA`: `x`) |
| `KEY_RPAREN` | `[)]` | `\casioKey{)}` | Đóng ngoặc (`SHIFT`: `,`, `ALPHA`: `y`) |
| `KEY_SD` | `[S⇔D]` | `\casioKey{S{\Leftrightarrow}D}` | Đổi dạng hiển thị (`SHIFT`: `a b/c ⇔ d/c`, `ALPHA`: `z`) |
| `KEY_MPLUS` | `[M+]` | `\casioKey{M+}` | Cộng vào `M` (`SHIFT`: `M−`, `ALPHA`: `M`) |

### 2.3 Nhóm bàn phím số & toán tử (`numpad`)

| `key_id` | Human-readable | LaTeX Macro | Chức năng chính |
| -------- | -------------- | ----------- | --------------- |
| `KEY_7` | `[7]` | `\casioKey{7}` | Số 7 (`SHIFT`: `CONST`) |
| `KEY_8` | `[8]` | `\casioKey{8}` | Số 8 (`SHIFT`: `CONV`) |
| `KEY_9` | `[9]` | `\casioKey{9}` | Số 9 (`SHIFT`: `RESET`) |
| `KEY_DEL` | `[DEL]` | `\casioKey{DEL}` | Xóa ký tự (`SHIFT`: `INS`, `ALPHA`: `UNDO`) |
| `KEY_AC` | `[AC]` | `\casioKey{AC}` | Xóa màn hình (`SHIFT`: `OFF`) |
| `KEY_4` | `[4]` | `\casioKey{4}` | Số 4 |
| `KEY_5` | `[5]` | `\casioKey{5}` | Số 5 |
| `KEY_6` | `[6]` | `\casioKey{6}` | Số 6 |
| `KEY_MUL` | `[×]` | `\casioKey{\times}` | Nhân (`SHIFT`: `nPr`, `ALPHA`: `GCD`) |
| `KEY_DIV` | `[÷]` | `\casioKey{\div}` | Chia (`SHIFT`: `nCr`, `ALPHA`: `LCM`) |
| `KEY_1` | `[1]` | `\casioKey{1}` | Số 1 |
| `KEY_2` | `[2]` | `\casioKey{2}` | Số 2 |
| `KEY_3` | `[3]` | `\casioKey{3}` | Số 3 |
| `KEY_PLUS` | `[+]` | `\casioKey{+}` | Cộng (`SHIFT`: `Pol`, `ALPHA`: `Int`) |
| `KEY_MINUS` | `[−]` | `\casioKey{-}` | Trừ (`SHIFT`: `Rec`, `ALPHA`: `Intg`) |
| `KEY_0` | `[0]` | `\casioKey{0}` | Số 0 (`SHIFT`: `Rnd`) |
| `KEY_DOT` | `[.]` | `\casioKey{.}` | Dấu thập phân (`SHIFT`: `Ran#`, `ALPHA`: `RanInt#`) |
| `KEY_EXP` | `[×10^x]` | `\casioKey{\times 10^x}` | Lũy thừa 10 (`SHIFT`: `π`, `ALPHA`: `e`) |
| `KEY_ANS` | `[Ans]` | `\casioKey{Ans}` | Kết quả gần nhất (`SHIFT`: `%`, `ALPHA`: `PreAns`) |
| `KEY_EQ` | `[=]` | `\casioKey{=}` | Thực thi (`SHIFT`: `≈`) |

**Tổng cộng:** `12 + 18 + 20 = 50` phím vật lý (khớp tuyệt đối với `02-core-data/keymap.json`).

## 3. Quy ước `mode_id` chuẩn (12 chế độ)

| `mode_id` | Mã phím `MENU` | Tên EN | Tên VI |
| --------- | :------------: | ------ | ------ |
| `MODE_1_CALCULATE` | `1` | Calculate | Tính toán thường |
| `MODE_2_COMPLEX` | `2` | Complex | Số phức |
| `MODE_3_BASE_N` | `3` | Base-N | Hệ đếm cơ số n |
| `MODE_4_MATRIX` | `4` | Matrix | Ma trận |
| `MODE_5_VECTOR` | `5` | Vector | Vectơ |
| `MODE_6_STATISTICS` | `6` | Statistics | Thống kê |
| `MODE_7_DISTRIBUTION` | `7` | Distribution | Phân phối |
| `MODE_8_TABLE` | `8` | Table | Bảng giá trị |
| `MODE_9_EQUATION_FUNC` | `9` | Equation/Func | Phương trình/Hệ PT |
| `MODE_A_INEQUALITY` | `A` (`KEY_NEG`) | Inequality | Bất phương trình |
| `MODE_B_VERIFY` | `B` (`KEY_DMS`) | Verify | Kiểm chứng Đúng/Sai |
| `MODE_C_RATIO` | `C` (`KEY_INV`) | Ratio | Tỉ lệ thức |
