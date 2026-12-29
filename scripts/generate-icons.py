#!/usr/bin/env python3
"""Zero-dependency PNG/ICO/ICNS icon generator for Apex Browser (stdlib only)."""

from __future__ import annotations

import struct
import zlib
from pathlib import Path

OUT_DIR = Path(__file__).resolve().parent.parent / "src-tauri" / "icons"


def _png_chunk(tag: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(tag + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)


def _point_in_poly(x: float, y: float, poly: list[tuple[float, float]]) -> bool:
    inside = False
    n = len(poly)
    j = n - 1
    for i in range(n):
        xi, yi = poly[i]
        xj, yj = poly[j]
        if (yi > y) != (yj > y) and x < (xj - xi) * (y - yi) / (yj - yi + 1e-12) + xi:
            inside = not inside
        j = i
    return inside


def render_icon_png(size: int) -> bytes:
    bg = (13, 13, 20, 255)
    accent = (250, 30, 78, 255)
    outer_a = [
        (0.515, 0.13),
        (0.17, 0.86),
        (0.325, 0.86),
        (0.505, 0.455),
        (0.585, 0.64),
        (0.46, 0.64),
        (0.40, 0.765),
        (0.64, 0.765),
        (0.685, 0.86),
        (0.845, 0.86),
    ]
    border_pad = 0.04
    radius = 0.21

    raw = bytearray()
    for y in range(size):
        raw.append(0)  # filter byte: None
        ny = (y + 0.5) / size
        for x in range(size):
            nx = (x + 0.5) / size
            # Rounded square signed distance approximation
            cx = max(abs(nx - 0.5) - (0.5 - radius), 0.0)
            cy = max(abs(ny - 0.5) - (0.5 - radius), 0.0)
            dist = (cx * cx + cy * cy) ** 0.5
            if dist > radius:
                raw.extend((0, 0, 0, 0))
                continue

            # Subtle border ring
            is_border = (
                abs(nx - 0.5) > 0.5 - border_pad
                or abs(ny - 0.5) > 0.5 - border_pad
                or dist > radius - 0.02
            )
            if _point_in_poly(nx, ny, outer_a):
                raw.extend(accent)
            elif is_border:
                raw.extend((92, 22, 42, 255))
            else:
                raw.extend(bg)

    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw), level=9)
    return b"\x89PNG\r\n\x1a\n" + _png_chunk(b"IHDR", ihdr) + _png_chunk(b"IDAT", idat) + _png_chunk(b"IEND", b"")


def build_ico(png_bytes: bytes, size: int) -> bytes:
    header = struct.pack("<HHH", 0, 1, 1)
    dim = 0 if size >= 256 else size
    entry = struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(png_bytes), 22)
    return header + entry + png_bytes


def build_icns(png_256: bytes) -> bytes:
    # Minimal valid macOS ICNS wrapping a 256x256 PNG ('ic08').
    chunk = b"ic08" + struct.pack(">I", 8 + len(png_256)) + png_256
    return b"icns" + struct.pack(">I", 8 + len(chunk)) + chunk


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    p32 = render_icon_png(32)
    p128 = render_icon_png(128)
    p256 = render_icon_png(256)
    p512 = render_icon_png(512)

    (OUT_DIR / "32x32.png").write_bytes(p32)
    (OUT_DIR / "128x128.png").write_bytes(p128)
    (OUT_DIR / "128x128@2x.png").write_bytes(p256)
    (OUT_DIR / "icon.png").write_bytes(p512)
    (OUT_DIR / "icon.ico").write_bytes(build_ico(p256, 256))
    (OUT_DIR / "icon.icns").write_bytes(build_icns(p256))
    print(f"Generated Apex icons in {OUT_DIR}")


if __name__ == "__main__":
    main()
