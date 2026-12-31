# DES-001: Thiết kế Kiến trúc Backend Engine & Hệ thống Kiểm thử Nghiêm ngặt cho Casio fx-580VN X

- **Mã tài liệu:** `DES-001`
- **Ngày tạo:** `2026-12-31`
- **Trạng thái:** `PROPOSED` (Chờ triển khai theo kế hoạch đi kèm)
- **Kế hoạch thực thi bắt buộc đi kèm:** [`PLAN-001-2026-12-31-backend-engine-implementation.md`](../plans/PLAN-001-2026-12-31-backend-engine-implementation.md)
- **Nguồn sự thật duy nhất (SSOT):** [`casio-fx580vnx-kb/`](../../casio-fx580vnx-kb/README.md)
- **Phạm vi ưu tiên:** **100% Backend-First (Headless Core Engine + Strict Testing)** — tạm hoãn phát triển Frontend sản phẩm; chỉ cho phép công cụ kiểm thử tối giản (CLI REPL / trang debug thô) khi cần bấm thử xác nhận hành vi backend.

---

## 1. Mục tiêu Thiết kế & Ràng buộc Không thỏa hiệp

### 1.1 Mục tiêu cốt lõi
Xây dựng **lõi mô phỏng Casio fx-580VN X chạy hoàn toàn không giao diện (headless)**, đạt độ trung thực cấp phần cứng trên đủ **12 chế độ `MENU`**, **13 mức ưu tiên toán tử**, **4 loại ngăn xếp**, **10 mã lỗi**, **47 hằng số CODATA 2014**, **40 phép đổi đơn vị NIST SP 811**, và **50 phím vật lý (5 lớp chức năng)**, đồng thời đi kèm **hệ thống kiểm thử 6 tầng nghiêm ngặt** bảo đảm mọi thay đổi đều có thể kiểm chứng tự động.

### 1.2 Các nguyên tắc bất biến (Non-Negotiable Invariants)
1. **Zero UI / DOM Coupling:** Toàn bộ gói `@casio/core` chạy thuần trên Node.js (ESM) và sau này có thể chạy trong trình duyệt/WebWorker mà không import `window`, `document`, React, hay bất kỳ framework UI nào.
2. **100% SSOT-Driven Data:** Không hardcode bảng phím, 12 chế độ, `SETUP`, `OPTN`, 47 hằng số, 40 đơn vị, 10 mã lỗi hay 17 chỉ báo LCD. Toàn bộ được nạp và kiểm chứng trực tiếp từ [`casio-fx580vnx-kb/02-core-data/`](../../casio-fx580vnx-kb/02-core-data/).
3. **Cấm dùng trực tiếp `IEEE-754 float64` cho kết quả & làm tròn:** Mọi phép tính số thực phải chạy trên số học thập phân độ chính xác cao (`Decimal15`: tính nội bộ **15 chữ số có nghĩa**, dùng 5–10 chữ số bảo vệ trung gian, làm tròn chuẩn `ROUND_HALF_UP`, miền `±1×10⁻⁹⁹ .. ±9.999999999×10⁹⁹`, underflow về `0`, overflow ném `Math ERROR`).
4. **Cấm rò rỉ `NaN`, `Infinity`, `-0`, hoặc ngoại lệ JS chưa bắt:** Mọi lỗi hợp lệ đều phải ánh xạ về đúng 1 trong 10 `CasioErrorCode` kèm vị trí token lỗi (`errorSpan`) để phục vụ phím `[◀]`/`[▶]`.
5. **Tính tất định tuyệt đối (Deterministic Execution):** Mọi lệnh ngẫu nhiên (`Ran#`, `RanInt#`) phải hỗ trợ tiêm `seed` từ ngoài khi chạy kiểm thử.
6. **Tạm hoãn Frontend:** Không khởi tạo ứng dụng frontend đầy đủ (Next.js/React/Flutter/CSS hoàn chỉnh) cho đến khi Backend vượt qua **100%** các cổng kiểm thử trong Mục 6.

---

## 2. Lựa chọn Công nghệ & Cấu trúc Mã nguồn Backend

### 2.1 Công nghệ cốt lõi
- **Ngôn ngữ:** TypeScript (`strict: true`, `noUncheckedIndexedAccess: true`, `exactOptionalPropertyTypes: true`), biên dịch sang Node.js ESM (`"type": "module"`, target ES2022, Node.js `>= 22`).
- **Thư viện số học duy nhất cho lõi:** `decimal.js` (nhẹ, không phụ thuộc ngoài, hỗ trợ cấu hình `precision`, `rounding: Decimal.ROUND_HALF_UP`, lượng giác/log/mũ thập phân). Phần hữu tỷ/căn thức/nguyên 32-bit dùng `BigInt` chuẩn của JS để bảo đảm chính xác tuyệt đối.
- **Công cụ kiểm thử:**
  - `vitest` + `@vitest/coverage-v8` cho unit test, property-based test (`fast-check` — devDependency thuần test), và đo phủ mã nguồn (coverage gate).
  - Runner tuân thủ sẵn có: [`tests/conformance/runner.mjs`](../../tests/conformance/runner.mjs) (`12 suites / 161+ cases`).
  - Runner kiểm thử vàng theo chuỗi phím mới: `scripts/run-golden-tests.mjs` chạy toàn bộ [`casio-fx580vnx-kb/05-golden-tests/`](../../casio-fx580vnx-kb/05-golden-tests/) (`5 suites / 36+ cases`).

### 2.2 Cấu trúc thư mục dự kiến cho Backend

```text
casio-emulator/
├── package.json                        # Scripts kiểm thử tập trung (test, test:unit, test:conformance, test:golden, test:fuzz, test:all)
├── tsconfig.json
├── packages/
│   └── core/                           # Lõi Backend thuần headless (@casio/core)
│       ├── src/
│       │   ├── index.ts                # Public Headless API
│       │   ├── types/                  # Kiểu chuẩn: CasioError, CalcMode, SetupState, CalcValue, DisplayFrame
│       │   ├── ssot/                   # Nạp & kiểm chứng dữ liệu từ casio-fx580vnx-kb/02-core-data/
│       │   ├── kernel/                 # Lõi toán học độc lập
│       │   │   ├── decimal15.ts        # Số học thập phân 15 chữ số, overflow/underflow, Fix/Sci/Norm/Rnd
│       │   │   ├── exact-rational.ts   # Phân số tối giản BigInt, hỗn số, quy tắc ≤ 10 ký tự
│       │   │   ├── exact-surd.ts       # Đóng đại số căn thức (a√b + c√d)/e & bội π (|x| < 10⁶)
│       │   │   ├── exact-trig.ts       # Bảng chính xác góc đặc biệt bội 15° (π/12) & argument reduction
│       │   │   ├── power-root.ts       # Quy tắc cơ số âm & mũ hữu tỷ mẫu lẻ (x^y, x√y)
│       │   │   ├── arithmetic-ext.ts   # %, FACT, GCD/LCM, ÷R, nPr/nCr, x!, Int/Intg, °′″, Recurring, Pol/Rec
│       │   │   ├── numerical.ts        # ∫ (Gauss-Kronrod G7-K15), d/dx (Richardson), Σ, ∏, SOLVE (Newton/Brent)
│       │   │   ├── domain-guard.ts     # Bảng kiểm tra miền đầu vào chính thức cho toàn bộ hàm
│       │   │   └── rng.ts              # PRNG có seed cho Ran# / RanInt#
│       │   ├── parser/                 # Lexer + Pratt Parser 13 mức + Bộ đếm Stack tường minh
│       │   │   ├── tokens.ts
│       │   │   ├── lexer.ts            # Xử lý ×10^x gắn literal, nhân ngầm, tiền tố Base-N, ký hiệu kỹ thuật
│       │   │   ├── stack-tracker.ts    # Numeric(10 / Complex 5), Command(24), Matrix(3), Vector(5)
│       │   │   ├── ast.ts
│       │   │   └── parser.ts           # Chính xác 13 mức ưu tiên + báo lỗi có vị trí token
│       │   ├── state/                  # Trạng thái máy & Bộ nhớ
│       │   │   ├── setup-state.ts      # 14 mục SETUP + giá trị mặc định chuẩn
│       │   │   ├── memory-store.ts     # Ans, PreAns, A-F, x/y/z, M, MatA-D, VctA-D, Stat, Dist, Table, History
│       │   │   └── reset-policy.ts     # Ma trận xóa dữ liệu theo Mode Switch / AC / RESET 1,2,3
│       │   ├── modes/                  # 12 Mode Engines riêng biệt (1 tệp / 1 chế độ)
│       │   │   ├── 01-calculate.ts     # + CALC & SOLVE state machine
│       │   │   ├── 02-complex.ts
│       │   │   ├── 03-base-n.ts
│       │   │   ├── 04-matrix.ts
│       │   │   ├── 05-vector.ts
│       │   │   ├── 06-statistics.ts
│       │   │   ├── 07-distribution.ts
│       │   │   ├── 08-table.ts
│       │   │   ├── 09-equation-func.ts
│       │   │   ├── 10-inequality.ts
│       │   │   ├── 11-verify.ts
│       │   │   └── 12-ratio.ts
│       │   ├── formatter/              # Định dạng xuất & khung hiển thị ảo
│       │   │   ├── output-formatter.ts # MathO / DecimalO / LineO, S⇔D cycle, Recurring, ENG, Decimal Mark
│       │   │   └── status-bar.ts       # Tính toán tập cờ 17 chỉ báo LCD từ trạng thái máy
│       │   ├── controller/             # Điều khiển phím vật lý & bộ soạn thảo
│       │   │   ├── keymap-resolver.ts  # Ánh xạ 50 key_id qua 5 lớp màu từ keymap.json
│       │   │   ├── editor-buffer.ts    # MathI 2D box tree & LineI 1D buffer, INS, DEL, UNDO
│       │   │   ├── menu-fsm.ts         # Máy trạng thái MENU (12 chế độ), SETUP (4 trang), OPTN (theo ngữ cảnh)
│       │   │   └── calculator-engine.ts# Facade gom toàn bộ thành 1 máy tính hoàn chỉnh (pressKey / evaluate)
│       │   └── adapters/
│       │       ├── conformance-adapter.ts # Đấu nối trực tiếp vào tests/conformance/runner.mjs
│       │       └── golden-adapter.ts      # Đấu nối trực tiếp vào 05-golden-tests/*.json
│       └── tests/
│           ├── unit/                   # Unit tests theo từng module lõi & chế độ
│           ├── property/               # Property-based & algebraic invariant tests
│           └── fuzz/                   # Keystroke & expression fuzzer (chống crash/NaN)
└── tools/
    └── debug-shell/                    # CHỈ LÀ CÔNG CỤ TEST TỐI GIẢN (tùy chọn sau khi core pass)
        ├── cli-repl.mjs                # Terminal REPL gõ biểu thức hoặc chuỗi key_id, in màn hình + status bar
        └── mini-harness.html           # (Tùy chọn, không framework) 1 file HTML cực gọn chỉ bấm thử 1 vài phím
```

---

## 3. Thiết kế Chi tiết Từng Phân hệ Backend

### 3.1 Phân hệ `ssot/` — Nạp Dữ liệu Từ Kho Tri thức Duy nhất
- Đọc toàn bộ 7 tệp JSON trong `casio-fx580vnx-kb/02-core-data/` ở thời điểm khởi tạo (hoặc bước build tạo JSON bundle bất biến).
- Cung cấp các bảng tra cứu read-only đã đóng băng (`Object.freeze`):
  - `getKeyDefinition(keyId)` → đầy đủ 5 lớp màu.
  - `getModeDefinition(modeId | menuCode)` → khóa cứng 12 chế độ `1..9, A..C`.
  - `getScientificConstant(symbol)` → trả về `Decimal15` từ đúng chuỗi CODATA 2014 (`47` hằng số).
  - `getMetricConversion(code)` → hệ số tuyến tính + phân số chính xác `exact_rational` (vd `cm▸in = 50/127`, `km/h▸m/s = 5/18`) hoặc công thức nhiệt độ `°C ↔ °F`.
  - `getErrorMeta(errorCode)` → nhãn EN/VI & hành vi khôi phục.

### 3.2 Phân hệ `kernel/` — Mô hình Giá trị Kép & Toán học Chính xác

#### A. Mô hình `CalcValue` (Dual Representation)
Mọi giá trị thực được biểu diễn bởi cấu trúc phân biệt rõ **dạng chính xác (`exact`)** và **giá trị thập phân nội bộ (`decimal`)**:

```ts
export type ExactForm =
  | { kind: "rational"; num: bigint; den: bigint } // den > 0, gcd(|num|, den) = 1
  | {
      kind: "surd";
      // Biểu diễn (a * sqrt(r1) + b * sqrt(r2)) / den
      // Phủ đầy đủ căn đơn, cộng/trừ căn, sin/cos/tan bội 15° như (√6 ± √2)/4, 2 ± √3
      terms: Array<{ coeff: bigint; radicand: bigint }>; // tối đa 2 hạng tử không âm, radicand square-free
      den: bigint;
    }
  | { kind: "pi_multiple"; num: bigint; den: bigint }; // (num/den) * π, chỉ hợp lệ khi |value| < 10^6

export interface RealValue {
  kind: "real";
  decimal: Decimal15;         // Luôn tồn tại, 15 chữ số nội bộ
  exact?: ExactForm;          // Tồn tại nếu kết quả đóng trong lớp chính xác của MathO
  recurring?: RecurringForm;  // Dạng tuần hoàn phát hiện từ rational (mẫu chứa ước nguyên tố ≠ 2, 5)
}

export interface ComplexValue {
  kind: "complex";
  re: RealValue;
  im: RealValue;
}
```

- **Quy tắc hạ cấp mượt (Graceful Exact Downgrade):**
  - Bất kỳ phép toán nào vượt khỏi cấu trúc đóng (vd `√2 + √3 + √5` thành 3 hạng tử, tử/mẫu vượt giới hạn 10 ký tự phân số, `|k·π| ≥ 10⁶`, hoặc gọi `ln(2)`, `∫`, `SOLVE`) → xóa trường `exact` và giữ `decimal: Decimal15` chính xác 15 chữ số.
- **Quy tắc `Decimal15`:**
  - Dùng `Decimal.clone({ precision: 22, rounding: Decimal.ROUND_HALF_UP })` cho phép tính trung gian, sau mỗi toán tử/kết thúc biểu thức chuẩn hóa về 15 chữ số có nghĩa (`toSignificantDigits(15)`).
  - Kiểm tra biên sau chuẩn hóa:
    - `|x| === 0` hoặc `|x| < 1e-99` → chuẩn hóa về `+0` (loại bỏ `-0`).
    - `|x| >= 1e100` hoặc `!x.isFinite()` → ném `CasioError("Math ERROR")`.

#### B. Các phép toán đặc thù dễ sai của Casio fx-580VN X
1. **Lượng giác & Argument Reduction:**
   - Rút gọn góc theo chu kỳ bằng số học chính xác trước khi tính (`Deg`: mod `360`, `Rad`: đối chiếu bội hữu tỷ của `π` nếu là `PiMultiple`, `Gra`: mod `400`).
   - Đảm bảo chính xác tuyệt đối tại các góc biên: `sin(180°) = 0`, `cos(90°) = 0`, `tan(90°) → Math ERROR`, và trả `ExactForm` dạng `surd` cho mọi góc bội `15°` ở `MathO`.
2. **Cơ số âm & số mũ hữu tỷ (`power-root.ts`):**
   - `x^y` khi `x < 0`: nếu `y` có dạng hữu tỷ tối giản `m/q` với `q` lẻ (kể cả số nguyên `q = 1`), tính `((-1)^m) * |x|^(m/q)`. Nếu `q` chẵn hoặc vô tỷ → `Math ERROR` (trong `Calculate`).
   - `0^0` → luôn ném `Math ERROR`.
3. **Phân tích thừa số nguyên tố (`FACT`):**
   - Nhận số nguyên `2 ≤ n ≤ 9,999,999,999`. Phân tích bằng chia thử nhanh (wheel factorization đến `√n ≤ 10⁵`, mất `< 1ms`). Nếu còn thừa số nguyên tố `> 3` chữ số không phân tích hết? Trên fx-580VN X, nếu phần dư là số nguyên tố `> 1,000,000` (hoặc có thừa số `> 1000` không chia hết trong giới hạn thử của máy phần cứng — gắn cờ lưu ý đối chiếu nếu cần, mặc định chuẩn toán học chia hết đến `√n` cho mọi `n < 10¹⁰` vì `√(10¹⁰) = 10⁵` chỉ có `9,592` số nguyên tố).
4. **Giải tích số (`numerical.ts`):**
   - **`∫(f, a, b, tol)`:** Gauss-Kronrod thích nghi 7–15 điểm (G7-K15), `tol` mặc định `1e-5`, tối thiểu `1e-14` (`tol < 1e-14 → Argument ERROR`), giới hạn độ sâu chia đoạn (`maxSubdivisions = 512`, `maxEvals = 15000`) → quá ngân sách ném `Time Out`. Cấm lồng `∫`, `d/dx`, `Σ`, `∏`, `Pol`, `Rec`, `÷R`. Không thay đổi giá trị biến `x` sau khi tính.
   - **`d/dx(f, a, tol)`:** Sai phân trung tâm kết hợp bảng ngoại suy Richardson, `tol` mặc định `1e-10`, tối thiểu `1e-14`; quá ngân sách ném `Time Out`.
   - **`SOLVE(expr, targetVar, seed)`:** Kiểm tra có ít nhất 1 biến (`Variable ERROR` nếu không), dùng Newton-Raphson có bảo vệ bước (damped step) kết hợp chuyển sang Secant/Brent khi đạo hàm nhỏ; hội tụ trả `{ value, residualLR }` với `L - R` đánh giá bằng `Decimal15`; không hội tụ → `Cannot Solve`.

### 3.3 Phân hệ `parser/` — 13 Mức Ưu tiên & Bộ đếm Stack Tường minh

#### A. Bảng mức ưu tiên trong Pratt Parser (Binding Power)
Ánh xạ chính xác 1-1 với [`precision-and-rounding.md`](../../casio-fx580vnx-kb/03-specs/00-global-behavior/precision-and-rounding.md):
- `1`: `(...)`
- `2`: Hàm tiền tố kèm `(`: `sin(`, `cos(`, `log(`, `ln(`, `Abs(`, `Pol(`, `Rec(`, `Det(`, `Trn(`, `Not(`, `Neg(`, ...
- `3`: Hậu tố (`x²`, `x³`, `x⁻¹`, `x!`, `°′″`, `°`, `r`, `g`, `%`, `▶r∠θ`, `▶a+bi`), ký hiệu kỹ thuật (`f..E`), lũy thừa `^` (phải-sang-trái theo khuôn mẫu), căn bậc `n` (`x√y`).
- `4`: Phân số (`■/□`, `a┘b`).
- `5`: Dấu âm đơn ngôi `(-)`, tiền tố Base-N (`d`, `h`, `b`, `o`).
- `6`: Chuyển đổi đơn vị (`cm▸in`, `°C▸°F`...), ước lượng thống kê (`x̂`, `ŷ`, `x̂₁`, `x̂₂`).
- `7`: **Phép nhân ngầm** (`IMPLICIT_MUL`: `2π`, `2(1+2)`, `2sin(30)`, `2A`, `2MatA`, `2√3`) — **binding power CAO HƠN `÷` (Mức 10)** để đảm bảo `6 ÷ 2(1+2) = 1` và `1 ÷ 2π = 1/(2π)`.
- `8`: `nPr`, `nCr`, ký hiệu cực `∠`.
- `9`: Tích vô hướng vectơ `•`.
- `10`: Nhân tường minh `×`, chia `÷`, chia có dư `÷R`, tích có hướng vectơ `×`.
- `11`: Cộng `+`, trừ `−`.
- `12`: Logic `and` (Base-N).
- `13`: Logic `or`, `xor`, `xnor` (Base-N).

> **Xử lý `×10^x`:** Lexer gom chuỗi `<mantissa>×10^<signed-exp>` thành 1 token `SCI_LITERAL` duy nhất để đảm bảo `1 ÷ 2×10^3 = 0.0005` đúng chuẩn fx-580VN X (khác fx-880BTG).

#### B. `StackTracker` (Giả lập phần cứng chính xác)
Trong quá trình duyệt AST/đánh giá Shunting-Yard, bộ đánh giá duy trì 4 bộ đếm thực:
- `numericDepth`: tối đa `10` (trong `Complex`, mỗi toán hạng chiếm `2` slot → tối đa `5` giá trị chờ).
- `commandDepth`: tối đa `24` (toán tử, dấu `(`, lời gọi hàm đang mở).
- `matrixDepth`: tối đa `3` (kể cả `MatA²`, `MatA³`, `MatA⁻¹`, `Trn`).
- `vectorDepth`: tối đa `5`.
- Vượt bất kỳ ngưỡng nào → lập tức ném `CasioError("Stack ERROR", span)`.

### 3.4 Phân hệ `modes/` — Hợp đồng 12 Mode Engines

Mỗi chế độ là một module độc lập cài đặt interface `ModeEngine`:

| Mã | Module | Điểm kỹ thuật bắt buộc |
| :-: | --- | --- |
| `1` | `01-calculate.ts` | Đủ phép tính cơ bản, khoa học, giải tích, `CALC` (kể cả gán `Y=X²+1` & đa câu lệnh `:`), `SOLVE`, `FACT`, `÷R`, `Pol`/`Rec`, `CONST`, `CONV`. |
| `2` | `02-complex.ts` | `a+bi` ↔ `r∠θ`, `Arg`, `Conjg`, `ReP`, `ImP`, `Abs`, `▶r∠θ`, `▶a+bi`; cho phép `√(âm)`, `z²`, `z³`, `z⁻¹`; cấm `z^4`, `√(i)`, lượng giác/log phức → `Math ERROR`. |
| `3` | `03-base-n.ts` | Số nguyên có dấu **32-bit bù 2** (`Int32` trong `[-2147483648, 2147483647]`); kiểm tra tràn trước và sau mọi phép tính (`Math ERROR`); chia nguyên cắt về `0`; tiền tố `d/h/b/o`; `Not`, `Neg`, `and > or/xor/xnor`. |
| `4` | `04-matrix.ts` | `MatA–MatD` (`1×1 .. 4×4`), `MatAns`; `Det` (khử Gauss có chọn trụ phần tử lớn nhất trên `Decimal15`), `Mat⁻¹` (Gauss-Jordan; `|det| < 1e-14 → Math ERROR`), `Trn`, `Identity(1..4)`, `Mat²`/`Mat³`, kiểm tra `Dimension ERROR` và `Stack ERROR` (3 mức). |
| `5` | `05-vector.ts` | `VctA–VctD` (2D hoặc 3D), `VctAns`; tích vô hướng `•` (Mức 9), tích có hướng `×` (Mức 10; 2D tự mở rộng `[x, y, 0]` trả vectơ 3D `[0, 0, x₁y₂−y₁x₂]`), `Abs`, `Angle`, `UnitV` (vectơ `0 → Math ERROR`). |
| `6` | `06-statistics.ts` | 1-Var (`160/80` dòng) & 7 mô hình hồi quy 2-Var (`80/53` dòng); thuật toán tứ phân vị **Moore & McCabe**; 5 mô hình tuyến tính hóa + bậc hai hệ 3×3; `x̂`, `ŷ`, `x̂₁`, `x̂₂` ở Mức 6; tràn dòng → `Insufficient MEM`. |
| `7` | `07-distribution.ts` | 7 phân phối: `Normal PD`, `Normal CD` (`Lower ≥ Upper → 0`), `Inverse Normal` (Left tail, thuật toán Acklam + bước tinh chỉnh Halley đạt 15 chữ số), `Binomial PD/CD`, `Poisson PD/CD`, hỗ trợ `List` tối đa 45 dòng & `Variable`. |
| `8` | `08-table.ts` | `f(x)` tối đa **45 dòng**, `f(x), g(x)` tối đa **30 dòng**; kiểm tra `Range ERROR` (`step = 0`, sai chiều, vượt dòng); lỗi tại 1 điểm (`1/0`) hiển thị `"ERROR"` riêng ô đó không sập cả bảng; cho phép sửa trực tiếp giá trị `x` trên bảng. |
| `9` | `09-equation-func.ts` | Hệ PT tuyến tính `2–4` ẩn (khử Gauss với phân loại rõ `Unique`, `No Solution`, `Infinite Sol`); PT đa thức bậc `2, 3, 4` (công thức nghiệm chuẩn + tinh chỉnh Durand-Kerner/Aberth + Newton đến 15 chữ số; tôn trọng cờ `eqnComplexRoots: On/Off`); cực trị hàm bậc 2 (`Min`/`Max`) và bậc 3 (`Local Max`/`Local Min`). |
| `A` | `10-inequality.ts` | Bất phương trình bậc `2, 3, 4` với 4 dấu `>, <, ≥, ≤`: giải toàn bộ nghiệm thực bằng bộ giải đa thức của Mode 9, lập **bảng xét dấu (sign-chart)** theo bội nghiệm, xuất chính xác `All Real Numbers`, `No Solution`, `x ≠ r`, `x = r`, hoặc các khoảng chuẩn hóa. |
| `B` | `11-verify.ts` | 6 toán tử `=, ≠, >, <, ≥, ≤`, hỗ trợ biểu thức liên hoàn (`a < b ≤ c`); so sánh trên 10–15 chữ số theo chuẩn máy; phát hiện lỗi cú pháp chuỗi hỗn hợp không hợp lệ (`Syntax ERROR`). |
| `C` | `12-ratio.ts` | 2 dạng `A:B = X:D` (`X = A·D/B`) và `A:B = C:X` (`X = B·C/A`); mẫu bằng `0 → Math ERROR`; xuất dạng chính xác `MathO` khi có thể. |

### 3.5 Phân hệ `formatter/` & `controller/`
- **`OutputFormatter`:**
  - Chuyển `CalcValue` + `SetupState` thành chuỗi hiển thị chuẩn hóa (khớp 100% `display`, `exact`, `decimal`, `toggledDisplays` của bộ conformance).
  - Cài đặt chu trình `[S⇔D]` chuẩn: `Exact (Frac/Surd/Pi)` ↔ `Recurring (nếu có & bật)` ↔ `Decimal` (và `SHIFT + S⇔D` đổi `d/c ↔ ab/c`).
  - Xử lý `Decimal Mark` (`.` với dấu phân tách kết quả `,` vs `,` với dấu phân tách `;`), `Digit Separator`, `Engineer Symbol`, `Fix`/`Sci`/`Norm 1`/`Norm 2`.
- **`KeystrokeController` & `MenuFsm`:**
  - Tiếp nhận `pressKey(keyId: KeyId)` và `pressSequence(keyIds: KeyId[])`.
  - Quản lý trạng thái modifier (`SHIFT`, `ALPHA`, `STO`, `RECALL`), 12 chế độ `MENU`, 4 trang `SETUP`, cây `OPTN` theo từng chế độ & ngữ cảnh con, và xuất `VirtualDisplayFrame` thuần dữ liệu:
    ```ts
    export interface VirtualDisplayFrame {
      mode: ModeId;
      indicators: StatusIndicatorId[]; // subset của 17 chỉ báo trong status-indicators.json
      inputLine: string;               // Biểu thức đang soạn hoặc prompt
      outputLines: string[];           // Các dòng kết quả / màn hình lỗi / danh sách menu
      cursorIndex: number;
      errorCode: CasioErrorCode | null;
      scrollIndicator: { up: boolean; down: boolean; left: boolean; right: boolean };
    }
    ```

### 3.6 Phân hệ `adapters/` — Đấu nối Đủ 32 Dạng Đầu vào Conformance & Golden Tests
- `conformance-adapter.ts` cài đặt đầy đủ `CasioEmulatorAdapter` theo [`tests/conformance/adapter-template.mjs`](../../tests/conformance/adapter-template.mjs), xử lý trọn vẹn **32 dạng `input`** đã kiểm kê trên 12 suites (từ `expression`, `sdToggles`, `CALC`, `SOLVE`, `Base-N`, `Matrix`, `Vector`, `Statistics`, `Distribution`, `Table`, `Equation`, `Inequality`, `Verify`, `Ratio`, đến chuỗi đa bước `steps` / `expressions` kiểm tra bộ nhớ & `RESET`).
- `golden-adapter.ts` chạy trực tiếp mảng `keystrokes: KeyId[]` trong [`casio-fx580vnx-kb/05-golden-tests/`](../../casio-fx580vnx-kb/05-golden-tests/) qua `CalculatorEngine.pressSequence(...)`, kiểm tra đối khớp `expected_output.screens` hoặc `expected_error`.

---

## 4. Chính sách Tạm hoãn Frontend (Minimal Test-Only Frontend Boundary)

Để tập trung 100% nguồn lực cho độ đúng đắn của Backend:
- **Trong toàn bộ giai đoạn triển khai `PLAN-001`:**
  - **KHÔNG** tạo app React / Next.js / Flutter / Tailwind / CSS phức tạp.
  - **KHÔNG** vẽ giao diện đồ họa hoàn chỉnh hay tối ưu UX/animation.
- **Công cụ tối giản duy nhất được phép (chỉ dùng để debug backend):**
  1. **`tools/debug-shell/cli-repl.mjs`** (~80–120 dòng Node.js): chạy trên terminal, cho phép gõ biểu thức (`eval 6÷2(1+2)`), gửi chuỗi `key_id` (`keys KEY_MENU KEY_9 ...`), đổi `setup`, in `VirtualDisplayFrame` dạng text + trạng thái `Ans/A–F/M`.
  2. **`tools/debug-shell/mini-harness.html`** (tùy chọn, **chỉ tạo nếu cần** sau khi backend pass Gate 3): 1 file HTML thuần không build, hiển thị text box LCD đơn giản + nút bấm theo `keymap.json` để test thủ công vài kịch bản trực quan.
- **Điều kiện mở khóa phát triển Frontend chính thức:** Chỉ khi có báo cáo `docs/reviews/REV-xxx` xác nhận **TẤT CẢ 6 Cổng Kiểm thử Backend đạt PASS 100%**.

---

## 5. Kiến trúc Kiểm thử Nghiêm ngặt 6 Tầng (Strict 6-Layer Testing)

Mỗi tầng kiểm thử là một **cổng chặn bắt buộc (Hard Gate)** — không được bỏ qua hoặc hạ ngưỡng:

| Tầng | Tên cổng kiểm thử | Phạm vi & Mục tiêu | Tiêu chuẩn PASS bắt buộc |
| :-: | --- | --- | --- |
| **G1** | **SSOT Integrity Gate** | `validate-schemas.mjs` + `verify-key-tokens.mjs` + `runner.mjs --validate` | Exit code `0`, `0` lỗi schema/token/rò rỉ dòng máy khác. |
| **G2** | **Kernel & Module Unit Gate** | Unit tests cho từng module trong `kernel/`, `parser/`, `state/`, `modes/`, `formatter/`, `controller/` | **100% pass**; độ phủ mã nguồn **`≥ 95%` lines & `≥ 90%` branches** trên `packages/core/src/kernel` và `parser`; kiểm đủ biên miền của mọi hàm & đủ 10 mã lỗi + vị trí con trỏ lỗi. |
| **G3** | **Conformance Suite Gate** | `node tests/conformance/runner.mjs --adapter ...` trên đủ 12 suites (`161` ca hiện có, mở rộng thêm ca biên mới phát hiện thành `≥ 220` ca) | **100% PASS (`161/161`, không `skip`, không nới `tolerance` tùy tiện)**. |
| **G4** | **Golden Keystroke E2E Gate** | `scripts/run-golden-tests.mjs` chạy toàn bộ 5 tệp JSON trong `casio-fx580vnx-kb/05-golden-tests/` (`36` ca bấm phím vật lý `key_id[]`) | **100% PASS (`36/36`)** toàn bộ chuỗi phím từ `KEY_MENU` đến màn hình kết quả/lỗi. |
| **G5** | **Property-Based, Differential & Fuzz Gate** | `fast-check` kiểm tra bất biến đại số + fuzzer sinh ngẫu nhiên 10.000+ biểu thức & chuỗi phím | **0 uncaught exceptions**, **0 `NaN`/`Infinity`/`-0` leak**, 100% bất biến đại số thỏa mãn trong sai số chuẩn (`sin²+cos²=1`, `A·A⁻¹=I`, `Pol↔Rec`, `DEC↔HEX↔BIN↔OCT`, `S⇔D` tuần hoàn, `a+bi ↔ r∠θ`). |
| **G6** | **Hardware Check & Regression Gate** | Đánh dấu liên kết mọi hành vi phụ thuộc `NEEDS_HARDWARE_CHECK` bằng metadata `hardwareCheckRef`; mọi lỗi từng sửa phải có regression test riêng | **0 regression**, mọi hành vi `NEEDS_HARDWARE_CHECK` được cô lập rõ ràng để cập nhật 1 chỗ khi bạn bấm kiểm tra trên máy thật. |

### 5.1 Chi tiết chính sách sai số & tính nhất quán
- **So khớp tuyệt đối (Exact Match — 0 sai số):** Kết quả `MathO` (`exact`, `display`), số nguyên `Base-N`, `FACT`, `GCD/LCM`, `÷R`, `Verify`, nhãn `Inequality`/`Equation`, danh sách chỉ báo LCD, và `errorCode`.
- **So khớp số thực thập phân:**
  - Hàm sơ cấp, lượng giác, ma trận, vectơ, thống kê: sai số tương đối `≤ 10⁻⁹` (khớp đủ 10 chữ số hiển thị).
  - Giải tích số (`∫`, `d/dx`), `SOLVE`, `Inverse Normal`: sai số tương đối `≤ 10⁻⁷` (hoặc `tolerance` tường minh trong từng test case).
- **Cấm hack test:** Tuyệt đối không sửa kết quả kỳ vọng của conformance/golden test để làm xanh test nếu không chứng minh được lỗi nằm ở test dựa trên tài liệu chính thức hoặc bấm máy thật.

---

## 6. Rủi ro Kỹ thuật & Biện pháp Giảm thiểu

| Rủi ro | Ảnh hưởng | Biện pháp xử lý trong thiết kế |
| --- | --- | --- |
| Lệch độ ưu tiên giữa `×10^x`, nhân ngầm `2(1+2)`, dấu âm `-2²` và phép chia `÷` | Sai kết quả ở các bài kiểm tra kinh điển của Casio | Tách riêng token `SCI_LITERAL` ở Lexer, cài đặt bảng binding power 13 mức cố định và kiểm thử đối chiếu ngay ở Mốc M2. |
| Đa thức bậc 3, bậc 4 bị mất nghiệm bội hoặc sai cực trị do sai số số học | Sai nghiệm `Equation/Func` và sai khoảng `Inequality` | Dùng khử nhân tử + Aberth-Ehrlich/Durand-Kerner trên `Decimal` 22 chữ số + tinh chỉnh Newton + gom nghiệm bội theo ngưỡng ổn định. |
| Chênh lệch nhỏ trên 17 mục `NEEDS_HARDWARE_CHECK` (phân trang `OPTN`/`SETUP`, vị trí một số phím phụ) | Test golden có thể cần điều chỉnh nhẹ sau khi đối chiếu máy thật | Cô lập qua cấu hình SSOT `keymap.json` / `optn-menus.json` / `setup-menu.json`; khi cập nhật SSOT thì engine tự cập nhật theo, không phải sửa logic lõi. |
| Tích phân / đạo hàm / SOLVE bị treo vòng lặp vô hạn trên hàm kỳ dị | Treo test runner / CI | Mọi vòng lặp số học bắt buộc có ngân sách cứng (`maxIterations` / `maxEvals`), vượt ngưỡng ném ngay `CasioError("Time Out")` hoặc `CasioError("Cannot Solve")`. |

---

## 7. Bước tiếp theo theo Quy trình `AGENTS.md`

Theo quy tắc bắt buộc trong [`AGENTS.md`](../../AGENTS.md), ngay sau bản thiết kế này là kế hoạch thực thi chi tiết từng mốc tại [`docs/plans/PLAN-001-2026-12-31-backend-engine-implementation.md`](../plans/PLAN-001-2026-12-31-backend-engine-implementation.md), và sau mỗi mốc hoàn thành sẽ có báo cáo đánh giá tương ứng trong `docs/reviews/REV-xxx-...md`.
