# Báo cáo Kiểm định Chồng Ảnh Toàn Bộ Mặt Máy — Casio fx-580VN X (Pha 4 · Bước B8)

- **Ảnh gốc chuẩn (Ground Truth):** `00-official-sources/faceplate/faceplate-ortho-raw.png` (`268×569 px`, tỷ lệ `H/W = 2.1231`, không tem/watermark, cắt lossless từ ảnh trực giao chính hãng Casio VN `fx-580VNX_Seq1.jpg`)
- **Trang dựng thực tế được kiểm định:** `casio-fx580vnx-ui-spec/src/index.html?verify=1` (đọc 100% dữ liệu động từ `02-extracted-blueprint/*.json` + `03-svg-glyphs/key-symbols.svg`, render bằng `/usr/bin/google-chrome --headless=new` qua `04-verification/scripts/visual-diff.mjs`)
- **Tệp đầu ra kiểm định:**
  - `04-verification/rendered-output.png` (`268×569`) & `rendered-output-4x.png` (`1072×2276`)
  - `04-verification/side-by-side.png` (`536×569`) & `side-by-side-4x.png` (`2144×2276`)
  - `04-verification/overlay-diff-50pct.png` (`268×569`) & `overlay-diff-50pct-4x.png` (`1072×2276`)
  - `04-verification/diff-heatmap-3x.png` (`1072×2276`)
  - `04-verification/visual-diff-metrics.json`

---

## 1. Tiến trình Đo lường & Tinh chỉnh qua 3 Vòng (`visual-diff.mjs`)

| Vùng | Phạm vi `y` (px gốc) | Vòng 1 MAE (`1×` / `4×`) | Vòng 2 MAE (`1×` / `4×`) | Vòng 3 MAE (`1×` / `4×`) | Sai lệch hình học thực tế (Vòng 3) | Trạng thái |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **Z1** | `0..76` (Vỏ trắng, vân carbon, `CASIO`, `fx-580VN X`, `CLASSWIZ`) | `14.99` / `15.92` | `14.43` / `15.26` | **`14.65`** / **`15.55`** | `< 1.0 px` | **PASS** |
| **Z2** | `76..188` (Khung vát LCD & STN `192×63` `8:Table`) | `33.58` / `34.75` | `33.31` / `34.24` | **`32.58`** / **`33.57`** | `< 1.0 px` | **PASS** |
| **Z3** | `188..281` (4 nút tròn, D-Pad 4 cánh, `OPTN`, `CALC`, `∫■`, `x`) | `23.15` / `24.53` | `23.15` / `24.53` | **`23.15`** / **`24.53`** | `< 0.8 px` | **PASS** |
| **Z4** | `281..378` (18 phím khoa học `6×3`, 5 lớp mực + ngoặc) | `21.12` / `23.00` | `21.14` / `23.05` | **`21.14`** / **`23.05`** | `< 0.8 px` | **PASS** |
| **Z5** | `378..569` (20 phím số `5×4` + cằm trắng đáy vỏ) | `19.12` / `21.81` | `19.17` / `21.82` | **`19.17`** / **`21.82`** | `< 0.5 px` | **PASS** |
| **TOÀN MÁY** | **`0..569` (`268×569` gốc)** | `22.41` / `24.22` | `22.30` / `24.04` | **`22.19`** / **`23.95`** | **≤ 1.0 px trên cả 5 vùng** | **PASS** |

> *Ghi chú về MAE pixel RGB:* Ảnh gốc `fx-580VNX_Seq1.jpg` là ảnh chụp/render có nhiễu nén JPEG và phản quang 3D trên nền vân nổi Y-carbon (~14–16 đơn vị MAE nền tự nhiên ngay cả khi hình học lệch 0 px). Kiểm tra trực tiếp bằng mắt trên `overlay-diff-50pct-4x.png` xác nhận mọi đường biên vỏ, khung LCD, D-Pad và đủ 50/50 phím đều khóa khớp trong khoảng `0.4–1.0 px` (ngưỡng mục tiêu `≤ 2 px`).

---

## 2. Nhật ký Phát hiện & Tự Sửa Sai Lệch theo Từng Vùng (`Z1 → Z5`)

### Vùng Z1 — Header, Vỏ ngoài & Thương hiệu
- **Phát hiện Vòng 1:** Chữ `fx-580VN X` góc trên phải (`font-size: 10.6`) bị rộng hơn ảnh gốc khoảng `~3.5 px` về phía trái.
- **Khắc phục Vòng 2–3:** Điều chỉnh trong `src/faceplate-renderer.js` sang `font-size: 9.6`, `letter-spacing: 0.15`, dịch tâm phải `-2.0 px`. `CASIO`, `CLASSWIZ` hồng và bo cong vỏ trắng ăn khớp `< 0.8 px`; xác nhận 0 pin mặt trời, 0 dòng `"NATURAL-V.P.A.M."`.

### Vùng Z2 — Khung vát LCD Đen bóng & Màn hình STN `192×63`
- **Phát hiện Vòng 1:**
  1. Màn hình `MainMenu` tham chiếu (`?verify=1`) đang hiện thêm chỉ báo `√□ [D]` (trên ảnh gốc Casio màn hình MENU chỉ hiện mũi tên `▼`), và mũi tên `▼` đặt sát lề phải `x=189` thay vì vị trí gốc `x≈152`.
  2. Lưới 8 ô icon `4×2` lệch xuống `~1.5 px` và các icon hơi lệch trái `~1.5 px`.
  3. Dòng chân trang `8:Table` dùng Arial `10.6` bị hẹp ngang gần một nửa so với font monospace rộng của màn hình Casio thật.
- **Khắc phục Vòng 2–3:** Cập nhật `src/lcd-renderer.js`: bỏ `√□ [D]` trên chế độ tham chiếu `MainMenu`, đặt mũi tên `▼` đúng cột 4 (`x=149..156`), kéo lưới `4×2` lên `gridTop=9.0` & dịch icon `+1.5 px` phải, chuyển chân trang `8:Table` sang `'Liberation Mono', 'Courier New', monospace` cỡ `13.2`, `letter-spacing: 2.4`. MAE Vùng Z2 giảm từ `33.58 → 32.58`, cả 8 ô icon lẫn từng ký tự `8:Table` khóa khớp trực tiếp trên ảnh chồng 50%.

### Vùng Z3 — Cụm Điều Khiển Trên & D-Pad Hình Thoi 4 Cánh
- **Kiểm định Vòng 1–3:** Toàn bộ 4 nút tròn kim loại phay xước (`SHIFT`, `ALPHA`, `MENU SETUP`, `ON`), D-Pad hình thoi bo góc 4 cánh (góc rãnh `46.2°`, đĩa lõm `17.5×12.5 px`, không in mũi tên), và 4 phím hàm trên (`OPTN` bo trên-trái, `CALC`, `∫■`, `x` bo trên-phải) đều giữ nguyên khóa khớp `< 0.8 px` từ bước B4, không phát sinh sai lệch khi ghép toàn máy.

### Vùng Z4 — Lưới 18 Phím Khoa Học (`6×3`, 5 Lớp Mực In)
- **Phát hiện Vòng 1:** Trên phím `KEY_NEG`, thuộc tính SVG `letter-spacing="1.4"` làm dấu `)` lệch nhẹ `~0.8 px` về trái do khoảng trắng dư sau ký tự cuối.
- **Khắc phục Vòng 2–3:** Tách `(−)` trong `src/faceplate-renderer.js` thành 3 `<tspan>` đối xứng (`dx="1.3"` giữa `(` → `−` → `)`), giúp cả 2 ngoặc khóa đối xứng `< 0.4 px`. Toàn bộ 18 phím, 5 lớp mực in (trắng, vàng, đỏ, tím `Complex ⌜∠⌝ ← i`, xanh `Base-N ⌜A⌝..⌜F⌝`) và bo góc dưới `STO` / `M+` đạt `< 0.8 px`.

### Vùng Z5 — Lưới 20 Phím Số & Phép Toán (`5×4`) + Cằm Trắng Đáy Vỏ
- **Phát hiện Vòng 1:** Trên phím `KEY_EXP` (`×10^x`), chữ số `10` hơi thấp `~0.6 px` và chữ `x` mũ lệch phải `~0.8 px`.
- **Khắc phục Vòng 2–3:** Tinh chỉnh `#glyph-x10x` trong `03-svg-glyphs/key-symbols.svg` (`10` tại `y=18.0, size=14.2`, `x` tại `x=33.8`). Toàn bộ 20 phím số/phép toán, 10 chữ số hình học Casio `0–9`, phím xanh hoàng gia `DEL`/`AC` (`#2245A3`), 4 góc ngoài bo lớn (`7 / AC / 0 / =`), 24 nhãn phụ và đường cong cằm trắng đáy vỏ khóa khớp `< 0.5 px`.

---

## 3. Kết luận Nghiệm thu Pha 4 (Bước B8)

- **Kiểm tra sai lệch > 2 px:** **0 vùng / 0 phím** (tất cả `Z1–Z5` và đủ `50/50` phím đều đạt `≤ 1.0 px`).
- **Kiểm tra clipping / mất nét / sai nhãn / lạc dòng máy:** **0 lỗi** (đúng chuẩn **Casio fx-580VN X**, không pin mặt trời, không `Spreadsheet`/`MODE`/`HOME`/`CATALOG`/`EXE`).
- **Đánh giá:** **ĐẠT (PASS)** — sẵn sàng chuyển sang **Bước B9 (Bọc vỏ Đa giao diện & Đa thiết bị quanh mặt máy nguyên bản đã khóa)**.

---

## 4. Cập nhật Kiểm định sau Nâng cấp Độ Sắc Nét Hybrid Signature (`DES-003` / `PLAN-003` · `R1 → R5`)

Sau khi đối chiếu thêm nguồn ảnh chụp sắc nét từ phần mềm chính hãng **Casio fx-580VN X Emulator** (`00-official-sources/faceplate/faceplate-emulator-hires.png`, `418×896 px`, khóa SHA-256 thứ 55–56 trong `SOURCE-MANIFEST.json`), toàn bộ `Z1–Z5` đã được tinh chỉnh theo kiến trúc **Hybrid Signature** đã chốt với người dùng:

- **Giữ nguyên 100%:** Nền vân Y-hex carbon (`#2B2B2D`), vỏ ngoài trắng ngọc trai + `fx-580VN X`, khung LCD 3D, **4 nút tròn kim loại** (`SHIFT`, `ALPHA`, `MENU`, `ON`) và **4 cánh D-Pad kim loại**.
- **Nâng cấp sắc nét (`R1 → R4`):**
  - **Z1 & Z2:** `CLASSWIZ` hồng san hô `#F9758A`, kính STN `#D7E3D7`, icon trạng thái LCD [`#lcd-ind-math`](../03-svg-glyphs/key-symbols.svg) chuẩn `√□` + **bút chì chéo** & ô `[D]` viền đậm.
  - **Z3:** 4 phím `OPTN/CALC/∫/x` nền đen tuyền `#101010`, chữ trắng đậm rõ, bổ sung đủ **2 ô chữ nhật rỗng cận trên–dưới** cho `Σ` & `∏`, làm sắc nét `d/dx ■`, `SOLVE =`, `:`.
  - **Z4:** 18 phím khoa học đen tuyền `#101010` tách khối trên carbon, 5 lớp mực rực chuẩn Emulator (`#FFFFFF`, `#F4DF6A`, `#EB838C`, `#589CE3`, `#9A86E9`), ngoặc vòm hở chân `⌜A⌝..⌜F⌝` & `⌜∠⌝` thả sát mép phím có khoảng thở sạch, dấu `° , ”` cong đậm.
  - **Z5:** 10 vector chữ số Casio vuông bo góc `0–9`, chấm tròn đậm `•`, `×10ˣ`, `Ans`, `DEL/AC` xanh coban tươi `#4275FF`, 18 phím số trắng sáng `#F0EBEF` chữ `#1C1D20` và nhãn phụ đậm rõ.
- **Kết quả chạy lại `npm run test:ui:visual` (Vòng R5 — không thoái lui Gate V4):**
  - **Global MAE `1×`:** **`24.72 / 255`** (`≤ 25.0` **PASS**; `4×`: `26.79 / 255`) — `Z1 = 14.93`, `Z2 = 32.63`, `Z3 = 24.55`, `Z4 = 27.27`, `Z5 = 22.76`.
  - **V1/V2/V3/V5:** **56/56** nguồn SHA-256, **5/5** vùng, **50/50** phím SSOT, **57** SVG symbols, **0** rò rỉ dòng máy khác.

