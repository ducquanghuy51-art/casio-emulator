# casio-emulator

Dự án xây dựng trình giả lập máy tính khoa học **CASIO fx-580VN X (ClassWiz)** kèm bộ **đặc tả kỹ thuật cấp độ trình giả lập** và **bộ kiểm thử tuân thủ tự động (Conformance Test Suite)** bao phủ đầy đủ 12 phương thức tính toán.

## Cấu trúc dự án

```text
casio-emulator/
├── README.md
├── casio-fx580vnx-kb/                           # Bộ tri thức chuẩn SSOT (machine-readable + kiểm định chéo)
│   ├── 00-raw-sources/                          # Nguồn gốc PDF VI/EN chính hãng & ảnh đối chứng
│   ├── 01-schemas/                              # 4 JSON Schema (Draft 2020-12)
│   ├── 02-core-data/                            # 7 tệp JSON SSOT (50 phím, 12 chế độ, SETUP/OPTN, 47 hằng số, 40 đơn vị, lỗi, chỉ báo)
│   ├── 03-specs/                                # 4 đặc tả toàn cục + 12 đặc tả chế độ chuẩn 7 mục
│   ├── 04-rules/                                # Chuẩn ký hiệu phím, thuật ngữ VI↔EN, phân biệt dòng máy
│   ├── 05-golden-tests/                         # 5 bộ kịch bản kiểm thử vàng (36 test case)
│   └── scripts/                                 # 3 script Node.js ESM kiểm định & xuất ngữ cảnh AI
├── docs/
│   └── functions/                               # Đặc tả kỹ thuật toàn diện CASIO fx-580VN X
│       ├── README.md                            # Mục lục tổng hợp & bảng 12 chế độ MENU
│       ├── 01-overview-and-specs.md             # Phần cứng, LCD 192×63, status bar, ma trận 50 phím
│       ├── 02-setup-and-modes.md                # Máy trạng thái 12 chế độ, 14 mục SETUP & RESET
│       ├── 03-input-display-and-memory.md       # MathI/LineI, UNDO/INS, MathO, S⇔D, Fix/Sci/Norm, Bộ nhớ
│       ├── 04-basic-and-arithmetic.md           # Phân số, tuần hoàn, %, °′″, FACT, ÷R, nPr/nCr, GCD/LCM
│       ├── 05-scientific-functions.md           # Lượng giác & bảng góc đặc biệt, hyperbolic, ∫, d/dx, CALC, SOLVE
│       ├── 06-constants-and-conversions.md      # 47 hằng số khoa học (CODATA 2014) & 40 đổi đơn vị
│       ├── 07-complex-and-base-n.md             # Chế độ Complex & Base-N (32-bit bù 2)
│       ├── 08-matrix-and-vector.md              # Chế độ Matrix (4×4) & Vector (2D/3D)
│       ├── 09-statistics-and-distribution.md    # Chế độ Statistics (Q1/Med/Q3, 7 hồi quy) & Distribution
│       ├── 10-table-equation-inequality.md      # Chế độ Table, Equation/Func (2–4) & Inequality (2–4)
│       ├── 11-verify-and-ratio.md               # Chế độ Verify & Ratio
│       ├── 12-technical-specs-and-errors.md     # Ưu tiên 13 mức, ngăn xếp, miền hàm & 10 mã lỗi
│       └── 13-emulator-architecture-and-testing.md  # Kiến trúc phần mềm & hợp đồng kiểm thử
└── tests/
    └── conformance/                             # Bộ kiểm thử tuân thủ máy đọc được (12 suites, 161 ca)
        ├── README.md
        ├── schema.json
        ├── runner.mjs                           # Trình kiểm tra & chạy test (Node.js)
        ├── adapter-template.mjs                 # Mẫu adapter đấu nối engine mô phỏng
        ├── data/
        │   ├── constants-47.json                # Bảng JSON 47 hằng số khoa học
        │   └── conversions-40.json              # Bảng JSON 40 phép chuyển đổi đơn vị
        └── suites/                              # 12 bộ test vector JSON bao phủ đủ 12/12 chế độ
```

## Kiểm tra nhanh bộ tri thức & bộ kiểm thử

```bash
# Kiểm định bộ tri thức SSOT (casio-fx580vnx-kb)
node casio-fx580vnx-kb/scripts/validate-schemas.mjs
node casio-fx580vnx-kb/scripts/verify-key-tokens.mjs
node casio-fx580vnx-kb/scripts/export-context.mjs

# Kiểm định bộ kiểm thử tuân thủ (tests/conformance)
node tests/conformance/runner.mjs --validate
```

## Tài liệu chính

- Bộ tri thức chuẩn SSOT: [casio-fx580vnx-kb/README.md](./casio-fx580vnx-kb/README.md)
- Mục lục đặc tả chức năng: [docs/functions/README.md](./docs/functions/README.md)
- Kiến trúc trình giả lập & chiến lược kiểm thử: [docs/functions/13-emulator-architecture-and-testing.md](./docs/functions/13-emulator-architecture-and-testing.md)
- Hướng dẫn chạy bộ kiểm thử tuân thủ: [tests/conformance/README.md](./tests/conformance/README.md)

## Nguồn tham khảo

- [CASIO Support — Hướng dẫn sử dụng chính thức fx-580VN X (Tiếng Việt)](https://support.casio.com/global/vi/fx/manual/fx-580VNX_VI/)
- [CASIO International — fx-580VN X Product Specifications](https://www.casio.com/intl/scientific-calculators/product.FX-580VNX/)
