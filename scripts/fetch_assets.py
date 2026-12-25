#!/usr/bin/env python3
"""Download and normalize CC0 photoscanned PBR textures & nature GLTF models from assets/manifest.toml.

Every texture set is normalized under assets/cc0/textures/<name>/ as:
  color.jpg  (sRGB albedo)
  normal.png (tangent-space OpenGL normal map, linear)
  arm.png    (R=Ambient Occlusion, G=Roughness, B=Metallic=0 — glTF/Bevy native layout)
"""

from __future__ import annotations

import io
import json
import os
import re
import urllib.request
import zipfile
from pathlib import Path

import numpy as np
from PIL import Image

UA = "szurpily-1270/2.0 (CC0 asset fetcher)"
OUT_TEX = Path("assets/cc0/textures")
OUT_MOD = Path("assets/cc0/models")


def http_get(url: str, timeout: int = 60) -> bytes:
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        return resp.read()


def parse_manifest(path: Path) -> tuple[dict, dict]:
    textures, models = {}, {}
    section = None
    for raw in path.read_text().splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        m = re.match(r"^\[(textures|models)\.([a-zA-Z0-9_]+)\]$", line)
        if m:
            kind, name = m.group(1), m.group(2)
            target = textures if kind == "textures" else models
            target[name] = {}
            section = target[name]
            continue
        if "=" in line and section is not None:
            k, v = [p.strip() for p in line.split("=", 1)]
            section[k] = v.strip('"').strip("'")
    return textures, models


def pack_arm(ao_img: Image.Image | None, rough_img: Image.Image | None, size: tuple[int, int]) -> Image.Image:
    if ao_img is not None:
        ao = np.array(ao_img.convert("L").resize(size, Image.BILINEAR), dtype=np.uint8)
    else:
        ao = np.full((size[1], size[0]), 255, dtype=np.uint8)
    if rough_img is not None:
        rough = np.array(rough_img.convert("L").resize(size, Image.BILINEAR), dtype=np.uint8)
    else:
        rough = np.full((size[1], size[0]), 215, dtype=np.uint8)
    metal = np.zeros_like(rough)
    return Image.fromarray(np.stack([ao, rough, metal], axis=-1), mode="RGB")


def fetch_ambientcg_texture(name: str, asset_id: str, resolution: str) -> None:
    dest = OUT_TEX / name
    if (dest / "color.jpg").exists() and (dest / "normal.png").exists() and (dest / "arm.png").exists():
        print(f"[skip] texture {name} (ambientCG {asset_id})")
        return

    meta = json.loads(
        http_get(
            f"https://ambientcg.com/api/v2/full_json?id={asset_id}&include=downloadData"
        ).decode("utf-8")
    )
    assets = meta.get("foundAssets", [])
    if not assets:
        raise RuntimeError(f"ambientCG asset not found: {asset_id}")

    dl_url = None
    for folder in assets[0].get("downloadFolders", {}).values():
        for cat in folder.get("downloadFiletypeCategories", {}).values():
            for dl in cat.get("downloads", []):
                attr = dl.get("attribute", "")
                if attr == f"{resolution}-JPG" or attr == f"{resolution}-PNG":
                    dl_url = dl["downloadLink"]
                    if attr == f"{resolution}-JPG":
                        break
    if not dl_url:
        raise RuntimeError(f"No {resolution} download found for ambientCG {asset_id}")

    print(f"[fetch] texture {name} <- ambientCG {asset_id} ({resolution})")
    raw_zip = http_get(dl_url, timeout=120)
    dest.mkdir(parents=True, exist_ok=True)

    color_im = normal_im = rough_im = ao_im = None
    with zipfile.ZipFile(io.BytesIO(raw_zip)) as zf:
        for member in zf.namelist():
            low = member.lower()
            if not (low.endswith(".jpg") or low.endswith(".png")):
                continue
            if "_color" in low:
                color_im = Image.open(io.BytesIO(zf.read(member))).convert("RGB")
            elif "_normalgl" in low:
                normal_im = Image.open(io.BytesIO(zf.read(member))).convert("RGB")
            elif "_roughness" in low:
                rough_im = Image.open(io.BytesIO(zf.read(member)))
            elif "_ambientocclusion" in low:
                ao_im = Image.open(io.BytesIO(zf.read(member)))

    if color_im is None or normal_im is None:
        raise RuntimeError(f"ambientCG {asset_id} missing Color or NormalGL map")

    size = color_im.size
    color_im.save(dest / "color.jpg", quality=92)
    normal_im.resize(size, Image.BILINEAR).save(dest / "normal.png")
    pack_arm(ao_im, rough_im, size).save(dest / "arm.png")


def pick_ph_url(entry: dict, res: str) -> str | None:
    if not isinstance(entry, dict):
        return None
    node = entry.get(res) or entry.get("2k") or entry.get("1k")
    if not isinstance(node, dict):
        return None
    for fmt in ("jpg", "png"):
        if fmt in node and "url" in node[fmt]:
            return node[fmt]["url"]
    return None


def fetch_polyhaven_texture(name: str, asset_id: str, resolution: str) -> None:
    dest = OUT_TEX / name
    if (dest / "color.jpg").exists() and (dest / "normal.png").exists() and (dest / "arm.png").exists():
        print(f"[skip] texture {name} (Poly Haven {asset_id})")
        return

    files = json.loads(http_get(f"https://api.polyhaven.com/files/{asset_id}").decode("utf-8"))
    color_url = pick_ph_url(files.get("Diffuse") or files.get("col1") or {}, resolution)
    normal_url = pick_ph_url(files.get("nor_gl") or {}, resolution)
    arm_url = pick_ph_url(files.get("arm") or {}, resolution)
    rough_url = pick_ph_url(files.get("Rough") or {}, resolution)
    ao_url = pick_ph_url(files.get("AO") or {}, resolution)

    if not color_url or not normal_url:
        raise RuntimeError(f"Poly Haven texture {asset_id} missing Diffuse/nor_gl")

    print(f"[fetch] texture {name} <- Poly Haven {asset_id} ({resolution})")
    dest.mkdir(parents=True, exist_ok=True)

    color_im = Image.open(io.BytesIO(http_get(color_url))).convert("RGB")
    normal_im = Image.open(io.BytesIO(http_get(normal_url))).convert("RGB")
    size = color_im.size
    color_im.save(dest / "color.jpg", quality=92)
    normal_im.resize(size, Image.BILINEAR).save(dest / "normal.png")

    if arm_url:
        arm_im = Image.open(io.BytesIO(http_get(arm_url))).convert("RGB").resize(size, Image.BILINEAR)
        arm_im.save(dest / "arm.png")
    else:
        rough_im = Image.open(io.BytesIO(http_get(rough_url))) if rough_url else None
        ao_im = Image.open(io.BytesIO(http_get(ao_url))) if ao_url else None
        pack_arm(ao_im, rough_im, size).save(dest / "arm.png")


def fetch_polyhaven_model(name: str, asset_id: str, resolution: str) -> None:
    dest = OUT_MOD / name
    gltf_out = dest / f"{name}.gltf"
    if gltf_out.exists():
        print(f"[skip] model {name} (Poly Haven {asset_id})")
        return

    files = json.loads(http_get(f"https://api.polyhaven.com/files/{asset_id}").decode("utf-8"))
    gltf_root = files.get("gltf", {})
    node = gltf_root.get(resolution) or gltf_root.get("2k") or gltf_root.get("1k")
    if not node or "gltf" not in node:
        raise RuntimeError(f"Poly Haven model {asset_id} has no glTF at {resolution}")

    entry = node["gltf"]
    print(f"[fetch] model {name} <- Poly Haven {asset_id} ({resolution})")
    dest.mkdir(parents=True, exist_ok=True)
    gltf_out.write_bytes(http_get(entry["url"], timeout=120))

    for rel_path, info in entry.get("include", {}).items():
        inc_dest = dest / rel_path
        inc_dest.parent.mkdir(parents=True, exist_ok=True)
        inc_dest.write_bytes(http_get(info["url"], timeout=120))


def main() -> None:
    os.chdir(Path(__file__).resolve().parent.parent)
    textures, models = parse_manifest(Path("assets/manifest.toml"))
    for name, spec in textures.items():
        if spec["provider"] == "ambientcg":
            fetch_ambientcg_texture(name, spec["id"], spec["resolution"])
        elif spec["provider"] == "polyhaven":
            fetch_polyhaven_texture(name, spec["id"], spec["resolution"])
        else:
            raise ValueError(f"Unknown provider: {spec['provider']}")

    for name, spec in models.items():
        if spec["provider"] == "polyhaven":
            fetch_polyhaven_model(name, spec["id"], spec["resolution"])
        else:
            raise ValueError(f"Unknown model provider: {spec['provider']}")

    print(f"Done: {len(textures)} PBR texture sets and {len(models)} CC0 3D models ready.")


if __name__ == "__main__":
    main()
