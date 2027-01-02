# REV-011: Báo cáo mốc M3 của PLAN-006 — Lưới nhập, form, kết quả

- **Mã báo cáo:** `REV-011` · **Ngày:** `2027-01-02`
- **Kế hoạch:** [`PLAN-006`](../plans/PLAN-006-2027-01-02-lcd-symbols-and-operations-fix.md) mốc M3 · **Thiết kế:** [`DES-006`](../design/DES-006-2027-01-02-engine-screen-view-contract.md)
- **Kết luận:** M3 xong, 9/9 việc, 80/80 kiểm tra đạt. Cả kế hoạch: 21/36 việc, 252/311 kiểm tra. Không mốc nào giảm.

## 1. Đã sửa

| Việc | Sau khi sửa |
| --- | --- |
| T3.1 | `CALC`, `SOLVE` giữ biểu thức ở trên, thanh đen `x =…` ở dưới; kết quả có `x=` và `L-R=` |
| T3.2 | Lưới và kết quả Matrix, Vector có ngoặc; di chuyển được trong `MatAns`, `VctAns` để xem giá trị đầy đủ |
| T3.3 | Bảng hiện số liệu đã nhập; thống kê 1 biến, 2 biến (thêm `Σxy`, `Σx³`, `Σx²y`, `Σx⁴`) và hồi quy chia trang |
| T3.4 | Form và kết quả của 7 loại phân phối; danh sách `x` có cột `P` |
| T3.5 | `f(x)=`, `g(x)=`, `Table Range`, bảng kết quả có cuộn |
| T3.6 | Lưới 2–4 ẩn, đa thức bậc 2–4; nghiệm và cực trị ở dạng phân số, căn |
| T3.7 | Chọn dấu, lưới bậc 2–4; nghiệm dài cuộn bằng `◀` `▶` |
| T3.8 | Lưới và kết quả `X=` |
| T3.9 | Base-N có nhãn hệ, nhị phân 32 bit hai dòng; Verify ghi `True`/`False`; Complex dạng phân số, căn và cực |

Thay đổi đi kèm:

- `MENU`: mũi tên đi vòng giữa ô đầu và ô cuối, theo quyết định của chủ dự án.
- Danh sách `x` của Distribution có thêm `OPTN` › `Editor` (PDF tr. 156, 158). Kho tri thức có thêm ngữ cảnh `distribution_list`, trạng thái `NEEDS_HARDWARE_CHECK`.
- Lỗi trong một ô (ví dụ `1÷0`) quay lại đúng ô đó và giữ nguyên chữ đã gõ.
- Nghiệm phức của đa thức theo cài đặt `a+bi` hoặc `r∠θ`; trước đây luôn hiện `a+bi`.
- Xử lý lưới và kết quả tách khỏi `engine.rs` sang `controller/grids.rs` và `controller/results.rs`.

## 2. Bằng chứng

| Cổng | Kết quả |
| --- | --- |
| `test:ssot`, `test:conformance:validate` | Đạt |
| `cargo clippy -D warnings`, `cargo test --workspace` | Đạt, 123 ca, trong đó 20 ca mới ở `tests/grids_and_results.rs` |
| Conformance | 225/225 native, 225/225 WASM |
| Golden, parity native/WASM | 36/36 ở cả hai bản, trùng từng bit |
| `test:coverage` | Đạt ngưỡng, 91,73% dòng |
| `test:ui:lcd` | 194 màn hình, 256 thanh chỉ báo, 0 pixel lệch |
| `test:ui:integrity`, `test:ui:collision`, `test:platform`, `test:ffi`, `bench:g7` | Đạt |
| WASM | 248,40 KB gzip, ngân sách 250 KB |
| Trình duyệt | `MENU` đi vòng, nghiệm phức, bảng và kết quả Statistics, form Normal CD, lưới MatA hiện đúng |

Kỳ vọng đổi:

- **Ca conformance EQN-005** (x³ − 3x = 0): thứ tự nghiệm đổi sang `-√3, √3, 0` theo ví dụ phương trình bậc ba ở PDF tr. 169.
- **`ui_contract_strict.rs`:** dòng hỏi của `SOLVE` là `x = 0`.
- **`menus_and_lists.rs`:** `MENU` đi vòng thay vì dừng.
- **Cổng `L6b`:** ba ca chờ dấu âm ngắn `−` ở đầu kết quả, theo ảnh `38-eqn-poly2-root-x1.png`.

## 3. Còn tồn

**Rủi ro cho M4, M5: WASM chỉ còn khoảng 1,6 KB.** Cần giảm kích thước hoặc nâng ngân sách trước khi thêm phép toán mới vào engine.

**Tài liệu mâu thuẫn:** với x³ − 3x + 1 = 0, kho tri thức ghi thứ tự nghiệm `1.532; -1.879; 0.347` (`NEEDS_HARDWARE_CHECK`), khác quy tắc suy ra từ PDF tr. 169. Engine theo PDF; kho tri thức chưa sửa.

**Chưa có nguồn, cần máy thật:**

- Nhãn `xInv=` của Inverse Normal.
- Hình chữ số hex đậm `A`, `C`, `D` và các chữ số mũ nhỏ ngoài số `3`: vẽ theo nét của các chữ có ảnh.
- Con trỏ khi đang gõ trong thanh đen của form.
- `S⇔D` trên màn hình nghiệm.
- Góc của dạng cực khi dùng Radian: hiện để số thập phân.
- Trang cuối của `OPTN` trong Matrix, Vector, Statistics, Distribution.
