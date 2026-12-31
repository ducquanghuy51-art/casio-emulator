# Tài liệu Chức năng — CASIO fx-580VN X (ClassWiz)

Thư mục này tập hợp toàn bộ tài liệu mô tả chức năng của máy tính khoa học **CASIO fx-580VN X** (dòng ClassWiz, 521 tính năng, không lập trình, không vẽ đồ thị) phục vụ cho việc tham khảo, thiết kế và kiểm thử dự án **`casio-emulator`**.

> Nguồn tham khảo chính: [Hướng dẫn sử dụng chính thức CASIO fx-580VN X (Tiếng Việt)](https://support.casio.com/global/vi/fx/manual/fx-580VNX_VI/) và [Thông số sản phẩm CASIO fx-580VN X](https://www.casio.com/intl/scientific-calculators/product.FX-580VNX/).

## Mục lục

| # | Tệp | Nội dung chính |
| - | --- | -------------- |
| 01 | [01-overview-and-specs.md](./01-overview-and-specs.md) | Tổng quan sản phẩm, phần cứng, màn hình, bố cục bàn phím, chỉ báo trạng thái và điểm khác biệt của fx-580VN X |
| 02 | [02-setup-and-modes.md](./02-setup-and-modes.md) | Danh sách 12 phương thức tính toán (`MENU`), toàn bộ menu cài đặt (`SETUP`), đặt lại máy (`RESET`) |
| 03 | [03-input-display-and-memory.md](./03-input-display-and-memory.md) | Nhập liệu chuẩn & sách giáo khoa, hiển thị vô tỷ, `S⇔D`, `UNDO`, lịch sử, đa câu lệnh (`:`), hệ thống bộ nhớ (`Ans`, `PreAns`, biến `A–F, x, y, z`, `M`) |
| 04 | [04-basic-and-arithmetic.md](./04-basic-and-arithmetic.md) | Số học, phân số/hỗn số, phần trăm, hệ lục thập phân (`° ′ ″`), thừa số nguyên tố, chia có dư, `GCD`/`LCM`, `nPr`/`nCr`, `Rnd`/`Int`/`Intg`/`Abs`, số ngẫu nhiên |
| 05 | [05-scientific-functions.md](./05-scientific-functions.md) | `π`, `e`, lượng giác, hyperbolic, mũ/lôgarit, lũy thừa/căn, `Pol`/`Rec`, tích phân (`∫`), vi phân (`d/dx`), `Σ`, `∏`, `CALC`, `SOLVE` |
| 06 | [06-constants-and-conversions.md](./06-constants-and-conversions.md) | 47 hằng số khoa học (phân nhóm theo lĩnh vực) và 40 phép chuyển đổi đơn vị đo lường |
| 07 | [07-complex-and-base-n.md](./07-complex-and-base-n.md) | Chế độ `2: Complex` (số phức) và `3: Base-N` (cơ số 2, 8, 10, 16 & toán tử logic) |
| 08 | [08-matrix-and-vector.md](./08-matrix-and-vector.md) | Chế độ `4: Matrix` (ma trận tối đa 4×4) và `5: Vector` (véc-tơ 2D/3D) |
| 09 | [09-statistics-and-distribution.md](./09-statistics-and-distribution.md) | Chế độ `6: Statistics` (1 biến, hồi quy 7 dạng) và `7: Distribution` (Chuẩn, Nhị thức, Poisson) |
| 10 | [10-table-equation-inequality.md](./10-table-equation-inequality.md) | Chế độ `8: Table`, `9: Equation/Func` (hệ 2–4 ẩn, đa thức bậc 2–4), `A: Inequality` (bất phương trình bậc 2–4) |
| 11 | [11-verify-and-ratio.md](./11-verify-and-ratio.md) | Chế độ `B: Verify` (kiểm tra đúng/sai) và `C: Ratio` (tính tỷ lệ thức) |
| 12 | [12-technical-specs-and-errors.md](./12-technical-specs-and-errors.md) | Thứ tự ưu tiên phép tính, giới hạn ngăn xếp (stack), miền tính toán & độ chính xác, toàn bộ thông báo lỗi |

## Tổng quan 12 phương thức trên `MENU`

| Mã phím | Tên (English) | Tên (Tiếng Việt) | Mô tả ngắn |
| :-----: | ------------- | ---------------- | ---------- |
| `1` | Calculate | Tính toán thông thường | Số học, hàm khoa học, `∫`, `d/dx`, `Σ`, `∏`, `CALC`, `SOLVE` |
| `2` | Complex | Số phức | Tính toán trên ℂ, dạng `a+bi` và `r∠θ` |
| `3` | Base-N | Cơ số n | Hệ 10, 16, 2, 8 (32-bit có dấu) và toán tử logic bit |
| `4` | Matrix | Ma trận | `MatA`–`MatD` (tối đa 4×4), định thức, chuyển vị, ma trận đơn vị, nghịch đảo |
| `5` | Vector | Véc-tơ | `VctA`–`VctD` (2 hoặc 3 chiều), tích vô hướng, có hướng, góc, véc-tơ đơn vị |
| `6` | Statistics | Thống kê | Thống kê 1 biến (có `Q1`, `Med`, `Q3`) và hồi quy 2 biến (7 mô hình) |
| `7` | Distribution | Phân phối | Normal PD/CD/Inverse, Binomial PD/CD, Poisson PD/CD |
| `8` | Table | Bảng giá trị | Tạo bảng giá trị cho `f(x)` (45 dòng) hoặc `f(x), g(x)` (30 dòng) |
| `9` | Equation/Func | Phương trình/Hàm số | Hệ phương trình 2–4 ẩn, phương trình bậc 2–4 (kèm cực trị bậc 2/3) |
| `A` (`(-)`) | Inequality | Bất phương trình | Giải bất phương trình đa thức bậc 2, 3, 4 |
| `B` (`°′″`) | Verify | Kiểm tra | Kiểm tra tính đúng/sai của đẳng thức và bất đẳng thức |
| `C` (`x⁻¹`) | Ratio | Tỷ lệ | Giải tỷ lệ thức `A:B = X:D` và `A:B = C:X` |
