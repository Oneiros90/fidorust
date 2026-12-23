#!/usr/bin/env python3
"""Draw the icons of the app: a copper plate with a schematic letter F.

On Windows, Linux and the web the plate is a superellipse that fills the icon. The macOS Dock draws
the icon as it is, so that one is on Apple's grid instead: a plate of 824 in a canvas of 1024, with
continuous corners and a shadow. Otherwise it would look larger and rounder than the others.

https://developer.apple.com/design/human-interface-guidelines/app-icons

Needs numpy, Pillow and, for the macOS icon, iconutil.
"""

from __future__ import annotations

import math
import subprocess
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[1]
TAURI_ICONS = ROOT / "apps/ui/src-tauri/icons"
PUBLIC = ROOT / "apps/ui/public"

SIZE = 1024
SUPERSAMPLE = 4
N = 5.0  # superellipse exponent (Windows / Linux / web)
PAD_RATIO = 0.012

# Apple's grid, measured on the icons of the system.
MAC_GRID = 1024
MAC_ART = 824
MAC_RADIUS_RATIO = 0.225  # 185.4 / 824
MAC_SMOOTHING = 0.7  # 0 is a circular arc
MAC_SHADOW_ALPHA = 0.26
MAC_SHADOW_BLUR = 16.0
MAC_SHADOW_DY = 6.0

# The F, on a canvas of 1024: its traces, and a pad at each end of them. The middle bar meets the
# stem without a pad.
STROKE = 58
VIA_R = 54
VIA_HOLE = 22
STEM_X, TOP_END_X, MID_END_X = 300, 724, 580
TOP_Y, MID_Y, BOT_Y = 290, 512, 734
TRACES = [
    [(STEM_X, TOP_Y), (TOP_END_X, TOP_Y)],
    [(STEM_X, TOP_Y), (STEM_X, BOT_Y)],
    [(STEM_X, MID_Y), (MID_END_X, MID_Y)],
]
PADS = [
    (STEM_X, TOP_Y),
    (TOP_END_X, TOP_Y),
    (MID_END_X, MID_Y),
    (STEM_X, BOT_Y),
]


def superellipse(cx: float, cy: float, rx: float, ry: float, n: float, steps: int = 720):
    pts: list[tuple[float, float]] = []
    exp = 2.0 / n
    for i in range(steps):
        t = 2.0 * math.pi * i / steps
        c, s = math.cos(t), math.sin(t)
        x = cx + rx * math.copysign(abs(c) ** exp, c)
        y = cy + ry * math.copysign(abs(s) ** exp, s)
        pts.append((x, y))
    return pts


def svg_path(pts: list[tuple[float, float]]) -> str:
    d = [f"M {pts[0][0]:.2f} {pts[0][1]:.2f}"]
    d += [f"L {x:.2f} {y:.2f}" for x, y in pts[1:]]
    d.append("Z")
    return " ".join(d)


def continuous_rounded_square(
    x: float, y: float, side: float, radius: float, smoothing: float, steps: int
) -> list[tuple[float, float]]:
    """A square with the corners of Apple and Figma: an arc, and a curve from it to each side."""
    arc_angle = math.radians(90 * (1 - smoothing))
    arc = math.sin(arc_angle / 2) * radius * math.sqrt(2)
    beta = math.radians(45 * smoothing)
    c = radius * math.tan((math.pi / 2 - arc_angle) / 4) * math.cos(beta)
    d = c * math.tan(beta)
    p = (1 + smoothing) * radius
    b = (p - arc - c - d) / 3
    a = 2 * b

    # The top right corner, as the distances from the top and from the right side. It is symmetric.
    curve = [(p, 0.0), (p - a, 0.0), (p - a - b, 0.0), (p - a - b - c, d)]
    half = []
    for i in range(steps + 1):
        t = i / steps
        weights = ((1 - t) ** 3, 3 * (1 - t) ** 2 * t, 3 * (1 - t) * t**2, t**3)
        half.append(tuple(sum(w * q[k] for w, q in zip(weights, curve)) for k in (0, 1)))
    arc_points = []
    for i in range(1, steps):
        angle = math.pi / 4 + arc_angle * (0.5 - i / steps)
        arc_points.append((radius - radius * math.cos(angle), radius - radius * math.sin(angle)))
    corner = half + arc_points + [(v, u) for u, v in reversed(half)]

    top_right = [(side - u, v) for u, v in corner]
    points = []
    for _ in range(4):
        points += top_right
        top_right = [(side - v, u) for u, v in top_right]
    return [(x + u, y + v) for u, v in points]


def write_svg(path: Path) -> None:
    s = 1024.0
    inset = s * PAD_RATIO
    rx = ry = (s / 2) - inset
    cx = cy = s / 2
    shape = superellipse(cx, cy, rx, ry, N, 256)

    traces_d = []
    for t in TRACES:
        segs = [f"M {t[0][0]} {t[0][1]}"] + [f"L {x} {y}" for x, y in t[1:]]
        traces_d.append(" ".join(segs))

    svg = f'''<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <defs>
    <linearGradient id="copper" x1="18%" y1="8%" x2="86%" y2="94%">
      <stop offset="0%" stop-color="#E8B57A"/>
      <stop offset="42%" stop-color="#C47A3A"/>
      <stop offset="100%" stop-color="#8A4A22"/>
    </linearGradient>
    <clipPath id="squircle">
      <path d="{svg_path(shape)}"/>
    </clipPath>
  </defs>
  <path d="{svg_path(shape)}" fill="url(#copper)"/>
  <g clip-path="url(#squircle)" fill="none" stroke="#2C160C" stroke-width="{STROKE}" stroke-linecap="round" stroke-linejoin="round">
    {"".join(f'<path d="{d}"/>' for d in traces_d)}
  </g>
  <g clip-path="url(#squircle)">
    {"".join(f'<circle cx="{x}" cy="{y}" r="{VIA_R}" fill="#2C160C"/>' for x, y in PADS)}
    {"".join(f'<circle cx="{x}" cy="{y}" r="{VIA_HOLE}" fill="#A05A2A"/>' for x, y in PADS)}
  </g>
</svg>
'''
    path.write_text(svg)


def render_square_artwork(out_size: int) -> Image.Image:
    """Opaque copper square + circuit, in 1024 design space scaled to out_size."""
    hi = out_size
    scale = hi / 1024.0
    yy, xx = np.mgrid[0:hi, 0:hi]
    t = np.clip((xx * 0.42 + yy * 0.58) / hi, 0, 1)
    c0 = np.array([232, 181, 122], dtype=np.float32)  # #E8B57A
    c1 = np.array([196, 122, 58], dtype=np.float32)  # #C47A3A
    c2 = np.array([138, 74, 34], dtype=np.float32)  # #8A4A22
    left = np.where(t[..., None] < 0.42, c0, c1)
    right = np.where(t[..., None] < 0.42, c1, c2)
    mid = np.where(t[..., None] < 0.42, t[..., None] / 0.42, (t[..., None] - 0.42) / 0.58)
    rgb = left + (right - left) * mid
    sheen = np.clip(1.0 - np.sqrt(((xx / hi - 0.28) ** 2) + ((yy / hi - 0.22) ** 2)) * 1.35, 0, 1)
    rgb = rgb + sheen[..., None] * np.array([28, 16, 8])
    rgb = np.clip(rgb, 0, 255).astype(np.uint8)
    copper = Image.fromarray(rgb, "RGB").convert("RGBA")

    circuit = Image.new("RGBA", (hi, hi), (0, 0, 0, 0))
    draw = ImageDraw.Draw(circuit)
    sw = int(STROKE * scale)
    dark = (44, 22, 12, 255)
    hole = (160, 90, 42, 255)

    def P(x: float, y: float) -> tuple[int, int]:
        return (int(x * scale), int(y * scale))

    for tline in TRACES:
        draw.line([P(*p) for p in tline], fill=dark, width=sw, joint="curve")
    r = int(VIA_R * scale)
    rh = int(VIA_HOLE * scale)
    for px, py in (P(*p) for p in PADS):
        draw.ellipse((px - r, py - r, px + r, py + r), fill=dark)
        draw.ellipse((px - rh, py - rh, px + rh, py + rh), fill=hole)

    return Image.alpha_composite(copper, circuit)


def apply_superellipse_mask(square: Image.Image) -> Image.Image:
    hi = square.size[0]
    inset = 1024 * PAD_RATIO * (hi / 1024.0)
    cx = cy = hi / 2
    rx = ry = (hi / 2) - inset
    pts = superellipse(cx, cy, rx, ry, N, 1440)
    mask = Image.new("L", (hi, hi), 0)
    ImageDraw.Draw(mask).polygon(pts, fill=255)
    mask = mask.filter(ImageFilter.GaussianBlur(radius=max(SUPERSAMPLE * 0.35, 0.5)))
    rgba = np.array(square)
    rgba[..., 3] = np.array(mask)
    return Image.fromarray(rgba, "RGBA")


def apply_macos_icon_grid(square: Image.Image) -> Image.Image:
    """Place artwork on Apple's 824/1024 plate with continuous corners and shadow."""
    work = MAC_GRID * SUPERSAMPLE
    art = MAC_ART * SUPERSAMPLE
    inset = (work - art) // 2
    k = work / MAC_GRID

    art_img = square.resize((art, art), Image.Resampling.LANCZOS)
    radius = art * MAC_RADIUS_RATIO
    pts = continuous_rounded_square(inset, inset, art, radius, MAC_SMOOTHING, steps=32)

    mask = Image.new("L", (work, work), 0)
    ImageDraw.Draw(mask).polygon(pts, fill=255)
    mask = mask.filter(ImageFilter.GaussianBlur(radius=SUPERSAMPLE * 0.35))

    plate = Image.new("RGBA", (work, work), (0, 0, 0, 0))
    plate.paste(art_img, (inset, inset))
    pa = np.array(plate)
    pa[..., 3] = (pa[..., 3].astype(np.float32) * np.array(mask, dtype=np.float32) / 255.0).astype(
        np.uint8
    )
    plate = Image.fromarray(pa, "RGBA")

    blurred = mask.filter(ImageFilter.GaussianBlur(MAC_SHADOW_BLUR * k))
    shadow_a = (np.array(blurred, dtype=np.float32) * MAC_SHADOW_ALPHA).clip(0, 255).astype(np.uint8)
    shifted = Image.new("L", (work, work), 0)
    shifted.paste(Image.fromarray(shadow_a), (0, round(MAC_SHADOW_DY * k)))
    shadow = Image.new("RGBA", (work, work), (0, 0, 0, 0))
    shadow.putalpha(shifted)

    out = Image.alpha_composite(shadow, plate)
    return out.resize((MAC_GRID, MAC_GRID), Image.Resampling.LANCZOS)


def write_ico(master: Image.Image, path: Path) -> None:
    sizes = [16, 24, 32, 48, 64, 128, 256]
    master.save(path, format="ICO", sizes=[(s, s) for s in sizes])


def write_icns(master: Image.Image, path: Path) -> None:
    with tempfile.TemporaryDirectory() as folder:
        iconset = Path(folder) / "icon.iconset"
        iconset.mkdir()
        for size in (16, 32, 128, 256, 512):
            for scale, suffix in ((1, ""), (2, "@2x")):
                image = master.resize((size * scale, size * scale), Image.Resampling.LANCZOS)
                image.save(iconset / f"icon_{size}x{size}{suffix}.png", "PNG")
        subprocess.run(["iconutil", "-c", "icns", "-o", str(path), str(iconset)], check=True)


def main() -> None:
    TAURI_ICONS.mkdir(parents=True, exist_ok=True)
    PUBLIC.mkdir(parents=True, exist_ok=True)
    svg_out = TAURI_ICONS / "icon.svg"
    write_svg(svg_out)
    (PUBLIC / "favicon.svg").write_text(svg_out.read_text())

    square = render_square_artwork(SIZE * SUPERSAMPLE)
    windows = apply_superellipse_mask(square).resize((SIZE, SIZE), Image.Resampling.LANCZOS)
    macos = apply_macos_icon_grid(square)

    source = TAURI_ICONS / "icon-source.png"
    windows.save(source, "PNG")
    pngs = {
        TAURI_ICONS / "32x32.png": 32,
        TAURI_ICONS / "128x128.png": 128,
        TAURI_ICONS / "128x128@2x.png": 256,
        TAURI_ICONS / "icon.png": 512,
        PUBLIC / "favicon.png": 32,
        PUBLIC / "apple-touch-icon.png": 180,
    }
    for dest, size in pngs.items():
        windows.resize((size, size), Image.Resampling.LANCZOS).save(dest, "PNG")
    write_ico(windows, TAURI_ICONS / "icon.ico")
    write_icns(macos, TAURI_ICONS / "icon.icns")
    print(f"wrote {svg_out}")
    print(f"wrote {source}")
    print(f"wrote {TAURI_ICONS / 'icon.icns'} (macOS 824/1024 grid)")


if __name__ == "__main__":
    main()
