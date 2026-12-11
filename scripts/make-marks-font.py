#!/usr/bin/env python3
"""snora's own tick, chevron and close mark, and the unavailable slash with its gap (RFC-146), as a TrueType font
(RFC-145). Standard library only.

    make-marks-font.py            writes the font
    make-marks-font.py --check    fails if the committed file differs from what this source makes

The shapes are the polygons below, in a 16 x 16 slot that is one em. Apache-2.0, as snora is.
"""
import struct
import sys
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "crates/snora-interaction/fonts/snora-marks.ttf"
FAMILY = "snora-marks"
# Plane 16 private use: no text, and no icon font we know of, uses it. A load that failed would draw nothing here.
CODES = {"tick": 0x10FD00, "chevron": 0x10FD01, "close": 0x10FD02, "slash": 0x10FD03, "slash_gap": 0x10FD04}

UPEM, ASCENT, DESCENT = 2048, 1638, -410
SLOT = 16.0
# Each mark's width in slot units (16 = one em); its ink is centred in it.
ADVANCE = {"tick": 13.0, "chevron": 11.0, "close": 11.0, "slash": 16.0, "slash_gap": 16.0}
STAMP = 3_850_000_000  # a fixed date (seconds since 1904), so the file is the same every time
CENTRE = (ASCENT + DESCENT) / 2  # the middle of the slot sits in the middle of the line


def norm(a, b):
    dx, dy = b[0] - a[0], b[1] - a[1]
    length = (dx * dx + dy * dy) ** 0.5
    return (-dy / length, dx / length)


def add(p, n, k):
    return (p[0] + n[0] * k, p[1] + n[1] * k)


def tick():
    """A mitred two-segment stroke, one outline."""
    a, b, c, w = (2.6, 8.6), (6.3, 12.2), (13.4, 4.2), 1.9
    n1, n2 = norm(a, b), norm(b, c)
    m = (n1[0] + n2[0], n1[1] + n2[1])
    k = (w / 2) / (1 + n1[0] * n2[0] + n1[1] * n2[1])
    return [add(a, n1, w / 2), add(b, m, k), add(c, n2, w / 2), add(c, n2, -w / 2), add(b, m, -k), add(a, n1, -w / 2)]


def chevron():
    return [(3.0, 4.25), (13.0, 4.25), (8.0, 12.75)]


def close():
    """Lucide's "X" proportions (stroke 2/24, ends at 6 and 18 of 24): a plus turned 45 degrees, one outline."""
    half = SLOT / 24                                  # half the stroke
    arm = (SLOT * 6 / 24) * 2 ** 0.5 + half           # centre to square end
    plus = [(-half, -arm), (half, -arm), (half, -half), (arm, -half), (arm, half), (half, half),
            (half, arm), (-half, arm), (-half, half), (-arm, half), (-arm, -half), (-half, -half)]
    s = 0.5 ** 0.5
    return [(8 + (x - y) * s, 8 + (x + y) * s) for x, y in plus]


def bar45(length, width):
    """A bar from top left to bottom right (as on a "no entry" sign), `length` by `width`, centred in the slot (RFC-146: an option that cannot be
    chosen). **Drawn at 1/1.3 of the square it marks:** a glyph's line is 1.3 times its size, so a glyph the size of the
    square would sit low; the bar is drawn 1.3 times larger here, and the form control sets the glyph's size to 1/1.3 of
    the square (Unit 0)."""
    s = 0.5 ** 0.5
    a, w = 1.3 * length / 2, 1.3 * width / 2
    return [(8 + (x - y) * s, 8 + (x + y) * s) for x, y in [(-a, -w), (a, -w), (a, w), (-a, w)]]


def outline(polygon):
    """Slot coordinates (y down) to font units (y up), clockwise as TrueType wants outer contours."""
    k = UPEM / SLOT
    pts = [(round(x * k), round(CENTRE + (SLOT / 2 - y) * k)) for x, y in polygon]
    area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(pts, pts[1:] + pts[:1]))
    return pts[::-1] if area > 0 else pts


def centred(polygon, advance):
    xs = [x for x, _ in polygon]
    shift = advance / 2 - (min(xs) + max(xs)) / 2
    return [(x + shift, y) for x, y in polygon]


def glyf(pts):
    xs, ys = [p[0] for p in pts], [p[1] for p in pts]
    data = struct.pack(">hhhhh", 1, min(xs), min(ys), max(xs), max(ys))
    data += struct.pack(">HH", len(pts) - 1, 0)
    data += bytes([1]) * len(pts)                      # every point on the curve, 16-bit deltas
    for axis in (xs, ys):
        data += b"".join(struct.pack(">h", v - u) for u, v in zip([0] + axis, axis))
    return data + b"\0" * (-len(data) % 4)


def name_table():
    records = {0: "Copyright snora authors", 1: FAMILY, 2: "Regular", 3: FAMILY + " 1", 4: FAMILY,
               5: "Version 1.000", 6: FAMILY + "-Regular", 13: "Apache License, Version 2.0"}
    strings, entries = b"", b""
    for ident, text in records.items():
        raw = text.encode("utf-16-be")
        entries += struct.pack(">HHHHHH", 3, 1, 0x409, ident, len(raw), len(strings))
        strings += raw
    return struct.pack(">HHH", 0, len(records), 6 + len(entries)) + entries + strings


def cmap_table():
    groups = [(code, code, gid) for gid, code in enumerate(CODES.values(), start=1)]
    sub = struct.pack(">HHIII", 12, 0, 16 + 12 * len(groups), 0, len(groups))
    sub += b"".join(struct.pack(">III", *g) for g in groups)
    return struct.pack(">HH", 0, 1) + struct.pack(">HHI", 3, 10, 12) + sub


def checksum(data):
    data += b"\0" * (-len(data) % 4)
    return sum(struct.unpack(f">{len(data) // 4}I", data)) & 0xFFFFFFFF


def build():
    drawn = {"tick": tick(), "chevron": chevron(), "close": close(),
             # The slash, and the wider gap drawn under it in the page's colour where it crosses a selected dot.
             "slash": bar45(15.2, 2.6), "slash_gap": bar45(12.8, 5.6)}
    shapes = [outline(centred(drawn[name], ADVANCE[name])) for name in CODES]
    widths = [round(ADVANCE[name] * UPEM / SLOT) for name in CODES]
    glyphs = [b""] + [glyf(p) for p in shapes]
    count = len(glyphs)
    every = [p for s in shapes for p in s]
    x0, x1 = min(p[0] for p in every), max(p[0] for p in every)
    y0, y1 = min(p[1] for p in every), max(p[1] for p in every)
    loca, offset = [0], 0
    for g in glyphs:
        offset += len(g)
        loca.append(offset)
    mtx = struct.pack(">Hh", UPEM, 0) + b"".join(
        struct.pack(">Hh", w, min(x for x, _ in s)) for w, s in zip(widths, shapes))
    tables = {
        b"OS/2": struct.pack(">HhHHHhhhhhhhhhhh10sIIII4sHHHhhhHHIIhhHHH",
                             4, UPEM, 400, 5, 0, 1300, 1200, 0, 150, 1300, 1200, 0, 700, 100, 500, 0, bytes(10),
                             0, 0, 0, 0, b"NONE", 0x40, 0xFFFF, 0xFFFF, ASCENT, DESCENT, 0, ASCENT, -DESCENT,
                             0, 0, 1000, 1400, 0, 0, 0),
        b"cmap": cmap_table(),
        b"glyf": b"".join(glyphs),
        b"head": struct.pack(">IIIIHHqqhhhhHHhhh", 0x00010000, 0x00010000, 0, 0x5F0F3CF5, 0x000B, UPEM, STAMP, STAMP,
                             x0, y0, x1, y1, 0, 8, 2, 1, 0),
        b"hhea": struct.pack(">IhhhHhhhhhhhhhhhH", 0x00010000, ASCENT, DESCENT, 0, UPEM, 0, 0, x1, 1, 0, 0,
                             0, 0, 0, 0, 0, count),
        b"hmtx": mtx,
        b"loca": struct.pack(f">{len(loca)}I", *loca),
        b"maxp": struct.pack(">IHHHHHHHHHHHHHH", 0x00010000, count, 12, 1, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0),
        b"name": name_table(),
        b"post": struct.pack(">IIhhIIIII", 0x00030000, 0, -100, 50, 0, 0, 0, 0, 0),
    }
    n = len(tables)
    power = 1 << (n.bit_length() - 1)
    header = struct.pack(">IHHHH", 0x00010000, n, power * 16, power.bit_length() - 1, n * 16 - power * 16)
    offset = len(header) + 16 * n
    directory, body, head_at = b"", b"", 0
    for tag in sorted(tables):
        data = tables[tag]
        if tag == b"head":
            head_at = offset
        directory += struct.pack(">4sIII", tag, checksum(data), offset, len(data))
        padded = data + b"\0" * (-len(data) % 4)
        body += padded
        offset += len(padded)
    font = bytearray(header + directory + body)
    struct.pack_into(">I", font, head_at + 8, (0xB1B0AFBA - checksum(bytes(font))) & 0xFFFFFFFF)
    return bytes(font)


if __name__ == "__main__":
    made = build()
    if sys.argv[1:] == ["--check"]:
        if not OUT.exists() or OUT.read_bytes() != made:
            sys.exit(f"{OUT.name} is not what {Path(__file__).name} makes: run the script")
        print("OK")
    else:
        OUT.write_bytes(made)
        print(f"{OUT} {len(made)} bytes")
