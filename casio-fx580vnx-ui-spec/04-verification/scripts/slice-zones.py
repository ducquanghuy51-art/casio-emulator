#!/usr/bin/env python3
"""
Phase 2.1 — Zone Slicer & Raw Hex Color Sampler for Casio fx-580VN X Ground Truth.

Reads:
  casio-fx580vnx-ui-spec/00-official-sources/faceplate/faceplate-ortho-raw.png

Writes:
  casio-fx580vnx-ui-spec/01-zone-crops/z1-header-bezel.png
  casio-fx580vnx-ui-spec/01-zone-crops/z2-lcd-frame.png
  casio-fx580vnx-ui-spec/01-zone-crops/z3-top-cluster-dpad.png
  casio-fx580vnx-ui-spec/01-zone-crops/z4-scientific-pad.png
  casio-fx580vnx-ui-spec/01-zone-crops/z5-numeric-pad.png
  casio-fx580vnx-ui-spec/01-zone-crops/_zones-ruler-grid.png
  casio-fx580vnx-ui-spec/01-zone-crops/_raw-color-samples.json

All boundaries are expressed in percentage of the cropped orthographic body so the
script works identically on both the Option A 268x569 official image and any future
>=1200px high-resolution upgrade.
"""

from __future__ import annotations

import json
import os
from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
SRC_IMG = ROOT / "00-official-sources" / "faceplate" / "faceplate-ortho-raw.png"
OUT_DIR = ROOT / "01-zone-crops"

# Canonical non-overlapping zone boundaries (% of faceplate height) + slight crop margin
# for visual inspection so no legend is clipped at the edge of an individual zone crop.
ZONES = [
    {
        "id": "Z1",
        "filename": "z1-header-bezel.png",
        "label": "Z1: Header, CASIO, fx-580VN X, CLASSWIZ, Top Carbon & White Rim",
        "canonical_y_pct": (0.0, 13.36),
        "crop_y_pct": (0.0, 14.5),
    },
    {
        "id": "Z2",
        "filename": "z2-lcd-frame.png",
        "label": "Z2: Recessed LCD Bezel & 192x63 STN Display",
        "canonical_y_pct": (13.36, 33.04),
        "crop_y_pct": (12.8, 33.8),
    },
    {
        "id": "Z3",
        "filename": "z3-top-cluster-dpad.png",
        "label": "Z3: Top Control Cluster (SHIFT/ALPHA/MENU/ON) + Metallic D-Pad + OPTN/CALC/Int/x",
        "canonical_y_pct": (33.04, 49.38),
        "crop_y_pct": (33.0, 49.8),
    },
    {
        "id": "Z4",
        "filename": "z4-scientific-pad.png",
        "label": "Z4: Scientific Function Pad (6 cols x 4 dark rows incl. OPTN..x transition)",
        "canonical_y_pct": (49.38, 66.43),
        "crop_y_pct": (43.5, 66.8),
    },
    {
        "id": "Z5",
        "filename": "z5-numeric-pad.png",
        "label": "Z5: Numeric & Arithmetic Pad (5 cols x 4 rows) + Bottom White Chin",
        "canonical_y_pct": (66.43, 100.0),
        "crop_y_pct": (66.0, 100.0),
    },
]


def rgb_to_hex(rgb: tuple[int, int, int]) -> str:
    return "#{:02X}{:02X}{:02X}".format(rgb[0], rgb[1], rgb[2])


def sample_patch(im: Image.Image, x_pct: float, y_pct: float, radius: int = 1) -> dict:
    w, h = im.size
    cx = max(radius, min(w - 1 - radius, round(x_pct / 100.0 * (w - 1))))
    cy = max(radius, min(h - 1 - radius, round(y_pct / 100.0 * (h - 1))))
    px = im.load()
    rs, gs, bs = [], [], []
    for dy in range(-radius, radius + 1):
        for dx in range(-radius, radius + 1):
            r, g, b = px[cx + dx, cy + dy]
            rs.append(r)
            gs.append(g)
            bs.append(b)
    avg = (round(sum(rs) / len(rs)), round(sum(gs) / len(gs)), round(sum(bs) / len(bs)))
    center = px[cx, cy]
    return {
        "coord_px": [cx, cy],
        "coord_pct": [round(cx / w * 100, 2), round(cy / h * 100, 2)],
        "radius_px": radius,
        "center_rgb": list(center),
        "center_hex": rgb_to_hex(center),
        "avg_rgb": list(avg),
        "avg_hex": rgb_to_hex(avg),
    }


def sample_peak_color(
    im: Image.Image,
    x_range_pct: tuple[float, float],
    y_range_pct: tuple[float, float],
    score_fn,
) -> dict:
    """Find the purest ink pixel inside a small legend ROI to avoid JPEG edge blending."""
    w, h = im.size
    px = im.load()
    x0 = max(0, int(x_range_pct[0] / 100.0 * w))
    x1 = min(w - 1, int(x_range_pct[1] / 100.0 * w))
    y0 = max(0, int(y_range_pct[0] / 100.0 * h))
    y1 = min(h - 1, int(y_range_pct[1] / 100.0 * h))
    best_score = -1e9
    best_pt = (x0, y0)
    best_rgb = px[x0, y0]
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            rgb = px[x, y]
            sc = score_fn(rgb)
            if sc > best_score:
                best_score = sc
                best_pt = (x, y)
                best_rgb = rgb
    return {
        "coord_px": [best_pt[0], best_pt[1]],
        "coord_pct": [round(best_pt[0] / w * 100, 2), round(best_pt[1] / h * 100, 2)],
        "roi_x_pct": list(x_range_pct),
        "roi_y_pct": list(y_range_pct),
        "peak_rgb": list(best_rgb),
        "peak_hex": rgb_to_hex(best_rgb),
    }


def draw_ruler_grid(im: Image.Image, out_path: Path) -> None:
    scale = 3
    w, h = im.size
    margin_l, margin_r, margin_t, margin_b = 58, 92, 34, 24
    canvas = Image.new("RGB", (w * scale + margin_l + margin_r, h * scale + margin_t + margin_b), (18, 22, 30))
    scaled = im.resize((w * scale, h * scale), Image.Resampling.LANCZOS)
    canvas.paste(scaled, (margin_l, margin_t))
    draw = ImageDraw.Draw(canvas)

    # 10% horizontal & vertical ticks
    for pct in range(0, 101, 10):
        x = margin_l + round(pct / 100.0 * (w * scale - 1))
        draw.line([(x, margin_t), (x, margin_t + h * scale)], fill=(56, 189, 248), width=1)
        draw.text((x - 10, 10), f"{pct}%", fill=(148, 163, 184))

    for pct in range(0, 101, 5):
        y = margin_t + round(pct / 100.0 * (h * scale - 1))
        line_col = (56, 189, 248) if pct % 10 == 0 else (40, 52, 72)
        draw.line([(margin_l, y), (margin_l + w * scale, y)], fill=line_col, width=1)
        if pct % 10 == 0:
            draw.text((8, y - 6), f"{pct:3d}%", fill=(148, 163, 184))

    # Canonical Z1-Z5 zone boundaries in high-contrast amber
    zone_colors = [
        (250, 204, 21),
        (52, 211, 153),
        (244, 114, 182),
        (167, 139, 250),
        (96, 165, 250),
    ]
    for idx, z in enumerate(ZONES):
        y0_pct, y1_pct = z["canonical_y_pct"]
        y0 = margin_t + round(y0_pct / 100.0 * (h * scale - 1))
        y1 = margin_t + round(y1_pct / 100.0 * (h * scale - 1))
        col = zone_colors[idx]
        draw.line([(margin_l, y0), (margin_l + w * scale + 12, y0)], fill=col, width=2)
        draw.line([(margin_l, y1), (margin_l + w * scale + 12, y1)], fill=col, width=2)
        mid_y = (y0 + y1) // 2
        draw.rectangle([(margin_l + w * scale + 14, mid_y - 16), (margin_l + w * scale + 86, mid_y + 16)], fill=col)
        draw.text((margin_l + w * scale + 20, mid_y - 10), f"{z['id']}", fill=(15, 23, 42))
        draw.text((margin_l + w * scale + 20, mid_y + 2), f"{y0_pct:.0f}-{y1_pct:.0f}%", fill=(15, 23, 42))

    canvas.save(out_path, "PNG")


def main() -> None:
    if not SRC_IMG.exists():
        raise FileNotFoundError(f"Missing Ground Truth faceplate: {SRC_IMG}")

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    im = Image.open(SRC_IMG).convert("RGB")
    w, h = im.size
    upscale = 4  # 4x sharp upscale for human visual verification

    crop_records = []
    for z in ZONES:
        cy0, cy1 = z["crop_y_pct"]
        py0 = max(0, int(round(cy0 / 100.0 * h)))
        py1 = min(h, int(round(cy1 / 100.0 * h)))
        crop = im.crop((0, py0, w, py1))
        up = crop.resize((crop.size[0] * upscale, crop.size[1] * upscale), Image.Resampling.LANCZOS)
        out_path = OUT_DIR / z["filename"]
        up.save(out_path, "PNG")
        crop_records.append({
            "id": z["id"],
            "filename": z["filename"],
            "label": z["label"],
            "canonical_y_pct": list(z["canonical_y_pct"]),
            "crop_y_pct": list(z["crop_y_pct"]),
            "crop_y_px": [py0, py1],
            "native_crop_size_px": list(crop.size),
            "upscaled_size_px": list(up.size),
        })

    draw_ruler_grid(im, OUT_DIR / "_zones-ruler-grid.png")

    # Direct pixel color sampling from faceplate-ortho-raw.png (verified off-glyph interiors)
    color_samples = {
        "source_image": "00-official-sources/faceplate/faceplate-ortho-raw.png",
        "source_dimensions_px": [w, h],
        "aspect_ratio_h_over_w": round(h / w, 4),
        "surfaces": {
            "outer_shell_white_bottom": sample_patch(im, 50.0, 97.6, radius=2),
            "outer_shell_white_top_rim": sample_patch(im, 50.0, 0.7, radius=1),
            "faceplate_carbon_top_mid": sample_patch(im, 50.0, 5.5, radius=2),
            "faceplate_carbon_below_lcd": sample_patch(im, 50.0, 34.5, radius=2),
            "faceplate_keypad_base": sample_patch(im, 4.5, 76.0, radius=1),
            "lcd_bezel_top_dark": sample_patch(im, 50.0, 14.0, radius=1),
            "lcd_bezel_bottom_slope": sample_patch(im, 50.0, 31.3, radius=2),
            "lcd_stn_background": sample_patch(im, 52.0, 27.6, radius=2),
            "lcd_stn_pixel_ink": sample_peak_color(im, (14.0, 40.0), (26.0, 29.0), lambda c: -(c[0] + c[1] + c[2])),
        },
        "keycaps": {
            "round_metal_highlight": sample_peak_color(im, (9.0, 17.0), (37.5, 42.0), lambda c: c[0] + c[1] + c[2]),
            "dpad_metal_highlight": sample_peak_color(im, (42.0, 58.0), (37.0, 41.0), lambda c: c[0] + c[1] + c[2]),
            "dpad_center_recess": sample_patch(im, 50.0, 42.5, radius=2),
            "scientific_key_fill": sample_patch(im, 53.0, 57.2, radius=1),
            "numeric_key_fill": sample_patch(im, 10.5, 70.5, radius=1),
            "del_ac_blue_fill": sample_peak_color(im, (78.0, 92.0), (69.0, 73.0), lambda c: c[2] * 2.0 - c[0] - c[1]),
        },
        "branding_and_5_ink_layers": {
            "brand_casio_white": sample_peak_color(im, (10.0, 34.0), (4.5, 7.2), lambda c: c[0] + c[1] + c[2]),
            "brand_classwiz_pink": sample_peak_color(im, (34.0, 66.0), (9.0, 12.0), lambda c: c[0] * 1.8 - c[1] * 0.9 - c[2] * 0.3),
            "ink_main_white": sample_peak_color(im, (8.0, 18.0), (46.5, 49.0), lambda c: c[0] + c[1] + c[2]),
            "ink_shift_yellow": sample_peak_color(im, (10.0, 40.0), (66.8, 68.5), lambda c: c[0] * 1.2 + c[1] * 1.1 - c[2] * 1.6),
            "ink_alpha_pink_red": sample_peak_color(im, (20.0, 32.0), (35.5, 37.5), lambda c: c[0] * 1.8 - c[1] * 0.9 - c[2] * 0.3),
            "ink_complex_purple": sample_peak_color(im, (24.0, 35.0), (61.2, 63.0), lambda c: c[2] * 1.5 + c[0] * 0.5 - c[1] * 1.4),
            "ink_basen_blue": sample_peak_color(im, (42.0, 66.0), (49.5, 51.5), lambda c: c[2] * 1.8 - c[0] * 1.1),
        },
    }

    summary = {
        "source_faceplate": "00-official-sources/faceplate/faceplate-ortho-raw.png",
        "dimensions_px": [w, h],
        "aspect_ratio_h_over_w": round(h / w, 4),
        "zones": crop_records,
        "color_samples": color_samples,
    }
    with open(OUT_DIR / "_raw-color-samples.json", "w", encoding="utf-8") as f:
        json.dump(summary, f, indent=2, ensure_ascii=False)

    print(f"Sliced {len(crop_records)} zones from {w}x{h} faceplate into {OUT_DIR}")
    for r in crop_records:
        print(f"  {r['id']}: {r['filename']} native={r['native_crop_size_px']} -> {r['upscaled_size_px']} (y={r['crop_y_px']})")


if __name__ == "__main__":
    main()
