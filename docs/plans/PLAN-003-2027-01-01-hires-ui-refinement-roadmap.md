# PLAN-003: Lộ Trình Tinh Chỉnh Phím, Mực In & Ký Hiệu Sắc Nét (`R1 → R5` — Hybrid Signature)

- **Mã kế hoạch:** `PLAN-003` (v1.1 — khóa giữ nguyên nền carbon, 4 nút D-Pad & 4 nút tròn `SHIFT/ALPHA/MENU/ON`)
- **Ngày tạo:** `2027-01-01`
- **Thiết kế tham chiếu:** [DES-003-2027-01-01-hires-emulator-ui-fidelity-upgrade.md](file:///home/antigravity/ducquanghuy51-art/casio-emulator/docs/design/DES-003-2027-01-01-hires-emulator-ui-fidelity-upgrade.md)
- **Trạng thái:** `AWAITING_USER_OK`
- **Nguyên tắc cố định:**
  - **KHÔNG ĐỔI:** Nền mặt máy vân carbon, vỏ ngoài trắng + `fx-580VN X`, 4 cánh D-Pad kim loại, và 4 nút tròn kim loại `SHIFT`, `ALPHA`, `MENU`, `ON`.
  - **DUYỆT TỪNG BƯỚC:** Sau mỗi bước `R1..R4`, xuất artifact HTML phóng to (So sánh **Trước / Sau / Ảnh Emulator Hi-Res** + thanh trượt chồng ảnh) và **DỪNG LẠI** chờ người dùng gõ **`OK`** mới sang bước tiếp theo.

---

## Tổng Quan 5 Bước Tinh Chỉnh (`R1 → R5`)

| Bước | Phạm vi nâng cấp | Phần giữ nguyên 100% | Tệp cập nhật & Artifact duyệt mắt |
| --- | --- | --- | --- |
| **R1** | **Z1 Header & Z2 LCD:** Nâng cấp màu 5 lớp mực + `CLASSWIZ` `#F9758A`, tinh chỉnh nét `CASIO`, làm sạch kính STN `#D7E3D7` và vẽ chuẩn 1:1 icon LCD **`IND_MATH` (`√□` + bút chì chéo)** & **`[D]`** | Nền carbon `#2B2B2D`, vỏ trắng, `fx-580VN X`, khung viền LCD 3D | `palette-and-materials.json`, `03-svg-glyphs/key-symbols.svg`, `src/lcd-renderer.js`, `src/faceplate-renderer.js` → Artifact: `r1_z1_z2_sharpness_audit.html` |
| **R2** | **Z3 Nhãn & 4 Phím `OPTN/CALC/∫/x`:** Tăng độ sáng/rõ nhãn `SHIFT`, `ALPHA`, `MENU SETUP`, `ON`; đổi 4 phím `OPTN/CALC/∫/x` sang đen tuyền `#101010` + chữ trắng đậm rõ hơn; **thêm 2 ô cận trên–dưới cho `Σ` & `∏`** + sắc nét hóa `d/dx ■` | **Giữ nguyên 100% 4 nút tròn kim loại & 4 cánh D-Pad kim loại** | `03-svg-glyphs/key-symbols.svg` (`glyph-sum`, `glyph-prod`, `glyph-deriv`, `glyph-integral`, `glyph-var-x`), `src/faceplate-renderer.js` → Artifact: `r2_z3_top4_glyphs_audit.html` |
| **R3** | **Z4 18 Phím Khoa Học:** Đổi nắp sang đen tuyền `#101010` viền nổi nhẹ trên nền carbon; tăng ~20% cỡ & độ sáng 5 lớp mực (`#F4DF6A`, `#EB838C`, `#589CE3`, `#9A86E9`); đổi ngoặc Base-N/Complex sang **ngoặc vòm hở chân `⌜A⌝..⌜F⌝` & `⌜∠⌝`**; sắc nét hóa `° ’ ”`, `S⇔D`, `x²`, `x⁻¹`, `log_■□` | Nền carbon, tọa độ 18 phím chuẩn SSOT | `03-svg-glyphs/key-symbols.svg`, `src/faceplate-renderer.js` → Artifact: `r3_z4_scientific_sharpness_audit.html` |
| **R4** | **Z5 20 Phím Số & Phép Toán:** Tạo **10 SVG chữ số Casio vuông bo góc `0–9`** + chấm tròn đậm `•`; nâng `DEL`/`AC` sang xanh coban tươi **`#4275FF`**; nền 18 phím số trắng sạch `#F0EBEF` chữ `#1E1F22`; tăng cỡ & độ rực nhãn SHIFT/ALPHA phía trên | Nền carbon, vỏ cằm dưới, tọa độ 20 phím chuẩn SSOT | `keycaps-matrix.json`, `03-svg-glyphs/key-symbols.svg` (`glyph-num-0..9`, `glyph-dot`, `glyph-exp10`), `src/faceplate-renderer.js` → Artifact: `r4_z5_numeric_sharpness_audit.html` |
| **R5** | **Kiểm định tổng thể, Cập nhật Studio live WASM, Viết `REV-005`, Commit & Push:** Chạy `npm run test:ui:visual` (V1–V5, xác nhận `Global MAE ≤ 25.0` vs máy thật không thoái lui), `npm run test:all` (G1–G7), cập nhật `studio.html` + artifact tương tác WASM trực tiếp, viết `REV-005`, commit & push lên `origin/main` | Toàn bộ backend Rust/WASM (G1–G7) | `04-verification/scripts/visual-diff.mjs`, `src/studio.html`, `docs/reviews/REV-005-2027-01-01-hires-hybrid-ui-audit.md` → Artifact: `r5_final_hybrid_studio_live.html` |

---

## Điều Kiện Chốt (Exit Criteria)
- Giữ trọn vẹn thẩm mỹ công nghiệp mà người dùng đã chọn (**nền carbon + 4 nút tròn kim loại + 4 cánh D-Pad kim loại**).
- Toàn bộ phím, 5 lớp mực, ngoặc `⌜A⌝..⌜F⌝`/`⌜∠⌝`, `Σ`/`∏` có ô cận, 10 chữ số Casio vuông `0–9`, `DEL`/`AC` `#4275FF`, và icon LCD `√□` bút chì đạt độ sắc nét ngang ngửa `faceplate-emulator-hires.png`.
- Đủ **12/12 Gate** (`G1–G7` + `V1–V5`) PASS 100%, viết `REV-005`, commit & push sạch lên GitHub `origin/main`.
