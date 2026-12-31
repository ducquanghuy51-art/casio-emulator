# Hành vi Toàn cục: Bộ nhớ, Biến & Quy tắc Xóa dữ liệu

> Trạng thái xác thực: `VERIFIED_OFFICIAL`.

## 1. Hệ thống bộ nhớ của Casio fx-580VN X

| Bộ nhớ | Kiểu lưu trữ | Khởi tạo | Thao tác ghi | Thao tác đọc | Chế độ hỗ trợ |
| ------ | ------------ | :------: | ------------ | ------------ | ------------- |
| `Ans` | Thực / Phức / Base-N | `0` | Tự cập nhật sau mọi `[=]` hợp lệ & thao tác `[STO]` | `[Ans]` (`KEY_ANS`) | Calculate, Complex, Base-N, Ratio, Dist |
| `PreAns` | Thực | `0` | Nhận giá trị `Ans` cũ ngay trước khi `Ans` cập nhật | `[ALPHA] [Ans]` | Chỉ `MODE_1_CALCULATE` |
| `A, B, C, D, E, F, x, y, z` | 9 biến (Thực/Phức) | `0` | `<expr> [STO] <phím biến>` *(STO nằm nổi, không cần nhấn `[=]`)* | `[ALPHA] <phím biến>` (riêng `x` có `[x]`) | Mọi chế độ dùng biểu thức |
| `M` | Độc lập (Thực/Phức) | `0` | `[M+]` (cộng dồn), `[SHIFT] [M+]` (`M−`, trừ dồn), `0 [STO] [M+]` (xóa) | `[ALPHA] [M+]` | Calculate, Complex |
| `RECALL` | Danh sách biến | — | — | `[SHIFT] [STO]` (`RECALL`) — xem đồng thời `A–F, x, y, z, M` | Calculate, Complex |
| `MatA`–`MatD`, `MatAns` | Ma trận thực (đến 4×4) | Chưa định nghĩa | `[OPTN]` → Define/Edit; `MatAns` tự cập nhật | `[OPTN]` → `MatA..D` / `MatAns` | Chỉ `MODE_4_MATRIX` |
| `VctA`–`VctD`, `VctAns` | Vectơ thực (2D/3D) | Chưa định nghĩa | `[OPTN]` → Define/Edit; `VctAns` tự cập nhật | `[OPTN]` → `VctA..D` / `VctAns` | Chỉ `MODE_5_VECTOR` |

## 2. Tác dụng phụ đặc biệt lên biến nhớ

- `Pol(x, y)` và `Rec(r, θ)` trong `MODE_1_CALCULATE` **tự động ghi đè** hai biến `x` và `y` bằng hai giá trị đầu ra.
- `CALC` với biểu thức gán `Y = f(X)` (dấu `=` nhập bằng `[ALPHA] [CALC]`) tự động lưu kết quả vào `y`.
- `SOLVE` tự động lưu nghiệm tìm được vào biến đích (mặc định `x`).
- `∫`, `d/dx`, `Σ`, `∏`, `Table` dùng `x` làm biến chạy cục bộ và **không phá hủy** giá trị đã lưu trước đó trong biến `x`.
- `÷R` chỉ lưu **thương `Q`** vào `Ans` (không lưu số dư `R`).

## 3. Ma trận bảo toàn & xóa dữ liệu theo sự kiện

| Sự kiện | `SETUP` | `A–F, x, y, z, M` | `Ans` / `PreAns` | Lịch sử tính toán | `Mat`/`Vct`/`Stat`/`Table`/`Eqn` |
| ------- | :-----: | :---------------: | :--------------: | :---------------: | :------------------------------: |
| Bấm `[AC]` | Giữ | Giữ | Giữ | Giữ | Giữ |
| Đổi chế độ qua `[MENU]` | Giữ | Giữ | Giữ *(trừ `PreAns` ngoài Calc)* | **Xóa** | **Xóa** |
| Tắt nguồn (`[SHIFT] [AC]` / Auto Off 10p) | Giữ | Giữ | Giữ | **Xóa** | **Xóa** |
| `[SHIFT] [9]` → `1: Setup Data` | **Đặt mặc định** | Giữ | Giữ | Giữ | Giữ |
| `[SHIFT] [9]` → `2: Memory` | Giữ | **Xóa về 0** | **Xóa về 0** | **Xóa** | **Xóa** |
| `[SHIFT] [9]` → `3: Initialize All` | **Đặt mặc định** | **Xóa về 0** | **Xóa về 0** | **Xóa** | **Xóa** (+ về `MODE_1_CALCULATE`) |
