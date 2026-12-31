# CHANGELOG — Casio fx-580VN X SSOT Knowledge Base

Mọi thay đổi đáng kể đối với kho tri thức `casio-fx580vnx-kb` được ghi nhận tại đây theo chuẩn Semantic Versioning.

## [1.0.1] - 2026-12-31

### Changed
- Hợp nhất hoàn toàn đặc tả phần cứng về SSOT duy nhất `casio-fx580vnx-kb/`:
  - Bổ sung bảng giá trị lượng giác góc đặc biệt (`MathI/MathO`), quy tắc cơ số âm/mũ hữu tỷ và `Pol`/`Rec` vào `03-specs/modes/01-calculate.md`.
  - Bổ sung thuật toán tứ phân vị Moore & McCabe và công thức 7 mô hình hồi quy vào `03-specs/modes/06-statistics.md`.
  - Bổ sung bảng đầy đủ miền đầu vào chính thức của toàn bộ hàm và thứ tự ưu tiên/khôi phục lỗi vào `03-specs/00-global-behavior/precision-and-rounding.md`.
- Gỡ bỏ các tệp trùng lặp `docs/functions/01–12` và `tests/conformance/data/`; chuyển tài liệu kiến trúc sang `docs/emulator-architecture.md` và trỏ `tests/conformance/runner.mjs` + 12 suite `specRefs` đọc trực tiếp từ `casio-fx580vnx-kb/`.

## [1.0.0] - 2026-12-31

### Added
- **Pha 1 — Khung dự án, Quy chuẩn & Schema:**
  - Khởi tạo `README.md`, `CHANGELOG.md`, `00-raw-sources/` (`README.md`, `manuals/.gitkeep`, `screenshots/.gitkeep`).
  - Khởi tạo 4 JSON Schema (Draft 2020-12) trong `01-schemas/`: `keymap.schema.json`, `mode-menu.schema.json`, `optn-setup.schema.json`, `test-case.schema.json`.
  - Khởi tạo bộ luật chống nhầm lẫn trong `04-rules/`: `keystroke-notation.md`, `ui-terminology-vi-en.md`, `model-disambiguation.md`.
- **Pha 2 — Dữ liệu lõi SSOT (`02-core-data/`):**
  - `modes-index.json`: Khóa cứng 12 chế độ `MENU` (`1–9`, `A–C`).
  - `keymap.json`: Đủ 50 phím vật lý (gồm 4 phím điều hướng D-pad) với tọa độ hàng/cột và 5 lớp chức năng.
  - `setup-menu.json`, `optn-menus.json`, `constants-and-units.json` (47 hằng số CODATA 2014 + 40 chuyển đổi NIST SP 811), `error-codes.json` (10 mã lỗi), `status-indicators.json` (17 chỉ báo).
- **Pha 3 & Pha 4 — Đặc tả chi tiết (`03-specs/`):**
  - 4 tệp hành vi toàn cục trong `03-specs/00-global-behavior/`.
  - 12 tệp đặc tả chế độ (`01-calculate.md` đến `12-ratio.md`) đủ 7 mục bắt buộc.
- **Pha 5 — Bộ kịch bản kiểm thử vàng (`05-golden-tests/`):**
  - 5 tệp JSON với các ca kiểm thử chuẩn, ca chuyển đổi hiển thị và ca biên/mã lỗi.
- **Pha 6 — Script kiểm định tự động (`scripts/`):**
  - `validate-schemas.mjs`, `verify-key-tokens.mjs`, `export-context.mjs`.
