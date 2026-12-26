#!/usr/bin/env python3
"""Prepare a lean, static-hostable `dist/` directory for GitHub Pages / WebAssembly."""

from __future__ import annotations

import argparse
import shutil
from pathlib import Path

from PIL import Image

# Only these CC0 glTF models are referenced at runtime by szurpily-app.
USED_CC0_MODELS = ("fern_02", "ceramic_pot")
MAX_WEB_TEX_DIM = 1024


def copy_and_optimize_image(src: Path, dst: Path) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    suffix = src.suffix.lower()
    if suffix not in {".png", ".jpg", ".jpeg"}:
        shutil.copy2(src, dst)
        return

    with Image.open(src) as img:
        w, h = img.size
        needs_resize = max(w, h) > MAX_WEB_TEX_DIM
        if needs_resize:
            scale = MAX_WEB_TEX_DIM / float(max(w, h))
            new_size = (max(1, int(round(w * scale))), max(1, int(round(h * scale))))
            img = img.resize(new_size, Image.Resampling.LANCZOS)

        if suffix in {".jpg", ".jpeg"}:
            if img.mode not in {"RGB", "L"}:
                img = img.convert("RGB")
            img.save(dst, format="JPEG", quality=84, optimize=True)
        else:
            img.save(dst, format="PNG", optimize=True, compress_level=9)


def copy_tree_optimized(src_dir: Path, dst_dir: Path) -> None:
    if not src_dir.exists():
        return
    for item in src_dir.rglob("*"):
        if item.is_dir():
            continue
        rel = item.relative_to(src_dir)
        # Skip raw scratch folders if present
        if "raw" in rel.parts:
            continue
        target = dst_dir / rel
        copy_and_optimize_image(item, target)


def prepare_dist(repo_root: Path, out_dir: Path) -> None:
    out_dir.mkdir(parents=True, exist_ok=True)

    # 1. Static HTML entrypoint + .nojekyll for GitHub Pages
    shutil.copy2(repo_root / "web" / "index.html", out_dir / "index.html")
    (out_dir / ".nojekyll").write_text("", encoding="utf-8")

    assets_src = repo_root / "assets"
    assets_dst = out_dir / "assets"
    if assets_dst.exists():
        shutil.rmtree(assets_dst)

    # 2. Shaders, fonts, and rigged animated animal glTF models (verbatim)
    for sub in ("shaders", "fonts", "models"):
        src = assets_src / sub
        if src.exists():
            shutil.copytree(src, assets_dst / sub)

    # 3. Generated Baltic foliage cards & historical textures (resized max 1024px)
    copy_tree_optimized(assets_src / "generated", assets_dst / "generated")

    # 4. CC0 PBR textures (resized max 1024px matching runtime mipmap cap)
    copy_tree_optimized(assets_src / "cc0" / "textures", assets_dst / "cc0" / "textures")

    # 5. Only runtime-used CC0 glTF models (skip unused multi-MB props)
    for model_name in USED_CC0_MODELS:
        copy_tree_optimized(
            assets_src / "cc0" / "models" / model_name,
            assets_dst / "cc0" / "models" / model_name,
        )

    total_bytes = sum(p.stat().st_size for p in out_dir.rglob("*") if p.is_file())
    print(f"Prepared static web bundle in {out_dir} ({total_bytes / (1024 * 1024):.1f} MB)")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=Path("dist"),
        help="Destination directory for static web files (default: dist)",
    )
    args = parser.parse_args()
    repo_root = Path(__file__).resolve().parent.parent
    prepare_dist(repo_root, args.out_dir.resolve())


if __name__ == "__main__":
    main()
