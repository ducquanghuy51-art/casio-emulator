# Chế độ 7: `Distribution` (Phân phối)

> Trạng thái xác thực: `VERIFIED_OFFICIAL` (đối chiếu trực tiếp trang Tính toán phân phối chính thức Casio fx-580VN X).

## 1. Định danh & Truy cập
- **`mode_id`:** `MODE_7_DISTRIBUTION`
- **Mã `MENU`:** `7` (Hàng 2, Cột 3)
- **Chuỗi phím chuẩn:** `[MENU] [7]` (`KEY_MENU`, `KEY_7`)
- **Tên giao diện:** EN: `Distribution` | VI: `Phân phối`

## 2. Tiền điều kiện & Cài đặt ảnh hưởng (`SETUP`)
- `3: Number Format` (`Fix`/`Sci`/`Norm`), `Decimal Mark`, `Digit Separator` điều khiển định dạng hiển thị xác suất đầu ra `p` và giá trị `x_Inv`.
- `Angle Unit` không ảnh hưởng tới các hàm phân phối.

## 3. Phạm vi & Giới hạn cứng
- **7 hàm phân phối xác suất:**
  - Trang 1:
    1. `1: Normal PD` — mật độ xác suất chuẩn $f(x) = \frac{1}{\sigma\sqrt{2\pi}} e^{-\frac{(x-\mu)^2}{2\sigma^2}}$ (tham số: `x`, `σ`, `μ`).
    2. `2: Normal CD` — xác suất tích lũy chuẩn $P(\text{Lower} \le X \le \text{Upper})$ (tham số: `Lower`, `Upper`, `σ`, `μ`).
    3. `3: Inverse Normal` — phân vị trái $x$ sao cho $P(X \le x) = \text{Area}$ (**Left tail**, tham số: `Area`, `σ`, `μ`).
    4. `4: Binomial PD` — xác suất nhị thức $P(X = x) = \binom{N}{x} p^x (1-p)^{N-x}$ (tham số: `x` dạng List/Var, `N`, `p`).
  - Trang 2:
    1. `1: Binomial CD` — tích lũy nhị thức $P(X \le x)$ (`x` List/Var, `N`, `p`).
    2. `2: Poisson PD` — xác suất Poisson $P(X = x) = \frac{\lambda^x e^{-\lambda}}{x!}$ (`x` List/Var, `λ`).
    3. `3: Poisson CD` — tích lũy Poisson $P(X \le x)$ (`x` List/Var, `λ`).
- **Giá trị ban đầu** (ảnh ở fx-580VNX_VI.pdf tr. 157): `σ = 1`, các tham số khác bằng `0`.
- **Màn hình danh sách (`1: List`)** cho Binomial/Poisson: nhập tối đa **45** giá trị `x`.

## 4. Cây menu phụ `OPTN`
- `1: Select Type` — chọn lại 1 trong 7 kiểu phân phối.
- `2: Editor` — chỉ có ở màn hình danh sách: `1: Insert Row`, `2: Delete All` (fx-580VNX_VI.pdf tr. 156, 158).

## 5. Tương tác bộ nhớ & biến
- Kết quả ở chế độ nhập `Variable` (và kết quả Normal PD/CD/Inverse) tự lưu vào **`Ans`** và có thể lưu vào biến `A–F, x, y, z, M` bằng `[STO]`.
- Khi thoát `MODE_7_DISTRIBUTION`: danh sách `List` bị xóa, biến nhớ giữ nguyên.

## 6. Các trường hợp biên & Mã lỗi đặc thù (Edge Cases)
- `σ ≤ 0` trong các phân phối chuẩn → **`Math ERROR`**.
- `Normal CD` với `Lower ≥ Upper` → trả về **`0`** (`NEEDS_HARDWARE_CHECK` xác nhận trường hợp `Lower > Upper` trả `0` trên máy thật).
- `Inverse Normal` nhận `0 ≤ Area ≤ 1` (fx-580VNX_VI.pdf tr. 157): `Area = 0` cho `-9.99×10^99` (ảnh `33-dist-inverse-normal-area-0.png`), `Area = 1` cho `9.99×10^99` (suy ra từ đối xứng, `NEEDS_HARDWARE_CHECK`). Ngoài khoảng này → **`Math ERROR`**.
- `Binomial`: `p < 0` hoặc `p > 1` hoặc `N` không nguyên dương → **`Math ERROR`**.
- `Poisson`: `λ ≤ 0` hoặc `x < 0` → **`Math ERROR`**.
- Tham số quá lớn làm quá trình tính tích lũy không kịp hội tụ → **`Time Out`**.

## 7. Ví dụ thao tác chuẩn hóa

### Ví dụ 1 — Phân phối tích lũy chuẩn `Normal CD` trên `[-1, 1]` (`σ = 1, μ = 0`)
```text
Preconditions:
- Mode: MODE_7_DISTRIBUTION (7: Distribution)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- **Chuỗi phím:** `[MENU]` `[7]` `[2] (Normal CD)` `[(-)]` `[1]` `[=]` `[1]` `[=]` `[1]` `[=]` `[0]` `[=]` `[=]`
  - Tokens: `KEY_MENU`, `KEY_7`, `KEY_2`, `KEY_NEG`, `KEY_1`, `KEY_EQ`, `KEY_1`, `KEY_EQ`, `KEY_1`, `KEY_EQ`, `KEY_0`, `KEY_EQ`, `KEY_EQ`
- **Màn hình trung gian:** `Lower = -1`, `Upper = 1`, `σ = 1`, `μ = 0`.
- **Kết quả:** `p ≈ 0.6826894921`.

### Ví dụ 2 — Xác suất nhị thức dạng danh sách (`Binomial PD`, ví dụ chính thức CASIO)
```text
Preconditions:
- Mode: MODE_7_DISTRIBUTION (7: Distribution)
- Angle Unit: Deg
- Input/Output: MathI/MathO
```
- **Chuỗi phím:** `[MENU]` `[7]` `[4] (Binomial PD)` `[1] (List)` → nhập `x = 10, 11, 12, 13, 14` → `[=]` → nhập `N = 15`, `p = 0.6` → `[=]` `[=]`.
- **Màn hình trung gian:** Bảng danh sách `x` 5 phần tử → màn hình nhập `N=15`, `p=0.6`.
- **Kết quả:** Cột `P`: `0.1859378448`, `0.1267758032`, `0.06338790162`, `0.02194196595`, `0.004701849846`.
