# DES-002 — Thiết kế Nguồn Chuẩn Thị Giác & Giao diện Nguyên bản Casio fx-580VN X

- **Mã tài liệu:** `DES-002-2027-01-01-casio-fx580vnx-authentic-ui-and-lcd-spec`
- **Ngày tạo:** `2027-01-01`
- **Trạng thái:** Đã khóa chiến lược **Hướng A** (Người dùng phê duyệt ngày `2027-01-01`)
- **Kế thừa từ:**
  - `docs/design/DES-001-2026-12-31-backend-engine-and-strict-testing.md`
  - `docs/reviews/REV-003-2027-01-01-backend-final-strict-audit.md` (Verdict: `GO`)
- **Kế hoạch thực thi tương ứng:** `docs/plans/PLAN-002-2027-01-01-zone-by-zone-ui-extraction-and-build.md`

---

## 1. Mục tiêu & Nguyên tắc Tối thượng (Ground-Truth-First, Zero-Hallucination)

Xây dựng bộ đặc tả thị giác đo trực tiếp từ tư liệu chính hãng (`casio-fx580vnx-ui-spec/`) và giao diện **Data-Driven** cho máy tính khoa học **Casio fx-580VN X (ClassWiz Vietnam Edition)** sao cho hình học khung vỏ, 50 phím vật lý, 5 lớp mực in, chất liệu bề mặt và màn hình LCD STN `192×63` khớp sát nguyên bản nhất có thể.

### Các luật cấm tuyệt đối
1. **Không thiết kế theo trí nhớ:** Mọi tọa độ (`%`), bán kính bo góc, mã màu hex, vị trí nhãn phụ (trái / giữa / phải) và hình dáng icon đều phải đo/đối chiếu trực tiếp từ `00-official-sources/`.
2. **Khóa danh tính phần cứng `fx-580VN X`:** Tuyệt đối không đưa `Spreadsheet`/`QR Code` (`fx-991EX`), phím `MODE` (`fx-570VN PLUS`), `HOME`/`CATALOG`/`FORMAT`/`EXE` (`fx-880BTG`), hay **ô pin mặt trời** (máy thật `fx-580VN X` dùng 1 pin AAA, không có ô pin mặt trời) vào bản nguyên bản.
3. **Không code trước khi duyệt blueprint:** Không viết HTML/CSS sản phẩm trong `casio-fx580vnx-ui-spec/src/` cho tới khi từng vùng `Z1 → Z5` được trích xuất vào `02-extracted-blueprint/` và được người dùng xác nhận bằng mắt (`OK`).
4. **Kiểm chứng chống gian dối (Visual Proof Mandatory):** Tại mỗi chốt vùng (`Z1–Z5`) và lắp ráp toàn phần, bắt buộc xuất ảnh so sánh **Cạnh nhau (Side-by-Side)** + **Chồng mờ 50% (`overlay-diff-50pct.png`)** so trực tiếp với ảnh gốc chính hãng để người dùng đối chiếu bằng mắt.

---

## 2. Nguồn Chuẩn Ground Truth Đã Khóa (Hướng A)

Toàn bộ được ghi nhận kèm SHA-256 trong `casio-fx580vnx-ui-spec/00-official-sources/SOURCE-MANIFEST.json`:

| Thành phần | Tệp khóa chuẩn | Nguồn chính hãng | Vai trò trích xuất |
| :--- | :--- | :--- | :--- |
| **Ảnh mặt trước 90° gốc** | `00-official-sources/faceplate/fx-580VNX_Seq1.jpg` (`720×600`) | `www.casio.com` DAM | Nguồn gốc sạch 100%, thẳng góc 90°, 0 watermark, 0 tem che |
| **Ảnh thân máy cắt sát biên** | `00-official-sources/faceplate/faceplate-ortho-raw.png` (`268×569`, tỷ lệ `H/W = 2.1231`) | Cắt lossless từ `fx-580VNX_Seq1.jpg` (`x: 226..493, y: 16..584`) | Hệ quy chiếu đo `%` cho `geometry.json`, lấy mẫu màu hex cho `palette-and-materials.json`, và làm ảnh gốc chồng diff ở Pha 4 |
| **HDSD PDF chính hãng** | `00-official-sources/manuals/fx-580VNX_VI.pdf` (`3.9 MB`) | `www.casio.com` Support | Đối chiếu 100% nhãn phụ siêu nhỏ, 5 lớp mực in, ký hiệu toán học & nhãn menu EN/VI |
| **Ảnh LCD & 12 Icon gốc 1:1** | `00-official-sources/lcd-screens/*.png` (`51` tệp PNG) | `support.casio.com/global/vi/fx/manual/fx-580VNX_VI/` | Trích chuẩn 12 icon MENU thật, lưới 4×2 cuộn 2 trang (`05_Mode_01.png`), thanh 17 chỉ báo, SETUP, Toán 2D, Matrix, Table, Equation, Error |
| **SSOT hành vi & phím** | `casio-fx580vnx-kb/02-core-data/*.json` | Repo SSOT (Gate G1 PASS) | Khóa danh sách đúng 50 `key_id`, 12 chế độ, 17 chỉ báo |

> **Ghi chú minh bạch về độ phân giải Hướng A:** Ảnh chính hãng `faceplate-ortho-raw.png` có chiều dọc `569 px` (thấp hơn ngưỡng lý tưởng `1200 px`). Để bù độ nét sub-pixel ở chữ phụ siêu nhỏ, mọi nhãn phím phải được đối chiếu chéo giữa `01-zone-crops/` (phóng to giữ nét) + `fx-580VNX_VI.pdf` + `keymap.json`. Mọi tọa độ được lưu theo tỷ lệ phần trăm (`%`) để khi nâng cấp lên ảnh `≥ 1200 px` sau này chỉ cần chạy lại `visual-diff.mjs`.

---

## 3. Phân rã 5 Vùng Phần cứng (`Z1 → Z5`) & Kiến trúc Data-Driven

```text
casio-fx580vnx-ui-spec/
├── 00-official-sources/          # Ground Truth bất biến (PDF + Faceplate + 51 LCD PNGs + Manifest)
├── 01-zone-crops/                # 5 ảnh cắt phóng to + lưới thước đo % (z1..z5)
├── 02-extracted-blueprint/       # 4 JSON đặc tả đo trực tiếp từ ảnh gốc
│   ├── geometry.json             # Tỷ lệ % khung vỏ, 5 vùng, 50 phím, D-pad, bo góc
│   ├── palette-and-materials.json# Mã màu hex thực đo + chất liệu vân kim cương / nhám / viền trắng
│   ├── keycaps-matrix.json       # Ma trận 50 phím: tọa độ, hình dáng, màu nút, nhãn chính & phụ 5 lớp
│   └── lcd-layout-tokens.json    # Hệ thống LCD 192×63: thanh trạng thái 17 icon + 6 khuôn màn hình
├── 03-svg-glyphs/
│   └── key-symbols.svg           # Bộ ký hiệu vector đồng nhất nét cho phím & icon LCD
├── 04-verification/
│   ├── scripts/
│   │   ├── slice-zones.py        # Cắt 5 vùng + trích mẫu màu + sinh ảnh lưới thước đo
│   │   └── visual-diff.mjs       # Render Playwright đúng kích thước + side-by-side + overlay 50%
│   └── audit-report.md           # Báo cáo sai lệch từng vùng Z1..Z5 qua ≥ 2 vòng tinh chỉnh
└── src/                          # Trình dựng UI Data-Driven đọc 100% từ blueprint + nối WASM
```

### 3.1. Đặc điểm nhận diện thực tế đã phát hiện ngay từ ảnh gốc `faceplate-ortho-raw.png`
1. **Z1 — Header & Vỏ ngoài:** Vỏ ngoài có **viền nhựa trắng/bạc bo quanh thân máy**, bao bọc mặt faceplate đen có **vân kim cương/carbon dập nổi** phủ đều từ đỉnh tới đáy; góc trái `CASIO` (trắng đậm), góc phải `fx-580VN X` (trắng bạc mảnh), chính giữa phía trên khung LCD là chữ **`CLASSWIZ` màu hồng/đỏ dâu** (`#c95c78` — sẽ đo chính xác ở B2). **Không có ô pin mặt trời.**
2. **Z2 — Khung LCD & Màn hình `192×63`:** Khung đen bóng vát nghiêng vào trong, nền LCD STN xám-xanh nhạt; **Menu chính (`MENU`) hiển thị lưới 4 cột × 2 hàng (8 icon/trang) có mũi tên cuộn xuống `▼` cho trang 2 (`9, A, B, C`)** + thanh tên chế độ ở đáy (xác nhận 100% qua `05_Mode_01.png` gốc).
3. **Z3 — Cụm điều khiển trên + D-Pad (12 phím):**
   - 4 nút tròn kim loại phay xước: `SHIFT`, `ALPHA` (trái), `MENU/SETUP`, `ON` (phải).
   - Cụm **D-Pad elip 4 cánh ánh kim** chính giữa với tâm đen hình bầu dục.
   - Hàng dưới D-Pad gồm 4 phím chữ nhật nhỏ: `OPTN`, `CALC` (trái) và `∫■`, `x` (phải).
4. **Z4 — Lưới phím khoa học (6 cột × 3 hàng = 18 phím):**
   - Lưu ý: Trên `fx-580VN X` thật, vùng phím khoa học có **3 hàng × 6 cột** (`KEY_FRAC..KEY_LN`, `KEY_NEG..KEY_TAN`, `KEY_STO..KEY_MPLUS`), cộng thêm hàng `OPTN / CALC / ∫■ / x` thuộc Z3 thành tổng 4 hàng chức năng đen.
   - Phải đối chiếu từng ký tự trên `z4-scientific-pad.png` (ví dụ: dấu tuần hoàn `(■)` đỏ nằm trên phím `√■`; cụm `∠ ← i` trên `ENG`; nhãn xanh dương `DEC / HEX / BIN / OCT` và `A–F` Base-N).
5. **Z5 — Lưới phím số & phép toán (5 cột × 4 hàng = 20 phím):**
   - Phím số màu trắng/xám sáng chữ đen đậm (`7–9, 4–6, 1–3, 0, ., ×10ˣ, Ans, =` và `× ÷ + −`), riêng cặp `DEL` & `AC` màu **xanh dương ClassWiz** nổi bật.

---

## 4. Kiến trúc Mở rộng Đa Giao diện & Đa Thiết bị (Sau khi khóa Bản Nguyên bản)

Sau khi bản nguyên bản (`src/`) đạt sai lệch ≤ 2 px so với `faceplate-ortho-raw.png` qua `visual-diff.mjs`:
- **Lớp lõi mặt máy (Bất biến):** Toàn bộ tọa độ 50 phím và tỷ lệ LCD luôn đọc từ `02-extracted-blueprint/*.json`, đảm bảo quen tay 100% với máy thật trên mọi thiết bị.
- **Lớp vỏ thiết bị (Responsive Shell Wrapper):**
  - `Desktop Studio`: Thân máy nguyên bản bên trái + Bảng tiện ích ẩn/hiện bên phải (Presenter LCD phóng lớn, Lịch sử phép tính, Keylog, Copy LaTeX/Text, Phím tắt PC).
  - `Tablet Split`: Bố cục 2 cột gọn cho màn hình ngang.
  - `Mobile Handheld`: Toàn màn hình cầm 1 tay (tối ưu tỷ lệ chạm cảm ứng, drawer lịch sử kéo từ đáy).
  - `Compact / Overlay`: Chỉ thân máy nổi không thanh công cụ thừa.
- **Lớp giao diện tùy chọn (Theme Skins):** Mặc định là **`Original fx-580VN X`** (100% từ `palette-and-materials.json`), kèm các biến thể phụ trợ (`Obsidian Dark`, `High-Contrast Light`, `LCD Backlight Modes`) bằng cơ chế override token màu mà không chạm hình học.
- **Tích hợp Backend:** Giao tiếp 100% qua [`WasmCasioInstance`](file:///home/antigravity/casio-emulator/packages/web-sdk/src/index.mjs) / [`CasioWorkerClient`](file:///home/antigravity/casio-emulator/packages/web-sdk/src/worker.mjs) (Web & Tauri v2) hoặc [`casio_core.h`](file:///home/antigravity/casio-emulator/crates/casio-ffi/include/casio_core.h) (Native FFI). Không đặt bất kỳ logic toán nào trong UI.

---

## 5. Tiêu chí Nghiệm thu Thị giác (Visual Acceptance Gates)

| Gate | Tiêu chí bắt buộc | Công cụ kiểm chứng |
| :--- | :--- | :--- |
| **V1 — Zero Clipping & Collision** | `0` nhãn bị cắt chữ (`scrollWidth <= clientWidth`), `0` phím chồng lấn | Script DOM audit trên Chromium thật |
| **V2 — Zone Overlay Alignment** | Sai lệch vị trí vùng & tâm phím `≤ 2 px` trên `overlay-diff-50pct.png` | `04-verification/scripts/visual-diff.mjs` (Playwright) |
| **V3 — 50-Key & 5-Layer Parity** | 100% 50 phím + toàn bộ nhãn phụ khớp `z3/z4/z5` + `fx-580VNX_VI.pdf` + `keymap.json` | Bảng kiểm chéo từng phím ở B4, B5, B6 |
| **V4 — LCD 1:1 Fidelity** | 6 khuôn màn hình LCD + 12 icon MENU 4×2 + 17 chỉ báo khớp 51 PNG gốc Casio | So trực tiếp với `00-official-sources/lcd-screens/` |
| **V5 — Backend Parity** | `npm run test:all` vẫn exit `0` (G1→G7 không hồi quy) | `npm run test:all` |
