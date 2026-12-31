# 06. Bảng Đầy đủ 47 Hằng số Khoa học & 40 Phép Chuyển đổi Đơn vị

Tài liệu này trích xuất **chính xác 100%** toàn bộ **47 hằng số khoa học (CODATA 2014)** và **40 phép chuyển đổi đơn vị (NIST SP 811)** tích hợp trên **CASIO fx-580VN X**. Dữ liệu dạng JSON tương ứng nằm tại:
- [`tests/conformance/data/constants-47.json`](../../tests/conformance/data/constants-47.json)
- [`tests/conformance/data/conversions-40.json`](../../tests/conformance/data/conversions-40.json)

---

## 1. 47 Hằng số Khoa học (`SHIFT` + `7` → `CONST`)

Menu danh mục `CONST` gồm **6 nhóm** (trang 1: `1`–`4`, nhấn `▼` sang trang 2: `1`–`2`). Mỗi hằng số hoạt động như một ký hiệu đơn nhất (giống `π`) và tham gia phép nhân ngầm (Mức 7).

### 1.1 Nhóm `1: Universal` (Vũ trụ — 9 hằng số)

| # | Ký hiệu | Tên (EN) | Tên (VI) | Giá trị CODATA 2014 trên fx-580VN X | Đơn vị SI |
| :-: | :-----: | -------- | -------- | ----------------------------------- | --------- |
| 1 | `h` | Planck constant | Hằng số Planck | `6.626070040 × 10⁻³⁴` | `J·s` |
| 2 | `ħ` | Reduced Planck constant (`h/2π`) | Hằng số Planck rút gọn | `1.054571800 × 10⁻³⁴` | `J·s` |
| 3 | `c₀` | Speed of light in vacuum | Tốc độ ánh sáng trong chân không | `299792458` | `m·s⁻¹` |
| 4 | `ε₀` | Electric constant | Hằng số điện môi chân không | `8.854187817 × 10⁻¹²` | `F·m⁻¹` |
| 5 | `μ₀` | Magnetic constant | Hằng số từ thẩm chân không | `1.2566370614 × 10⁻⁶` | `N·A⁻²` |
| 6 | `Z₀` | Characteristic impedance of vacuum | Trở kháng đặc trưng chân không | `376.730313461` | `Ω` |
| 7 | `G` | Newtonian constant of gravitation | Hằng số hấp dẫn Newton | `6.67408 × 10⁻¹¹` | `m³·kg⁻¹·s⁻²` |
| 8 | `lP` | Planck length | Chiều dài Planck | `1.616229 × 10⁻³⁵` | `m` |
| 9 | `tP` | Planck time | Thời gian Planck | `5.39116 × 10⁻⁴⁴` | `s` |

### 1.2 Nhóm `2: Electromagnetic` (Điện từ — 7 hằng số)

| # | Ký hiệu | Tên (EN) | Tên (VI) | Giá trị CODATA 2014 trên fx-580VN X | Đơn vị SI |
| :-: | :-----: | -------- | -------- | ----------------------------------- | --------- |
| 10 | `μN` | Nuclear magneton | Magneton hạt nhân | `5.050783699 × 10⁻²⁷` | `J·T⁻¹` |
| 11 | `μB` | Bohr magneton | Magneton Bohr | `9.274009994 × 10⁻²⁴` | `J·T⁻¹` |
| 12 | `e` | Elementary charge | Điện tích sơ cấp | `1.6021766208 × 10⁻¹⁹` | `C` |
| 13 | `Φ₀` | Magnetic flux quantum | Lượng tử từ thông | `2.067833831 × 10⁻¹⁵` | `Wb` |
| 14 | `G₀` | Conductance quantum | Lượng tử dẫn điện | `7.7480917310 × 10⁻⁵` | `S` |
| 15 | `KJ` | Josephson constant | Hằng số Josephson | `483597.8525 × 10⁹` (`4.835978525 × 10¹⁴`) | `Hz·V⁻¹` |
| 16 | `RK` | von Klitzing constant | Hằng số von Klitzing | `25812.8074555` | `Ω` |

### 1.3 Nhóm `3: Atomic&Nuclear` (Nguyên tử & Hạt nhân — 17 hằng số)

| # | Ký hiệu | Tên (EN) | Tên (VI) | Giá trị CODATA 2014 trên fx-580VN X | Đơn vị SI |
| :-: | :-----: | -------- | -------- | ----------------------------------- | --------- |
| 17 | `mp` | Proton mass | Khối lượng proton | `1.672621898 × 10⁻²⁷` | `kg` |
| 18 | `mn` | Neutron mass | Khối lượng neutron | `1.674927471 × 10⁻²⁷` | `kg` |
| 19 | `me` | Electron mass | Khối lượng electron | `9.10938356 × 10⁻³¹` | `kg` |
| 20 | `mμ` | Muon mass | Khối lượng muon | `1.883531594 × 10⁻²⁸` | `kg` |
| 21 | `a₀` | Bohr radius | Bán kính Bohr | `0.52917721067 × 10⁻¹⁰` (`5.2917721067 × 10⁻¹¹`) | `m` |
| 22 | `α` | Fine-structure constant | Hằng số cấu trúc mịn | `7.2973525664 × 10⁻³` | *(không thứ nguyên)* |
| 23 | `re` | Classical electron radius | Bán kính electron cổ điển | `2.8179403227 × 10⁻¹⁵` | `m` |
| 24 | `λc` | Compton wavelength | Bước sóng Compton | `2.4263102367 × 10⁻¹²` | `m` |
| 25 | `γp` | Proton gyromagnetic ratio | Tỷ lệ hồi chuyển từ proton | `2.675221900 × 10⁸` | `s⁻¹·T⁻¹` |
| 26 | `λcp` | Proton Compton wavelength | Bước sóng Compton proton | `1.32140985396 × 10⁻¹⁵` | `m` |
| 27 | `λcn` | Neutron Compton wavelength | Bước sóng Compton neutron | `1.31959090481 × 10⁻¹⁵` | `m` |
| 28 | `R∞` | Rydberg constant | Hằng số Rydberg | `10973731.568508` | `m⁻¹` |
| 29 | `μp` | Proton magnetic moment | Mô-men từ proton | `1.4106067873 × 10⁻²⁶` | `J·T⁻¹` |
| 30 | `μe` | Electron magnetic moment | Mô-men từ electron | `-928.4764620 × 10⁻²⁶` (`-9.284764620 × 10⁻²⁴`) | `J·T⁻¹` |
| 31 | `μn` | Neutron magnetic moment | Mô-men từ neutron | `-0.96623650 × 10⁻²⁶` (`-9.6623650 × 10⁻²⁷`) | `J·T⁻¹` |
| 32 | `μμ` | Muon magnetic moment | Mô-men từ muon | `-4.49044826 × 10⁻²⁶` | `J·T⁻¹` |
| 33 | `mτ` | Tau mass | Khối lượng tau | `3.16747 × 10⁻²⁷` | `kg` |

### 1.4 Nhóm `4: Physico-Chem` (Hóa lý — 9 hằng số)

| # | Ký hiệu | Tên (EN) | Tên (VI) | Giá trị CODATA 2014 trên fx-580VN X | Đơn vị SI |
| :-: | :-----: | -------- | -------- | ----------------------------------- | --------- |
| 34 | `u` | Atomic mass constant | Hằng khối lượng nguyên tử | `1.660539040 × 10⁻²⁷` | `kg` |
| 35 | `F` | Faraday constant | Hằng số Faraday | `96485.33289` | `C·mol⁻¹` |
| 36 | `NA` | Avogadro constant | Hằng số Avogadro | `6.022140857 × 10²³` | `mol⁻¹` |
| 37 | `k` | Boltzmann constant | Hằng số Boltzmann | `1.38064852 × 10⁻²³` | `J·K⁻¹` |
| 38 | `Vm` | Molar volume of ideal gas (`273.15 K, 100 kPa`) | Thể tích mol khí lý tưởng | `22.710947 × 10⁻³` | `m³·mol⁻¹` |
| 39 | `R` | Molar gas constant | Hằng số khí lý tưởng | `8.3144598` | `J·mol⁻¹·K⁻¹` |
| 40 | `c₁` | First radiation constant | Hằng số bức xạ thứ nhất | `3.741771790 × 10⁻¹⁶` | `W·m²` |
| 41 | `c₂` | Second radiation constant | Hằng số bức xạ thứ hai | `1.43877736 × 10⁻²` | `m·K` |
| 42 | `σ` | Stefan-Boltzmann constant | Hằng số Stefan-Boltzmann | `5.670367 × 10⁻⁸` | `W·m⁻²·K⁻⁴` |

### 1.5 Nhóm `Trang 2 → 1: Adopted Values` (Giá trị quy ước — 4 hằng số)

| # | Ký hiệu | Tên (EN) | Tên (VI) | Giá trị CODATA 2014 trên fx-580VN X | Đơn vị SI |
| :-: | :-----: | -------- | -------- | ----------------------------------- | --------- |
| 43 | `g` | Standard acceleration of gravity | Gia tốc trọng trường chuẩn | `9.80665` | `m·s⁻²` |
| 44 | `atm` | Standard atmosphere | Áp suất khí quyển chuẩn | `101325` | `Pa` |
| 45 | `RK-90` | Conventional value of von Klitzing constant | Hằng số von Klitzing quy ước 1990 | `25812.807` | `Ω` |
| 46 | `KJ-90` | Conventional value of Josephson constant | Hằng số Josephson quy ước 1990 | `483597.9 × 10⁹` (`4.835979 × 10¹⁴`) | `Hz·V⁻¹` |

### 1.6 Nhóm `Trang 2 → 2: Other` (Khác — 1 hằng số)

| # | Ký hiệu | Tên (EN) | Tên (VI) | Giá trị trên fx-580VN X | Đơn vị |
| :-: | :-----: | -------- | -------- | ----------------------- | ------ |
| 47 | `t` | Celsius temperature (`0 °C` in K) | Nhiệt độ Celsius | `273.15` | `K` |

**Tổng cộng**: `9 + 7 + 17 + 9 + 4 + 1 = 47` hằng số khoa học.

---

## 2. 40 Phép Chuyển đổi Đơn vị Đo lường (`SHIFT` + `8` → `CONV`)

- Độ ưu tiên của toán tử chuyển đổi hậu tố: **Mức 6** (sau dấu âm Mức 5, trước nhân ngầm Mức 7 — nghĩa là `-10 °C▸°F` được hiểu là `(-10) °C▸°F = 14 °F`!).
- Các hệ số tuân theo **NIST Special Publication 811**.

### Trang 1: `1: Length`, `2: Area`, `3: Volume`, `4: Mass`

| # | Danh mục | Lệnh | Công thức / Hệ số chính xác trên fx-580VN X | Ví dụ kiểm chuẩn |
| :-: | -------- | ---- | ------------------------------------------- | ---------------- |
| 1 | `1: Length` | `1: in▸cm` | `x × 2.54` (`127/50`) | `1 in▸cm = 2.54` |
| 2 | `1: Length` | `2: cm▸in` | `x × 50/127` | `5 cm▸in = 250/127` |
| 3 | `1: Length` | `3: ft▸m` | `x × 0.3048` (`381/1250`) | `1 ft▸m = 0.3048` |
| 4 | `1: Length` | `4: m▸ft` | `x × 1250/381` | `1 m▸ft ≈ 3.280839895` |
| 5 | `1: Length` | `5: yd▸m` | `x × 0.9144` (`1143/1250`) | `1 yd▸m = 0.9144` |
| 6 | `1: Length` | `6: m▸yd` | `x × 1250/1143` | `1 m▸yd ≈ 1.093613298` |
| 7 | `1: Length` | `7: mile▸km` | `x × 1.609344` | `1 mile▸km = 1.609344` |
| 8 | `1: Length` | `8: km▸mile` | `x / 1.609344` | `1 km▸mile ≈ 0.6213711922` |
| 9 | `1: Length` | `9: n mile▸m` *(tr.2)* | `x × 1852` | `1 n mile▸m = 1852` |
| 10 | `1: Length` | `10: m▸n mile` | `x / 1852` | `1852 m▸n mile = 1` |
| 11 | `1: Length` | `11: pc▸km` | `x × 3.085678 × 10¹³` | `1 pc▸km = 3.085678×10¹³` |
| 12 | `1: Length` | `12: km▸pc` | `x / (3.085678 × 10¹³)` | `3.085678×10¹³ km▸pc = 1` |
| 13 | `2: Area` | `1: acre▸m²` | `x × 4046.856` | `1 acre▸m² = 4046.856` |
| 14 | `2: Area` | `2: m²▸acre` | `x / 4046.856` | `1 m²▸acre = 0.0002471054073` |
| 15 | `3: Volume` | `1: gal(US)▸l` | `x × 3.785412` | `1 gal(US)▸l = 3.785412` |
| 16 | `3: Volume` | `2: l▸gal(US)` | `x / 3.785412` | `1 l▸gal(US) ≈ 0.2641720373` |
| 17 | `3: Volume` | `3: gal(UK)▸l` | `x × 4.54609` | `1 gal(UK)▸l = 4.54609` |
| 18 | `3: Volume` | `4: l▸gal(UK)` | `x / 4.54609` | `1 l▸gal(UK) ≈ 0.2199692483` |
| 19 | `4: Mass` | `1: oz▸g` | `x × 28.34952` | `1 oz▸g = 28.34952` |
| 20 | `4: Mass` | `2: g▸oz` | `x / 28.34952` | `1 g▸oz ≈ 0.03527396584` |
| 21 | `4: Mass` | `3: lb▸kg` | `x × 0.4535924` | `1 lb▸kg = 0.4535924` |
| 22 | `4: Mass` | `4: kg▸lb` | `x / 0.4535924` | `1 kg▸lb ≈ 2.204622476` |

### Trang 2: `1: Velocity`, `2: Pressure`, `3: Energy`, `4: Power`

| # | Danh mục | Lệnh | Công thức / Hệ số chính xác trên fx-580VN X | Ví dụ kiểm chuẩn |
| :-: | -------- | ---- | ------------------------------------------- | ---------------- |
| 23 | `1: Velocity` | `1: km/h▸m/s` | `x × 5/18` (`1000/3600`) | `1 km/h▸m/s = 5/18 ≈ 0.2777777778` |
| 24 | `1: Velocity` | `2: m/s▸km/h` | `x × 3.6` (`18/5`) | `10 m/s▸km/h = 36` |
| 25 | `2: Pressure` | `1: atm▸Pa` | `x × 101325` | `1 atm▸Pa = 101325` |
| 26 | `2: Pressure` | `2: Pa▸atm` | `x / 101325` | `101325 Pa▸atm = 1` |
| 27 | `2: Pressure` | `3: mmHg▸Pa` | `x × 133.3224` | `1 mmHg▸Pa = 133.3224` |
| 28 | `2: Pressure` | `4: Pa▸mmHg` | `x / 133.3224` | `133.3224 Pa▸mmHg = 1` |
| 29 | `2: Pressure` | `5: kgf/cm²▸Pa` | `x × 98066.5` | `1 kgf/cm²▸Pa = 98066.5` |
| 30 | `2: Pressure` | `6: Pa▸kgf/cm²` | `x / 98066.5` | `98066.5 Pa▸kgf/cm² = 1` |
| 31 | `2: Pressure` | `7: lbf/in²▸kPa` | `x × 6.894757` | `1 lbf/in²▸kPa = 6.894757` |
| 32 | `2: Pressure` | `8: kPa▸lbf/in²` | `x / 6.894757` | `6.894757 kPa▸lbf/in² = 1` |
| 33 | `3: Energy` | `1: kgf·m▸J` | `x × 9.80665` | `1 kgf·m▸J = 9.80665` |
| 34 | `3: Energy` | `2: J▸kgf·m` | `x / 9.80665` | `9.80665 J▸kgf·m = 1` |
| 35 | `3: Energy` | `3: J▸cal` *(15 °C)* | `x / 4.1858` | `1 J▸cal = 0.2389029576` |
| 36 | `3: Energy` | `4: cal▸J` *(15 °C)* | `x × 4.1858` | `1 cal▸J = 4.1858` |
| 37 | `4: Power` | `1: hp▸kW` | `x × 0.7457` | `1 hp▸kW = 0.7457` |
| 38 | `4: Power` | `2: kW▸hp` | `x / 0.7457` | `0.7457 kW▸hp = 1` |

### Trang 3: `1: Temperature`

| # | Danh mục | Lệnh | Công thức chính xác | Ví dụ kiểm chuẩn |
| :-: | -------- | ---- | ------------------- | ---------------- |
| 39 | `1: Temperature` | `1: °F▸°C` | `(x − 32) × 5/9` | `32 °F▸°C = 0`, `212 °F▸°C = 100` |
| 40 | `1: Temperature` | `2: °C▸°F` | `x × 9/5 + 32` | `0 °C▸°F = 32`, `1 °C▸°F = 33.8`, `-40 °C▸°F = -40` |

**Tổng cộng**: `12 + 2 + 4 + 4 + 2 + 8 + 4 + 2 + 2 = 40` phép chuyển đổi đơn vị.
