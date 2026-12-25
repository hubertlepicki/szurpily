#!/usr/bin/env python3
"""Convert white-background AI branch images into halo-free RGBA foliage cards + normal maps.

Performs:
  1. Soft background removal (keying out near-white/low-saturation studio background)
  2. Iterative color dilation into transparent pixels (eliminates white mipmap halos!)
  3. Tangent-space normal map generation from luminance micro-relief
"""

from __future__ import annotations

import os
from pathlib import Path

import numpy as np
from PIL import Image

SPECIES = ["pine", "spruce", "oak", "birch", "alder"]
RAW_DIR = Path("assets/generated/raw")
OUT_DIR = Path("assets/generated/foliage")


def process_card(name: str) -> None:
    candidates = [RAW_DIR / f"{name}_branch.png", RAW_DIR / f"{name}_branch.jpg"]
    src = next((p for p in candidates if p.exists()), None)
    if src is None:
        globbed = sorted(RAW_DIR.glob(f"*{name}*.*"))
        if not globbed:
            raise FileNotFoundError(f"Missing generated branch image for {name}")
        src = globbed[0]

    im = Image.open(src).convert("RGB").resize((512, 512), Image.LANCZOS)
    rgb = np.array(im, dtype=np.float32) / 255.0

    # Background detection: white/near-white OR faint neutral studio drop-shadow (low saturation, high luma)
    max_c = rgb.max(axis=2)
    min_c = rgb.min(axis=2)
    sat = np.where(max_c > 1e-4, (max_c - min_c) / max_c, 0.0)
    luma = 0.2126 * rgb[:, :, 0] + 0.7152 * rgb[:, :, 1] + 0.0722 * rgb[:, :, 2]

    bg_score = np.clip((luma - 0.72) / 0.16, 0.0, 1.0) * np.clip((0.18 - sat) / 0.14, 0.0, 1.0)
    alpha = np.clip(1.0 - bg_score * 1.45, 0.0, 1.0)
    alpha = np.clip((alpha - 0.22) / 0.50, 0.0, 1.0)

    # Color dilation: flood nearest opaque foliage RGB into transparent border pixels
    dilated = rgb.copy()
    mask = alpha > 0.55
    for _ in range(18):
        if np.all(mask):
            break
        acc = np.zeros_like(dilated)
        cnt = np.zeros(mask.shape, dtype=np.float32)
        for dy, dx in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (-1, 1), (1, -1)]:
            shifted_m = np.roll(np.roll(mask, dy, axis=0), dx, axis=1)
            shifted_c = np.roll(np.roll(dilated, dy, axis=0), dx, axis=1)
            acc += shifted_c * shifted_m[:, :, None]
            cnt += shifted_m.astype(np.float32)
        fill = (~mask) & (cnt > 0.5)
        dilated[fill] = acc[fill] / cnt[fill, None]
        mask = mask | fill

    # Slightly deepen overly bright edge pixels so sunlit leaves stay rich in ACES tonemapping
    dilated = np.clip(dilated * np.array([0.88, 0.94, 0.84], dtype=np.float32), 0.0, 1.0)

    rgba = np.zeros((512, 512, 4), dtype=np.uint8)
    rgba[:, :, :3] = np.round(dilated * 255.0).astype(np.uint8)
    rgba[:, :, 3] = np.round(alpha * 255.0).astype(np.uint8)

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    Image.fromarray(rgba).save(OUT_DIR / f"{name}_card.png")

    # Derive subtle leaf normal map
    h = (0.299 * dilated[:, :, 0] + 0.587 * dilated[:, :, 1] + 0.114 * dilated[:, :, 2])
    gx = (np.roll(h, -1, axis=1) - np.roll(h, 1, axis=1)) * 2.2
    gy = (np.roll(h, -1, axis=0) - np.roll(h, 1, axis=0)) * 2.2
    nz = np.ones_like(gx)
    inv = 1.0 / np.sqrt(gx * gx + gy * gy + nz * nz)
    norm = np.stack(
        [(-gx * inv) * 0.5 + 0.5, (-gy * inv) * 0.5 + 0.5, (nz * inv) * 0.5 + 0.5],
        axis=-1,
    )
    Image.fromarray(np.round(norm * 255.0).astype(np.uint8)).save(OUT_DIR / f"{name}_normal.png")
    coverage = float(np.mean(alpha > 0.5)) * 100.0
    print(f"[ok] {name}_card.png (opaque coverage={coverage:.1f}%)")


def main() -> None:
    os.chdir(Path(__file__).resolve().parent.parent)
    for species in SPECIES:
        process_card(species)


if __name__ == "__main__":
    main()
