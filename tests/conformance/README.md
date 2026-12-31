# CASIO fx-580VN X Conformance Test Suite

Bộ kiểm thử chuẩn hóa (độc lập với ngôn ngữ/framework cài đặt) dùng để kiểm chứng độ đúng đắn của ứng dụng mô phỏng **CASIO fx-580VN X** dựa trên đặc tả tại [`docs/functions/`](../../docs/functions/README.md).

## Cấu trúc

```text
tests/conformance/
├── README.md
├── schema.json                  # JSON Schema cho định dạng test suite
├── runner.mjs                   # Trình kiểm tra tính toàn vẹn & chạy test đối chiếu (Node.js >= 18)
├── adapter-template.mjs         # Khuôn mẫu adapter để đấu nối engine mô phỏng của bạn
├── data/
│   ├── constants-47.json        # 47 hằng số khoa học chính thức (CODATA 2014)
│   └── conversions-40.json      # 40 phép chuyển đổi đơn vị chính thức (NIST SP 811)
└── suites/
    ├── 01-precedence-and-arithmetic.json
    ├── 02-fractions-recurring-sexagesimal.json
    ├── 03-scientific-and-exact-matho.json
    ├── 04-calculus-calc-solve.json
    ├── 05-constants-and-conversions.json
    ├── 06-complex-mode.json
    ├── 07-base-n-mode.json
    ├── 08-matrix-and-vector.json
    ├── 09-statistics-and-distribution.json
    ├── 10-table-equation-inequality.json
    ├── 11-verify-and-ratio.json
    └── 12-memory-setup-errors-stacks.json
```

## Cách sử dụng

### 1. Kiểm tra tính toàn vẹn dữ liệu & bộ test
```bash
node tests/conformance/runner.mjs --validate
```
Lệnh này tự động kiểm tra:
- Đủ **47 hằng số khoa học** (CODATA 2014) kèm kiểm chứng đồng nhất vật lý (`1/√(ε₀μ₀) ≈ c₀`, `h/(2π) ≈ ħ`).
- Đủ **40 phép chuyển đổi đơn vị** (NIST SP 811) kèm kiểm chứng từng cặp thuận–nghịch nhân nhau bằng `1`.
- Hợp lệ schema, không trùng ID, tồn tại toàn bộ `specRefs`, và bao phủ đủ **12/12 chế độ** của fx-580VN X.

### 2. Chạy kiểm thử đối chiếu với trình giả lập của bạn
Tạo tệp adapter theo mẫu [`adapter-template.mjs`](./adapter-template.mjs), sau đó chạy:

```bash
# Chạy toàn bộ 12 bộ kiểm thử
node tests/conformance/runner.mjs --adapter ./src/test-adapter.mjs

# Chạy riêng một bộ trong lúc phát triển
node tests/conformance/runner.mjs --adapter ./src/test-adapter.mjs --suite 01-precedence-and-arithmetic
```
