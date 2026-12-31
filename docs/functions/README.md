# Tài liệu Đặc tả Chức năng — CASIO fx-580VN X (ClassWiz)

Thư mục này cung cấp bộ **tài liệu đặc tả kỹ thuật cấp độ trình giả lập (emulator-grade specification)** cho máy tính khoa học **CASIO fx-580VN X** (dòng ClassWiz, 521 chức năng, màn hình LCD ma trận điểm `192 × 63`, số học thập phân nội bộ 15 chữ số).

Tài liệu được thiết kế nhằm hai mục tiêu đồng thời:
1. **Đặc tả hành vi chính xác** cho từng phím bấm, trạng thái màn hình, thuật toán toán học, định dạng hiển thị, giới hạn bộ nhớ/ngăn xếp và mã lỗi — làm nguồn chân lý (Single Source of Truth) khi lập trình `casio-emulator`.
2. **Liên kết trực tiếp với bộ kiểm thử tuân thủ (Conformance Test Suite)** tại [`tests/conformance/`](../../tests/conformance/README.md) để tự động kiểm chứng độ đúng đắn của mọi phiên bản triển khai.

> **Nguồn đối chiếu chính thức**:
> - [CASIO Support — Hướng dẫn sử dụng chính thức fx-580VN X (Tiếng Việt)](https://support.casio.com/global/vi/fx/manual/fx-580VNX_VI/)
> - [CASIO International — Thông số sản phẩm fx-580VN X](https://www.casio.com/intl/scientific-calculators/product.FX-580VNX/)
> - Chuẩn hằng số vật lý **CODATA 2014** và hệ số quy đổi **NIST SP 811** tích hợp trong dòng ClassWiz EX/VN X.

---

## Mục lục tài liệu

| # | Tệp | Phạm vi đặc tả |
| - | --- | -------------- |
| 01 | [01-overview-and-specs.md](./01-overview-and-specs.md) | Kiến trúc phần cứng, LCD `192×63`, thanh chỉ báo trạng thái, **ma trận bàn phím 50 phím đầy đủ** (Primary / `SHIFT` / `ALPHA` / `Complex` / `Base-N`), khác biệt so với các model khác |
| 02 | [02-setup-and-modes.md](./02-setup-and-modes.md) | Máy trạng thái 12 phương thức `MENU`, toàn bộ 14 mục `SETUP` (4 trang), quy tắc bảo toàn/xóa dữ liệu khi chuyển chế độ, luồng `RESET` |
| 03 | [03-input-display-and-memory.md](./03-input-display-and-memory.md) | Trình soạn thảo 2D (`MathI`) & 1D (`LineI`), `UNDO`/`INS`, hiển thị dạng vô tỷ (`√`, `π`, phân số), chu trình `S⇔D`, định dạng số (`Fix`/`Sci`/`Norm`/`ENG`/SI), đa câu lệnh (`:`), lịch sử, hệ thống bộ nhớ |
| 04 | [04-basic-and-arithmetic.md](./04-basic-and-arithmetic.md) | Số học, phân số/hỗn số (giới hạn 10 ký tự), số thập phân tuần hoàn, phần trăm (`%`), hệ lục thập phân (`°′″`), `FACT`, `÷R`, `nPr`/`nCr`, `GCD`/`LCM`, `Int`/`Intg`/`Rnd`, `Ran#`/`RanInt#` |
| 05 | [05-scientific-functions.md](./05-scientific-functions.md) | `π`, `e`, lượng giác & bảng góc đặc biệt `MathO`, hyperbolic, mũ/lôgarit, lũy thừa/căn âm, `Pol`/`Rec`, thuật toán giải tích số (`∫`, `d/dx`, `Σ`, `∏`), `CALC` & `SOLVE` |
| 06 | [06-constants-and-conversions.md](./06-constants-and-conversions.md) | **Bảng đầy đủ 47 hằng số khoa học (CODATA 2014)** và **40 phép chuyển đổi đơn vị đo lường** kèm đường dẫn menu và hệ số chính xác |
| 07 | [07-complex-and-base-n.md](./07-complex-and-base-n.md) | Chế độ `2: Complex` (`a+bi`, `r∠θ`, `Arg`, `Conjg`, `ReP`, `ImP`, stack 5 mức) và `3: Base-N` (số nguyên bù 2 32-bit, `DEC`/`HEX`/`BIN`/`OCT`, tiền tố cơ số, logic bit) |
| 08 | [08-matrix-and-vector.md](./08-matrix-and-vector.md) | Chế độ `4: Matrix` (`MatA`–`MatD` tối đa 4×4, `MatAns`, stack 3 mức, `Det`, `Trn`, `Identity`, nghịch đảo) và `5: Vector` (`VctA`–`VctD` 2D/3D, `VctAns`, stack 5 mức, `•`, `×`, `Angle`, `UnitV`) |
| 09 | [09-statistics-and-distribution.md](./09-statistics-and-distribution.md) | Chế độ `6: Statistics` (1 biến với thuật toán tứ phân vị `Q1`/`Med`/`Q3`, 7 mô hình hồi quy với công thức bình phương tối thiểu đóng) và `7: Distribution` (7 phân phối xác suất, List vs Variable) |
| 10 | [10-table-equation-inequality.md](./10-table-equation-inequality.md) | Chế độ `8: Table` (45/30 dòng), `9: Equation/Func` (hệ tuyến tính 2–4 ẩn, đa thức bậc 2–4 & cực trị bậc 2/3, nghiệm phức On/Off), `A: Inequality` (bất phương trình bậc 2–4 & bảng xét dấu) |
| 11 | [11-verify-and-ratio.md](./11-verify-and-ratio.md) | Chế độ `B: Verify` (6 toán tử quan hệ, bất đẳng thức liên hoàn, quy tắc so sánh 15 chữ số) và `C: Ratio` (`A:B=X:D`, `A:B=C:X`) |
| 12 | [12-technical-specs-and-errors.md](./12-technical-specs-and-errors.md) | **Trình tự ưu tiên 13 mức chính thức**, kiến trúc ngăn xếp theo chế độ, mô hình dấu phẩy động thập phân 15 chữ số, **bảng miền đầu vào của mọi hàm** và đặc tả 10 mã lỗi |
| 13 | [13-emulator-architecture-and-testing.md](./13-emulator-architecture-and-testing.md) | Kiến trúc phần mềm đề xuất cho `casio-emulator`, giao diện chuẩn `CasioEmulatorAdapter`, chiến lược kiểm thử & hướng dẫn chạy bộ Conformance Test Suite |

---

## Bảng tổng hợp 12 phương thức trên `MENU`

| Vị trí (Hàng, Cột) | Phím tắt | Tên (EN) | Tên (VI) | Chỉ báo / Đặc trưng |
| :----------------: | :------: | -------- | -------- | ------------------- |
| `(1, 1)` | `1` | Calculate | Tính toán thông thường | Chế độ mặc định sau `Initialize All` |
| `(1, 2)` | `2` | Complex | Số phức | Chỉ báo `i` (`a+bi`) hoặc `∠` (`r∠θ`) |
| `(1, 3)` | `3` | Base-N | Cơ số n | Nhãn `Dec` / `Hex` / `Bin` / `Oct` |
| `(1, 4)` | `4` | Matrix | Ma trận | Nhãn `Mat`, hỗ trợ `MatA`–`MatD` (4×4) |
| `(2, 1)` | `5` | Vector | Véc-tơ | Nhãn `Vct`, hỗ trợ `VctA`–`VctD` (2D/3D) |
| `(2, 2)` | `6` | Statistics | Thống kê | Trình soạn bảng `x` / `y` / `Freq` |
| `(2, 3)` | `7` | Distribution | Phân phối | 7 hàm phân phối xác suất |
| `(2, 4)` | `8` | Table | Bảng số | 45 dòng (`f(x)`) hoặc 30 dòng (`f(x), g(x)`) |
| `(3, 1)` | `9` | Equation/Func | Phương trình/Hàm số | Hệ 2–4 ẩn, Đa thức bậc 2–4 |
| `(3, 2)` | `A` (`(-)`) | Inequality | Bất phương trình | Đa thức bậc 2–4 (`>`, `<`, `≥`, `≤`) |
| `(3, 3)` | `B` (`°′″`) | Verify | Kiểm tra | Chỉ báo `VERIFY`, xuất `TRUE`/`FALSE` |
| `(3, 4)` | `C` (`x⁻¹`) | Ratio | Tỷ lệ | `A:B = X:D` và `A:B = C:X` |

## Dữ liệu máy đọc được & Bộ kiểm thử

- Dữ liệu chuẩn (JSON): [`tests/conformance/data/constants-47.json`](../../tests/conformance/data/constants-47.json), [`tests/conformance/data/conversions-40.json`](../../tests/conformance/data/conversions-40.json)
- Bộ kiểm thử tự động (12 suite): [`tests/conformance/suites/`](../../tests/conformance/suites/)
- Trình kiểm tra & chạy thử: [`tests/conformance/runner.mjs`](../../tests/conformance/runner.mjs)
