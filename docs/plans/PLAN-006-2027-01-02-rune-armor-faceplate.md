# PLAN-006: Xây Dựng Faceplate `rune-armor`

- **Mã kế hoạch:** `PLAN-006`
- **Ngày tạo:** `2027-01-02`
- **Thiết kế tham chiếu:** [DES-006](../design/DES-006-2027-01-02-rune-armor-faceplate.md)
- **Đánh giá:** [REV-008](../reviews/REV-008-2027-01-02-rune-armor-faceplate-audit.md)
- **Trạng thái:** `COMPLETED` (R0 → R5, xem REV-008)

| Bước | Nội dung | Tiêu chí nghiệm thu |
| --- | --- | --- |
| **R0** | Đo toạ độ trên ảnh mẫu, chốt `geometry.mjs` và chữ ký hàm giữa các module | Đủ 50 phím; skin khung sườn mount được |
| **R1** | Ba luồng song song: `chassis.mjs`, `keycaps.mjs`, `lettering.mjs` + `glyph-data.mjs` | So cạnh ảnh mẫu từng vùng; không raster, không `<text>` |
| **R2** | Đăng ký: `model.manifest.json`, `fx580vnx-pro-studio`, `casio-super-app`, workbench, danh sách cấm của Gate P4 | `P1`, `P2` PASS |
| **R3** | Unit test `p3-fx580vnx-rune-armor.test.mjs` | 0 chồng lấn nhãn/phím; nhãn và mực khớp SSOT |
| **R4** | Ráp, chỉnh kính hologram với cả 4 LCD, thử 4 Shell | `P3`, `P4` PASS; bấm thật `6×7=42` |
| **R5** | Chạy lại các cổng hiện có, viết `REV-008` | Không thoái lui G1, V*, L*, P* |
