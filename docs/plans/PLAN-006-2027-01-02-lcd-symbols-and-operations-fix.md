# PLAN-006: Sửa ký hiệu LCD và phép toán theo REV-008

- **Mã kế hoạch:** `PLAN-006` · **Ngày lập:** `2027-01-02`
- **Thiết kế:** [`DES-006`](../design/DES-006-2027-01-02-engine-screen-view-contract.md)
- **Vấn đề cần sửa:** [`REV-008`](../reviews/REV-008-2027-01-02-lcd-symbols-and-operations-audit.md)
- **Báo cáo:** mỗi mốc một báo cáo trong `docs/reviews/`. M1: [`REV-009`](../reviews/REV-009-2027-01-02-plan-006-m1-silent-wrong-values.md) · M2: [`REV-010`](../reviews/REV-010-2027-01-02-plan-006-m2-menus-and-lists.md) · M3: [`REV-011`](../reviews/REV-011-2027-01-02-plan-006-m3-grids-forms-results.md) · M4: [`REV-012`](../reviews/REV-012-2027-01-02-plan-006-m4-2d-math-notation.md) · M5: [`REV-013`](../reviews/REV-013-2027-01-02-plan-006-m5-keys-and-operations.md) · M6 và tổng kết: [`REV-014`](../reviews/REV-014-2027-01-02-plan-006-m6-fallback-engine-and-summary.md)
- **Lỗi để lại:** [`docs/known-issues.md`](../known-issues.md)

## 1. Tiến độ

Phần này do máy đo, **không sửa tay**. Mỗi kiểm tra là một lần bấm phím thật trên engine; một việc chỉ "Xong" khi mọi kiểm tra của nó đạt.

- Cập nhật: `npm run plan:006`
- Xem chi tiết một việc: `node scripts/plan-progress.mjs --task T2.3`
- Chống lệch: `npm run plan:006:check` nằm trong `test:platform`, báo lỗi khi bảng không khớp thực tế (kể cả khi có phần đã xong bị hỏng lại).

<!-- progress:begin -->
**Tổng: 36/36 việc xong · 314/314 kiểm tra đạt (100%)**

| Mốc | Việc xong | Kiểm tra đạt | |
| --- | :---: | :---: | --- |
| **M0** Đo lường | 1/1 | — | — |
| **M1** Giá trị sai không báo lỗi | 3/3 | 17/17 | `██████████` |
| **M2** Menu và danh sách | 7/7 | 94/94 | `██████████` |
| **M3** Lưới nhập, form, kết quả | 9/9 | 82/82 | `██████████` |
| **M4** Ký hiệu toán 2D | 7/7 | 90/90 | `██████████` |
| **M5** Phím và phép toán còn thiếu | 7/7 | 26/26 | `██████████` |
| **M6** Engine dự phòng và nghiệm thu | 2/2 | 5/5 | `██████████` |

| Mã | Việc | Kiểm tra đạt | Trạng thái |
| --- | --- | :---: | --- |
| T0.1 | Bộ đo tiến độ và baseline | kiểm tay | Xong |
| T1.1 | `STO` tính biểu thức trước khi lưu | 8/8 | Xong |
| T1.2 | Khuôn nhập hỗn số | 4/4 | Xong |
| T1.3 | Tách tiền tố kỹ thuật khỏi biến | 5/5 | Xong |
| T2.1 | Trường `view` trong khung hình engine | 4/4 | Xong |
| T2.2 | Trích glyph còn thiếu, lưới menu nhỏ | 7/7 | Xong |
| T2.3 | `SETUP` và `RESET` | 28/28 | Xong |
| T2.4 | `OPTN` mọi chế độ | 14/14 | Xong |
| T2.5 | `CONST`, `CONV`, `RECALL` | 10/10 | Xong |
| T2.6 | Di chuyển trong `MENU` | 13/13 | Xong |
| T2.7 | Màn hình vào chế độ, câu hỏi chọn cỡ | 18/18 | Xong |
| T3.1 | `CALC` và `SOLVE` | 7/7 | Xong |
| T3.2 | Matrix và Vector | 9/9 | Xong |
| T3.3 | Statistics | 6/6 | Xong |
| T3.4 | Distribution | 5/5 | Xong |
| T3.5 | Table | 6/6 | Xong |
| T3.6 | Equation | 26/26 | Xong |
| T3.7 | Inequality | 11/11 | Xong |
| T3.8 | Ratio | 3/3 | Xong |
| T3.9 | Base-N, Verify, Complex | 9/9 | Xong |
| T4.1 | `∫` `d/dx` `Σ` `∏` | 8/8 | Xong |
| T4.2 | `log_a` `∛` `ⁿ√` và các khuôn mũ | 16/16 | Xong |
| T4.3 | Ký hiệu một dòng trên từng phím | 45/45 | Xong |
| T4.4 | Cuộn dòng dài | 6/6 | Xong |
| T4.5 | Chế độ LineI | 4/4 | Xong |
| T4.6 | Định dạng kết quả | 11/11 | Xong |
| T4.7 | LCD Classic và Math2D | kiểm tay | Xong |
| T5.1 | Độ phút giây `°′″` | 3/3 | Xong |
| T5.2 | Số tuần hoàn | 3/3 | Xong |
| T5.3 | Đa câu lệnh `:` và `Disp` | 5/5 | Xong |
| T5.4 | Lặp lại `CALC`; `CALC`, `M±` trong Complex | 6/6 | Xong |
| T5.5 | Biến thống kê trong biểu thức | 3/3 | Xong |
| T5.6 | Tách nhóm chữ số | 2/2 | Xong |
| T5.7 | Menu tiếng Việt | kiểm tay | Tạm hoãn |
| T5.8 | `ENG←` lần bấm đầu | 4/4 | Xong |
| T6.1 | `js-preview-v1` không trả số sai | 5/5 | Xong |
| T6.2 | Chạy đủ cổng kiểm định, viết báo cáo | kiểm tay | Xong |

<!-- progress:end -->

### Nhật ký

<!-- progress-log:begin -->
| Ngày | Việc xong | Kiểm tra đạt |
| --- | :---: | :---: |
| 2027-01-02 | 1/37 | 63/300 |
| 2027-01-02 | 5/36 | 82/310 |
| 2027-01-02 | 5/36 | 83/311 |
| 2027-01-02 | 12/36 | 194/311 |
| 2027-01-02 | 20/36 | 249/311 |
| 2027-01-02 | 21/36 | 252/311 |
| 2027-01-02 | 27/36 | 292/314 |
| 2027-01-02 | 28/36 | 293/314 |
| 2027-01-02 | 31/36 | 300/314 |
| 2027-01-02 | 34/36 | 309/314 |
| 2027-01-02 | 36/36 | 314/314 |
<!-- progress-log:end -->

### Việc kiểm tay

Đánh dấu `[x]` khi xong, `(tạm hoãn)` khi chủ dự án chưa cần; bảng trên đọc từ đây.

- [x] **T0.1** Bộ đo `tests/lcd-e2e/` và `scripts/plan-progress.mjs`, baseline đã ghi.
- [x] **T4.7** LCD Classic và Math2D: chụp trong trình duyệt các ca của M4, không còn chữ thô, không cắt mép.
- [ ] **T5.7** (tạm hoãn) Menu tiếng Việt: chủ dự án chưa cần (2027-01-02). Không tính vào tổng số việc.
- [x] **T6.2** `npm run test:everything` đạt và có báo cáo tổng kết.

## 2. Thứ tự

```text
M1 giá trị sai ─┐
                ├─▶ M2 menu ─▶ M3 lưới, kết quả ─┐
T2.1 view ──────┘                                ├─▶ M6 nghiệm thu
T2.2 glyph ─────▶ M4 ký hiệu 2D ─▶ M5 phím ──────┘
```

- M1 làm trước vì người dùng nhận số sai mà không biết.
- T2.1 và T2.2 là nền của M2, M3, M4.
- Mỗi mốc kết thúc bằng một commit và một báo cáo `REV`, chạy lại `plan:006` và các cổng ở mục 9.

Đường dẫn viết tắt: `engine/` = `crates/casio-core/src/`, `lcd/` = `casio-fx580vnx-ui-spec/src/lcd-pixel-engine/`.

## 3. M1 — Giá trị sai không báo lỗi

- **T1.1** `STO` tính biểu thức đang nhập trước khi lưu, dòng nhập thành `3+5→A`; biểu thức lỗi thì báo lỗi và không ghi biến. Nhận cả phím `x`; `STO` `M+` ghi đè `M` thay vì cộng dồn. Nguồn: PDF tr. 49. Sửa nhánh `sto_active` trong `handle_normal_input` (`engine/controller/engine.rs`), dùng lại `execute_normal_expression`.
- **T1.2** Thêm khuôn hỗn số ba ô (`TemplateKind` trong `engine/controller/keymap.rs`, `editor.rs`), mã `a⌟b⌟c` trong `engine/parser/lexer.rs`, nút `mixed_frac` ở đầu vào trong `lcd/linear-math2d.mjs`. Ở LineI, phím phân số chèn `⌟`: `2⌟1⌟3` là hỗn số (trước đây ra `2/3`). Nguồn: PDF tr. 34.
- **T1.3** Menu Engineer Symbol chèn ký tự đậm; bộ tách từ coi ký tự đậm luôn là tiền tố, chữ thường `M`, `E` luôn là biến, không phụ thuộc cài đặt. Đổi cả phần ghi kết quả (`engine/formatter/output.rs`) và các ca conformance liên quan. Nguồn: PDF tr. 41, ảnh `22-optn-engineer-symbol.png`.

## 4. M2 — Menu và danh sách

- **T2.1** Thêm `view` vào `VirtualDisplayFrame` (`engine/types.rs`, `engine/controller/engine.rs`), JSON trong `engine/conformance.rs`, hợp đồng `packages/contracts`, `rust-wasm-v1`. Ánh xạ sang bộ vẽ trong `lcd/dom-canvas-adapter.mjs`; ánh xạ nằm trong tệp riêng `lcd/view-frames.mjs`; bỏ đoạn tách chuỗi của `SetupMenu` và `MatrixEdit`.
- **T2.2** Trích glyph còn thiếu từ ảnh chính hãng bằng `extract-lcd-assets.py`: `ħ ε λ α γ τ Φ Z J W ∞` và chỉ số dưới cho menu `CONST`; `ʳ ᵍ ⁻¹` và chữ đậm cho `OPTN`. Vẽ menu 2 và 3 cột.
- **T2.3** `SETUP`: bỏ mũi tên thừa trên thanh chỉ báo, trang 4 đúng thứ tự `1:Language`, `2:Contrast` (sách hướng dẫn không có MultiLine Font nên không hiện, dữ liệu vẫn giữ), 17 menu con, thêm `Contrast`, màn hình "Reset xong".
- **T2.4** `OPTN` của từng chế độ theo ảnh: tên đầy đủ (`Determinant`, `Transposition`…), thêm các trang còn thiếu, trang 2 của Statistics.
- **T2.5** `CONST` tách đủ 6 nhóm, chọn bằng `1–9, A–F, M, x`; `CONV` tách đủ 9 nhóm trên 3 trang; `RECALL` bảng 2 cột.
- **T2.6** `MENU` có ô đang chọn, di chuyển bằng 4 mũi tên, `=` để vào. Không đổi phím tắt.
- **T2.7** Màn hình đầu của 12 chế độ: nhãn góc dưới phải, `[Dec]` chỉ ở Base-N, `f(x)=`, các câu hỏi "Number of Rows?", "Degree?"…

## 5. M3 — Lưới nhập, form, kết quả

- **T3.1** `CALC`, `SOLVE`: giữ biểu thức ở trên, thanh đen `x =…` ở dưới, kết quả `x=`, `L-R=`.
- **T3.2** Lưới và kết quả Matrix, Vector dạng ngoặc; bỏ chữ `[[7,10],[15,22]]`.
- **T3.3** Bảng Statistics hiện dữ liệu đã nhập; kết quả 1-Variable đủ 12 dòng như KB, thêm `Σx Σx² σ²x σx s²x sx`; kết quả hồi quy.
- **T3.4** Form và kết quả Distribution; chọn List hoặc Variable; bảng List.
- **T3.5** Table: `f(x)=`, `g(x)=`, Range, bảng 3 cột.
- **T3.6** Equation: lưới 2–4 ẩn có cuộn ngang, đa thức bậc 2–4, từng nghiệm, cực trị dạng phân số và căn (engine đang trả số thập phân). Mũi tên trái, phải di chuyển trong lưới.
- **T3.7** Inequality: chọn dấu, lưới bậc 2–4, nghiệm, cuộn nghiệm dài.
- **T3.8** Ratio: lưới và kết quả.
- **T3.9** Base-N có nhãn hệ, nhị phân 32 bit hai dòng; Verify ghi `True`/`False`; Complex dạng phân số và cực.

## 6. M4 — Ký hiệu toán 2D

- **T4.1** Nút tích phân, đạo hàm, tổng, tích trong `lcd/linear-math2d.mjs` và `lcd/math2d-layout.mjs`; con trỏ vào đúng ô.
- **T4.2** `log_a`, `∛`, căn bậc n (chuỗi riêng trong engine), `10^■` chữ nhỏ, `𝑒^■` nghiêng.
- **T4.3** `sin⁻¹ cos⁻¹ tan⁻¹`, `×10` nhỏ, `P` `C` đậm, `𝑥 𝑦 𝑧 𝑒` nghiêng, dấu âm ngắn, `°`.
- **T4.4** Kết quả dài có cuộn ngang và mũi tên; `r=5,θ=…` không có dấu cách thừa.
- **T4.5** LineI: con trỏ gạch dưới, `√(` và `∛(` có dấu căn.
- **T4.6** `÷R`, `M+` hiện trong biểu thức, tiền tố kỹ thuật đậm ở kết quả.
- **T4.7** Áp dụng cho Classic và Math2D; sửa số mũ đè `×10` và cắt mép phải.

## 7. M5 — Phím và phép toán còn thiếu

- **T5.1** `°′″`: lần bấm 1, 2, 3 ra `°`, `′`, `″`; bấm sau kết quả thì đổi thập phân ⇔ độ phút giây; phép tính có độ phút giây trả kết quả cùng dạng.
- **T5.2** Số tuần hoàn: khuôn nhập ở `ALPHA` `√`. Sửa vị trí trong `keymap.json` theo ảnh chính hãng, **giữ** `NEEDS_HARDWARE_CHECK`, bỏ `ALPHA` `x²`.
- **T5.3** Đa câu lệnh dừng sau từng câu, `Disp` chỉ sáng ở đó.
- **T5.4** `=` sau kết quả `CALC` thì hỏi lại giá trị; cho `CALC`, `M+`, `M−` chạy trong Complex.
- **T5.5** Gọi `Σx`, `x̄`, `σx`, `x̂`, `ŷ`, `P(`, `Q(`, `R(`, `▸t` trong biểu thức Statistics.
- **T5.6** Tách nhóm chữ số cho cả số nguyên.
- **T5.7** Menu tiếng Việt khi chọn `Tiếng Việt`. **Tạm hoãn** theo yêu cầu của chủ dự án.
- **T5.8** `ENG←` lần bấm đầu dịch ngay: `123` → `0.123×10³`; khi Engineer Symbol bật, `ENG` lần đầu cũng dịch ngay: `1.024𝐌` → `1024𝐤`. Làm cùng M1 vì đã có nguồn: ảnh của chủ dự án và PDF tr. 40–42.

## 8. M6 — Engine dự phòng và nghiệm thu

- **T6.1** `js-preview-v1` báo "không hỗ trợ" cho phím nó không làm được, thay vì bỏ qua rồi trả số sai.
- **T6.2** Chạy toàn bộ cổng, viết báo cáo tổng kết, cập nhật live preview.

## 9. Điều kiện xong của mỗi mốc

1. Mọi kiểm tra của mốc đạt; số kiểm tra đạt của mốc khác không giảm.
2. `npm run test:ssot`, `test:conformance:validate`, `cargo clippy`, `cargo test --workspace` đạt.
3. 225 ca conformance và 36 ca golden đạt. Ca nào đổi vì hành vi cũ sai thì ghi rõ nguồn trong commit.
4. `test:ui:lcd` đạt, 0 pixel lệch ở 194 màn hình cũ.
5. WASM dưới 300 KB gzip (nâng từ 250 KB theo quyết định của chủ dự án). PLAN-007 đã đưa ngân sách về 250 KB.

## 10. Rủi ro

| Rủi ro | Cách xử lý |
| --- | --- |
| Đổi mã tiền tố kỹ thuật, hỗn số làm hỏng ca cũ | Làm trong M1, chạy đủ conformance và golden trước khi sang M2 |
| Chuỗi phím tôi chọn cho một ảnh có thể khác thao tác lúc chụp | Kiểm tra cho phép nhiều chuỗi phím; sửa chuỗi phải kèm lý do trong commit, không nới ngưỡng pixel |
| Ký hiệu không có ảnh mẫu (`x̂`, `ŷ`, kết quả hồi quy) | Ghép từ glyph đã trích, ghi `NEEDS_HARDWARE_CHECK` |
| `x²` ngay sau phân số hoặc hỗn số đang áp vào mẫu số (`(2)/(3)²` = 2/9), cả phép tính lẫn màn hình; chưa có nguồn cho máy thật | Giữ nguyên tới khi có kết quả máy thật |
| Phần nguyên âm trong khuôn hỗn số được hiểu là −(2⅓); chưa có nguồn | Ghi `NEEDS_HARDWARE_CHECK`, kiểm khi có máy thật |
| WASM vượt ngân sách | Đo sau T2.1; nhãn dùng chung một bảng |
