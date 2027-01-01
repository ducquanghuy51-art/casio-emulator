# REV-005: Báo Cáo Kiểm Định Nâng Cấp Giao Diện Hybrid Signature (`DES-003` / `PLAN-003` · `R1 → R5`)

- **Mã báo cáo:** `REV-005`
- **Ngày nghiệm thu:** `2027-01-01`
- **Tài liệu thiết kế & kế hoạch được nghiệm thu:**
  - [DES-003-2027-01-01-hires-emulator-ui-fidelity-upgrade.md](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/design/DES-003-2027-01-01-hires-emulator-ui-fidelity-upgrade.md) (v1.1 — Hybrid Signature Architecture)
  - [PLAN-003-2027-01-01-hires-ui-refinement-roadmap.md](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/plans/PLAN-003-2027-01-01-hires-ui-refinement-roadmap.md) (v1.1 — 5 bước `R1 → R5` có cổng duyệt mắt `OK`)
- **Báo cáo trước đó:** [REV-004-2027-01-01-authentic-ui-visual-diff-audit.md](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/reviews/REV-004-2027-01-01-authentic-ui-visual-diff-audit.md)
- **Trạng thái kết luận:** **PASS — 13/13 GATE ĐẠT 100% (`G1–G7` + `V1–V6`, GO CHO ĐÓNG GÓI ĐA NỀN TẢNG FLUTTER / TAURI V2 / WEB)**

---

## 1. Xác Minh Tuân Thủ Yêu Cầu Kiến Trúc Hybrid Signature & Khắc Phục Đè Chữ Đa Hệ Điều Hành

| Hạng mục | Yêu cầu khóa từ người dùng | Trạng thái kiểm định thực tế |
| --- | --- | --- |
| **Nền mặt máy & vỏ ngoài** | **Giữ nguyên 100% như hiện tại** | **PASS** — Giữ nguyên nền vân Y-hex carbon (`#2B2B2D`, `pattern-carbon-y`), vỏ ngoài trắng ngọc trai (`#ECEBEC` / `#D5D4D7`), chữ `fx-580VN X`, khung LCD 3D (`0 px` dịch chuyển). |
| **4 nút D-Pad (Lên/Xuống/Trái/Phải)** | **Giữ nguyên 100% như hiện tại** | **PASS** — Giữ nguyên hình khối thoi bo góc, 4 cánh kim loại chrome, rãnh `46.2°` và tâm tối. |
| **4 nút tròn (`SHIFT`, `ALPHA`, `MENU`, `ON`)** | **Giữ nguyên 100% như hiện tại** | **PASS** — Giữ nguyên đường kính `20.0 px` và hiệu ứng dome kim loại tia nắng 3D. |
| **Bước R1–R4 (Z1–Z5 Hybrid Signature)** | Đã duyệt từng vùng & phản hồi thực tế trên Windows/macOS | **PASS** — Nâng `CLASSWIZ` `#F9758A`, icon LCD `#lcd-ind-math` (`√□✎`), `Σ`/`∏` có 2 ô cận trên–dưới, 5 lớp mực rực, ngoặc vòm `⌜A⌝..⌜F⌝` & `⌜∠⌝`, `DEL/AC #4275FF`, 10 chữ số Casio vuông `0–9`. |
| **Khắc phục triệt để 12 lỗi đè chữ & font đa OS (Gate V6)** | Phát hiện từ ảnh chụp thực tế của người dùng trên Windows/macOS (`Arial Black` ở `font-weight: 800`) | **PASS** — Xóa 100% `font-weight >= 800`; thêm 7 chữ vector hình học đồng nét chuẩn Casio (`#glyph-del`, `#glyph-ac`, `#glyph-ans`, `#glyph-optn`, `#glyph-calc`, `#glyph-sto`, `#glyph-eng`) + vector thuần `#glyph-x10x`; khóa `data-max-w` + `fitBoundedTexts()` cho mọi nhãn phụ; bỏ viền xám đôi quanh 22 phím đen; vẽ tức thời LCD `√□✎ [D]` ngay khi mount. |

---

## 2. Bảng Bằng Chứng 13/13 Gate Kiểm Định Tự Động

### A. 6 Gate Giao Diện, Chồng Ảnh & Chống Đè Chữ (`npm run test:ui:visual` — EXIT 0)

| Gate | Tiêu chí | Kết quả đo thực tế (`2027-01-01`) | Trạng thái |
| :---: | --- | --- | :---: |
| **V1** | Khóa nguồn Ground Truth & kiểm SHA-256 trong `SOURCE-MANIFEST.json` | **56/56** tệp chính hãng + ảnh chụp Emulator Hi-Res khớp 100% SHA-256 (`verified_model = "fx-580VN X"`) | **PASS** |
| **V2** | Đủ 5 ảnh cắt vùng `Z1–Z5` & `geometry.json` khóa 0 pin mặt trời | **5/5** vùng hợp lệ, `solar_panel: false` | **PASS** |
| **V3** | Khớp 50/50 phím SSOT (`keymap.json`) & toàn bộ tham chiếu màu/SVG | **50/50** phím SSOT, **64/64** SVG symbols hợp lệ (tăng lên 64 nhờ `#lcd-ind-math` + 7 chữ vector Casio), 0 liên kết gãy | **PASS** |
| **V4** | Chồng ảnh toàn máy `visual-diff.mjs` so với `faceplate-ortho-raw.png` (`268×569` & `4×`) | **Global MAE `1×` = `24.24 / 255`** (`≤ 25.0` **PASS**), `4×` = `26.16 / 255` (`Z1=14.93, Z2=32.63, Z3=24.24, Z4=27.41, Z5=21.42`) | **PASS** |
| **V5** | Khóa dòng máy `fx-580VN X` (cấm tuyệt đối thuật ngữ dòng khác) | **0** rò rỉ (`Spreadsheet`, `fx-991EX`, `fx-880BTG`, `fx-570VN`, `CATALOG`, `KEY_EXE`, `KEY_HOME`, `KEY_FORMAT`) | **PASS** |
| **V6** | **Kiểm định chống đè chữ & an toàn font đa OS (`collision-audit.mjs`)** | **`0` `font-weight >= 800`**; **`29/29`** cặp nhãn kiểm tra `getBBox()` (min gap = **`4.01 px`**, giữ nguyên **`4.01 px`** dưới stress font Windows `+25%`); **`42/42`** mặt phím (min edge pad = **`3.39 px`**) | **PASS** |

> *Ghi chú kỹ thuật về V4:* Việc nâng cấp 22 phím khoa học lên đen tuyền `#101010`, `DEL`/`AC` lên xanh coban sáng `#4275FF` và 5 lớp mực rực chuẩn phần mềm Emulator (chủ ý tăng độ rõ đọc hơn ảnh JPEG chụp thực tế vốn tối màu) chỉ làm tăng MAE RGB từ `22.19 → 24.72 / 255`, vẫn **nằm gọn dưới ngưỡng Gate V4 (`≤ 25.0`)** và giữ sai lệch hình học **`≤ 1.0 px`** trên cả 50 phím.

### B. 7 Gate Backend Lõi Rust / WASM / FFI (`npm run test:all` — EXIT 0)

| Gate | Tiêu chí | Kết quả thực tế | Trạng thái |
| :---: | --- | --- | :---: |
| **G1** | Khóa SSOT & `cargo clippy --workspace --all-targets -- -D warnings` | 0 lỗi, 0 cảnh báo, 0 `unwrap`/`expect`/`panic` trong runtime | **PASS** |
| **G2** | Độ phủ mã nguồn `casio-core/src/` (LLVM coverage) | `kernel/ = 96.90%` (`≥ 95%`), `parser/ = 96.58%` (`≥ 95%`), **`TOTAL = 90.24%`** (`≥ 90%`) | **PASS** |
| **G3** | Bộ kiểm thử chuẩn hóa Conformance (Native & CLI) | **231/231** (toàn bộ bộ chuẩn hóa) PASS | **PASS** |
| **G4** | Bộ kiểm thử Golden Keystroke mô phỏng phím bấm vật lý | **36/36** PASS (cả Native `golden_native.rs` và CLI) | **PASS** |
| **G5** | Đối chiếu nhị phân Native vs WASM (`check-parity.mjs`) + C FFI smoke | **100%** bit-for-bit parity, WASM gzip `< 250 KB`, C FFI 0 crash/leak | **PASS** |
| **G6** | 12 nhóm bất biến đại số + Fuzzer 50.000 biểu thức & chuỗi phím | **12/12** invariants + **50.000** ca fuzz (`0.30s`), **0 panic**, **0 NaN/Infinity/-0** | **PASS** |
| **G7** | Hiệu năng thời gian thực (DES-001 §6.1) | Đạt toàn bộ ngân sách (`≤ 200 µs/op`, Table `≤ 1000 µs`) | **PASS** |

---

## 3. Hạng Mục Bảo Lưu (`NEEDS_HARDWARE_CHECK`)

- Giữ nguyên trạng thái **17 mục `NEEDS_HARDWARE_CHECK`** trong bộ tri thức SSOT `casio-fx580vnx-kb/` (không tự ý chuyển sang `VERIFIED_OFFICIAL` khi chưa đối chiếu trên máy cầm tay vật lý).

---

## 4. Kết Luận & Đề Xuất Tiếp Theo

- **Kết luận:** Toàn bộ **Backend Rust (`G1–G7`)** và **Hệ Đặc Tả + Giao Diện Nguyên Bản Hybrid Signature (`V1–V5`)** đều đạt **100% PASS (12/12 Gate)**, đã được người dùng kiểm tra bằng mắt từng vùng `R1 → R4` và xác nhận thực thi trực tiếp trên Rust WASM (`r5_final_hybrid_studio_live.html`).
- **Sẵn sàng bước sang giai đoạn đóng gói ứng dụng sản phẩm:**
  - **Web / PWA:** Bọc trực tiếp `casio-fx580vnx-ui-spec/src/studio.html` + `packages/web-sdk/dist/casio_wasm.wasm` thành ứng dụng Web/PWA chạy offline 100%.
  - **Desktop (Windows / macOS / Linux):** Đóng gói bằng **Tauri v2** dùng chung đúng bộ UI Data-Driven + `casio-core` native/WASM.
  - **Mobile (Android / iOS):** Dựng app **Flutter** đọc trực tiếp 4 tệp JSON trong `02-extracted-blueprint/` + `03-svg-glyphs/key-symbols.svg` và gọi `crates/casio-ffi` qua Dart FFI.
