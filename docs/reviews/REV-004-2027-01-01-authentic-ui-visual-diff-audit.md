# REV-004 — Nghiệm thu Bộ Nguồn Chuẩn Thị Giác, Giao Diện Data-Driven Nguyên Bản & Studio Đa Thiết Bị (Casio fx-580VN X)

- **Mã báo cáo:** `REV-004-2027-01-01-authentic-ui-visual-diff-audit`
- **Ngày nghiệm thu:** `2027-01-01`
- **Tài liệu thiết kế & kế hoạch tham chiếu:**
  - `docs/design/DES-002-2027-01-01-casio-fx580vnx-authentic-ui-and-lcd-spec.md`
  - `docs/plans/PLAN-002-2027-01-01-zone-by-zone-ui-extraction-and-build.md`
- **Lộ trình duyệt mắt đã hoàn tất:** `B0 → B1 → B2 → B3 → B4 → B5 → B6 → B7 → B8 → B9 → B10` (mỗi bước đều được người dùng kiểm tra chồng ảnh trực tiếp và xác nhận `OK` trước khi chuyển tiếp).

---

## 1. Bảng Tổng Hợp 12 Cổng Kiểm Định (Backend G1–G7 + Visual V1–V5)

| Cổng | Phạm vi kiểm định | Lệnh chạy kiểm chứng | Kết quả thực đo | Trạng thái |
| :---: | :--- | :--- | :--- | :---: |
| **G1** | SSOT Schema, Key Tokens, Model-Lock | `npm run test:ssot` | 12 JSON, 50/50 phím, 47 hằng số, 40 đổi đơn vị, 17 `NEEDS_HARDWARE_CHECK` giữ nguyên | **PASS** |
| **G2** | Clippy `-D warnings` + Rust Unit + Coverage | `npm run clippy && npm run test:coverage` | 0 warnings; `kernel/ 96.90%`, `parser/ 96.58%`, `TOTAL 90.24%` lines | **PASS** |
| **G3** | Conformance Suite (Native CLI + WASM) | `npm run test:conformance:all && npm run test:wasm:conformance` | 100% PASS (đủ 12 chế độ `1–9, A–C`) | **PASS** |
| **G4** | Golden Keystroke Tests (Native + WASM) | `npm run test:golden && npm run test:wasm:golden` | 36/36 PASS | **PASS** |
| **G5** | Native ↔ WASM Bit-for-Bit Parity + C FFI | `npm run test:parity && npm run test:ffi` | 100% bit-for-bit parity, 0 crash/leak | **PASS** |
| **G6** | 12 Nhóm Property Invariants + 50.000 Fuzz | `npm run test:fuzz` | 0 panic, 0 NaN/Inf/`-0`, chạy `< 0.6s` | **PASS** |
| **G7** | Hiệu năng Native & WASM (DES-001 §6.1) | `npm run bench:g7` | Mọi phép toán trong ngân sách (`≤ 200 µs/op`) | **PASS** |
| **V1** | Khóa nguồn chính hãng & kiểm SHA-256 | `npm run test:ui:integrity` | **54 / 54** tệp trong `SOURCE-MANIFEST.json` khớp SHA-256 100% (`fx-580VNX_Seq1.jpg`, `faceplate-ortho-raw.png`, `fx-580VNX_VI.pdf`, 51 PNG LCD) | **PASS** |
| **V2** | Cắt 5 vùng & Hình học vỏ/phím `Z1–Z5` | `npm run test:ui:integrity` | Đủ 5 ảnh crop 4× (`z1..z5`), đủ 5 vùng trong `geometry.json`, `solar_panel: false` | **PASS** |
| **V3** | Ma trận 50/50 phím & 56 SVG Symbol | `npm run test:ui:integrity` | `50/50` `key_id` khớp 100% SSOT `keymap.json`; **56 SVG symbol** (42 glyph phím gồm bộ số hình học `0–9`, 12 icon MENU 1:1, 2 logo) | **PASS** |
| **V4** | Chồng ảnh toàn máy tự động (3 vòng) | `npm run test:ui:visual` | `Global MAE 1× = 22.19/255`, `4× = 23.95/255` (`Z1: 14.65`, `Z2: 32.58`, `Z3: 23.15`, `Z4: 21.14`, `Z5: 19.17`); mọi vùng `≤ 1.0 px` | **PASS** |
| **V5** | Khóa dòng máy UI & Chạy sống WASM trên Chrome | `npm run test:ui:integrity` + Chrome live audit | 0 rò rỉ `Spreadsheet`/`fx-991EX`/`fx-880BTG`/`fx-570VN`/`CATALOG`/`EXE`; 0 lỗi console ở cả `src/index.html` và `src/studio.html` | **PASS** |

---

## 2. Danh mục Sản phẩm Bàn giao (`casio-fx580vnx-ui-spec/`)

1. **Nguồn chính thống khóa hash (`00-official-sources/`):**
   - `SOURCE-MANIFEST.json` (54 nguồn chính hãng từ `casio.com` / `support.casio.com` kèm SHA-256).
   - `faceplate/fx-580VNX_Seq1.jpg` (`720×600`) & `faceplate/faceplate-ortho-raw.png` (`268×569`, cắt lossless).
   - `manuals/fx-580VNX_VI.pdf` (`4.08 MB`) & `lcd-screens/*.png` (51 ảnh màn hình/icon LCD chính hãng).
2. **Ảnh cắt 5 vùng (`01-zone-crops/`):** `z1-header-bezel.png` → `z5-numeric-pad.png`, `_zones-ruler-grid.png`, `_raw-color-samples.json`.
3. **Đặc tả trích xuất chuẩn (`02-extracted-blueprint/` & `03-svg-glyphs/`):**
   - `geometry.json` (đủ đường dẫn vỏ trắng/carbon + `Z1–Z5` theo px gốc & `%`).
   - `palette-and-materials.json` (đủ 5 lớp mực in: trắng, vàng `SHIFT`, đỏ `ALPHA`, tím `Complex`, xanh `Base-N`).
   - `keycaps-matrix.json` (đủ `50/50` phím vật lý + ngoặc góc `⌜A⌝..⌜F⌝`, `⌜∠⌝`).
   - `lcd-layout-tokens.json` (`192×63`, 17 chỉ báo, 6 mẫu màn hình chuẩn & lưới MENU `4×2`).
   - `03-svg-glyphs/key-symbols.svg` (56 symbol vector thống nhất nét).
4. **Mã nguồn giao diện Data-Driven & Multi-UI Studio (`src/`):**
   - `src/index.html`, `src/faceplate-renderer.js`, `src/lcd-renderer.js`, `src/keyboard-map.js`, `src/styles.css` (hỗ trợ `?verify=1` cho kiểm định chồng ảnh tự động).
   - `src/studio.html`, `src/studio.css` (4 chế độ thiết bị `Desktop Studio / Tablet / Mobile 1 Tay / Compact Dock`, 3 skin ngoài `ClassWiz Gốc / Midnight / Daylight`, Presenter LCD phóng lớn đồng bộ, Keylog + Phát lại, Lịch sử phép tính, Bộ nhớ biến).
5. **Hệ thống kiểm định tự động (`04-verification/`):**
   - `scripts/slice-zones.py`, `scripts/visual-diff.mjs`, `scripts/verify-ui-spec.mjs`, `scripts/render-z4-preview.py`, `scripts/render-z5-preview.py`.
   - `audit-report.md`, `visual-diff-metrics.json`, `rendered-output.png`, `side-by-side.png`, `overlay-diff-50pct.png` (bản 1× & 4×), `diff-heatmap-3x.png`.

---

## 3. Phát hiện Quan trọng về Phần Cứng vs SSOT (`NEEDS_HARDWARE_CHECK`)

Theo quy tắc bất biến của dự án, toàn bộ 17 mục `NEEDS_HARDWARE_CHECK` trong `casio-fx580vnx-kb/` **được giữ nguyên trạng thái**, chưa tự ý chỉnh sửa. Tuy nhiên, ảnh mặt trước trực giao chính hãng Casio (`fx-580VNX_Seq1.jpg`) đã cung cấp bằng chứng thị giác trực tiếp cho **6 mục in ấn trên mặt phím**:

- **Điểm sai khác cần chú ý:** Trên ảnh mặt máy chính hãng Casio fx-580VN X, ký hiệu số thập phân tuần hoàn màu đỏ `(■)` in trên phím **`√■` (`ALPHA + √■`)**, còn trên phím `x²` là `x³` (vàng) và `DEC` (xanh) — trong khi `casio-fx580vnx-kb/02-core-data/keymap.json` đang gắn cờ `NEEDS_HARDWARE_CHECK` và tạm đặt `(■)` ở `ALPHA + x²`. Giao diện UI hiện vẽ **100% đúng mặt máy chính hãng**; khi có xác nhận bổ sung từ người dùng/máy thật cầm tay, có thể đồng bộ 1 dòng mapping `ALPHA+KEY_SQRT` trong `casio-core` và `keymap.json`.
- **5 mục khớp đúng dự đoán:** `SHIFT+x = Σ■` & `ALPHA+x = ∏■`, `SHIFT+log_■□ = 10^■`, `SHIFT+(−) = log`, `SHIFT+( = Abs`, `ALPHA+( / ) / S⇔D = x / y / z`.

---

## 4. Kết luận GO / NO-GO

- **Quyết định:** **GO (ĐẠT TOÀN DIỆN — 12/12 CỔNG G1–G7 & V1–V5 PASS 100%).**
- Bộ mã nguồn hoàn toàn sẵn sàng để đóng gói phát hành đa nền tảng:
  - **Web / PWA:** triển khai trực tiếp `casio-fx580vnx-ui-spec/src/studio.html` + `packages/web-sdk/dist/casio_wasm.wasm`.
  - **Desktop (Windows / macOS / Linux):** bọc bằng **Tauri v2** dùng chính giao diện `src/studio.html` kết nối WASM hoặc `crates/casio-ffi`.
  - **Mobile (Android / iOS):** bọc WebView/Capacitor với bố cục `Mobile 1 Tay` hoặc dựng widget Flutter đọc trực tiếp `02-extracted-blueprint/*.json` + `crates/casio-ffi`.
