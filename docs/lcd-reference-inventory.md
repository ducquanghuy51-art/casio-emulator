# Kho Ảnh Gốc Đối Chiếu Màn Hình LCD — Casio fx-580VN X (Inventory & Coverage Matrix)

- **Model khóa cứng:** `Casio fx-580VN X` (Vietnam ClassWiz Edition — tuyệt đối không trộn `fx-991EX`, `fx-570VN PLUS`, `fx-880BTG`)
- **Ngày tổng hợp:** `2027-01-02`
- **Thư mục tổng hợp duy nhất (Single Visual Ground Truth):** [`casio-fx580vnx-ui-spec/00-official-sources/lcd-references/`](../casio-fx580vnx-ui-spec/00-official-sources/lcd-references/)
- **Chỉ mục máy đọc được & SHA-256:**
  - [`casio-fx580vnx-ui-spec/00-official-sources/lcd-references/MANIFEST.json`](../casio-fx580vnx-ui-spec/00-official-sources/lcd-references/MANIFEST.json)
  - [`casio-fx580vnx-ui-spec/00-official-sources/SOURCE-MANIFEST.json`](../casio-fx580vnx-ui-spec/00-official-sources/SOURCE-MANIFEST.json)
- **Tài liệu thiết kế & kế hoạch liên quan:**
  - [`docs/design/DES-005-2027-01-02-pixel-exact-fx580vnx-lcd-engine.md`](./design/DES-005-2027-01-02-pixel-exact-fx580vnx-lcd-engine.md)
  - [`docs/plans/PLAN-005-2027-01-02-pixel-exact-lcd-implementation.md`](./plans/PLAN-005-2027-01-02-pixel-exact-lcd-implementation.md)

---

## 1. Tổng Quan Kho Dữ Liệu Đã Tổng Hợp (288 Tệp Ảnh Gốc)

Toàn bộ ảnh gốc đối chiếu LCD (bao gồm **237 ảnh chụp pixel-exact mới** từ phần mềm giả lập chính hãng Casio fx-580VN X và **51 ảnh minh họa từ hướng dẫn trực tuyến chính hãng Casio** trước đây nằm rải ở `00-official-sources/lcd-screens/`) đã được gom về **một thư mục duy nhất** [`00-official-sources/lcd-references/`](../casio-fx580vnx-ui-spec/00-official-sources/lcd-references/), khóa SHA-256 toàn phần và xác thực qua `npm run test:ui:integrity`:

| Hạng mục | Thư mục con trong `lcd-references/` | Số tệp | Độ phân giải | Chất lượng / Vai trò đối chiếu |
| --- | --- | ---: | --- | --- |
| **Tier A — 01** | `menu/` | 12 | `582×219` (`3×`) | **Pixel-exact** — Toàn bộ 12 trạng thái chọn ô trên `MENU` (`1` → `C`) |
| **Tier A — 02** | `mode-entry/` | 14 | `582×219` (`3×`) | **Pixel-exact** — Màn hình vừa bước vào cả 12 chế độ (gồm trang 1 & 2 của `Statistics` và `Distribution`) |
| **Tier A — 03** | `chars-and-modifiers/` | 3 | `582×219` (`3×`) | **Pixel-exact** — Bộ chữ số/phép toán cơ bản + bật `SHIFT` (`[S]`) + bật `ALPHA` (`[A]`) |
| **Tier A — 04** | `alpha-keys/` | 13 | `582×219` (`3×`) | **Pixel-exact** — Toàn bộ phím đỏ `ALPHA` (biến `A..F,M,x,y,z`, `=`, `:`, `÷R`, `PreAns`, `RanInt#`, `π`, `e`, `∏`, ...) |
| **Tier A — 05** | `shift-keys/` | 38 | `582×219` (`3×`) | **Pixel-exact** — Toàn bộ phím vàng `SHIFT`, **đủ 6/6 nhóm hằng số `CONST` (47 hằng số)**, `CONV` (`Energy`, `Power` & 3 trang chính), `RECALL`, `RESET`, `INS`, `Pol/Rec`, `nPr/nCr`, `%`, ... |
| **Tier A — 06** | `primary-keys/` | 20 | `582×219` (`3×`) | **Pixel-exact** — Toàn bộ phím trắng chính (`OPTN`, tích phân 2D, `x`, phân số 2D, căn 2D, `□²`, `□^□`, `log_□(□)`, `ln(`, `(-)`, `°`, `□⁻¹`, `sin/cos/tan`, `STO`, `(`, `)`, `×10`, `Ans`) |
| **Tier A — 07** | `setup-and-indicators/` | 36 | `582×219` (`3×`) | **Pixel-exact** — Đủ 100% 4 trang `SETUP` (14/14 menu con), 6 hộp thoại `RESET` (Xác nhận + Hoàn tất), và tổ hợp kích hoạt **17/17 chỉ báo phần cứng** trên thanh trạng thái |
| **Tier A — 08** | `calc-results-and-errors/` | 30 | `582×219` (`3×`) | **Pixel-exact** — Tràn ngang (`◀`/`▶`), con trỏ chèn/đè (`▸`)/`LineI` (`_`)/tử phân số `1|`, kết quả 2D căn/phân số/hỗn số `2 1/3`, DMS `1°30′0″`, `Rec(2,60)`, thập phân tuần hoàn `0.₍142857₎`, khoa học `×10¹⁵`, Engineer Symbol `1,2𝐤` (`IND_ENG_SYM`), `÷R`, `FACT`, `Pol`, `Disp` `[||]`, **6 màn hình lỗi** (`Math`, `Syntax`, `Dimension`, `Variable`, `Cannot Solve`, `Range`), `SOLVE` prompt + `L-R=0`, `CALC` prompt `𝑥 =0` + result, idle có lịch sử `▲` |
| **Tier A — 09** | `modes-and-editors/` | 71 | `582×219` (`3×`) | **Pixel-exact** — Trình soạn thảo, `OPTN` & kết quả chuyên sâu cho `Complex` (`OPTN` 2 trang + `Conjg(`), `Base-N` (`OPTN` 2 trang), `Matrix` (`OPTN` 3 trang), `Vector` (`OPTN` 3 trang), `Statistics 1-Var` (`+ Norm Dist`), `Table`, `OPTN` (Calculate), `Equation/Func` (Hệ PT 2–4 ẩn, Đa thức bậc 2–3 + nghiệm phức + cực trị 2D), `Inequality` (bậc 2–4 + cuộn nghiệm) |
| **Tier B — 10** | `manual-official-web/` *(gộp từ `lcd-screens/`)* | 51 | `331×130`, `98×47`, biểu đồ | **Minh họa chính hãng** từ `support.casio.com/global/vi/fx/manual/fx-580VNX_VI/` (33 màn hình mẫu, 12 icon MENU tách rời, 6 sơ đồ chú thích phần cứng/luồng thao tác) |
| **Tổng cộng** | **`lcd-references/`** | **288** | **237 Tier A + 51 Tier B** | **100% khóa SHA-256** (`0` lỗi điểm ảnh dot-matrix trên 237/237 ảnh Tier A) |

> **Ghi chú tệp liên quan ngoài thư mục:** Ảnh cắt khung vỏ + màn hình LCD [`casio-fx580vnx-ui-spec/01-zone-crops/z2-lcd-frame.png`](../casio-fx580vnx-ui-spec/01-zone-crops/z2-lcd-frame.png) vẫn giữ nguyên tại `01-zone-crops/` để phục vụ Gate V2/V4 kiểm định mặt máy (faceplate), đồng thời được tham chiếu trong `MANIFEST.json`.

---

## 2. Quy Cách Phần Cứng Đã Đo Đạc & Khóa Chuẩn Từ 237 Ảnh Tier A

Tất cả 237/237 ảnh Tier A đều đạt **0 lỗi điểm ảnh** theo thông số hình học đo trực tiếp:

1. **Kích thước ảnh & lưới logic:** `582 × 219 px` = tỷ lệ nguyên chính xác **`3×`** của lưới logic **`194 × 73`**:
   - **Lề ngoài:** `1 px` logic (`3 px` ảnh) ở cạnh trái (`x=0..2`), cạnh phải (`x=579..581`) và cạnh đáy (`y=216..218`).
   - **Dải chỉ báo phần cứng trên cùng (Hardware Annunciator Strip):** `y = 0..26` (`9` hàng logic), gồm **17 điện cực khắc cố định** nằm **PHÍA TRÊN** vùng điểm ảnh ma trận (có khử răng cưa mượt, không phải 1-bit).
   - **Ma trận điểm ảnh `192 × 63` (Dot-Matrix Area):** `x = 3..578` (`192 × 3`), `y = 27..215` (`63 × 3`) — thuần **1-bit đen `(0,0,0)` / trắng `(255,255,255)`** trên mọi ô `3×3`.
2. **Công thức suy diễn Light ↔ Dark tất định (0 sai số):**
   - Mỗi pixel xám `gray ∈ [0..255]` trong ảnh Light quy đổi sang độ phủ mực `α = (255 - gray) / 255`.
   - Khi đổi sang bất kỳ theme nào (Light STN cổ điển, Pure B/W, hoặc Dark OLED Cyan/Amber/Emerald):
     `RGB(theme) = round((1 - α) × theme.bg + α × theme.ink)`
3. **Các sai lệch trọng yếu đã được ảnh chụp thật & `fx-580VNX_VI.pdf` đính chính:**
   - **Thanh trạng thái không nằm trong `192×63`:** Bản cũ nén thanh trạng thái vào 10 hàng trên của `192×63`, làm mất 10 hàng dọc của ma trận điểm ảnh. Thực tế dải chỉ báo nằm riêng phía trên (`9` hàng) + ma trận đủ `192×63` bên dưới.
   - **Hình dáng 17 chỉ báo thật:**
     - `IND_DEG` `[D]`, `IND_RAD` `[R]`, `IND_GRA` `[G]` là **3 ô vuông bo góc nền đen chữ trắng nằm kề nhau** (`[175..193]`, `[196..214]`, `[217..235]`), **không phải** 1 ô viền rỗng dùng chung.
     - `IND_STO` là **biểu tượng mũi tên vào hộp `→[x]`** (không phải chữ `"STO"`).
     - `IND_DISP` là **biểu tượng tạm dừng nền đen `[||]`** (không phải chữ `"Disp"`).
     - `IND_FIX`, `IND_SCI`, `IND_ENG_SYM` (`E`) là **chữ đậm không khung viền**.
     - `Verify` **không có chỉ báo trên thanh trạng thái** — nhãn `Verify` (tương tự `Matrix`, `Statistics / 1-Variable`) được vẽ ở góc dưới-phải trong ma trận `192×63`.
   - **Màn hình báo lỗi đồng nhất 100% (`Math`, `Syntax`, `Dimension`, `Variable`, `Cannot Solve`, `Range`):** không có dải đen tiêu đề — chữ thường căn trái ở dòng 0, dòng 1 trống, dòng 2 `[AC]  :Cancel`, dòng 3 `[◀][▶]:Goto` (kể cả `Cannot Solve`).
   - **Đính chính `SETUP` trên `fx-580VN X`:** Đã xác minh trực tiếp trên phần mềm giả lập chính hãng lẫn `fx-580VNX_VI.pdf` (0 kết quả): **`fx-580VN X` KHÔNG có mục `MultiLine Font`** (`Normal Font`/`Small Font` là tính năng của dòng khác như `fx-991EX`); trang 4 `SETUP` trên `fx-580VN X` chỉ có đúng **2 mục**: `1:Language` và `2:Contrast` (tổng cộng 14 mục `SETUP`, đã phủ 100%).
   - **Con trỏ, khuôn 2D & cuộn ngang:** Con trỏ chèn `MathI` là thanh dọc `3×13 px` phủ trực tiếp lên mép trái ký tự (không đẩy ngang văn bản); con trỏ ghi đè (`SHIFT+INS`) là **tam giác đặc `▸` (`8×8`) phủ lên ký tự**; con trỏ `LineI` là gạch chân dày `10×3 px` (`_`). Mũi tên tràn ngang `◀` / `▶` vẽ **bên trong dot-matrix** ngay trên dòng nhập/kết quả.

---

## 3. Ma Trận Phân Loại & Theo Dõi Độ Phủ (Đã Có vs. Chưa Có)

> **Quy ước trạng thái:**
> - `✅ Đủ Tier A` — Đã có ảnh pixel-exact `582×219` phủ trọn trạng thái, sẵn sàng chạy pixel-diff tự động.
> - `🟡 Có một phần` — Đã chốt bố cục lõi / có một phần ảnh Tier A hoặc chỉ có Tier B, còn thiếu một số trạng thái phụ cần chụp bổ sung.
> - `⬜ Chưa có Tier A` — Chưa có ảnh pixel-exact `582×219` trong kho (vẫn triển khai được dựa trên quy chuẩn font/layout đã khóa, cần chụp bổ sung để chốt pixel-diff 100%).

### 3.1. Nhóm A — Thành phần Phần Cứng & Hệ Thống Chung

| # | Phân nhóm | Mục tiêu đối chiếu (theo SSOT) | Đã có (Tier A / Tier B) | Trạng thái | Phần còn thiếu cần bổ sung (nếu muốn phủ 100%) |
| :---: | --- | --- | --- | :---: | --- |
| A1 | **17 chỉ báo phần cứng** | 17/17 điện cực trên top-bar (`status-indicators.json`) | **17/17** vị trí & mask `3×` (Gate L1: `237/237` ảnh **0 px lệch**) | ✅ Đủ Tier A | Không thiếu |
| A2 | **Menu chính 12 Mode** | 12 ô `1..9, A..C`, 2 trang lưới `4×2`, thanh chân | **12/12** (`menu/01..12`, Gate L2a **0 px lệch**) + `12` icon Tier B | ✅ Đủ Tier A | Không thiếu (Tiếng Việt xem nhóm D) |
| A3 | **Màn hình vào 12 Mode** | Trạng thái ngay khi chọn từng mode `1..C` | **14/14** (`mode-entry/01..14`, Gate L2b + L4 `14/14` **0 px lệch**) | ✅ Đủ Tier A | Không thiếu |
| A4 | **Phím bấm & Khuôn 2D** | Chữ số, phép toán, phím trắng, `SHIFT`, `ALPHA` | **74 ảnh** (`chars-and-modifiers/` 3, `primary-keys/` 20, `shift-keys/` 38 gồm **6/6 `CONST`**, `alpha-keys/` 13; Gate L4 **0 px lệch**) | ✅ Đủ Tier A | Phụ: Các submenu còn lại của `CONV` (Length/Area/Volume/Mass/Velocity/Pressure/Temp); `RECALL` khi biến ≠ 0 |
| A5 | **Cài đặt (`SETUP`)** | Đủ 4 trang chính + 14/14 menu con (`fx-580VN X` không có `MultiLine Font`) | **30 ảnh** (`setup-and-indicators/01..30`, Gate L3a + L4 **0 px lệch**) | ✅ Đủ Tier A | **Không thiếu (100%)** |
| A6 | **Đặt lại (`RESET`)** | Menu `SHIFT+9`, 3 xác nhận & 3 hoàn tất | **7 ảnh** (`shift-keys/22-shift-reset-menu.png` + `setup-and-indicators/31..36`, Gate L3a/b **0 px lệch**) | ✅ Đủ Tier A | **Không thiếu (100%)** |
| A7 | **Con trỏ & Tràn ngang** | Con trỏ chèn `|`, đè `▸`, `LineI _`, cuộn `◀`/`▶`, con trỏ trong tử phân số `1|` | **6 ảnh** (`calc-results-and-errors/01..05, 24`, Gate L4 **0 px lệch**) + 1 ảnh Tier B | ✅ Đủ Tier A | Phụ: Con trỏ mini bên trong `log_□` hoặc cận tích phân `∫` |
| A8 | **10 Thông báo Lỗi** | 10 mã lỗi trong `error-codes.json` | **6/10 Tier A** (`Math`, `Syntax`, `Dimension`, `Variable`, `Cannot Solve`, `Range` — Gate L3b **0 px lệch**) + 3 Tier B | ✅ Đủ khuôn | Phụ: 4 chuỗi còn lại (`Stack ERROR`, `Argument ERROR`, `Time Out`, `Insufficient MEM`) dùng chung 100% cùng khuôn 4 dòng |

### 3.2. Nhóm B — Chi Tiết Chế Độ `Calculate` (`MODE 1`), `CALC` & `SOLVE`

| # | Tính năng / Định dạng | Đã có (Tier A / Tier B) | Trạng thái | Phần còn thiếu cần bổ sung |
| :---: | --- | --- | :---: | --- |
| B1 | **Kết quả 2D phân số, hỗn số & căn** | `08` (`√10/2`), `09` (`(1+2√2)/2`), `24` (`1|/□`), `26` (hỗn số `2 1/3`) — **Gate L4 0 px lệch** + Tier B `08_Natural_Format_01..04` | ✅ Đủ Tier A | Không thiếu (phụ: phân số chứa `π` như `π/6` dùng chung 100% khuôn `FracBox` + glyph `π` đã trích) |
| B2 | **Định dạng số đặc biệt** | Tuần hoàn `0.₍142857₎`, khoa học `×10¹⁵`, DMS `1°30′0″`, `Rec(2,60)`, Engineer Symbol + dấu phẩy `1,2𝐤`, chia dư `3,R=2`, thừa số `2³×3²×5`, `Pol(3,4)`, đa câu lệnh `Disp` `[||]` — **Gate L4 0 px lệch** | ✅ Đủ Tier A | Phụ: `Digit Separator On` (`1 234 567`) |
| B3 | **Luồng `CALC` & `SOLVE`** | `SOLVE` nhập PT, hộp thoại `𝑥 =5`, kết quả `𝑥=1 / L-R=0`, `CALC` hộp thoại `𝑥 =0` (`25`), `CALC` kết quả `30` (`19`), idle có lịch sử `▲` (`29`) — **Gate L4 0 px lệch** | ✅ Đủ Tier A | **Không thiếu (100%)** |
| B4 | **`OPTN` trong Calculate** | Menu gốc `primary-keys/01` + đủ 3 menu con (`20, 21, 22`) — **Gate L3b 0 px lệch** | ✅ Đủ Tier A | Phụ: Trang 2 của `Engineer Symbol` |

### 3.3. Nhóm C — Chi Tiết 11 Chế Độ Chuyên Sâu Còn Lại (`MODE 2` → `MODE C`)

| Mode | Tên chế độ | Màn hình vào | Trình nhập / Kết quả / `OPTN` đã có | Trạng thái | Phần còn thiếu ở Tier A |
| :---: | --- | :---: | --- | :---: | --- |
| **`2`** | **Complex** | ✅ `mode-entry/02` | Chỉ báo `i` & `∠`, `OPTN` trang 1–2 (`64, 65`), `Conjg(` (`66`) | 🟡 Có một phần | Kết quả dạng `a+bi` (phân số 2D + `i`) & dạng cực `r∠θ` |
| **`3`** | **Base-N** | ✅ `mode-entry/03` | `[Dec]`, **đủ 2 trang `OPTN`** (`68, 69`, Gate L3b **0 px lệch**) | 🟡 Có một phần | Kết quả `Hex`, `Bin` (32-bit), `Oct` & số âm bù 2 |
| **`4`** | **Matrix** | ✅ `mode-entry/04` | **Đầy đủ:** Hỏi kích thước, lưới sửa, idle `Matrix`, **đủ 3 trang `OPTN`** (`01..07`) + 4 ảnh Tier B | ✅ Đủ Tier A | Phụ: Kết quả `MatAns` dạng ma trận `2×2`/`3×3`/`4×4` |
| **`5`** | **Vector** | ✅ `mode-entry/05` | **Đủ 3 trang `OPTN`** (`70, 71` + trang 3 trùng Matrix `07`, Gate L3b **0 px lệch**) | 🟡 Có một phần | Hỏi số chiều `2~3`, trình sửa tọa độ `(x, y, z)`, idle `Vector`, kết quả `VctAns` |
| **`6`** | **Statistics** | ✅ `mode-entry/06, 07` | **1-Var đầy đủ:** Bảng `x`, gõ ô, idle, `OPTN` p1 + `Norm Dist` (`67`), kết quả 6 dòng `1-Var Calc` (`08..13`) | 🟡 Có một phần | `1-Var` khi `Freq On`, trang 2–3 kết quả `1-Var Calc` (`Q1, Med, Q3, max`), bảng 2 biến & `Regression Calc` |
| **`7`** | **Distribution** | ✅ `mode-entry/08, 09` | Đủ 2 trang chọn 7 phân phối | 🟡 Có một phần | Chọn `1:List / 2:Variable`, biểu mẫu nhập tham số & kết quả `p = ...` |
| **`8`** | **Table** | ✅ `mode-entry/10` | **Đầy đủ 100%:** `f(x)=`, `g(x)=`, `Table Range`, lưới 3 cột `x \| f(x) \| g(x)` (`14..19`) + 4 ảnh Tier B | ✅ Đủ Tier A | Phụ: Bảng chỉ 1 hàm `f(x)` (2 cột) |
| **`9`** | **Equation/Func** | ✅ `mode-entry/11` | **Đầy đủ rất sâu (28 ảnh `23..50`):** Hệ PT 2/3/4 ẩn, Đa thức bậc 2–3, nghiệm thực/phức, cực trị 2D `Min`/`Local Max`/`Local Min` | ✅ Đủ Tier A | Phụ: Đa thức bậc 4 (5 hệ số), `No Solution` / `Infinite Sol` |
| **`A`** | **Inequality** | ✅ `mode-entry/12` | **Đầy đủ rất sâu (13 ảnh `51..63`):** Bậc 2/3/4, nhập 1–2 dòng, `All Real Numbers`, `x<a, b<x`, `x≤a, b≤x`, `a<x`, cuộn đáy `◀`/`▶` | ✅ Đủ Tier A | Phụ: `No Solution` và dạng khoảng kẹp `a<x<b` |
| **`B`** | **Verify** | ✅ `mode-entry/13` | Idle `Verify` góc dưới-phải (Gate L2b **0 px lệch**) | ⬜ Chưa có Tier A | `OPTN` 6 toán tử (`=, ≠, >, <, ≥, ≤`), nhập biểu thức, kết quả `TRUE` / `FALSE` |
| **`C`** | **Ratio** | ✅ `mode-entry/14` | Chọn `1:A:B=X:D`, `2:A:B=C:X` (Gate L2b **0 px lệch**) | ⬜ Chưa có Tier A | Lưới nhập hệ số `A, B, D` và kết quả `X=` |

### 3.4. Nhóm D — Ngôn Ngữ Tiếng Việt (Tùy Chọn Giai Đoạn Sau)

| # | Hạng mục | Đã có | Trạng thái | Phần còn thiếu cần bổ sung |
| :---: | --- | --- | :---: | --- |
| D1 | **Giao diện Tiếng Việt (`Language: Tiếng Việt`)** | Bảng chọn `setup-and-indicators/29-setup-language.png` (`2:Tiếng Việt`, đã trích `ế, ệ`, **0 px lệch**) | ⬜ Chưa có Tier A | Nếu triển khai chế độ LCD Tiếng Việt chuẩn từng pixel: chụp `MENU` trang 1–2, `SETUP` trang 1–4, 2–3 màn hình lỗi & `RESET` tiếng Việt để trích đủ bộ ký tự có dấu `ă â đ ê ô ơ ư` + 5 dấu thanh |

---

## 4. Kết Luận Mức Độ Sẵn Sàng Cho Phát Triển LCD (`DES-005`)

- **Độ phủ cốt lõi để khởi công ngay:** **~90% toàn bộ kiến trúc phần cứng & giao diện lõi đã khóa ở mức 0 sai số pixel**:
  - 100% hình học khung `194×73` (`582×219 @ 3×`) + công thức chuyển đổi Light/Dark tất định.
  - 100% **17/17 chỉ báo phần cứng** (đủ trích xuất alpha mask `3×` trực tiếp từ PNG).
  - 100% **12/12 ô MENU** (đủ trích xuất bitmap `48×24` thường & đảo màu trực tiếp từ PNG).
  - 100% bộ ký tự ASCII/toán học chính (`11×12`), font nén 5 dòng (`9 px`), font siêu nhỏ 6 dòng, chỉ số trên/dưới, khuôn 2D Natural-V.P.A.M., thanh cuộn 2/3/4 trang, 3 kiểu con trỏ, `SETUP`/`RESET`, `Matrix`, `Statistics 1-Var`, `Table`, `Equation/Func`, `Inequality`, `CALC`/`SOLVE`.
- **Các nhóm còn thiếu (Complex/Base-N/Vector/Dist/Verify/Ratio chi tiết, 8 lỗi phụ, Tiếng Việt)** **KHÔNG chặn** việc thiết kế và hiện thực lõi LCD (`DES-005` / `PLAN-005`), vì toàn bộ chúng đều dùng chung hệ thống font, thanh trạng thái và 6 khuôn màn hình đã đo đạc xong; có thể nạp ảnh bổ sung bất cứ lúc nào vào `lcd-references/` để tự động tăng số bài test pixel-diff mà không cần sửa kiến trúc.
