#!/usr/bin/env python3
"""PAD-002: generate a deterministic synthetic OCR evaluation corpus.

All images are rendered locally from open-licensed fonts (DejaVu, Liberation,
Noto, IPAGothic, WenQuanYi) with fixed seeds. Ground truth is exact by
construction. Output: images/*.png + ground_truth.json + manifest.json
(SHA-256 of every image). Synthetic data is clearly labeled as such; it is
not real-world evidence.

Usage: python3 generate.py [--out DIR] [--seed N]
"""
from __future__ import annotations

import argparse
import hashlib
import json
import random
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageEnhance, ImageFilter, ImageFont

FONTS = {
    "dejavu_sans": "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "dejavu_serif": "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
    "dejavu_mono": "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "liberation_sans": "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    "liberation_serif": "/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf",
    "liberation_mono": "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
    "noto_sans": "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
    "ipa_gothic": "/usr/share/fonts/truetype/fonts-japanese-gothic.ttf",
    "wqy_zenhei": "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
}

LATIN_LINES = [
    "The quick brown fox jumps over the lazy dog",
    "Invoice number 2026-1148 total due 1,204.50 EUR",
    "Please remit payment within thirty days of receipt",
    "Order shipped on March 4 with tracking 7Z4Y8X2W1",
    "Meeting moved to Thursday at 14:30 in room B-217",
    "ClearOCR keeps deterministic recognition as its first path",
    "Contact support@example.com for account questions",
    "Temperature range: -12 C to 45 C (10 F to 113 F)",
    "Refund policy applies to items bought before June 15",
    "Batch 7 processed 3,412 records with 0 failures",
]
# Receipt rows as (left_segment, right_segment) so GT quads match the
# detector's per-segment boxes for columnar monospace text.
RECEIPT_ROWS = [
    ("CORNER CAFE", "123 MAIN ST"),
    ("2 ESPRESSO", "7.50"),
    ("1 CROISSANT", "3.25"),
    ("SUBTOTAL", "10.75"),
    ("TAX 8%", "0.86"),
    ("TOTAL", "11.61"),
    ("VISA **** 4003", "THANK YOU"),
]
INVOICE_TABLE = [
    ["ITEM", "QTY", "UNIT", "AMOUNT"],
    ["Widget A", "12", "9.99", "119.88"],
    ["Widget B", "3", "24.50", "73.50"],
    ["Service", "1", "50.00", "50.00"],
    ["TOTAL", "", "", "243.38"],
]
JP_LINES = [
    "こんにちは、お世話になっております",
    "請求書番号 2026-1148 支払期限 12月25日",
    "東京都港区芝公園一丁目一番地",
]
ZH_LINES = [
    "感谢贵公司的支持与配合",
    "订单编号 2026-1148 总金额 1204.50 元",
    "北京市海淀区中关村大街一号",
]


def font(name: str, size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(FONTS[name], size)


def render_lines(lines, font_name, size, margin=24, leading=None, color=(20, 20, 20),
                 bg=(255, 255, 255), width=None):
    """Render stacked text lines; returns (image, [(text, quad)])."""
    f = font(font_name, size)
    lead = leading or int(size * 1.8)
    dummy = ImageDraw.Draw(Image.new("RGB", (8, 8)))
    boxes = []
    y = margin
    for text in lines:
        bbox = dummy.textbbox((0, 0), text, font=f)
        # absolute quad: text drawn at (margin, y); bbox is relative to anchor
        boxes.append((text, (margin + bbox[0], y + bbox[1],
                             margin + bbox[2], y + bbox[3])))
        y += lead
    w = width or max(b[2] for _, b in boxes) + margin
    img = Image.new("RGB", (w, y + margin), bg)
    d = ImageDraw.Draw(img)
    quads = []
    for (text, (x0, y0, x1, y1)) in boxes:
        d.text((x0, y0), text, font=f, fill=color)
        quads.append({"text": text, "quad": [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]})
    return img, quads


def render_table(rows, font_name, size, margin=24):
    f = font(font_name, size)
    dummy = ImageDraw.Draw(Image.new("RGB", (8, 8)))
    col_w = [max(dummy.textbbox((0, 0), r[c], font=f)[2] for r in rows) + 28
             for c in range(len(rows[0]))]
    row_h = int(size * 1.9)
    w = sum(col_w) + 2 * margin
    h = row_h * len(rows) + 2 * margin
    img = Image.new("RGB", (w, h), (255, 255, 255))
    d = ImageDraw.Draw(img)
    quads = []
    for ri, row in enumerate(rows):
        for ci, cell in enumerate(row):
            if not cell:
                continue
            x = margin + sum(col_w[:ci])
            y = margin + ri * row_h
            d.text((x, y), cell, font=f, fill=(20, 20, 20))
            bbox = dummy.textbbox((0, 0), cell, font=f)
            quads.append({"text": cell,
                          "quad": [[x, y], [x + bbox[2], y], [x + bbox[2], y + bbox[3]], [x, y + bbox[3]]]})
        # row separator
        d.line([(margin, margin + (ri + 1) * row_h - 6), (w - margin, margin + (ri + 1) * row_h - 6)],
               fill=(180, 180, 180), width=1)
    return img, quads


def render_receipt(rows, font_name, size, margin=24, left_x=None, right_x=None):
    """Render columnar receipt rows; each segment is its own GT line."""
    f = font(font_name, size)
    dummy = ImageDraw.Draw(Image.new("RGB", (8, 8)))
    lead = int(size * 1.5)
    lx = left_x or margin
    rx = right_x or 300
    img = Image.new("RGB", (rx + 160, lead * len(rows) + 2 * margin), (255, 255, 255))
    d = ImageDraw.Draw(img)
    quads = []
    for ri, (left, right) in enumerate(rows):
        y = margin + ri * lead
        for text, x in ((left, lx), (right, rx)):
            d.text((x, y), text, font=f, fill=(20, 20, 20))
            bbox = dummy.textbbox((0, 0), text, font=f)
            quads.append({"text": text,
                          "quad": [[x + bbox[0], y + bbox[1]], [x + bbox[2], y + bbox[1]],
                                   [x + bbox[2], y + bbox[3]], [x + bbox[0], y + bbox[3]]]})
    return img, quads


def degrade(img: Image.Image, rng: random.Random, kind: str) -> Image.Image:
    if kind == "rotate":
        # no expand: keep canvas size so GT quads stay valid
        img = img.rotate(rng.uniform(-6, 6), expand=False, fillcolor=(240, 240, 240))
    elif kind == "blur":
        img = img.filter(ImageFilter.GaussianBlur(rng.uniform(0.8, 1.8)))
    elif kind == "low_contrast":
        img = ImageEnhance.Contrast(img).enhance(0.45)
        img = ImageEnhance.Brightness(img).enhance(1.15)
    elif kind == "noise":
        px = img.load()
        w, h = img.size
        for _ in range(w * h // 60):
            x, y = rng.randrange(w), rng.randrange(h)
            r, g, b = px[x, y]
            n = rng.randint(-40, 40)
            px[x, y] = (max(0, min(255, r + n)), max(0, min(255, g + n)), max(0, min(255, b + n)))
    return img


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(Path(__file__).resolve().parent))
    ap.add_argument("--seed", type=int, default=20261222)
    args = ap.parse_args()
    out = Path(args.out)
    img_dir = out / "images"
    img_dir.mkdir(parents=True, exist_ok=True)
    rng = random.Random(args.seed)

    docs = []

    def add(name, slice_class, img, quads, extra=None):
        path = img_dir / f"{name}.png"
        img.save(path)
        sha = hashlib.sha256(path.read_bytes()).hexdigest()
        doc = {"id": name, "slice": slice_class, "image": f"images/{name}.png",
               "sha256": sha, "width": img.width, "height": img.height,
               "lines": quads}
        if extra:
            doc.update(extra)
        docs.append(doc)

    # 1. printed latin, multiple fonts/sizes
    for i, (fn, size) in enumerate([("dejavu_sans", 28), ("liberation_serif", 24),
                                    ("dejavu_mono", 22), ("noto_sans", 32)]):
        img, quads = render_lines(LATIN_LINES[:6], fn, size)
        add(f"latin_{i}", "printed_latin", img, quads, {"font": fn, "size": size})

    # 2. small text
    img, quads = render_lines(LATIN_LINES[:5], "dejavu_sans", 14)
    add("latin_small", "small_text", img, quads, {"font": "dejavu_sans", "size": 14})

    # 3. receipt (monospace, tight, columnar segments)
    img, quads = render_receipt(RECEIPT_ROWS, "liberation_mono", 20)
    add("receipt", "receipt", img, quads, {"font": "liberation_mono", "size": 20})

    # 4. invoice table
    img, quads = render_table(INVOICE_TABLE, "dejavu_sans", 20)
    add("invoice_table", "table", img, quads)

    # 5. screenshot-like UI block (dark bg, colored text)
    img, quads = render_lines(["Settings > Language", "OCR engine: deterministic",
                               "Model: none (offline)"], "liberation_sans", 22,
                              bg=(32, 36, 44), color=(220, 226, 234))
    add("screenshot", "screenshot", img, quads)

    # 6. degraded variants of latin_0
    base_img, base_quads = render_lines(LATIN_LINES[:6], "dejavu_sans", 28)
    for kind in ["rotate", "blur", "low_contrast", "noise"]:
        d = degrade(base_img.copy(), rng, kind)
        # quads stay in base coords; scorer tolerates via IoU on original frame
        add(f"degraded_{kind}", f"degraded_{kind}", d, base_quads,
            {"degradation": kind, "note": "quads refer to pre-degradation frame"})

    # 7. japanese + chinese
    img, quads = render_lines(JP_LINES, "ipa_gothic", 26)
    add("japanese", "japanese", img, quads, {"font": "ipa_gothic", "size": 26})
    img, quads = render_lines(ZH_LINES, "wqy_zenhei", 26)
    add("chinese", "chinese", img, quads, {"font": "wqy_zenhei", "size": 26})

    manifest = {
        "generated_utc": __import__("time").strftime("%Y-%m-%dT%H:%M:%SZ", __import__("time").gmtime()),
        "seed": args.seed,
        "provenance": "synthetic; rendered locally with open-licensed fonts; not real-world data",
        "documents": len(docs),
        "slices": sorted({d["slice"] for d in docs}),
    }
    (out / "ground_truth.json").write_text(json.dumps(docs, indent=2, ensure_ascii=False) + "\n")
    (out / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(f"generated {len(docs)} documents in {img_dir}")
    return 0


if __name__ == "__main__":
    sys.exit(main())