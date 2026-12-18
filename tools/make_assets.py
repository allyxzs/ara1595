#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, offline, deterministic).

Rich render faithful to the real UI: same dark glass panel, accent colour,
hero motif and the exact numbers/items of the offline demo.
"""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
W, H = 1200, 675
BG = (7, 11, 20); PANEL = (17, 24, 39); CARD = (255, 255, 255)
INK = (241, 245, 249); MUT = (148, 163, 184); LINE = (255, 255, 255)
def rgb(h): return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))
def font(sz, bold=True):
    names = ("DejaVuSans-Bold.ttf", "DejaVuSans.ttf") if bold else ("DejaVuSans.ttf", "DejaVuSans-Bold.ttf")
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/truetype/liberation/"):
        for name in names:
            p = base + name
            if os.path.exists(p): return ImageFont.truetype(p, sz)
    return ImageFont.load_default()
def canvas(accent):
    im = Image.new("RGB", (W, H), BG); d = ImageDraw.Draw(im, "RGBA"); ac = rgb(accent)
    d.ellipse([-260, -300, 620, 300], fill=ac + (52,))
    d.ellipse([W - 420, H - 260, W + 260, H + 320], fill=ac + (30,))
    d.rounded_rectangle([34, 28, W - 34, H - 28], 30, fill=PANEL + (235,), outline=(255, 255, 255, 48), width=2)
    return im, d, ac
def header(d, ac, n, motif, name, tagline):
    d.rounded_rectangle([64, 52, 64 + 30 + len(motif) * 11 + 92, 94], 21, fill=(255, 255, 255, 20), outline=(255, 255, 255, 60), width=1)
    d.text((84, 62), f"ARA {n} \u00b7 {motif}", fill=INK, font=font(19))
    x = W - 64
    for lab in ("ES", "PT", "EN"):
        x -= 58
        on = lab == "EN"
        d.rounded_rectangle([x, 52, x + 50, 94], 21, fill=ac if on else (255, 255, 255, 22))
        d.text((x + 11, 62), lab, fill=(17, 24, 39) if on else INK, font=font(18))
    d.text((64, 108), name, fill=INK, font=font(42))
    d.text((64, 160), tagline, fill=MUT, font=font(21, False))
def footer(d, ac, n):
    d.text((64, H - 62), f"EN / PT / ES   \u00b7   127.0.0.1:{n}0   \u00b7   local & private   \u00b7   offline demo", fill=ac, font=font(18))
def card(d, box, ac=None, fill=18):
    d.rounded_rectangle(box, 20, fill=(255, 255, 255, fill), outline=(255, 255, 255, 42), width=1)
    if ac: d.rounded_rectangle([box[0], box[1], box[0] + 7, box[3]], 3, fill=ac)
def metric(d, x, y, w, value, label, ac):
    card(d, [x, y, x + w, y + 92])
    d.text((x + 20, y + 12), str(value), fill=ac, font=font(36 if len(str(value)) <= 6 else 25))
    d.text((x + 20, y + 56), label, fill=MUT, font=font(16, False))
def bar(d, x, y, w, frac, ac, h=12):
    d.rounded_rectangle([x, y, x + w, y + h], h // 2, fill=(255, 255, 255, 28))
    if frac > 0: d.rounded_rectangle([x, y, x + max(h, int(w * min(1.0, frac))), y + h], h // 2, fill=ac)
def reveal(frac, n): return max(1, math.ceil(frac * n))
def save(frame):
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1.0).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame((i + 1) / 12).resize((960, 540)) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=160, loop=0)
    print("assets ok")

ACCENT = "#38bdf8"
# Real demo output: 6 events over 157 days, 2 gaps > 30d (54d, 47d), 6/6 with evidence.
ITEMS = [("2026-01-12", "Contract signed", "document", "contract.pdf"),
         ("2026-02-03", "First delivery", "fact", "receipt 1042"),
         ("2026-02-20", "Complaint sent", "document", "email thread"),
         ("2026-04-15", "Meeting with mediator", "hearing", "meeting notes"),
         ("2026-05-02", "Expert report filed", "document", "report v2"),
         ("2026-06-18", "Hearing scheduled", "hearing", "court notice")]
GAPS = [(2, 3, "54d gap"), (4, 5, "47d gap")]
KIND = {"document": (56, 189, 248), "fact": (74, 222, 128), "hearing": (192, 132, 252)}
def frame(frac):
    im, d, ac = canvas(ACCENT)
    header(d, ac, 1595, "case timeline ribbon", "Case Chronology Builder",
           "Facts in order, gaps in plain sight.")
    d.text((64, 202), f"{int(157 * frac)}", fill=ac, font=font(72))
    d.text((64 + d.textlength("157", font=font(72)) + 16, 238), "days spanned", fill=MUT, font=font(22, False))
    for i, (v, lab) in enumerate([(6, "events"), (2, "gaps > 30 days"), ("6/6", "with evidence")]):
        metric(d, 560 + i * 196, 202, 184, v, lab, ac)
    # timeline ribbon with highlighted gap bands
    xs = [110 + i * 196 for i in range(6)]; y = 372
    for a, b, lab in GAPS:
        d.rounded_rectangle([xs[a], y - 26, xs[b], y + 26], 14, fill=(239, 68, 68, 46), outline=(239, 68, 68, 200), width=2)
        tw = d.textlength(lab, font=font(17))
        d.text(((xs[a] + xs[b] - tw) / 2, y - 52), lab, fill=(252, 165, 165), font=font(17))
    d.line([xs[0], y, xs[0] + (xs[-1] - xs[0]) * frac, y], fill=ac, width=6)
    for i, ((dt, title, kind, ev), x) in enumerate(zip(ITEMS, xs)):
        if i >= reveal(frac, len(ITEMS)): break
        c = KIND[kind]
        d.ellipse([x - 15, y - 15, x + 15, y + 15], fill=c, outline=INK, width=3)
        cy = 424 if i % 2 == 0 else 500
        d.line([x, y + 16, x, cy], fill=c + (170,), width=3)
        card(d, [x - 88, cy, x + 88, cy + 68])
        d.rounded_rectangle([x - 88, cy, x + 88, cy + 7], 3, fill=c)
        d.text((x - 74, cy + 13), dt[5:], fill=c, font=font(16))
        words, line, ly = title.split(), "", cy + 34
        for w_ in words:
            if d.textlength(line + " " + w_, font=font(15)) > 150 and line:
                d.text((x - 74, ly), line, fill=INK, font=font(15)); ly += 17; line = w_
            else: line = (line + " " + w_).strip()
        if ly < cy + 66: d.text((x - 74, ly), line, fill=INK, font=font(15))
    lx = 64
    for kind, cnt in (("document", 3), ("fact", 1), ("hearing", 2)):
        d.ellipse([lx, 592, lx + 16, 608], fill=KIND[kind])
        d.text((lx + 24, 590), f"{kind} \u00d7{cnt}", fill=MUT, font=font(17, False)); lx += 190
    footer(d, ac, 1595)
    return im
if __name__ == "__main__": save(frame)
