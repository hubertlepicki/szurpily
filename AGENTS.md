# Szurpiły 1270 AD — Repository Guide

## Domain & Scope (Slice 1)
This repository builds an explorable, archaeologically grounded 3D reconstruction of the Yotvingian (*Jaćwingowie*) hillfort and settlement complex at **Szurpiły** (Suwałki Landscape Park, NE Poland) at its height around **1270 AD** (Marcin Engel's **Phase I**).

Slice 1 covers topography, lakes and the *przekop* canal, Baltic atmosphere and lighting, vegetation, medieval architecture, fortifications, settlements, and walk/free-fly exploration. People, dialogues, audio, and modern-era morphing are out of scope for Slice 1.

## Authoritative Sources
- `references/szurpily-1270-research-and-architecture.md` — landmark coordinates and historical synthesis.
- `references/images/` — Marcin Engel (*Jaćwieskie ośrodki grodowe*) plates (`engel_p162-162.png`, `engel_p170-170.png`, `engel_p171-171.png`, `engel_p173-173.png`), `03_plan_gory_zamkowej.png`, `04_podgrodzie_rekonstrukcja.png`, `izba_pamieci_gora_zamkowa.jpg`.
- `references/gis/gora_zamkowa_hillshade_1024m.png` and `szurpily_dem_meta.json` — Polish Geoportal (GUGiK) 1 m LiDAR reference.
- `chatgpt_story1.md` — historical context on 13th-century Yotvingian economy, society, and material culture.

## Coordinate System (`1 unit = 1 meter`)
All spatial logic uses a single right-handed metric frame aligned to Polish `EPSG:2180`:
- **Origin:** Easting `753012.0`, Northing `714512.0` (`(0, 0)` in world XZ).
- **`+X`:** East (`east_m`, core tile `[-512, +512]`, outer horizon `[-2048, +2048]`).
- **`-Z`:** North (`z = -north_m` in Bevy right-handed Y-up space, so facing North puts West/Lake Kluczysko on the left and East/Lake Szurpiły on the right, matching the real terrain). Domain code always works in `MapPoint { east_m, north_m }` and converts explicitly to Bevy `[x, y, z]`.
- **`+Y`:** Elevation in meters above Lake Szurpiły (`183.34 m` above sea level = `Y = 0.0 m`).

## Architecture & Workspace Layout
- `crates/szurpily-domain` — Pure Rust library (no Bevy dependency) for coordinate conversion, terrain elevation sampling, water basins, canal profile, rampart contours, forest/clearing masks, and settlement placement rules. Every domain rule is developed test-first (TDD).
- `crates/szurpily-app` — Rust + Bevy 0.20 Vulkan application: terrain/water/foliage/architecture renderers, interactive walk/free-fly controls, and headless Vulkan screenshot CLI.
- `assets/manifest.toml` — Reproducible CC0 photoscan manifest (`ambientCG` + `Poly Haven`).
- `assets/generated/` — AI-generated Baltic foliage branch cards and 1270 historical textures.
- `assets/models/props/` — Optional drop-in `.glb` overrides for craft props.

## Hardware & Rendering Guardrails
- Target GPU: AMD Radeon Vega integrated GPU (Vulkan 1.4). Use **rasterized PBR** (Cascaded Shadow Maps, Contact Shadows, SSAO, Bevy Procedural Atmospheric Scattering, ACES Filmic tonemapping, subtle bloom). Do **not** enable raytraced Solari.
- Zero-Blender asset rule: Never use flat solid-colored placeholder boxes or cone/sphere trees. Every surface uses photoscanned or AI-generated PBR textures; every structure uses parametric multi-part timber/stone/thatch geometry seated below sloped ground.

## Verification Gates (Required Before Every PR)
1. `cargo test --workspace` — all domain and integration tests pass.
2. `cargo clippy --workspace --all-targets -- -D warnings` — zero warnings.
3. Headless Vulkan screenshot capture (`cargo run -p szurpily-app -- --capture-all --out-dir qa_output`) succeeds with exit code `0` and zero Vulkan validation/runtime errors.
4. Visually inspect **every** rendered 1280×720 PNG against `references/images/` and check:
   - Zero floating foundations, walls, trees, or props on sloped terrain.
   - No visible repeating texture tiling grid or plastic flat shading.
   - Clean water-to-shore transitions without jagged seams.
   - Organic, terrain-following settlement orientations (no artificial `rotation = 0` grids).
   - No visible square map cutoff at the horizon.
