# DES-001: Thiết kế Kiến trúc Backend Engine Đa Nền tảng Hiệu năng Cao & Hệ thống Kiểm thử Nghiêm ngặt (Casio fx-580VN X)

- **Mã tài liệu:** `DES-001` (v1.1 — Cập nhật yêu cầu Đa nền tảng Web/Android/iOS/PC/macOS & Hiệu năng cao)
- **Ngày tạo:** `2026-12-31`
- **Trạng thái:** `PROPOSED` (Chờ triển khai theo kế hoạch đi kèm)
- **Kế hoạch thực thi bắt buộc đi kèm:** [`PLAN-001-2026-12-31-backend-engine-implementation.md`](../plans/PLAN-001-2026-12-31-backend-engine-implementation.md)
- **Nguồn sự thật duy nhất (SSOT):** [`casio-fx580vnx-kb/`](../../casio-fx580vnx-kb/README.md)
- **Phạm vi ưu tiên:** **100% Backend-First (Headless High-Performance Rust Core + WASM/FFI Bindings + Strict 7-Layer Testing)** — tạm hoãn phát triển Frontend sản phẩm; chỉ cung cấp công cụ kiểm thử tối giản (`casio-cli` REPL / trang HTML thô gọi WASM) khi cần test nhanh.

### Lịch sử hiệu đính tài liệu
| Phiên bản | Ngày | Nội dung thay đổi |
| :---: | :---: | --- |
| `v1.0` | `2026-12-31` | Phác thảo kiến trúc Backend-First (TypeScript) & hệ thống kiểm thử 6 tầng `G1–G6`. |
| `v1.1` | `2026-12-31` | Chuyển lõi sang **Rust (`casio-core`)** biên dịch đa nền tảng (**WASM** cho Web + **Native C ABI / FFI** cho Android, iOS, Windows, Linux, macOS), thiết kế số học thập phân zero-allocation **`Dec24`**, và bổ sung cổng kiểm thử **`G7` (Performance Budget & Native/WASM Parity)**. |

---

## 1. Mục tiêu Thiết kế, Ma trận Nền tảng & Ràng buộc Bất biến

### 1.1 Mục tiêu Đa nền tảng (1 Lõi Duy nhất — Chạy Mọi Nơi)
Xây dựng **một lõi mô phỏng Casio fx-580VN X duy nhất (`casio-core`)** không lặp logic giữa các nền tảng, phục vụ đồng thời:

| Nền tảng đích | Định dạng đóng gói Backend | Cách tích hợp / Vỏ ứng dụng (giai đoạn sau) |
| --- | --- | --- |
| **Web (nhúng vào website / LMS / SPA)** | **WebAssembly (`wasm32-unknown-unknown`)** + `@casio/web-sdk` (TypeScript, hỗ trợ chạy trong **Web Worker** không chặn UI thread) | Nhúng qua `<script>`, npm package, iframe, React/Vue/Svelte/Vanilla JS |
| **Android (ứng dụng độc lập)** | Thư viện native **`.so`** (`aarch64-linux-android`, `armv7-linux-androideabi`, `x86_64-linux-android`) qua **C ABI / UniFFI / `flutter_rust_bridge`** | Flutter (`dart:ffi`), Tauri v2 Mobile, hoặc Android Native (Kotlin/JNI) |
| **iOS (ứng dụng độc lập)** | Thư viện tĩnh **`XCFramework` (`.a`)** (`aarch64-apple-ios`, `aarch64-apple-ios-sim`) qua **C ABI / UniFFI / `flutter_rust_bridge`** | Flutter (`dart:ffi`), Tauri v2 Mobile, hoặc iOS Native (Swift) |
| **PC — Windows & Linux (ứng dụng độc lập)** | Thư viện native **`.dll`** (`x86_64/aarch64-pc-windows-msvc`) & **`.so`** (`x86_64/aarch64-unknown-linux-gnu`) | Flutter Desktop, Tauri v2 Desktop (nhẹ RAM hơn Electron), hoặc Native |
| **macOS (ứng dụng độc lập)** | **Universal Binary `.dylib` / `.a`** (`aarch64-apple-darwin` + `x86_64-apple-darwin`) | Flutter macOS, Tauri v2 macOS, hoặc Swift/AppKit |
| **CI & Conformance Runner (Node.js)** | Chạy song song **Native CLI/Test (`cargo test`)** VÀ **WASM module** cắm thẳng vào [`tests/conformance/runner.mjs`](../../tests/conformance/runner.mjs) | Chứng minh **bit-for-bit parity** giữa Native và Web |

> **Tính tách rời vỏ UI (UI-Shell Agnostic):** Vì `casio-core` xuất ra cả **WASM** và **C ABI (`casio_core.h`)**, về sau dù chọn **Flutter** (1 codebase UI cho Web + Android + iOS + PC + macOS), **Tauri v2**, hay **Native riêng từng nền tảng**, toàn bộ backend vẫn giữ nguyên 100% không cần viết lại.

### 1.2 Các nguyên tắc bất biến (Non-Negotiable Invariants)
1. **Zero OS / GUI / DOM Coupling trong `casio-core`:** Crate lõi thuần logic tính toán, không gọi filesystem, network, clock hệ thống, hay bất kỳ API UI nào.
2. **100% SSOT-Driven tại thời điểm biên dịch (`build.rs`):** Toàn bộ 7 tệp JSON trong [`casio-fx580vnx-kb/02-core-data/`](../../casio-fx580vnx-kb/02-core-data/) được sinh thành hằng số tĩnh Rust (`const` / `static` tables) lúc build — **0ms chi phí parse JSON lúc khởi chạy**, **0% lệch dữ liệu** giữa SSOT và binary.
3. **Số học thập phân tốc độ mã máy (`Dec24`, Zero-Allocation, Cấm `f64` cho kết quả/làm tròn):** Dùng kiểu `Copy` đặt hoàn toàn trên stack (`i128` định trị `24–28` chữ số + `i16` số mũ), chuẩn hóa về **15 chữ số nội bộ** (`10` hiển thị + `5` chữ số bảo vệ, `ROUND_HALF_UP`), loại bỏ hoàn toàn GC pause và sai số nhị phân `IEEE-754`.
4. **Cấm panic / `NaN` / `Infinity` / `-0`:** Toàn bộ hàm công khai trả về `Result<T, CasioError>` ánh xạ chính xác 1 trong 10 mã lỗi kèm `error_span` cho phím `[◀]/[▶]`. Mọi `unwrap()` trong mã runtime đều bị cấm bằng lint `#![deny(clippy::unwrap_used, clippy::panic)]`.
5. **Tính tất định tuyệt đối (Deterministic):** Không phụ thuộc kiến trúc CPU hay thư viện toán `libm` khác nhau giữa macOS/Linux/Windows/Android/iOS/WASM — mọi hàm siêu việt (`sin`, `cos`, `exp`, `ln`, `atan`, ...) chạy bằng thuật toán thập phân thuần Rust trên `Dec24` → kết quả **giống nhau từng bit trên mọi nền tảng**.
6. **Tạm hoãn Frontend:** Không xây dựng giao diện sản phẩm cho đến khi Backend vượt qua **100%** cả **7 cổng kiểm thử (`G1 → G7`)**.

---

## 2. Lựa chọn Công nghệ & Cấu trúc Cargo Workspace

### 2.1 Chuỗi công cụ (Toolchain)
- **Ngôn ngữ lõi:** **Rust** (`edition = "2024"` / `rustc >= 1.85`; môi trường hiện tại đã có sẵn `rustc 1.100.0`, `cargo 1.100.0`).
- **Tối ưu hiệu năng & kích thước:**
  - Profile `[profile.release]`: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"` (cho WASM/FFI), `strip = true`.
  - Profile `[profile.wasm-release]`: `opt-level = "z"`, `lto = "fat"`, để giữ dung lượng WASM `< 250 KB` sau gzip/brotli. Không cần `wasm-opt`: `npm run build:wasm` chỉ dùng kết quả của nó khi bản gzip nhỏ hơn (REV-015).
- **Phụ thuộc tối giản (Zero-bloat):**
  - `casio-core`: hầu như **0 dependency nặng** (chỉ dùng `serde` cho serialization giao tiếp FFI/WASM/JSON-test và crate nhỏ cố định nếu cần cho big-int fallback khi phân số vượt 128-bit).
  - `casio-wasm`: `wasm-bindgen`, `serde-wasm-bindgen`.
  - `casio-ffi`: C ABI chuẩn (`extern "C"`) + sinh header tự động (`cbindgen`) hoặc `uniffi` khi tích hợp Swift/Kotlin.
  - Kiểm thử & Đo hiệu năng: `proptest` (Property-based & Fuzzing), `criterion` (Micro-benchmarks & regression tracking), `cargo-llvm-cov` (Coverage Gate), kết hợp Node.js `tests/conformance/runner.mjs` & `scripts/run-golden-tests.mjs`.

### 2.2 Cấu trúc Workspace Backend

```text
casio-emulator/
├── Cargo.toml                           # Rust workspace root (4 crates)
├── package.json                         # Script điều phối CI chung (SSOT + Rust + WASM + Conformance + Golden)
├── crates/
│   ├── casio-core/                      # LÕI THUẦN HEADLESS (chạy mọi nền tảng)
│   │   ├── build.rs                     # Đọc casio-fx580vnx-kb/02-core-data/*.json -> sinh static const tables
│   │   ├── benches/                     # Benchmark hiệu năng (Criterion) -> Gate G7
│   │   │   ├── kernel_bench.rs          # Dec24 arithmetic, trig, exp/ln, FACT
│   │   │   └── solvers_bench.rs         # ∫ (GK15), d/dx, SOLVE, Matrix 4x4, Poly4, Table 45 rows
│   │   ├── src/
│   │   │   ├── lib.rs                   # Public Rust API (#![deny(clippy::unwrap_used, clippy::panic)])
│   │   │   ├── ssot.rs                  # Static tables sinh từ build.rs (50 keys, 12 modes, 47 const, 40 conv, 10 err, 17 ind)
│   │   │   ├── types.rs                 # CasioError, CalcMode, SetupState, CalcValue, VirtualDisplayFrame
│   │   │   ├── kernel/
│   │   │   │   ├── dec24.rs             # Stack-only Copy decimal (i128 mantissa + i16 exp, zero-alloc hot path)
│   │   │   │   ├── transcendental.rs    # Thuật toán thập phân thuần Rust: exp, ln, log10, sin, cos, tan, asin, acos, atan, sinh..tanh
│   │   │   │   ├── exact_rational.rs    # Phân số tối giản i128 (fallback BigInt), hỗn số, quy tắc ≤ 10 ký tự
│   │   │   │   ├── exact_surd.rs        # (a√b + c√d)/e & bội π (|x| < 10⁶), hạ cấp mượt sang Dec24
│   │   │   │   ├── exact_trig.rs        # Argument reduction chính xác & bảng góc đặc biệt bội 15° (π/12)
│   │   │   │   ├── power_root.rs        # Cơ số âm & mũ hữu tỷ mẫu lẻ (x^y, x√y), 0^0 -> Math ERROR
│   │   │   │   ├── arithmetic_ext.rs    # %, FACT, GCD/LCM, ÷R, nPr/nCr, x!, Int/Intg, °′″, Recurring, Pol/Rec
│   │   │   │   ├── numerical.rs         # ∫ (Gauss-Kronrod G7-K15), d/dx (Richardson), Σ, ∏, SOLVE (Newton/Brent)
│   │   │   │   ├── domain_guard.rs      # Kiểm tra miền đầu vào chính thức toàn bộ hàm
│   │   │   │   └── rng.rs               # SplitMix64/Xoshiro PRNG có seed tất định cho Ran# / RanInt#
│   │   │   ├── parser/
│   │   │   │   ├── tokens.rs
│   │   │   │   ├── lexer.rs             # SCI_LITERAL (×10^x), IMPLICIT_MUL, hậu tố, CONV, CONST, Base-N prefix
│   │   │   │   ├── stack_tracker.rs     # Numeric(10 / Complex 5), Command(24), Matrix(3), Vector(5)
│   │   │   │   ├── ast.rs               # Arena-allocated AST (Vec<ExprNode> phẳng, không Box đệ quy -> cache-friendly!)
│   │   │   │   └── parser.rs            # Pratt parser chính xác 13 mức ưu tiên + error_span
│   │   │   ├── state/
│   │   │   │   ├── setup.rs             # 14 mục SETUP & mặc định
│   │   │   │   ├── memory.rs            # Ans, PreAns, A–F, x/y/z, M, MatA–D, VctA–D, Stat, Dist, Table, History
│   │   │   │   └── reset_policy.rs      # Ma trận xóa khi Mode Switch / AC / RESET 1,2,3
│   │   │   ├── modes/                   # 12 Mode Engines độc lập (01_calculate.rs .. 12_ratio.rs)
│   │   │   ├── formatter/
│   │   │   │   ├── output.rs            # MathO/DecimalO/LineO, S⇔D cycle, Fix/Sci/Norm, Rnd, ENG, Decimal Mark
│   │   │   │   └── status_bar.rs        # Tập cờ 17 chỉ báo LCD
│   │   │   ├── controller/
│   │   │   │   ├── keymap.rs            # Tra cứu 50 phím × 5 lớp màu từ SSOT
│   │   │   │   ├── editor.rs            # MathI 2D box tree & LineI 1D buffer, INS, DEL, UNDO
│   │   │   │   ├── menu_fsm.rs          # MENU (12 chế độ), SETUP (4 trang), OPTN (theo ngữ cảnh)
│   │   │   │   └── engine.rs            # Facade `CalculatorEngine` (press_key, evaluate, execute_conformance)
│   │   │   └── conformance.rs           # Bộ thực thi 32 dạng đầu vào conformance (dùng chung cho Native & WASM!)
│   │   └── tests/
│   │       ├── conformance_native.rs    # Chạy 12 suites (161+ cases) trực tiếp ở tốc độ native
│   │       ├── golden_native.rs         # Chạy 5 suites (36+ cases) bấm phím ở tốc độ native
│   │       ├── property_invariants.rs   # proptest 12 nhóm bất biến đại số
│   │       └── fuzz_stress.rs           # 10,000+ biểu thức & chuỗi phím ngẫu nhiên
│   ├── casio-ffi/                       # C ABI & FFI cho Android, iOS, Windows, Linux, macOS
│   │   ├── src/lib.rs                   # Opaque handle `CasioHandle*`, JSON/binary command API, memory-safe free
│   │   └── include/casio_core.h         # C header sinh tự động bằng cbindgen
│   ├── casio-wasm/                      # WebAssembly binding cho Web & Node.js
│   │   └── src/lib.rs                   # #[wasm_bindgen] WasmCalculator (pressKey, evaluate, executeConformance)
│   └── casio-cli/                       # Công cụ kiểm thử dòng lệnh tối giản (REPL + JSON-RPC runner)
│       └── src/main.rs
├── packages/
│   └── web-sdk/                         # Lớp vỏ TypeScript siêu mỏng nhúng vào Web & nối Node.js test runner
│       ├── src/index.ts                 # Khởi tạo WASM (hỗ trợ cả Main Thread & Web Worker)
│       ├── src/worker.ts                # Web Worker wrapper (không chặn UI khi chạy ∫ / SOLVE)
│       ├── conformance-adapter.mjs      # Đấu nối WASM vào tests/conformance/runner.mjs
│       └── golden-adapter.mjs           # Đấu nối WASM vào scripts/run-golden-tests.mjs
├── scripts/
│   ├── run-golden-tests.mjs             # Runner Node.js chạy casio-fx580vnx-kb/05-golden-tests/*.json
│   └── check-parity.mjs                 # Đối chiếu bit-for-bit kết quả giữa Native (casio-cli) & WASM
└── tools/
    └── debug-shell/                     # Tùy chọn cực gọn sau khi backend pass 100%
        └── mini-harness.html            # 1 file HTML thuần gọi WASM trực tiếp, không framework UI
```

---

## 3. Thiết kế Hiệu năng Cao cho Lõi Toán học & Thực thi

### 3.1 Kiểu số thập phân đặt trên Stack `Dec24` (Zero-Allocation Hot Path)
Thay vì lưu số thập phân bằng mảng byte trên heap (như `decimal.js` hay `BigDecimal`), thiết kế **`Dec24`** vừa khít trong thanh ghi/stack (`Copy`, `24 bytes`, không cấp phát bộ nhớ động):

```rust
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct Dec24 {
    /// Định trị có dấu, chuẩn hóa về khoảng [10^23, 10^24 - 1] (hoặc 0).
    /// i128 chứa được tối đa 38 chữ số thập phân -> cộng/trừ/nhân trung gian an toàn, không tràn.
    mantissa: i128,
    /// Số mũ cơ số 10 sao cho giá trị thực = mantissa * 10^exp.
    /// Biên Casio fx-580VN X: ±1e-99 .. ±9.999999999e99.
    exp: i16,
}
```

- **Tại sao chọn 24 chữ số nội bộ cho tính toán trung gian rồi làm tròn về 15 chữ số?**
  - `Casio fx-580VN X` tính nội bộ **15 chữ số** và hiển thị **10 chữ số**.
  - Giữ **24 chữ số** (`i128` vẫn dư 14 chữ số chống tràn khi nhân/tích lũy) đảm bảo sai số làm tròn trung gian ở chuỗi dài (như `∫` G7-K15, khử Gauss `4×4`, đa thức bậc 4, `Inverse Normal`) luôn `< 10⁻²⁰` — hoàn toàn vô hình ở chữ số thứ 15!
  - Tại ranh giới mỗi phép toán chuẩn Casio (hoặc trước khi xuất kết quả / lưu `Ans`), gọi `round_to_15_sig_figs_half_up()` và kiểm tra biên:
    - `|x| < 10⁻⁹⁹` → `Dec24::ZERO` (không bao giờ có `-0`).
    - `|x| ≥ 10¹⁰⁰` → `Err(CasioError::MathError)`.
- **Tốc độ dự kiến:**
  - `+`, `−`, `×`, `÷` trên `Dec24`: `~15–40 ns` trên x86_64/ARM64 (nhanh gấp **50×–100×** so với JS `decimal.js`).
  - `sin`, `cos`, `tan`, `exp`, `ln`, `atan` thuần thập phân (argument reduction + đa thức minimax / Taylor-Cordic tối ưu): `~0.5–2 µs`.
  - Kết quả giống nhau **100% từng bit** trên Linux, macOS, Windows, Android, iOS và WebAssembly (vì không phụ thuộc `f64` hay `libm` của từng hệ điều hành!).

### 3.2 Arena-Allocated Flat AST & Zero-Copy Parser
- Parser không dùng `Box<Expr>` cấp phát rời rạc từng nút trên heap mà dùng **`Vec<ExprNode>` phẳng (Arena / Index-based AST)** tái sử dụng buffer giữa các lần tính → cache-friendly, giảm 90% số lần cấp phát heap, phù hợp cực tốt với môi trường WASM linear memory và mobile.
- Bộ đếm ngăn xếp (`StackTracker`) duy trì 4 biến đếm `u8` cố định: `numeric_depth` (`≤ 10`, hoặc `≤ 5` trong `Complex`), `command_depth` (`≤ 24`), `matrix_depth` (`≤ 3`), `vector_depth` (`≤ 5`) — chi phí kiểm tra bằng `O(1)` (`1` lệnh so sánh CPU).

### 3.3 Chiến lược Hiệu năng cho Các Tác vụ Nặng (Solvers & Numerical)
- **Tích phân `∫` (Gauss-Kronrod G7-K15 thích nghi):** Lưu trọng số & nút G7-K15 dạng hằng số `const Dec24` tĩnh; dùng hàng đợi ưu tiên (binary heap trên `Vec` cố định kích thước) chỉ chia đôi đoạn có ước lượng sai số lớn nhất → hội tụ trong `15–150` lượt đánh giá (`< 1 ms` trên native, `< 3 ms` trên WASM), giới hạn cứng `max_evals = 15_000` để ném `Time Out` không bao giờ treo.
- **Đạo hàm `d/dx`:** Bảng ngoại suy Richardson tối đa 8 bậc đặt hoàn toàn trên mảng tĩnh `[[Dec24; 8]; 8]` (stack-only).
- **`SOLVE`:** Damped Newton-Raphson kết hợp Secant/Brent fallback, ngân sách tối đa `200` vòng lặp (`< 1 ms`).
- **Đa thức bậc 3 & 4 (`Equation/Func` & `Inequality`):** Giải tích trực tiếp cho bậc 2; khử nghiệm thực + Aberth-Ehrlich hội tụ bậc 3 trên `Complex<Dec24>` (hội tụ 15 chữ số chỉ sau `8–15` vòng lặp, `< 100 µs`).
- **Web Worker cho Web SDK (`packages/web-sdk`):** Mặc định hỗ trợ chạy đồng bộ cực nhanh trên main thread cho phép tính thường (`< 200 µs`) và tùy chọn đẩy sang **Web Worker** khi người dùng chạy vòng lặp tích phân/SOLVE nặng hoặc nhấn `[AC]` để hủy tác vụ đang chạy giống máy thật!

---

## 4. Hợp đồng Giao diện Đa Nền tảng (`C ABI` & `WASM`)

### 4.1 Giao diện C ABI (`crates/casio-ffi` — Android / iOS / Windows / macOS / Linux)
Giao diện cực nhỏ gọn, an toàn bộ nhớ, tương thích hoàn hảo với `dart:ffi` (Flutter), Swift, Kotlin/JNI, C/C++, C#:

```c
typedef struct CasioHandle CasioHandle;

CasioHandle* casio_new(void);
void         casio_free(CasioHandle* handle);
void         casio_reset_all(CasioHandle* handle);

/* Thực thi lệnh (press_key, evaluate, apply_setup, set_mode, execute_conformance)
 * Đầu vào & đầu ra dạng UTF-8 JSON (dễ dùng, tương thích mọi ngôn ngữ);
 * Với hot path nút bấm có thể gọi trực tiếp casio_press_key(handle, key_code). */
char*        casio_dispatch_json(CasioHandle* handle, const char* req_json);
char*        casio_press_key(CasioHandle* handle, uint8_t key_enum);
void         casio_string_free(char* ptr);
```

### 4.2 Giao diện WASM & Web SDK (`crates/casio-wasm` + `packages/web-sdk`)
```ts
export class CasioEmulator {
  static async create(options?: { worker?: boolean }): Promise<CasioEmulator>;
  resetAll(): void;
  applySetup(setup: Partial<SetupConfig>): void;
  setMode(mode: CalcMode): void;
  pressKey(keyId: KeyId): VirtualDisplayFrame;
  pressSequence(keyIds: KeyId[]): VirtualDisplayFrame;
  evaluateExpression(expr: string): EvalResult;
  executeConformance(testCase: ConformanceTestCase): ConformanceActualResult;
  dispose(): void;
}
```
- **Tích hợp Web gọn nhẹ:** Chỉ cần 1 gói `@casio/web-sdk` (chứa file `.wasm` + wrapper TS `< 5 KB`), chạy tốt trên Chrome, Safari, Firefox, Edge, WebView Android/iOS và Node.js.

---

## 5. Chính sách Tạm hoãn Frontend (Minimal Test-Only Boundary)

- **Trong suốt `PLAN-001`:**
  - **KHÔNG** khởi tạo app Flutter / Tauri / React / Next.js hay viết UI sản phẩm.
  - Công cụ kiểm thử tương tác tối giản duy nhất:
    1. `crates/casio-cli`: REPL dòng lệnh (`eval`, `keys`, `setup`, `mem`) + chế độ JSON-RPC để chạy kiểm thử parity.
    2. `tools/debug-shell/mini-harness.html` *(tùy chọn, chỉ tạo sau khi pass G1–G7 nếu cần bấm tay)*: 1 file HTML thuần `< 200` dòng gọi thẳng `@casio/web-sdk` (WASM) để xác nhận khả năng nhúng web thực tế.
- **Điều kiện mở khóa giai đoạn Frontend (Web + Android + iOS + PC + macOS):** Chỉ khi có báo cáo `docs/reviews/REV-xxx` xác nhận **100% PASS cả 7 cổng `G1 → G7`**.

---

## 6. Hệ thống Kiểm thử Nghiêm ngặt 7 Tầng (`G1 → G7`)

Mỗi tầng là một **Hard Gate** chặn merge/hoàn thành mốc:

| Tầng | Tên cổng kiểm thử | Phạm vi & Công cụ | Tiêu chuẩn PASS bắt buộc |
| :-: | --- | --- | --- |
| **G1** | **SSOT Integrity Gate** | `validate-schemas.mjs`, `verify-key-tokens.mjs`, `tests/conformance/runner.mjs --validate`, kiểm tra `build.rs` khớp 100% SSOT | Exit code `0`, `0` lỗi schema/token/rò rỉ dòng máy khác. |
| **G2** | **Kernel & Module Unit Gate** | `cargo test --workspace` + `cargo-llvm-cov` + `cargo clippy -- -D warnings` | **100% pass**, `0` cảnh báo clippy, `0` `unwrap()`/`panic!()` trong runtime; phủ mã **`≥ 95%` lines / `≥ 90%` branches** trên `kernel/` & `parser/`. |
| **G3** | **Conformance Suite Gate (Native + WASM)** | Chạy đủ **12 suites (`161` ca → mở rộng `≥ 220` ca)** qua cả `conformance_native.rs` VÀ `node tests/conformance/runner.mjs --adapter packages/web-sdk/conformance-adapter.mjs` | **100% PASS trên CẢ Native và WASM** (`0` skip, không nới `tolerance`). |
| **G4** | **Golden Keystroke E2E Gate (Native + WASM)** | Chạy đủ **5 bộ (`36` ca chuỗi phím `key_id[]`)** trong `casio-fx580vnx-kb/05-golden-tests/` qua cả Native và WASM (`scripts/run-golden-tests.mjs`) | **100% PASS (`36/36`)** toàn bộ chuỗi phím, màn hình trung gian & mã lỗi. |
| **G5** | **Property-Based & Fuzz Gate** | `proptest` (12 nhóm bất biến đại số) + Fuzzer `50,000+` biểu thức & chuỗi phím ngẫu nhiên (tốc độ Rust cho phép fuzz sâu gấp 5×!) | **0 panic / uncaught exception**, **0 `NaN`/`Infinity`/`-0`**, 100% bất biến đại số đúng chuẩn. |
| **G6** | **Hardware Check & Regression Gate** | Gắn cờ cô lập 17 mục JSON `NEEDS_HARDWARE_CHECK` qua SSOT; mọi bug từng sửa phải có regression test riêng | **0 regression**, cập nhật 1 chỗ ở SSOT tự lan truyền sang mọi nền tảng. |
| **G7** | **Performance, Footprint & Cross-Target Parity Gate** | `criterion` benchmark budgets + kiểm tra kích thước `.wasm` + `scripts/check-parity.mjs` so sánh từng byte output giữa Native & WASM | Đạt toàn bộ **Ngân sách Hiệu năng (Mục 6.1)** & **100% Bit-for-Bit Parity** giữa Native và WASM. |

### 6.1 Ngân sách Hiệu năng Cứng (Gate `G7` — Hard Performance Budgets)

| Chỉ tiêu hiệu năng | Ngưỡng Native (x86_64/ARM64) | Ngưỡng WebAssembly (Node/Browser) |
| --- | :---: | :---: |
| Phép toán cơ bản `Dec24` (`+`, `−`, `×`, `÷`) | `< 100 ns` (`0` heap alloc) | `< 300 ns` |
| Parse + Eval biểu thức khoa học trung bình | `< 50 µs` | `< 200 µs` |
| Ma trận `4×4` (`Det`, `Mat⁻¹`) & Đa thức bậc 4 | `< 200 µs` | `< 1 ms` |
| Tích phân `∫` (G7-K15), `d/dx` (Richardson), `SOLVE` | `< 2 ms` | `< 5 ms` |
| Tạo bảng `Table` tối đa `45` dòng | `< 1 ms` | `< 3 ms` |
| Chạy toàn bộ `161` conformance + `36` golden tests | `< 100 ms` | `< 500 ms` |
| Fuzzing `50,000` biểu thức & chuỗi phím | `< 3 s` | — |
| Kích thước binary WASM (gzip) | — | **`< 250 KB`** |
| Chi phí khởi tạo engine (`casio_new` / `WasmCalculator::new`) | `< 50 µs` | `< 2 ms` |

---

## 7. Rủi ro Kỹ thuật & Biện pháp Giảm thiểu

| Rủi ro | Ảnh hưởng | Biện pháp xử lý |
| --- | --- | --- |
| Tự cài đặt các hàm siêu việt (`sin`, `cos`, `exp`, `ln`, `atan`) trên `Dec24` có thể sai chữ số cuối gần điểm kỳ dị | Lệch chữ số thứ 10 ở một số test case góc lớn hoặc gần `0`/`1` | Dùng 24 chữ số nội bộ (dư 9 chữ số bảo vệ so với 15 chữ số của Casio), kiểm chứng chéo bằng differential testing với thư viện độ chính xác 50 chữ số trong `dev-dependencies` (chỉ chạy lúc test!). |
| Target `wasm32-unknown-unknown` hoặc `wasm-bindgen-cli` chưa cài sẵn trên máy build | Không xuất được bản WASM ở bước CI | Trong Mốc M0 kiểm tra & cấu hình script cài target `wasm32` rõ ràng; đồng thời `casio-cli` luôn cung cấp adapter dự phòng tốc độ cao ngay lập tức cho `runner.mjs` trong khi build WASM độc lập. |
| Lệch nhỏ giữa hành vi bản Native và bản WASM | Sai kết quả giữa Web và Mobile/Desktop | Loại bỏ hoàn toàn `f64` libm phụ thuộc OS; bắt buộc chạy `scripts/check-parity.mjs` (Gate `G7`) so khớp từng chuỗi kết quả giữa Native và WASM. |
| Tích phân / đạo hàm / SOLVE gặp hàm kỳ dị gây lặp dài | Đơ UI hoặc timeout CI | Ngân sách cứng `max_evals` / `max_iterations` ném `Time Out` / `Cannot Solve`, cộng thêm Web Worker ở `@casio/web-sdk`. |

---

## 8. Bước tiếp theo theo Quy trình `AGENTS.md`

Triển khai tuần tự theo kế hoạch đã đồng bộ tương ứng tại [`docs/plans/PLAN-001-2026-12-31-backend-engine-implementation.md`](../plans/PLAN-001-2026-12-31-backend-engine-implementation.md) (`M0 → M7`) và thực hiện đầy đủ các mốc đánh giá bắt buộc trong `docs/reviews/REV-xxx-...md`.
