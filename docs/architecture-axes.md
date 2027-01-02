# Cấu trúc thư mục 4 trục kiến trúc

<!-- TỆP SINH TỰ ĐỘNG bởi scripts/gen-architecture-axes.mjs. Không sửa tay. -->

Máy tính được lắp từ 4 trục độc lập, mỗi trục đổi được riêng mà không mất phép tính đang bấm (xem [DES-004](./design/DES-004-2027-01-01-modular-multi-model-composable-platform.md)).

**Cập nhật:** sau khi thêm, xóa, đổi tên hoặc sửa manifest của một bộ phận, chạy `npm run docs:axes`. `npm run test:platform` báo lỗi nếu tệp này đã cũ.

## Tổng quan

| Trục | Vai trò | Thư mục | Hàm khởi tạo | Số bộ phận |
| --- | --- | --- | --- | :---: |
| Trục 1: Backend | Lõi tính toán và máy trạng thái phím | `models/<dòng-máy>/backends/` | `createBackend(opts)` | 3 |
| Trục 2: Faceplate | Vỏ máy, phím, nhãn in; chừa khe `<lcd-slot>` | `models/<dòng-máy>/faceplates/` | `mountFaceplate(hostEl, ctx)` | 4 |
| Trục 3: LCD | Vẽ màn hình từ `DisplayFrame` | `models/<dòng-máy>/lcds/` | `mountLcd(lcdSlotEl, ctx)` | 5 |
| Trục 4: Device Shell | Bố cục theo thiết bị, dùng chung mọi dòng máy | `shells/` | `mountShell(rootEl, ctx)` | 4 |

## Cây thư mục

```text
casio-emulator/
├── models/
│   ├── casio-fx580vnx/  # Casio fx-580VN X (ClassWiz)
│   │   ├── model.manifest.json
│   │   ├── backends/  # Trục 1: Backend
│   │   │   ├── js-preview-v1/
│   │   │   │   ├── calculator.mjs
│   │   │   │   ├── decimal.mjs
│   │   │   │   ├── format.mjs
│   │   │   │   ├── functions.mjs
│   │   │   │   ├── index.mjs
│   │   │   │   ├── keys.mjs
│   │   │   │   ├── plugin.manifest.json
│   │   │   │   └── values.mjs
│   │   │   └── rust-wasm-v1/
│   │   │       ├── index.mjs
│   │   │       └── plugin.manifest.json
│   │   ├── faceplates/  # Trục 2: Faceplate
│   │   │   ├── emulator-clean/
│   │   │   │   ├── index.mjs
│   │   │   │   └── plugin.manifest.json
│   │   │   ├── hybrid-signature/
│   │   │   │   ├── index.mjs
│   │   │   │   └── plugin.manifest.json
│   │   │   └── rune-armor/
│   │   │       ├── chassis.mjs
│   │   │       ├── geometry.mjs
│   │   │       ├── glyph-data.mjs
│   │   │       ├── index.mjs
│   │   │       ├── keycaps.mjs
│   │   │       ├── lettering.mjs
│   │   │       ├── plugin.manifest.json
│   │   │       └── svg-kit.mjs
│   │   └── lcds/  # Trục 3: LCD
│   │       ├── high-contrast-oled/
│   │       │   ├── index.mjs
│   │       │   └── plugin.manifest.json
│   │       ├── stn-classic-192x63/
│   │       │   ├── index.mjs
│   │       │   └── plugin.manifest.json
│   │       ├── stn-math2d-svg/
│   │       │   ├── index.mjs
│   │       │   └── plugin.manifest.json
│   │       └── stn-pixel-exact-192x63/
│   │           ├── index.mjs
│   │           └── plugin.manifest.json
│   └── demo-scientific-lite/  # Demo Scientific Lite (Sample Model #2)
│       ├── model.manifest.json
│       ├── backends/  # Trục 1: Backend
│       │   └── js-lite-v1/
│       │       ├── index.mjs
│       │       └── plugin.manifest.json
│       ├── faceplates/  # Trục 2: Faceplate
│       │   └── nordic-minimal/
│       │       ├── index.mjs
│       │       └── plugin.manifest.json
│       └── lcds/  # Trục 3: LCD
│           └── mono-amber-160x48/
│               ├── index.mjs
│               └── plugin.manifest.json
└── shells/  # Trục 4: Device Shell
    ├── compact-widget/
    │   ├── index.mjs
    │   └── plugin.manifest.json
    ├── desktop-studio/
    │   ├── index.mjs
    │   └── plugin.manifest.json
    ├── mobile-onehand/
    │   ├── index.mjs
    │   └── plugin.manifest.json
    └── tablet-split/
        ├── index.mjs
        └── plugin.manifest.json
```

Mỗi bộ phận gồm `plugin.manifest.json` (khai báo) và `index.mjs` (mã chạy).

## Trục 1: Backend

| Bộ phận | Tên hiển thị | Mặc định của dòng máy | Mã dùng chung mà nó gọi |
| --- | --- | :---: | --- |
| [`models/casio-fx580vnx/backends/js-preview-v1`](../models/casio-fx580vnx/backends/js-preview-v1) | JS Preview Engine v1 (CSP-Safe Zero-WASM) |  | Không |
| [`models/casio-fx580vnx/backends/rust-wasm-v1`](../models/casio-fx580vnx/backends/rust-wasm-v1) | Rust WASM Engine v1 (casio-core 24-digit Dec24) | ✓ | [`packages/web-sdk/src/index.mjs`](../packages/web-sdk/src/index.mjs) |
| [`models/demo-scientific-lite/backends/js-lite-v1`](../models/demo-scientific-lite/backends/js-lite-v1) | Lite Pure-JS Backend v1 | ✓ | Không |

## Trục 2: Faceplate

| Bộ phận | Tên hiển thị | Mặc định của dòng máy | Mã dùng chung mà nó gọi |
| --- | --- | :---: | --- |
| [`models/casio-fx580vnx/faceplates/emulator-clean`](../models/casio-fx580vnx/faceplates/emulator-clean) | Emulator Clean (Flat Matte #4B4D4A · Official PC Style) |  | [`casio-fx580vnx-ui-spec/src/faceplate-renderer.js`](../casio-fx580vnx-ui-spec/src/faceplate-renderer.js) |
| [`models/casio-fx580vnx/faceplates/hybrid-signature`](../models/casio-fx580vnx/faceplates/hybrid-signature) | Hybrid Signature (Carbon + Chrome + 64 Vector) | ✓ | [`casio-fx580vnx-ui-spec/src/faceplate-renderer.js`](../casio-fx580vnx-ui-spec/src/faceplate-renderer.js) |
| [`models/casio-fx580vnx/faceplates/rune-armor`](../models/casio-fx580vnx/faceplates/rune-armor) | Rune Armor (Gold · Cyan Glow · Fantasy) |  | Không |
| [`models/demo-scientific-lite/faceplates/nordic-minimal`](../models/demo-scientific-lite/faceplates/nordic-minimal) | Nordic Minimal (24-Key Compact Slate) | ✓ | Không |

## Trục 3: LCD

| Bộ phận | Tên hiển thị | Mặc định của dòng máy | Mã dùng chung mà nó gọi |
| --- | --- | :---: | --- |
| [`models/casio-fx580vnx/lcds/high-contrast-oled`](../models/casio-fx580vnx/lcds/high-contrast-oled) | High-Contrast OLED (Pixel-Exact Dark Mode · Luminous Cyan) |  | [`casio-fx580vnx-ui-spec/src/lcd-pixel-engine/dom-canvas-adapter.mjs`](../casio-fx580vnx-ui-spec/src/lcd-pixel-engine/dom-canvas-adapter.mjs) |
| [`models/casio-fx580vnx/lcds/stn-classic-192x63`](../models/casio-fx580vnx/lcds/stn-classic-192x63) | STN Classic 192×63 (Authentic ClassWiz Monochrome) | ✓ | [`casio-fx580vnx-ui-spec/src/svg-lcd.mjs`](../casio-fx580vnx-ui-spec/src/svg-lcd.mjs) |
| [`models/casio-fx580vnx/lcds/stn-math2d-svg`](../models/casio-fx580vnx/lcds/stn-math2d-svg) | STN Math2D SVG (Phân số xếp tầng · Căn thức · Lũy thừa 2D) |  | [`casio-fx580vnx-ui-spec/src/svg-lcd.mjs`](../casio-fx580vnx-ui-spec/src/svg-lcd.mjs) |
| [`models/casio-fx580vnx/lcds/stn-pixel-exact-192x63`](../models/casio-fx580vnx/lcds/stn-pixel-exact-192x63) | STN Pixel-Exact 194×73 (Hardware ROM 0-Diff) |  | [`casio-fx580vnx-ui-spec/src/lcd-pixel-engine/dom-canvas-adapter.mjs`](../casio-fx580vnx-ui-spec/src/lcd-pixel-engine/dom-canvas-adapter.mjs) |
| [`models/demo-scientific-lite/lcds/mono-amber-160x48`](../models/demo-scientific-lite/lcds/mono-amber-160x48) | Retro Amber 160×48 LCD | ✓ | Không |

## Trục 4: Device Shell

| Bộ phận | Tên hiển thị | Mã dùng chung mà nó gọi |
| --- | --- | --- |
| [`shells/compact-widget`](../shells/compact-widget) | Compact Widget (Embeddable Floating Frame) | Không |
| [`shells/desktop-studio`](../shells/desktop-studio) | Desktop Studio (Calculator + Presenter LCD + Keylog) | Không |
| [`shells/mobile-onehand`](../shells/mobile-onehand) | Mobile One-Hand (Full-Viewport Portrait) | Không |
| [`shells/tablet-split`](../shells/tablet-split) | Tablet Split (Side-by-Side Calculator + Live LCD) | Không |

## Mã dùng chung ngoài 4 trục

| Đường dẫn | Nội dung |
| --- | --- |
| [`packages/contracts/src`](../packages/contracts/src) | Hợp đồng giao diện 4 trục và JSON Schema |
| [`packages/composer/src`](../packages/composer/src) | `CalcComposer`: lắp 4 trục, đổi nóng từng trục; `PluginRegistry` |
| [`packages/web-sdk/src`](../packages/web-sdk/src) | SDK nạp WASM cho backend `rust-wasm-v1` |
| [`crates/casio-core/src`](../crates/casio-core/src) | Lõi tính toán Rust (kernel, parser, controller, modes) |
| [`crates/casio-wasm/src`](../crates/casio-wasm/src) | Cầu nối `casio-core` sang WebAssembly |
| [`crates/casio-ffi/src`](../crates/casio-ffi/src) | Cầu nối `casio-core` sang C ABI cho ứng dụng native |
| [`casio-fx580vnx-ui-spec/src/faceplate-renderer.js`](../casio-fx580vnx-ui-spec/src/faceplate-renderer.js) | Bộ vẽ vỏ máy dùng chung cho các Faceplate fx-580VN X |
| [`casio-fx580vnx-ui-spec/src/lcd-renderer.js`](../casio-fx580vnx-ui-spec/src/lcd-renderer.js) | Thanh trạng thái, MENU và màn hình lỗi dạng SVG |
| [`casio-fx580vnx-ui-spec/src/svg-lcd.mjs`](../casio-fx580vnx-ui-spec/src/svg-lcd.mjs) | LCD dạng SVG dùng chung cho STN Classic và STN Math2D |
| [`casio-fx580vnx-ui-spec/src/lcd-pixel-engine`](../casio-fx580vnx-ui-spec/src/lcd-pixel-engine) | Bộ vẽ LCD khớp từng pixel 194×73 |
| [`casio-fx580vnx-ui-spec/02-extracted-blueprint`](../casio-fx580vnx-ui-spec/02-extracted-blueprint) | Số đo, bảng màu, ma trận phím, font và biểu tượng LCD |
| [`casio-fx580vnx-ui-spec/03-svg-glyphs`](../casio-fx580vnx-ui-spec/03-svg-glyphs) | Ký hiệu phím dạng vector |
| [`casio-fx580vnx-kb/02-core-data`](../casio-fx580vnx-kb/02-core-data) | SSOT: phím, chế độ, hằng số, mã lỗi |
| [`publish-targets`](../publish-targets) | Cấu hình xuất bản: chọn bộ phận nào vào ứng dụng nào |
| [`tools/build-target.mjs`](../tools/build-target.mjs) | Đóng gói một publish target vào `dist/apps/<target>/` |
| [`tools/workbench`](../tools/workbench) | Thử riêng từng LCD, Faceplate, Shell |
| [`apps/web-pwa`](../apps/web-pwa) | Trang web tối giản khởi động `CalcComposer` |

## Bộ phận nào nằm trong ứng dụng nào

`●` là bộ phận chạy khi mở ứng dụng, `○` là bộ phận có sẵn để chuyển sang.

| Bộ phận | [casio-super-app](../publish-targets/casio-super-app.json) | [fx580vnx-pro-studio](../publish-targets/fx580vnx-pro-studio.json) | [fx580vnx-single-mobile](../publish-targets/fx580vnx-single-mobile.json) |
| --- | :---: | :---: | :---: |
| `casio-fx580vnx/backend/js-preview-v1` | ○ | ○ |  |
| `casio-fx580vnx/backend/rust-wasm-v1` | ● | ● | ● |
| `demo-scientific-lite/backend/js-lite-v1` | ○ |  |  |
| `casio-fx580vnx/faceplate/emulator-clean` | ○ | ○ |  |
| `casio-fx580vnx/faceplate/hybrid-signature` | ● | ● | ● |
| `casio-fx580vnx/faceplate/rune-armor` | ○ | ○ |  |
| `demo-scientific-lite/faceplate/nordic-minimal` | ○ |  |  |
| `casio-fx580vnx/lcd/high-contrast-oled` | ○ | ○ |  |
| `casio-fx580vnx/lcd/stn-classic-192x63` | ○ | ○ | ● |
| `casio-fx580vnx/lcd/stn-math2d-svg` | ○ | ○ |  |
| `casio-fx580vnx/lcd/stn-pixel-exact-192x63` | ● | ● |  |
| `demo-scientific-lite/lcd/mono-amber-160x48` | ○ |  |  |
| `shell/compact-widget` | ○ | ○ |  |
| `shell/desktop-studio` | ● | ● |  |
| `shell/mobile-onehand` | ○ | ○ | ● |
| `shell/tablet-split` | ○ | ○ |  |
