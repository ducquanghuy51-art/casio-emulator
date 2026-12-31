# 00-raw-sources — Nguồn gốc bất biến (Chỉ đọc)

Thư mục này chứa tài liệu gốc chính hãng từ CASIO và bằng chứng ảnh chụp đối chứng trên máy thật / ClassWiz Emulator. Tuyệt đối không chỉnh sửa nội dung các tệp gốc đã lưu trữ tại đây.

## 1. Hướng dẫn tải và đặt tên sách hướng dẫn PDF chính hãng (`manuals/`)

Tải bản hướng dẫn sử dụng chính thức từ trang hỗ trợ CASIO và đặt đúng tên tệp:

| Tên tệp bắt buộc | Ngôn ngữ | Liên kết tải chính hãng |
| ---------------- | -------- | ----------------------- |
| `manuals/fx-580VNX_VI.pdf` | Tiếng Việt | https://www.casio.com/content/dam/casio/global/support/manuals/calculators/pdf/004-vi/f/fx-580VNX_VI.pdf |
| `manuals/fx-580VNX_EN.pdf` | English | https://support.casio.com/global/en/calc/manual/fx-580VNX_en/ (hoặc bản PDF tương ứng trên world.casio.com/manual/calc/) |

Trang hướng dẫn trực tuyến chính hãng (Tiếng Việt):
- https://support.casio.com/global/vi/fx/manual/fx-580VNX_VI/

## 2. Quy ước đặt tên ảnh chụp đối chứng (`screenshots/`)

Khi kiểm tra các ca `NEEDS_HARDWARE_CHECK` trên máy thật **Casio fx-580VN X** hoặc phần mềm **Casio ClassWiz Emulator (fx-580VN X)**:

1. **Cho kịch bản kiểm thử vàng (`05-golden-tests/`):**
   - Đặt tên chính xác theo `test_id`: `screenshots/<test_id>.png`
   - Nếu có nhiều màn hình trung gian: `screenshots/<test_id>_step01.png`, `screenshots/<test_id>_step02.png`.
2. **Cho xác thực bàn phím / menu (`02-core-data/`):**
   - `screenshots/KEYMAP_FRONT_FULL.png` — ảnh chụp trực diện toàn bộ mặt máy fx-580VN X.
   - `screenshots/SETUP_PAGE_01.png` .. `SETUP_PAGE_04.png`.
   - `screenshots/OPTN_<MODE_ID>_P01.png` — ảnh chụp trang menu `OPTN` trong từng chế độ.
3. **Yêu cầu chất lượng ảnh:** Rõ nét toàn bộ màn hình LCD `192 × 63` kể cả dải chỉ báo trạng thái phía trên cùng (`D`/`R`/`G`, `Math`, `FIX`, `SCI`, `i`, `∠`, `M`, `E`).
