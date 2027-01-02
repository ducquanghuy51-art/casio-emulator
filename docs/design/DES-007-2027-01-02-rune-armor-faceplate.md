# DES-007: Faceplate #3 `rune-armor` cho Casio fx-580VN X (Giáp vàng · Viền sáng cyan)

- **Mã tài liệu:** `DES-007`
- **Ngày tạo:** `2027-01-02`
- **Thiết kế nền tảng:** [DES-004](./DES-004-2027-01-01-modular-multi-model-composable-platform.md)
- **Kế hoạch thực thi:** [PLAN-008](../plans/PLAN-008-2027-01-02-rune-armor-faceplate.md)
- **Ảnh mẫu do người dùng duyệt:** [`assets/DES-007-rune-armor-reference.webp`](./assets/DES-007-rune-armor-reference.webp) (`936×2000`)

## 1. Mục tiêu

Thêm một faceplate phong cách fantasy **ngang hàng** với `hybrid-signature` và `emulator-clean`: chọn được trong danh sách Faceplate, đổi nóng không mất phép tính, ghép được với mọi LCD / Backend / Shell hiện có.

## 2. Hai nguồn sự thật, không lẫn nhau

| Nội dung | Nguồn |
| --- | --- |
| Hình khối, màu, ánh sáng, vị trí phím | Ảnh mẫu → `geometry.mjs` (toạ độ đúng bằng pixel ảnh) |
| Danh sách 50 phím, nhãn in, lớp mực SHIFT / ALPHA / BASE-N / phức | `keycaps-matrix.json` (SSOT), đọc lúc chạy |

Đây là skin trang trí nên hình học **không** trích từ ảnh chính hãng như Z1–Z5 của `DES-002`. Ảnh mẫu do AI tạo và sai vài nhãn so với máy thật; những chỗ đó **theo SSOT**:

- Thiếu chữ `z` (ALPHA) trên phím `S⇔D` → in đủ.
- `÷R`, `Π`, `(■)` in màu SHIFT → trả về màu ALPHA.
- Dấu sao 4 cánh ở góc phải dưới là watermark của công cụ tạo ảnh → bỏ.

## 3. Kiến trúc

```text
models/casio-fx580vnx/faceplates/rune-armor/
├── plugin.manifest.json
├── index.mjs        # hợp đồng FaceplatePlugin, gắn sự kiện phím, bộ lọc hologram
├── geometry.mjs     # toạ độ phím / LCD / viewBox
├── chassis.mjs      # thân navy, giáp vàng, viền cyan, khung LCD, HUD
├── keycaps.mjs      # 42 phím chữ nhật, 4 huy hiệu tròn, D-Pad + sapphire
├── lettering.mjs    # thương hiệu, nhãn in, ký hiệu mặt phím
├── glyph-data.mjs   # outline chữ đã nướng sẵn (font OFL)
└── svg-kit.mjs
```

- **100% vector**: không ảnh raster, không `<text>`, không font lúc chạy → giống nhau trên mọi hệ điều hành.
- **Kính hologram**: bộ lọc SVG đặt trên `<lcd-slot>` biến độ tương phản của LCD thành độ phủ: nền thành trong suốt, mực thành ánh sáng cyan. LCD không biết gì về skin, canvas của LCD không bị sửa nên Gate L1–L5 (0 px diff) không bị ảnh hưởng. LCD nền tối nhận biết qua `data-lcd-theme^="dark"`.
- **Không đổi mặc định**: mọi publish target vẫn khởi động với `hybrid-signature`. Bản `single-mobile` không chứa byte nào của skin này.

## 4. Kiểm thử

- Unit test thuần Node: đủ 50 phím SSOT, đủ nhãn + đúng lớp mực, không nhãn nào chạm phím hoặc chạm nhau, không có raster/font.
- Gate P1–P4 hiện có, mở rộng thêm skin mới (P4 cấm `rune-armor` trong `single-mobile`).
- Đối chiếu trực quan cạnh ảnh mẫu, ghi trong `REV-016`.
