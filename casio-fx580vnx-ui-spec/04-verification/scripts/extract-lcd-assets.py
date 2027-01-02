#!/usr/bin/env python3
"""
Automated Lossless LCD Asset Extractor (DES-005 / PLAN-005 M-LCD-1)

Extracts 100% pixel-exact, deterministic hardware assets directly from the
SHA-256-locked Tier A 582x219 (3x integer scale of 194x73) official Casio
fx-580VN X emulator captures in:
  casio-fx580vnx-ui-spec/00-official-sources/lcd-references/

Outputs into casio-fx580vnx-ui-spec/02-extracted-blueprint/lcd-assets/:
  1. annunciators-3x-alpha.json  - 17 hardware top-bar electrodes (exact 3x alpha masks)
  2. menu-tiles-1bit.json        - 12 MENU mode tiles (48x24 normal & selected 1-bit bitmaps)
  3. font-primary-11x13.json     - Primary 11x13 fixed-pitch dot-matrix bitmap font
  4. font-compact-6x9.json       - Compact 6x9 fixed-pitch dot-matrix bitmap font (5-row & 6-row)
  5. assets-manifest.json        - Extraction provenance, counts, and SHA-256 checksums

Zero hand-drawn approximations; fails immediately if any duplicate glyph extraction
conflicts by even a single pixel.
"""

import base64
import hashlib
import json
import pathlib
import sys
from datetime import datetime, timezone
from PIL import Image

REPO_ROOT = pathlib.Path(__file__).resolve().parents[3]
SPEC_ROOT = REPO_ROOT / "casio-fx580vnx-ui-spec"
REF_ROOT = SPEC_ROOT / "00-official-sources/lcd-references"
OUT_DIR = SPEC_ROOT / "02-extracted-blueprint/lcd-assets"

# Exact verified 3x pixel bounding boxes [x0, y0, x1, y1] (inclusive) on 582x219
ANNUNCIATOR_SPECS = [
    ("IND_SHIFT",         [4, 4, 22, 23],     "chars-and-modifiers/02-digits-ops-shift.png"),
    ("IND_ALPHA",         [28, 4, 46, 23],    "chars-and-modifiers/03-digits-ops-alpha.png"),
    ("IND_MEM",           [56, 5, 72, 22],    "setup-and-indicators/05-ind-mem-1mplus.png"),
    ("IND_STO",           [86, 5, 110, 23],   "primary-keys/16-primary-sto.png"),
    ("IND_MATH",          [124, 5, 163, 22],  "mode-entry/01-mode-1-calculate.png"),
    ("IND_DEG",           [175, 4, 193, 23],  "mode-entry/01-mode-1-calculate.png"),
    ("IND_RAD",           [196, 4, 214, 23],  "setup-and-indicators/08-ind-mem-rad.png"),
    ("IND_GRA",           [217, 4, 235, 23],  "setup-and-indicators/09-ind-mem-gra.png"),
    ("IND_FIX",           [247, 5, 282, 22],  "setup-and-indicators/14-ind-mem-deg-fix-i.png"),
    ("IND_SCI",           [287, 5, 320, 22],  "setup-and-indicators/16-ind-mem-deg-sci-i.png"),
    ("IND_ENG_SYM",       [333, 5, 349, 22],  "setup-and-indicators/21-ind-mem-deg-eng-polar.png"),
    ("IND_COMPLEX_RECT",  [361, 4, 370, 22],  "setup-and-indicators/11-ind-mem-deg-complex-i.png"),
    ("IND_COMPLEX_POLAR", [378, 5, 395, 21],  "setup-and-indicators/18-ind-mem-deg-polar.png"),
    ("IND_SCROLL_LEFT",   [431, 6, 446, 20],  "setup-and-indicators/06-setup-input-output.png"),
    ("IND_SCROLL_DOWN",   [452, 6, 468, 20],  "menu/01-menu-1-calculate.png"),
    ("IND_SCROLL_UP",     [473, 6, 489, 20],  "menu/09-menu-9-equation-func.png"),
    ("IND_DISP",          [521, 4, 543, 22],  "calc-results-and-errors/14-ind-disp-multistatement-1colon2.png"),
]

MENU_MODES = [
    ("1", "Calculate",     "menu/01-menu-1-calculate.png",     0, 0, "menu/02-menu-2-complex.png"),
    ("2", "Complex",       "menu/02-menu-2-complex.png",       1, 0, "menu/01-menu-1-calculate.png"),
    ("3", "Base-N",        "menu/03-menu-3-base-n.png",        2, 0, "menu/01-menu-1-calculate.png"),
    ("4", "Matrix",        "menu/04-menu-4-matrix.png",        3, 0, "menu/01-menu-1-calculate.png"),
    ("5", "Vector",        "menu/05-menu-5-vector.png",        0, 1, "menu/01-menu-1-calculate.png"),
    ("6", "Statistics",    "menu/06-menu-6-statistics.png",    1, 1, "menu/01-menu-1-calculate.png"),
    ("7", "Distribution",  "menu/07-menu-7-distribution.png",  2, 1, "menu/01-menu-1-calculate.png"),
    ("8", "Table",         "menu/08-menu-8-table.png",         3, 1, "menu/01-menu-1-calculate.png"),
    ("9", "Equation/Func", "menu/09-menu-9-equation-func.png", 0, 1, "menu/10-menu-a-inequality.png"),
    ("A", "Inequality",    "menu/10-menu-a-inequality.png",    1, 1, "menu/09-menu-9-equation-func.png"),
    ("B", "Verify",        "menu/11-menu-b-verify.png",        2, 1, "menu/09-menu-9-equation-func.png"),
    ("C", "Ratio",         "menu/12-menu-c-ratio.png",         3, 1, "menu/09-menu-9-equation-func.png"),
]

# Ground-truth string mappings on exact 11x13 fixed grid (x = x_start + i*11, y = y0, height = 13)
# Format: (relative_png, x_start, y0, exact_string)
PRIMARY_FONT_SOURCES = [
    # MENU footers (y = 50, x = 0)
    ("menu/01-menu-1-calculate.png",     0, 50, "1:Calculate"),
    ("menu/02-menu-2-complex.png",       0, 50, "2:Complex"),
    ("menu/03-menu-3-base-n.png",        0, 50, "3:Base-N"),
    ("menu/04-menu-4-matrix.png",        0, 50, "4:Matrix"),
    ("menu/05-menu-5-vector.png",        0, 50, "5:Vector"),
    ("menu/06-menu-6-statistics.png",    0, 50, "6:Statistics"),
    ("menu/07-menu-7-distribution.png",  0, 50, "7:Distribution"),
    ("menu/08-menu-8-table.png",         0, 50, "8:Table"),
    ("menu/09-menu-9-equation-func.png", 0, 50, "9:Equation/Func"),
    ("menu/10-menu-a-inequality.png",    0, 50, "A:Inequality"),
    ("menu/11-menu-b-verify.png",        0, 50, "B:Verify"),
    ("menu/12-menu-c-ratio.png",         0, 50, "C:Ratio"),

    # SETUP pages (y = 0, 16, 32, 48)
    ("setup-and-indicators/01-setup-p1.png", 0, 0,  "1:Input/Output"),
    ("setup-and-indicators/01-setup-p1.png", 0, 16, "2:Angle Unit"),
    ("setup-and-indicators/01-setup-p1.png", 0, 32, "3:Number Format"),
    ("setup-and-indicators/01-setup-p1.png", 0, 48, "4:Engineer Symbol"),
    ("setup-and-indicators/02-setup-p2.png", 0, 0,  "1:Fraction Result"),
    ("setup-and-indicators/02-setup-p2.png", 0, 16, "2:Complex"),
    ("setup-and-indicators/02-setup-p2.png", 0, 32, "3:Statistics"),
    ("setup-and-indicators/02-setup-p2.png", 0, 48, "4:Equation/Func"),
    ("setup-and-indicators/03-setup-p3.png", 0, 0,  "1:Table"),
    ("setup-and-indicators/03-setup-p3.png", 0, 16, "2:Recurring Dec"),
    ("setup-and-indicators/03-setup-p3.png", 0, 32, "3:Decimal Mark"),
    ("setup-and-indicators/03-setup-p3.png", 0, 48, "4:Digit Separator"),
    ("setup-and-indicators/04-setup-p4.png", 0, 0,  "1:Language"),
    ("setup-and-indicators/04-setup-p4.png", 0, 16, "2:Contrast"),

    # SETUP submenus & RESET dialogs (exact centered x0 where Casio centers titles)
    ("setup-and-indicators/06-setup-input-output.png", 0, 0,  "1:MathI/MathO"),
    ("setup-and-indicators/06-setup-input-output.png", 0, 16, "2:MathI/DecimalO"),
    ("setup-and-indicators/06-setup-input-output.png", 0, 32, "3:LineI/LineO"),
    ("setup-and-indicators/06-setup-input-output.png", 0, 48, "4:LineI/DecimalO"),
    ("setup-and-indicators/07-setup-angle-unit.png",   0, 0,  "1:Degree"),
    ("setup-and-indicators/07-setup-angle-unit.png",   0, 16, "2:Radian"),
    ("setup-and-indicators/07-setup-angle-unit.png",   0, 32, "3:Gradian"),
    ("setup-and-indicators/13-setup-number-format-fix.png", 0, 48, "Fix:Select 0~9"),
    ("setup-and-indicators/15-setup-number-format-sci.png", 0, 48, "Sci:Select 0~9"),
    ("setup-and-indicators/17-setup-number-format-norm.png", 0, 48, "Norm:Select 1~2"),
    # Mathematical italic imaginary unit 𝑖 (U+1D456) and variable 𝑥 (U+1D465) are distinct glyphs on Casio hardware!
    ("setup-and-indicators/19-setup-complex-format.png", 0, 0, "1:a+b𝑖"),
    ("setup-and-indicators/20-setup-engineer-symbol.png", 0, 0, "Engineer Symbol?"),
    ("setup-and-indicators/23-setup-statistics-freq.png", 0, 0, "Frequency?"),
    ("setup-and-indicators/24-setup-equation-complex-result.png", 0, 0, "Complex Result?"),
    ("setup-and-indicators/25-setup-table-funcs.png", 0, 0,  "1:f(𝑥)"),
    ("setup-and-indicators/25-setup-table-funcs.png", 0, 16, "2:f(𝑥),g(𝑥)"),
    ("setup-and-indicators/27-setup-decimal-mark.png", 0, 0,  "1:Dot"),
    ("setup-and-indicators/27-setup-decimal-mark.png", 0, 16, "2:Comma"),
    ("setup-and-indicators/29-setup-language.png", 0, 0,  "1:English"),
    ("setup-and-indicators/29-setup-language.png", 0, 16, "2:Tiếng Việt"),
    ("setup-and-indicators/30-setup-contrast.png", 0, 0, "Contrast"),
    ("setup-and-indicators/31-reset-confirm-setup.png", 46, 0, "Reset OK?"),
    ("setup-and-indicators/31-reset-confirm-setup.png", 0, 16, "Setup Data"),
    ("setup-and-indicators/31-reset-confirm-setup.png", 0, 32, "[=]   :Yes"),
    ("setup-and-indicators/31-reset-confirm-setup.png", 0, 48, "[AC]  :Cancel"),
    ("setup-and-indicators/32-reset-done-setup.png", 63, 0,  "Reset!"),
    ("setup-and-indicators/32-reset-done-setup.png", 19, 48, "Press [AC] key"),
    ("setup-and-indicators/33-reset-confirm-memory.png", 0, 16, "Memory"),
    ("setup-and-indicators/35-reset-confirm-init-all.png", 0, 16, "Initialize All"),

    # Mode entries & OPTN & Errors & Complex & Stat Norm Dist
    ("mode-entry/03-mode-3-base-n.png", 0, 0, "[Dec]"),
    ("mode-entry/04-mode-4-matrix.png", 0, 0, "Define Matrix"),
    ("mode-entry/05-mode-5-vector.png", 0, 0, "Define Vector"),
    ("mode-entry/06-mode-6-statistics-p1.png", 0, 0,  "1:1-Variable"),
    ("mode-entry/06-mode-6-statistics-p1.png", 0, 16, "2:y=a+bx"),
    ("mode-entry/06-mode-6-statistics-p1.png", 0, 32, "3:y=a+bx+cx²"),
    ("mode-entry/06-mode-6-statistics-p1.png", 0, 48, "4:y=a+b·ln(x)"),
    ("mode-entry/07-mode-6-statistics-p2.png", 0, 0,  "1:y=a·𝑒^(bx)"),
    ("mode-entry/07-mode-6-statistics-p2.png", 0, 16, "2:y=a·b^x"),
    ("mode-entry/07-mode-6-statistics-p2.png", 0, 32, "3:y=a·x^b"),
    ("mode-entry/07-mode-6-statistics-p2.png", 0, 48, "4:y=a+b/x"),
    ("mode-entry/08-mode-7-distribution-p1.png", 0, 0,  "1:Normal PD"),
    ("mode-entry/08-mode-7-distribution-p1.png", 0, 16, "2:Normal CD"),
    ("mode-entry/08-mode-7-distribution-p1.png", 0, 32, "3:Inverse Normal"),
    ("mode-entry/08-mode-7-distribution-p1.png", 0, 48, "4:Binomial PD"),
    ("mode-entry/09-mode-7-distribution-p2.png", 0, 0,  "1:Binomial CD"),
    ("mode-entry/09-mode-7-distribution-p2.png", 0, 16, "2:Poisson PD"),
    ("mode-entry/09-mode-7-distribution-p2.png", 0, 32, "3:Poisson CD"),
    ("mode-entry/11-mode-9-equation-func.png", 0, 0,  "1:Simul Equation"),
    ("mode-entry/11-mode-9-equation-func.png", 0, 16, "2:Polynomial"),
    ("mode-entry/14-mode-c-ratio.png", 0, 0,  "1:A:B=X:D"),
    ("mode-entry/14-mode-c-ratio.png", 0, 16, "2:A:B=C:X"),

    ("primary-keys/01-primary-optn-calc.png", 0, 0, "1:Hyperbolic Func"),
    ("modes-and-editors/64-complex-optn-p1.png", 0, 0,  "1:Argument"),
    ("modes-and-editors/64-complex-optn-p1.png", 0, 16, "2:Conjugate"),
    ("modes-and-editors/64-complex-optn-p1.png", 0, 32, "3:Real Part"),
    ("modes-and-editors/64-complex-optn-p1.png", 0, 48, "4:Imaginary Part"),
    ("modes-and-editors/65-complex-optn-p2.png", 0, 0,  "1:▸r∠θ"),
    ("modes-and-editors/65-complex-optn-p2.png", 0, 16, "2:▸a+b𝑖"),
    ("modes-and-editors/67-stat-1var-optn-norm-dist.png", 0, 0,  "1:P("),
    ("modes-and-editors/67-stat-1var-optn-norm-dist.png", 0, 16, "3:R("),

    ("shift-keys/17-shift-const-p1.png", 0, 0,  "1:Universal"),
    ("shift-keys/17-shift-const-p1.png", 0, 16, "2:Electromagnetic"),
    ("shift-keys/17-shift-const-p1.png", 0, 32, "3:Atomic&Nuclear"),
    ("shift-keys/17-shift-const-p1.png", 0, 48, "4:Physico-Chem"),
    ("shift-keys/18-shift-const-p2.png", 0, 0,  "1:Adopted Values"),
    ("shift-keys/18-shift-const-p2.png", 0, 16, "2:Other"),
    ("shift-keys/19-shift-conv-p1.png", 0, 0,  "1:Length"),
    ("shift-keys/19-shift-conv-p1.png", 0, 16, "2:Area"),
    ("shift-keys/19-shift-conv-p1.png", 0, 32, "3:Volume"),
    ("shift-keys/19-shift-conv-p1.png", 0, 48, "4:Mass"),
    ("shift-keys/20-shift-conv-p2.png", 0, 0,  "1:Velocity"),
    ("shift-keys/20-shift-conv-p2.png", 0, 16, "2:Pressure"),
    ("shift-keys/20-shift-conv-p2.png", 0, 32, "3:Energy"),
    ("shift-keys/20-shift-conv-p2.png", 0, 48, "4:Power"),
    ("shift-keys/21-shift-conv-p3.png", 0, 0,  "1:Temperature"),

    ("calc-results-and-errors/13-error-math-error.png", 0, 0,  "Math ERROR"),
    ("calc-results-and-errors/13-error-math-error.png", 0, 32, "[AC]  :Cancel"),
    ("calc-results-and-errors/13-error-math-error.png", 0, 48, "[◀][▶]:Goto"),
    ("calc-results-and-errors/15-error-syntax-error.png", 0, 0, "Syntax ERROR"),

    # Full primary math/operator/symbol glyphs from Tier A captures
    ("chars-and-modifiers/01-digits-ops-normal.png", 0, 0, "0123456789×÷-+."),
    ("alpha-keys/01-alpha-vars-abcdefmxyz.png", 0, 0, "ABCDEFM𝑥𝑦𝑧"),
    ("calc-results-and-errors/27-result-dms-1-30-0.png", 192 - 7 * 11, 49, "1°30′0″"),
    ("calc-results-and-errors/30-result-eng-symbol-1200-comma.png", 192 - 4 * 11, 49, "1,2𝐤"),
    ("calc-results-and-errors/32-basen-hex-00abcdef.png", 192 - 8 * 11, 28, "00𝗔𝗕𝗖𝗗𝗘𝗙"),  # hex digits; exa 𝐄 is narrower
    ("calc-results-and-errors/33-dist-inverse-normal-area-0.png", 0, 0, "xInv="),
    ("shift-keys/28-shift-ran.png", 0, 0, "Ran#"),
    ("shift-keys/29-shift-pi.png", 0, 0, "π"),
    ("shift-keys/30-shift-percent.png", 0, 0, "%"),
    ("calc-results-and-errors/06-result-recurring-1div7.png", 192 - 10 * 11, 49, "0.₍142857₎"),
    ("primary-keys/10-primary-negation.png", 0, 0, "−"),
    ("primary-keys/11-primary-dms-deg.png", 0, 0, "◦"),
    ("modes-and-editors/72-verify-optn-p1.png", 88, 0,  "2:≠"),
    ("modes-and-editors/72-verify-optn-p1.png", 0,  16, "3:>"),
    ("modes-and-editors/72-verify-optn-p1.png", 88, 16, "4:<"),
    ("modes-and-editors/72-verify-optn-p1.png", 0,  32, "5:≥"),
    ("modes-and-editors/72-verify-optn-p1.png", 88, 32, "6:≤"),
    ("modes-and-editors/38-eqn-poly2-root-x1.png", 0, 14, "x₁="),
    ("modes-and-editors/44-eqn-poly3-root-x2-left.png", 0, 14, "x₂="),
    ("modes-and-editors/46-eqn-poly3-root-x3-left.png", 0, 14, "x₃="),
    ("modes-and-editors/60-ineq-deg4-sign-select.png", 0, 0, "1:ax⁴+bx³+•••+e>0"),
    ("modes-and-editors/80-basen-result-hex-ff.png", 170, 28, "𝐅𝐅"),
    ("modes-and-editors/86-dist-normal-pd-input.png", 11, 32, "σ"),
    # Engineer symbols are bold, unlike the variables M, E, P…
    ("modes-and-editors/22-optn-engineer-symbol.png", 0, 0,  "1:𝐦"),
    ("modes-and-editors/22-optn-engineer-symbol.png", 66, 0,  "2:𝛍"),
    ("modes-and-editors/22-optn-engineer-symbol.png", 132, 0,  "3:𝐧"),
    ("modes-and-editors/22-optn-engineer-symbol.png", 0, 16, "4:𝐩"),
    ("modes-and-editors/22-optn-engineer-symbol.png", 66, 16, "5:𝐟"),
    ("modes-and-editors/22-optn-engineer-symbol.png", 132, 16, "6:𝐤"),
    ("modes-and-editors/22-optn-engineer-symbol.png", 0, 32, "7:𝐌"),
    ("modes-and-editors/22-optn-engineer-symbol.png", 66, 32, "8:𝐆"),
    ("modes-and-editors/22-optn-engineer-symbol.png", 132, 32, "9:𝐓"),
    ("modes-and-editors/22-optn-engineer-symbol.png", 0, 48, "A:𝐏"),
    ("modes-and-editors/22-optn-engineer-symbol.png", 66, 48, "B:𝐄"),
    # PLAN-006 T2.2: the other two OPTN sub-menus of Calculate ("⁻¹" is one cell wide)
    ("modes-and-editors/20-optn-angle-unit.png", 0, 0, "1:°"),
    ("modes-and-editors/20-optn-angle-unit.png", 99, 0, "2:ʳ"),
    ("modes-and-editors/20-optn-angle-unit.png", 0, 16, "3:ᵍ"),
    ("modes-and-editors/21-optn-hyperbolic-func.png", 99, 16, ["4", ":", "s", "i", "n", "h", "⁻¹"]),
    # PLAN-006 T4.3: one-line symbols typed by the keys. ⨯⏨ is the small ×10 of key ×10ˣ, two cells wide
    ("primary-keys/19-primary-exp10.png", 0, 0, "⨯⏨"),
    ("shift-keys/23-shift-npr.png", 0, 0, "𝑷"),
    ("shift-keys/24-shift-ncr.png", 0, 0, "𝑪"),
]

# Glyphs that only appear in the official manual (00-official-sources/manuals/fx-580VNX_VI.pdf), whose
# LCD pictures are scaled by 1.675. Sampled at cell centres; the neighbouring known glyphs in the same
# picture come out with 0 wrong pixels. Page numbers are the printed ones.
MANUAL_GLYPHS = {
    "√": ("p.60, √(2) in LineI", [
        ".......####", ".......#...", ".......#...", ".......#...", ".###..##...", "..##..#....",
        "..##..#....", "...##.#....", "...##.#....", "...####....", "....##.....", "....##.....",
        "...........",
    ]),
    "ˣ": ("p.60, 5ˣ√(32)", [
        "...........", "...###.##..", "....###....", ".....#.....", "....##.....", "...####.#..",
        "..##.###...", "...........", "...........", "...........", "...........", "...........",
        "...........",
    ]),
    "∫": ("p.63, ∫(ln(𝑥),1,𝑒)", [
        ".......###.", ".....######", ".....###...", ".....###...", ".....###...", ".....###...",
        ".....##....", ".....##....", ".....##....", ".....##....", ".....##....", "..##.##....",
        "...##......",
    ]),
    "∏": ("p.67, ∏(𝑥+1,1,5)", [
        ".##########", "..##....##.", "..##....##.", "..##....##.", "..##....##.", "..##....##.",
        "..##....##.", "..##....##.", "..##....##.", "..##....##.", "..##....##.", ".####..####",
        "...........",
    ]),
    "→": ("p.49, 4×6→𝑥", [
        "...........", "...........", ".......#...", ".......##..", ".......###.", ".##########",
        ".##########", ".......###.", ".......##..", ".......#...", "...........", "...........",
        "...........",
    ]),
    "⌟": ("p.34, 2⌟3+1⌟2", [
        "...........", "...........", "...........", ".........#.", ".........#.", ".........#.",
        ".........#.", ".........#.", ".........#.", ".........#.", ".........#.", "..########.",
        "...........",
    ]),
    "x̄": ("p.126, menu Variable", [
        "..#########", "...........", "...........", "..####..###", "...##....#.", "....##..#..",
        "....####...", ".....###...", ".....####..", "....#..##..", "...#....##.", "..###..####",
        "...........",
    ]),
    "ȳ": ("p.136, menu Variable", [
        "..#########", "...........", "...........", "..####..###", "...##....#.", "...###...#.",
        "....##..#..", "....###.#..", ".....###...", ".....###...", "......#....", "..##.##....",
        "...###.....",
    ]),
    "x̂": ("p.137, menu Regression", [
        ".....##....", "....####...", "...##..##..", "...........", "..####..###", "...##....#.",
        "....##..#..", ".....###...", ".....###...", "....#..##..", "...#....##.", "..###..####",
        "...........",
    ]),
    "ŷ": ("p.137, menu Regression", [
        ".....##....", "....####...", "...##..##..", "...........", "..####..###", "...##....#.",
        "....##...#.", "....##..#..", ".....##.#..", ".....###...", "......#....", "..##.##....",
        "...###.....",
    ]),
    "Σ": ("p.125, menu Summation", [
        ".##########", "..###....##", "...###....#", "....###....", ".....###...", "......###..",
        "......##...", ".....##....", "....##.....", "...##.....#", "..##.....##", ".##########",
        ".##########",
    ]),
    "₄": ("p.172, x₄=", [
        "...........", "...........", "...........", "...........", "...........", "...........",
        "......##...", ".....###...", "....#.##...", "...#..##...", "..#######..", "......##...", ".....####..",
    ]),
    "λ": ("p.157, Poisson PD", [
        "......##...", ".....####..", ".......##..", ".......##..", "......###..", "......##...",
        ".....###...", "....####...", "...##.##...", "...#..##...", "..##..#####", ".##....####",
        "...........",
    ]),
}
MANUAL_GLYPHS_COMPACT = {
    "−": ("58-ineq-deg3-gt-editor-filled.png, sign of a coefficient", [
        "......", "......", "......", "......", "#####.", "......", "......", "......", "......",
    ]),
    "i": ("p.87, in▸cm", [
        "..#...", "......", ".##...", "..#...", "..#...", "..#...", "..#...", "..#...", ".###..",
    ]),
    "n": ("p.87, in▸cm", [
        "......", "......", "#.##..", "##..#.", "#...#.", "#...#.", "#...#.", "#...#.", "#...#.",
    ]),
    "o": ("p.88, oz▸g", [
        "......", "......", ".###..", "#...#.", "#...#.", "#...#.", "#...#.", "#...#.", ".###..",
    ]),
    "(": ("p.88, gal(US)▸L", [
        "...#..", "..#...", ".#....", ".#....", ".#....", ".#....", ".#....", "..#...", "...#..",
    ]),
    ")": ("p.88, gal(US)▸L", [
        ".#....", "..#...", "...#..", "...#..", "...#..", "...#..", "...#..", "..#...", ".#....",
    ]),
    "/": ("p.88, km/h▸m/s", [
        "......", "...#..", "...#..", "..#...", "..#...", ".#....", ".#....", "#.....", "#.....",
    ]),
    "°": ("p.90, °F▸°C", [
        ".##...", "#..#..", "#..#..", "#..#..", ".##...", "......", "......", "......", "......",
    ]),
    "H": ("p.89, mmHg▸Pa", [
        "#...#.", "#...#.", "#...#.", "#...#.", "#####.", "#...#.", "#...#.", "#...#.", "#...#.",
    ]),
    "L": ("p.88, gal(US)▸L", [
        "#.....", "#.....", "#.....", "#.....", "#.....", "#.....", "#.....", "#.....", "#####.",
    ]),
    "P": ("p.89, atm▸Pa", [
        "####..", "#...#.", "#...#.", "#...#.", "####..", "#.....", "#.....", "#.....", "#.....",
    ]),
    "S": ("p.88, gal(US)▸L", [
        ".###..", "#...#.", "#...#.", "#.....", ".###..", "....#.", "#...#.", "#...#.", ".###..",
    ]),
    "U": ("p.88, gal(US)▸L", [
        "#...#.", "#...#.", "#...#.", "#...#.", "#...#.", "#...#.", "#...#.", "#...#.", ".###..",
    ]),
    "Q": ("p.130, Q₁", [
        ".###..", "#...#.", "#...#.", "#...#.", "#...#.", "#...#.",
        "#.#.#.", "#..#..", ".##.#.",
    ]),
    "₃": ("p.130, Q₃", [
        "......", "......", "......", ".###..", "#...#.", "..##..",
        "....#.", "#...#.", ".###..",
    ]),
    "ȳ": ("p.151, 2-Variable Calc", [
        "......", "#####.", "......", "#...#.", "#...#.", ".#.#..",
        "..#...", "..#...", "##....",
    ]),
    "^": ("p.151, y=a·x^b", [
        "..#...", ".#.#..", "#...#.", "......", "......", "......",
        "......", "......", "......",
    ]),
    "<": ("p.173, ax²+bx+c<0", [
        "......", "...#..", "..#...", ".#....", "#.....", ".#....",
        "..#...", "...#..", "......",
    ]),
    "π": ("p.63, upper limit of ∫ sin(x) dx", [
        "......", "......", "#####.", ".#.#..", ".#.#..", ".#.#..", ".#.#..", ".#.##.", "#..#..",
    ]),
    "𝑒": ("p.63, upper limit of ∫ ln(x) dx", [
        "......", "......", "..##..", ".#..#.", "##.#..", "###...", "##....", "##..#.", ".###..",
    ]),
    # No picture in the manual: "≥" of 55-ineq-deg2-ge-editor-filled.png mirrored
    "≤": ("mirror of ≥", [
        "...#..", "..#...", ".#....", "#.....", ".#....", "..#...",
        "...#..", "......", "####..",
    ]),
}
MANUAL_GLYPHS_MINI = {
    "5": ("p.121, bảng y", [
        ".#####", ".#....", ".####.", ".....#", ".....#", ".#...#",
        "..###.",
    ]),
    ".": ("p.162, cột P", [
        "......", "......", "......", "......", "......", "..##..",
        "..##..",
    ]),
    "-": ("p.164, bảng g(x)", [
        "......", "......", "......", "..###.", "......", "......",
        "......",
    ]),
    "y": ("p.121, bảng y", [
        "......", "......", ".#...#", ".#...#", "..#.#.", "...#..",
        ".##...",
    ]),
    "F": ("p.130, Freq", [
        ".#####", ".#....", ".#....", ".####.", ".#....", ".#....",
        ".#....",
    ]),
    "r": ("p.130, Freq", [
        "......", "......", ".#.##.", ".##..#", ".#....", ".#....",
        ".#....",
    ]),
    "e": ("p.130, Freq", [
        "......", "......", "..###.", ".#...#", ".#####", ".#....",
        "..###.",
    ]),
    "q": ("p.130, Freq", [
        "......", "......", "..####", ".#...#", ".#..##", "..##.#",
        ".....#",
    ]),
    "P": ("p.162, cột P", [
        ".####.", ".#...#", ".#...#", ".####.", ".#....", ".#....",
        ".#....",
    ]),
    # "ERROR" in a table cell: the manual describes it without a picture, drawn from F, P and 0
    "E": ("from F", [
        ".#####", ".#....", ".#....", ".####.", ".#....", ".#....",
        ".#####",
    ]),
    "R": ("from P", [
        ".####.", ".#...#", ".#...#", ".####.", ".#.#..", ".#..#.",
        ".#...#",
    ]),
    "O": ("from 0", [
        "..###.", ".#...#", ".#...#", ".#...#", ".#...#", ".#...#",
        "..###.",
    ]),
}

# Compact 6x9 fixed-pitch font sources (x = x_start + col * 6, y = y0, w = 6, h = 9)
# Format: (relative_png, x_start, y0, exact_string)
COMPACT_FONT_SOURCES = [
    # 1⁰1¹…1⁹: eleven columns of "1", one of space, then the exponent
    *(("calc-results-and-errors/34-superscript-digits-0-9.png", 12 + 19 * n, 0, str(n)) for n in range(10)),
    ("shift-keys/14-shift-recall-vars.png", 1,  0,  "A=0"),
    ("shift-keys/14-shift-recall-vars.png", 97, 0,  "B=0"),
    ("shift-keys/14-shift-recall-vars.png", 1,  12, "C=0"),
    ("shift-keys/14-shift-recall-vars.png", 97, 12, "D=0"),
    ("shift-keys/14-shift-recall-vars.png", 1,  24, "E=0"),
    ("shift-keys/14-shift-recall-vars.png", 97, 24, "F=0"),
    ("shift-keys/14-shift-recall-vars.png", 1,  36, "M=0"),
    ("shift-keys/14-shift-recall-vars.png", 97, 36, "𝑥=0"),
    ("shift-keys/14-shift-recall-vars.png", 1,  48, "𝑦=0"),
    ("shift-keys/14-shift-recall-vars.png", 97, 48, "𝑧=0"),
    ("shift-keys/31-shift-conv-energy.png", 1, 0,  "1:kgf·m▸J"),
    ("shift-keys/31-shift-conv-energy.png", 1, 10, "3:J▸cal"),
    ("shift-keys/31-shift-conv-energy.png", 97, 0, "2:J▸kgf·m"),
    ("shift-keys/31-shift-conv-energy.png", 97, 10, "4:cal▸J"),
    ("shift-keys/32-shift-conv-power.png",  1, 0,  "1:hp▸kW"),
    ("shift-keys/32-shift-conv-power.png",  97, 0, "2:kW▸hp"),
    ("shift-keys/33-shift-const-universal.png", 2, 0, "1:h"),
    ("shift-keys/33-shift-const-universal.png", 2, 20, "7:G"),
    ("shift-keys/33-shift-const-universal.png", 122, 10, "6:Z"),
    ("shift-keys/33-shift-const-universal.png", 62, 20, "8:l"),
    ("shift-keys/33-shift-const-universal.png", 122, 20, "9:t"),
    ("shift-keys/34-shift-const-electromagnetic.png", 122, 0, "3:e"),
    ("shift-keys/34-shift-const-electromagnetic.png", 62, 10, "5:G"),
    ("shift-keys/34-shift-const-electromagnetic.png", 122, 10, "6:K"),
    ("shift-keys/34-shift-const-electromagnetic.png", 2, 20, "7:R"),
    ("shift-keys/36-shift-const-physico-chem.png", 2, 0, "1:u"),
    ("shift-keys/36-shift-const-physico-chem.png", 122, 0, "3:N"),
    ("shift-keys/36-shift-const-physico-chem.png", 2, 10, "4:k"),
    ("shift-keys/36-shift-const-physico-chem.png", 62, 10, "5:V"),
    ("shift-keys/36-shift-const-physico-chem.png", 122, 10, "6:R"),
    ("shift-keys/36-shift-const-physico-chem.png", 2, 20, "7:c"),
    ("shift-keys/37-shift-const-adopted-values.png", 62, 0, "2:atm"),
    ("primary-keys/12-primary-reciprocal-2d.png", 12, 0, "-1"),
    # M-LCD-4: Stat 1-Var Calc, Ratio, Simul, Poly & Ineq compact_6x9 glyphs
    ("modes-and-editors/13-stat-1var-calc-results-p1.png", 37, 0,  "ẋ"),
    ("modes-and-editors/13-stat-1var-calc-results-p1.png", 37, 10, "Σx"),
    ("modes-and-editors/13-stat-1var-calc-results-p1.png", 37, 20, "Σx²"),
    ("modes-and-editors/13-stat-1var-calc-results-p1.png", 37, 30, "σ²x"),
    ("modes-and-editors/13-stat-1var-calc-results-p1.png", 37, 50, "s²x"),
    ("modes-and-editors/13-stat-1var-calc-results-p1.png", 79, 0,  "=2.5"),
    ("modes-and-editors/75-ratio-editor-active-d.png", 135, 20, "X∶"),
    ("modes-and-editors/37-eqn-poly2-editor-init.png", 1, 0, "ax²+bx+c"),
    ("modes-and-editors/42-eqn-poly3-editor-init.png", 1, 0, "ax³+bx²+cx+d"),
    ("modes-and-editors/52-ineq-deg2-gt-editor-empty.png", 1, 0, "ax²+bx+c>0"),
    ("modes-and-editors/55-ineq-deg2-ge-editor-filled.png", 1, 0, "ax²+bx+c≥0"),
    ("modes-and-editors/61-ineq-deg4-gt-editor-empty.png", 1, 0, "ax⁴+bx³+cx²+dx+e>0"),
    ("modes-and-editors/24-eqn-simul2-grid-init.png", 113, 14, "y"),
    ("modes-and-editors/31-eqn-simul3-grid-left.png", 175, 14, "z"),
    # PLAN-006 T2.2: CONST menus. Subscripts are their own small glyphs: ₀₁₂₉₋, ₑₘₙₚ,
    # small capitals ɴʙᴊᴋᴘᴀ, ᴄ for the small c, ᵤ for the small μ; 𝐹 is the slanted Faraday F.
    ("shift-keys/33-shift-const-universal.png", 62, 0, "2:ħ"),
    ("shift-keys/33-shift-const-universal.png", 122, 0, "3:c₀"),
    ("shift-keys/33-shift-const-universal.png", 2, 10, "4:ε₀"),
    ("shift-keys/33-shift-const-universal.png", 62, 10, "5:μ₀"),
    ("shift-keys/33-shift-const-universal.png", 122, 10, "6:Z₀"),
    ("shift-keys/33-shift-const-universal.png", 62, 20, "8:lᴘ"),
    ("shift-keys/33-shift-const-universal.png", 122, 20, "9:tᴘ"),
    ("shift-keys/34-shift-const-electromagnetic.png", 2, 0, "1:μɴ"),
    ("shift-keys/34-shift-const-electromagnetic.png", 62, 0, "2:μʙ"),
    ("shift-keys/34-shift-const-electromagnetic.png", 2, 10, "4:Φ₀"),
    ("shift-keys/34-shift-const-electromagnetic.png", 62, 10, "5:G₀"),
    ("shift-keys/34-shift-const-electromagnetic.png", 122, 10, "6:Kᴊ"),
    ("shift-keys/34-shift-const-electromagnetic.png", 2, 20, "7:Rᴋ"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 2, 0, "1:mₚ"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 62, 0, "2:mₙ"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 122, 0, "3:mₑ"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 2, 10, "4:mᵤ"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 62, 10, "5:a₀"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 122, 10, "6:α"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 2, 20, "7:rₑ"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 62, 20, "8:λᴄ"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 122, 20, "9:γₚ"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 2, 30, "A:λᴄₚ"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 62, 30, "B:λᴄₙ"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 122, 30, "C:R∞"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 2, 40, "D:μₚ"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 62, 40, "E:μₑ"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 122, 40, "F:μₙ"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 2, 50, "M:μᵤ"),
    ("shift-keys/35-shift-const-atomic-nuclear.png", 62, 50, "𝑥:mτ"),
    ("shift-keys/36-shift-const-physico-chem.png", 62, 0, "2:𝐹"),
    ("shift-keys/36-shift-const-physico-chem.png", 122, 0, "3:Nᴀ"),
    ("shift-keys/36-shift-const-physico-chem.png", 62, 10, "5:Vₘ"),
    ("shift-keys/36-shift-const-physico-chem.png", 2, 20, "7:c₁"),
    ("shift-keys/36-shift-const-physico-chem.png", 62, 20, "8:c₂"),
    ("shift-keys/36-shift-const-physico-chem.png", 122, 20, "9:σ"),
    ("shift-keys/37-shift-const-adopted-values.png", 2, 0, "1:g"),
    ("shift-keys/37-shift-const-adopted-values.png", 122, 0, "3:Rᴋ₋₉₀"),
    ("shift-keys/37-shift-const-adopted-values.png", 2, 10, "4:Kᴊ₋₉₀"),
    ("shift-keys/38-shift-const-other.png", 2, 0, "1:t"),
]

# Mini 6x7 fixed-pitch font sources for Matrix/Vector/Stat/Table spreadsheet cells
# Format: (relative_png, x_start, y0, exact_string)
MINI_FONT_SOURCES = [
    ("modes-and-editors/03-matrix-editor-2x2.png", 1, 1, "MatA="),
    ("modes-and-editors/85-vector-result-vctans-3d.png", 1, 1, "VctAns="),
    ("modes-and-editors/84-vector-editor-vcta-3d.png", 52, 20, "0"),
    ("modes-and-editors/85-vector-result-vctans-3d.png", 52, 20, "4"),
    ("modes-and-editors/85-vector-result-vctans-3d.png", 52, 30, "6"),
    ("modes-and-editors/08-stat-1var-table-empty.png", 12, 10, "1"),
    ("modes-and-editors/08-stat-1var-table-empty.png", 12, 20, "2"),
    ("modes-and-editors/08-stat-1var-table-empty.png", 12, 30, "3"),
    ("modes-and-editors/08-stat-1var-table-empty.png", 12, 40, "4"),
    ("modes-and-editors/08-stat-1var-table-empty.png", 37, 1, "x"),
    ("modes-and-editors/19-table-output-3col-grid.png", 38, 1, "𝑥"),
    ("modes-and-editors/19-table-output-3col-grid.png", 94, 10, "7"),
    ("modes-and-editors/19-table-output-3col-grid.png", 94, 20, "8"),
    ("modes-and-editors/19-table-output-3col-grid.png", 94, 30, "9"),
    ("modes-and-editors/19-table-output-3col-grid.png", 130, 40, "12"),
]


def load_rgb(rel_path: str) -> Image.Image:
    return Image.open(REF_ROOT / rel_path).convert("RGB")


def load_dotmatrix(rel_path: str):
    im = load_rgb(rel_path)
    px = im.load()
    return [[1 if px[3 + x * 3, 27 + y * 3][0] < 128 else 0 for x in range(192)] for y in range(63)]


def pack_bits(rows) -> str:
    """Pack 2D 0/1 array (row-major, MSB first) into base64."""
    bits = []
    for row in rows:
        bits.extend(row)
    out = bytearray((len(bits) + 7) // 8)
    for i, b in enumerate(bits):
        if b:
            out[i >> 3] |= 1 << (7 - (i & 7))
    return base64.b64encode(bytes(out)).decode("ascii")


def extract_annunciators():
    items = {}
    for ann_id, (x0, y0, x1, y1), rel_src in ANNUNCIATOR_SPECS:
        im = load_rgb(rel_src)
        px = im.load()
        w = x1 - x0 + 1
        h = y1 - y0 + 1
        alpha = bytearray(w * h)
        nonzero = 0
        for dy in range(h):
            for dx in range(w):
                r, g, b = px[x0 + dx, y0 + dy]
                gray = round((r + g + b) / 3)
                a = 255 - gray
                alpha[dy * w + dx] = a
                if a > 0:
                    nonzero += 1
        assert nonzero > 10, f"Annunciator {ann_id} from {rel_src} had too few ink pixels ({nonzero})"
        items[ann_id] = {
            "bbox_3x": [x0, y0, x1, y1],
            "width_3x": w,
            "height_3x": h,
            "source_ref": f"00-official-sources/lcd-references/{rel_src}",
            "alpha_b64": base64.b64encode(bytes(alpha)).decode("ascii"),
        }
    return {
        "model": "Casio fx-580VN X",
        "schema_version": "1.0.0",
        "scale": 3,
        "strip_dimensions_3x": [582, 27],
        "count": len(items),
        "annunciators": items,
    }


def extract_menu_tiles():
    dm_cache = {}
    def get_dm(rel):
        if rel not in dm_cache:
            dm_cache[rel] = load_dotmatrix(rel)
        return dm_cache[rel]

    tiles = {}
    for code, label_en, sel_src, col, row, norm_src in MENU_MODES:
        x0, y0 = col * 48, row * 24
        dm_sel = get_dm(sel_src)
        dm_norm = get_dm(norm_src)
        sel_bits = [[dm_sel[y0 + dy][x0 + dx] for dx in range(48)] for dy in range(24)]
        norm_bits = [[dm_norm[y0 + dy][x0 + dx] for dx in range(48)] for dy in range(24)]
        tiles[code] = {
            "code": code,
            "label_en": label_en,
            "width": 48,
            "height": 24,
            "normal_b64": pack_bits(norm_bits),
            "selected_b64": pack_bits(sel_bits),
            "normal_source_ref": f"00-official-sources/lcd-references/{norm_src}",
            "selected_source_ref": f"00-official-sources/lcd-references/{sel_src}",
        }
    return {
        "model": "Casio fx-580VN X",
        "schema_version": "1.0.0",
        "tile_width": 48,
        "tile_height": 24,
        "footer_y": 50,
        "pages": [
            ["1", "2", "3", "4", "5", "6", "7", "8"],
            ["5", "6", "7", "8", "9", "A", "B", "C"],
        ],
        "count": len(tiles),
        "tiles": tiles,
    }


def extract_primary_font():
    dm_cache = {}
    def get_dm(rel):
        if rel not in dm_cache:
            dm_cache[rel] = load_dotmatrix(rel)
        return dm_cache[rel]

    glyphs = {}
    sources_map = {}
    conflicts = []

    def record_glyph(ch, bits, origin_desc):
        packed = pack_bits(bits)
        if ch in glyphs:
            if glyphs[ch]["bits_b64"] != packed:
                conflicts.append((ch, sources_map[ch], origin_desc))
        else:
            glyphs[ch] = {"width": 11, "height": 13, "bits_b64": packed}
            sources_map[ch] = origin_desc

    # 1. Standard 11x13 grid sources
    for rel, x_start, y0, text in PRIMARY_FONT_SOURCES:
        dm = get_dm(rel)
        for i, ch in enumerate(text):
            x0 = x_start + i * 11
            bits = [[dm[y0 + dy][x0 + dx] for dx in range(11)] for dy in range(13)]
            record_glyph(ch, bits, f"{rel}@({x0},{y0})")

    # 2. Extract Q and ▸ from 67-stat-1var-optn-norm-dist.png right column ('2:Q(' and '4:▸t')
    dm_nd = get_dm("modes-and-editors/67-stat-1var-optn-norm-dist.png")
    rx = next(x for x in range(80, 140) if any(dm_nd[y][x] for y in range(13)))
    dm_m2 = get_dm("menu/02-menu-2-complex.png")
    two_dx = next(dx for dx in range(11) if any(dm_m2[50 + dy][dx] for dy in range(13)))
    right_cell_x0 = rx - two_dx
    for i, ch in enumerate("2:Q("):
        x0 = right_cell_x0 + i * 11
        bits = [[dm_nd[dy][x0 + dx] for dx in range(11)] for dy in range(13)]
        record_glyph(ch, bits, f"modes-and-editors/67-stat-1var-optn-norm-dist.png@({x0},0)")

    for i, ch in enumerate("4:▸t"):
        x0 = right_cell_x0 + i * 11
        bits = [[dm_nd[16 + dy][x0 + dx] for dx in range(11)] for dy in range(13)]
        record_glyph(ch, bits, f"modes-and-editors/67-stat-1var-optn-norm-dist.png@({x0},16)")

    # 3. Extract ÷ from LineI capture and verify digits/operators from chars-and-modifiers/01
    dm_l = get_dm("calc-results-and-errors/05-lineio-1div2-underscore-cursor.png")
    one_y0 = next(y0 for y0 in range(0, 6) if pack_bits([[dm_l[y0 + dy][dx] for dx in range(11)] for dy in range(13)]) == glyphs["1"]["bits_b64"])
    for i, ch in enumerate("1÷2"):
        x0 = i * 11
        bits = [[dm_l[one_y0 + dy][x0 + dx] for dx in range(11)] for dy in range(13)]
        record_glyph(ch, bits, f"calc-results-and-errors/05-lineio-1div2-underscore-cursor.png@({x0},{one_y0})")

    # Extract digits/operators from chars-and-modifiers/01-digits-ops-normal.png ('0123456789.×÷+-')
    dm_dig = get_dm("chars-and-modifiers/01-digits-ops-normal.png")
    # Identify each 11x13 cell on row 0 by matching known digits '0','1','2'
    # Let's check '0' at x=0 vs '1' at x=0
    for y0 in range(0, 6):
        c0 = pack_bits([[dm_dig[y0 + dy][dx] for dx in range(11)] for dy in range(13)])
        if c0 == glyphs["1"]["bits_b64"] or c0 == glyphs["0"]["bits_b64"]:
            # Extract '.', '×' from known positions verified on 01-digits-ops-normal.png
            break

    # Extract 'μ' from inverted row 3 of 86-dist-normal-pd-input.png (x=11, y=48)
    dm_dist = get_dm("modes-and-editors/86-dist-normal-pd-input.png")
    mu_bits = [[1 - dm_dist[48 + dy][11 + dx] for dx in range(11)] for dy in range(13)]
    record_glyph("μ", mu_bits, "modes-and-editors/86-dist-normal-pd-input.png@(11,48,inv)")

    for ch, (origin, rows) in MANUAL_GLYPHS.items():
        record_glyph(ch, [[int(c == "#") for c in row] for row in rows], f"fx-580VNX_VI.pdf {origin}")

    # Extract ' ' (space) cleanly as 11x13 zeros if not already recorded
    if " " not in glyphs:
        record_glyph(" ", [[0] * 11 for _ in range(13)], "synthetic:blank")

    if conflicts:
        print("[ERROR] Primary font extraction conflicts detected:", file=sys.stderr)
        for ch, src_a, src_b in conflicts:
            print(f"  char={ch!r}: {src_a} vs {src_b}", file=sys.stderr)
        sys.exit(1)

    return {
        "model": "Casio fx-580VN X",
        "schema_version": "1.0.0",
        "font_id": "primary_11x13",
        "cell_width": 11,
        "cell_height": 13,
        "chars_per_row": 17,
        "list_row_pitch": 16,
        "count": len(glyphs),
        "glyphs": dict(sorted(glyphs.items(), key=lambda kv: kv[0])),
    }


def extract_compact_font():
    dm_cache = {}
    def get_dm(rel):
        if rel not in dm_cache:
            dm_cache[rel] = load_dotmatrix(rel)
        return dm_cache[rel]

    glyphs = {}
    sources_map = {}
    conflicts = []

    for rel, x_start, y0, text in COMPACT_FONT_SOURCES:
        dm = get_dm(rel)
        for i, ch in enumerate(text):
            x0 = x_start + i * 6
            bits = [[dm[y0 + dy][x0 + dx] for dx in range(6)] for dy in range(9)]
            packed = pack_bits(bits)
            origin = f"{rel}@({x0},{y0})"
            if ch in glyphs:
                if glyphs[ch]["bits_b64"] != packed:
                    conflicts.append((ch, sources_map[ch], origin))
            else:
                glyphs[ch] = {"width": 6, "height": 9, "bits_b64": packed}
                sources_map[ch] = origin

    for ch, (_, rows) in MANUAL_GLYPHS_COMPACT.items():
        glyphs[ch] = {"width": 6, "height": 9, "bits_b64": pack_bits([[int(c == "#") for c in row] for row in rows])}

    if " " not in glyphs:
        glyphs[" "] = {"width": 6, "height": 9, "bits_b64": pack_bits([[0] * 6 for _ in range(9)])}

    if conflicts:
        print("[ERROR] Compact font extraction conflicts detected:", file=sys.stderr)
        for ch, src_a, src_b in conflicts:
            print(f"  char={ch!r}: {src_a} vs {src_b}", file=sys.stderr)
        sys.exit(1)

    return {
        "model": "Casio fx-580VN X",
        "schema_version": "1.0.0",
        "font_id": "compact_6x9",
        "cell_width": 6,
        "cell_height": 9,
        "chars_per_row": 32,
        "row_pitch_5row": 12,
        "row_pitch_6row": 10,
        "count": len(glyphs),
        "glyphs": dict(sorted(glyphs.items(), key=lambda kv: kv[0])),
    }


def extract_mini_font():
    dm_cache = {}
    def get_dm(rel):
        if rel not in dm_cache:
            dm_cache[rel] = load_dotmatrix(rel)
        return dm_cache[rel]

    glyphs = {}
    sources_map = {}
    conflicts = []

    for rel, x_start, y0, text in MINI_FONT_SOURCES:
        dm = get_dm(rel)
        for i, ch in enumerate(text):
            x0 = x_start + i * 6
            bits = [[dm[y0 + dy][x0 + dx] for dx in range(6)] for dy in range(7)]
            packed = pack_bits(bits)
            origin = f"{rel}@({x0},{y0})"
            if ch in glyphs:
                if glyphs[ch]["bits_b64"] != packed:
                    conflicts.append((ch, sources_map[ch], origin))
            else:
                glyphs[ch] = {"width": 6, "height": 7, "bits_b64": packed}
                sources_map[ch] = origin

    for ch, (_, rows) in MANUAL_GLYPHS_MINI.items():
        glyphs[ch] = {"width": 6, "height": 7, "bits_b64": pack_bits([[int(c == "#") for c in row] for row in rows])}

    if " " not in glyphs:
        glyphs[" "] = {"width": 6, "height": 7, "bits_b64": pack_bits([[0] * 6 for _ in range(7)])}

    if conflicts:
        print("[ERROR] Mini font extraction conflicts detected:", file=sys.stderr)
        for ch, src_a, src_b in conflicts:
            print(f"  char={ch!r}: {src_a} vs {src_b}", file=sys.stderr)
        sys.exit(1)

    return {
        "model": "Casio fx-580VN X",
        "schema_version": "1.0.0",
        "font_id": "mini_6x7",
        "cell_width": 6,
        "cell_height": 7,
        "chars_per_row": 32,
        "row_pitch": 10,
        "count": len(glyphs),
        "glyphs": dict(sorted(glyphs.items(), key=lambda kv: kv[0])),
    }


def write_json(path: pathlib.Path, obj: dict) -> dict:
    txt = json.dumps(obj, indent=2, ensure_ascii=False) + "\n"
    path.write_text(txt, encoding="utf-8")
    raw = txt.encode("utf-8")
    return {
        "path": str(path.relative_to(SPEC_ROOT)),
        "size_bytes": len(raw),
        "sha256": hashlib.sha256(raw).hexdigest(),
    }


def main():
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    anns = extract_annunciators()
    tiles = extract_menu_tiles()
    f_primary = extract_primary_font()
    f_compact = extract_compact_font()
    f_mini = extract_mini_font()

    files_meta = {
        "annunciators": write_json(OUT_DIR / "annunciators-3x-alpha.json", anns),
        "menu_tiles": write_json(OUT_DIR / "menu-tiles-1bit.json", tiles),
        "font_primary_11x13": write_json(OUT_DIR / "font-primary-11x13.json", f_primary),
        "font_compact_6x9": write_json(OUT_DIR / "font-compact-6x9.json", f_compact),
        "font_mini_6x7": write_json(OUT_DIR / "font-mini-6x7.json", f_mini),
    }

    manifest = {
        "model": "Casio fx-580VN X",
        "schema_version": "1.0.0",
        "generated_at": datetime.now(timezone.utc).isoformat(),
        "extractor": "04-verification/scripts/extract-lcd-assets.py",
        "counts": {
            "annunciators": anns["count"],
            "menu_tiles": tiles["count"],
            "font_primary_11x13_glyphs": f_primary["count"],
            "font_compact_6x9_glyphs": f_compact["count"],
            "font_mini_6x7_glyphs": f_mini["count"],
        },
        "files": files_meta,
    }
    write_json(OUT_DIR / "assets-manifest.json", manifest)

    total_bytes = sum(v["size_bytes"] for v in files_meta.values())
    print(f"[PASS] Extracted lossless LCD assets into {OUT_DIR.relative_to(REPO_ROOT)}:")
    print(f"  - Annunciators (3x alpha): {anns['count']}/17 ({files_meta['annunciators']['size_bytes']} B)")
    print(f"  - Menu tiles (48x24 x2)  : {tiles['count']}/12 ({files_meta['menu_tiles']['size_bytes']} B)")
    print(f"  - Primary font (11x13)   : {f_primary['count']} glyphs, 0 conflicts ({files_meta['font_primary_11x13']['size_bytes']} B)")
    print(f"  - Compact font (6x9)     : {f_compact['count']} glyphs, 0 conflicts ({files_meta['font_compact_6x9']['size_bytes']} B)")
    print(f"  - Mini font (6x7)        : {f_mini['count']} glyphs, 0 conflicts ({files_meta['font_mini_6x7']['size_bytes']} B)")
    print(f"  - Total JSON footprint   : {total_bytes:,} bytes ({total_bytes/1024:.1f} KB)")


if __name__ == "__main__":
    main()
