# 11. Chế độ `B: Verify` (Kiểm tra) & `C: Ratio` (Tỷ lệ)

## 1. Phương thức `B: Verify` (Kiểm tra tính đúng/sai)

Chỉ báo trên màn hình: **`VERIFY`**.

Dùng để kiểm chứng biểu thức đẳng thức hoặc bất đẳng thức có đúng hay không. Kết quả trả về **`TRUE`** hoặc **`FALSE`**.

### Toán tử quan hệ (`OPTN`)
| Phím | Ký hiệu | Ý nghĩa |
| :--: | :-----: | ------- |
| `1` | `=` | Bằng nhau |
| `2` | `≠` | Khác nhau |
| `3` | `>` | Lớn hơn |
| `4` | `<` | Nhỏ hơn |
| `5` | `≥` | Lớn hơn hoặc bằng |
| `6` | `≤` | Nhỏ hơn hoặc bằng |

### Quy tắc & giới hạn
- Có thể kết nối nhiều biểu thức dạng chuỗi (ví dụ `1 < 2 < 3`).
- Không hỗ trợ: đa câu lệnh (`:`), hàm `Pol`/`Rec`, `÷R`, `FACT`, `CALC`, `SOLVE`.
- So sánh số thực được đánh giá dựa trên độ chính xác tính toán nội bộ của máy (có thể lưu ý sai số làm tròn khi so sánh biểu thức số vô tỷ/lượng giác phức tạp).

---

## 2. Phương thức `C: Ratio` (Tính tỷ lệ thức)

Giải nhanh bài toán tìm `X` trong hai dạng tỷ lệ thức cơ bản:

| Phím | Dạng tỷ lệ thức | Công thức nghiệm |
| :--: | --------------- | ---------------- |
| `1` | `A : B = X : D` | `X = (A × D) / B` |
| `2` | `A : B = C : X` | `X = (B × C) / A` |

### Quy trình
1. Vào `MENU` → `C` (`x⁻¹`).
2. Chọn dạng `1` hoặc `2`.
3. Nhập các hệ số đã biết (nhấn `=` sau mỗi hệ số).
4. Nhấn `=` lần nữa để hiển thị giá trị `X`.
5. Nếu mẫu số tương ứng (`B` ở dạng 1 hoặc `A` ở dạng 2) bằng `0`, máy báo **`Math ERROR`**.
