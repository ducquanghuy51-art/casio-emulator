# DES-004: Kiến Trúc Nền Tảng Đa Dòng Máy, Phát Triển Độc Lập Từng Bộ Phận & Xuất Bản Linh Hoạt (Single App ↔ Super-App)

- **Mã tài liệu:** `DES-004`
- **Ngày tạo:** `2027-01-01`
- **Trạng thái:** `IMPLEMENTED` (nghiệm thu 17/17 Gate tại [REV-006](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/reviews/REV-006-2027-01-01-modular-platform-audit.md))
- **Kế thừa & Mở rộng:** [DES-001](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/design/DES-001-2026-12-31-backend-engine-and-strict-testing.md), [DES-002](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/design/DES-002-2027-01-01-casio-fx580vnx-authentic-ui-and-lcd-spec.md), [DES-003](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/design/DES-003-2027-01-01-hires-emulator-ui-fidelity-upgrade.md), [REV-005](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/reviews/REV-005-2027-01-01-hires-hybrid-ui-audit.md)

---

## 1. Mục Tiêu & 5 Nguyên Tắc Kiến Trúc Bất Biến

Thiết kế lại cách tổ chức mã nguồn và đóng gói ứng dụng của dự án thành **Nền tảng Mô phỏng Máy tính Cầm tay Dạng Mô-đun (Composable Multi-Model Calculator Platform)** thỏa mãn toàn bộ yêu cầu của người dùng:

1. **Đa dòng máy cô lập hoàn toàn (`Multi-Model Isolation`):**
   - Hỗ trợ đồng thời nhiều dòng máy (`casio-fx580vnx`, tương lai: `casio-fx880btg`, `casio-fx991ex`, `casio-fx570vnplus`, `ti-36x-pro`, v.v.).
   - Mỗi dòng máy nằm gọn trong một hộp kín `models/<model-id>/` có bộ tri thức SSOT, đặc tả thị giác, backend, faceplate và LCD riêng — **không bao giờ rò rỉ phím hay tính năng giữa các dòng máy**.
2. **4 Trục Lắp Ghép Độc Lập (`4-Axis Orthogonal Composition`):**
   - Với mỗi dòng máy, 4 bộ phận hoàn toàn tách rời và có thể phối chéo tự do:
     - **Trục 1 — `Backend`:** Lõi tính toán & máy trạng thái (vd: `rust-wasm-v1`, `rust-native-ffi`, `js-preview-v1`, tương lai `rust-v2-cas`, `rom-emu`).
     - **Trục 2 — `Faceplate`:** Vỏ máy, màu nền, nhóm nút & nhãn in — **KHÔNG chứa màn hình LCD** (chỉ cung cấp đúng 1 khe cắm `<lcd-slot>` kèm tọa độ khung).
     - **Trục 3 — `LCD`:** Bộ hiển thị màn hình (vd: `stn-classic-192x63`, `stn-math2d-svg`, `high-contrast-oled`, `raw-pixel-canvas`) — **KHÔNG biết vỏ máy/nút trông ra sao**, chỉ nhận `DisplayFrame` JSON.
     - **Trục 4 — `Device Shell`:** Khung bố cục theo thiết bị (`desktop-studio`, `tablet-split`, `mobile-onehand`, `compact-widget`) — **dùng chung cho mọi dòng máy**.
3. **Phát Triển Độc Lập 100% Từng Bộ Phận (`Strict Package Independence`):**
   - Mọi bộ phận (1 Backend, 1 Faceplate, 1 LCD, hoặc 1 Shell) là **một gói tự trị** có `plugin.manifest.json`, test riêng, và **CHỈ được `import` từ `packages/contracts/`** (cấm tuyệt đối import ngang sang plugin anh em hay dòng máy khác).
   - Cung cấp **Component Workbench (`tools/workbench/`)** để phát triển và kiểm thử riêng từng mảnh mà **không cần build hay chạy các mảnh còn lại**:
     - Làm **LCD** độc lập → nạp bộ `DisplayFrame` fixture mẫu (Calculate, MainMenu 12 mode, Setup 4 trang, Error, Matrix, Table, Complex) — không cần Rust/WASM hay Faceplate.
     - Làm **Faceplate** độc lập → gắn vào khung `<lcd-slot>` giả + bảng log sự kiện phím bấm + chạy Gate V4/V6 chống đè chữ — không cần Backend hay LCD.
     - Làm **Backend** độc lập → chạy bộ Conformance + Golden + Parity + Fuzz đối chiếu `kb/` — không cần trình duyệt/UI.
     - Làm **Shell** độc lập → gắn khung máy tính giả & Presenter LCD giả trên 4 kích thước màn hình (Desktop/Tablet/Mobile/Compact).
4. **Xuất Bản Linh Hoạt 3 Chế Độ Từ 1 Hệ Duy Nhất (`Publish-Target Driven Build`):**
   - Toàn bộ cấu hình xuất bản được khai báo thuần bằng file JSON trong `publish-targets/<target-id>.json`:
     - **Chế độ A — App Đơn Lẻ 1 Cấu Hình (`single-config`):** 1 dòng máy + 1 backend + 1 faceplate + 1 LCD + 1 shell cố định → ẩn hoàn toàn thanh chuyển đổi, **tree-shake 100%** mọi plugin/dòng máy khác (0 byte dư thừa).
     - **Chế độ B — App 1 Dòng Máy Đa Cấu Hình (`multi-config`):** 1 dòng máy + nhiều faceplate / nhiều LCD / nhiều shell (và tùy chọn nhiều backend) → bật thanh đổi giao diện/LCD/thiết bị ngay trong app, vẫn tree-shake sạch mọi dòng máy khác.
     - **Chế độ C — Siêu App Đa Dòng Máy (`super-app`):** `N` dòng máy + tập plugin chọn lọc của từng dòng máy → bật thêm **Bộ chuyển Dòng máy (Model Switcher)** + cho phép đổi nóng từng mảnh ngay trong runtime.
5. **Chuyển đổi không đứt gãy (`Zero-Regression Incremental Evolution`):**
   - Toàn bộ thành quả đã xây của `casio-fx580vnx` (Cargo workspace `crates/`, SSOT `casio-fx580vnx-kb/`, spec `casio-fx580vnx-ui-spec/`) được giữ nguyên **13/13 Gate (`G1–G7` + `V1–V6`) PASS 100%** trong suốt quá trình chuẩn hóa sang mô hình plugin.

---

## 2. Kiến Trúc Thư Mục Monorepo Chuẩn

```text
casio-emulator/
├── docs/                                # DES-*, PLAN-*, REV-* (theo AGENTS.md)
├── packages/                            # LÕI NỀN TẢNG CHUNG (mọi plugin chỉ phụ thuộc vào đây)
│   ├── contracts/                       # 4 giao ước bất biến + JSON Schemas (v1.0.0)
│   │   ├── src/
│   │   │   ├── types.mjs                # JSDoc/TS interfaces: CalcBackend, FaceplatePlugin, LcdPlugin, ShellPlugin
│   │   │   ├── display-frame.schema.json
│   │   │   ├── plugin-manifest.schema.json
│   │   │   └── publish-target.schema.json
│   │   └── package.json
│   ├── composer/                        # Bộ lắp ghép động CalcComposer (hot-swap không mất state máy!)
│   │   ├── src/
│   │   │   ├── composer.mjs             # Nối Faceplate.onKeyPress → Backend.pressKey → LCD.render + Shell
│   │   │   ├── registry.mjs             # Tra cứu & kiểm tương thích (modelId, contractVersion)
│   │   │   └── preset-loader.mjs        # Nạp PublishTargetConfig (single-config / multi-config / super-app)
│   │   └── package.json
│   └── web-sdk/                         # (Đã có) Wrapper WASM zero-dependency
│
├── models/                              # HỘP KÍN THEO TỪNG DÒNG MÁY (1 thư mục = 1 dòng máy)
│   ├── casio-fx580vnx/
│   │   ├── model.manifest.json          # Khai báo dòng máy, danh sách plugin chính thức
│   │   ├── backends/
│   │   │   ├── rust-wasm-v1/            # plugin.manifest.json + adapter gọi packages/web-sdk (casio_wasm.wasm)
│   │   │   └── js-preview-v1/           # plugin.manifest.json + bộ preview thuần JS CSP-safe
│   │   ├── faceplates/                  # CHỈ VỎ + NỀN + PHÍM (xuất khe <lcd-slot>, KHÔNG vẽ LCD!)
│   │   │   ├── hybrid-signature/        # Bản Gate V6 hiện tại (Carbon + Chrome + 64 vector)
│   │   │   ├── emulator-clean/          # Bản phẳng sạch #4B4D4A từ faceplate-emulator-hires.png
│   │   │   └── hardware-3d/             # (Tùy chọn) Bản máy thật 3D đầy đủ
│   │   └── lcds/                        # CHỈ MÀN HÌNH LCD (nhận DisplayFrame JSON)
│   │       ├── stn-classic-192x63/      # Bản STN hiện tại (√□✎ [D] + 12 icon MENU)
│   │       └── stn-math2d-svg/          # Bản LCD 2D hiển thị phân số xếp tầng / căn thức đẹp
│   │
│   └── <future-model-id>/               # Ví dụ: casio-fx880btg/, casio-fx991ex/, ti-36x-pro/
│       ├── model.manifest.json
│       ├── kb/ · spec/ · backends/ · faceplates/ · lcds/
│
├── shells/                              # KHUNG THIẾT BỊ DÙNG CHUNG CHO MỌI DÒNG MÁY
│   ├── desktop-studio/                  # plugin.manifest.json + bố cục Laptop/PC (Máy + Presenter + Keylog + History + Mem)
│   ├── tablet-split/                    # plugin.manifest.json + bố cục Tablet chia đôi
│   ├── mobile-onehand/                  # plugin.manifest.json + bố cục Mobile 1 tay + ngăn kéo vuốt
│   └── compact-widget/                  # plugin.manifest.json + widget nổi tối giản
│
├── publish-targets/                     # CẤU HÌNH XUẤT BẢN (App đơn lẻ / Đa cấu hình / Siêu App)
│   ├── fx580vnx-single-mobile.json      # Mode A: App đơn lẻ (1 máy · 1 cấu hình · 0 switcher)
│   ├── fx580vnx-pro-studio.json         # Mode B: App 1 máy · đa Faceplate/LCD/Shell
│   └── casio-super-app.json             # Mode C: Siêu App đa dòng máy
│
├── tools/
│   ├── workbench/                       # Môi trường phát triển & test ĐỘC LẬP từng mảnh (LCD / Faceplate / Shell / Backend)
│   └── build-target.mjs                 # Trình sinh Static Registry + Build Tree-Shaken App theo publish-targets/*.json
│
├── apps/
│   ├── web-pwa/                         # Ứng dụng Web / PWA sản phẩm (mỏng, nhận generated-registry theo target)
│   ├── desktop-tauri/                   # (Giai đoạn đóng gói Desktop) Tauri v2 bọc web-pwa + Rust native
│   └── mobile-shell/                    # (Giai đoạn đóng gói Mobile) Capacitor/Tauri Mobile hoặc Flutter FFI
│
├── crates/                              # (Giữ nguyên vị trí Cargo workspace — 0 phá vỡ G1–G7!)
├── casio-fx580vnx-kb/                   # (Giữ nguyên vị trí SSOT — 0 phá vỡ G1–G7!)
└── casio-fx580vnx-ui-spec/              # (Giữ nguyên nguồn & blueprint — plugin fx580vnx đọc từ đây, 0 phá vỡ V1–V6!)
```

> **Tại sao giữ `crates/`, `casio-fx580vnx-kb/`, `casio-fx580vnx-ui-spec/` ổn định ở gốc trong pha đầu?**
> Để **13/13 Gate (`G1–G7` + `V1–V6`) và toàn bộ đường dẫn CI/script hiện có không bị gãy dù chỉ 1 giây**, trong khi lớp `models/casio-fx580vnx/*` chuẩn hóa 100% thành các plugin độc lập theo `packages/contracts/`. Mọi dòng máy mới (model #2 trở đi) sẽ đặt trọn gói `kb/` và `spec/` ngay bên trong `models/<model-id>/`.

---

## 3. Đặc Tả 4 Giao Ước Bất Biến (`packages/contracts/` v1.0.0)

### 3.1. `plugin.manifest.json` (bắt buộc có ở gốc MỌI bộ phận)
```json
{
  "schemaVersion": "1.0.0",
  "id": "casio-fx580vnx/faceplate/hybrid-signature",
  "kind": "faceplate",
  "modelId": "casio-fx580vnx",
  "displayName": "Hybrid Signature (Carbon + Chrome + 64 Vector)",
  "version": "1.0.0",
  "contractVersion": "1.0.0",
  "entry": "./index.mjs",
  "capabilities": ["svg-vector", "gate-v6-verified", "custom-lcd-slot"]
}
```
*(Với `kind: "shell"`, trường `modelId` mang giá trị `"*"` để khai báo dùng chung cho mọi dòng máy.)*

### 3.2. Giao diện lập trình 4 trục (độc lập tuyệt đối)

| Trục | Hàm khởi tạo chuẩn | Đầu vào | Đầu ra chuẩn | Quy tắc cô lập |
| --- | --- | --- | --- | --- |
| **Backend** | `createBackend(opts)` | `{ wasmUrl?, wasmBytes?, initialState? }` | `{ id, modelId, pressKey(keyId), setMode(code), getFrame(), exportState(), importState(snap), resetAll(), dispose() }` | `exportState()` / `importState()` giúp **đổi nóng Backend hoặc giữ trạng thái khi đổi Faceplate/LCD**! |
| **Faceplate** | `mountFaceplate(hostEl, ctx)` | `{ onKeyPress(keyId), assets? }` | `{ lcdSlot, lcdLogicalSize: {w, h}, flashKey(keyId), setHighlight(keyId, on), destroy() }` | **Tuyệt đối không import `LcdPlugin`**. Chỉ tạo `<svg>`/`<div>` rỗng cho `lcdSlot` rồi trao quyền vẽ vào khe đó cho `CalcComposer`! |
| **LCD** | `mountLcd(lcdSlotEl, ctx)` | `{ logicalSize, theme?, symbols? }` | `{ render(displayFrame, opts), setTheme(themeId), destroy() }` | Chỉ phụ thuộc `DisplayFrame` JSON. Cắm vào `faceplate.lcdSlot` **hoặc** `shell.presenterLcdSlot` đều chạy y hệt! |
| **Shell** | `mountShell(rootEl, ctx)` | `{ targetConfig, composerApi, availableOptions }` | `{ faceplateSlot, presenterLcdSlot?, onFrame(frame), onKeyEvent(keyId), destroy() }` | Tự động ẩn/hiện Model Switcher, Faceplate/LCD Switcher theo `targetConfig.ui` (App đơn lẻ ẩn sạch; Siêu App hiện đủ). |

### 3.3. Lược đồ `publish-targets/<target-id>.json` (3 chế độ xuất bản)

```json
{
  "schemaVersion": "1.0.0",
  "targetId": "fx580vnx-single-mobile",
  "appName": "Casio fx-580VN X Mobile",
  "mode": "single-config",
  "defaultSelection": {
    "model": "casio-fx580vnx",
    "backend": "casio-fx580vnx/backend/rust-wasm-v1",
    "faceplate": "casio-fx580vnx/faceplate/hybrid-signature",
    "lcd": "casio-fx580vnx/lcd/stn-classic-192x63",
    "shell": "shell/mobile-onehand"
  },
  "include": {
    "models": ["casio-fx580vnx"],
    "backends": ["casio-fx580vnx/backend/rust-wasm-v1"],
    "faceplates": ["casio-fx580vnx/faceplate/hybrid-signature"],
    "lcds": ["casio-fx580vnx/lcd/stn-classic-192x63"],
    "shells": ["shell/mobile-onehand"]
  },
  "ui": {
    "showModelSwitcher": false,
    "showFaceplateSwitcher": false,
    "showLcdSwitcher": false,
    "showShellSwitcher": false,
    "showBackendSwitcher": false
  },
  "runtime": {
    "allowCspFallback": false
  }
}
```

- **Khi xuất bản App đơn lẻ (`single-config`):** `tools/build-target.mjs` chỉ đưa đúng 4 module trong `include` vào `generated-registry.mjs` → trình đóng gói **tree-shake 100%** mọi dòng máy/skin khác.
- **Khi xuất bản App 1 máy nhiều cấu hình (`multi-config`):** `include.models` có 1 máy, `include.faceplates` / `lcds` / `shells` có nhiều phần tử → app chỉ chứa đúng 1 dòng máy nhưng bật đầy đủ bộ chọn giao diện.
- **Khi xuất bản Siêu App (`super-app`):** `include.models` có `≥ 2` dòng máy, `ui.showModelSwitcher = true` → người dùng chuyển mượt giữa các dòng máy, mỗi dòng máy tự lọc đúng danh sách Backend/Faceplate/LCD tương thích với `modelId` đó!

---

## 4. Quy Trình Phát Triển Độc Lập Từng Bộ Phận (`tools/workbench/`)

Mỗi thành viên hoặc agent có thể làm việc trên **1 mảnh duy nhất** qua 1 lệnh duy nhất:

| Bộ phận đang phát triển | Chế độ Workbench | Phụ thuộc cần có | Kiểm thử tự động |
| --- | --- | --- | --- |
| **LCD mới** (vd: `stn-math2d-svg`) | `workbench.html?part=lcd&id=...` | **0** Backend, **0** Faceplate (dùng 8 fixture `DisplayFrame` có sẵn!) | Snapshot & hiển thị đủ 8 trạng thái màn hình |
| **Faceplate mới** (vd: `emulator-clean`) | `workbench.html?part=faceplate&id=...` | **0** Backend, **0** LCD (gắn `<lcd-slot>` giả màu xanh lá + bảng log `keyId` khi bấm) | Gate V3 (50/50 phím) + Gate V4 + Gate V6 (0 đè chữ) |
| **Backend mới** (vd: `rust-v2`) | `node scripts/test-backend.mjs --id=...` | **0** trình duyệt, **0** UI | Gate G1–G7 (SSOT, Conformance, Golden, Fuzz, Parity) |
| **Shell mới** (vd: `tablet-split`) | `workbench.html?part=shell&id=...` | **0** Model thật (dùng Dummy Faceplate + Dummy LCD) | Responsive viewport Laptop / Tablet / Mobile |

---

## 5. 4 Cổng Kiểm Định Nền Tảng Mới (`P1 → P4`, chạy song song `G1–G7` & `V1–V6`)

| Gate | Tên cổng | Tiêu chí bắt buộc PASS |
| :---: | --- | --- |
| **P1** | **Manifest & Target Schema Audit** | 100% `model.manifest.json`, `plugin.manifest.json`, `publish-targets/*.json` hợp lệ schema; mọi ID trong `publish-targets/` tồn tại và khớp `modelId` + `contractVersion`. |
| **P2** | **Plugin Boundary Guard (Kiểm soát Độc Lập)** | Quét tĩnh toàn bộ `import` trong `models/*/{backends,faceplates,lcds}/*` và `shells/*`: **0** lệnh import xuyên sang plugin anh em hay dòng máy khác (chỉ được import từ `packages/contracts/` hoặc tài nguyên nội bộ của chính model/plugin đó). |
| **P3** | **Standalone Workbench Smoke Test** | Khởi chạy độc lập từng loại plugin (`lcd`, `faceplate`, `shell`, `backend`) bằng fixture giả lập → **0 lỗi runtime**, mount/destroy sạch không rò rỉ listener. |
| **P4** | **3-Mode Publish & Tree-Shaking Audit** | Build thực tế đủ 3 target mẫu (`single-config`, `multi-config`, `super-app`), kiểm tra gói `single-config` chứa **0 tham chiếu/0 byte** tới model hoặc faceplate/LCD không nằm trong `include`. |
