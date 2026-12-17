#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: olive/gold ship's-log diary, hero = clickable
week grid (days x meals), cell colour by self-reported discomfort.
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
OLIVE = (143, 174, 76)
GOLD = (217, 164, 65)
CREAM = (245, 238, 218)

# (fullness, discomfort, minutes) per day x [breakfast, lunch, dinner, snack]; None = empty
WEEK = [
    ("FRI 11", [(9, 3, 6), (10, 4, 9), (9, 3, 12), None]),
    ("SAT 12", [(8, 2, 10), (9, 3, 11), (8, 2, 15), None]),
    ("SUN 13", [(7, 1, 14), (8, 2, 16), (8, 1, 18), (5, 0, 8)]),
    ("MON 14", [(7, 1, 15), (7, 1, 20), (7, 0, 19), None]),
    ("TUE 15", [(6, 0, 16), (7, 1, 21), (7, 0, 22), (4, 0, 10)]),
    ("WED 16", [(6, 0, 17), (7, 0, 23), (6, 0, 24), None]),
    ("THU 17", [(6, 0, 18), (7, 0, 25), (6, 0, 26), None]),
]
MEALS = ["BREAKFAST", "LUNCH", "DINNER", "SNACK"]


def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else \
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()


def cell_color(dis):
    if dis >= 3:
        return (224, 101, 58)
    if dis >= 1.5:
        return GOLD
    return OLIVE


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (16, 20, 10))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(int(16 + 8 * y / H), int(20 + 12 * y / H), int(10 + 4 * y / H)))
    d.ellipse([-200, -240, 420, 320], fill=OLIVE + (52,))
    d.ellipse([840, 430, 1380, 920], fill=GOLD + (44,))
    # header pills
    d.rounded_rectangle([48, 34, 520, 90], 28, fill=(255, 255, 255, 18), outline=GOLD + (90,))
    d.text((72, 48), "ARA 1107 · Mindful Eating Diary", font=font(24, True), fill=CREAM)
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 34, x + 60, 90], 28, fill=GOLD if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 50), lab, font=font(20, True), fill=(26, 32, 8) if i == 0 else (232, 220, 192))
    d.text((52, 112), "Week log · 2026-12-11 → 2026-12-17", font=font(29, True), fill=CREAM)
    # hero: week grid
    gx, gy, cw, ch, gap, lab_w = 150, 196, 128, 62, 9, 92
    for j, meal in enumerate(MEALS):
        x = gx + lab_w + j * (cw + gap)
        d.text((x + 6, gy - 30), meal, font=font(16, True), fill=GOLD)
    highlight = int(t * 27.99)  # sweeps the 28 cells across the gif
    idx = 0
    for i, (day, cells) in enumerate(WEEK):
        y = gy + i * (ch + gap)
        d.text((gx, y + 8), day.split()[0], font=font(20, True), fill=CREAM)
        d.text((gx, y + 34), "12-" + day.split()[1], font=font(15), fill=(183, 166, 126))
        for j, cell in enumerate(cells):
            x = gx + lab_w + j * (cw + gap)
            sel = idx == highlight
            idx += 1
            if cell is None:
                d.rounded_rectangle([x, y, x + cw, y + ch], 16,
                                    outline=(245, 238, 218, 70), width=2)
                d.text((x + cw // 2 - 4, y + 18), "·", font=font(26), fill=(141, 127, 92))
                continue
            full, dis, mins = cell
            col = cell_color(dis)
            d.rounded_rectangle([x, y, x + cw, y + ch], 16, fill=col + (86 if sel else 58,),
                                outline=(232, 199, 102, 255) if sel else col + (170,),
                                width=3 if sel else 2)
            d.text((x + 14, y + 6), str(full), font=font(30, True), fill=CREAM)
            d.text((x + 52, y + 14), f"dis {dis:.0f}/5", font=font(15), fill=(227, 213, 174))
            d.text((x + 52, y + 36), f"{mins} min", font=font(15), fill=(227, 213, 174))
    # side stat cards
    cards = [("DAYS LOGGED", "7"), ("STREAK", "7 days"), ("DISCOMFORT TREND", "-1.83")]
    for i, (lab, val) in enumerate(cards):
        y = 196 + i * 132
        d.rounded_rectangle([832, y, 1152, y + 112], 28, fill=(255, 255, 255, 16),
                            outline=GOLD + (70,))
        d.text((860, y + 18), lab, font=font(17, True), fill=GOLD)
        d.text((860, y + 48), val, font=font(38, True), fill=CREAM)
    d.rounded_rectangle([832, 592, 1152, 704], 28, fill=GOLD + (30,), outline=GOLD + (110,))
    d.text((860, 612), "Self-reported log —", font=font(19, True), fill=CREAM)
    d.text((860, 642), "not a diagnosis.", font=font(19, True), fill=CREAM)
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.85).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=150, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
