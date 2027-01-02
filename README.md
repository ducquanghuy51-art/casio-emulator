# casio-emulator

Dự án xây dựng trình giả lập máy tính khoa học **CASIO fx-580VN X (ClassWiz)** hiệu năng cao, chạy đa nền tảng (**tích hợp Web qua WebAssembly**, và **ứng dụng độc lập tốc độ mã máy trên Android, iOS, PC Windows/Linux, macOS qua Native FFI**) từ **1 lõi Rust duy nhất (`casio-core`)**, dựa trên **Bộ Tri thức Chuẩn SSOT** và **Hệ thống Kiểm thử Nghiêm ngặt 7 tầng (`G1 → G7`)**.

## Cấu trúc dự án

```text
casio-emulator/
├── AGENTS.md                                    # Quy tắc vận hành, quy ước đặt tên docs & quy trình Design → Plan → Review
├── README.md
├── casio-fx580vnx-kb/                           # Bộ tri thức chuẩn SSOT duy nhất cho Casio fx-580VN X
│   ├── 00-raw-sources/                          # Nguồn gốc PDF VI/EN chính hãng & ảnh đối chứng
│   ├── 01-schemas/                              # 4 JSON Schema (Draft 2020-12)
│   ├── 02-core-data/                            # 7 tệp JSON SSOT (50 phím, 12 chế độ, SETUP/OPTN, 47 hằng số, 40 đơn vị, lỗi, chỉ báo)
│   ├── 03-specs/                                # 4 đặc tả hành vi toàn cục + 12 đặc tả chế độ chuẩn 7 mục
│   ├── 04-rules/                                # Chuẩn ký hiệu phím, thuật ngữ VI↔EN, phân biệt dòng máy
│   ├── 05-golden-tests/                         # 5 bộ kịch bản kiểm thử vàng theo chuỗi phím (36 test case)
│   └── scripts/                                 # 3 script Node.js ESM kiểm định chéo & xuất ngữ cảnh AI
├── docs/
│   ├── emulator-architecture.md                 # Tổng quan kiến trúc 7 lớp & chiến lược kiểm thử
│   ├── architecture-axes.md                     # Cấu trúc thư mục 4 trục Backend/Faceplate/LCD/Shell (sinh bằng `npm run docs:axes`)
│   ├── design/                                  # Tài liệu thiết kế (DES-<STT>-<YYYY-MM-DD>-<slug>.md)
│   │   └── DES-001-2026-12-31-backend-engine-and-strict-testing.md
│   ├── plans/                                   # Kế hoạch thực thi (PLAN-<STT>-<YYYY-MM-DD>-<slug>.md)
│   │   └── PLAN-001-2026-12-31-backend-engine-implementation.md
│   └── reviews/                                 # Báo cáo đánh giá sau thực thi (REV-<STT>-<YYYY-MM-DD>-<slug>.md)
└── tests/
    └── conformance/                             # Bộ kiểm thử tuân thủ máy đọc được (12 suites, 161 test case)
        ├── README.md
        ├── schema.json
        ├── runner.mjs                           # Trình kiểm tra & chạy test (đọc thẳng hằng số/đơn vị từ SSOT)
        ├── adapter-template.mjs                 # Mẫu adapter đấu nối engine mô phỏng
        └── suites/                              # 12 bộ test vector JSON bao phủ đủ 12/12 chế độ
```

## Kiểm tra nhanh bộ tri thức & bộ kiểm thử

```bash
# 1. Kiểm định bộ tri thức SSOT (casio-fx580vnx-kb)
node casio-fx580vnx-kb/scripts/validate-schemas.mjs
node casio-fx580vnx-kb/scripts/verify-key-tokens.mjs
node casio-fx580vnx-kb/scripts/export-context.mjs

# 2. Kiểm định bộ kiểm thử tuân thủ (tests/conformance)
node tests/conformance/runner.mjs --validate
```

## Tài liệu chính

- Quy tắc vận hành & quy trình dự án: [AGENTS.md](./AGENTS.md)
- Bộ tri thức chuẩn SSOT (Single Source of Truth): [casio-fx580vnx-kb/README.md](./casio-fx580vnx-kb/README.md)
- Thiết kế Backend Engine & Kiểm thử Nghiêm ngặt: [docs/design/DES-001-2026-12-31-backend-engine-and-strict-testing.md](./docs/design/DES-001-2026-12-31-backend-engine-and-strict-testing.md)
- Kế hoạch thực thi Backend (`M0 → M7`): [docs/plans/PLAN-001-2026-12-31-backend-engine-implementation.md](./docs/plans/PLAN-001-2026-12-31-backend-engine-implementation.md)
- Tổng quan kiến trúc & hướng dẫn kiểm thử: [docs/emulator-architecture.md](./docs/emulator-architecture.md) · [tests/conformance/README.md](./tests/conformance/README.md)

## Nguồn tham khảo

- [CASIO Support — Hướng dẫn sử dụng chính thức fx-580VN X (Tiếng Việt)](https://support.casio.com/global/vi/fx/manual/fx-580VNX_VI/)
- [CASIO International — fx-580VN X Product Specifications](https://www.casio.com/intl/scientific-calculators/product.FX-580VNX/)
