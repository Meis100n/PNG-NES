#!/usr/bin/env python3
"""Slice a PNGtuber sprite sheet into aligned frames + meta.json.

The sheet is expected to be a grid of frames on a transparent background.
Frames are cropped to their alpha bounding box, then registered against the
first frame (integer translation, alpha-mask IoU) so idle/talk swaps do not
jitter. All frames are written with the same canvas size.

Usage:
    python3 tools/slice_sheet.py sheet.png packs/my-character \
        --cols 3 --rows 2 --name "My Character" \
        --layout neutral_idle,neutral_talk,happy_idle,happy_talk,surprised_idle,surprised_talk
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image


def alpha_bbox(mask: np.ndarray) -> tuple[int, int, int, int] | None:
    ys, xs = np.where(mask)
    if len(xs) == 0:
        return None
    return int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1


def best_shift(ref: np.ndarray, other: np.ndarray, radius: int = 8) -> tuple[int, int]:
    """Integer (dx, dy) that best aligns `other` to `ref` by alpha overlap."""
    refm = ref[:, :, 3] > 32
    othm = other[:, :, 3] > 32
    h = max(ref.shape[0], other.shape[0]) + 2 * radius
    w = max(ref.shape[1], other.shape[1]) + 2 * radius
    best = (-1.0, 0, 0)
    ca = np.zeros((h, w), bool)
    ca[radius : radius + refm.shape[0], radius : radius + refm.shape[1]] = refm
    for dy in range(-radius, radius + 1):
        for dx in range(-radius, radius + 1):
            y0, x0 = radius + dy, radius + dx
            if y0 < 0 or x0 < 0 or y0 + othm.shape[0] > h or x0 + othm.shape[1] > w:
                continue
            cb = np.zeros((h, w), bool)
            cb[y0 : y0 + othm.shape[0], x0 : x0 + othm.shape[1]] = othm
            union = (ca | cb).sum()
            iou = (ca & cb).sum() / union if union else 0.0
            if iou > best[0]:
                best = (float(iou), dx, dy)
    return best[1], best[2]


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("sheet")
    ap.add_argument("out")
    ap.add_argument("--cols", type=int, required=True)
    ap.add_argument("--rows", type=int, required=True)
    ap.add_argument("--name", default="Character")
    ap.add_argument("--layout", required=True, help="comma-separated frame ids, row-major")
    ap.add_argument("--alpha-threshold", type=int, default=16)
    args = ap.parse_args()

    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)

    img = Image.open(args.sheet).convert("RGBA")
    arr = np.array(img)
    alpha = arr[:, :, 3]
    mask = alpha > args.alpha_threshold

    ids = [s.strip() for s in args.layout.split(",")]
    if len(ids) != args.cols * args.rows:
        raise SystemExit(f"layout has {len(ids)} ids, expected {args.cols * args.rows}")

    # Split into grid cells and crop each frame to its alpha bbox.
    frames: dict[str, np.ndarray] = {}
    for r in range(args.rows):
        for c in range(args.cols):
            x0 = round(c * img.width / args.cols)
            x1 = round((c + 1) * img.width / args.cols)
            y0 = round(r * img.height / args.rows)
            y1 = round((r + 1) * img.height / args.rows)
            cell = arr[y0:y1, x0:x1]
            box = alpha_bbox(cell[:, :, 3] > args.alpha_threshold)
            if box is None:
                raise SystemExit(f"empty frame at row {r} col {c}")
            bx0, by0, bx1, by1 = box
            frames[ids[r * args.cols + c]] = cell[by0:by1, bx0:bx1]

    # Register every frame to the first one.
    ref_id = ids[0]
    ref = frames[ref_id]
    shifts: dict[str, tuple[int, int]] = {ref_id: (0, 0)}
    ious: dict[str, float] = {}
    for fid, frame in frames.items():
        if fid == ref_id:
            continue
        dx, dy = best_shift(ref, frame)
        shifts[fid] = (dx, dy)
        # report the achieved overlap for this shift
        refm = ref[:, :, 3] > 32
        othm = frame[:, :, 3] > 32
        pad = 16
        h = max(ref.shape[0], frame.shape[0]) + 2 * pad
        w = max(ref.shape[1], frame.shape[1]) + 2 * pad
        ca = np.zeros((h, w), bool)
        ca[pad : pad + refm.shape[0], pad : pad + refm.shape[1]] = refm
        cb = np.zeros((h, w), bool)
        y0, x0 = pad + dy, pad + dx
        cb[y0 : y0 + othm.shape[0], x0 : x0 + othm.shape[1]] = othm
        ious[fid] = float((ca & cb).sum() / max(1, (ca | cb).sum()))

    # Common canvas: place all frames at the reference origin plus shift.
    pad = 16
    max_w = max(f.shape[1] for f in frames.values())
    max_h = max(f.shape[0] for f in frames.values())
    canvas_w = max_w + 2 * pad
    canvas_h = max_h + 2 * pad
    # shifts can be negative; normalize so nothing is clipped
    min_dx = min(dx for dx, _ in shifts.values())
    min_dy = min(dy for _, dy in shifts.values())
    base_x = pad - min_dx
    base_y = pad - min_dy
    canvas_w = max_w + 2 * pad + abs(min_dx)
    canvas_h = max_h + 2 * pad + abs(min_dy)

    for fid, frame in frames.items():
        canvas = Image.new("RGBA", (canvas_w, canvas_h), (0, 0, 0, 0))
        dx, dy = shifts[fid]
        canvas.alpha_composite(Image.fromarray(frame), (base_x + dx, base_y + dy))
        canvas.save(out / f"{fid}.png", optimize=True)
        print(f"  {fid}.png  {canvas.size[0]}x{canvas.size[1]}  shift=({dx},{dy})  "
              f"iou={ious.get(fid, 1.0):.3f}")

    meta = {
        "format": 1,
        "id": out.name,
        "name": args.name,
        "canvas": {"width": 512, "height": 512, "fit": "contain", "anchor": "bottom-center"},
        "defaultEmotion": "neutral",
        "emotions": {
            "neutral": {
                "name": {"ru": "Нейтральный", "en": "Neutral"},
                "idle": "neutral_idle.png",
                "talk": "neutral_talk.png",
            },
            "happy": {
                "name": {"ru": "Радостный", "en": "Happy"},
                "idle": "happy_idle.png",
                "talk": "happy_talk.png",
            },
            "surprised": {
                "name": {"ru": "Удивлённый", "en": "Surprised"},
                "idle": "surprised_idle.png",
                "talk": "surprised_talk.png",
            },
        },
        "shout": {"enabled": True, "emotion": "surprised", "holdMs": 300},
    }
    (out / "meta.json").write_text(json.dumps(meta, ensure_ascii=False, indent=2) + "\n")
    print(f"wrote {out / 'meta.json'}  canvas={canvas_w}x{canvas_h}")


if __name__ == "__main__":
    main()
