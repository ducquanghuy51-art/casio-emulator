# DES-006: Hợp đồng dữ liệu màn hình giữa engine và LCD

- **Mã tài liệu:** `DES-006` · **Ngày:** `2027-01-02`
- **Nguồn vấn đề:** [`REV-008`](../reviews/REV-008-2027-01-02-lcd-symbols-and-operations-audit.md)
- **Bổ sung cho:** [`DES-001`](DES-001-2026-12-31-backend-engine-and-strict-testing.md) (engine), [`DES-005`](DES-005-2027-01-02-pixel-exact-fx580vnx-lcd-engine.md) (LCD)
- **Kế hoạch thực thi:** [`PLAN-006`](../plans/PLAN-006-2027-01-02-lcd-symbols-and-operations-fix.md)

## 1. Nguyên nhân gốc

Ba lỗi lớn của REV-008 có chung một gốc: engine chỉ gửi **chữ đã ghép sẵn** (`inputLine`, `outputLines`), còn bộ vẽ cần **dữ liệu có cấu trúc**.

| Engine gửi | Bộ vẽ cần | Hậu quả |
| --- | --- | --- |
| `screen: "MatrixGrid"`, `"MatA (2×2) [1,1] = 0"` | `screen: "MatrixEditor"`, `cells`, `activeRow`, `activeCol` | Màn hình trống `[DEC]` |
| `integrate(x²,0,1)` | Nút tích phân 2D | Hiện chữ |
| `M` cho cả biến và mêga | Hai ký hiệu khác nhau | Ra sai số |

Các cổng `L1–L5` không bắt được vì dùng khung hình viết tay. Trong kho ảnh chính hãng còn 64 ảnh toàn màn hình chưa cổng nào so, đúng vào các ký hiệu đang thiếu.

## 2. Quyết định

### Q1. Engine gửi thêm trường `view`

Mỗi khung hình có thêm `view`: dữ liệu của màn hình, không phải cách vẽ.

```json
{ "screen": "MatrixGrid",
  "view": { "kind": "matrix", "title": "MatA=", "labels": [],
            "cells": [["1","2"],["3","4"]], "start": 0, "row": 0, "col": 1, "value": "2" } }
```

| `kind` | Dùng cho | Dữ liệu chính |
| --- | --- | --- |
| `list` | `SETUP`, `OPTN`, `CONST`, `CONV`, chọn loại | `rows` (chữ của từng ô theo dòng), `columns`, `small`, `page`, `pages`, `canGoBack`, `prompt` |
| `dialog` | `RESET`, `Contrast` | `name`, `step`, `target` |
| `recall` | `RECALL` | `vars` |
| `menu` | `MENU` | `selected` |
| `input` | Dòng nhập, vừa vào chế độ, `f(𝑥)=` | `prefix`, `modeLabel` (chỉ có khi dòng còn trống) |
| `prompt` | Câu hỏi của `CALC`, `SOLVE` | `expression`, `name`, `value`, `cursor` |
| `solved` | Nghiệm của `SOLVE` | `expression`, `name`, `value`, `residual` |
| `matrix` | Matrix, Vector, `MatAns`, `VctAns` | Chung cho các lưới: `title`, `labels`, `cells`, `start`, `row`, `col`, `value`, `typing`, `cursor` |
| `table` | Statistics, danh sách Distribution, Table | `labels` là tên cột |
| `form` | Distribution, Table Range | `labels` là tên từng dòng |
| `simul` | Lưới hệ số Simul Equation | Cột cuối là vế phải |
| `poly` | Lưới hệ số Polynomial, Inequality | `labels` là dấu của bất phương trình |
| `ratio` | Lưới Ratio | `title` là tỉ lệ thức |
| `result` | Nghiệm, cực trị, `p=`, `X=` | `heading`, `text`, `pan` |
| `values` | Thống kê, hồi quy, nghiệm bất phương trình ở LineO | `layout`, `heading`, `rows`, `page`, `pages` |

`cells` chứa chữ vừa ô (tối đa 6 ký tự, cắt chứ không làm tròn); `value` là giá trị đầy đủ của ô đang chọn.

Quy tắc:
- Các trường cũ giữ nguyên, nên CLI, C FFI, 225 ca conformance và 36 ca golden không đổi.
- `view` do Rust tạo ngay từ `ScreenState`. Lớp JavaScript chỉ đổi tên trường, **không tách chuỗi** để đoán dữ liệu.
- Chữ trên menu lấy từ `casio-fx580vnx-kb/02-core-data/`, không chép thêm bảng mới.
- Màn hình nào bộ vẽ chưa có bố cục thì hiện các dòng chữ của nó (hoặc tên màn hình) và ghi cảnh báo, không hiện `[DEC]`.
- Hoành độ cột, mũi tên và chữ trong bộ vẽ nằm ở `lcd/view-frames.mjs`, không nằm trong `view`.

*Đã cân nhắc và loại:* để JavaScript tách `outputLines`. Nhanh hơn lúc đầu, nhưng mỗi lần đổi chữ trong engine lại làm hỏng màn hình mà không báo lỗi.

### Q2. Biểu thức nhập vẫn là chuỗi một dòng

`linear-math2d.mjs` đã đổi chuỗi thành phân số, căn, lũy thừa và đặt con trỏ đúng ô (cổng `L6`). Thêm các nút còn thiếu vào đó:

| Chuỗi của engine | Nút mới |
| --- | --- |
| `integrate(f,a,b)`, `diff(f,a)` | `integral`, `derivative` |
| `sum(f,a,b)`, `prod(f,a,b)` | `bigop` |
| `log_base(a,b)`, `∛(a)`, căn bậc n | `logbase`, `root` |
| `asin(` … `atanh(` | Chữ `sin⁻¹(` … |

Căn bậc n cần chuỗi riêng. Hiện engine ghi `(16)^(1/(4))`, không phân biệt được với người dùng tự gõ số mũ `1/4`.

### Q3. Mỗi ký hiệu một mã riêng

| Ký hiệu | Hiện nay | Đổi thành |
| --- | --- | --- |
| Hỗn số | Dấu cách | `a⌟b⌟c` |
| Tiền tố kỹ thuật | `M`, `E`, `k`… | Chữ đậm `𝐌`, `𝐄`, `𝐤`… (bộ font đã dùng `𝐤`) |
| Độ, phút, giây | Chỉ `°` | `°`, `′`, `″` theo thứ tự bấm |
| Hằng số, đổi đơn vị | `CONST(h)`, `CONV(in>cm)` | Giữ chuỗi nội bộ, bộ vẽ hiện `h`, `in▸cm` |

Chữ thường `M`, `E` khi người dùng bấm `ALPHA` luôn là biến.

### Q4. Nghiệm thu bằng ảnh chính hãng, từ phím bấm

`tests/lcd-e2e/rev008-checks.mjs` bấm phím trên engine thật, vẽ bằng bộ vẽ thật, rồi so từng pixel với ảnh chính hãng. Chỗ nào không có ảnh thì kiểm tra giá trị hoặc kiểm tra đã vẽ đủ ký tự. `scripts/plan-progress.mjs` dùng bộ này để ghi tiến độ vào kế hoạch.

## 3. Giới hạn

- **Kích thước WASM:** REV-007 đo được 215,05 KB gzip, ngân sách 250 KB (tạm nâng lên 300 KB trong lúc làm PLAN-006, đã trở lại 250 KB ở PLAN-007). `view` phải nằm trong phần còn lại.
- **Menu tiếng Việt:** tạm hoãn theo yêu cầu của chủ dự án (2027-01-02); menu luôn là tiếng Anh. Khi làm lại vẫn cần ảnh gốc, vì `label_vi` trong KB là bản mô tả, không phải chữ trên máy.
- **Hành vi chưa có nguồn:** cách `►` nhảy từ cột cuối sang hàng dưới trong `MENU`; `x²` sau phân số; phần nguyên âm trong khuôn hỗn số. Giữ `NEEDS_HARDWARE_CHECK`.
