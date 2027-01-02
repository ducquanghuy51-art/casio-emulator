# REV-008: Rà soát ký hiệu LCD & phép toán — phần thiếu, sai, không hoạt động

- **Mã tài liệu:** `REV-008` · **Ngày:** `2027-01-02` · **Commit được rà:** `be95999`
- **Kế hoạch tham chiếu:** [`PLAN-005`](../plans/PLAN-005-2027-01-02-pixel-exact-lcd-implementation.md) (LCD), [`PLAN-001`](../plans/PLAN-001-2026-12-31-backend-engine-implementation.md) (backend)
- **Phạm vi:** báo cáo, **chưa sửa lỗi nào**.
- **Kế hoạch sửa và tiến độ:** [`PLAN-006`](../plans/PLAN-006-2027-01-02-lcd-symbols-and-operations-fix.md)
- **Kết luận:** **CHƯA ĐẠT.** Lõi tính toán phần lớn đúng, nhưng LCD mặc định (Pixel-Exact, và OLED dùng chung bộ vẽ) bỏ trống 33/40 loại màn hình. Ngoài ra có 4 thao tác trả giá trị sai mà không báo lỗi (A2) và nhiều phím chưa dùng được (mục 3).

## 1. Cách đo

Bấm phím thật qua `rust-wasm-v1`, rồi đưa nguyên khung hình đó vào bộ vẽ Pixel-Exact và ghi lại mọi ký tự không có trong font.

- 109 chức năng phím (50 phím, lớp thường / `SHIFT` / `ALPHA`, theo `keymap.json`).
- Khoảng 100 phép tính có đáp số biết trước; 101 màn hình thuộc 12 chế độ.
- Đủ 47 hằng số `CONST` và 40 phép đổi `CONV`.
- LCD Classic và Math2D: 20 màn hình mỗi loại, chụp trong Chromium.

**Vì sao các cổng cũ vẫn PASS:** cổng `L1–L5` trong [`REV-007`](REV-007-2027-01-02-pixel-exact-lcd-audit.md) so ảnh bằng khung hình **viết tay**, không phải khung hình engine gửi ra. Kết quả "194/194" chứng minh bộ vẽ *vẽ được*, không chứng minh ứng dụng *có hiện*. Chỉ `L6a` (17 màn hình) dùng đúng định dạng của engine.

## 2. Mức A — Nghiêm trọng

### A1. Pixel-Exact / OLED: 33/40 loại màn hình chỉ hiện chữ `[DEC]`

Bộ vẽ không nhận tên màn hình của engine nên rơi vào nhánh mặc định. Phím vẫn có tác dụng, người dùng chỉ không thấy gì.

| Nhóm | Màn hình không hiện |
| --- | --- |
| Menu | `OPTN` ở mọi chế độ và menu con (Hyperbolic, Angle Unit, Engineer Symbol), menu con của `SETUP`, `RESET`, `CONST`, `CONV`, `RECALL` |
| Matrix / Vector | Chọn biến, chọn cỡ, lưới nhập |
| Statistics / Distribution | Chọn loại, form tham số, danh sách, **kết quả thống kê và hồi quy** |
| Table | Nhập `f(x)`, `g(x)`, Range, **bảng kết quả** |
| Equation / Inequality / Ratio | Chọn loại, lưới hệ số, **nghiệm** |
| `SOLVE` | **Kết quả** |

Ba màn hình hiện sai: `CALC` và `SOLVE` chỉ hiện số đang nhập, mất biểu thức và tên biến; bảng Statistics luôn trống dù đã nhập dữ liệu.

Chỉ 4 loại hiện đúng: `MENU`, trang `SETUP`, màn hình tính toán, màn hình báo lỗi.

### A2. Trả giá trị sai mà không báo lỗi

| Thao tác | Kết quả hiện tại | Đúng theo KB |
| --- | --- | --- |
| `3+4` `STO` `A` (không bấm `=`) | Lưu **Ans cũ** vào `A` | `A = 7` (`memory-and-variables.md`) |
| `SHIFT` + phân số, nhập `2 1 3` | Ra số `213` | `7/3` |
| `5` + `OPTN` › `M` (mêga) hoặc `E` (êxa) khi Engineer Symbol = Off | Ra `0` (hiểu là biến `M`, `E`) | `5×10⁶`, `5×10¹⁸` |
| `2` `ALPHA` `M` khi Engineer Symbol = On và `M = 5` | Ra `2M` (2 mêga) | `10` |

Hai dòng cuối có chung nguyên nhân: tiền tố kỹ thuật và biến dùng cùng một ký tự.

## 3. Mức B — Phím hoặc phép toán không dùng được

| Ký hiệu | Tình trạng |
| --- | --- |
| Hỗn số `SHIFT` `■/□` | Chỉ chèn dấu cách; `2␣1/3` báo `Syntax ERROR`. Kết quả dạng hỗn số thì hiện đúng |
| Độ phút giây `°′″` | Phím luôn chèn `°`, không có phím nào ra `′` `″`. `2°30′` báo `Syntax ERROR`. Không đổi được kết quả `2.5` → `2°30′0″` |
| Số tuần hoàn | Vỏ máy in ở `ALPHA` `√` nhưng phím đó không có tác dụng. Engine (theo `keymap.json`) đặt ở `ALPHA` `x²`. Ghi chú ảnh chính hãng trong `keycaps-matrix.json` xác nhận vị trí **trên √**, nên `keymap.json` cần rà lại |
| Đa câu lệnh `:` | Chỉ hiện kết quả cuối, không dừng ở từng câu |
| Bấm `=` lần nữa sau kết quả `CALC` | Không hỏi lại giá trị biến như KB ghi; với `y=x²` còn báo `Syntax ERROR`. Lần tính đầu vẫn đúng *(đã đính chính: bản đầu ghi nhầm là `CALC` với phép gán bị lỗi)* |
| `CALC`, `M+`, `M−` trong Complex | Không có tác dụng; KB ghi là hỗ trợ |
| Mũi tên và `=` trong `MENU` | Không di chuyển, không chọn được; chỉ dùng được phím tắt `1–9, A–C` |
| `SETUP` › Digit Separator | Chỉ áp dụng cho số thập phân; số nguyên `1234568` không tách nhóm |
| `SETUP` › Language: Tiếng Việt | Menu vẫn là tiếng Anh. *Tạm hoãn theo yêu cầu của chủ dự án.* |
| `OPTN` Statistics trang 2 | Lặp lại trang 1. **Không có** `Σx Σx² Σy Σxy…`, `x̄ σx sx…` để gọi trong biểu thức, `x̂ ŷ`, và `P( Q( R( ▶t` |
| Bảng 1-Variable | Thiếu `Σx, Σx², σ²x, σx, s²x, sx` |

**Đã xác nhận là lỗi (2027-01-02):** lần bấm `SHIFT` `ENG` (`←`) đầu tiên ra `123×10⁰`; máy thật ra `0.123×10³` (ảnh của chủ dự án, `31-result-lineio-eng-left-123.png`, khớp PDF tr. 40).

**Phát hiện thêm khi làm M1**, đã sửa trong `PLAN-006`: `2⌟1⌟3` ở LineI ra `2/3` thay vì `7/3`; `STO` `M+` cộng dồn vào `M` thay vì ghi đè; `STO` không nhận phím `x`; `RECALL` một biến rồi `STO` sang biến khác thì lưu `Ans`, không phải giá trị đang hiện.

## 4. Mức C — Tính đúng nhưng ký hiệu hiện sai (Pixel-Exact / OLED)

| Ký hiệu trên máy | LCD đang hiện |
| --- | --- |
| `∫` | `integrate(x²,0,1)` |
| `d/dx` | `diff(x²,3)` |
| `Σ` | `sum(x,1,5)` |
| `∏` | `prod(x,1,5)` |
| `log₂(8)` | `log base(2,8)` (mất dấu `_`) |
| `∛8` | ` (8)` (**mất hẳn dấu căn**) |
| `⁴√16` | `(16)` mũ `1/4` |
| `√` ở chế độ LineI | ` (2)` (**mất hẳn dấu căn**) |
| `sin⁻¹ cos⁻¹ tan⁻¹ sinh⁻¹ cosh⁻¹ tanh⁻¹` | `asin acos atan asinh acosh atanh` |
| `×10` khi nhập | `1.5E3` |
| Hằng số, ví dụ `h` | `CONST(h)` |
| Đổi đơn vị, ví dụ `in▸cm` | `CONV(in>cm)` |
| Ma trận, vectơ kết quả | Chữ một dòng `[[7,10],[15,22]]` |
| Nhãn `[Dec] [Hex] [Bin] [Oct]` | Không hiện trong Base-N |
| Nhãn `Verify`, `Matrix`… khi màn hình trống | Không hiện |

**Kết quả dài quá 17 ký tự bị cắt**, không có mũi tên cuộn: `Pol`, `Rec`, số phức dài, ma trận 3×3, số BIN 32 bit.

**Ký tự thiếu trong font chính:** `√ ∛ ∫ Σ ∏ ⁻ ¹ _ J W Z ħ ε Φ α λ γ τ ∞`.
Hệ quả: 13/47 hằng số và 6/40 phép đổi hiện thiếu chữ (ví dụ `ħ`, `ε0`, `Φ0`, `J▸cal`, `hp▸kW`).

## 5. 17 chỉ báo trên cùng

| Tình trạng | Chỉ báo |
| --- | --- |
| Hoạt động (14) | `S` `A` `M` `STO` `√` `D` `R` `G` `FIX` `SCI` `E` `i` `∠` `▲▼` |
| Sai ngữ cảnh (1) | `Disp`: bật ở `SOLVE`, Equation, Table, Statistics; **không** bật ở đa câu lệnh, là nơi duy nhất nó cần bật |
| Hoạt động một phần (1) | `◀▶`: có ở dòng nhập, không có ở dòng kết quả |
| Không hiện (1) | `VERIFY`: máy thật không có điện cực này mà hiện chữ ở góc dưới phải (`DES-005`); chữ đó hiện cũng chưa được vẽ |

## 6. LCD Classic và Math2D

- Hiện được nội dung của **các menu và màn hình** ở mục A1 dưới dạng danh sách chữ, không giống bố cục máy thật.
- Không có ký hiệu 2D cho `∫ d/dx Σ ∏ log_a ∛ ⁿ√`. Classic cũng không xếp phân số, căn, lũy thừa.
- Math2D: không xếp phân số khi tử hoặc mẫu có căn (`(3+2√2)/6`); số mũ đè lên `×10`; kết quả từ khoảng 12 ký tự bị cắt mép phải.

## 7. Engine dự phòng `js-preview-v1` (dùng khi WASM bị chặn)

- **Không có:** `∫ d/dx Σ ∏ ∛ ⁿ√ 10^■ log x⁻¹ ! nPr nCr % π ×10^x °′″ ENG Pol Rec Rnd Ran# STO M+ OPTN CONST CONV CALC SOLVE RECALL`.
- **Bỏ qua cả lớp `ALPHA`:** không có biến `A–F, y, z, M`; `ALPHA` `sin` ra `sin(`.
- **Sai không báo:** `log₂ 8` ra `1.447158031` (tính `log 28`), `1×10³` ra `13`, `5!` ra `5`, `5P2` ra `52`.

## 8. Hoạt động đúng

- **Cơ bản:** `+ − × ÷ (−)`, phân số, `√ x² x³ x^■ x⁻¹ 10^■ e^■ % ! nPr nCr Abs`.
- **Hàm:** `ln log log_a sin cos tan`, hàm ngược, 6 hàm hyperbolic, `∫ d/dx Σ ∏`, `GCD LCM Int Intg ÷R Pol Rec Rnd Ran# RanInt# FACT`.
- **Giá trị:** `π e Ans PreAns`, biến, `M+ M−`; 47/47 hằng số và 40/40 phép đổi ra đúng số.
- **Thao tác:** `S⇔D`, hỗn số ⇔ phân số, `≈`, `INS`, `UNDO`, lịch sử; kết quả của `CALC` (biểu thức thường) và `SOLVE`.
- **Chế độ:** Complex, Base-N, Matrix, Vector, Verify, Equation, Inequality, Ratio, Table, Distribution (Normal PD) ra đáp số đúng ở các ca đã thử.

## 9. Tồn đọng và thứ tự sửa đề xuất

1. **A1** — nối 33 màn hình của engine vào bộ vẽ; thêm cổng kiểm tra bằng khung hình engine thật cho cả 40 loại.
2. **A2** — `STO` phải tính biểu thức trước khi lưu; hỗn số; tách tiền tố kỹ thuật khỏi biến.
3. **Mục 4** — ký hiệu 2D `∫ d/dx Σ ∏ log_a ∛ ⁿ√`, tên hàm ngược, `×10`, bổ sung glyph, cuộn kết quả dài.
4. **Mục 3** — `°′″`, số tuần hoàn, đa câu lệnh và `Disp`, biến thống kê, điều hướng `MENU`.
5. **Mục 7** — engine dự phòng phải báo không hỗ trợ thay vì trả số sai.

**Chưa rà:** đối chiếu với máy thật; từng loại phân phối, hồi quy và thống kê với số liệu lớn; bố cục pixel của các màn hình ở mục A1, vì hiện chúng chưa được vẽ.
