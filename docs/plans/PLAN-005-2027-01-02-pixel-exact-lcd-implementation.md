# PLAN-005: Kế Hoạch Triển Khai Lõi Màn Hình LCD Pixel-Exact `194×73` cho Casio fx-580VN X

- **Mã kế hoạch:** `PLAN-005`
- **Ngày lập:** `2027-01-02`
- **Thiết kế tham chiếu:** [`DES-005`](../design/DES-005-2027-01-02-pixel-exact-fx580vnx-lcd-engine.md)
- **Kho ảnh chuẩn đối chiếu:** [`docs/lcd-reference-inventory.md`](../lcd-reference-inventory.md) & [`MANIFEST.json`](../../casio-fx580vnx-ui-spec/00-official-sources/lcd-references/MANIFEST.json) (210 ảnh Tier A + 51 ảnh Tier B)
- **Báo cáo đánh giá đầu ra bắt buộc (theo `AGENTS.md`):** `docs/reviews/REV-007-2027-01-XX-pixel-exact-lcd-audit.md`

---

## 1. Chiến Lược Thực Thi Theo Mốc (Milestone-Driven & Test-First)

Mỗi mốc dưới đây đều khóa chặt bằng **test pixel-diff tự động** đối chiếu trực tiếp với kho ảnh gốc `582×219` trong `casio-fx580vnx-ui-spec/00-official-sources/lcd-references/`. Không chuyển sang mốc kế tiếp khi mốc hiện tại chưa pass 100% cổng nghiệm thu tương ứng.

```text
M-LCD-1 (Trích xuất Asset & Framebuffer 194×73 + Light/Dark)  ──▶ Gate L1 + L2
    ▼
M-LCD-2 (ListMenu / SETUP / RESET / Dialogs / Errors)          ──▶ Gate L3
    ▼
M-LCD-3 (2D Natural-V.P.A.M. Box Engine + Cursors + Overflow)  ──▶ Gate L4
    ▼
M-LCD-4 (Grid Editors: Matrix / Stat 1-Var / Table / Eqn/Ineq) ──▶ Gate L5
    ▼
M-LCD-5 (Tích hợp Plugin LCD, Backend DisplayFrame v1.1, UI)   ──▶ Gate P1..P4 + Workbench
    ▼
M-LCD-6 (Kiểm định toàn hệ thống + Báo cáo REV-007)            ──▶ 100% PASS
```

---

## 2. Chi Tiết Từng Mốc Triển Khai

### Mốc `M-LCD-1`: Trích Xuất Tài Nguyên Bitmap Lossless & Lõi Framebuffer `194×73` (Light/Dark)

- **Đầu vào:** 210 ảnh Tier A + `MANIFEST.json`.
- **Hạng mục công việc:**
  1. Cập nhật [`casio-fx580vnx-ui-spec/02-extracted-blueprint/lcd-layout-tokens.json`](../../casio-fx580vnx-ui-spec/02-extracted-blueprint/lcd-layout-tokens.json) bổ sung đầy đủ kích thước logic `194×73` (`9` hàng top-bar + `192×63` dot-matrix + lề `1 px`) và 17 `image_bbox_px` chính xác.
  2. Viết script trích xuất tự động [`casio-fx580vnx-ui-spec/04-verification/scripts/extract-lcd-assets.py`](../../casio-fx580vnx-ui-spec/04-verification/scripts/extract-lcd-assets.py) sinh ra thư mục `02-extracted-blueprint/lcd-assets/`:
     - `annunciators-3x-alpha.json` (17 điện cực chính xác 100%).
     - `menu-tiles-1bit.json` (12 ô `48×24` thường & đảo màu trích từ `menu/01..12`).
     - `font-primary-11x12.json`, `font-compact-5row.json`, `font-micro-6row.json`, `font-script-mini.json` (tự động trích & kiểm chứng từng ký tự không trùng/không cắt mất nét).
  3. Hiện thực lõi headless trong `casio-fx580vnx-ui-spec/src/lcd-pixel-engine/`:
     - `framebuffer.mjs` (`DotMatrix192x63` + `composite582x219Rgba`)
     - `themes.mjs` (`light-pure-bw`, `stn-classic`, `stn-paper`, `dark-pure-bw`, `dark-oled-cyan`, `dark-oled-amber`, `dark-oled-emerald`)
     - `atlas-loader.mjs`
     - `screen-menu.mjs` (`MainMenu` 12 mode 2 trang)
  4. Khởi tạo bộ test headless `04-verification/scripts/verify-lcd-pixel-diff.mjs` (xuất PNG thuần JS/Node không phụ thuộc browser, tính `diffPixels` và sinh ảnh diff đỏ nếu lệch).
- **Tiêu chí nghiệm thu (Gates L1 & L2):**
  - `17/17` điện cực top-bar đạt **`0` pixel lệch**.
  - `12/12` ảnh `menu/01..12` đạt **`0` pixel lệch** (`light-pure-bw`).
  - Bất biến `dark-pure-bw === invert(light-pure-bw)` đạt **`0` pixel lệch**.

---

### Mốc `M-LCD-2`: Khuôn `ListMenu` (`SETUP`, `OPTN`, Mode Entry) & `DialogScreen` (`RESET`, `Error`, `Contrast`, `RECALL`)

- **Hạng mục công việc:**
  1. Hiện thực `screen-list.mjs`:
     - Danh sách 4 dòng (`pitch 16 px`: `y = 0, 16, 32, 48`) và danh sách nén 6 dòng (`OPTN` Matrix).
     - Thanh cuộn bên phải (`x = 188..191`) chính xác cho 2 trang (`0..30`, `31..62`), 3 trang (`0..20`, `21..41`, `42..62`), 4 trang (`0..14`, `15..30`, `31..46`, `47..62`).
     - Mũi tên quay lại `IND_SCROLL_LEFT` (`◀`) ở top-bar cho mọi menu con.
     - Nhắc nhập nội dòng (inline prompt: `Fix:Select 0~9`, `Sci:Select 0~9`, `Norm:Select 1~2`, `Select 2~4`).
  2. Hiện thực `screen-dialog.mjs`:
     - `ErrorScreen` chuẩn phần cứng (dòng 0 chữ thường căn trái, dòng 1 trống, `[AC]  :Cancel`, `[◀][▶]:Goto` — hỗ trợ đủ 10 mã lỗi trong `error-codes.json`).
     - `ResetConfirm` (`Reset OK?`) và `ResetDone` (`Reset! / Press [AC] key`) cho cả 3 loại reset.
     - `Contrast` (`Light [◀] / Dark [▶]`).
     - `RecallTable` (bảng 5 dòng giá trị biến `A..F, x, y, M`).
- **Tiêu chí nghiệm thu (Gates L2 & L3):**
  - `14/14` ảnh `mode-entry/01..14` đạt **`0` pixel lệch**.
  - `36/36` ảnh `setup-and-indicators/01..36` đạt **`0` pixel lệch**.
  - `calc-results-and-errors/13, 15` (`Math ERROR`, `Syntax ERROR`) & `shift-keys/16, 26` đạt **`0` pixel lệch**.

---

### Mốc `M-LCD-3`: Bộ Dàn Trang Toán 2D Natural-V.P.A.M., Con Trỏ, Cuộn Ngang & `CALC`/`SOLVE`

- **Hạng mục công việc:**
  1. Hiện thực `math2d-layout.mjs` (Box Tree 2D):
     - Phân số `□/□`, hỗn số `□ □/□`, căn bậc 2 `√□` tự giãn chiều cao (gồm cả `√(2+1/2)`), căn bậc `n` (`³√□`, `□√□`), lũy thừa/chỉ số `□²`, `□³`, `□⁻¹`, `□^□`, `10^□`, `e^□`, `log_□(□)`, trị tuyệt đối `|□|`, tích phân `∫`, đạo hàm `d/dx`, tổng `Σ`, tích `∏`, tuần hoàn `0.₍142857₎`, khoa học `×10^n`, `÷R`, `FACT`, `Pol`.
  2. Hiện thực `screen-calc.mjs`:
     - Hỗ trợ đủ 4 chế độ `Input/Output` (`MathI/MathO`, `MathI/DecimalO`, `LineI/LineO`, `LineI/DecimalO`).
     - Đủ 3 kiểu con trỏ (`3×13` chèn, `▸` ghi đè, `10×3` gạch chân `LineI`) + trạng thái nhấp nháy có thể tắt khi chụp test.
     - Cắt khung nhìn ngang tự động với mũi tên `◀` (`[2,2,9,9]`) và `▶` (`[183,2,190,9]`) trong dot-matrix.
     - Hiển thị `IND_DISP` (`[||]`) cho đa câu lệnh `:`.
     - Hiển thị luồng `SOLVE` (dải đảo màu đen toàn chiều ngang `x =5` ở dòng đáy + kết quả `x=... / L-R=0`) và `CALC`.
- **Tiêu chí nghiệm thu (Gate L4):**
  - Đối chiếu **85 ảnh** (`chars-and-modifiers/` 3 + `alpha-keys/` 13 + `shift-keys/` 30 + `primary-keys/` 20 + `calc-results-and-errors/` 19) đạt `<= 0.1%` pixel lệch (mục tiêu `0%` trên >= 95% ảnh).

---

### Mốc `M-LCD-4`: Trình Soạn Thảo Lưới & Kết Quả Các Chế Độ (`Matrix`, `Statistics`, `Table`, `Equation/Func`, `Inequality`, `Verify/Ratio`)

- **Hạng mục công việc:**
  1. Hiện thực `screen-grids.mjs`:
     - `Matrix` (lưới hệ số có ngoặc vuông lớn `[ ]`, ô đang chọn đảo màu, thanh soi giá trị góc dưới-phải, nhãn idle `Matrix`).
     - `Statistics 1-Var` (bảng cột `x` & `x|Freq`, ô nhập, idle `Statistics / 1-Variable`, kết quả 6 dòng siêu nhỏ `1-Var Calc`).
     - `Table` (`f(x)=`, `g(x)=`, `Table Range`, lưới 3 cột `x | f(x) | g(x)` với đường chia dọc tại `x = [19, 61, 103, 145]`).
  2. Hiện thực `screen-equations.mjs`:
     - `Simul Equation` 2/3/4 ẩn (ngoặc nhọn trái `{`, cuộn ngang nhiều cột cho 3 & 4 ẩn, nghiệm `x, y, z, t` kèm `▲`/`▼`).
     - `Polynomial` bậc 2/3/4 (nhập hệ số 1–2 dòng, nghiệm thực/phức có `◀`/`▶` cuộn đáy, cực trị `Min`/`Max`/`Local Max`/`Local Min` kết hợp `math2d-layout.mjs` cho căn phân số 2D).
     - `Inequality` bậc 2/3/4 (chọn dấu `>`, `<`, `≥`, `≤`, trình nhập 1–2 dòng, nghiệm `All Real Numbers`, `x<a, b<x`, `x≤a, b≤x`, `a<x`, cuộn ngang đáy `◀`/`▶`).
  3. Hoàn thiện khuôn mở rộng cho `Complex`, `Base-N`, `Vector`, `Distribution`, `Verify` (`TRUE`/`FALSE`), `Ratio` (`A:B=X:D` / `X=`) dựa trên cùng bộ font/lưới để sẵn sàng nối ảnh Tier A bổ sung bất kỳ lúc nào.
- **Tiêu chí nghiệm thu (Gate L5):**
  - Đối chiếu **63/63 ảnh** trong `modes-and-editors/` đạt `<= 0.2%` pixel lệch (mục tiêu `0%`).
  - Toàn bộ **210/210 ảnh Tier A** pass đồng thời kiểm chứng Light ↔ Dark (`0` pixel lệch bất biến đảo màu).

---

### Mốc `M-LCD-5`: Đóng Gói Plugin Độc Lập (`DES-004`), Nối Backend `DisplayFrame v1.1` & Workbench

- **Hạng mục công việc:**
  1. Tạo plugin mới [`models/casio-fx580vnx/lcds/stn-pixel-exact-192x63/`](../../models/casio-fx580vnx/lcds/) (Canvas 2D hỗ trợ cả `<svg>` slot lẫn `<div>` container, đầy đủ 7 theme Light & Dark).
  2. Nâng cấp `models/casio-fx580vnx/lcds/high-contrast-oled/` dùng chung lõi pixel-exact ở chế độ Dark OLED.
  3. Cập nhật `models/casio-fx580vnx/model.manifest.json` và thêm fixture kiểm thử vào `tools/workbench/fixtures/display-frames.mjs` để bấm thử trực tiếp trên Workbench & Presenter (kèm nút chuyển nhanh Light STN ↔ Dark OLED).
  4. Mở rộng nhẹ `DisplayFrame` từ `casio-core` (Rust/WASM) và `js-preview-v1` để truyền thêm `math2d` / metadata lưới/cực trị/SOLVE mà không phá vỡ bất kỳ test conformance/golden nào (`G1–G7`).
  5. Thêm script npm `"test:ui:lcd": "node casio-fx580vnx-ui-spec/04-verification/scripts/verify-lcd-pixel-diff.mjs"` và gắn vào `"test:everything"`.
- **Tiêu chí nghiệm thu:**
  - `npm run test:ui:lcd` **PASS** (Gates L1–L5).
  - `npm run test:platform` **PASS** (Gates P1–P4 — **0 vi phạm ranh giới plugin P2**).

---

### Mốc `M-LCD-6`: Kiểm Định Toàn Bộ Hệ Thống & Lập Báo Cáo `REV-007`

- **Hạng mục công việc:**
  1. Chạy toàn bộ cổng kiểm định bắt buộc theo `AGENTS.md`:
     ```bash
     npm run test:ssot
     npm run test:ui:integrity
     npm run test:ui:lcd
     npm run test:platform
     npm run test:everything
     ```
  2. Chụp ảnh đối chiếu side-by-side (Gốc Light / Render Light / Diff / Render Dark OLED) cho các màn hình đại diện và đính kèm số liệu MAE / Pixel Match % cho cả 210 ảnh Tier A.
  3. Lập báo cáo đánh giá bắt buộc `docs/reviews/REV-007-2027-01-XX-pixel-exact-lcd-audit.md` (tham chiếu ngược `PLAN-005`, `DES-005`, kèm danh sách ảnh Tier A còn thiếu ở `docs/lcd-reference-inventory.md` nếu chưa bổ sung thêm).

---

## 3. Kế Hoạch Bổ Sung Ảnh Gốc Song Song (Không Chặn Tiến Độ)

Trong quá trình thực thi `M-LCD-1 → M-LCD-5`, người dùng có thể chụp bổ sung bất kỳ lúc nào các nhóm còn thiếu đã liệt kê tại [`docs/lcd-reference-inventory.md`](../lcd-reference-inventory.md):

1. **Ưu tiên cao (bổ sung cho `M-LCD-4`):** `Verify` (`OPTN` 6 dấu, `TRUE`, `FALSE`), `Ratio` (lưới nhập & `X=`), `Complex` (`a+bi`, `r∠θ`, `OPTN`), `Base-N` (`Hex`/`Bin`/`Oct`, `OPTN`), `Vector` (sửa tọa độ, `OPTN`).
2. **Ưu tiên trung bình:** `Distribution` (biểu mẫu tham số & kết quả `p`), `Statistics 2-Var` (`Freq On`, hồi quy), 8 màn hình lỗi còn lại (`Stack`, `Argument`, `Dimension`, `Variable`, `Cannot Solve`, `Range`, `Time Out`, `Insufficient MEM`), `CALC` hộp nhập biến `x?`.
3. **Ưu tiên tùy chọn (i18n):** Giao diện Tiếng Việt (`MENU`, `SETUP`, lỗi tiếng Việt) & `LineI Small Font` (6 dòng).
