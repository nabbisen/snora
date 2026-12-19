#!/usr/bin/env python3
"""What the probe's first presented frame showed, read from the window's own pixels (RFC-156 Unit 0, step A).

Four subcommands, one file, standard library only (the runners have Python; nothing is installed):

  first_frame.py sample   --platform linux|macos|windows --out FILE --stop-file FILE [--region WxH]
  first_frame.py analyze  --platform P --case C --program first|later --rep N --probe-log FILE --samples FILE --out ROW.json
  first_frame.py table    DIR...                       (every ROW.json found under the directories)
  first_frame.py selftest                              (the parsers and the analysis, on files this program makes itself)

**What it measures.** The probe (`src/main.rs`) draws two flat bands whose colors say which state the window was drawn from (the
`palette` line it prints is the table; the same table is `PALETTE` below, and `analyze` refuses a probe whose line differs).
`sample` takes screen captures in a loop, before the probe starts, with the platform's own tool, and for each capture counts the
palette's colors in a grid of its pixels: counts, not positions, so nothing depends on where the window is or on the display's
scale. `analyze` puts the samples on the probe's own clock (`unix_ms` on its `start` line) and answers: **what did the first
sample that showed the window show, between which two moments did the window appear, and was a default frame ever on screen.**

**The method, per platform, and what each cannot see** (the time resolution of a run is printed in its row, from its own sample
times, not assumed):
  linux    `xwd -root` of the virtual display (Xvfb, no window manager), read from its standard output.
  macos    `screencapture -x -R0,0,W,H`, a PNG, decoded here. Needs the runner's screen-recording permission (INFERRED to be granted;
           the first sample says so if it is not).
  windows  GDI `BitBlt` of the screen into a bitmap, read with `GetDIBits` (ctypes).
A frame on screen for less than the gap between two samples cannot be excluded: `analyze` prints that gap as the run's resolution.
The positive control (`--hold-first-item-ms` in the probe) is how a platform shows that its method sees a default first frame at all.
"""

import argparse
import json
import os
import struct
import subprocess
import sys
import time
import zlib

# The probe's palette (src/main.rs `PALETTE`). The top band is the scheme, the bottom band the contrast: disjoint color sets, so that
# a count of colors says which band showed what.
PALETTE = {
    "default_scheme": (0xFF, 0x80, 0x00),
    "none": (0x80, 0x80, 0x00),
    "light": (0x00, 0xC0, 0xFF),
    "dark": (0x80, 0x00, 0xFF),
    "default_contrast": (0xFF, 0xC0, 0x00),
    "nopref": (0x00, 0xC0, 0x00),
    "more": (0xFF, 0x00, 0x00),
    "unknown": (0xFF, 0x00, 0xFF),
}
TOP = ["default_scheme", "none", "light", "dark"]
BOTTOM = ["default_contrast", "nopref", "more", "unknown"]
TOLERANCE = 24  # per channel
STRIDE = 4  # pixels skipped between counted ones, both ways
MIN_COUNT = 150  # counted pixels for a color to be "on screen": a band is 300 x 100 logical px = 1875 counted pixels at stride 4
REGION = (640, 480)


def now_ms():
    return time.time_ns() // 1_000_000


# --------------------------------------------------------------------------------------------------------------------------------
# Images: only what is needed to count colors on a grid.
# --------------------------------------------------------------------------------------------------------------------------------


class Grid:
    """A strided read of an image: `pixels()` yields (r, g, b)."""

    def __init__(self, width, height, getter):
        self.width, self.height, self.getter = width, height, getter

    def pixels(self):
        for y in range(0, self.height, STRIDE):
            for x in range(0, self.width, STRIDE):
                yield self.getter(x, y)


def parse_xwd(data):
    """An `xwd` file (X11's XWDFile.h): 25 big-endian words, the window name, the color map, then the pixels."""
    words = struct.unpack(">25I", data[:100])
    (header_size, version, fmt, depth, width, height, _xoff, byte_order, _unit, _bit_order, _pad, bpp, bpl, vclass,
     rmask, gmask, bmask, _bits_rgb, _cmap_entries, ncolors) = words[:20]
    if version != 7:
        raise ValueError(f"xwd file version {version}, expected 7")
    if bpp not in (24, 32) or fmt != 2:
        raise ValueError(f"xwd: {bpp} bits per pixel, format {fmt}: only 24- and 32-bit ZPixmap is read")
    if not (rmask and gmask and bmask):
        raise ValueError(f"xwd: visual class {vclass} has no channel masks")
    start = header_size + ncolors * 12
    order = "little" if byte_order == 0 else "big"
    step = bpp // 8

    def shift(mask):
        return (mask & -mask).bit_length() - 1

    rs, gs, bs = shift(rmask), shift(gmask), shift(bmask)

    def getter(x, y):
        o = start + y * bpl + x * step
        v = int.from_bytes(data[o : o + step], order)
        return ((v & rmask) >> rs, (v & gmask) >> gs, (v & bmask) >> bs)

    return Grid(width, height, getter)


def parse_png(data):
    """A non-interlaced 8-bit RGB or RGBA PNG: the filters 0 to 4 are decoded. Anything else is refused, loudly."""
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("not a PNG")
    pos, idat, header = 8, [], None
    while pos < len(data):
        (length,) = struct.unpack(">I", data[pos : pos + 4])
        kind = data[pos + 4 : pos + 8]
        body = data[pos + 8 : pos + 8 + length]
        pos += 12 + length
        if kind == b"IHDR":
            header = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            idat.append(body)
        elif kind == b"IEND":
            break
    if header is None:
        raise ValueError("PNG without IHDR")
    width, height, depth, ctype, _comp, _filt, interlace = header
    if depth != 8 or ctype not in (2, 6) or interlace != 0:
        raise ValueError(f"PNG depth {depth} color type {ctype} interlace {interlace}: only 8-bit RGB/RGBA, not interlaced")
    bpp = 3 if ctype == 2 else 4
    raw = zlib.decompress(b"".join(idat))
    stride = width * bpp
    rows, prev = [], bytearray(stride)
    for y in range(height):
        base = y * (stride + 1)
        ftype = raw[base]
        line = bytearray(raw[base + 1 : base + 1 + stride])
        if ftype == 1:  # Sub
            for i in range(bpp, stride):
                line[i] = (line[i] + line[i - bpp]) & 255
        elif ftype == 2:  # Up
            for i in range(stride):
                line[i] = (line[i] + prev[i]) & 255
        elif ftype == 3:  # Average
            for i in range(stride):
                left = line[i - bpp] if i >= bpp else 0
                line[i] = (line[i] + ((left + prev[i]) >> 1)) & 255
        elif ftype == 4:  # Paeth
            for i in range(stride):
                a = line[i - bpp] if i >= bpp else 0
                b = prev[i]
                c = prev[i - bpp] if i >= bpp else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pred = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                line[i] = (line[i] + pred) & 255
        elif ftype != 0:
            raise ValueError(f"PNG filter {ftype}")
        rows.append(line)
        prev = line

    def getter(x, y):
        o = x * bpp
        row = rows[y]
        return (row[o], row[o + 1], row[o + 2])

    return Grid(width, height, getter)


def grid_from_bgra(width, height, data):
    def getter(x, y):
        o = (y * width + x) * 4
        return (data[o + 2], data[o + 1], data[o])

    return Grid(width, height, getter)


# --------------------------------------------------------------------------------------------------------------------------------
# Capture, per platform.
# --------------------------------------------------------------------------------------------------------------------------------


def capture(platform, region, scratch):
    w, h = region
    if platform == "linux":
        out = subprocess.run(["xwd", "-root", "-silent"], check=True, capture_output=True).stdout
        return parse_xwd(out)
    if platform == "macos":
        subprocess.run(["screencapture", "-x", "-t", "png", f"-R0,0,{w},{h}", scratch], check=True, capture_output=True)
        with open(scratch, "rb") as f:
            return parse_png(f.read())
    if platform == "windows":
        return capture_windows(w, h)
    raise ValueError(f"unknown platform {platform}")


_win = {}


def capture_windows(w, h):
    import ctypes
    from ctypes import wintypes

    if not _win:
        ctypes.windll.user32.SetProcessDPIAware()  # physical pixels, whatever the display's scale
        _win["ready"] = True
    user32, gdi32 = ctypes.windll.user32, ctypes.windll.gdi32

    class BITMAPINFOHEADER(ctypes.Structure):
        _fields_ = [
            ("biSize", wintypes.DWORD), ("biWidth", wintypes.LONG), ("biHeight", wintypes.LONG), ("biPlanes", wintypes.WORD),
            ("biBitCount", wintypes.WORD), ("biCompression", wintypes.DWORD), ("biSizeImage", wintypes.DWORD),
            ("biXPelsPerMeter", wintypes.LONG), ("biYPelsPerMeter", wintypes.LONG), ("biClrUsed", wintypes.DWORD),
            ("biClrImportant", wintypes.DWORD),
        ]

    hdc = user32.GetDC(0)
    mem = gdi32.CreateCompatibleDC(hdc)
    bmp = gdi32.CreateCompatibleBitmap(hdc, w, h)
    old = gdi32.SelectObject(mem, bmp)
    try:
        if not gdi32.BitBlt(mem, 0, 0, w, h, hdc, 0, 0, 0x00CC0020):  # SRCCOPY
            raise OSError("BitBlt failed")
        bi = BITMAPINFOHEADER()
        bi.biSize = ctypes.sizeof(BITMAPINFOHEADER)
        bi.biWidth, bi.biHeight, bi.biPlanes, bi.biBitCount, bi.biCompression = w, -h, 1, 32, 0
        buf = ctypes.create_string_buffer(w * h * 4)
        if not gdi32.GetDIBits(mem, bmp, 0, h, buf, ctypes.byref(bi), 0):
            raise OSError("GetDIBits failed")
        return grid_from_bgra(w, h, bytes(buf))
    finally:
        gdi32.SelectObject(mem, old)
        gdi32.DeleteObject(bmp)
        gdi32.DeleteDC(mem)
        user32.ReleaseDC(0, hdc)


def count_colors(grid):
    counts = {name: 0 for name in PALETTE}
    items = list(PALETTE.items())
    for r, g, b in grid.pixels():
        for name, (pr, pg, pb) in items:
            if abs(r - pr) <= TOLERANCE and abs(g - pg) <= TOLERANCE and abs(b - pb) <= TOLERANCE:
                counts[name] += 1
                break
    return counts


def band_class(counts, names):
    """The one color of a band that is on screen, `None` if none is, `"mixed"` if two are (a frame being replaced)."""
    on = [n for n in names if counts.get(n, 0) >= MIN_COUNT]
    if not on:
        return None
    if len(on) > 1:
        return "mixed"
    return on[0]


def sample(args):
    region = tuple(int(n) for n in args.region.split("x")) if args.region else REGION
    scratch = args.out + ".capture.png"
    errors = 0
    with open(args.out, "w", buffering=1) as out:
        out.write(f"# first_frame.py sample platform={args.platform} region={region[0]}x{region[1]} stride={STRIDE} tolerance={TOLERANCE}\n")
        while not os.path.exists(args.stop_file):
            t0 = now_ms()
            try:
                grid = capture(args.platform, region, scratch)
                counts = count_colors(grid)
            except Exception as e:  # a capture that fails is a row, not a silent gap
                errors += 1
                out.write(f"E {t0} {now_ms()} {type(e).__name__}: {e}\n")
                if errors > 20:
                    out.write("E giving up after 20 failed captures\n")
                    break
                time.sleep(0.2)
                continue
            t1 = now_ms()
            cells = " ".join(f"{n}={counts[n]}" for n in PALETTE)
            out.write(f"S {t0} {t1} {cells}\n")
    return 0


# --------------------------------------------------------------------------------------------------------------------------------
# The analysis.
# --------------------------------------------------------------------------------------------------------------------------------


def hex_class(hexcolor):
    """The palette name of a `#RRGGBB` the probe printed from its own screenshot, or `other`."""
    if not hexcolor or not hexcolor.startswith("#") or len(hexcolor) != 7:
        return "none"
    r, g, b = (int(hexcolor[i : i + 2], 16) for i in (1, 3, 5))
    for name, (pr, pg, pb) in PALETTE.items():
        if abs(r - pr) <= TOLERANCE and abs(g - pg) <= TOLERANCE and abs(b - pb) <= TOLERANCE:
            return name
    return "other"


def pair_name(top, bottom):
    def short(n, default):
        return "default" if n == default else (n if n else "-")

    return f"{short(top, 'default_scheme')}/{short(bottom, 'default_contrast')}"


def parse_probe(path):
    p = {"items": {}, "applied": {}}
    with open(path, errors="replace") as f:
        for line in f:
            if not line.startswith("PROBE "):
                continue
            words = line.split()[1:]
            kind = words[0]
            kv = dict(w.split("=", 1) for w in words[1:] if "=" in w)
            if kind == "start":
                p["start_unix_ms"] = int(kv["unix_ms"])
                p["os"] = kv["os"]
            elif kind == "palette":
                p["palette"] = {k: v.upper() for k, v in kv.items()}
            elif kind in ("view", "frame") and kind not in p:
                p[kind] = {"ms": int(kv["ms"]), "shows": kv.get("shows")}
            elif kind == "opened" and "opened" not in p:
                p["opened"] = {"ms": int(kv["ms"])}
            elif kind == "shot" and "shot" not in p:
                p["shot"] = {"ms": int(kv["ms"]), "top": kv.get("top"), "bottom": kv.get("bottom"), "size": kv.get("size")}
            elif kind in ("item", "applied"):
                p["items" if kind == "item" else "applied"][int(kv["n"])] = {
                    "ms": int(kv["ms"]), "scheme": kv.get("scheme"), "contrast": kv.get("contrast")}
    return p


def parse_samples(path):
    samples, errors, header = [], [], ""
    with open(path, errors="replace") as f:
        for line in f:
            if line.startswith("#"):
                header = line.strip()
            elif line.startswith("S "):
                words = line.split()
                counts = {w.split("=")[0]: int(w.split("=")[1]) for w in words[3:]}
                samples.append({"t0": int(words[1]), "t1": int(words[2]), "counts": counts})
            elif line.startswith("E "):
                errors.append(line.strip())
    return header, samples, errors


def analyze(args):
    probe = parse_probe(args.probe_log)
    header, samples, errors = parse_samples(args.samples)
    notes = []
    row = {
        "platform": args.platform, "case": args.case, "program": args.program, "rep": args.rep,
        "image": os.environ.get("ImageOS", "") + " " + os.environ.get("ImageVersion", ""),
        "method": {"linux": "xwd -root (Xvfb)", "macos": "screencapture -R (PNG)", "windows": "GDI BitBlt"}[args.platform],
        "samples": len(samples), "capture_errors": len(errors), "notes": notes,
    }
    if "start_unix_ms" not in probe:
        notes.append("the probe printed no start line: it did not run")
        row["verdict"] = "NO-PROBE"
        return finish(args, row)
    expected = {k: "#%02X%02X%02X" % v for k, v in PALETTE.items()}
    if probe.get("palette") != expected:
        notes.append(f"the probe's palette differs from first_frame.py's: probe {probe.get('palette')} vs {expected}")
        row["verdict"] = "PALETTE-MISMATCH"
        return finish(args, row)
    base = probe["start_unix_ms"]
    for key in ("view", "opened", "frame", "shot"):
        if key in probe:
            row[f"{key}_ms"] = probe[key]["ms"]
    row["view_shows"] = probe.get("view", {}).get("shows")
    row["frame_shows"] = probe.get("frame", {}).get("shows")
    if "shot" in probe:
        row["shot_shows"] = pair_name(hex_class(probe["shot"]["top"]), hex_class(probe["shot"]["bottom"]))
    for n in (1,):
        if n in probe["items"]:
            row["item1_ms"] = probe["items"][n]["ms"]
            row["item1"] = f"{probe['items'][n]['scheme']}/{probe['items'][n]['contrast']}"
        if n in probe["applied"]:
            row["applied1_ms"] = probe["applied"][n]["ms"]

    seq = []
    for s in samples:
        top = band_class(s["counts"], TOP)
        bottom = band_class(s["counts"], BOTTOM)
        seq.append({"t0": s["t0"] - base, "t1": s["t1"] - base, "top": top, "bottom": bottom})
    gaps = [b["t0"] - a["t0"] for a, b in zip(seq, seq[1:])]
    if gaps:
        gs = sorted(gaps)
        row["interval_ms"] = {"median": gs[len(gs) // 2], "max": gs[-1]}
    first = next((i for i, s in enumerate(seq) if s["top"] or s["bottom"]), None)
    if first is None:
        notes.append("no sample showed the window")
        row["verdict"] = "WINDOW-NEVER-SEEN"
        return finish(args, row)
    s = seq[first]
    prev_t0 = seq[first - 1]["t0"] if first > 0 else None
    row["first_seen_class"] = pair_name(s["top"], s["bottom"])
    row["first_seen_between_ms"] = [prev_t0, s["t1"]]
    row["first_seen_resolution_ms"] = None if prev_t0 is None else s["t1"] - prev_t0
    if prev_t0 is None:
        notes.append("the first sample already showed the window: the sampler started too late to bracket its appearance")
    # The default frame, if any was seen.
    is_default = lambda x: x["top"] == "default_scheme" or x["bottom"] == "default_contrast"
    is_heard = lambda x: (x["top"] and x["top"] != "default_scheme") or (x["bottom"] and x["bottom"] != "default_contrast")
    d = [i for i, x in enumerate(seq) if is_default(x)]
    row["default_frame_seen"] = bool(d)
    if d:
        last_default = seq[d[-1]]
        after = next((x for x in seq[d[-1] + 1 :] if is_heard(x)), None)
        row["default_visible_ms"] = [seq[d[0]]["t0"], last_default["t1"]]
        if after:
            row["default_replaced_between_ms"] = [last_default["t0"], after["t1"]]
    # The application's own account against the pixels.
    mine = row["first_seen_class"]
    for key in ("frame_shows", "shot_shows"):
        if row.get(key):
            row[f"{key}_agrees_with_pixels"] = row[key] == mine
    if args.program and "shot_shows" in row and row["shot_shows"] != mine:
        notes.append(f"the application's own screenshot of its first frame says {row['shot_shows']}, the window's pixels say {mine}")
    # The positive control: the method must see the default first.
    if args.case.startswith("control"):
        ok = mine == "default/default"
        row["control"] = "PASS" if ok else "FAIL"
        if not ok:
            notes.append(f"the positive control: the first frame on screen showed {mine}, a default first frame was expected")
    # Which appearance did the first frame show against what the system was set to: stated, not decided here.
    row["verdict"] = "OK"
    return finish(args, row)


def finish(args, row):
    with open(args.out, "w") as f:
        json.dump(row, f, indent=1, sort_keys=True)
        f.write("\n")
    print("FIRSTFRAME-ROW " + json.dumps(row, sort_keys=True))
    return 0 if row.get("verdict") == "OK" else 1


def table(args):
    rows = []
    for d in args.dirs:
        for root, _dirs, files in os.walk(d):
            for name in files:
                if name.endswith("first-frame-row.json"):
                    with open(os.path.join(root, name)) as f:
                        rows.append(json.load(f))
    rows.sort(key=lambda r: (r["platform"], r["case"], r["program"], r["rep"]))
    controls = {}
    for r in rows:
        if r["case"].startswith("control"):
            controls.setdefault(r["platform"], []).append(r.get("control"))
    for platform in sorted({r["platform"] for r in rows}):
        c = controls.get(platform, [])
        ok = bool(c) and all(x == "PASS" for x in c)
        print(f"### {platform}: positive control {'PASS in ' + str(len(c)) + ' of ' + str(len(c)) + ' runs' if ok else 'NOT PASSED (' + str(c) + ')'}")
        print()
        print("| case | program | rep | first frame on screen | window first seen between (ms) | resolution (ms) | default frame seen | "
              "frame event says | own screenshot says | view / opened / frame / item1 (ms) | method |")
        print("|---|---|---|---|---|---|---|---|---|---|---|")
        for r in (x for x in rows if x["platform"] == platform):
            seen = r.get("first_seen_class", "-")
            if seen != "-" and not r["case"].startswith("control") and "default" not in seen and not ok:
                seen += " (NOT REPORTED AS 'no default frame': the control has not passed on this platform)"
            print("| {case} | {program} | {rep} | {seen} | {between} | {res} | {dflt} | {fr} | {sh} | {t} | {m} |".format(
                case=r["case"], program=r["program"], rep=r["rep"], seen=seen,
                between=r.get("first_seen_between_ms", "-"), res=r.get("first_seen_resolution_ms", "-"),
                dflt=r.get("default_frame_seen", "-"), fr=r.get("frame_shows", "-"), sh=r.get("shot_shows", "-"),
                t=f"{r.get('view_ms','-')} / {r.get('opened_ms','-')} / {r.get('frame_ms','-')} / {r.get('item1_ms','-')}",
                m=r["method"]))
        print()
    return 0


# --------------------------------------------------------------------------------------------------------------------------------
# The self-test: the parsers and the analysis, on inputs made here. Run by the workflow before it measures anything.
# --------------------------------------------------------------------------------------------------------------------------------


def _png(width, height, rows_rgb, filter_type, alpha):
    bpp = 4 if alpha else 3
    out, prev = bytearray(), bytearray(width * bpp)
    for y in range(height):
        line = bytearray()
        for x in range(width):
            line += bytes(rows_rgb(x, y)) + (b"\xff" if alpha else b"")
        enc = bytearray(len(line))
        for i in range(len(line)):
            a = line[i - bpp] if i >= bpp else 0
            b = prev[i]
            c = prev[i - bpp] if i >= bpp else 0
            if filter_type == 0:
                pred = 0
            elif filter_type == 1:
                pred = a
            elif filter_type == 2:
                pred = b
            elif filter_type == 3:
                pred = (a + b) >> 1
            else:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pred = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
            enc[i] = (line[i] - pred) & 255
        out += bytes([filter_type]) + enc
        prev = line

    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6 if alpha else 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(bytes(out))) + chunk(b"IEND", b""))


def _xwd(width, height, pixel, byte_order):
    name = b"selftest\0"
    header_size = 100 + len(name)
    bpl = width * 4
    head = struct.pack(">25I", header_size, 7, 2, 24, width, height, 0, byte_order, 32, byte_order, 32, 32, bpl, 4,
                       0xFF0000, 0x00FF00, 0x0000FF, 8, 256, 0, width, height, 0, 0, 0)
    body = bytearray()
    order = "little" if byte_order == 0 else "big"
    for y in range(height):
        for x in range(width):
            r, g, b = pixel(x, y)
            body += ((r << 16) | (g << 8) | b).to_bytes(4, order)
    return head + name + bytes(body)


def selftest(_args):
    failures = []

    def check(name, cond):
        print(("ok   " if cond else "FAIL ") + name)
        if not cond:
            failures.append(name)

    w, h = 128, 96
    def picture(x, y):
        return PALETTE["dark"] if y < h // 2 else PALETTE["more"]
    for ft in range(5):
        for alpha in (False, True):
            g = parse_png(_png(w, h, picture, ft, alpha))
            c = count_colors(g)
            check(f"png filter {ft} alpha={alpha}: the two bands are counted", c["dark"] > 100 and c["more"] > 100 and sum(c.values()) == c["dark"] + c["more"])
    for bo in (0, 1):
        g = parse_xwd(_xwd(w, h, picture, bo))
        c = count_colors(g)
        check(f"xwd byte order {bo}: the two bands are counted", c["dark"] > 100 and c["more"] > 100)
        check(f"xwd byte order {bo}: a pixel is its exact color", g.getter(3, 3) == PALETTE["dark"] and g.getter(3, h - 2) == PALETTE["more"])
    bg = grid_from_bgra(4, 1, bytes([0x00, 0x80, 0xFF, 255] * 4))
    check("bgra: a pixel is read as red, green, blue", bg.getter(0, 0) == (0xFF, 0x80, 0x00))
    check("the desktop colors are not in the palette", all(sum(count_colors(Grid(8, 8, lambda x, y, c=c: c)).values()) == 0 for c in [(0, 0, 0), (255, 255, 255), (0x30, 0x30, 0x30), (0x20, 0x4A, 0x87)]))
    for a in PALETTE:
        for b in PALETTE:
            if a < b:
                far = max(abs(PALETTE[a][i] - PALETTE[b][i]) for i in range(3))
                check(f"palette: {a} and {b} differ by more than twice the tolerance", far > 2 * TOLERANCE)

    # The probe's own copy of the palette (src/main.rs) against this one: two tables kept in step by a check, not by care.
    src = os.path.join(os.path.dirname(os.path.abspath(__file__)), "src", "main.rs")
    if os.path.exists(src):
        import re
        text = open(src).read()
        block = text[text.index("const PALETTE"):]
        block = block[: block.index("];")]
        rust = {n: tuple(int(x, 16) for x in rgb) for n, *rgb in re.findall(r'\("(\w+)", \(0x([0-9A-Fa-f]{2}), 0x([0-9A-Fa-f]{2}), 0x([0-9A-Fa-f]{2})\)\)', block)}
        check("the palette in src/main.rs is the palette here", rust == PALETTE)
    else:
        print("note: src/main.rs not next to this file: the palette comparison was not made")

    # The probe's log format: the fixture the probe's own test builds its lines against, read by the parser a real run is read by.
    fx = os.path.join(os.path.dirname(os.path.abspath(__file__)), "log-example.txt")
    if os.path.exists(fx):
        try:
            pr = parse_probe(fx)
        except (KeyError, ValueError) as e:
            pr = {}
            print(f"     the parser could not read the example: {type(e).__name__} {e}")
        check("the probe's log example: every line the analysis reads is read",
              pr.get("start_unix_ms") == 1766000000000 and pr.get("view", {}).get("ms") == 9 and pr.get("opened", {}).get("ms") == 31
              and pr.get("frame") == {"ms": 44, "shows": "default/default"} and pr["items"][1]["ms"] == 52
              and pr["applied"][1]["scheme"] == "Dark" and pr.get("shot", {}).get("top") == "#FF8000" and pr.get("shot", {}).get("size") == "300x200"
              and pr.get("palette", {}).get("dark") == "#8000FF" and pr.get("os") == "linux")
        check("the probe's log example: its palette is this palette", pr.get("palette") == {k: "#%02X%02X%02X" % v for k, v in PALETTE.items()})
    else:
        print("note: log-example.txt not next to this file: the log format comparison was not made")

    # the analysis, on made-up logs
    import tempfile
    d = tempfile.mkdtemp(prefix="ff-selftest-")
    def write(name, text):
        p = os.path.join(d, name)
        with open(p, "w") as f:
            f.write(text)
        return p
    pal = "palette " + " ".join("%s=#%02X%02X%02X" % (n, *c) for n, c in PALETTE.items())
    def probe_log(frame_shows, shot_top, shot_bottom):
        return (f"PROBE start os=linux unix_ms=100000\nPROBE {pal}\nPROBE view n=1 ms=9 shows=default/default\nPROBE opened ms=31\n"
                f"PROBE frame n=1 ms=44 shows={frame_shows}\nPROBE item n=1 ms=50 scheme=Dark contrast=NoPreference\n"
                f"PROBE applied n=1 ms=50 scheme=Dark contrast=NoPreference\nPROBE shot ms=61 size=300x200 top={shot_top} bottom={shot_bottom}\n")
    def samples(first_class, replaced_at=None):
        lines = ["# selftest\n"]
        t = 100000
        for i in range(40):
            t += 25
            if t - 100000 < 40:
                cells = {n: 0 for n in PALETTE}
            elif replaced_at is not None and t - 100000 >= replaced_at:
                cells = {n: 0 for n in PALETTE}; cells["dark"] = 1800; cells["nopref"] = 1800
            else:
                cells = {n: 0 for n in PALETTE}; cells[first_class[0]] = 1800; cells[first_class[1]] = 1800
            lines.append(f"S {t} {t + 12} " + " ".join(f"{n}={cells[n]}" for n in PALETTE) + "\n")
        return "".join(lines)
    ns = argparse.Namespace
    def run(case, probe_text, sample_text):
        out = os.path.join(d, f"{case}-row.json")
        a = ns(platform="linux", case=case, program="first", rep=1, probe_log=write(f"{case}.probe", probe_text), samples=write(f"{case}.samples", sample_text), out=out)
        import io, contextlib
        with contextlib.redirect_stdout(io.StringIO()):
            code = analyze(a)
        with open(out) as f:
            return code, json.load(f)
    code, r = run("heard-first", probe_log("dark/nopref", "#8000FF", "#00C000"), samples(("dark", "nopref")))
    check("analysis: a window already drawn from the system is read as dark/nopref", r["first_seen_class"] == "dark/nopref" and not r["default_frame_seen"])
    check("analysis: the window is bracketed between two samples 25 ms apart", r["first_seen_resolution_ms"] is not None and r["first_seen_resolution_ms"] <= 40 and r["first_seen_between_ms"][0] < r["first_seen_between_ms"][1])
    check("analysis: the application's screenshot and the pixels agree", r.get("shot_shows_agrees_with_pixels") is True and r.get("frame_shows_agrees_with_pixels") is True)
    code, r = run("control-1000", probe_log("default/default", "#FF8000", "#FFC000"), samples(("default_scheme", "default_contrast"), replaced_at=600))
    check("analysis: a default first frame is read as default, and the control passes", r["first_seen_class"] == "default/default" and r["control"] == "PASS" and r["default_frame_seen"])
    check("analysis: the default frame's replacement is bracketed", "default_replaced_between_ms" in r)
    code, r = run("control-x", probe_log("dark/nopref", "#8000FF", "#00C000"), samples(("dark", "nopref")))
    check("analysis: a control whose first frame is not the default FAILS", r["control"] == "FAIL")
    code, r = run("heard-late", probe_log("default/default", "#FF8000", "#FFC000"), samples(("dark", "nopref")))
    check("analysis: the application's own account is checked against the pixels", r.get("shot_shows_agrees_with_pixels") is False)
    bad = probe_log("dark/nopref", "#8000FF", "#00C000").replace("dark=#8000FF", "dark=#8000FE")
    code, r = run("palette-x", bad, samples(("dark", "nopref")))
    check("analysis: a probe with another palette is refused", r["verdict"] == "PALETTE-MISMATCH" and code == 1)
    code, r = run("none", probe_log("dark/nopref", "#8000FF", "#00C000"), "# selftest\n" + "".join(f"S {100000 + 25 * i} {100012 + 25 * i} " + " ".join(f"{n}=0" for n in PALETTE) + "\n" for i in range(10)))
    check("analysis: samples that never show the window say so", r["verdict"] == "WINDOW-NEVER-SEEN" and code == 1)
    # The table: a "no default frame" is not reported for a platform whose positive control has not passed (RFC-156 A-2).
    import io, contextlib
    def rows_dir(control):
        rd = tempfile.mkdtemp(prefix="ff-table-", dir=d)
        for case, program, seen, ctl in (("control-1000", "first", "default/default" if control else "dark/nopref", "PASS" if control else "FAIL"),
                                         ("scheme-at-once", "first", "dark/nopref", None)):
            row = {"platform": "linux", "case": case, "program": program, "rep": "1", "method": "xwd", "first_seen_class": seen}
            if ctl:
                row["control"] = ctl
            with open(os.path.join(rd, f"{case}-{program}-first-frame-row.json"), "w") as f:
                json.dump(row, f)
        return rd
    for control in (True, False):
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf):
            table(ns(dirs=[rows_dir(control)]))
        text = buf.getvalue()
        check(f"table: with the control {'passed' if control else 'failed'}, a 'no default frame' row is {'reported' if control else 'withheld'}",
              ("NOT REPORTED" not in text) == control and ("positive control PASS" in text) == control)
    print("selftest: %d failure(s)" % len(failures))
    return 1 if failures else 0


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("sample")
    s.add_argument("--platform", required=True, choices=["linux", "macos", "windows"])
    s.add_argument("--out", required=True)
    s.add_argument("--stop-file", required=True)
    s.add_argument("--region")
    s.set_defaults(fn=sample)
    a = sub.add_parser("analyze")
    a.add_argument("--platform", required=True, choices=["linux", "macos", "windows"])
    a.add_argument("--case", required=True)
    a.add_argument("--program", required=True, choices=["first", "later"])
    a.add_argument("--rep", default="0")
    a.add_argument("--probe-log", required=True)
    a.add_argument("--samples", required=True)
    a.add_argument("--out", required=True)
    a.set_defaults(fn=analyze)
    t = sub.add_parser("table")
    t.add_argument("dirs", nargs="+")
    t.set_defaults(fn=table)
    st = sub.add_parser("selftest")
    st.set_defaults(fn=selftest)
    args = ap.parse_args()
    sys.exit(args.fn(args))


if __name__ == "__main__":
    main()
