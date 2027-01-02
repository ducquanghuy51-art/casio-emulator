# DES-005: Kiến Trúc Lõi Màn Hình LCD Pixel-Exact `194×73` (STN Light & OLED Dark) cho Casio fx-580VN X

- **Mã tài liệu:** `DES-005`
- **Ngày tạo:** `2027-01-02`
- **Trạng thái:** Đã hoàn thiện thiết kế — sẵn sàng triển khai theo [`PLAN-005`](../plans/PLAN-005-2027-01-02-pixel-exact-lcd-implementation.md)
- **Kế thừa & liên kết:**
  - [`DES-002`](./DES-002-2027-01-01-casio-fx580vnx-authentic-ui-and-lcd-spec.md) (Visual Spec & LCD bản đầu)
  - [`DES-004`](./DES-004-2027-01-01-modular-multi-model-composable-platform.md) (Nền tảng 4 trục tách rời: Backend / Faceplate / LCD / Shell)
  - [`docs/lcd-reference-inventory.md`](../lcd-reference-inventory.md) (Kiểm kê 261 ảnh gốc LCD & ma trận độ phủ)
  - [`MANIFEST.json`](../../casio-fx580vnx-ui-spec/00-official-sources/lcd-references/MANIFEST.json) (210 ảnh Tier A `582×219` + 51 ảnh Tier B)
- **Khóa danh tính phần cứng:** `Casio fx-580VN X` (Vietnam ClassWiz Edition — **không** trộn tính năng/phím của các dòng Casio khác).

---

## 1. Bối Cảnh & Lý Do Thiết Kế Lại Lõi LCD

Bộ 3 plugin LCD hiện tại (`stn-classic-192x63`, `stn-math2d-svg`, `high-contrast-oled`) đều dựa trên [`casio-fx580vnx-ui-spec/src/lcd-renderer.js`](../../casio-fx580vnx-ui-spec/src/lcd-renderer.js) (xây dựng từ `DES-002` bằng SVG text + font hệ thống). Đối chiếu trực tiếp với **210 ảnh chụp pixel-exact (`582×219`)** vừa thu thập từ phần mềm giả lập chính hãng Casio fx-580VN X cho thấy **8 sai lệch cấu trúc không thể khắc phục bằng tinh chỉnh SVG text**:

| # | Sai lệch ở `lcd-renderer.js` cũ (`DES-002`) | Sự thật phần cứng đo từ 210 ảnh Tier A |
| :---: | --- | --- |
| 1 | Nén thanh trạng thái (`10` hàng) **bên trong** `192×63`, làm mất 10 hàng dot-matrix | Lưới tổng là **`194 × 73`** (`582 × 219 @ 3×`): **9 hàng trên (`y=0..26`) là dải điện cực cố định** nằm riêng phía trên; ma trận **đủ `192 × 63` (`x=3..578, y=27..215`)** thuần 1-bit + lề `1 px` trái/phải/đáy |
| 2 | Dùng font hệ thống (`Arial`, `Liberation Mono`) nên mỗi OS/trình duyệt vẽ lệch kích thước & răng cưa khác nhau | Toàn bộ ma trận `192×63` dùng **bitmap pixel cứng 1-bit** (`11×12` chính, `9 px` nén 5 dòng, siêu nhỏ 6 dòng, mini superscript/subscript) |
| 3 | `[D]/[R]/[G]` vẽ 1 ô viền rỗng dùng chung; `STO` & `Disp` vẽ chữ text; `FIX/SCI/E` đóng khung | `[D]`/`[R]`/`[G]` là **3 ô vuông bo góc nền đen chữ trắng đứng kề nhau**; `STO` là icon **`→[x]`**; `Disp` là icon tạm dừng **`[||]`**; `FIX`/`SCI`/`E` là chữ đậm không khung |
| 4 | Vẽ `VERIFY` trên thanh trạng thái | Thanh trạng thái không có `VERIFY` — nhãn `Verify` (như `Matrix`, `Statistics / 1-Variable`) nằm góc dưới-phải trong dot-matrix |
| 5 | Vẽ dải đen tiêu đề cho màn hình lỗi (`Math ERROR`) | Màn hình lỗi **không có dải đen**: chữ thường căn trái dòng 0, dòng 1 trống, dòng 2 `[AC]  :Cancel`, dòng 3 `[◀][▶]:Goto` |
| 6 | Con trỏ đè là ô chữ nhật đen; `LineI` thiếu con trỏ riêng | Con trỏ chèn `MathI` là vạch `3×13 px`; con trỏ đè (`SHIFT+INS`) là **tam giác đặc `▸` phủ lên ký tự**; con trỏ `LineI` là **gạch chân dày `10×3 px` (`_`)** |
| 7 | Mũi tên cuộn ngang `◀`/`▶` đặt trên thanh trạng thái | `◀` (`[2,2,9,9]`) và `▶` (`[183,2,190,9]`) được vẽ **ngay bên trong dot-matrix** trên dòng nhập hoặc dòng kết quả bị tràn |
| 8 | Chế độ `stn-math2d-svg` chỉ hỗ trợ sơ bộ phân số đơn/căn đơn; chưa có hệ thống khuôn 2D (`∫`, `d/dx`, `Σ`, `∏`, `log_□`, `ⁿ√□`, ngoặc tự giãn, lưới Matrix/Table/Simul/Ineq) | Đã có mẫu pixel-exact cho toàn bộ 2D templates, thanh cuộn 2/3/4 trang (`x=188..191`), `Matrix`, `Statistics 1-Var`, `Table` (`x=[19,61,103,145]`), `Simul` 2–4 ẩn, `Poly` cực trị 2D, `Inequality`, `SOLVE` thanh đảo màu `x =5` |

**Mục tiêu kiến trúc của `DES-005`:** Xây dựng một **lõi kết xuất LCD pixel-exact thuần headless** (chạy đồng nhất trên trình duyệt qua `<canvas>` / `ImageData`, trong Node.js để chạy pixel-diff tự động, và sẵn sàng chuyển mã sang Rust/WASM hoặc Flutter `CustomPainter`), tách bạch tuyệt đối khỏi Faceplate theo ranh giới `Gate P2` (`DES-004`).

---

## 2. Kiến Trúc Tổng Thể & Ranh Giới Module (`Gate P2` Compliant)

Tuân thủ nghiêm [`scripts/audit-plugin-boundaries.mjs`](../../scripts/audit-plugin-boundaries.mjs) (plugin trong `models/casio-fx580vnx/lcds/*` chỉ được import `@casio/contracts`, thư mục của chính nó, hoặc `casio-fx580vnx-ui-spec/*` trừ `faceplate-renderer.js`):

```text
casio-fx580vnx-ui-spec/
├── 00-official-sources/lcd-references/        # 261 ảnh gốc + MANIFEST.json (Visual SSOT)
├── 02-extracted-blueprint/
│   ├── lcd-layout-tokens.json                 # Cập nhật chuẩn 194x73 + 17 bboxes
│   └── lcd-assets/                            # Tài nguyên bitmap trích xuất tự động (zero hand-drawing)
│       ├── annunciators-3x-alpha.json         # 17 mặt nạ alpha 3x của điện cực top-bar
│       ├── menu-tiles-1bit.json               # 12 ô 48x24 (thường + đang chọn) trích từ menu/01..12
│       ├── font-primary-11x12.json            # Bộ glyph chính 11x12 (ASCII + toán + Hy Lạp + ký hiệu)
│       ├── font-compact-5row.json             # Bộ glyph nén 9 px (lưới Matrix/Table/Simul/Ineq/RECALL)
│       ├── font-micro-6row.json               # Bộ glyph 6 dòng (Statistics 1-Var Calc / LineI Small)
│       └── font-script-mini.json              # Chỉ số trên/dưới mini (², ³, ⁻¹, ×10, ₍₎, tử/mẫu nhỏ)
├── src/
│   ├── lcd-renderer.js                        # Giữ tương thích ngược cho Gate V4 faceplate cũ
│   └── lcd-pixel-engine/                      # Lõi kết xuất LCD headless mới (zero DOM dependency)
│       ├── framebuffer.mjs                    # Bộ đệm 192x63 (Uint8Array 1-bit) + compositor 582x219 (RGBA)
│       ├── themes.mjs                         # Bộ ánh xạ Light (Pure B/W, STN Classic/Mint) ↔ Dark (Pure, OLED)
│       ├── atlas-loader.mjs                   # Nạp & giải nén RLE/base64 cho 17 chỉ báo, 4 bộ font, 12 ô MENU
│       ├── math2d-layout.mjs                  # Bộ dàn trang hộp 2D Natural-V.P.A.M. (Box Tree -> Raster)
│       ├── screen-menu.mjs                    # MainMenu 4x2 + trang 1/2 + thanh chân
│       ├── screen-list.mjs                    # SETUP 1..4 trang + OPTN + scrollbar x=188..191 + inline prompt
│       ├── screen-dialog.mjs                  # ErrorScreen, ResetConfirm/Done, Contrast, RECALL
│       ├── screen-calc.mjs                    # NormalInput (MathI/LineI), cursors, overflow ◀/▶, SOLVE/CALC
│       ├── screen-grids.mjs                   # Matrix, Statistics 1-Var, Table (x=[19,61,103,145])
│       ├── screen-equations.mjs               # Simul 2..4 ẩn, Poly deg 2..4 + cực trị, Inequality deg 2..4
│       └── index.mjs                          # Entry: renderDisplayFrameToRgba(frame, assets, theme, scale)
└── 04-verification/scripts/
    ├── extract-lcd-assets.py                  # Trích xuất tự động 100% lossless từ 210 ảnh Tier A
    └── verify-lcd-pixel-diff.mjs              # Bộ test tự động pixel-diff Light & Dark (Gates L1..L5)

models/casio-fx580vnx/lcds/
├── stn-pixel-exact-192x63/                    # Plugin LCD mới (Canvas2D pixel-exact, Light STN + Dark OLED)
├── stn-classic-192x63/                        # Nâng cấp dùng chung lõi pixel-exact (tùy chọn giữ fallback)
├── high-contrast-oled/                        # Nâng cấp dùng lõi pixel-exact chế độ Dark OLED
└── stn-math2d-svg/                            # Giữ tương thích cho các preset SVG vector cũ
```

---

## 3. Đặc Tả Kỹ Thuật Từng Tầng

### 3.1. Mô Hình Khung Hình Phần Cứng (`194 × 73` Logic → `582 × 219` @ `3×`)

```text
+-------------------------------------------------------------------+  y = 0
|  [S][A] M  →[x]  √□✎ [D][R][G] FIX SCI E  i ∠   ◀ ▼ ▲    [||]   |  Hardware Annunciator Strip (y = 0..8 logic = 0..26 px @ 3x)
+-------------------------------------------------------------------+  y = 9  (27 px @ 3x)
|1px|                                                           |1px|
| m |                192 × 63 1-bit Dot-Matrix                  | m |  Dot-Matrix (x = 1..192 logic = 3..578 px @ 3x,
| a |           (12,096 pixels thuần 0 hoặc 1)                  | a |              y = 9..71 logic = 27..215 px @ 3x)
| r |                                                           | r |
+-------------------------------------------------------------------+  y = 72 (216..218 px @ 3x = 1px bottom margin)
x=0  x=1                                                    x=192 x=193
```

1. **Tầng 1 — Dot-Matrix Framebuffer (`Uint8Array(192 * 63)`):**
   - Mỗi ô nhận giá trị nhị phân `0` (nền) hoặc `1` (mực).
   - Các phép vẽ cơ sở: `setPixel`, `fillRect`, `invertRect`, `drawHLine`, `drawVLine`, `blitBitmap1Bit(x, y, bmp, invert)`.
   - Khi raster hóa ra màn hình ở hệ số nguyên `scale` (mặc định `3×` cho đối chiếu `582×219`, hoặc `2×`/`4×`/`devicePixelRatio` trên UI thật), mỗi pixel `1` tô kín khối `scale × scale` (tùy chọn thêm hiệu ứng khe lưới STN nhẹ ở chế độ hiển thị trực quan, luôn tắt khi chạy pixel-diff!).
2. **Tầng 2 — Hardware Annunciator Strip (`17` điện cực cố định):**
   - Lưu dưới dạng **17 mặt nạ alpha 8-bit (`0..255`) tại đúng `image_bbox_px` ở độ phân giải `3×`** trích xuất trực tiếp từ 210 ảnh Tier A (không cần vẽ lại vector gần đúng):
     - `IND_SHIFT` `[4,4,22,23]`, `IND_ALPHA` `[28,4,46,23]`, `IND_MEM` `[56,5,72,22]`, `IND_STO` `[86,5,110,23]`, `IND_MATH` `[124,5,163,22]`, `IND_DEG` `[175,4,193,23]`, `IND_RAD` `[196,4,214,23]`, `IND_GRA` `[217,4,235,23]`, `IND_FIX` `[247,5,282,22]`, `IND_SCI` `[287,5,320,22]`, `IND_ENG_SYM` `[333,5,349,22]`, `IND_COMPLEX_RECT` `[361,4,370,22]`, `IND_COMPLEX_POLAR` `[378,5,395,21]`, `IND_SCROLL_LEFT` `[431,6,446,20]`, `IND_SCROLL_DOWN` `[452,6,468,20]`, `IND_SCROLL_UP` `[473,6,489,20]`, `IND_DISP` `[521,4,543,22]`.
   - Khi một chỉ báo bật, compositor phủ mặt nạ alpha đó lên dải `y = 0..26` bằng đúng màu mực của theme.
   - **Tùy chọn phản chiếu điện cực tắt (ghost segments):** ở theme `stn-classic` thật, có thể bật `ghostOpacity = 0.04` để thấy bóng mờ nhẹ của các điện cực tắt giống màn hình tinh thể lỏng thật (tắt = `0.0` trong chế độ `light-pure-bw` & test pixel-diff).

### 3.2. Bộ Ánh Xạ Chủ Đề Light ↔ Dark Tất Định (`themes.mjs`)

Với mọi điểm ảnh có độ phủ mực `α ∈ [0.0, 1.0]` (`0` hoặc `1` cho dot-matrix; `alphaByte / 255` cho 17 điện cực top-bar) và độ tương phản `contrast ∈ [-1.0, +1.0]` (từ `SETUP > Contrast`):

```js
// Ánh xạ tuyến tính tất định giữa Light và Dark (bảo toàn 100% hình học & khử răng cưa điện cực)
const outR = Math.round((1 - a) * theme.bg[0] + a * theme.ink[0]);
const outG = Math.round((1 - a) * theme.bg[1] + a * theme.ink[1]);
const outB = Math.round((1 - a) * theme.bg[2] + a * theme.ink[2]);
```

| Theme ID | Nhóm | Màu nền (`bg`) | Màu mực (`ink`) | Mục đích sử dụng |
| --- | :---: | --- | --- | --- |
| `light-pure-bw` | Light | `#FFFFFF` | `#000000` | **Chuẩn kiểm định pixel-diff 1:1** với 210 ảnh gốc Tier A |
| `stn-classic` | Light | `#D6E5DA` | `#0B140E` | Màn hình STN cổ điển khớp khít khung vỏ fx-580VN X |
| `stn-paper` | Light | `#ECEEE6` | `#121713` | Nền giấy sáng dễ đọc ngoài trời |
| `dark-pure-bw` | Dark | `#000000` | `#FFFFFF` | **Đối ngẫu toán học hoàn hảo** của `light-pure-bw` (`invert = 255 - light`) |
| `dark-oled-cyan` | Dark | `#060A10` | `#E2F5FF` | Chế độ tối OLED xanh băng (dễ chịu mắt ban đêm) |
| `dark-oled-amber` | Dark | `#0B0804` | `#FEF3C7` | Chế độ tối OLED hổ phách |
| `dark-oled-emerald` | Dark | `#040D09` | `#D1FAE5` | Chế độ tối OLED ngọc lục bảo |

> **Bất biến kiểm định Light ↔ Dark:** Với mọi `DisplayFrame`, `render(frame, "dark-pure-bw")` PHẢI bằng chính xác `255 - render(frame, "light-pure-bw")` tại **100% điểm ảnh** (`582 × 219 = 127,458 px`). Do đó chỉ cần đối chiếu đạt chuẩn trên bộ ảnh Light là tự động đảm bảo pixel-exact cho toàn bộ các theme Dark!

### 3.3. Quy Trình Trích Xuất Tài Nguyên Tự Động Từ 210 Ảnh Gốc (`extract-lcd-assets.py`)

Thay vì vẽ tay lại từng ký tự (dễ sai lệch 1–2 pixel), toàn bộ tài nguyên đồ họa được trích xuất **100% tự động, xác định và lặp lại được** từ `00-official-sources/lcd-references/`:

1. **17 Annunciator Alpha Masks:** Trích trực tiếp từ tọa độ `image_bbox_px` trong `MANIFEST.json` trên các ảnh mẫu sạch (`chars-and-modifiers/02, 03`, `primary-keys/16`, `setup-and-indicators/05,08,09,10,11,14,16,18,21`, `calc-results-and-errors/14`, `menu/01, 09`, `setup-and-indicators/06`).
2. **12 Menu Tiles (`48×24` × 2 trạng thái):** Cắt trực tiếp từng ô `48×24` (lưới `4×2` tại `x = col * 48`, `y = row * 24` trong `192×63`) từ `menu/01..12` để thu được chính xác 100% bitmap thường & bitmap đang chọn (bo góc 3 cạnh) của cả 12 icon chế độ `1..C`.
3. **4 Bộ Bitmap Font chuẩn Casio ClassWiz:**
   - **`primary_11x12`:** Trích từ lưới 17 cột × 4 hàng (`pitch_x = 11 px`, `pitch_y = 16 px`) trong `menu/01..12`, `setup-and-indicators/01..36`, `chars-and-modifiers/01`, `alpha-keys/01..13`, `primary-keys/01..20`, `shift-keys/01..30`, `calc-results-and-errors/01..19`. Bao phủ đầy đủ `0-9`, `A-Z`, `a-z`, biến nghiêng `x y z`, toán tử `+ − × ÷ = ≠ < > ≤ ≥ : , . ( ) [ ]`, ký hiệu toán học `π √ ∫ Σ ∏ θ σ μ ∠ ° ′ ″ ···`, mũi tên `◀ ▶ ▲ ▼`.
   - **`compact_5row` (`9 px` cao, bước `12 px`):** Trích từ `shift-keys/14-shift-recall-vars.png`, `modes-and-editors/01..19`, `24..63`.
   - **`micro_6row` (`7 px` cao, bước `10 px`):** Trích từ `modes-and-editors/13-stat-1var-calc-results-p1.png`.
   - **`script_mini` (mũ/chỉ số/phân số nhỏ):** Trích từ `primary-keys/06, 07, 12, 19`, `shift-keys/04, 07, 08`, `calc-results-and-errors/06, 07, 08, 09, 11`, `modes-and-editors/40, 41, 47..50`.
   - **Đóng gói gọn nhẹ:** Toàn bộ 4 font + 12 tile + 17 alpha mask nén bit-pack/RLE JSON chỉ khoảng **~35–55 KB** (không làm phình kích thước gói web hay WASM).

### 3.4. Bộ Dàn Trang Toán Học 2D Natural-V.P.A.M. (`math2d-layout.mjs`)

Để khớp từng pixel với `MathI/MathO`, `math2d-layout.mjs` dùng mô hình **Box Tree có trục cơ sở (baseline / math-axis)** tương tự TeX/ClassWiz thu gọn:

- Mỗi hộp trả về `{ width, ascent, descent, axisY, paint(fb, x, baselineY) }`.
- Các loại hộp bắt buộc (đều đã có mẫu đối chiếu Tier A):
  1. `GlyphBox` / `HBox`: nối ngang các ký tự `11×12` hoặc `script_mini`, căn thẳng `baselineY`.
  2. `PlaceholderBox`: ô nhập trống `□` (viền nét chấm khi chưa focus, nhấp nháy/con trỏ khi active).
  3. `FracBox(num, den)`: chiều rộng `max(num.w, den.w) + 2`, gạch phân số dày `1 px` tại `mathAxis`, căn giữa tử ở trên và mẫu ở dưới; tự động co cỡ chữ khi lồng tầng sâu (`√(2 + 1/2)`).
  4. `MixedFracBox(whole, num, den)`: ghép nguyên + phân số (`SHIFT + □/□`).
  5. `SqrtBox(radicand)` & `NthRootBox(index, radicand)`: dấu căn **tự kéo dãn chiều cao** ôm trọn `radicand.height` (như `08-result-2d-nested-sqrt-frac.png`) + thanh ngang `vinculum` nối liền đỉnh căn; `NthRootBox` đặt chỉ số `index` trên móc căn (`³√□`, `□√□`).
  6. `PowSubBox(base, sup, sub)`: nâng `sup` lên phía trên-phải (`□²`, `□⁻¹`, `□^□`, `10^□`, `e^□`, `×10^n`) hoặc hạ `sub` xuống dưới-phải (`log_□(□)`).
  7. `BigOpBox(op, lower, upper, body)`: cho `∫_a^b (f(x)) dx`, `d/dx(f(x))|_{x=a}`, `Σ_{x=a}^b`, `∏_{x=a}^b`.
  8. `AutoParenBox(left, inner, right)`: ngoặc `( )` hoặc trị tuyệt đối `| |` tự tăng chiều cao theo `inner`.
  9. `CursorOverlay`:
     - `insert`: thanh dọc `3 × 13 px` (tự co chiều cao khi nằm trong tử/mẫu/số mũ).
     - `overwrite`: tam giác đặc `▸` vẽ chồng tại vị trí ký tự hiện tại.
     - `line_underscore`: gạch chân `10 × 3 px` ở `y = baseline + 1` (chế độ `LineI`).
- **Cuộn ngang khung nhìn (Horizontal Viewport):**
  - Khi tổng chiều rộng `HBox` vượt quá `192 px`, tính cửa sổ hiển thị theo `cursorX` (khi đang nhập) hoặc `scrollOffsetX` (khi xem kết quả dài như nghiệm phức bậc 3 hoặc bất phương trình bậc 4).
  - Nếu còn nội dung bên trái → vẽ mũi tên `◀` (`[2, 2, 9, 9]` của dòng) và cắt vùng `x < 12`.
  - Nếu còn nội dung bên phải → vẽ mũi tên `▶` (`[183, 2, 190, 9]` của dòng) và cắt vùng `x > 180`.

### 3.5. 6 Khuôn Màn Hình Chuẩn & Mở Rộng Hợp Đồng `DisplayFrame` v1.1

Giữ tương thích ngược 100% với [`packages/contracts/src/display-frame.schema.json`](../../packages/contracts/src/display-frame.schema.json) (`additionalProperties: true`), đồng thời chuẩn hóa các trường tùy chọn (v1.1) để backend (`casio-core` / `js-preview-v1`) cấp đủ dữ liệu cho lõi LCD pixel-exact:

| Khuôn `screen` | Dữ liệu đầu vào từ `DisplayFrame` | Ảnh mẫu Tier A kiểm chứng |
| --- | --- | --- |
| `MainMenu` | `modeCode` (`"1".."C"`), `selectedIndex` (`0..11`), `lang` (`"en"`/`"vi"`) | `menu/01..12` |
| `NormalInput` | `inputLine`, `math2d` (AST 2D tùy chọn), `cursorIndex`, `overwrite`, `ioFormat` (`MathI`/`LineI`), `showingResult`, `display`, `resultMath2d`, `modeLabelBottomRight` (`Matrix`, `Verify`, ...), `solvePrompt` (`{ varName, value }`), `solveResult` (`{ rootLine, lrLine }`) | `chars-and-modifiers/01..03`, `alpha-keys/01..13`, `shift-keys/01..30`, `primary-keys/01..20`, `calc-results-and-errors/01..19` |
| `ListMenu` / `SetupMenu` | `title` (tùy chọn), `items[]` (tối đa 4 hoặc 6 mục/trang), `pageIndex`, `totalPages` (`1..4` → thanh cuộn `x=188..191`), `canGoBack` (`IND_SCROLL_LEFT`), `inlinePrompt` (vd. `Fix:Select 0~9`) | `setup-and-indicators/01..04, 06..07, 12..13, 15, 17, 19..20, 22..29`, `mode-entry/04..09, 11..12, 14`, `modes-and-editors/01, 05..07, 12, 20..23, 36, 51, 60` |
| `ErrorScreen` / `DialogScreen` | `error.code`, `dialogKind` (`error`, `reset_confirm`, `reset_done`, `contrast`, `recall`), `lines[]`, `contrastLevel` (`0..30`), `recallVars` | `calc-results-and-errors/13, 15`, `setup-and-indicators/30..36`, `shift-keys/14, 22` |
| `GridEditor` | `gridKind` (`matrix`, `vector`, `statistics`, `table`, `ratio`), `headers[]`, `rows[][]`, `activeRow`, `activeCol`, `scrollRow`, `scrollCol`, `inspectorValue` | `modes-and-editors/02..03, 08..10, 13, 18..19` |
| `EquationEditor` / `InequalityEditor` | `eqKind` (`simul`, `poly`, `ineq`), `degreeOrUnknowns`, `relationOp` (`>`, `<`, `≥`, `≤`), `coeffs[][]`, `activeCell`, `solutionLabel`, `solutionValue`, `solutionMath2d`, `scrollOffsetX` | `modes-and-editors/24..35, 37..50, 52..59, 61..63` |

---

## 4. Tích Hợp Plugin & Không Phá Vỡ Hệ Thống Hiện Có (`DES-004`)

1. **Plugin mới `casio-fx580vnx/lcd/stn-pixel-exact-192x63`:**
   - Triển khai chuẩn giao diện `LcdPlugin` (`mountLcd(lcdSlotEl, ctx)` → `{ render, setTheme, destroy }`).
   - Hỗ trợ gắn vào cả `<svg>` `lcdSlot` (thông qua `<foreignObject>` hoặc `<image href="data:image/png" image-rendering="pixelated">` / `<canvas>` đồng bộ kích thước `194:73`) lẫn `<div>` độc lập trong Workbench / Presenter.
   - Cho phép chuyển đổi mượt mọi theme Light (`stn-classic`, `light-pure-bw`, `stn-paper`) và Dark (`dark-oled-cyan`, `dark-oled-amber`, `dark-oled-emerald`, `dark-pure-bw`) ngay tại runtime qua `setTheme()`.
2. **Nâng cấp đồng bộ `stn-classic-192x63` & `high-contrast-oled`:**
   - Sau khi `stn-pixel-exact-192x63` vượt qua 100% cổng `L1–L5`, chuyển `high-contrast-oled` sang dùng cùng lõi pixel-exact ở preset `dark-oled-*` để chế độ tối cũng đạt chuẩn từng pixel y như chế độ sáng!
   - Giữ `casio-fx580vnx-ui-spec/src/lcd-renderer.js` không hồi quy đối với Gate V4 (`visual-diff.mjs` của mặt máy tổng thể) cho tới khi hoàn tất cập nhật V4 có kiểm chứng.

---

## 5. Cổng Kiểm Định Tự Động Cho Lõi LCD (`Gates L1 → L5`)

Bộ kiểm định [`verify-lcd-pixel-diff.mjs`](../../casio-fx580vnx-ui-spec/04-verification/scripts/verify-lcd-pixel-diff.mjs) chạy thuần Node.js (headless, không cần mở trình duyệt, thời gian < 5 giây) xuất ảnh PNG `582×219` từ `lcd-pixel-engine` và so từng pixel với kho ảnh chuẩn `00-official-sources/lcd-references/`:

| Cổng | Phạm vi kiểm chứng | Ngưỡng đạt bắt buộc |
| :---: | --- | --- |
| **Gate L1** | **17/17 Hardware Annunciators** + tỷ lệ hình học `194×73` (`582×219`) | **`0` pixel lệch** (`MAE = 0.00 / 255`) trên dải `y = 0..26` |
| **Gate L2** | **12/12 MainMenu** (`menu/01..12`) + **14/14 Mode Entry** (`mode-entry/01..14`) | **`0` pixel lệch** trên toàn khung `582×219` (`26/26` ảnh) |
| **Gate L3** | **36/36 `SETUP` + `RESET` + Indicator states** (`setup-and-indicators/01..36`) | **`0` pixel lệch** (`36/36` ảnh) |
| **Gate L4** | **66/66 Key Tokens / 2D Templates** + **19/19 Results / Cursors / Overflow / Errors / SOLVE / CALC** | `<= 0.1%` pixel lệch trên biểu thức 2D phức tạp, **mục tiêu `0%`** trên toàn bộ màn hình mẫu |
| **Gate L5** | **63/63 Modes & Editors** (`Matrix`, `Statistics 1-Var`, `Table`, `Equation/Func`, `Inequality`) + **Bất biến Light ↔ Dark** | `<= 0.2%` pixel lệch (mục tiêu `0%`) & **`0` pixel lệch** cho đẳng thức `dark-pure-bw === invert(light-pure-bw)` trên tất cả 210 khung hình |
| **Gate P1–P4** | Toàn bộ 17/17 cổng cũ (`npm run test:everything`) | **PASS 100%** — zero hồi quy Backend, Faceplate, Plugin Boundaries (`P2`) |
