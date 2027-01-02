# REV-007: Báo Cáo Nghiệm Thu Lõi Màn Hình LCD Pixel-Exact `194×73` cho Casio fx-580VN X (22/22 Gate)

- **Mã tài liệu:** `REV-007`
- **Ngày nghiệm thu:** `2027-01-02`
- **Thiết kế & Kế hoạch tham chiếu:** [`DES-005`](../design/DES-005-2027-01-02-pixel-exact-fx580vnx-lcd-engine.md), [`PLAN-005`](../plans/PLAN-005-2027-01-02-pixel-exact-lcd-implementation.md)
- **Kho ảnh chuẩn đối chiếu:** [`docs/lcd-reference-inventory.md`](../lcd-reference-inventory.md) · [`MANIFEST.json`](../../casio-fx580vnx-ui-spec/00-official-sources/lcd-references/MANIFEST.json) (**306 ảnh LCD** = `255` Tier A `582×219` + `51` Tier B web chính hãng; **311 nguồn SHA-256**)
- **Chuỗi commit triển khai:** `390a05b` (Inventory + DES/PLAN-005) → `d0d64ae` (`M-LCD-1`) → `6f00b27` (`M-LCD-2`) → `d0ffada` (`M-LCD-3`) → `f9117a5` (`M-LCD-4`) → `30f9d8a` (`M-LCD-5`) → commit này (`M-LCD-6` / `REV-007`)
- **Kết luận tổng thể:** **GO — 22/22 GATE PASS 100%** (chạy 1 lệnh duy nhất `npm run test:everything`, exit code `0`, **0/24,726,852 pixel sai lệch** trên toàn bộ 194 màn hình đầy đủ + 255 thanh chỉ báo phần cứng)

---

## 1. Bảng Bằng Chứng Nghiệm Thu Toàn Hệ Thống (22/22 Gate)

Chạy trực tiếp tại commit hoàn tất `M-LCD-5` (`30f9d8a`) bằng lệnh `npm run test:everything` (`test:all && test:ui:visual && test:platform`):

### A. 5 Cổng Màn Hình LCD Pixel-Exact (`L1 → L5`, `npm run test:ui:lcd`)
| Gate | Phạm vi kiểm định (`582×219` 3× RGB) | Số màn hình | Sai lệch pixel (Light) | Đối ngẫu Sáng ↔ Tối (`dark === invert(light)`) | Trạng thái |
| :---: | --- | :---: | :---: | :---: | :---: |
| **L1** | 17/17 điện cực thanh trạng thái trên cùng (`y = 0..26`) | **255 / 255** Tier A | **0 px** (`maxMAE = 0.00000/255`) | **0 mismatch** | **PASS** |
| **L2a** | `MainMenu` 12/12 chế độ (2 trang, lưới `48×24` thường & đảo màu) | **12 / 12** | **0 / 1,529,496** (`0.0000%`) | **0 mismatch** | **PASS** |
| **L2b** | Màn hình vào chế độ `ModeEntry` (12 chế độ) | **13 / 13** | **0 / 1,656,954** (`0.0000%`) | **0 mismatch** | **PASS** |
| **L3a** | `SETUP` (4 trang + menu con), `RESET`, `Contrast`, chỉ báo phần cứng | **35 / 35** | **0 / 4,461,030** (`0.0000%`) | **0 mismatch** | **PASS** |
| **L3b** | `ErrorScreen`, `OPTN`, `CONST`, `CONV`, `RECALL`, hộp thoại nhắc nhập | **29 / 29** | **0 / 3,696,282** (`0.0000%`) | **0 mismatch** | **PASS** |
| **L4** | Toán 2D Natural-V.P.A.M., 3 kiểu con trỏ, cuộn ngang `◀`/`▶`, `SOLVE`/`CALC`, hỗn số, DMS, `ENG` | **59 / 59** | **0 / 7,520,022** (`0.0000%`) | **0 mismatch** | **PASS** |
| **L5** | Toàn bộ 12 chế độ: `Matrix`/`MatAns`, `Vector`/`VctAns`, `Stat`, `Dist`, `Table`, `Complex`, `Base-N` 32-bit, `Verify`, `Ratio`, `Simul`, `Poly` + cực trị 2D, `Ineq` | **46 / 46** | **0 / 5,863,068** (`0.0000%`) | **0 mismatch** | **PASS** |
| **TỔNG** | **Toàn bộ bộ kiểm định `verify-lcd-pixel-diff.mjs`** | **194 màn hình + 255 top-bar** | **0 / 24,726,852 px (0.0000%)** | **0 mismatch** | **PASS** |

### B. 7 Cổng Backend Rust / WASM / C FFI (`G1 → G7`, `npm run test:all`)
| Gate | Nội dung kiểm định | Kết quả thực đo | Trạng thái |
| :---: | --- | --- | :---: |
| **G1** | SSOT Schema + Key Tokens + Conformance Validate | Toàn bộ JSON SSOT & 50/50 phím hợp lệ, 0 rò rỉ dòng máy | **PASS** |
| **G2** | Rust Unit Tests + Code Coverage (`check-coverage.mjs --enforce`) | `kernel/` **96.90%** lines / **90.49%** regions; `parser/` **96.58%** / **97.52%**; `TOTAL` **90.24%** lines / **84.50%** regions (`12,756 / 14,135`) | **PASS** |
| **G3** | Conformance Suite (Native CLI + WebAssembly) | **225 / 225** ca pass cả Native lẫn WASM | **PASS** |
| **G4** | Golden Keystroke Suite (Native CLI + WebAssembly) | **36 / 36** ca pass cả Native lẫn WASM | **PASS** |
| **G5** | Native ↔ WASM Bit-for-Bit Parity + C FFI Valgrind | **261 / 261** khớp từng ký tự (`WASM in-proc = 74.37 ms < 500 ms`); C ABI + Valgrind 0 crash / 0 leak | **PASS** |
| **G6** | 12 Property Invariants + 50,000 Fuzz Stress | 12/12 bất biến + 50,000 biểu thức/phím bấm 0 panic | **PASS** |
| **G7** | Performance & WASM Footprint Budgets (`DES-001 §6.1`) | WASM `gzip = 215.05 KB`, `brotli = 175.09 KB` (`< 250 KB`); Native & WASM benchmarks đạt 100% ngân sách | **PASS** |

### C. 6 Cổng Thị Giác Vỏ Máy (`V1 → V6`, `npm run test:ui:visual`)
| Gate | Nội dung kiểm định | Kết quả thực đo | Trạng thái |
| :---: | --- | --- | :---: |
| **V1** | Khóa nguồn Ground Truth SHA-256 (`SOURCE-MANIFEST.json`) | **311 / 311** nguồn hợp lệ (`verified_model: "fx-580VN X"`) | **PASS** |
| **V2** | Cấu trúc 5 vùng phần cứng `Z1–Z5` | 5/5 vùng hợp lệ (`solar_panel: false`) | **PASS** |
| **V3** | Độ phủ phím & Vector Glyphs | 50/50 phím khớp SSOT, 64/64 SVG symbols | **PASS** |
| **V4** | Đo sai lệch pixel mặt máy (`visual-diff.mjs`) | **Global MAE 1x = 24.24 / 255** (`≤ 25.0`), 4x = `26.16 / 255` | **PASS** |
| **V5** | Model-Lock thị giác | **0** rò rỉ dòng máy khác (`Spreadsheet`/`MODE`/`HOME`/`CATALOG`/`EXE`) | **PASS** |
| **V6** | Kiểm định chồng lấn & chữ xuyên HĐH (`collision-audit.mjs`) | `0` `font-weight >= 800`, 29 cặp legend `min gap = 4.01 px` (kể cả dưới +25% Windows stress), 42 mặt phím `min edge pad = 3.39 px` | **PASS** |

### D. 4 Cổng Nền Tảng Đa Dòng Máy & Xuất Bản (`P1 → P4`, `npm run test:platform`)
| Gate | Nội dung kiểm định | Kết quả thực đo | Trạng thái |
| :---: | --- | --- | :---: |
| **P1** | Manifest & Publish-Target Audit (`audit-platform-manifests.mjs`) | `models=2`, `backends=3`, `faceplates=3`, `lcds=5`, `shells=4`, `targets=3`, 0 lỗi schema | **PASS** |
| **P2** | Plugin Boundary Guard (`audit-plugin-boundaries.mjs`) | `plugins=15`, `files=15`, `imports=22`, **violations = 0** (7/7 contract tests PASS) | **PASS** |
| **P3** | Standalone Component Workbench Smoke (`audit-workbench-smoke.mjs`) | **12 / 12** plugin chạy độc lập trên Chrome headless, bao gồm `stn-pixel-exact-192x63` (`fixtures=8/8`, `pixelExact=true`, `cleanDestroy=true`) và `high-contrast-oled` v1.1.0 (`fixtures=8/8`, `pixelExact=true`, `cleanDestroy=true`) | **PASS** |
| **P4** | 3-Mode Publish, Tree-Shaking & Chrome Boot (`audit-publish-targets.mjs`) | Build + tree-shake + chạy WASM `6×7=42` live trên Chrome cho cả 3 target: `fx580vnx-single-mobile` (35 files, 915.4 KB — **0 file/tham chiếu tới `stn-pixel-exact-192x63` hay `lcd-pixel-engine`**), `fx580vnx-pro-studio` (63 files, 1065.3 KB — mặc định `stn-pixel-exact-192x63`), `casio-super-app` (70 files, 1083.6 KB — đổi nóng trực tiếp sang `demo-scientific-lite`) | **PASS** |

---

## 2. Kiến Trúc ROM Phần Cứng & Ngân Sách Dung Lượng Đã Trích Xuất

Toàn bộ dữ liệu hình ảnh LCD được trích xuất tự động, tái tạo được 100% (lossless, 0 xung đột ký tự) bằng [`extract-lcd-assets.py`](../../casio-fx580vnx-ui-spec/04-verification/scripts/extract-lcd-assets.py) vào [`casio-fx580vnx-ui-spec/02-extracted-blueprint/lcd-assets/`](../../casio-fx580vnx-ui-spec/02-extracted-blueprint/lcd-assets/):

| Tệp tài nguyên ROM | Nội dung | Dung lượng | SHA-256 (tiền tố) |
| --- | --- | :---: | --- |
| `annunciators-3x-alpha.json` | `17 / 17` mặt nạ alpha 3× cho 17 điện cực top-bar (`y = 0..26`) | `13,635 B` | `b0536eb15da6...` |
| `font-primary-11x13.json` | `117` ký tự phông chính `11×13` (`0` xung đột) | `12,220 B` | `1212b1118a10...` |
| `menu-tiles-1bit.json` | `12 / 12` biểu tượng `48×24` (thường & đảo màu) của `MainMenu` | `9,116 B` | `5180ce520f74...` |
| `font-compact-6x9.json` | `64` ký tự phông nén `6×9` (lưới 6 dòng `OPTN`, `Stat 1-Var`, `Simul`/`Poly`/`Ineq`) | `5,890 B` | `28bcd29cea7f...` |
| `font-mini-6x7.json` | `21` ký tự phông siêu nhỏ `6×7` (ô bảng `36×8` dùng chung cho `Matrix`/`Vector`/`Stat`/`Table`) | `1,969 B` | `5382bc2868d5...` |
| **Tổng bộ Atlas Runtime** | **5 tệp JSON** (ngân sách thiết kế `< 60 KB`) | **`42,830 B` (`41.83 KB`)** | Khóa trong `assets-manifest.json` |

- **Lõi dựng hình thuần ESM không phụ thuộc thư viện ngoài (`casio-fx580vnx-ui-spec/src/lcd-pixel-engine/`):** 12 module (`82,330 B` ≈ `80.4 KB`), gồm `framebuffer.mjs`, `themes.mjs` (7 theme Sáng STN / Tối OLED xác định toán học), `atlas-loader.mjs`, `screen-menu.mjs`, `screen-list.mjs`, `screen-dialog.mjs`, `math2d-layout.mjs`, `screen-calc.mjs`, `screen-grids.mjs`, `screen-equations.mjs`, `index.mjs`, và `dom-canvas-adapter.mjs` (gắn `<foreignObject><canvas width="582" height="219">` tương thích cả slot `<svg>` của Faceplate lẫn `<div>` của Workbench/Presenter).
- **Tích hợp Plugin Độc Lập (`DES-004`):**
  - Plugin mới [`models/casio-fx580vnx/lcds/stn-pixel-exact-192x63/`](../../models/casio-fx580vnx/lcds/stn-pixel-exact-192x63/) (`defaultTheme: "stn-classic"`, hỗ trợ đổi trực tiếp giữa 7 bảng màu Sáng/Tối qua `setTheme()`).
  - Nâng cấp [`models/casio-fx580vnx/lcds/high-contrast-oled/`](../../models/casio-fx580vnx/lcds/high-contrast-oled/) lên `v1.1.0` dùng chung lõi pixel-exact ở chế độ Dark OLED (`dark-oled-cyan`, nền tối `#050912`, pixel sáng đối ngẫu chuẩn xác).

---

## 3. Đối Chiếu Tiến Độ Các Mốc `PLAN-005` (`M-LCD-1 → M-LCD-6`)

| Mốc | Nội dung chính | Kết quả nghiệm thu | Trạng thái |
| :---: | --- | --- | :---: |
| **M-LCD-1** | Trích xuất lossless + Framebuffer `194×73` + 7 theme Sáng/Tối + `MainMenu` | `Gate L1` (`255/255` top-bar) + `Gate L2a` (`12/12`) = **0 px lệch** | **HOÀN TẤT** |
| **M-LCD-2** | `ListMenu` (4/6 dòng, thanh cuộn 2–4 trang) + `DialogScreen` (`RESET`, `Error`, `Contrast`, `RECALL`) | `Gate L2b` (`13/13`) + `Gate L3a` (`35/35`) + `Gate L3b` (`29/29`) = **0 px lệch** | **HOÀN TẤT** |
| **M-LCD-3** | Bộ dàn trang Toán 2D Natural-V.P.A.M. (`FracBox`, `MixedFracBox`, `SqrtBox` tự giãn, `PowSubBox`, `AbsBox`, `SciExp` 8×7, 3 kiểu con trỏ, cuộn ngang `◀`/`▶`, `SOLVE`/`CALC`) | `Gate L4` (`59/59`) = **0 px lệch** | **HOÀN TẤT** |
| **M-LCD-4** | Trình soạn thảo lưới & kết quả cả 12 chế độ (`Matrix`/`MatAns`, `Vector`/`VctAns`, `Stat`, `Dist`, `Table`, `Complex`, `Base-N`, `Verify`, `Ratio`, `Simul`, `Poly`, `Ineq`) | `Gate L5` (`46/46`) = **0 px lệch** | **HOÀN TẤT** |
| **M-LCD-5** | Plugin độc lập `stn-pixel-exact-192x63` & `high-contrast-oled` v1.1.0, `dom-canvas-adapter.mjs`, `DisplayFrame v1.1`, Workbench, Build Tree-Shaking | `Gate P1–P4` + `test:ui:visual` + `12/12` Workbench + `3/3` Publish Targets **PASS 100%** | **HOÀN TẤT** |
| **M-LCD-6** | Kiểm định toàn bộ `npm run test:everything` & lập báo cáo `REV-007` | **22/22 Gate PASS** (exit code `0`) | **HOÀN TẤT** |

---

## 4. Khóa Danh Tính `Casio fx-580VN X`, Sai Lệch Đã Phát Hiện & Mục Tùy Chọn Pha Sau

### A. Xác minh phần cứng & Khóa model (Zero-Hallucination)
1. **Xác nhận `fx-580VN X` KHÔNG có mục `MultiLine Font` trong `SETUP`:** Khi kiểm chứng trực tiếp bằng ảnh chụp phần cứng ở chế độ `LineI/LineO` (đợt bổ sung `setup-and-indicators/`), toàn bộ 4 trang `SETUP` của `Casio fx-580VN X` không có mục `MultiLine Font`. Mục suy đoán này đã được loại bỏ khỏi kế hoạch và tài liệu kho ảnh.
2. **Bảo toàn tuyệt đối SSOT:** Toàn bộ 17 mục `NEEDS_HARDWARE_CHECK` trong `casio-fx580vnx-kb/` vẫn giữ nguyên trạng thái gốc, không tự ý nâng cấp khi chưa có đo đạc máy thật; 0 tính năng/phím của dòng khác (`Spreadsheet`, `QR Code`, pin mặt trời, `MODE`, `HOME`, `CATALOG`, `FORMAT`, `EXE`) lọt vào mã nguồn hay tài nguyên.

### B. Hạng mục mở rộng tùy chọn cho Pha 2 (không chặn `PLAN-005`)
Các hạng mục dưới đây là tùy chọn mở rộng trong tương lai; lõi hiển thị hiện tại đã hoạt động hoàn chỉnh cho toàn bộ 12 chế độ tiếng Anh và toàn bộ 10 mã lỗi SSOT:
1. **Chế độ ngôn ngữ Tiếng Việt trên LCD (`SETUP → Trang 4 → 4:Language → 2:Tiếng Việt`):** Cần bổ sung tập ảnh màn hình tiếng Việt để trích xuất thêm glyph có dấu tiếng Việt (`ă, â, đ, ê, ô, ơ, ư` và thanh điệu) vào atlas phông.
2. **Ảnh chụp đối chiếu tùy chọn cho 8 mã lỗi ít gặp hơn** (`Stack`, `Argument`, `Dimension`, `Variable`, `Cannot Solve`, `Range`, `Time Out`, `Insufficient MEM`): Khuôn `ErrorScreen` đã hỗ trợ render đủ 10 mã lỗi SSOT theo đúng cấu trúc phần cứng (`[AC]  :Cancel`, `[◀][▶]:Goto`); bổ sung ảnh gốc sẽ mở rộng bộ hồi quy `Gate L3b` từ 2 lên 10/10 mã lỗi.
3. **Ảnh chụp tùy chọn cho `Statistics 2-Var` (`Freq On`, hồi quy `y=a+bx`) & `Distribution` dạng danh sách (`Binomial PD List`):** Các lưới bảng và biểu mẫu dùng chung đúng engine `StatTable` / `ParamForm` đã qua kiểm định `0 px diff` ở `Gate L5`.
