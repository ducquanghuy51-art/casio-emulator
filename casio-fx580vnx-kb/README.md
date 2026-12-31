# Casio fx-580VN X — Single Source of Truth (SSOT) Knowledge Base

Kho tri thức kỹ thuật chuẩn hóa, máy đọc được và có thể kiểm định tự động cho máy tính khoa học **Casio fx-580VN X (ClassWiz)** — phiên bản dành riêng cho thị trường Việt Nam.

## Phạm vi & Khóa danh tính thiết bị

- **Model khóa cứng:** `Casio fx-580VN X` (ClassWiz EX series, thị trường Việt Nam)
- **Màn hình:** LCD ma trận điểm `192 × 63` điểm ảnh, hỗ trợ song ngữ **Tiếng Việt** và **English**
- **Tổng số tính năng:** `521` tính năng (Non-Programmable, Non-Graphing)
- **12 chế độ trên phím `MENU`:** `1: Calculate`, `2: Complex`, `3: Base-N`, `4: Matrix`, `5: Vector`, `6: Statistics`, `7: Distribution`, `8: Table`, `9: Equation/Func`, `A: Inequality`, `B: Verify`, `C: Ratio`
- **Không bao gồm (khóa chống nhầm model):**
  - Không có `Spreadsheet` hay xuất `QR Code` (đặc trưng của fx-991EX)
  - Không dùng bố cục phím cũ của fx-570VN PLUS
  - Không dùng giao diện trượt, phím điều khiển hay kiến trúc của fx-880BTG

## Cấu trúc thư mục

| Thư mục / Tệp | Vai trò |
| ------------- | ------- |
| `00-raw-sources/` | Nguồn gốc bất biến (PDF hướng dẫn chính hãng VI/EN và ảnh chụp đối chứng theo `test_id`) |
| `01-schemas/` | JSON Schema (Draft 2020-12) kiểm định cấu trúc dữ liệu lõi và kịch bản kiểm thử vàng |
| `02-core-data/` | Single Source of Truth (JSON máy đọc được): bàn phím, 12 chế độ, `SETUP`, `OPTN`, 47 hằng số & 40 đổi đơn vị, mã lỗi, chỉ báo trạng thái |
| `03-specs/` | Đặc tả hành vi toàn cục (4 tệp) và đặc tả chi tiết 12 chế độ (12 tệp) theo khuôn mẫu 7 mục bắt buộc |
| `04-rules/` | Quy chuẩn ký hiệu phím, bảng đối chiếu nhãn màn hình VI ↔ EN, và bảng phân biệt dòng máy |
| `05-golden-tests/` | 5 tệp kịch bản kiểm thử vàng (JSON) kèm tiền điều kiện, chuỗi phím và kết quả kỳ vọng |
| `scripts/` | 3 công cụ Node.js ESM (`.mjs`) thuần không phụ thuộc ngoài: kiểm định schema, kiểm định token phím/chế độ/từ cấm, và xuất gói ngữ cảnh AI |

## Chính sách kiểm chứng (Zero-Hallucination Policy)

Mọi thực thể dữ liệu và đặc tả đều gắn một trong hai trạng thái xác thực:
- `VERIFIED_OFFICIAL`: Khớp 100% với tài liệu hướng dẫn chính thức Casio fx-580VN X (VI/EN).
- `NEEDS_HARDWARE_CHECK`: Cần xác nhận trực tiếp trên máy thật hoặc ClassWiz Emulator (đi kèm trường `todo_check` / `notes` nêu rõ điểm cần kiểm tra).

## Cách chạy các script kiểm định (Node.js >= 18)

```bash
# 1. Kiểm định toàn bộ JSON trong 02-core-data/ và 05-golden-tests/ theo 01-schemas/
node scripts/validate-schemas.mjs

# 2. Quét 03-specs/ và 05-golden-tests/ kiểm tra key_id, mode_id, ánh xạ MENU và từ khóa cấm dòng máy khác
node scripts/verify-key-tokens.mjs

# 3. Xuất gói ngữ cảnh gọn sạch (Markdown & JSON) cho hệ thống AI khác
node scripts/export-context.mjs
```

## Quy ước đóng góp & cập nhật xác thực

1. **Không sửa trực tiếp trong `00-raw-sources/`** trừ khi bổ sung tệp PDF chính hãng hoặc ảnh chụp kiểm chứng mới.
2. Khi xác thực một mục `NEEDS_HARDWARE_CHECK` trên máy thật/Emulator:
   - Lưu ảnh chụp vào `00-raw-sources/screenshots/<test_id hoặc entity_id>.png`.
   - Đổi `verification.status` sang `VERIFIED_OFFICIAL`, cập nhật `emulator_verified: true` và ghi rõ `manual_ref` (nếu có).
   - Chạy lại cả `validate-schemas.mjs` và `verify-key-tokens.mjs`, rồi ghi nhận thay đổi trong `CHANGELOG.md`.
