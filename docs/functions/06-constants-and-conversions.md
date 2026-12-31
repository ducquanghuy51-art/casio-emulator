# 06. Hằng số Khoa học (47 hằng số) & Chuyển đổi Đơn vị (40 phép)

Trên CASIO fx-580VN X (ClassWiz), hằng số khoa học và chuyển đổi đơn vị được **phân nhóm theo danh mục** trực quan.

## 1. Hằng số khoa học (`SHIFT` + `7` → `CONST`)

Có tổng cộng **47 hằng số khoa học** chia thành 4 nhóm chính (dựa theo giá trị CODATA tích hợp trên dòng ClassWiz):

### Nhóm 1: `Universal` (Vũ trụ / Phổ quát)
| Số | Ký hiệu | Tên hằng số |
| :-: | :-----: | ----------- |
| `1` | `h` | Hằng số Planck |
| `2` | `ħ` | Hằng số Planck rút gọn (`h / 2π`) |
| `3` | `c₀` | Tốc độ ánh sáng trong chân không |
| `4` | `ε₀` | Hằng số điện môi chân không |
| `5` | `μ₀` | Hằng số từ thẩm chân không |
| `6` | `Z₀` | Trở kháng đặc tính của chân không |
| `7` | `G` | Hằng số hấp dẫn Newton |
| `8` | `lP` | Độ dài Planck |
| `9` | `tP` | Thời gian Planck |

### Nhóm 2: `Electromagnetic` (Điện từ)
| Số | Ký hiệu | Tên hằng số |
| :-: | :-----: | ----------- |
| `1` | `μN` | Magneton hạt nhân |
| `2` | `μB` | Magneton Bohr |
| `3` | `e` | Điện tích nguyên tố |
| `4` | `Φ₀` | Lượng tử từ thông |
| `5` | `G₀` | Lượng tử độ dẫn |
| `6` | `KJ` | Hằng số Josephson |
| `7` | `RK` | Hằng số von Klitzing |

### Nhóm 3: `Atomic & Nuclear` (Nguyên tử & Hạt nhân)
| Số | Ký hiệu | Tên hằng số |
| :-: | :-----: | ----------- |
| `1` | `mp` | Khối lượng proton |
| `2` | `mn` | Khối lượng neutron |
| `3` | `me` | Khối lượng electron |
| `4` | `mμ` | Khối lượng muon |
| `5` | `a₀` | Bán kính Bohr |
| `6` | `α` | Hằng số cấu trúc tinh tế |
| `7` | `re` | Bán kính electron cổ điển |
| `8` | `λC` | Bước sóng Compton của electron |
| `9` | `γp` | Tỷ số hồi chuyển từ của proton |
| `1` (tr.2) | `λCp` | Bước sóng Compton của proton |
| `2` (tr.2) | `λCn` | Bước sóng Compton của neutron |
| `3` (tr.2) | `R∞` | Hằng số Rydberg |
| `4` (tr.2) | `μp` | Mô-men từ proton |
| `5` (tr.2) | `μe` | Mô-men từ electron |
| `6` (tr.2) | `μn` | Mô-men từ neutron |
| `7` (tr.2) | `μμ` | Mô-men từ muon |

### Nhóm 4: `Physico-Chem` & `Adopted Values` (Hóa lý & Giá trị quy ước)
| Nhóm | Ký hiệu | Tên hằng số |
| ---- | :-----: | ----------- |
| Physico-Chem | `u` | Đơn vị khối lượng nguyên tử thống nhất |
| Physico-Chem | `F` | Hằng số Faraday |
| Physico-Chem | `NA` | Hằng số Avogadro |
| Physico-Chem | `k` | Hằng số Boltzmann |
| Physico-Chem | `Vm` | Thể tích mol của khí lý tưởng |
| Physico-Chem | `R` | Hằng số khí mol (khí lý tưởng) |
| Physico-Chem | `c₁` | Hằng số bức xạ thứ nhất |
| Physico-Chem | `c₂` | Hằng số bức xạ thứ hai |
| Physico-Chem | `σ` | Hằng số Stefan-Boltzmann |
| Adopted Values | `g` | Gia tốc trọng trường tiêu chuẩn (`9.80665 m/s²`) |
| Adopted Values | `atm` | Áp suất khí quyển tiêu chuẩn (`101325 Pa`) |
| Adopted Values | `RK-90` | Hằng số von Klitzing quy ước 1990 |
| Adopted Values | `KJ-90` | Hằng số Josephson quy ước 1990 |
| Other | `t` | Nhiệt độ `0°C` theo thang Kelvin (`273.15 K`) |
| Other | `eV` *(hoặc tương ứng)* | Các hằng số chuyển đổi năng lượng tùy phiên bản bảng CODATA |

> **Lưu ý khi triển khai Emulator**: Cần đối chiếu chính xác từng số hiệu 1–47 theo ROM/firmware fx-580VN X (bảng CODATA 2010/2014 dùng trong dòng ClassWiz đời đầu) và đảm bảo số lượng đúng 47 hằng số.

## 2. Chuyển đổi đơn vị đo lường (`SHIFT` + `8` → `CONV`)

Có tổng cộng **40 phép chuyển đổi** hai chiều chia thành 4 danh mục (9 đại lượng vật lý):

### Nhóm 1: `Length` (Chiều dài) — 8 phép
- `in ▶ cm` / `cm ▶ in`
- `ft ▶ m` / `m ▶ ft`
- `yd ▶ m` / `m ▶ yd`
- `mile ▶ km` / `km ▶ mile`

### Nhóm 2: `Area` (Diện tích) — 2 phép
- `acre ▶ m²` / `m² ▶ acre`

### Nhóm 3: `Volume` (Thể tích) — 4 phép
- `gal(US) ▶ l` / `l ▶ gal(US)`
- `gal(UK) ▶ l` / `l ▶ gal(UK)`

### Nhóm 4: `Mass` (Khối lượng) — 4 phép
- `oz ▶ g` / `g ▶ oz`
- `lb ▶ kg` / `kg ▶ lb`

*(Các phép bổ sung trong nhóm Mass/Length/Velocity/Pressure/Energy/Power/Temperature gồm:)*
- `Velocity` (Vận tốc) — 2 phép: `km/h ▶ m/s`, `m/s ▶ km/h`
- `Pressure` (Áp suất) — 8 phép: `atm ▶ Pa`, `Pa ▶ atm`, `mmHg ▶ Pa`, `Pa ▶ mmHg`, `kgf/cm² ▶ Pa`, `Pa ▶ kgf/cm²`, `lbf/in² ▶ kPa`, `kPa ▶ lbf/in²`
- `Energy` (Năng lượng) — 4 phép: `kgf·m ▶ J`, `J ▶ kgf·m`, `J ▶ cal`, `cal ▶ J`
- `Power` (Công suất) — 2 phép: `hp ▶ kW`, `kW ▶ hp`
- `Temperature` (Nhiệt độ) — 2 phép: `°F ▶ °C`, `°C ▶ °F`
- `Length` (bổ sung): `n mile ▶ m` / `m ▶ n mile`, `pc ▶ km` / `km ▶ pc` (tùy phiên bản ROM ClassWiz)

**Cách dùng**: Nhập `<giá trị>` → `SHIFT` + `8` (`CONV`) → chọn danh mục → chọn phép chuyển đổi → nhấn `=`.
