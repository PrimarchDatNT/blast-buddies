#!/usr/bin/env python3
"""pixelfix: turn an AI "fake pixel art" image (Gemini / Nano Banana, FLUX...) into real pixel art.

  1. keep a transparent background as is (Nano Banana 3 transparency), or chroma-key a flat one
     (colour read from the image border, or --key ff00ff) -> transparent
  2. find the art-pixel size and grid offset (or take --px), sample one colour per block
  3. snap every colour to a shared palette (--palette pal.png) or k-means to --colors N
  4. optional: slice a sprite sheet (--grid 4x4) into frames, trim, and pad to --cell 64x80

Run on this Mac:  cvpy pixelfix.py IN.png -o out/ --grid 4x4 --cell 64x80
Build a shared palette from approved art first, then reuse it for every asset:
                  cvpy pixelfix.py palette ref1.png ref2.png -o palette.png --colors 48
Needs only numpy + opencv (pip install numpy opencv-python-headless).
"""
import argparse
import os
import sys

import cv2
import numpy as np


def load_bgra(path):
    img = cv2.imread(path, cv2.IMREAD_UNCHANGED)
    if img is None:
        sys.exit(f"cannot read {path}")
    if img.ndim == 2:
        img = cv2.cvtColor(img, cv2.COLOR_GRAY2BGRA)
    elif img.shape[2] == 3:
        img = cv2.cvtColor(img, cv2.COLOR_BGR2BGRA)
    return img


def hex_bgr(h):
    h = h.lstrip("#")
    return np.array([int(h[4:6], 16), int(h[2:4], 16), int(h[0:2], 16)], dtype=np.float32)


def border_colour(img):
    """The flat background the model actually painted (often a muted magenta, not #FF00FF)."""
    b = np.concatenate([img[:4].reshape(-1, 4), img[-4:].reshape(-1, 4),
                        img[:, :4].reshape(-1, 4), img[:, -4:].reshape(-1, 4)])
    return np.median(b[:, :3], axis=0).astype(np.float32)


def already_transparent(img):
    """Gemini with transparency on (or any PNG with alpha): most border pixels are fully transparent."""
    b = np.concatenate([img[0, :, 3], img[-1, :, 3], img[:, 0, 3], img[:, -1, 3]])
    return (b < 16).mean() > 0.6


def chroma_key(img, key, tol):
    """Background colour -> alpha 0, but only where it connects to the image border
    (so pink, white or grey areas inside a sprite survive); near-exact key colour goes everywhere."""
    dist = np.linalg.norm(img[..., :3].astype(np.float32) - key, axis=2)
    near = (dist < tol).astype(np.uint8)
    _, lab = cv2.connectedComponents(near, connectivity=4)
    edge = np.unique(np.concatenate([lab[0], lab[-1], lab[:, 0], lab[:, -1]]))
    bg = np.isin(lab, edge[edge > 0]) | (dist < tol * 0.35)
    img[..., 3] = np.where(bg, 0, img[..., 3])
    return img


def despill(img, key, tol, passes=2):
    """Drop the key-tinted fringe: opaque pixels touching transparency that are still close to the key."""
    for _ in range(passes):
        a = img[..., 3] > 0
        edge = a & (cv2.erode(a.astype(np.uint8), np.ones((3, 3), np.uint8)) == 0)
        dist = np.linalg.norm(img[..., :3].astype(np.float32) - key, axis=2)
        img[..., 3] = np.where(edge & (dist < tol * 1.3), 0, img[..., 3])
    return img


def grid_period(profile, lo=2, hi=48):
    """Period and phase of the strongest repeating edge in a 1-D edge-strength profile."""
    p = profile - profile.mean()
    hi = min(hi, len(p) // 3)
    if hi <= lo + 1:
        return 1, 0
    ac = np.array([float(np.dot(p[:-lag], p[lag:])) / (len(p) - lag) for lag in range(1, hi)])
    # skip the main lobe (blurred edges make neighbouring lags look alike): start after the first dip
    start = lo - 1
    while start + 1 < len(ac) and ac[start + 1] <= ac[start]:
        start += 1
    if start + 1 >= len(ac):
        return 1, 0
    top = float(ac[start:].max())
    period = start + int(np.argmax(ac[start:])) + 1
    for i in range(start, len(ac) - 1):  # first local peak close to the best one (avoids picking 2x the grid)
        if ac[i] >= 0.7 * top and ac[i] >= ac[i - 1] and ac[i] >= ac[i + 1]:
            period = i + 1
            break
    phases = [profile[ph::period].sum() for ph in range(period)]
    return period, int(np.argmax(phases))


def estimate_px(img):
    g = cv2.cvtColor(img[..., :3], cv2.COLOR_BGR2GRAY).astype(np.float32)
    a = img[..., 3] > 0
    dx = np.abs(np.diff(g, axis=1)) * a[:, 1:]
    dy = np.abs(np.diff(g, axis=0)) * a[1:, :]
    px, ox = grid_period(dx.sum(axis=0))
    py, oy = grid_period(dy.sum(axis=1))
    px = int(round((px + py) / 2)) if abs(px - py) <= 1 else min(px, py)
    px = max(1, px)
    ox, oy = (ox + 1) % px, (oy + 1) % px
    # check: rebuilding the image from one colour per block must stay close to it; try finer grids if not
    for cand in sorted({px, px // 2, px // 3, 2}, reverse=True):
        if cand >= 2 and rebuild_error(img, cand, ox % cand, oy % cand) <= 16:
            return cand, ox % cand, oy % cand
    return 1, 0, 0  # already real pixel art (or no grid found): keep every pixel


def rebuild_error(img, px, ox, oy):
    small = block_sample(img, px, ox, oy)
    if small.size == 0:
        return 1e9
    up = np.repeat(np.repeat(small, px, axis=0), px, axis=1)
    h, w = up.shape[:2]
    ref = img[oy:oy + h, ox:ox + w]
    m = (ref[..., 3] > 127) & (up[..., 3] > 0)
    if not m.any():
        return 1e9
    return float(np.abs(ref[..., :3].astype(np.int16) - up[..., :3].astype(np.int16))[m].mean())


def block_sample(img, px, ox, oy):
    """One colour per art pixel: median of the centre of each block (ignores blurry block edges)."""
    h, w = img.shape[:2]
    cols, rows = (w - ox) // px, (h - oy) // px
    out = np.zeros((rows, cols, 4), np.uint8)
    m = max(0, px // 4)
    for r in range(rows):
        y0 = oy + r * px
        for c in range(cols):
            x0 = ox + c * px
            blk = img[y0 + m:y0 + px - m, x0 + m:x0 + px - m].reshape(-1, 4)
            opaque = blk[blk[:, 3] > 127]
            if len(opaque) * 2 >= len(blk):
                out[r, c, :3] = np.median(opaque[:, :3], axis=0)
                out[r, c, 3] = 255
    return out


def to_lab(bgr):
    return cv2.cvtColor(bgr.reshape(-1, 1, 3).astype(np.uint8), cv2.COLOR_BGR2LAB).reshape(-1, 3).astype(np.float32)


def kmeans_palette(pixels_bgr, n):
    lab = to_lab(pixels_bgr)
    n = min(n, len(np.unique(lab, axis=0)))
    crit = (cv2.TERM_CRITERIA_EPS + cv2.TERM_CRITERIA_MAX_ITER, 40, 0.5)
    _, labels, centers = cv2.kmeans(lab, n, None, crit, 4, cv2.KMEANS_PP_CENTERS)
    lab_c = centers.reshape(-1, 1, 3).astype(np.uint8)
    return cv2.cvtColor(lab_c, cv2.COLOR_LAB2BGR).reshape(-1, 3)


def apply_palette(img, pal_bgr):
    mask = img[..., 3] > 0
    if not mask.any():
        return img
    lab = to_lab(img[..., :3][mask])
    pal = to_lab(pal_bgr)
    idx = np.argmin(((lab[:, None, :] - pal[None, :, :]) ** 2).sum(axis=2), axis=1)
    img[..., :3][mask] = pal_bgr[idx]
    return img


def read_palette(path):
    p = load_bgra(path)
    cols = p[p[..., 3] > 0][:, :3]
    return np.unique(cols, axis=0)


def write_palette(pal, path):
    sw = np.zeros((1, len(pal), 4), np.uint8)
    sw[0, :, :3] = pal
    sw[0, :, 3] = 255
    cv2.imwrite(path, cv2.resize(sw, (len(pal) * 16, 16), interpolation=cv2.INTER_NEAREST))


def trim(img):
    ys, xs = np.nonzero(img[..., 3])
    if len(xs) == 0:
        return img[:1, :1]
    return img[ys.min():ys.max() + 1, xs.min():xs.max() + 1]


def fit_cell(sprite, cw, ch, anchor):
    s = trim(sprite)
    h, w = s.shape[:2]
    if w > cw or h > ch:  # too big after snapping: shrink by nearest neighbour, keep aspect
        k = min(cw / w, ch / h)
        s = cv2.resize(s, (max(1, int(w * k)), max(1, int(h * k))), interpolation=cv2.INTER_NEAREST)
        h, w = s.shape[:2]
    cell = np.zeros((ch, cw, 4), np.uint8)
    x = (cw - w) // 2
    y = max(0, ch - h - 2) if anchor == "bottom" else (ch - h) // 2
    cell[y:y + h, x:x + w] = s
    return cell


def find_sprites(img, n):
    """Bounding boxes of the n sprites on a sheet, in reading order; None if the count does not match.
    Small detached bits (sparks, fuse, confetti) join the nearest sprite."""
    a = cv2.dilate((img[..., 3] > 0).astype(np.uint8), np.ones((3, 3), np.uint8), iterations=1)
    cnt, _, stats, cent = cv2.connectedComponentsWithStats(a, connectivity=8)
    comps = [(stats[i], cent[i]) for i in range(1, cnt)]
    if len(comps) < n:
        return None
    areas = sorted((s[cv2.CC_STAT_AREA] for s, _ in comps), reverse=True)
    thr = areas[n - 1] * 0.5
    big = [(s, c) for s, c in comps if s[cv2.CC_STAT_AREA] >= thr]
    if len(big) != n:
        return None
    boxes = [[s[0], s[1], s[0] + s[2], s[1] + s[3]] for s, _ in big]
    centres = np.array([c for _, c in big])
    for s, c in comps:
        if s[cv2.CC_STAT_AREA] >= thr:
            continue
        j = int(np.argmin(((centres - c) ** 2).sum(axis=1)))
        b = boxes[j]
        boxes[j] = [min(b[0], s[0]), min(b[1], s[1]), max(b[2], s[0] + s[2]), max(b[3], s[1] + s[3])]
    return boxes


def order_grid(boxes, gc, gr):
    rows = sorted(boxes, key=lambda b: (b[1] + b[3]) / 2)
    out = []
    for r in range(gr):
        out.extend(sorted(rows[r * gc:(r + 1) * gc], key=lambda b: (b[0] + b[2]) / 2))
    return out


def process(args):
    img = load_bgra(args.input)
    key = None
    if args.key == "auto" and already_transparent(img):
        print("input already has a transparent background, skipping chroma key")
    elif args.key != "none":
        key = border_colour(img) if args.key == "auto" else hex_bgr(args.key)
        img = chroma_key(img, key, args.tol)
    if args.px == "auto":
        px, ox, oy = estimate_px(img)
    else:
        px, ox, oy = int(args.px), 0, 0
    small = block_sample(img, px, ox, oy) if px > 1 else img.copy()
    if key is not None:
        small = despill(small, key, args.tol)
    if args.palette:
        pal = read_palette(args.palette)
    else:
        opaque = small[small[..., 3] > 0][:, :3]
        pal = kmeans_palette(opaque, args.colors) if len(opaque) else np.zeros((1, 3), np.uint8)
    small = apply_palette(small, pal)
    os.makedirs(args.out, exist_ok=True)
    base = os.path.splitext(os.path.basename(args.input))[0]
    cv2.imwrite(os.path.join(args.out, f"{base}.png"), small)
    print(f"art pixel = {px}px (offset {ox},{oy}) -> {small.shape[1]}x{small.shape[0]}, {len(pal)} colours")
    if args.grid:
        gc, gr = (int(v) for v in args.grid.lower().split("x"))
        cw, ch = (int(v) for v in args.cell.lower().split("x"))
        h, w = small.shape[:2]
        sheet = np.zeros((gr * ch, gc * cw, 4), np.uint8)
        fdir = os.path.join(args.out, f"{base}_frames")
        os.makedirs(fdir, exist_ok=True)
        boxes = find_sprites(small, gc * gr)
        if boxes:
            boxes = order_grid(boxes, gc, gr)
        else:
            print(f"warning: did not find exactly {gc * gr} separate sprites, cutting the sheet into equal cells")
            boxes = [[c * w // gc, r * h // gr, (c + 1) * w // gc, (r + 1) * h // gr]
                     for r in range(gr) for c in range(gc)]
        for i, (x0, y0, x1, y1) in enumerate(boxes):
            r, c = divmod(i, gc)
            cell = fit_cell(small[y0:y1, x0:x1], cw, ch, args.anchor)
            sheet[r * ch:(r + 1) * ch, c * cw:(c + 1) * cw] = cell
            cv2.imwrite(os.path.join(fdir, f"r{r}_c{c}.png"), cell)
        cv2.imwrite(os.path.join(args.out, f"{base}_sheet.png"), sheet)
        print(f"sheet {gc}x{gr} cells of {cw}x{ch} -> {base}_sheet.png, frames in {fdir}")
        small = sheet
    if args.preview > 1:
        big = cv2.resize(small, None, fx=args.preview, fy=args.preview, interpolation=cv2.INTER_NEAREST)
        cv2.imwrite(os.path.join(args.out, f"{base}_x{args.preview}.png"), big)


def build_palette(args):
    pix = []
    for p in args.inputs:
        img = load_bgra(p)
        if args.key != "none" and not (args.key == "auto" and already_transparent(img)):
            img = chroma_key(img, border_colour(img) if args.key == "auto" else hex_bgr(args.key), args.tol)
        px, ox, oy = estimate_px(img)
        small = block_sample(img, px, ox, oy) if px > 1 else img
        pix.append(small[small[..., 3] > 0][:, :3])
    pal = kmeans_palette(np.concatenate(pix), args.colors)
    write_palette(pal, args.out)
    print(f"palette of {len(pal)} colours -> {args.out}")


def main():
    if len(sys.argv) > 1 and sys.argv[1] == "palette":
        ap = argparse.ArgumentParser(prog="pixelfix.py palette")
        ap.add_argument("inputs", nargs="+")
        ap.add_argument("-o", "--out", required=True)
        ap.add_argument("--colors", type=int, default=48)
        ap.add_argument("--key", default="auto")
        ap.add_argument("--tol", type=float, default=90)
        build_palette(ap.parse_args(sys.argv[2:]))
        return
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("input")
    ap.add_argument("-o", "--out", default="out")
    ap.add_argument("--key", default="auto", help="background to remove: 'auto' (image border), a hex like ff00ff, or 'none'")
    ap.add_argument("--tol", type=float, default=70, help="chroma-key distance (0-441)")
    ap.add_argument("--px", default="auto", help="size of one art pixel in the source, or 'auto'")
    ap.add_argument("--colors", type=int, default=32, help="k-means colours when no --palette")
    ap.add_argument("--palette", help="PNG whose opaque pixels are the allowed colours")
    ap.add_argument("--grid", help="sprite sheet layout COLSxROWS, e.g. 4x4")
    ap.add_argument("--cell", default="64x64", help="output frame size WxH, e.g. 64x80")
    ap.add_argument("--anchor", choices=["bottom", "center"], default="center")
    ap.add_argument("--preview", type=int, default=4, help="also write an N-times nearest-neighbour preview")
    process(ap.parse_args())


if __name__ == "__main__":
    main()
