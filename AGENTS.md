# AGENTS.md — Quy tắc Vận hành & Kỹ thuật cho Dự án `casio-emulator`

Tài liệu này quy định các **luật bắt buộc** cho mọi AI agent và kỹ sư tham gia phát triển dự án mô phỏng **Casio fx-580VN X (`casio-emulator`)**.

---

## 1. Cấu trúc Tài liệu & Quy ước Đặt tên (`docs/`)

Mọi tài liệu thiết kế, kế hoạch và đánh giá PHẢI đặt đúng thư mục chức năng:

| Loại tài liệu | Thư mục bắt buộc | Tiền tố | Mẫu tên tệp chuẩn |
| --- | --- | :---: | --- |
| **Thiết kế** (Design / RFC / Architecture) | `docs/design/` | `DES` | `DES-<STT>-<YYYY-MM-DD>-<noi-dung-slug>.md` |
| **Kế hoạch thực thi** (Implementation Plan) | `docs/plans/` | `PLAN` | `PLAN-<STT>-<YYYY-MM-DD>-<noi-dung-slug>.md` |
| **Đánh giá / Kiểm định** (Review / Audit Report) | `docs/reviews/` | `REV` | `REV-<STT>-<YYYY-MM-DD>-<noi-dung-slug>.md` |

### Quy tắc đặt tên tệp trong `docs/[design|plans|reviews]/`
- **Cấu trúc cố định 4 thành phần nối bằng dấu `-`:** `<TIỀN_TỐ>-<STT>-<YYYY-MM-DD>-<nội-dung>.md`
  1. `<TIỀN_TỐ>`: `DES` (thiết kế), `PLAN` (kế hoạch), `REV` (đánh giá).
  2. `<STT>`: Số thứ tự 3 chữ số tăng dần trong từng thư mục (`001`, `002`, `003`, ...).
  3. `<YYYY-MM-DD>`: Ngày tạo tệp theo chuẩn ISO 8601 (`2026-12-31`).
  4. `<nội-dung>`: Slug tiếng Anh hoặc tiếng Việt không dấu, chữ thường, ngăn cách bằng dấu `-` (ví dụ: `backend-engine-and-strict-testing`).
- **Ví dụ hợp lệ:**
  - `docs/design/DES-001-2026-12-31-backend-engine-and-strict-testing.md`
  - `docs/plans/PLAN-001-2026-12-31-backend-engine-implementation.md`
  - `docs/reviews/REV-001-2026-12-31-milestone-m1-kernel-audit.md`

---

## 2. Quy trình Bắt buộc (Mandatory Workflow Gates)

Mọi thay đổi kỹ thuật lớn đều phải tuân theo vòng đời khép kín **`Design → Plan → Implementation → Review`**:

```text
[1. Thiết kế: docs/design/DES-xxx]
        │  (BẮT BUỘC: Xong thiết kế phải có kế hoạch thực thi)
        ▼
[2. Kế hoạch: docs/plans/PLAN-xxx]
        │  (Thực thi code + kiểm thử nghiêm ngặt theo từng mốc)
        ▼
[3. Đánh giá: docs/reviews/REV-xxx]
           (BẮT BUỘC: Xong kế hoạch/mốc phải có báo cáo review lại)
```

1. **Thiết kế → Kế hoạch (Bắt buộc):** Mỗi khi hoàn thành một tài liệu thiết kế trong `docs/design/`, PHẢI tạo ngay kế hoạch thực thi tương ứng trong `docs/plans/` (tham chiếu ngược tới `DES-xxx` và liệt kê tiêu chí nghiệm thu / kiểm thử cụ thể).
2. **Kế hoạch → Đánh giá (Bắt buộc):** Mỗi khi hoàn thành một kế hoạch (hoặc một mốc lớn trong kế hoạch) trong `docs/plans/`, PHẢI tạo báo cáo đánh giá tương ứng trong `docs/reviews/` (tham chiếu tới `PLAN-xxx`, đính kèm bằng chứng chạy test thực tế, độ bao phủ, sai lệch phát hiện được và danh sách mục còn tồn đọng/cần sửa).
3. Không được đánh dấu một kế hoạch là "Hoàn thành" khi chưa có tệp `REV-xxx` tương ứng trong `docs/reviews/`.

---

## 3. Chiến lược Phát triển: Backend-First Đa Nền tảng & Hiệu năng Cao

- **Một Lõi Duy nhất — Chạy Đa Nền tảng (Write Once, Run Everywhere):**
  - Toàn bộ lõi tính toán (`casio-core`) phải viết bằng **Rust** (thuần headless, không phụ thuộc OS/GUI) để đạt hiệu năng mã máy, không bị trễ Garbage Collector, và biên dịch ra:
    - **WebAssembly (`wasm32`)** → tích hợp trực tiếp vào **Web** (trình duyệt / Web Worker / embeddable JS-TS SDK) và chạy chung với bộ test Node.js.
    - **Thư viện Native (`C ABI` / FFI)** → chạy ứng dụng độc lập hiệu năng cao trên **Android, iOS, PC (Windows/Linux) và macOS**.
- **Hiệu năng là Tiêu chí Cứng (Hard Performance Budget):**
  - Số học lõi sử dụng kiểu thập phân cố định trên stack (`Dec24`, zero-allocation trên hot path, không dùng `float64` cho kết quả/làm tròn), bảo đảm tốc độ tính toán cấp micro-giây/mili-giây và kích thước WASM gọn nhẹ.
- **Hạn chế tạm thời Frontend:**
  - KHÔNG xây dựng giao diện sản phẩm hoàn chỉnh (Web UI hoàn thiện, Flutter/Native UI phức tạp, styling, animation) trong giai đoạn backend chưa pass 100% các cổng kiểm thử (`G1 → G7`).
  - Cùng lắm chỉ được tạo công cụ kiểm thử tối giản (`casio-cli` REPL trên terminal hoặc 1 tệp HTML debug cực gọn gọi WASM) đủ để bấm thử nhanh vài thao tác kiểm chứng backend.

---

## 4. Khóa Danh tính Phần cứng & Single Source of Truth (SSOT)

- **Nguồn sự thật duy nhất (SSOT):** Toàn bộ thông số phần cứng, phím bấm (`keymap.json`), 12 chế độ (`modes-index.json`), `SETUP`, `OPTN`, 47 hằng số CODATA 2014, 40 phép chuyển đổi NIST SP 811, 10 mã lỗi và 17 chỉ báo LCD phải lấy từ `casio-fx580vnx-kb/02-core-data/` và đặc tả trong `casio-fx580vnx-kb/03-specs/`. **Không** hardcode lặp lại các bảng này trong code hoặc tạo bản sao đặc tả ngoài `casio-fx580vnx-kb/`.
- **Nguồn chuẩn thị giác UI (Visual SSOT):** Từ giai đoạn `DES-002` / `PLAN-002` trở đi, toàn bộ hình học khung vỏ, 50 phím vật lý, 5 lớp mực in, bảng màu vật liệu và màn hình LCD `192×63` phải trích xuất từ `casio-fx580vnx-ui-spec/00-official-sources/` (khóa Hướng A trong `SOURCE-MANIFEST.json`) vào `casio-fx580vnx-ui-spec/02-extracted-blueprint/` và `03-svg-glyphs/`; mọi vùng `Z1–Z5` phải được duyệt từng bước qua ảnh đối chiếu chồng mờ 50% trước khi chuyển bước kế tiếp.
- **Khóa model `Casio fx-580VN X`:** Tuyệt đối không đưa tính năng hoặc phím của dòng máy khác vào code/tài liệu:
  - Không có `Spreadsheet`, `QR Code` (fx-991EX) và không có ô pin mặt trời.
  - Không dùng bố cục phím `MODE` cũ (fx-570VN PLUS).
  - Không dùng `HOME`, `CATALOG`, `FORMAT`, `EXE` hay giao diện trượt (fx-880BTG).
- **Kỷ luật Zero-Hallucination:** Không tự ý đổi trạng thái `NEEDS_HARDWARE_CHECK` sang `VERIFIED_OFFICIAL` nếu chưa có kết quả đối chiếu từ máy thật / ClassWiz Emulator hoặc tài liệu chính hãng.

---

## 5. Cổng Kiểm định Bắt buộc Trước Khi Commit / Hoàn tất Mốc

Mọi commit hoặc báo cáo `REV-xxx` phải đảm bảo các lệnh sau chạy sạch (exit code `0`):

```bash
# 1. Kiểm định kho tri thức SSOT (Gate G1)
node casio-fx580vnx-kb/scripts/validate-schemas.mjs
node casio-fx580vnx-kb/scripts/verify-key-tokens.mjs

# 2. Kiểm định toàn vẹn bộ test tuân thủ (Gate G1)
node tests/conformance/runner.mjs --validate

# 3. Khi Rust backend đã khởi tạo (Gates G2–G7):
# cargo test --workspace
# cargo bench --workspace -- --test
# node tests/conformance/runner.mjs --adapter ./packages/web-sdk/conformance-adapter.mjs
# node scripts/run-golden-tests.mjs --adapter ./packages/web-sdk/golden-adapter.mjs
```
