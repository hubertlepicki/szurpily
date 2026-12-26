# Educational Reconstruction of the Yotvingian Settlement in Szurpiły (c. 1270 AD)

**[Play Live in Browser (WebAssembly / WebGL2)](https://hubertlepicki.github.io/szurpily/)**

An interactive, educational 3D reconstruction of the early medieval hillfort and settlement complex of the **Yotvingians (*Jaćwingowie*)** — a West Baltic tribe — at **Szurpiły** (Suwałki Landscape Park, northeastern Poland) around **1270 AD** (Marcin Engel's **Phase I**), built in **Rust + Bevy 0.20** (native Vulkan and WebAssembly/WebGL2).

The topography, fortification layout, defensive canal, settlement zones, and material culture are grounded in published archaeological research, 1 m LiDAR terrain surveys, and medieval chronicles listed below. Where organic timber superstructures or everyday details have not survived archaeologically, minor historically informed approximations are used to form a coherent explorable reconstruction.

*(The earlier Babylon.js browser prototype is archived under git tag `v1-babylon-demo`.)*

## Historical & GIS Grounding

- **Modern Terrain Foundation:** Built directly from Polish Geoportal (GUGiK) 1 m LiDAR DTM (`EPSG:2180`, `NMT GRID1`) with a `1024 m × 1024 m` 1 m core seamlessly stitched to a `4096 m × 4096 m` 4 m outer Suwałki basin (`1 unit = 1 meter`, Lake Szurpiły `183.34 m` ASL = `Y = 0.0 m`).
- **Reconstructed 1270 Complex (~400–500 permanent residents):**
  - **Castle Hill (*Góra Zamkowa*) Fortifications:** Double box-timber (*skrzyniowe*) ramparts with stone-earth glacis and shingled fighting galleries, twin-towered Lower South Gate, Lower SE Gate, asymmetric NE Upper Bastion Gate (Engel, pl. p. 171), stone-paved interior defender's road, upper citadel (*majdan*) garrison halls, central signal watchtower, and Yotvingian shield racks.
  - **Defensive Canal (*Przekop*) & Reconstructed Oak Trestle Bridge:** Water-filled 13th-century defensive channel connecting Lakes Kluczysko and Szurpiły, spanned by a hypothetical/reconstructed arched oak trestle bridge leading to the Lower South Gate (Engel, pl. p. 170).
  - **Market Square & Craft Quarter (Site 4 North, interpretive reconstruction):** 12 varied Baltic linen/reed market stalls, blacksmith's forge, potter's updraft kiln, artisan dwellings, drainage ditches, Lake Kluczysko timber boat jetty with carved oak dugout canoes (*dłubanki*), and curved eastern shore palisade (archaeological debate remains over Site 4's exact Phase I craft/trade intensity; Engel, p. 172).
  - **Lower Settlement (*Podgrodzie*) & Nobleman's Estate (Site 4 South/West):** 22 organically rotated fenced homestead yards + 6 satellite farmsteads around the lakes with `7 m × 6 m` notched-log dwellings on sloped earthen-turf pads and low glacial fieldstone footings, post-built barns, elevated granaries, haystacks, firewood stacks, vegetable plots, and curved timber boardwalks; plus the palisaded Nobleman's Estate.
  - **Eastern Pond Settlement (Site 3b) & Frontier Rampart (Site 12):** 13 log dwellings and 8 outbuildings clustered around the natural glacial kettle pond on Castle Hill's east slope, connected to the Lower SE Gate; linear stone-earth rampart & gatehouse spanning the isthmus between Lake Szurpiły and Lake Jegłówek.
  - **Waterfront & Lakeside Fisheries:** Lake Kluczysko boat landing, Lake Szurpiły East & North fishing piers, wooden A-frame net-drying racks with woven hemp nets and stone sinkers, stone-ringed fish-smoking hearths, and moored/beached dugout canoes.
  - **Living World (1270 AD NPCs & Livestock):** 71 historically dressed inhabitants (blacksmith Gintaras & helper Kęstis inside the smithy, potter, merchants, beekeeper tending hollowed-log hives, 14 wall/watchtower guards, 8 mounted Yotvingian warriors including outer patrols, 14 village children, and 7 fishermen) plus 42 animated livestock & wildlife actors (horses, cattle, sheep, swine, chickens, and waterbirds).
  - **Wider Landscape:** 30 terrain-draped furrowed arable fields (barley, rye, oats & fallow strips), Mosiężysko cremation ground stone settings (Site 8a), Pustelnia wooded peninsula & timber causeway pilings, Lake Jegłówek & eastern ridge watchtowers, and 5-species Baltic mixed forest (Scots pine, Norway spruce, oak, silver birch, black alder).

## Authoritative Sources & Research

- [Project Historical Research & Architecture Brief](references/szurpily-1270-research-and-architecture.md) — synthesis of verified coordinates, hydrology, and 1270 AD material culture.
- **Marcin Engel**, *Jaćwieskie ośrodki grodowe* (State Archaeological Museum in Warsaw / *Państwowe Muzeum Archeologiczne* & University of Warsaw Faculty of Archaeology, Warsaw 2020) — [Publisher catalogue (PMA)](https://wydawnictwopma.pl/serie/) and extracted reference plates: [p. 162](references/images/engel_p162-162.png), [p. 170](references/images/engel_p170-170.png), [p. 171](references/images/engel_p171-171.png), [p. 173](references/images/engel_p173-173.png).
- **Tomasz Żebrowski & Cezary Sobczak** — 3D archaeological visualizations (interpretive reconstructions): [Castle Hill plan](references/images/03_plan_gory_zamkowej.png), [Lower settlement reconstruction](references/images/04_podgrodzie_rekonstrukcja.png), and [Szurpiły Izba Pamięci panorama](references/images/izba_pamieci_gora_zamkowa.jpg).
- **Polish Geoportal (GUGiK)** — modern 1 m LiDAR Digital Terrain Model (`NMT GRID1`, `EPSG:2180`) via [geoportal.gov.pl](https://www.geoportal.gov.pl/) ([1024 m hillshade reference](references/gis/gora_zamkowa_hillshade_1024m.png)).
- **Historical Chronicles & Recent Excavations** — Galician–Volhynian Chronicle (*Kronika halicko-wołyńska*), Peter of Dusburg (*Chronicon terrae Prussiae*, 1326), and recent archaeological work at the Mosiężysko cremation ground (Site 8a).

## Setup & Asset Fetching

Committed GIS LiDAR binaries (`assets/gis/`) and AI-generated Baltic foliage cards / historical textures (`assets/generated/`) are included in the repository. CC0 photoscanned PBR textures and Poly Haven nature/craft glTF models are downloaded reproducibly via [assets/manifest.toml](assets/manifest.toml):

```bash
# Optional: re-fetch Polish Geoportal 1 m LiDAR DTM core + 4 km outer horizon
python3 scripts/fetch_gis.py

# Required once on a fresh clone: fetch CC0 ambientCG & Poly Haven PBR textures/models
python3 scripts/fetch_assets.py
```

## Running & Controls

```bash
# Interactive Vulkan launch (optimized release build recommended)
cargo run --release -p szurpily-app

# Launch in English or at a specific canonical viewpoint (e.g. targowisko-market, canal-bridge)
cargo run --release -p szurpily-app -- --lang en --preset targowisko-market
```

| Input | Action |
|---|---|
| `W` `S` / `↑` `↓` | Move forward / backward (defaults to **Ground Walk** on the market road with solid building/stall/fence/rampart collisions and automatic water floating) |
| `A` `D` | Strafe left / right (FPS movement) |
| `←` `→` | Turn camera left / right |
| `Space` | Jump (Ground Walk / Water) or Ascend (Free-Fly) |
| `Shift` | Sprint |
| Click the 3D view | Capture the mouse for FPS look. `Esc` releases the cursor |
| Left/Right mouse drag / Touch drag | Look around while the cursor is free |
| `F11` | Toggle borderless fullscreen on desktop |
| Drag the on-screen joystick or tap the `Jump` / `Fly` buttons | Mobile/tablet touch steering & actions |
| `F` | Toggle **Ground Walk** / **Free-Fly** |
| `E` / `Ctrl` / `Q` | Ascend / descend (in Free-Fly mode) |
| `M` | Collapse / expand top-right historical minimap |
| `E` / Read board / click a nearby board | Read a sightseeing board. Use `Esc` or Close to leave |
| `L` (or HUD `PL \| EN` button) | Switch interface language between Polish and English |
| `1`–`9`, `0` | Jump to the 10 canonical historical viewpoints |
| `H` | Toggle full HUD overlay |

## WebAssembly (WASM) & GitHub Pages

The live browser build is published automatically to **[https://hubertlepicki.github.io/szurpily/](https://hubertlepicki.github.io/szurpily/)** via [`.github/workflows/deploy-pages.yml`](.github/workflows/deploy-pages.yml) on pushes to `main`:

```bash
# Local WASM build (requires rustup target `wasm32-unknown-unknown` and matching `wasm-bindgen-cli`)
rustup target add wasm32-unknown-unknown
cargo build --profile wasm-release --target wasm32-unknown-unknown -p szurpily-app
wasm-bindgen --no-typescript --target web --out-dir dist --out-name szurpily_app \
  target/wasm32-unknown-unknown/wasm-release/szurpily-app.wasm
python3 scripts/prepare_web_dist.py --out-dir dist

# Serve locally on http://localhost:8000
python3 -m http.server -d dist 8000
```

## Drop-In `.glb` Prop & Character Overrides

- **Props:** Place any metric Y-up `.glb` model at `assets/models/props/<name>.glb` (`dugout_canoe.glb`, `wooden_cart.glb`, `barrel.glb`, `wicker_basket.glb`, `ceramic_pot.glb`, `grain_sack.glb`, `charcoal_heap.glb`). See [assets/models/props/README.md](assets/models/props/README.md).
- **NPC Characters:** Place any metric Y-up `.glb` character model (`+Z` forward, feet at `Y = 0`) at `assets/models/npcs/<role>.glb` (`blacksmith.glb`, `potter.glb`, `merchant.glb`, `noble_elder.glb`, `guard.glb`, `retinue_warrior.glb`, `mounted_warrior.glb`, `villager.glb`, `fisherman_pier.glb`, `fisherman_net.glb`, `fisherman_boat.glb`) to override the built-in articulated character rig with zero code changes. See [assets/models/npcs/README.md](assets/models/npcs/README.md).

## Verification & Headless Visual QA

```bash
# Run all pure-domain and CLI tests (enforces #![deny(warnings)])
cargo test --workspace

# Build optimized release binary
cargo build --release

# Capture all 10 canonical 1280x720 headless Vulkan screenshots
cargo run --release -p szurpily-app -- --capture-all --out-dir qa_output/final
```

## License

Code in this repository is licensed under the [MIT License](LICENSE) — Copyright © 2026 Hubert Łępicki.

Third-party textures and nature/prop models fetched via [assets/manifest.toml](assets/manifest.toml) are CC0 (ambientCG / Poly Haven), and elevation data is derived from open Polish Geoportal (GUGiK) LiDAR datasets.
