# REV-014: Báo cáo mốc M6 và tổng kết PLAN-006

- **Mã báo cáo:** `REV-014` · **Ngày:** `2027-01-02`
- **Kế hoạch:** [`PLAN-006`](../plans/PLAN-006-2027-01-02-lcd-symbols-and-operations-fix.md) mốc M6 · **Thiết kế:** [`DES-006`](../design/DES-006-2027-01-02-engine-screen-view-contract.md) · **Vấn đề gốc:** [`REV-008`](REV-008-2027-01-02-lcd-symbols-and-operations-audit.md)
- **Kết luận:** M6 xong, 2/2 việc, 5/5 kiểm tra đạt. Cả kế hoạch: **36/36 việc, 314/314 kiểm tra**. Còn T5.7 (menu tiếng Việt) tạm hoãn theo yêu cầu, không tính vào tổng.
- **Lỗi để lại:** [`docs/known-issues.md`](../known-issues.md)

Số trang là số in trên sách `fx-580VNX_VI.pdf`.

## 1. Engine dự phòng (T6.1)

`js-preview-v1` chạy khi trình duyệt chặn WebAssembly. Bản cũ bỏ qua phím nó không hiểu rồi vẫn ra số: `5!` ra `5`, `5𝑷2` ra `52`, `1×10³` ra `13`. Bản mới viết lại theo một quy tắc: **đúng như engine Rust, hoặc báo `Not Supported`**.

| Phần | Cách làm |
| --- | --- |
| Phím | Chỉ các phím có trong danh sách mới có tác dụng; phím khác báo `Not Supported` |
| Thông báo | Chỉ đóng bằng `AC`. Nếu `▶` cũng đóng được thì gõ liền `log₂8` vẫn ra `8` |
| Dạng nhập | LineI/LineO, vì bản này không có khuôn 2D |
| Số học | Số hữu tỉ tính chính xác; các giá trị khác kèm sai số, không chắc 10 chữ số thì từ chối |
| Chuyển engine | Phát lại phím; màn hình không khớp thì bắt đầu trống và báo `Not Supported` |

Thông báo viết bằng tiếng Anh vì bộ chữ của LCD không có dấu tiếng Việt. Bộ đo tiến độ được sửa để nhận đúng chữ này.

Việc nó không làm được ghi ở K-25.

## 2. Lỗi của engine chính, tìm ra nhờ so hai engine

| Lỗi | Trước | Sau |
| --- | --- | --- |
| Cộng hoặc nhân liền hơn 25 số | `Stack ERROR` | Tính bình thường. Chồng chỉ giữ phép tính đang chờ (tr. 184). Sửa ở Calculate, Complex, Matrix, Vector |
| `2^(3)²` (LineI), hoặc `2` `x^■` `3` `▶` `x²` | `512` | `64`. Lũy thừa và `x²` cùng mức, tính từ trái sang phải (tr. 183) |
| `2` `×10ˣ` `=` | `0` | `Syntax ERROR` |

Khi chụp trình duyệt còn thấy màn hình lỗi trên LCD Classic và Math2D vẽ băng đen. Nay vẽ theo ảnh chính hãng `13-error-math-error.png`: chữ thường, căn trái.

## 3. Bằng chứng

| Lệnh | Kết quả |
| --- | --- |
| `npm run plan:006` | M6 5/5, tổng 314/314 |
| `js-preview-vs-wasm.test.mjs` | 75.000 chuỗi phím ngẫu nhiên (3 hạt giống × 25.000), 0 kết quả sai. Bộ test thường chạy 4.000 chuỗi |
| `npm run test:ui:lcd` | 194 màn hình 582×219 và 259 thanh trạng thái, lệch 0 pixel |
| `cargo test --workspace`, `clippy` | Đạt |
| Conformance, Native và WASM | 225/225 mỗi bên |
| Golden, Native và WASM | 36/36 mỗi bên |
| `npm run test:everything` | Đạt |
| `npm run build:wasm` | 258,92 KB gzip, ngân sách 300 KB |
| Trình duyệt, LCD Classic và Math2D với engine dự phòng | 6 ca mỗi LCD, đúng nội dung |

So hai engine chỉ chứng minh chúng **giống nhau**. Chỗ cả hai cùng hiểu sai máy thật thì phép so này không thấy. Khi một bên hiện phân số và bên kia hiện số thập phân cùng giá trị, test coi là khớp; `7⌟393ᴇ−3` là một ca như vậy.

Test mới: `packages/composer/test/js-preview-backend.test.mjs` (4 ca), `js-preview-vs-wasm.test.mjs`, và 3 ca trong `silent_wrong_values.rs`.

## 4. Thay đổi kỳ vọng của test có sẵn

- **`coverage_boost.rs`:** biến E sau số được viết kèm dấu nhân ẩn, đúng như phím `ALPHA` `cos` tạo ra. `2E` không có dấu đó giờ là lỗi cú pháp.

## 5. Tổng kết PLAN-006

| Mốc | Kết quả chính | Kiểm tra | Báo cáo |
| --- | --- | :---: | --- |
| M1 | Hết các ca ra số sai mà không báo lỗi trong REV-008 | 17/17 | [`REV-009`](REV-009-2027-01-02-plan-006-m1-silent-wrong-values.md) |
| M2 | `SETUP`, `OPTN`, `CONST`, `CONV`, `RECALL` hiện đúng danh sách | 94/94 | [`REV-010`](REV-010-2027-01-02-plan-006-m2-menus-and-lists.md) |
| M3 | Lưới nhập, form và màn hình kết quả của các chế độ | 82/82 | [`REV-011`](REV-011-2027-01-02-plan-006-m3-grids-forms-results.md) |
| M4 | Ký hiệu toán 2D vẽ như sách | 90/90 | [`REV-012`](REV-012-2027-01-02-plan-006-m4-2d-math-notation.md) |
| M5 | Độ phút giây, số tuần hoàn, nhiều câu lệnh, `CALC`, thống kê | 26/26 | [`REV-013`](REV-013-2027-01-02-plan-006-m5-keys-and-operations.md) |
| M6 | Engine dự phòng không còn ra số sai | 5/5 | Báo cáo này |

## 6. Còn tồn

- **Lỗi đã biết:** K-02 đến K-09 và K-25 đến K-27. Không lỗi nào cho ra số sai mà không báo, trừ các chữ số cuối ở K-04.
- **Cần ảnh máy thật:** K-10 đến K-24. Các chỗ này đang suy từ sách.
- **Tài liệu mâu thuẫn:** K-01, thứ tự nghiệm phương trình bậc ba.
- **Tạm hoãn:** T5.7, menu tiếng Việt.
