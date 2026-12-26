# Szurpiły · 1270 AD (Rust + Bevy Vulkan)

An archaeologically grounded, explorable 3D reconstruction of the Yotvingian (*Jaćwingowie*) hillfort and settlement complex at **Szurpiły** (Suwałki Landscape Park, NE Poland) around **1270 AD** (Marcin Engel's **Phase I**), built in **Rust + Bevy 0.20 (Vulkan)**.

*(The earlier Babylon.js browser prototype is archived under git tag `v1-babylon-demo`.)*

## Historical & GIS Grounding

- **Real Topography:** Built directly from Polish Geoportal (GUGiK) 1 m LiDAR DTM (`EPSG:2180`, `NMT GRID1`) with a `1024 m × 1024 m` 1 m core seamlessly stitched to a `4096 m × 4096 m` 4 m outer Suwałki basin (`1 unit = 1 meter`, Lake Szurpiły `183.34 m` ASL = `Y = 0.0 m`).
- **Reconstructed 1270 Complex (~400–500 permanent residents):**
  - **Góra Zamkowa Hillfort:** Double box-timber (*skrzyniowe*) ramparts with stone-earth glacis and shingled fighting galleries, twin-towered Lower South Gate, Lower SE Gate, asymmetric NE Upper Bastion Gate (Engel p. 171), stone-paved interior defender's road, *majdan* garrison halls, central signal watchtower, and Yotvingian shield racks.
  - **Przekop Canal & Oak Trestle Bridge:** Water-filled 1270 defensive channel connecting Lakes Kluczysko and Szurpiły, crossed by an arched oak trestle bridge.
  - **Targowisko Market & Craft Quarter (Site 4 North):** 12 varied Baltic linen/reed market stalls, blacksmith's forge, potter's updraft kiln, artisan dwellings, drainage ditches (*rynsztoki*), timber boat jetty on Lake Kluczysko with carved oak dugout canoes (*dłubanki*), and curved eastern shore palisade.
  - **Podgrodzie & Noble *Zagroda* (Site 4 South/West):** 22 organically rotated fenced homestead yards + 6 satellite farmsteads around the lakes with `7 m × 6 m` notched-log dwellings on sloped earthen-turf pads and low glacial fieldstone/corner boulder *podwalina* footings, post-built barns, elevated granaries, haystacks, firewood stacks, vegetable plots, and curved timber boardwalks; plus the palisaded Noble *Zagroda* (`11 m × 7 m` chief's hall).
  - **Site 3b & Site 12:** 13 log dwellings and 8 outbuildings clustered around the natural glacial retention pond on Góra Zamkowa's east slope with a water-drawing deck and track to the Lower SE Gate; Site 12 eastern stone-earth rampart & gatehouse spanning between Lake Szurpiły and Lake Jegłówek.
  - **Waterfront & Lakeside Fisheries:** Expanded Lake Kluczysko T-head boat landing, Lake Szurpiły East Fishing Pier below Podgrodzie, Lake Szurpiły North Fishing Pier below Site 3b, wooden A-frame net-drying racks (*kozły*) with woven hemp nets and stone sinkers, stone-ringed fish-smoking hearths, and moored/beached oak dugout canoes (*dłubanki*).
  - **Living World (1270 AD NPCs, Wall Guards, Cavalry, Children, Fishermen, Beekeeper & Livestock):** 71 historically dressed NPCs running continuous daily routines across Targowisko (blacksmith Gintaras, potter Jurgis, Yotvingian/Mazovian/Ruthenian merchants, shoppers), Podgrodzie & Noble *Zagroda* (Elder Vykintas, Dobrawa, **beekeeper Žygimantas** tending 10 hollowed-log beehives, villagers), Góra Zamkowa & Site 12 (**14 elevated wall & watchtower guards** manning the lower/upper rampart fighting galleries, Site 12 rampart, and Majdan / Lake Jegłówek / Eastern Ridge watchtowers, plus gate and bridge sentries), **8 mounted Yotvingian warriors** riding rigged CC0 warhorses (including 4 patrolling outside the walls), **14 village children** playing tag and helping with chores, and **7 fishermen** (pier anglers, shore net-menders, and boatmen paddling dugouts on both lakes). Every NPC carries a dialogue-ready `DialogueReadyNpc` component (`id`, `display_name`, `role`, `faction`, `district`, `topic_id`, `interaction_radius_m`) prepared for future conversation UI. Pastures, yards, and lakes are populated by 42 animated 1270 livestock & wildlife actors (rigged CC0 horses and horned cattle/bulls, sculpted woolly sheep flocks, woodland swine, pecking chickens, and gliding lakeside waterbirds).
  - **Wider Landscape:** 30 terrain-draped furrowed arable grain fields (barley, rye, oats & ploughed three-field fallow strips) with harvested stooks, Yotvingian log-hive apiaries, Mosiężysko cremation stone settings (Site 8a), Pustelnia peninsula & timber causeway pilings, Lake Jegłówek & eastern ridge watchtowers, and 5-species Baltic mixed forest (Scots pine, Norway spruce, oak, silver birch, black alder).

## Setup & Asset Fetching

Committed GIS LiDAR binaries (`assets/gis/`) and AI-generated Baltic foliage cards / historical textures (`assets/generated/`) are included in the repository. CC0 photoscanned PBR textures and Poly Haven nature/craft glTF models are downloaded reproducibly via `assets/manifest.toml`:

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

# Launch directly at a specific canonical viewpoint (e.g. targowisko-market, canal-bridge, waterfront-pier)
cargo run --release -p szurpily-app -- --preset targowisko-market
```

| Input | Action |
|---|---|
| `W` `A` `S` `D` / Arrow keys | Move (defaults to **Ground Walk** on the Targowisko market road with solid building/stall/fence/rampart collisions and automatic water floating on lakes/canal) |
| `Space` | Jump (in Ground Walk / Floating on Water) or Ascend (in Free-Fly) |
| `Shift` | Sprint |
| Left/Right mouse drag | Look around |
| `F` | Toggle **Ground Walk** / **Free-Fly** |
| `E` / `Ctrl` / `Q` | Ascend / descend (in Free-Fly mode) |
| `1`–`9`, `0` | Jump to the 10 canonical historical viewpoints |
| `H` | Toggle minimal district/FPS/controls HUD overlay |

## WebAssembly (WASM) & GitHub Pages

The repository builds a browser-playable WebAssembly + WebGL2 static site deployed automatically to GitHub Pages via [`.github/workflows/deploy-pages.yml`](.github/workflows/deploy-pages.yml) on every push to `main`:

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
cargo run -p szurpily-app -- --capture-all --out-dir qa_output/final
```

## Authoritative Sources

- `references/szurpily-1270-research-and-architecture.md` & `chatgpt_story1.md`
- **Marcin Engel**, *Jaćwieskie ośrodki grodowe w IX–XIII wieku* (`references/images/engel_p*.png`)
- **Tomasz Żebrowski & Cezary Sobczak** 3D archaeological visualizations (`references/images/03_plan_gory_zamkowej.png`, `04_podgrodzie_rekonstrukcja.png`, `izba_pamieci_gora_zamkowa.jpg`)
- **Polish Geoportal (GUGiK)** 1 m LiDAR DTM (`NMT GRID1`, `EPSG:2180`)
