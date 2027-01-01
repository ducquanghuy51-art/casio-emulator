# REV-006: Báo Cáo Nghiệm Thu Nền Tảng Đa Dòng Máy, Phát Triển Độc Lập & Xuất Bản 3 Chế Độ (17/17 Gate)

- **Mã tài liệu:** `REV-006`
- **Ngày nghiệm thu:** `2027-01-01`
- **Thiết kế & Kế hoạch tham chiếu:** [DES-004](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/design/DES-004-2027-01-01-modular-multi-model-composable-platform.md), [PLAN-004](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/plans/PLAN-004-2027-01-01-modular-platform-migration-and-composer.md)
- **Kết luận tổng thể:** **GO — 17/17 GATE PASS 100%** (qua 1 lệnh duy nhất `npm run test:everything`)

---

## 1. Bảng Bằng Chứng Nghiệm Thu Đầy Đủ 17/17 Gate

Chạy trực tiếp tại commit triển khai `PLAN-004` bằng lệnh `npm run test:everything` (`npm run test:all && npm run test:ui:visual && npm run test:platform`):

### A. 7 Cổng Backend Rust / WASM / FFI (`G1 → G7`)
| Gate | Nội dung kiểm định | Kết quả thực đo | Trạng thái |
| :---: | --- | --- | :---: |
| **G1** | SSOT Schema + Key Tokens + Model-Lock | 12 JSON, 50/50 phím, 47 hằng số, 40 đổi đơn vị, 0 rò rỉ dòng máy | **PASS** |
| **G2** | Clippy `-D warnings` + Unit Tests + Coverage | `kernel/` **96.90%** lines / **90.49%** regions; `parser/` **96.58%** / **97.52%**; `TOTAL` **90.24%** lines | **PASS** |
| **G3** | Conformance Suite (Native CLI + WASM) | 100% pass toàn bộ 12 suite (Native & WASM) | **PASS** |
| **G4** | Golden Keystroke Suite (Native + CLI + WASM) | **36/36** ca golden pass cả Native lẫn WASM | **PASS** |
| **G5** | Native ↔ WASM Bit-for-Bit Parity + C FFI Smoke | 100% khớp từng ký tự Native ↔ WASM; C FFI `gcc` 0 crash/leak | **PASS** |
| **G6** | 12 Property Invariants + 50.000 Fuzz Stress | 0 panic, 0 `NaN`/`Infinity`/`-0` | **PASS** |
| **G7** | Performance Budgets (DES-001 §6.1, Native & WASM) | Native: Poly4 `9.49 µs`, ∫ `0.059 ms`, Table 45 dòng `0.312 ms`, 261 ca `6.10 ms`; WASM: init `0.196 ms`, parse+eval `90.43 µs`, Table `1.173 ms` | **PASS** |

### B. 6 Cổng Thị Giác Nguyên Bản (`V1 → V6`)
| Gate | Nội dung kiểm định | Kết quả thực đo | Trạng thái |
| :---: | --- | --- | :---: |
| **V1** | Khóa nguồn Ground Truth SHA-256 | **56/56** nguồn hợp lệ (`verified_model: "fx-580VN X"`) | **PASS** |
| **V2** | Cấu trúc 5 vùng Z1–Z5 | 5/5 vùng hợp lệ (`solar_panel: false`) | **PASS** |
| **V3** | Độ phủ phím & Vector Glyphs | 50/50 phím khớp SSOT, 64/64 SVG symbol (`#lcd-ind-math` + 7 word glyphs) | **PASS** |
| **V4** | Đo sai lệch pixel tự động (`visual-diff.mjs`) | **Global MAE 1x = 24.24 / 255** (`≤ 25.0`), 4x = `26.16 / 255` | **PASS** |
| **V5** | Model-Lock thị giác | **0** rò rỉ dòng máy khác (`Spreadsheet`/`MODE`/`HOME`/`CATALOG`/`EXE`) | **PASS** |
| **V6** | Kiểm định chồng lấn & chữ xuyên HĐH (`collision-audit.mjs`) | **0** `font-weight >= 800`, 29 cặp legend `min gap = 4.01 px` (và `4.01 px` dưới stress +25% font Windows), 42 mặt phím `min edge pad = 3.39 px` | **PASS** |

### C. 4 Cổng Nền Tảng Đa Dòng Máy & Xuất Bản (`P1 → P4`)
| Gate | Nội dung kiểm định | Kết quả thực đo | Trạng thái |
| :---: | --- | --- | :---: |
| **P1** | Manifest & Publish-Target Schema Audit (`audit-platform-manifests.mjs`) | `models=2`, `backends=3`, `faceplates=3`, `lcds=4`, `shells=4`, `targets=3`, 0 lỗi schema/đường dẫn | **PASS** |
| **P2** | Plugin Boundary Guard (`audit-plugin-boundaries.mjs`) | Quét tĩnh `plugins=14`, `files=14`, `imports=20`, **violations = 0**; unit test âm chứng minh bắt đủ 3/3 lỗi import chéo | **PASS** |
| **P3** | Standalone Component Workbench Smoke (`audit-workbench-smoke.mjs`) | **11/11** plugin chạy độc lập hoàn toàn qua Chrome headless + Node (2 Backend, 3 LCD × 8 fixture tự chứa `#lcd-ind-math`, 2 Faceplate × 50 phím + `heavyFonts=0`, 4 Shell, `destroy()` sạch 100%) | **PASS** |
| **P4** | 3-Mode Publish, Tree-Shaking & Chrome Boot (`audit-publish-targets.mjs`) | Build thực tế & chạy Chrome thật với `casio_wasm.wasm` cho cả 3 chế độ (`single-config`, `multi-config`, `super-app`), **0 byte / 0 tham chiếu thừa** | **PASS** |

---

## 2. Kết Quả So Sánh 3 Chế Độ Xuất Bản (`dist/apps/`)

| Target ID (`publish-targets/*.json`) | Chế độ (`mode`) | Số tệp / Dung lượng (kèm WASM) | Switcher hiển thị | Tree-Shaking & Runtime Chrome |
| --- | :---: | :---: | :---: | --- |
| [`fx580vnx-single-mobile`](file:///home/antigravity/ducquanghuy51-art/casio-emulator/publish-targets/fx580vnx-single-mobile.json) | `single-config` | **29 tệp** · `797.2 KB` | **0** | 0 tệp/tham chiếu tới `emulator-clean`, `stn-math2d-svg`, `high-contrast-oled`, `js-preview-v1`, 3 shell khác hay `demo-scientific-lite`; WASM `6×7=42` PASS |
| [`fx580vnx-pro-studio`](file:///home/antigravity/ducquanghuy51-art/casio-emulator/publish-targets/fx580vnx-pro-studio.json) | `multi-config` | **43 tệp** · `868.8 KB` | **4** (ẩn Model) | 0 tệp/tham chiếu tới `demo-scientific-lite`; đổi nóng 2 Backend × 2 Faceplate × 3 LCD × 4 Shell; WASM `6×7=42` PASS |
| [`casio-super-app`](file:///home/antigravity/ducquanghuy51-art/casio-emulator/publish-targets/casio-super-app.json) | `super-app` | **50 tệp** · `887.1 KB` | **5** (có Model) | Đổi nóng trực tiếp `casio-fx580vnx` (50 phím, `6×7=42`) ↔ `demo-scientific-lite` (24 phím, `8×9=72`) trên cùng Shell PASS |

---

## 3. Hướng Dẫn Nhanh Mở Rộng Độc Lập Từng Bộ Phận

Mọi bộ phận mới chỉ cần **3 bước ngắn** và tự động được 4 cổng `P1–P4` kiểm định:

1. **Thêm 1 LCD mới** cho dòng máy `<M>` (ví dụ `casio-fx580vnx`):
   - Tạo `models/<M>/lcds/<ten-lcd>/plugin.manifest.json` (`kind: "lcd"`, `modelId: "<M>"`) và `index.mjs` xuất `mountLcd(lcdSlotEl, ctx)` (chỉ import từ `packages/contracts/`).
   - Thêm ID vào `models/<M>/model.manifest.json` (`plugins.lcds`).
   - Phát triển & test độc lập ngay trên `tools/workbench/index.html?part=lcd` (8 fixture `DisplayFrame` có sẵn) → chạy `npm run test:platform`.
2. **Thêm 1 Faceplate mới** cho dòng máy `<M>`:
   - Tạo `models/<M>/faceplates/<ten-fp>/plugin.manifest.json` (`kind: "faceplate"`) và `index.mjs` xuất `mountFaceplate(hostEl, ctx)` trả về `{ lcdSlot, lcdLogicalSize, flashKey, destroy }` — **không import bất kỳ LCD nào**.
   - Đăng ký vào `models/<M>/model.manifest.json`, test riêng trên `tools/workbench/index.html?part=faceplate` → chạy `npm run test:platform`.
3. **Thêm 1 Backend mới** cho dòng máy `<M>`:
   - Tạo `models/<M>/backends/<ten-be>/plugin.manifest.json` (`kind: "backend"`) và `index.mjs` xuất `createBackend(opts)` cài đủ `pressKey`, `setMode`, `getFrame`, `exportState`, `importState`, `resetAll`, `dispose`.
4. **Thêm 1 Device Shell mới** (dùng chung mọi dòng máy):
   - Tạo `shells/<ten-shell>/plugin.manifest.json` (`kind: "shell"`, `modelId: "*"`) và `index.mjs` xuất `mountShell(rootEl, ctx)` trả về `{ faceplateSlot, presenterLcdSlot?, onFrame, onKeyEvent, onSelectionChange, destroy }`.
5. **Thêm 1 Dòng máy mới** (ví dụ `casio-fx880btg`):
   - Tạo thư mục kín `models/casio-fx880btg/` gồm `model.manifest.json`, `kb/`, `spec/`, `backends/`, `faceplates/`, `lcds/` — **tuyệt đối không import từ `models/casio-fx580vnx/`**.
6. **Xuất bản 1 App mới (Đơn lẻ / Đa cấu hình / Siêu App):**
   - Tạo file `publish-targets/<ten-app>.json`, chạy `npm run build:target -- <ten-app>` → nhận ngay gói tĩnh hoàn chỉnh tại `dist/apps/<ten-app>/` (sẵn sàng deploy Web/PWA hoặc bọc Tauri v2 / Capacitor Mobile).

---

## 4. Ghi Nhận Bảo Toàn SSOT
- Toàn bộ **17 mục `NEEDS_HARDWARE_CHECK`** trong `casio-fx580vnx-kb/` vẫn được giữ nguyên trạng thái, không chỉnh sửa trái phép khi chưa có bằng chứng đo máy thật.
- Toàn bộ quy chuẩn thẩm mỹ **Hybrid Signature** (`casio-fx580vnx/faceplate/hybrid-signature`) được bảo toàn 100% (vân Carbon Y-hex, 4 nút tròn Chrome, D-Pad 4 cánh Chrome, 64 vector glyph, Gate `V6` 0 đè chữ).
