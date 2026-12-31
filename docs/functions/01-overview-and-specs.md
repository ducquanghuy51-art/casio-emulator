# 01. Tổng quan & Đặc tả Phần cứng — CASIO fx-580VN X

## 1. Thông tin chung

| Thuộc tính | Giá trị |
| ---------- | ------- |
| Tên sản phẩm | CASIO fx-580VN X (ClassWiz series) |
| Phân loại | Máy tính khoa học không lập trình (Non-Programmable), không vẽ đồ thị (Non-Graphing) |
| Số chức năng | **521 tính năng** |
| Số chữ số hiển thị | `10 + 2` (10 chữ số phần định trị + 2 chữ số số mũ) |
| Màn hình | LCD ma trận điểm độ phân giải cao, hỗ trợ **Natural Textbook Display** (hiển thị tự nhiên như sách giáo khoa), menu biểu tượng (Icon menu), dấu phẩy phân cách 3 chữ số |
| Ngôn ngữ giao diện | Song ngữ **Tiếng Anh (English)** và **Tiếng Việt (Tiếng Việt)** |
| Nguồn điện | 1 pin tiểu AAA (R03), tuổi thọ xấp xỉ 2 năm, có tự động tắt nguồn (Auto Power Off) |
| Phím bấm | Phím nhựa, hỗ trợ **2-key rollover** (nhấn nhanh liên tiếp) |
| Phụ kiện | Vỏ cứng trượt (Hard Case) |

## 2. Điểm khác biệt của fx-580VN X so với các dòng ClassWiz khác

Khi xây dựng trình giả lập `casio-emulator` nhắm đúng vào model **fx-580VN X**, cần lưu ý:

- **Không có** chế độ **Spreadsheet** (bảng tính Excel-like chỉ có trên fx-991EX/991DE X/...).
- **Không có** xuất **QR Code** (để phù hợp quy chế thi tại Việt Nam).
- **Có** hỗ trợ ngôn ngữ **Tiếng Việt** trong menu và thông báo.
- **Có** phím nhập biến **`x`** tách riêng độc lập.
- **Có** thống kê tứ phân vị (`Q1`, `Med`, `Q3`) và kiểm tra đúng/sai (`Verify`), giải tỷ lệ (`Ratio`), giải hệ 4 ẩn, phương trình & bất phương trình bậc 4.
- **Không có** bảng tuần hoàn nguyên tố (Periodic Table).

## 3. Các nhóm phím chức năng chính

| Phím | Màu / Kiểu | Chức năng |
| ---- | ---------- | --------- |
| `SHIFT` | Chữ vàng | Kích hoạt chức năng phụ màu vàng in phía trên phím khác |
| `ALPHA` | Chữ đỏ | Kích hoạt chức năng phụ màu đỏ (chữ cái biến `A–F, x, y, z`, ký hiệu `=`, `:`, ...) |
| `MENU` | Chính | Mở menu biểu tượng chọn 1 trong 12 phương thức tính toán |
| `SHIFT` + `MENU` (`SETUP`) | Phụ (vàng) | Mở menu cài đặt hệ thống |
| `ON` | Chính | Bật máy / Thoát và khôi phục màn hình ở một số ngữ cảnh |
| `SHIFT` + `AC` (`OFF`) | Phụ (vàng) | Tắt nguồn máy |
| `AC` | Chính | Xóa màn hình nhập hiện tại, xóa thông báo lỗi |
| `DEL` | Chính | Xóa ký tự ngay trước con trỏ |
| `SHIFT` + `DEL` (`INS`) | Phụ (vàng) | Chuyển sang chế độ chèn ký tự (trong Line input) |
| `OPTN` | Chính | Mở menu tùy chọn ngữ cảnh theo từng chế độ đang dùng |
| `CALC` | Chính | Gán giá trị cho biến và tính nhanh biểu thức |
| `SHIFT` + `CALC` (`SOLVE`) | Phụ (vàng) | Tìm nghiệm gần đúng phương trình bằng phương pháp số |
| `STO` | Chính | Gán giá trị vào biến nhớ (`A–F, x, y, z, M`) |
| `SHIFT` + `STO` (`RECALL`) | Phụ (vàng) | Xem danh sách giá trị tất cả biến nhớ |
| `ENG` | Chính | Dịch dấu thập phân theo bội số của 3 (ký pháp kỹ thuật `10^{3k}`) |
| `SHIFT` + `ENG` (`←`) | Phụ (vàng) | Dịch dấu thập phân ngược lại trong ký pháp kỹ thuật |
| `S⇔D` | Chính | Chuyển đổi kết quả giữa dạng phân số/căn/π và số thập phân |
| `SHIFT` + `S⇔D` (`a b/c ⇔ d/c`) | Phụ (vàng) | Chuyển đổi giữa hỗn số và phân số tối giản |
| `x` | Chính | Nhập trực tiếp biến `x` (phím riêng của ClassWiz) |
| `(-)` | Chính | Dấu âm đơn ngôi (khác với phép trừ hai ngôi `−`) |
| `=` | Chính | Thực thi phép tính |
| `SHIFT` + `=` (`≈`) | Phụ (vàng) | Ép xuất kết quả dưới dạng thập phân (Decimal) |
| `▲ ▼ ◀ ▶` | Điều hướng | Di chuyển con trỏ, cuộn biểu thức, xem lịch sử phép tính, điều hướng menu |

## 4. Chỉ báo trạng thái trên thanh đầu màn hình (Status Indicators)

| Chỉ báo | Ý nghĩa |
| :-----: | ------- |
| `S` | Đã nhấn `SHIFT`, chờ phím thứ hai |
| `A` | Đã nhấn `ALPHA`, chờ phím nhập chữ/ký hiệu |
| `M` | Có giá trị khác `0` đang lưu trong bộ nhớ độc lập `M` |
| `STO` | Đã nhấn `STO`, đang chờ chọn biến để lưu |
| `D` / `R` / `G` | Đơn vị góc hiện tại: Degree / Radian / Gradian |
| `FIX` | Đang bật làm tròn cố định số chữ số thập phân |
| `SCI` | Đang bật định dạng số chữ số có nghĩa |
| `√` / `Math` | Đang chọn chế độ nhập/xuất `MathI/MathO` hoặc `MathI/DecimalO` |
| `i` | Đang ở chế độ `Complex` (số phức) |
| `▲` / `▼` | Có nội dung ở trên/dưới (lịch sử phép tính hoặc menu) |
| `◀` / `▶` | Dòng biểu thức/kết quả còn nội dung vượt ngoài mép trái/phải |
| `Disp` | Đang ở giữa một đa câu lệnh (`:`), còn câu lệnh kế tiếp chưa hiển thị |
| `f(x)` / `g(x)` | Trong chế độ `Table` |
| `VERIFY` | Trong chế độ `Verify` |
| `RCL` | Đang chờ gọi lại giá trị biến (nếu dùng luồng Recall) |
| `Biểu tượng pin yếu` | Pin sắp hết (hoặc hiển thị cảnh báo nguồn) |
