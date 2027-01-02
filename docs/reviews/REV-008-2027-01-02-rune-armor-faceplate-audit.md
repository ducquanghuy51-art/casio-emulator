# REV-008: Nghiệm Thu Faceplate `rune-armor`

- **Mã tài liệu:** `REV-008`
- **Ngày nghiệm thu:** `2027-01-02`
- **Tham chiếu:** [DES-006](../design/DES-006-2027-01-02-rune-armor-faceplate.md), [PLAN-006](../plans/PLAN-006-2027-01-02-rune-armor-faceplate.md)
- **Kết luận:** **GO** — skin dùng được ngang hàng hai faceplate cũ, không cổng nào đã chạy bị thoái lui.

![Ảnh mẫu (trái) và bản vector chạy thật (phải)](./assets/REV-008-reference-vs-rune-armor.webp)

## 1. Bằng chứng kiểm thử

| Kiểm tra | Kết quả |
| --- | --- |
| G1 `test:ssot`, `test:conformance:validate` | PASS |
| V1–V5 `test:ui:integrity`, V6 `test:ui:collision` | PASS |
| L1–L5 `test:ui:lcd` | PASS, 194 màn hình, 0 px diff |
| Unit test platform (`packages/composer/test`) | 12/12, gồm 5 test mới cho `rune-armor` |
| P1 manifest / P2 ranh giới import | PASS, 4 faceplate, 0 vi phạm |
| P3 workbench | 13/13, `rune-armor` đủ 50/50 phím |
| P4 publish | PASS, `single-mobile` có 0 tham chiếu tới `rune-armor` |

Kiểm tra thêm trên bản build `fx580vnx-pro-studio` bằng chuột thật (Chromium headless, script tạm, không nằm trong repo):

- Bấm `6 ×` ở `hybrid-signature`, đổi sang `rune-armor` bằng ô chọn, bấm `7 =` → `42`.
- 50/50 phím nhận đúng cú bấm tại tâm; `sin(30)+1÷4` → `3/4`; phím Enter hoạt động khi focus.
- Đủ 4 shell, `8×9` → `72`, 0 lỗi trang.
- Cả 4 LCD đều được nhuộm cyan đúng với 5 loại màn hình, kể cả khi LCD sáng thay vào chỗ LCD OLED.

**Không chạy lại:** G2–G7 (Rust / FFI / fuzz / coverage) vì không đụng tới backend; `visual-diff.mjs` (V4) vì nó chỉ chụp faceplate gốc, không đổi.

## 2. Sai lệch so với ảnh mẫu

- **Theo SSOT thay vì theo ảnh:** thêm `z` trên `S⇔D`; `÷R`, `Π`, `(■)` dùng mực ALPHA; ngoặc cạnh `∠` màu tím; mỗi nhãn một màu mực (ảnh vẽ `Σ■` hai màu). `log▪▯` và hỗn số được vẽ lại cho rõ vì ảnh bị méo.
- **Bỏ** dấu sao watermark ở góc phải dưới.
- **Màn hình** hiển thị nội dung thật của plugin LCD, nên biểu tượng và cách viết `×10^3` không giống ảnh tĩnh.
- Cạnh vector sắc hơn nét vẽ tay; mặt kim loại và sapphire ít vân hơn.

## 3. Tồn đọng

| Mục | Ghi chú |
| --- | --- |
| LCD `stn-pixel-exact` không vẽ `√` ở frame thật (`√2` hiện thành `2`) | **Lỗi có sẵn**, xảy ra trên mọi faceplate; cần xử lý riêng |
| Chưa thử Safari / Firefox và điện thoại thật | Kính hologram dùng `filter` SVG trên `foreignObject` và `:has()`, là phần cần thử trước tiên |
| `LEGEND_ANCHORS` là toạ độ tuyệt đối | Nếu dời cột phím trong `geometry.mjs` thì phải cập nhật theo |
| `glyph-data.mjs` là tệp sinh | Tái tạo bằng `tools/rune-armor-glyphs/bake.py` |
