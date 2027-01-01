#!/usr/bin/env python3
"""Data-driven Z4 preview generator reading strictly from 02-extracted-blueprint/*.json and 03-svg-glyphs/key-symbols.svg."""
import json
import pathlib
import re

BASE = pathlib.Path("casio-fx580vnx-ui-spec")
geom = json.loads((BASE / "02-extracted-blueprint/geometry.json").read_text(encoding="utf-8"))
pal = json.loads((BASE / "02-extracted-blueprint/palette-and-materials.json").read_text(encoding="utf-8"))
km = json.loads((BASE / "02-extracted-blueprint/keycaps-matrix.json").read_text(encoding="utf-8"))
svg_raw = (BASE / "03-svg-glyphs/key-symbols.svg").read_text(encoding="utf-8")

m = re.search(r"<defs>(.*?)</defs>", svg_raw, re.S)
defs_inner = m.group(1)
inks = {k: v["hex"] for k, v in pal["branding_and_ink_layers"].items()}


def rounded_rect_path(x, y, w, h, rtl, rtr, rbr, rbl):
    return (
        f"M {x+rtl:.2f},{y:.2f} "
        f"H {x+w-rtr:.2f} Q {x+w:.2f},{y:.2f} {x+w:.2f},{y+rtr:.2f} "
        f"V {y+h-rbr:.2f} Q {x+w:.2f},{y+h:.2f} {x+w-rbr:.2f},{y+h:.2f} "
        f"H {x+rbl:.2f} Q {x:.2f},{y+h:.2f} {x:.2f},{y+h-rbl:.2f} "
        f"V {y+rtl:.2f} Q {x:.2f},{y:.2f} {x+rtl:.2f},{y:.2f} Z"
    )


def draw_key_shell(x, y, w, h, extra_corner, r_std=3.5, r_ext=9.2):
    r = [r_std, r_std, r_std, r_std]  # tl, tr, br, bl
    if extra_corner == "top-left":
        r[0] = r_ext
    elif extra_corner == "top-right":
        r[1] = r_ext
    elif extra_corner == "bottom-right":
        r[2] = r_ext
    elif extra_corner == "bottom-left":
        r[3] = r_ext
    rw = [v + 1.0 for v in r]
    well = rounded_rect_path(x - 1.2, y - 1.2, w + 2.4, h + 2.4, *rw)
    cap = rounded_rect_path(x, y, w, h, *r)
    return (
        f'<path d="{well}" fill="#121316" stroke="#3F4248" stroke-width="0.5"/>\n'
        f'<path d="{cap}" fill="url(#sciKeyGrad)" stroke="#4C5057" stroke-width="0.7"/>'
    )


def draw_corner_brackets(cx, y_top, half_w, h, color):
    xl = cx - half_w
    xr = cx + half_w
    yb = y_top + h
    return (
        f'<path d="M {xl+1.6:.1f},{y_top:.1f} H {xl:.1f} V {yb:.1f} '
        f'M {xr-1.6:.1f},{y_top:.1f} H {xr:.1f} V {yb:.1f}" '
        f'fill="none" stroke="{color}" stroke-width="1.15" stroke-linecap="square" stroke-linejoin="miter"/>'
    )


# Z3 transition overlap (D-Pad bottom + top 4 function keys) so y=248..283 aligns seamlessly
z3_svg = [
    """
  <g>
    <path d="M 133.5,209.0 C 149.0,209.0 179.0,229.8 179.0,240.5 C 179.0,251.2 149.0,272.0 133.5,272.0 C 118.0,272.0 88.0,251.2 88.0,240.5 C 88.0,229.8 118.0,209.0 133.5,209.0 Z" fill="#181A1E" stroke="#3F4248" stroke-width="0.7"/>
    <path d="M 133.5,210.9 C 148.0,210.9 176.7,230.5 176.7,240.5 C 176.7,250.5 148.0,270.1 133.5,270.1 C 119.0,270.1 90.3,250.5 90.3,240.5 C 90.3,230.5 119.0,210.9 133.5,210.9 Z" fill="#0A0B0E"/>
    <clipPath id="clipDpadRingZ4">
      <path d="M 133.5,213.2 C 146.5,213.2 174.0,231.8 174.0,240.5 C 174.0,249.2 146.5,267.8 133.5,267.8 C 120.5,267.8 93.0,249.2 93.0,240.5 C 93.0,231.8 120.5,213.2 133.5,213.2 Z"/>
    </clipPath>
    <g clip-path="url(#clipDpadRingZ4)">
      <polygon points="133.5,240.5 106.5,212.3 160.5,212.3" fill="url(#dpTopGrad)"/>
      <polygon points="133.5,240.5 106.5,268.7 160.5,268.7" fill="url(#dpBotGrad)"/>
      <polygon points="133.5,240.5 106.5,212.3 92.0,212.3 92.0,268.7 106.5,268.7" fill="url(#dpLeftGrad)"/>
      <polygon points="133.5,240.5 160.5,212.3 175.0,212.3 175.0,268.7 160.5,268.7" fill="url(#dpRightGrad)"/>
      <line x1="106.5" y1="212.3" x2="160.5" y2="268.7" stroke="#0B0C0F" stroke-width="3.6"/>
      <line x1="106.5" y1="268.7" x2="160.5" y2="212.3" stroke="#0B0C0F" stroke-width="3.6"/>
    </g>
    <path d="M 133.5,213.2 C 146.5,213.2 174.0,231.8 174.0,240.5 C 174.0,249.2 146.5,267.8 133.5,267.8 C 120.5,267.8 93.0,249.2 93.0,240.5 C 93.0,231.8 120.5,213.2 133.5,213.2 Z" fill="none" stroke="#1E2025" stroke-width="1.1"/>
    <path d="M 133.5,226.4 C 141.6,226.4 152.8,234.6 152.8,240.5 C 152.8,246.4 141.6,254.6 133.5,254.6 C 125.4,254.6 114.2,246.4 114.2,240.5 C 114.2,234.6 125.4,226.4 133.5,226.4 Z" fill="#08090B"/>
    <path d="M 133.5,228.0 C 140.9,228.0 151.0,235.3 151.0,240.5 C 151.0,245.7 140.9,253.0 133.5,253.0 C 126.1,253.0 116.0,245.7 116.0,240.5 C 116.0,235.3 126.1,228.0 133.5,228.0 Z" fill="url(#dpCenterGrad)" stroke="#26292F" stroke-width="0.7"/>
  </g>
"""
]

z3_top = geom["zones"]["Z3"]["top_function_keys"]
for kid, g in z3_top["keys"].items():
    x, y, w, h = g["x"], g["y"], g["w"], g["h"]
    parts = [draw_key_shell(x, y, w, h, g["extra_round_corner"], z3_top["standard_radius_px"], z3_top["outer_corner_radius_px"])]
    if kid == "KEY_OPTN":
        parts.append(f'<text x="{x+w/2:.1f}" y="{y+12.3:.1f}" text-anchor="middle" fill="#FFFFFF" font-family="Arial, Helvetica, sans-serif" font-size="8.9" font-weight="700" letter-spacing="0.15">OPTN</text>')
    elif kid == "KEY_CALC":
        parts.append(f'<text x="{x+1.9:.1f}" y="{y-3.4:.1f}" fill="{inks["ink_shift_yellow"]}" font-family="Arial, sans-serif" font-size="6.3" font-weight="700">SOLVE</text>')
        parts.append(f'<text x="{x+w-2.5:.1f}" y="{y-3.2:.1f}" text-anchor="end" fill="{inks["ink_alpha_pink_red"]}" font-family="Arial, sans-serif" font-size="7.5" font-weight="700">=</text>')
        parts.append(f'<text x="{x+w/2:.1f}" y="{y+12.3:.1f}" text-anchor="middle" fill="#FFFFFF" font-family="Arial, Helvetica, sans-serif" font-size="8.9" font-weight="700" letter-spacing="0.15">CALC</text>')
    elif kid == "KEY_INT":
        parts.append(f'<use href="#glyph-deriv" x="{x+2.0:.1f}" y="{y-13.3:.1f}" width="18" height="10.5" color="{inks["ink_shift_yellow"]}"/>')
        parts.append(f'<text x="{x+27.3:.1f}" y="{y-4.5:.1f}" text-anchor="middle" fill="{inks["ink_alpha_pink_red"]}" font-family="Arial, sans-serif" font-size="8.5" font-weight="700">:</text>')
        parts.append(f'<use href="#glyph-integral" x="{x+4.5:.1f}" y="{y+1.8:.1f}" width="23.5" height="14.2" color="#FFFFFF"/>')
    elif kid == "KEY_X":
        parts.append(f'<use href="#glyph-sum" x="{x+2.0:.1f}" y="{y-13.6:.1f}" width="13.5" height="10.8" color="{inks["ink_shift_yellow"]}"/>')
        parts.append(f'<use href="#glyph-prod" x="{x+17.0:.1f}" y="{y-13.6:.1f}" width="13.5" height="10.8" color="{inks["ink_alpha_pink_red"]}"/>')
        parts.append(f'<use href="#glyph-math-x" x="{x+8.0:.1f}" y="{y+1.8:.1f}" width="16.8" height="13.6" color="#FFFFFF"/>')
    z3_svg.append("<g>\n" + "\n".join(parts) + "\n</g>")

# All 18 Z4 keys driven by geometry.json + keycaps-matrix.json
z4_grid = geom["zones"]["Z4"]["grid_6x3"]
z4_keys_meta = {k["key_id"]: k for k in km["keys"] if k["zone"] == "Z4"}

face_glyph_box = {
    "glyph-frac":    (22.0, 15.2, 5.1, 1.5),
    "glyph-sqrt":    (24.0, 14.8, 4.1, 1.5),
    "glyph-x2":      (22.0, 15.2, 5.1, 1.5),
    "glyph-xpow":    (23.2, 15.2, 4.5, 1.5),
    "glyph-logbase": (28.0, 14.8, 2.2, 1.7),
    "glyph-dms":     (26.0, 15.0, 3.1, 1.6),
    "glyph-xinv":    (24.0, 15.0, 4.1, 1.6),
    "glyph-sd":      (28.0, 14.8, 2.1, 1.7),
}

legend_glyph_box = {
    "glyph-mixed-frac":   (15.5, 10.6, 0.8, -11.8),
    "glyph-cbrt":         (16.0, 10.4, 0.5, -11.6),
    "glyph-recur":        (13.0, 9.0, 18.6, -10.6),
    "glyph-x3":           (13.0, 9.2, 1.4, -10.8),
    "glyph-nthroot":      (16.0, 10.2, 0.4, -11.5),
    "glyph-10pow":        (14.5, 9.4, 0.6, -10.8),
    "glyph-epow":         (12.2, 9.4, 1.0, -10.8),
    "glyph-xfact":        (13.2, 9.2, 2.2, -10.8),
    "glyph-angle":        (9.2,  8.2, 3.2, -10.2),
    "glyph-eng-left":     (9.2,  8.2, 14.4, -10.2),
    "glyph-mixed-toggle": (21.2, 9.8, 0.0, -11.4),
}

z4_svg = []
for kid, g in z4_grid["keys"].items():
    meta = z4_keys_meta[kid]
    x, y, w, h = g["x"], g["y"], g["w"], g["h"]
    parts = [
        draw_key_shell(
            x, y, w, h,
            g["extra_round_corner"],
            z4_grid["standard_radius_px"],
            z4_grid["outer_bottom_corner_radius_px"],
        )
    ]

    if meta.get("face_svg_glyph_id"):
        gid = meta["face_svg_glyph_id"]
        gw, gh, dx, dy = face_glyph_box[gid]
        parts.append(f'<use href="#{gid}" x="{x+dx:.2f}" y="{y+dy:.2f}" width="{gw:.2f}" height="{gh:.2f}" color="#FFFFFF"/>')
    elif meta.get("face_label"):
        lbl = meta["face_label"]
        if lbl == "(−)":
            parts.append(
                f'<text x="{x+w/2:.2f}" y="{y+12.3:.2f}" text-anchor="middle" fill="#FFFFFF" '
                f'font-family="Arial, Helvetica, sans-serif" font-size="10.2" font-weight="700" letter-spacing="1.4">(−)</text>'
            )
        else:
            fsize = "9.8" if lbl in ("sin", "cos", "tan", "ln") else ("9.2" if lbl in ("STO", "ENG", "M+") else "11.2")
            y_off = 12.6 if lbl in ("(", ")") else 12.4
            parts.append(
                f'<text x="{x+w/2:.2f}" y="{y+y_off:.2f}" text-anchor="middle" fill="#FFFFFF" '
                f'font-family="Arial, Helvetica, sans-serif" font-size="{fsize}" font-weight="700" letter-spacing="0.1">{lbl}</text>'
            )

    for leg in meta.get("top_legends", []):
        color = inks[leg["ink"]]
        align = leg["align"]
        if leg.get("svg_glyph_id"):
            gid = leg["svg_glyph_id"]
            gw, gh, dx, dy = legend_glyph_box[gid]
            parts.append(f'<use href="#{gid}" x="{x+dx:.2f}" y="{y+dy:.2f}" width="{gw:.2f}" height="{gh:.2f}" color="{color}"/>')
            if leg.get("bracket_ink"):
                bcol = inks[leg["bracket_ink"]]
                parts.append(draw_corner_brackets(x + dx + gw / 2, y - 5.6, 5.1, 4.1, bcol))
        else:
            txt = leg["text"]
            italic = leg.get("italic_serif", False)
            if align == "center":
                tx, anchor = x + w / 2, "middle"
            elif align == "left":
                if txt == ",":
                    tx, anchor = x + 5.8, "middle"
                elif txt == "log":
                    tx, anchor = x + 3.0, "start"
                else:
                    tx, anchor = x + 1.4, "start"
            else:
                if leg.get("bracket_ink"):
                    tx, anchor = x + w - 6.6, "middle"
                elif txt in ("DEC", "HEX", "BIN", "OCT"):
                    tx, anchor = x + w - 0.6, "end"
                elif txt in ("x", "y", "z", "M", "i"):
                    tx, anchor = x + w - 4.0, "middle"
                else:
                    tx, anchor = x + w - 1.2, "end"

            if txt.endswith("⁻¹"):
                stem = txt[:-2]
                parts.append(
                    f'<text x="{tx:.2f}" y="{y-3.4:.2f}" text-anchor="{anchor}" fill="{color}" '
                    f'font-family="Arial, sans-serif" font-size="6.4" font-weight="700">{stem}'
                    f'<tspan dy="-2.2" font-size="4.6">−1</tspan></text>'
                )
            elif italic:
                fsize = "8.8" if txt == "i" else "8.4"
                parts.append(
                    f'<text x="{tx:.2f}" y="{y-3.2:.2f}" text-anchor="{anchor}" fill="{color}" '
                    f'font-family="Georgia, Times New Roman, serif" font-style="italic" font-weight="700" font-size="{fsize}">{txt}</text>'
                )
            else:
                fsize = (
                    "6.5" if txt in ("RECALL", "FACT", "Abs", "log", "M−")
                    else ("6.3" if txt in ("DEC", "HEX", "BIN", "OCT")
                          else ("7.2" if txt in ("A", "B", "C", "D", "E", "F", "M", "÷R") else "8.2"))
                )
                y_leg = y - 3.6 if txt == "," else y - 3.4
                parts.append(
                    f'<text x="{tx:.2f}" y="{y_leg:.2f}" text-anchor="{anchor}" fill="{color}" '
                    f'font-family="Arial, Helvetica, sans-serif" font-size="{fsize}" font-weight="700">{txt}</text>'
                )

            if leg.get("bracket_ink"):
                bcol = inks[leg["bracket_ink"]]
                parts.append(draw_corner_brackets(tx, y - 5.1, 4.7, 3.6, bcol))

    z4_svg.append("<g>\n" + "\n".join(parts) + "\n</g>")

outer_path = geom["chassis"]["outer_shell_white_path"]
inner_path = geom["chassis"]["inner_faceplate_dark_path"]

html = f"""<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8"/>
<style>
  html, body {{ margin: 0; padding: 0; width: 1072px; height: 528px; overflow: hidden; background: #ffffff; }}
  svg {{ display: block; width: 1072px; height: 528px; }}
</style>
</head>
<body>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 248 268 132" width="1072" height="528">
  <defs>
    {defs_inner}
    <linearGradient id="dpTopGrad" x1="0.1" y1="0.1" x2="0.85" y2="0.95">
      <stop offset="0%" stop-color="#F2F4F7"/><stop offset="35%" stop-color="#B6BCC4"/>
      <stop offset="70%" stop-color="#60656E"/><stop offset="100%" stop-color="#353940"/>
    </linearGradient>
    <linearGradient id="dpBotGrad" x1="0.15" y1="0.05" x2="0.75" y2="1">
      <stop offset="0%" stop-color="#3E424A"/><stop offset="45%" stop-color="#8A909A"/>
      <stop offset="80%" stop-color="#DCE0E6"/><stop offset="100%" stop-color="#F5F7FA"/>
    </linearGradient>
    <linearGradient id="dpLeftGrad" x1="0.5" y1="0" x2="0.5" y2="1">
      <stop offset="0%" stop-color="#E6EAF0"/><stop offset="32%" stop-color="#9096A0"/>
      <stop offset="75%" stop-color="#6E747D"/><stop offset="100%" stop-color="#52575F"/>
    </linearGradient>
    <linearGradient id="dpRightGrad" x1="0.15" y1="0.1" x2="0.9" y2="0.9">
      <stop offset="0%" stop-color="#4A4E56"/><stop offset="40%" stop-color="#8A9099"/>
      <stop offset="78%" stop-color="#C2C7CF"/><stop offset="100%" stop-color="#767C85"/>
    </linearGradient>
    <radialGradient id="dpCenterGrad" cx="48%" cy="42%" r="60%">
      <stop offset="0%" stop-color="#1E2024"/><stop offset="100%" stop-color="#0E1013"/>
    </radialGradient>
    <linearGradient id="sciKeyGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#3E4147"/>
      <stop offset="48%" stop-color="#2D3035"/>
      <stop offset="100%" stop-color="#1F2125"/>
    </linearGradient>
    <clipPath id="clipInnerFaceZ4"><path d="{inner_path}"/></clipPath>
  </defs>

  <path d="{outer_path}" fill="#E6E5E8" stroke="#C4C2C7" stroke-width="0.6"/>
  <path d="{inner_path}" fill="#141518" stroke="#0C0D0F" stroke-width="1.2"/>
  <g clip-path="url(#clipInnerFaceZ4)">
    <rect x="0" y="246" width="268" height="136" fill="url(#pattern-carbon-y)"/>
  </g>

  {"".join(z3_svg)}
  {"".join(z4_svg)}
</svg>
</body>
</html>
"""

out = BASE / "04-verification/z4-preview.html"
out.write_text(html, encoding="utf-8")
print(f"Generated {out} ({len(html)} bytes), 18 Z4 keys + Z3 transition band.")
