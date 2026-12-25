#!/usr/bin/env python3
"""Fetch real Polish Geoportal (GUGiK) 1 m LiDAR DTM tiles for Szurpiły (EPSG:2180).

Outputs:
  assets/gis/szurpily_core_1m.bin    (1025x1025 uint16le, 1024 m x 1024 m at 1 m)
  assets/gis/szurpily_outer_4m.bin   (1025x1025 uint16le, 4096 m x 4096 m at 4 m)
  assets/gis/szurpily_gis_meta.json
"""

import json
import os
import urllib.parse
import urllib.request
from pathlib import Path

import numpy as np
import tifffile

WCS_BASE = (
    "https://mapy.geoportal.gov.pl/wss/service/PZGIK/NMT/GRID1/WCS/"
    "DigitalTerrainModelFormatTIFF"
)
COVERAGE = "DTM_PL-KRON86-NH_TIFF"

ORIGIN_E = 753012.0
ORIGIN_N = 714512.0
CORE_SIZE_M = 1024.0
OUTER_SIZE_M = 4096.0
GRID_SAMPLES = 1025

RAW_DIR = Path("assets/gis/raw")
OUT_DIR = Path("assets/gis")


def fetch_wcs_geotiff(
    e_min: float, n_min: float, e_max: float, n_max: float, width: int, height: int, dest: Path
) -> np.ndarray:
    if not dest.exists() or dest.stat().st_size < 1024:
        params = {
            "SERVICE": "WCS",
            "VERSION": "1.0.0",
            "REQUEST": "GetCoverage",
            "COVERAGE": COVERAGE,
            "CRS": "EPSG:2180",
            "BBOX": f"{e_min},{n_min},{e_max},{n_max}",
            "WIDTH": str(width),
            "HEIGHT": str(height),
            "FORMAT": "GeoTIFF",
        }
        url = f"{WCS_BASE}?{urllib.parse.urlencode(params)}"
        print(f"Downloading {dest.name} ({width}x{height}) from GUGiK WCS...")
        req = urllib.request.Request(url, headers={"User-Agent": "szurpily-1270/2.0"})
        with urllib.request.urlopen(req, timeout=120) as resp:
            data = resp.read()
        if data[:2] not in (b"II", b"MM"):
            preview = data[:400].decode("utf-8", errors="replace")
            raise RuntimeError(f"GUGiK WCS did not return a GeoTIFF: {preview}")
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(data)

    arr = tifffile.imread(dest).astype(np.float64)
    if arr.ndim == 3:
        arr = arr[:, :, 0]
    # Replace nodata / out-of-range values with nearest valid median
    valid = np.isfinite(arr) & (arr > 50.0) & (arr < 500.0)
    if not np.all(valid):
        fill = float(np.median(arr[valid]))
        arr = np.where(valid, arr, fill)
    return arr


def encode_uint16(arr: np.ndarray, min_elev: float, max_elev: float, out_path: Path) -> None:
    norm = np.clip((arr - min_elev) / (max_elev - min_elev), 0.0, 1.0)
    quantized = np.round(norm * 65535.0).astype("<u2")
    out_path.parent.mkdir(parents=True, exist_ok=True)
    quantized.tofile(out_path)


def main() -> None:
    RAW_DIR.mkdir(parents=True, exist_ok=True)
    OUT_DIR.mkdir(parents=True, exist_ok=True)

    core_half = CORE_SIZE_M / 2.0
    outer_half = OUTER_SIZE_M / 2.0

    core = fetch_wcs_geotiff(
        ORIGIN_E - core_half,
        ORIGIN_N - core_half,
        ORIGIN_E + core_half,
        ORIGIN_N + core_half,
        GRID_SAMPLES,
        GRID_SAMPLES,
        RAW_DIR / "szurpily_core_1m.tif",
    )

    outer = fetch_wcs_geotiff(
        ORIGIN_E - outer_half,
        ORIGIN_N - outer_half,
        ORIGIN_E + outer_half,
        ORIGIN_N + outer_half,
        GRID_SAMPLES,
        GRID_SAMPLES,
        RAW_DIR / "szurpily_outer_4m.tif",
    )

    real_min = float(min(core.min(), outer.min()))
    real_max = float(max(core.max(), outer.max()))
    min_elev = float(np.floor(real_min - 2.0))
    max_elev = float(np.ceil(real_max + 2.0))

    encode_uint16(core, min_elev, max_elev, OUT_DIR / "szurpily_core_1m.bin")
    encode_uint16(outer, min_elev, max_elev, OUT_DIR / "szurpily_outer_4m.bin")

    meta = {
        "source": "Polish Geoportal (GUGiK) NMT GRID1 1m LiDAR WCS (DTM_PL-KRON86-NH_TIFF)",
        "crs": "EPSG:2180",
        "origin_easting": ORIGIN_E,
        "origin_northing": ORIGIN_N,
        "base_water_elev_m": 183.34,
        "min_elev_m": min_elev,
        "max_elev_m": max_elev,
        "core": {
            "file": "szurpily_core_1m.bin",
            "world_size_m": CORE_SIZE_M,
            "grid_size": GRID_SAMPLES,
            "meters_per_cell": CORE_SIZE_M / (GRID_SAMPLES - 1),
            "real_min_elev_m": round(float(core.min()), 3),
            "real_max_elev_m": round(float(core.max()), 3),
        },
        "outer": {
            "file": "szurpily_outer_4m.bin",
            "world_size_m": OUTER_SIZE_M,
            "grid_size": GRID_SAMPLES,
            "meters_per_cell": OUTER_SIZE_M / (GRID_SAMPLES - 1),
            "real_min_elev_m": round(float(outer.min()), 3),
            "real_max_elev_m": round(float(outer.max()), 3),
        },
    }
    (OUT_DIR / "szurpily_gis_meta.json").write_text(json.dumps(meta, indent=2) + "\n")
    print("Saved GIS assets cleanly:")
    print(json.dumps(meta, indent=2))


if __name__ == "__main__":
    os.chdir(Path(__file__).resolve().parent.parent)
    main()
