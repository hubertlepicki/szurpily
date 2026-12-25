# Szurpiły · 1270 AD (v2 — Rust + Bevy Vulkan)

Archaeologically grounded 3D reconstruction of the Yotvingian (*Jaćwingowie*) hillfort and settlement complex at **Szurpiły** (Suwałki Landscape Park, NE Poland) around **1270 AD** (Marcin Engel's Phase I), built in Rust + Bevy 0.20 on Vulkan.

*(The earlier Babylon.js browser prototype is archived under git tag `v1-babylon-demo`.)*

## Workspace Layout

- `crates/szurpily-domain` — Pure Rust library for metric `EPSG:2180` coordinates, terrain sampling, water basins, fortifications, and settlement layout rules.
- `crates/szurpily-app` — Bevy 0.20 Vulkan renderer, interactive walk/free-fly explorer, and headless Vulkan screenshot CLI.
- `references/` & `chatgpt_story1.md` — Authoritative Polish Geoportal (GUGiK) LiDAR GIS references, Marcin Engel / Tomasz Żebrowski / Cezary Sobczak plates, and historical synthesis.

## Commands

```bash
# Run domain and CLI unit tests
cargo test --workspace

# Strict lint check
cargo clippy --workspace --all-targets -- -D warnings

# Interactive Vulkan launch (WASD move, Shift sprint, click-drag look, F toggle walk/fly, 1-9/0 camera presets)
cargo run -p szurpily-app

# Headless Vulkan screenshot capture (single preset or all 10 canonical viewpoints)
cargo run -p szurpily-app -- --capture-preset skeleton --out qa_output/skeleton.png
cargo run -p szurpily-app -- --capture-all --out-dir qa_output
```
