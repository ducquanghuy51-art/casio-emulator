# PLAN-002 — Lộ trình Thực thi Từng Vùng, Từng Phím Có Chốt Duyệt Bằng Mắt (`OK` Gate)

- **Mã kế hoạch:** `PLAN-002-2027-01-01-zone-by-zone-ui-extraction-and-build`
- **Tham chiếu thiết kế:** `docs/design/DES-002-2027-01-01-casio-fx580vnx-authentic-ui-and-lcd-spec.md`
- **Báo cáo đánh giá bắt buộc khi hoàn tất:** `docs/reviews/REV-004-<YYYY-MM-DD>-authentic-ui-visual-diff-audit.md`

---

## 1. Quy ước Vận hành Chốt Duyệt (Strict Interactive Gate Rule)

1. **Mỗi bước chỉ làm đúng 1 phạm vi nhỏ** (1 vùng ảnh hoặc 1 cụm phím).
2. **Bằng chứng mắt thấy tai nghe tại mỗi chốt:** Sau mỗi bước, agent PHẢI trình bày:
   - Tệp dữ liệu/code vừa tạo hoặc cập nhật (`file://`).
   - **Ảnh chụp đối chiếu trực quan** (ảnh cắt gốc, bảng mẫu màu hex thực, và từ B2 trở đi: ảnh dựng thực tế đặt **cạnh nhau + chồng mờ 50%** với ảnh gốc `faceplate-ortho-raw.png`).
   - **Bảng kiểm chéo từng phím / từng vùng** (ghi rõ bất kỳ điểm mờ nào cần đối chiếu PDF).
3. **Dừng chờ `OK`:** Cuối mỗi lượt trả lời, agent đề xuất đúng **1 bước tiếp theo** và **KHÔNG tự chạy bước sau** cho tới khi người dùng phản hồi **`OK`** (hoặc yêu cầu sửa lại bước hiện tại).

---

## 2. Lộ trình Chi tiết 10 Bước (`B0 → B10`)

| Bước | Pha | Phạm vi thực hiện cụ thể | Sản phẩm đầu ra để người dùng soi bằng mắt | Tiêu chí để bấm `OK` |
| :---: | :---: | :--- | :--- | :--- |
| **B0** | Pha 1 | **ĐÃ HOÀN TẤT:** Khóa nguồn chính hãng Hướng A (`faceplate-ortho-raw.png` `268×569`, `fx-580VNX_VI.pdf`, 51 ảnh LCD gốc), cập nhật `SOURCE-MANIFEST.json`, lập `DES-002` & `PLAN-002` | `SOURCE-MANIFEST.json`, `DES-002`, `PLAN-002` | Xác nhận đồng ý lộ trình `B1 → B10` |
| **B1** | Pha 2.1 | Viết & chạy `04-verification/scripts/slice-zones.py` cắt `faceplate-ortho-raw.png` thành **5 ảnh phóng to sắc nét có lưới tọa độ `%`** + trích mẫu màu hex tự động | `01-zone-crops/z1..z5.png` + ảnh ghép 5 vùng có thước đo `%` + bảng mã màu hex thực | 5 vùng cắt đúng ranh giới, rõ từng phím, màu hex đúng ảnh gốc |
| **B2** | Pha 2.2 + Preview Z1 | Bóc tách **Vùng Z1 (Vỏ ngoài, viền trắng bạc, mặt vân kim cương, `CASIO`, `fx-580VN X`, `CLASSWIZ` hồng)** vào `geometry.json` & `palette-and-materials.json` → dựng bản xem thử riêng Z1 + chồng ảnh 50% | Blueprint Z1 + ảnh `Z1 Render vs z1-header-bezel.png` (cạnh nhau + chồng 50%) | Khớp bo góc vỏ, màu viền trắng, vị trí/cỡ chữ `CASIO`, `fx-580VN X`, `CLASSWIZ` |
| **B3** | Pha 2.2 + Preview Z2 | Bóc tách **Vùng Z2 (Khung vát LCD & Hệ thống LCD `192×63`)** từ `z2-lcd-frame.png` + 51 PNG gốc (`lcd-layout-tokens.json` + vector 12 icon MENU thật lưới 4×2) → dựng preview Z2 + chồng ảnh 50% với `z2-lcd-frame.png` & `05_Mode_01.png` | `lcd-layout-tokens.json` + ảnh so khớp khung LCD & 6 màn hình chuẩn (2D Math, MENU 4×2, SETUP, Matrix, Equation, Error) | Khớp tỷ lệ khung vát LCD, màu STN, 12 icon MENU 4×2 & 17 chỉ báo |
| **B4** | Pha 2.2 + Preview Z3 | Bóc tách **Vùng Z3 (12 phím điều khiển trên cùng + D-Pad elip 4 cánh)**: `SHIFT`, `ALPHA`, `MENU/SETUP`, `ON`, 4 cánh D-Pad, `OPTN`, `CALC`, `∫■`, `x` + SVG glyph (`∫■`, `d/dx`, `Σ`, `∏`) → dựng preview Z3 + chồng ảnh 50% | `geometry.json` (Z3) + `keycaps-matrix.json` (12 phím Z3) + `key-symbols.svg` (nhóm Z3) + ảnh chồng 50% `z3` | Khớp tâm từng nút tròn, đường kính/góc D-Pad, 4 phím chữ nhật & nhãn vàng/đỏ |
| **B5** | Pha 2.2 + Preview Z4 | Bóc tách **Vùng Z4 (18 phím khoa học — 6 cột × 3 hàng)**: kiểm từng phím một theo `z4-scientific-pad.png` + `fx-580VNX_VI.pdf` + `keymap.json` (đủ 5 lớp mực: trắng / vàng / hồng / tím / xanh dương) + hoàn thiện `key-symbols.svg` → dựng preview Z4 + chồng ảnh 50% | `keycaps-matrix.json` (+18 phím = 30/50) + `key-symbols.svg` (đủ Z4) + bảng kiểm 18 phím + ảnh chồng 50% `z4` | 18/18 phím đúng vị trí, đúng màu chữ, đúng vị trí trái-giữa-phải từng nhãn phụ |
| **B6** | Pha 2.2 + Preview Z5 | Bóc tách **Vùng Z5 (20 phím số & phép toán — 5 cột × 4 hàng)**: kiểm từng phím một (`7–9, DEL, AC, 4–6, ×, ÷, 1–3, +, −, 0, ., ×10ˣ, Ans, =`) + khóa toàn bộ `02-extracted-blueprint/*.json` (50/50 phím) → dựng preview Z5 + chồng ảnh 50% | `keycaps-matrix.json` (50/50 phím) + bảng tổng hợp 50 phím + ảnh chồng 50% `z5` | 20/20 phím đúng kích thước/bo góc, đúng màu xanh `DEL`/`AC` & đủ nhãn phụ |
| **B7** | Pha 3 | **Dựng giao diện hoàn chỉnh Data-Driven (`casio-fx580vnx-ui-spec/src/`)** đọc 100% từ `02-extracted-blueprint/*.json` & `03-svg-glyphs/key-symbols.svg` + nối sống lõi Rust WASM (`@casio/web-sdk`) + xuất bản HTML tương tác để bạn bấm thử trực tiếp | `casio-fx580vnx-ui-spec/src/*` + bản HTML tương tác chạy WASM thật | Toàn bộ 50 phím bấm hoạt động thật, không hardcode layout/label |
| **B8** | Pha 4 | Viết & chạy **`04-verification/scripts/visual-diff.mjs` (Playwright)** render toàn máy đúng kích thước `faceplate-ortho-raw.png`, tạo `rendered-output.png`, `side-by-side.png`, `overlay-diff-50pct.png`, viết `04-verification/audit-report.md` và chạy **≥ 2 vòng tự sửa sai lệch** | `rendered-output.png`, `overlay-diff-50pct.png`, `audit-report.md` (Vòng 1 & Vòng 2+) | Sai lệch mọi vùng `Z1–Z5` ≤ 2 px, `0` clipping, `0` sai nhãn |
| **B9** | Mở rộng Multi-UI | Bọc vỏ **Đa giao diện & Đa thiết bị** quanh thân máy nguyên bản đã khóa (Desktop Studio có Presenter LCD + Keylog + Lịch sử, Tablet, Mobile 1 tay, Compact + Skin tùy chọn) | Vỏ ứng dụng đa thiết bị + bản HTML tương tác cập nhật | Giữ 100% layout 50 phím chuẩn gốc, chuyển mượt giữa các chế độ thiết bị |
| **B10** | Nghiệm thu | Chạy `npm run test:all` (G1→G7 + Visual Gate V1→V5), viết báo cáo **`docs/reviews/REV-004-...md`** theo `AGENTS.md`, commit & push lên GitHub | `REV-004`, commit sạch trên `origin/main` | 100% Gate PASS, sẵn sàng đóng gói Web / Tauri v2 |

---

## 3. Lưu ý Kỹ thuật & Công cụ Xác minh

- **Kiểm tra Playwright / Chromium:** Môi trường đã có sẵn Chrome/Chromium qua `chrome-devtools` và Node.js 22; tại **B8** sẽ kiểm tra Playwright (nếu mạng cho phép cài nhẹ hoặc dùng chính Chrome headless/CDP sẵn có để render pixel-exact không sai 1px).
- **Trình bày ảnh cho người dùng duyệt trên Cloud:** Ở mỗi chốt `B1 → B8`, ảnh so sánh (`zone-crop`, `side-by-side`, `overlay-diff-50pct`) sẽ được lưu vào thư mục dự án **và** hiển thị trực quan qua trang xem kiểm định HTML tự chạy (hoặc ảnh artifact) để bạn soi từng pixel ngay trong cuộc trò chuyện Cloud.
- **Kỷ luật sửa khi bị phát hiện sai lệch:** Nếu ở bất kỳ bước nào bạn chỉ ra sai dù chỉ 1 nhãn phím, 1 sắc độ màu hay lệch vài pixel, ta sửa trực tiếp trong `02-extracted-blueprint/` rồi xuất lại ảnh chồng 50% cho tới khi bạn bấm `OK` mới sang bước kế tiếp.
