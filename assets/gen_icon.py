import struct
import sys
from pathlib import Path

VIOLET = (123, 108, 246)
CORAL = (255, 122, 122)
TODAY = "T"
GRID = [
    [1, 0, 2, 1],
    [0, 2, 3, 2],
    [2, 1, 3, 4],
    [1, 3, 4, TODAY],
]
ALPHA = {0: 0.28, 1: 0.48, 2: 0.68, 3: 0.86, 4: 1.0}
CELL, GAP, START = 6.5, 1.5, 0.75


def coverage(px, py, x0, y0, x1, y1, r):
    cx = min(max(px, x0 + r), x1 - r)
    cy = min(max(py, y0 + r), y1 - r)
    d = ((px - cx) ** 2 + (py - cy) ** 2) ** 0.5
    return max(0.0, min(1.0, r - d + 0.5))


def render(size):
    s = size / 32.0
    pixels = []
    for y in range(size):
        row = []
        for x in range(size):
            px, py = x + 0.5, y + 0.5
            color, alpha = (0, 0, 0), 0.0
            for gy, line in enumerate(GRID):
                for gx, level in enumerate(line):
                    x0 = (START + gx * (CELL + GAP)) * s
                    y0 = (START + gy * (CELL + GAP)) * s
                    c = coverage(px, py, x0, y0, x0 + CELL * s, y0 + CELL * s, 1.6 * s)
                    if c > 0:
                        color = CORAL if level == TODAY else VIOLET
                        alpha = c * (1.0 if level == TODAY else ALPHA[level])
            r, g, b = color
            row.append((b, g, r, round(alpha * 255)))
        pixels.append(row)
    return pixels


def bmp_entry(size):
    pixels = render(size)
    header = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    xor = b"".join(bytes(p) for row in reversed(pixels) for p in row)
    mask_row = ((size + 31) // 32) * 4
    return header + xor + bytes(mask_row * size)


def main(out):
    sizes = [16, 24, 32, 48, 64, 256]
    images = [bmp_entry(s) for s in sizes]
    data = struct.pack("<HHH", 0, 1, len(sizes))
    offset = 6 + 16 * len(sizes)
    for s, img in zip(sizes, images):
        dim = 0 if s == 256 else s
        data += struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(img), offset)
        offset += len(img)
    data += b"".join(images)
    Path(out).write_bytes(data)


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "icon.ico")
