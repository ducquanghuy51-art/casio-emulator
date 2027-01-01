# REV-005: Báo Cáo Kiểm Định Nâng Cấp Giao Diện Hybrid Signature (`DES-003` / `PLAN-003` · `R1 → R5`)

- **Mã báo cáo:** `REV-005`
- **Ngày nghiệm thu:** `2027-01-01`
- **Tài liệu thiết kế & kế hoạch được nghiệm thu:**
  - [DES-003-2027-01-01-hires-emulator-ui-fidelity-upgrade.md](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/design/DES-003-2027-01-01-hires-emulator-ui-fidelity-upgrade.md) (v1.1 — Hybrid Signature Architecture)
  - [PLAN-003-2027-01-01-hires-ui-refinement-roadmap.md](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/plans/PLAN-003-2027-01-01-hires-ui-refinement-roadmap.md) (v1.1 — 5 bước `R1 → R5` có cổng duyệt mắt `OK`)
- **Báo cáo trước đó:** [REV-004-2027-01-01-authentic-ui-visual-diff-audit.md](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/reviews/REV-004-2027-01-01-authentic-ui-visual-diff-audit.md)
- **Trạng thái kết luận:** **PASS — 12/12 GATE ĐẠT 100% (GO CHO ĐÓNG GÓI ĐA NỀN TẢNG FLUTTER / TAURI V2 / WEB)**

---

## 1. Xác Minh Tuân Thủ Yêu Cầu Kiến Trúc Hybrid Signature Đã Chốt Với Người Dùng

| Hạng mục | Yêu cầu khóa từ người dùng | Trạng thái kiểm định thực tế |
| --- | --- | --- |
| **Nền mặt máy & vỏ ngoài** | **Giữ nguyên 100% như hiện tại** | **PASS** — Giữ nguyên nền vân Y-hex carbon (`#2B2B2D`, `pattern-carbon-y`), vỏ ngoài trắng ngọc trai (`#ECEBEC` / `#D5D4D7`), chữ `fx-580VN X`, khung LCD 3D (`0 px` dịch chuyển). |
| **4 nút D-Pad (Lên/Xuống/Trái/Phải)** | **Giữ nguyên 100% như hiện tại** | **PASS** — Giữ nguyên hình khối thoi bo góc, 4 cánh kim loại chrome, rãnh `46.2°` và tâm tối (`0 byte` thay đổi trong khối D-Pad của `faceplate-renderer.js`). |
| **4 nút tròn (`SHIFT`, `ALPHA`, `MENU`, `ON`)** | **Giữ nguyên 100% như hiện tại** | **PASS** — Giữ nguyên đường kính `20.0 px` và hiệu ứng dome kim loại tia nắng 3D (`0 byte` thay đổi trong khối nút tròn). |
| **Bước R1 (Z1 & Z2 + Mực in)** | Đã được người dùng duyệt `OK` | **PASS** — Nâng `CLASSWIZ` sang `#F9758A`, kính STN `#D7E3D7`, 5 lớp mực rực (`#FFFFFF`, `#F4DF6A`, `#EB838C`, `#589CE3`, `#9A86E9`), vẽ mới 1:1 icon LCD `#lcd-ind-math` (`√□` + **bút chì chéo**) và ô `[D]` viền đậm. |
| **Bước R2 (Z3 Nhãn & `OPTN/CALC/∫/x` + `Σ`/`∏`)** | Đã được người dùng duyệt `OK` | **PASS** — Nắp phím đen tuyền `#101010` nổi khối trên carbon, bổ sung đủ **2 ô chữ nhật rỗng cận trên–dưới** cho `#glyph-sum` (`Σ`) và `#glyph-prod` (`∏`), sắc nét `d/dx ■`, `SOLVE =`, `:`, `OPTN`, `CALC`, `∫□■`, `x`. |
| **Bước R3 (Z4 18 Phím Khoa Học & Ngoặc `⌜A⌝`)** | Đã được người dùng duyệt `OK` | **PASS** — 18 phím khoa học đen tuyền `#101010`, tăng ~20% cỡ & độ đậm 5 lớp mực, ngoặc vòm hở chân `⌜A⌝..⌜F⌝` & `⌜∠⌝` thả sát viền phím có khoảng thở sạch (không chạm chữ), vẽ lại `° , ”` (`#glyph-dms`) dạng phẩy cong đậm chuẩn Casio. |
| **Bước R4 (Z5 20 Phím Số & `DEL/AC #4275FF`)** | Đã được người dùng duyệt `OK` | **PASS** — 10 vector chữ số Casio vuông bo góc `0–9`, chấm tròn đậm `•`, `×10ˣ`, `Ans`, `DEL/AC` xanh coban tươi `#4275FF`, 18 phím số trắng sáng `#F0EBEF` chữ `#1C1D20`, nhãn `SHIFT`/`ALPHA` phía trên đậm rõ. |
| **Bước R5 (Audit 12 Gate + Live Studio + Push)** | Đã được người dùng duyệt `OK` | **PASS** — Đủ 12/12 Gate PASS, Studio live WASM (`r5_final_hybrid_studio_live.html`) khởi chạy sạch và chạy lõi Rust WASM thực. |

---

## 2. Bảng Bằng Chứng 12/12 Gate Kiểm Định Tự Động

### A. 5 Gate Giao Diện & Nguồn Tham Chiếu (`npm run test:ui:visual` — EXIT 0)

| Gate | Tiêu chí | Kết quả đo thực tế (`2027-01-01`) | Trạng thái |
| :---: | --- | --- | :---: |
| **V1** | Khóa nguồn Ground Truth & kiểm SHA-256 trong `SOURCE-MANIFEST.json` | **56/56** tệp chính hãng + ảnh chụp Emulator Hi-Res khớp 100% SHA-256 (`verified_model = "fx-580VN X"`) | **PASS** |
| **V2** | Đủ 5 ảnh cắt vùng `Z1–Z5` & `geometry.json` khóa 0 pin mặt trời | **5/5** vùng hợp lệ, `solar_panel: false` | **PASS** |
| **V3** | Khớp 50/50 phím SSOT (`keymap.json`) & toàn bộ tham chiếu màu/SVG | **50/50** phím SSOT, **57/57** SVG symbols hợp lệ (tăng từ 56 lên 57 nhờ `#lcd-ind-math`), 0 liên kết gãy | **PASS** |
| **V4** | Chồng ảnh toàn máy `visual-diff.mjs` so với `faceplate-ortho-raw.png` (`268×569` & `4×`) | **Global MAE `1×` = `24.72 / 255`** (`≤ 25.0` **PASS**), `4×` = `26.79 / 255` (`Z1=14.93, Z2=32.63, Z3=24.55, Z4=27.27, Z5=22.76`) | **PASS** |
| **V5** | Khóa dòng máy `fx-580VN X` (cấm tuyệt đối thuật ngữ dòng khác) | **0** rò rỉ (`Spreadsheet`, `fx-991EX`, `fx-880BTG`, `fx-570VN`, `CATALOG`, `KEY_EXE`, `KEY_HOME`, `KEY_FORMAT`) | **PASS** |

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
