# 02. Máy trạng thái 12 Chế độ (`MENU`), Cài đặt (`SETUP`) & `RESET`

## 1. Máy trạng thái 12 phương thức tính toán (`MENU`)

Khi nhấn `MENU`, màn hình hiển thị lưới `4 × 3` biểu tượng:

```text
+-------------+-------------+-------------+-------------+
| 1:Calculate | 2:Complex   | 3:Base-N    | 4:Matrix    |
+-------------+-------------+-------------+-------------+
| 5:Vector    | 6:Statistics| 7:Distrib.  | 8:Table     |
+-------------+-------------+-------------+-------------+
| 9:Eqn/Func  | A:Inequality| B:Verify    | C:Ratio     |
+-------------+-------------+-------------+-------------+
```

### Quy tắc điều hướng `MENU`
- Dùng `▲ ▼ ◀ ▶` để di chuyển ô chọn (có cuộn vòng ngang/dọc) và nhấn `=` để xác nhận.
- Hoặc nhấn thẳng phím tắt: `1`–`9`, `(-)` (`A`), `°′″` (`B`), `x⁻¹` (`C`).
- Nhấn `AC` để đóng `MENU` và giữ nguyên chế độ hiện tại.

### Quy tắc bảo toàn & xóa trạng thái khi chuyển chế độ

Đây là chi tiết rất dễ bị sai khi viết emulator:

| Dữ liệu | Khi đổi chế độ (ví dụ `Calculate → Matrix → Calculate`) | Khi tắt nguồn (`OFF` / Auto Power Off) |
| ------- | ------------------------------------------------------- | -------------------------------------- |
| Cài đặt `SETUP` | **Giữ nguyên** | **Giữ nguyên** |
| Biến `A–F, x, y, z` và `M` | **Giữ nguyên** | **Giữ nguyên** |
| `Ans` / `PreAns` | **Giữ nguyên** (riêng vào `Base-N`, `Ans` chuyển sang ngữ cảnh số nguyên Base-N) | **Giữ nguyên** |
| Lịch sử phép tính (Calculation History) | **Bị xóa** khi chuyển chế độ | **Bị xóa** |
| Dữ liệu ma trận (`MatA–MatD`, `MatAns`) | **Bị xóa** khi rời `Matrix` *(hoặc mất khi tắt máy trên một số phiên bản — theo chuẩn ClassWiz, dữ liệu Matrix/Vector/Stat/Table bị xóa khi đổi chế độ hoặc tắt nguồn)* | **Bị xóa** |
| Dữ liệu véc-tơ (`VctA–VctD`, `VctAns`) | **Bị xóa** khi rời `Vector` | **Bị xóa** |
| Dữ liệu bảng thống kê (`Statistics`) | **Bị xóa** khi rời `Statistics` hoặc đổi kiểu thống kê (`Select Type`) | **Bị xóa** |
| Hàm `f(x)`, `g(x)` và bảng `Table` | **Bị xóa** khi rời `Table` | **Bị xóa** |
| Hệ số phương trình / bất phương trình / tỷ lệ | **Bị xóa** khi rời chế độ hoặc đổi bậc/số ẩn | **Bị xóa** |

---

## 2. Toàn bộ Menu Cài đặt (`SHIFT` + `MENU` → `SETUP`)

Dấu `◆` biểu thị giá trị mặc định sau `Initialize All` hoặc `RESET → Setup Data`.

### Trang 1

| Phím | Mục (EN / VI) | Tùy chọn | Hành vi chi tiết |
| :--: | ------------- | -------- | ---------------- |
| `1` | `Input/Output` / `Nhập/Xuất` | `1: MathI/MathO` ◆ | Nhập mẫu 2D SGK; xuất phân số, căn thức (`√`), `π` nếu thỏa điều kiện, ngược lại xuất thập phân |
| | | `2: MathI/DecimalO` | Nhập mẫu 2D SGK; **luôn** xuất số thập phân (không tự hiện `√`/`π`/phân số; vẫn bấm `S⇔D` được) |
| | | `3: LineI/LineO` | Nhập tuyến tính 1 dòng; xuất phân số tuyến tính `a┘b` hoặc thập phân (không xuất `√`/`π`) |
| | | `4: LineI/DecimalO` | Nhập tuyến tính 1 dòng; luôn xuất thập phân |
| `2` | `Angle Unit` / `Đơn vị góc` | `1: Degree` ◆ | Chỉ báo `D`; `1 vòng = 360°` |
| | | `2: Radian` | Chỉ báo `R`; `1 vòng = 2π rad` |
| | | `3: Gradian` | Chỉ báo `G`; `1 vòng = 400 grad` |
| `3` | `Number Format` / `Định dạng số` | `1: Fix` (`0`–`9`) | Chỉ báo `FIX`; làm tròn hiển thị đúng `n` chữ số sau dấu thập phân; không làm tròn giá trị nội bộ |
| | | `2: Sci` (`0`–`9`) | Chỉ báo `SCI`; hiển thị `n` chữ số có nghĩa (Lưu ý: nhập `0` nghĩa là **10 chữ số có nghĩa**!) |
| | | `3: Norm` → `1: Norm 1` ◆ | Dạng khoa học `×10^k` khi `|x| < 10⁻²` (`0.01`) hoặc `|x| ≥ 10¹⁰` |
| | | `3: Norm` → `2: Norm 2` | Dạng khoa học `×10^k` khi `|x| < 10⁻⁹` hoặc `|x| ≥ 10¹⁰` |
| `4` | `Engineer Symbol` / `Ký hiệu kỹ thuật` | `1: On` / `2: Off` ◆ | Khi `On`, bật chỉ báo **`E`**, tự động hiển thị kết quả với tiền tố SI (`f, p, n, μ, m, k, M, G, T, P, E`) |

### Trang 2

| Phím | Mục (EN / VI) | Tùy chọn | Hành vi chi tiết |
| :--: | ------------- | -------- | ---------------- |
| `1` | `Fraction Result` / `Kết quả phân số` | `1: ab/c` / `2: d/c` ◆ | Chọn xuất hỗn số (`a b/c`) hay phân số thường (`d/c`) khi `|tử| > mẫu` |
| `2` | `Complex` / `Số phức` | `1: a+bi` ◆ / `2: r∠θ` | Áp dụng cho cả `Complex` mode và nghiệm phức của `Equation/Func` mode; hiển thị chỉ báo `i` hoặc `∠` |
| `3` | `Statistics` / `Thống kê` | `1: On` / `2: Off` ◆ | Hiện hoặc ẩn cột `Freq` (tần số) trong Bộ soạn thảo thống kê |
| `4` | `Equation/Func` / `Phương trình/Hàm số` | `1: On` ◆ / `2: Off` | `On`: xuất cả nghiệm phức cho phương trình đa thức; `Off`: ẩn/bỏ qua nghiệm phức (chỉ xuất nghiệm thực hoặc báo không có nghiệm thực) |

### Trang 3

| Phím | Mục (EN / VI) | Tùy chọn | Hành vi chi tiết |
| :--: | ------------- | -------- | ---------------- |
| `1` | `Table` / `Bảng giá trị` | `1: f(x)` / `2: f(x), g(x)` ◆ | `f(x)`: tối đa **45 dòng**; `f(x), g(x)`: tối đa **30 dòng** |
| `2` | `Recurring Dec` / `Thập phân tuần hoàn` | `1: On` ◆ / `2: Off` | Cho phép hiển thị chu kỳ lặp (ví dụ `0.3̇` / `0.(3)`) khi chuyển `S⇔D` |
| `3` | `Decimal Mark` / `Dấu thập phân` | `1: Dot` ◆ / `2: Comma` | **Quan trọng**: Lúc *nhập liệu* luôn hiển thị dấu chấm `.`; cài đặt này áp dụng cho *kết quả hiển thị*. Khi chọn `Dot`: dấu ngăn cách nhiều kết quả (vd `Pol`, `Inequality`) là `,`; khi chọn `Comma`: dấu ngăn cách là `;` |
| `4` | `Digit Separator` / `Phân tách chữ số` | `1: On` / `2: Off` ◆ | Bật/tắt dấu phân cách 3 chữ số (phần nguyên) trên kết quả hiển thị |

### Trang 4

| Phím | Mục (EN / VI) | Tùy chọn | Hành vi chi tiết |
| :--: | ------------- | -------- | ---------------- |
| `1` | `MultiLine Font` / `Phông nhiều dòng` | `1: Normal Font` ◆ / `2: Small Font` | Chỉ ảnh hưởng `LineI/*` (Normal: 4 dòng, Small: 6 dòng) |
| `2` | `Language` / `Ngôn ngữ` | `1: English` / `2: Tiếng Việt` ◆ | Đổi toàn bộ nhãn menu và thông báo hệ thống |
| `3` | `Contrast` / `Độ tương phản` | Thanh trượt `◀` (nhạt) / `▶` (đậm) | Nhấn `AC` để hoàn tất |

---

## 3. Khởi tạo & Đặt lại (`SHIFT` + `9` → `RESET`)

Khi nhấn `SHIFT` + `9`:

| Phím | Mục | Xác nhận | Tác động chính xác |
| :--: | --- | -------- | ------------------ |
| `1` | `Setup Data` | `=`: Yes / `AC`: Cancel | Khôi phục toàn bộ `SETUP` về mặc định `◆` (trừ `Contrast` và đôi khi `Language` giữ theo thiết bị, riêng `Initialize All` đặt lại toàn bộ) |
| `2` | `Memory` | `=`: Yes / `AC`: Cancel | Xóa `Ans`, `PreAns`, `A–F, x, y, z`, `M`, lịch sử phép tính, dữ liệu Matrix/Vector/Stat/Table |
| `3` | `Initialize All` | `=`: Yes / `AC`: Cancel | Thực hiện cả `Setup Data` + `Memory` và chuyển chế độ về `1: Calculate` |

Sau khi nhấn `=` xác nhận, màn hình báo `Reset All?` → `Complete` → `Press [AC] Key`.
