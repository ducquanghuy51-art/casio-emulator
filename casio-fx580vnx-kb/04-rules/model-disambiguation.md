# Bảng Phân biệt Dòng máy (Model Disambiguation) — Chống nhầm lẫn tuyệt đối

> Trạng thái xác thực: `VERIFIED_OFFICIAL`.
> **Lưu ý kiểm định tự động:** Đây là tệp **DUY NHẤT** trong kho tri thức được phép nhắc tên các phím/tính năng đặc trưng của dòng máy khác (`Spreadsheet`, phím `MODE`, `HOME`, `CATALOG`, `FORMAT`, `EXE`, `QR Code`). Mọi tệp trong `03-specs/` và `05-golden-tests/` xuất hiện các từ khóa cấm này sẽ bị `scripts/verify-key-tokens.mjs` đánh trượt ngay lập tức.

---

## 1. Bảng so sánh toàn diện 4 dòng máy phổ biến tại Việt Nam

| Tiêu chí | **Casio fx-580VN X** *(ĐỐI TƯỢNG SSOT)* | Casio fx-991EX (Quốc tế) | Casio fx-570VN PLUS | Casio fx-880BTG (ClassWiz CW) |
| -------- | :--------------------------------------: | :----------------------: | :-----------------: | :---------------------------: |
| Thế hệ | ClassWiz EX (VN) | ClassWiz EX (Global) | Natural-V.P.A.M ES PLUS | ClassWiz CW (Thế hệ 2) |
| Màn hình LCD | `192 × 63` đơn sắc | `192 × 63` đơn sắc | `96 × 31` đơn sắc | `192 × 63` 4 mức xám |
| Ngôn ngữ Tiếng Việt | **Có (mặc định)** | Không (chỉ EN) | Không (chỉ EN) | Có |
| Số tính năng | **521** | 552 | 453 | 500+ |
| Độ chính xác nội bộ | **15 chữ số** | 15 chữ số | 15 chữ số | 23 chữ số |
| Phím mở Menu chế độ | **`MENU`** | `MENU` | `MODE` *(CẤM)* | `HOME` *(CẤM)* |
| Phím tùy chọn ngữ cảnh | **`OPTN`** | `OPTN` | Không (`SHIFT+1/2/4/5`) | `CATALOG` / `TOOLS` *(CẤM)* |
| Phím thực thi | **`=`** | `=` | `=` | `EXE` *(CẤM)* |
| Phím đổi dạng kết quả | **`S⇔D`** | `S⇔D` | `S⇔D` | `FORMAT` *(CẤM)* |
| Phím `ALPHA` | **Có** | Có | Có | **Không có** |
| Phím `x` độc lập | **Có** | Có | Không (`ALPHA + )`) | Có |
| Phím `STO` / `RECALL` | **`STO` nổi**, `SHIFT+STO` = `RECALL` | `STO` nổi, `SHIFT+STO` = `RECALL` | `RCL` nổi, `SHIFT+RCL` = `STO` | Phím `VARIABLE` |
| Chế độ `Spreadsheet` | **KHÔNG CÓ** *(CẤM)* | Có (MENU 8) | Không có | Có |
| Xuất `QR Code` | **KHÔNG CÓ** *(CẤM)* | Có (`SHIFT+OPTN`) | Không có | Có |
| Chế độ `Verify` (Đúng/Sai) | **Có (`MENU B`)** | Không có | Có (`MODE 4`) | Có |
| Chế độ `Ratio` (Tỉ lệ thức) | **Có (`MENU C`)** | Có (`MENU C`) | Có (`MODE` tr.2) | Có |
| Ma trận tối đa | **4 × 4 (`MatA–MatD`)** | 4 × 4 (`MatA–MatD`) | 3 × 3 (`MatA–MatC`) | 4 × 4 (`MatA–MatD`) |
| Hệ PT / Đa thức / BPT tối đa | **4 ẩn / Bậc 4 / Bậc 4** | 4 ẩn / Bậc 4 / Bậc 4 | 3 ẩn / Bậc 3 / Bậc 3 | 4 ẩn / Bậc 4 / Bậc 4 |
| Tứ phân vị (`Q1, Med, Q3`) | **Có** | Có | Không | Có |
| Bảng giá trị `Table` | **45 dòng (1 hàm) / 30 dòng (2 hàm)** | 45 / 30 dòng | 30 dòng (1 hàm) / 20 dòng (2 hàm) | 45 / 30 dòng |
| Đa câu lệnh (`:`) | **Có (`ALPHA + ∫dx`)** | Có | Có | Bỏ (trừ bản CN CW) |
| Phím `×10^x` | Gắn chặt với literal số (`1÷2×10³ = 5×10⁻⁴`) | Gắn chặt với literal số | Gắn chặt với literal số | Tách thành `× 10^` (khác ưu tiên!) |

---

## 2. Những lỗi nhầm lẫn kinh điển AI thường mắc phải (Checklist cấm)

1. **Nhầm `MENU 8` là `Spreadsheet`:** Trên fx-991EX, `MENU 8` là `Spreadsheet` và `MENU 9` là `Table`, `MENU A` là `Equation/Func`. Trên **fx-580VN X**, **KHÔNG CÓ Spreadsheet** — do đó:
   - `MENU 8` = **Table**
   - `MENU 9` = **Equation/Func**
   - `MENU A` = **Inequality**
   - `MENU B` = **Verify**
   - `MENU C` = **Ratio**
2. **Nhầm `SHIFT + RCL` để lưu biến:** Đó là **fx-570VN PLUS**. Trên **fx-580VN X**, phím **`STO`** nằm nổi (nhấn trực tiếp `STO` rồi chọn phím biến `A–F, x, y, z, M`), còn `SHIFT + STO` là **`RECALL`** để xem danh sách biến.
3. **Nhầm `SHIFT + 1/2/4/5` để mở menu Stat/Complex/Matrix/Vector:** Đó là **fx-570VN PLUS**. Trên **fx-580VN X**, tất cả menu ngữ cảnh theo chế độ đều mở bằng duy nhất phím **`OPTN`**.
4. **Nhầm `MODE 5` để giải phương trình:** Đó là **fx-570VN PLUS**. Trên **fx-580VN X**, giải phương trình là **`MENU 9`**.
5. **Nhầm bấm `EXE` / `CATALOG` / `FORMAT` / `HOME`:** Đó là **fx-880BTG** (ClassWiz CW). Trên **fx-580VN X**, dùng **`=`**, **`OPTN`**, **`S⇔D`**, **`MENU`**.
6. **Nhầm số lượng dòng của `Table`:** fx-580VN X hỗ trợ **45 dòng** (chế độ `f(x)`) hoặc **30 dòng** (chế độ `f(x), g(x)`), không phải 30/20 dòng như fx-570VN PLUS.
