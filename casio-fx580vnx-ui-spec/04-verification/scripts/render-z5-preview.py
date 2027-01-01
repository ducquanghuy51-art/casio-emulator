#!/usr/bin/env python3
"""Data-driven Z5 preview generator reading strictly from 02-extracted-blueprint/*.json and 03-svg-glyphs/key-symbols.svg."""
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


def draw_z5_key_shell(x, y, w, h, style, extra_corner, r_std, r_top, r_bot):
    r = [r_std, r_std, r_std, r_std]
    if extra_corner == "top-left":
        r[0] = r_top
    elif extra_corner == "top-right":
        r[1] = r_top
    elif extra_corner == "bottom-right":
        r[2] = r_bot
    elif extra_corner == "bottom-left":
        r[3] = r_bot

    rw = [v + 1.1 for v in r]
    well = rounded_rect_path(x - 1.3, y - 1.3, w + 2.6, h + 2.6, *rw)
    cap = rounded_rect_path(x, y, w, h, *r)
    ri = [max(1.5, v - 1.2) for v in r]
    inner_face = rounded_rect_path(x + 1.3, y + 1.3, w - 2.6, h - 2.6, *ri)

    if style == "del_ac_royal_blue":
        return (
            f'<path d="{well}" fill="#0E1014" stroke="#363940" stroke-width="0.5"/>\n'
            f'<path d="{cap}" fill="url(#blueKeyGrad)" stroke="#5579D6" stroke-width="0.7"/>\n'
            f'<path d="{inner_face}" fill="none" stroke="rgba(255,255,255,0.16)" stroke-width="0.6"/>'
        )
    else:
        return (
            f'<path d="{well}" fill="#0E1014" stroke="#363940" stroke-width="0.5"/>\n'
            f'<path d="{cap}" fill="url(#silverKeyGrad)" stroke="#FFFFFF" stroke-width="0.7"/>\n'
            f'<path d="{inner_face}" fill="none" stroke="rgba(255,255,255,0.55)" stroke-width="0.6"/>'
        )


z5_grid = geom["zones"]["Z5"]["grid_5x4"]
z5_keys_meta = {k["key_id"]: k for k in km["keys"] if k["zone"] == "Z5"}

z5_svg = []
for kid, g in z5_grid["keys"].items():
    meta = z5_keys_meta[kid]
    x, y, w, h = g["x"], g["y"], g["w"], g["h"]
    style = meta["keycap_style"]
    parts = [
        draw_z5_key_shell(
            x, y, w, h, style, g["extra_round_corner"],
            z5_grid["standard_radius_px"],
            z5_grid["outer_top_corner_radius_px"],
            z5_grid["outer_bottom_corner_radius_px"],
        )
    ]

    # Face ink color: white on royal blue DEL/AC, deep black on silver keys
    face_color = "#FFFFFF" if style == "del_ac_royal_blue" else "#101216"

    if meta.get("face_svg_glyph_id"):
        gid = meta["face_svg_glyph_id"]
        if gid == "glyph-x10x":
            gw, gh = 35.0, 20.2
            parts.append(f'<use href="#{gid}" x="{x+(w-gw)/2:.2f}" y="{y+2.6:.2f}" width="{gw:.2f}" height="{gh:.2f}" color="{face_color}"/>')
        elif gid in ("glyph-mul", "glyph-div", "glyph-plus", "glyph-minus", "glyph-eq", "glyph-dot"):
            gw, gh = 20.4, 20.4
            parts.append(f'<use href="#{gid}" x="{x+(w-gw)/2:.2f}" y="{y+(h-gh)/2:.2f}" width="{gw:.2f}" height="{gh:.2f}" color="{face_color}"/>')
        else:
            # Geometric digits 0..9
            gw, gh = 18.6, 18.6
            parts.append(f'<use href="#{gid}" x="{x+(w-gw)/2:.2f}" y="{y+(h-gh)/2:.2f}" width="{gw:.2f}" height="{gh:.2f}" color="{face_color}"/>')
    elif meta.get("face_label"):
        lbl = meta["face_label"]
        if lbl in ("DEL", "AC"):
            parts.append(
                f'<text x="{x+w/2:.2f}" y="{y+18.8:.2f}" text-anchor="middle" fill="{face_color}" '
                f'font-family="Arial, Helvetica, sans-serif" font-size="14.5" font-weight="600" letter-spacing="0.1">{lbl}</text>'
            )
        else:
            # Ans
            parts.append(
                f'<text x="{x+w/2:.2f}" y="{y+18.8:.2f}" text-anchor="middle" fill="{face_color}" '
                f'font-family="Arial, Helvetica, sans-serif" font-size="14.4" font-weight="600" letter-spacing="-0.2">{lbl}</text>'
            )

    # Top legends (Round 2: exact baseline y - 2.9 matching z5-numeric-pad.png)
    for leg in meta.get("top_legends", []):
        color = inks[leg["ink"]]
        align = leg["align"]
        if leg.get("svg_glyph_id"):
            gid = leg["svg_glyph_id"]
            gw, gh = 11.4, 7.2
            parts.append(f'<use href="#{gid}" x="{x+(w-gw)/2:.2f}" y="{y-8.9:.2f}" width="{gw:.2f}" height="{gh:.2f}" color="{color}"/>')
        else:
            txt = leg["text"]
            italic = leg.get("italic_serif", False)
            if align == "center":
                tx, anchor = x + w / 2, "middle"
            elif align == "left":
                if txt == "π":
                    tx, anchor = x + 6.5, "middle"
                elif txt == "%":
                    tx, anchor = x + 5.5, "middle"
                elif txt == "Ran#":
                    tx, anchor = x - 0.2, "start"
                else:
                    tx, anchor = x + 1.4, "start"
            else:
                if txt == "e":
                    tx, anchor = x + w - 6.5, "middle"
                elif txt in ("RanInt", "PreAns"):
                    tx, anchor = x + w + 0.4, "end"
                else:
                    tx, anchor = x + w - 1.2, "end"

            if italic:
                parts.append(
                    f'<text x="{tx:.2f}" y="{y-2.9:.2f}" text-anchor="{anchor}" fill="{color}" '
                    f'font-family="Georgia, Times New Roman, serif" font-style="italic" font-weight="700" font-size="7.6">{txt}</text>'
                )
            else:
                fsize = "6.1" if txt in ("Ran#", "RanInt", "PreAns") else ("6.5" if txt in ("CONST", "CONV", "RESET", "INS", "UNDO", "OFF", "nPr", "GCD", "nCr", "LCM", "Pol", "Int", "Rec", "Intg", "Rnd") else "7.2")
                parts.append(
                    f'<text x="{tx:.2f}" y="{y-2.9:.2f}" text-anchor="{anchor}" fill="{color}" '
                    f'font-family="Arial, Helvetica, sans-serif" font-size="{fsize}" font-weight="700" letter-spacing="-0.1">{txt}</text>'
                )

    z5_svg.append("<g>\n" + "\n".join(parts) + "\n</g>")

outer_path = geom["chassis"]["outer_shell_white_path"]
inner_path = geom["chassis"]["inner_faceplate_dark_path"]

html = f"""<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8"/>
<style>
  html, body {{ margin: 0; padding: 0; width: 1072px; height: 772px; overflow: hidden; background: #ffffff; }}
  svg {{ display: block; width: 1072px; height: 772px; }}
</style>
</head>
<body>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 376 268 193" width="1072" height="772">
  <defs>
    {defs_inner}
    <!-- Pearl white outer cradle with subtle bottom chin shading matching z5-numeric-pad.png -->
    <linearGradient id="whiteChinGrad" x1="0" y1="0.88" x2="0" y2="1">
      <stop offset="0%" stop-color="#EAE9EC"/>
      <stop offset="55%" stop-color="#D3D2D6"/>
      <stop offset="100%" stop-color="#B0AEB3"/>
    </linearGradient>
    <!-- Authentic silver-white numeric keycap metallic sheen -->
    <linearGradient id="silverKeyGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#F6F6F8"/>
      <stop offset="18%" stop-color="#E6E5E8"/>
      <stop offset="82%" stop-color="#DCDCE0"/>
      <stop offset="100%" stop-color="#C8C7CC"/>
    </linearGradient>
    <!-- Authentic Casio Royal Blue DEL / AC keycap -->
    <linearGradient id="blueKeyGrad" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#365DC2"/>
      <stop offset="22%" stop-color="#274CB0"/>
      <stop offset="82%" stop-color="#20429C"/>
      <stop offset="100%" stop-color="#193582"/>
    </linearGradient>
    <clipPath id="clipInnerFaceZ5"><path d="{inner_path}"/></clipPath>
  </defs>

  <path d="{outer_path}" fill="url(#whiteChinGrad)" stroke="#BDBBC0" stroke-width="0.6"/>
  <path d="{inner_path}" fill="#141518" stroke="#0C0D0F" stroke-width="1.2"/>
  <g clip-path="url(#clipInnerFaceZ5)">
    <rect x="0" y="374" width="268" height="190" fill="url(#pattern-carbon-y)"/>
  </g>

  {"".join(z5_svg)}
</svg>
</body>
</html>
"""

out = BASE / "04-verification/z5-preview.html"
out.write_text(html, encoding="utf-8")
print(f"Generated {out} ({len(html)} bytes), 20 Z5 keys + bottom pearl-white chin.")
