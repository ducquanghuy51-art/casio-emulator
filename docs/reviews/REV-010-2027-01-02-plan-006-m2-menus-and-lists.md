# REV-010: Báo cáo mốc M2 của PLAN-006 — Menu và danh sách

- **Mã báo cáo:** `REV-010` · **Ngày:** `2027-01-02`
- **Kế hoạch:** [`PLAN-006`](../plans/PLAN-006-2027-01-02-lcd-symbols-and-operations-fix.md) mốc M2 · **Thiết kế:** [`DES-006`](../design/DES-006-2027-01-02-engine-screen-view-contract.md)
- **Kết luận:** M2 xong, 7/7 việc, 94/94 kiểm tra đạt. Không mốc nào giảm; M3 tăng từ 6 lên 24, M4 từ 50 lên 51 vì dùng chung phần đã sửa.

## 1. Đã sửa

| Việc | Trước | Sau |
| --- | --- | --- |
| T2.1 | LCD tách chuỗi để đoán nội dung | Engine gửi `view`; ánh xạ nằm ở `lcd/view-frames.mjs`. Màn hình chưa có bố cục hiện chữ của nó, không hiện `[DEC]` |
| T2.2 | Thiếu glyph cho `CONST`, `CONV`, `OPTN` | Font chính 137 glyph, font nhỏ 104, không xung đột khi trích từ ảnh chính hãng |
| T2.3 | `SETUP` trang 4 sai thứ tự; `RESET` xong thoát ngay | `1:Language`, `2:Contrast`; màn hình "Reset!", chỉ `AC` mới thoát |
| T2.4 | `OPTN` thiếu trang, tên viết tắt | Đủ menu cho 12 chế độ, tách bảng dữ liệu với màn hình tính toán, mở được từ ô đang nhập |
| T2.5 | `CONST` và `CONV` gộp nhóm | 6 nhóm và 9 nhóm; đủ 47 hằng số, 40 phép đổi, chọn bằng `1`–`9`, `A`–`F`, `M`, `x` |
| T2.6 | `MENU` không có ô đang chọn | Di chuyển bằng bốn mũi tên, `=` để vào, phím tắt giữ nguyên |
| T2.7 | `[DEC]` hiện sai chỗ, câu hỏi chọn cỡ thiếu | Nhãn chế độ góc dưới phải, `f(𝑥)=`, `[Dec]` chỉ ở Base-N, đủ các câu hỏi |

Thay đổi đi kèm:

- `◀` quay lại danh sách trước, đúng trang đã mở nó.
- Statistics: `AC` sang màn hình tính toán mà vẫn giữ dữ liệu; `OPTN` › `Data` mở lại bảng; `Insert Row` và `Delete All` chạy được.
- `2-Variable Calc` trước đây trả kết quả hồi quy; nay trả thống kê của `x` và `y`.
- Base-N, Matrix, Vector, Statistics, Distribution luôn nhập một dòng và không có ký hiệu `√` trên thanh trạng thái; Base-N không có cả ký hiệu góc. Nguồn: ảnh chính hãng của các chế độ này.
- `▲` `▼` di chuyển trong phân số khi nhập `f(x)` của Table.

## 2. Bằng chứng

| Cổng | Kết quả |
| --- | --- |
| `test:ssot`, `test:conformance:validate` | Đạt |
| `cargo clippy -D warnings`, `cargo test --workspace` | Đạt, 103 ca, có ca mới trong `tests/menus_and_lists.rs` |
| Conformance | 225/225 native, 225/225 WASM |
| Golden, parity native/WASM | 36/36 ở cả hai bản, 261/261 trùng từng bit |
| `test:coverage` | Đạt ngưỡng, 91,33% dòng |
| `test:ui:lcd` | 194 màn hình, 256 thanh chỉ báo, 0 pixel lệch |
| `test:ffi`, `bench:g7`, `test:platform` | Đạt |
| WASM | 227,78 KB gzip, ngân sách 250 KB |
| Trình duyệt | `MENU`, `SETUP` › `Fix`, `OPTN` › `Hyperbolic Func` hiện đúng trên live preview |

Kỳ vọng đổi vì hành vi cũ sai:

- Hai ca golden Statistics bấm `OPTN` từ bảng dữ liệu: đổi sang phím `3` và `4` theo PDF tr. 122. Giá trị mong đợi giữ nguyên.
- Ca `RESET` thêm phím `AC`; các ca `SETUP` trang 4 theo thứ tự mới, không còn bấm vào MultiLine Font.
- Ca fuzz chấp nhận thanh chỉ báo trống, chỉ trong Base-N.

## 3. Còn tồn

**Để M3:**

- Bảng Statistics trên LCD Pixel-Exact chỉ vẽ khung, **chưa vẽ số liệu đã nhập** (T3.3). Dữ liệu trong engine vẫn đúng.
- Lưới Matrix, Vector, Polynomial, Inequality, Ratio, form Distribution, khoảng của Table và các màn hình kết quả đang hiện bằng chữ; dòng dài bị cắt ở mép phải.
- `2-Variable Calc` chưa có `Σxy`, `Σx²y`, `Σx³`, `Σx⁴` và độ lệch của `y` (T3.3).

**Để M5:** các ký hiệu `Σx`, `x̄`, `P(`… chèn được từ `OPTN` nhưng chưa tính được (T5.5).

**Contrast:** màn hình mở và nhận `◀` `▶`, nhưng chưa đổi độ đậm của LCD.

**Chưa có nguồn, cần máy thật:**

- Mũi tên trong `MENU` có quay vòng ở ô đầu và ô cuối không (hiện đang dừng). *Đã chốt ở REV-011: đi vòng.*
- Trang cuối của `OPTN` ở các chế độ ngoài Calculate (hiện dùng `Hyperbolic Func`, `Angle Unit`, `Engineer Symbol`).
- MultiLine Font: sách hướng dẫn không có nên không hiện trong `SETUP`; dữ liệu vẫn giữ với `NEEDS_HARDWARE_CHECK`.

**Chờ chủ dự án đồng ý:** phân trang `OPTN` của Base-N và Verify nay khớp từng pixel với ảnh chính hãng, có thể chuyển sang `VERIFIED_OFFICIAL`. Trạng thái trong kho tri thức chưa đổi.
