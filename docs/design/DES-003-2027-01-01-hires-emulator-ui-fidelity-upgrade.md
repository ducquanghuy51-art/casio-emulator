# DES-003: Nâng Cấp Độ Sắc Nét Phím, Mực In & Ký Hiệu Theo Chuẩn Casio fx-580VN X Emulator Hi-Res (Hybrid Signature Architecture)

- **Mã tài liệu:** `DES-003` (v1.1 — đã khóa theo yêu cầu người dùng)
- **Ngày tạo:** `2027-01-01`
- **Trạng thái:** `UPDATED_AWAITING_OK` (chờ người dùng gõ `OK` để thực thi `PLAN-003` từ Bước R1)
- **Kế thừa & Mở rộng:** [DES-002-2027-01-01-casio-fx580vnx-authentic-ui-and-lcd-spec.md](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/design/DES-002-2027-01-01-casio-fx580vnx-authentic-ui-and-lcd-spec.md), [REV-004-2027-01-01-authentic-ui-visual-diff-audit.md](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/reviews/REV-004-2027-01-01-authentic-ui-visual-diff-audit.md)
- **Nguồn Ground Truth tham chiếu kép (đã khóa SHA-256 trong `SOURCE-MANIFEST.json`):**
  1. **Ảnh máy thật chính hãng (giữ hệ vật liệu vỏ/nền/kim loại):** [`faceplate-ortho-raw.png`](file:///home/antigravity/ducquanghuy51-art/casio-emulator/casio-fx580vnx-ui-spec/00-official-sources/faceplate/faceplate-ortho-raw.png) (`268×569 px`)
  2. **Ảnh chụp phần mềm Casio fx-580VN X Emulator Hi-Res (chuẩn sắc nét cho phím, mực in, chữ số, icon LCD & vector SVG):** [`faceplate-emulator-hires.png`](file:///home/antigravity/ducquanghuy51-art/casio-emulator/casio-fx580vnx-ui-spec/00-official-sources/faceplate/faceplate-emulator-hires.png) (`418×896 px`, cắt bỏ viền xám `#ACAAAD` từ [`emulator-screenshot-raw.png`](file:///home/antigravity/ducquanghuy51-art/casio-emulator/casio-fx580vnx-ui-spec/00-official-sources/faceplate/emulator-screenshot-raw.png))

---

## 1. Quyết Định Kiến Trúc Đã Chốt Với Người Dùng (Hybrid Signature)

Kết hợp **phần thân công nghiệp cao cấp của máy thật** (vốn đã được người dùng ưng ý) với **độ sắc nét, tương phản chữ và độ chính xác vi ký hiệu của phần mềm Casio Emulator chính hãng**:

### A. GIỮ NGUYÊN 100% NHƯ HIỆN TẠI (KHÔNG THAY ĐỔI)
1. **Nền mặt máy & vỏ ngoài:** Giữ nguyên mặt nền **vân Y-hex carbon** (`#2B2B2D`, `pattern-carbon-y`), vỏ ngoài trắng ngọc trai (`#ECEBEC` / `#D5D4D7`), và nhãn mã máy **`fx-580VN X`** góc trên phải.
2. **4 nút điều hướng D-Pad (Lên / Xuống / Trái / Phải):** Giữ nguyên hình khối, kích thước, hiệu ứng kim loại chrome 4 cánh và hốc thoi đen ở giữa.
3. **4 nút tròn điều khiển (`SHIFT`, `ALPHA`, `MENU`, `ON`):** Giữ nguyên kích thước (`20.0 px` trên `268×569`), vị trí và vật liệu kim loại tia nắng 3D như hiện tại.

### B. NÂNG CẤP SẮC NÉT THEO CHUẨN `faceplate-emulator-hires.png`
1. **Z1 Header & Z2 LCD:**
   - Giữ nền carbon và khung vỏ, nâng cấp logo **`CLASSWIZ`** lên màu hồng san hô sắc nét **`#F9758A`** (thay vì `#B6667E` bị tối) và tinh chỉnh nét `CASIO` cho sắc cạnh hơn.
   - Giữ khung LCD 3D sang trọng, nâng cấp nền kính LCD STN sạch hơn (`#D7E3D7`) và vẽ lại chuẩn 1:1 **icon trạng thái `IND_MATH` = `√□` có cây bút chì chéo chạm góc phải dưới ô vuông** cùng ô **`[D]` / `[R]` / `[G]`** viền đậm sắc nét (truy vết trực tiếp từ `micro_lcd_status_4x.png`).
2. **Z3 — CHỈ nâng cấp nhãn chữ phía trên & 4 phím hàng `OPTN`, `CALC`, `∫□■`, `x`:**
   - 4 nút tròn & D-Pad **giữ nguyên 100%**.
   - Tăng độ sáng & độ rõ của 4 nhãn phía trên nút tròn (`SHIFT` `#F4DF6A`, `ALPHA` `#EB838C`, `MENU SETUP`, `ON`).
   - Đổi 4 phím `OPTN`, `CALC`, `∫□■`, `x` sang nắp **đen tuyền `#101010`** có viền nổi nhẹ ăn khớp nền carbon, tăng ~20% cỡ & độ đậm chữ/ký hiệu trắng trên mặt phím.
   - **Sửa thiếu sót vi chi tiết:** Bổ sung **2 ô chữ nhật rỗng cận trên và cận dưới** cho `#glyph-sum` (`Σ`) và `#glyph-prod` (`∏`) phía trên phím `x`, đồng thời sắc nét hóa `#glyph-deriv` (`d/dx ■`) phía trên phím `∫`.
3. **Z4 — 18 Phím Khoa Học (`■/□` .. `M+`):**
   - Nâng cấp nắp phím từ xám tối `#343838` (dễ chìm vào nền carbon) sang **đen tuyền `#101010`** có đường gờ bắt sáng tinh tế (`#2C2F33` trên / `#08090A` dưới) để tách khối rõ rệt trên nền carbon.
   - Tăng cỡ & độ sáng **5 lớp mực in** theo đúng mã màu đo từ pixel Emulator:
     - Mực chính mặt phím: **`#FFFFFF`** (+18–22% cỡ/độ đậm, sắc nét các ký hiệu `■/□`, `√■`, `x²`, `x^■`, `log_■□`, `ln`, `(−)`, `° ’ ”`, `x⁻¹`, `sin`, `cos`, `tan`, `STO`, `ENG`, `(`, `)`, `S⇔D`, `M+`).
     - Mực `SHIFT` vàng ấm: **`#F4DF6A`** (cũ `#D5C38A`).
     - Mực `ALPHA` hồng san hô: **`#EB838C`** (cũ `#C66C85`).
     - Mực `Base-N` xanh dương tươi: **`#589CE3`** (cũ `#6BA3D6`).
     - Mực `Complex` tím oải hương: **`#9A86E9`** (cũ `#8771D6`).
   - **Sửa hình dáng ngoặc Base-N & Complex:** Đổi ngoặc `[A]..[F]` và `[∠]` từ ngoặc vuông đóng đáy sang **ngoặc vòm góc trên hở chân `⌜A⌝..⌜F⌝` và `⌜∠⌝`** có 2 chân dọc kéo thẳng chạm mép trên nắp phím (khớp 100% ảnh phóng đại 4×).
4. **Z5 — 20 Phím Số & Phép Toán (`7` .. `=`):**
   - **10 Vector Chữ Số Casio Vuông-Bo-Góc (`#glyph-num-0` .. `#glyph-num-9`):** Vẽ trực tiếp bằng SVG path theo dáng chữ số Casio ClassWiz (đỉnh/đáy phẳng, cạnh thẳng, góc bo mềm kiểu Eurostile) để hiển thị đồng nhất 100% trên mọi hệ điều hành (Windows/macOS/Linux/Android/iOS), kèm chấm tròn đậm **`#glyph-dot` (`•`)** cho `KEY_DOT` và `×10ˣ`, `Ans` sắc nét.
   - **`DEL` và `AC`:** Nâng cấp sang **xanh coban tươi `#4275FF`** (gradient tinh tế `#4F80FF → #3A6BF2 → #2B59D8` để giữ chiều sâu 3D ăn khớp nền carbon + nút chrome, thay cho xanh đậm tối `#2245A3`).
   - **18 phím số & phép toán trắng:** Nền sáng sạch hơn **`#F0EBEF`** (gradient rất nhẹ `#F5F2F5 → #ECE9EC → #DFDDE0`) với chữ than đậm `#1E1F22` tương phản cao.
   - Tăng cỡ & độ sáng nhãn `SHIFT`/`ALPHA` phía trên phím số (`CONST`, `CONV`, `RESET`, `INS`, `UNDO`, `OFF`, `nPr/GCD`, `nCr/LCM`, `Pol/Int`, `Rec/Intg`, `Rnd`, `Ran#/RanInt`, `π/e`, `%/PreAns`, `≈`).

---

## 2. Bảng Màu Mực & Nắp Phím Nâng Cấp (`palette-and-materials.json` v1.1)

| Thành phần | Trạng thái | Giá trị áp dụng |
| --- | --- | --- |
| Nền mặt máy `faceplate_carbon` | **GIỮ NGUYÊN** | `#2B2B2D` + vân Y-hex carbon `15×9 px` |
| Vỏ ngoài `outer_shell_white` | **GIỮ NGUYÊN** | `#ECEBEC` / `#D5D4D7` + `fx-580VN X` |
| 4 nút tròn `round_metallic_control` | **GIỮ NGUYÊN** | Chrome tia nắng `#FFFFFF → #A6AAB2 → #383B42` (`d = 20.0 px`) |
| 4 cánh D-Pad `dpad_metallic` | **GIỮ NGUYÊN** | Chrome 4 cánh `#F5F7FA → #9EA3AD → #3E424A`, tâm `#171717` |
| 22 nắp phím khoa học `scientific_dark` | **NÂNG CẤP** | Đen tuyền `#101010` (gờ trên `#2C2F33`, gờ dưới `#08090A`) |
| 2 phím `DEL` / `AC` `del_ac_royal_blue` | **NÂNG CẤP** | Xanh coban sáng `#4F80FF → #4275FF → #2F60E0` |
| 18 phím số `numeric_silver_white` | **NÂNG CẤP** | Trắng sữa sạch `#F5F2F5 → #F0EBEF → #DFDDE0`, chữ `#1E1F22` |
| `brand_classwiz_pink` | **NÂNG CẤP** | `#F9758A` |
| `ink_shift_yellow` | **NÂNG CẤP** | `#F4DF6A` |
| `ink_alpha_pink_red` | **NÂNG CẤP** | `#EB838C` |
| `ink_basen_blue` | **NÂNG CẤP** | `#589CE3` |
| `ink_complex_purple` | **NÂNG CẤP** | `#9A86E9` |

---

## 3. Tiêu Chí Kiểm Định (Verification Gates)

1. **Gate V1–V3, V5:** Tiếp tục PASS 100% (56 nguồn SHA-256, 5/5 vùng, 50/50 phím SSOT, 0 rò rỉ dòng máy khác).
2. **Gate V4 — Không thoái lui máy thật:** So khớp toàn máy với `faceplate-ortho-raw.png` (`268×569`) giữ **`Global MAE ≤ 25.0 / 255`** (do giữ nguyên nền carbon + 4 nút tròn + D-Pad và tọa độ phím!).
3. **Gate V4-Sharpness — Kiểm định mắt từng vùng so với `faceplate-emulator-hires.png` (`418×896`):** Sau mỗi bước `R1..R4`, tạo ảnh phóng to cạnh-nhau & chồng mờ 50% riêng cho từng vùng để người dùng đối chiếu độ sắc nét chữ/mực/ký hiệu trực tiếp bằng mắt trước khi bấm `OK`.
4. **Gate G1–G7 (Backend):** 100% không đổi và tiếp tục PASS qua `npm run test:all`.
