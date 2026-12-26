# Szurpiły 1270 AD — Historical Research & Technical Architecture Brief

## 1. Historical & Archaeological Grounding (c. 1270 AD)

This interactive 3D reconstruction depicts the Yotvingian (*Jaćwingowie* / Sudovian) hillfort and settlement complex at **Szurpiły** (Suwałki Landscape Park, NE Poland) around **1270 AD** — at the peak of its fortification and trade prosperity, just over a decade before the political fall of independent Yotvingia (1283).

### Primary Sources Used
- Historical synthesis based on the Galician–Volhynian Chronicle, Peter of Dusburg (*Chronicon terrae Prussiae*, 1326), Marcin Engel's excavations, and 2026 Mosiężysko findings.
- **Marcin Engel**, *Jaćwieskie ośrodki grodowe* (State Archaeological Museum in Warsaw & University of Warsaw Faculty of Archaeology, Warsaw 2020), plates extracted to `references/images/engel_p162-162.png`, `engel_p170-170.png`, `engel_p171-171.png`, `engel_p173-173.png`.
- **Tomasz Żebrowski & Cezary Sobczak** 3D archaeological visualizations (`references/images/04_podgrodzie_rekonstrukcja.png`, `03_plan_gory_zamkowej.png`, `izba_pamieci_gora_zamkowa.jpg`).
- **Polish Geoportal (GUGiK) 1m LiDAR DTM & Aerial Orthophoto** (`references/gis/`): real elevation data for `EPSG:2180` box `N=[714000, 715024], E=[752500, 753524]`.

### Key Historical Facts to Reflect Visually & Narratively
- **Political context (1270)**: Independent Yotvingian *włości* (territorial communities) led by wealthy nobles (*Skomand*, *Kantegerd*, *Skurdo*, *Stejkint*, *Komat*, *Jedet*). Around 1270, Skomand leads a major raid into Chełmno Land against the Teutonic Order during the late stages of the Great Prussian Uprising. Relations with Mazovia and Halych-Volhynia alternate between raids, truces, and border trade.
- **Economy & Trade**: Prosperous grain agriculture (barley, wheat, rye, oats, millet), livestock (cattle, sheep, goats, pigs, prized horses), forest wealth (beaver & marten pelts, honey, beeswax prized by Christian churches, Baltic amber), weighed silver (*hack-silver* — no native Yotvingian coinage), and captives/servants brought from Mazovian and Ruthenian raids.
- **Material Culture & Dress**: Wool and linen tunics, leather shoes, bronze/copper-alloy/silver penannular brooches (horseshoe fibulae), twisted neck rings (*Totenkrone* / torcs), belts with iron knives, wheel-thrown wave-decorated pottery (closely related to eastern Mazovian/Podlasie wares), blacksmithing (axes, spearheads, horse gear, farming tools).
- **Warfare & Defenses**: Light cavalry and dismounted spearmen armed with spears, light javelins, bearded axes, round wooden shields, bows; wealthier nobles/retinue with swords, conical helmets, and mail hauberks.
- **Beliefs**: Reverence for sun, thunder, sacred groves/waters, divination before raids, and the distinctive Mosiężysko cremation ritual ("cemetery without graves": intentionally bent/cut bronze ornaments and cremated remains scattered on the ground with stones).

---

## 2. Real Topography & Coordinate System (`1 unit = 1 meter`)

All world positions use a unified 1024m × 1024m metric coordinate space derived directly from Polish Geoportal 1m LiDAR DTM (`EPSG:2180`, `N=[714000, 715024], E=[752500, 753524]`):

- **World X (East)**: `col_1024 - 512` (`-512m` West to `+512m` East)
- **World Z (North)**: `512 - row_1024` (`-512m` South to `+512m` North)
- **World Y (Up)**: `elevation_m - 183.34` (Lake Szurpiły surface = `Y = 0.0m`; Góra Zamkowa summit peak = `Y = +47.5m`)

### Verified Landmark Coordinates (from real LiDAR `gora_zamkowa_dtm_1024m.tif`)

| Landmark | World `(X, Z)` | Real Elev | World `Y` | Archaeological Role |
|---|---:|---:|---:|---|
| **Góra Zamkowa Summit (*Majdan*)** | `(+23, +230)` | `227.8–230.9m` | `+44.4–47.5m` | Upper fortified bailey (~200m perimeter oval) |
| **Upper Rampart NE Asymmetric Gate** | `(+48, +247)` | `227.6m` | `+44.3m` | Asymmetric gate — taller northern bastion/tower |
| **Lower Rampart South Gate** | `(-22, +116)` | `201.3m` | `+17.9m` | Monumental gatehouse tower facing canal bridge |
| **Lower Rampart SE Gate** | `(+90, +160)` | `201.6m` | `+18.2m` | Approach from eastern settlement (Site 3b) |
| **Lower Rampart West Curve** | `(-60, +237)` | `199.3m` | `+16.0m` | Stone-paved defender's road along rampart |
| **Canal (*Przekop*) Crossing** | `(-42, +94)` | `187.3–190.0m` | `+4.0–6.7m` | Water-filled defensive trench in 1270 (carved to `Y ≈ -0.6m` beneath bridge) |
| **South Bridgehead** | `(-52, +82)` | `189.0m` | `+5.7m` | Southern ramp of timber trestle bridge |
| **Targowisko Market Square (Spawn)** | `(-104, -13)` | `203.8m` | `+20.5m` | Bustling trade plaza & craft quarter (Site 4) |
| **Targowisko Outer Rampart (East)** | `(-50, -18)` | `195.9m` | `+12.5m` | Curved earth bank & timber palisade guarding east shore |
| **Podgrodzie Central Homesteads** | `(-127, -78)` | `198.8m` | `+15.5m` | Rows of 7×6m horizontal-log houses & livestock yards |
| **Podgrodzie Noble *Zagroda*** | `(-162, -28)` | `199.7m` | `+16.3m` | Larger fenced chief/elder homestead west of market |
| **Lake Szurpiły / Czarne** | `(+108, +32)` | `183.34m` | `0.0m` | Main southeastern & southern glacial lake |
| **Lake Kluczysko** | `(-162, +122)` | `186.65m` | `+3.31m` | Western dark kettle lake |
| **Lake Jegłówek** | `(+68, +462)` | `185.28m` | `+1.94m` | Northern lake with watchtower island |
| **Lake Tchliczysko** | `(-292, +482)` | `186.70m` | `+3.36m` | Northwestern small lake |

---

## 3. Architectural Specifications (Engel & Żebrowski)

1. **Podgrodzie & Targowisko Houses**:
   - Dimensions: ~`7m × 6m` horizontal notched-log construction resting on low fieldstone foundation courses (`0.35m` stone plinth), clay-daubed chinking between weathered pine logs.
   - Roofs: Steep pitched thatched roofs held down by paired crossed wooden ridge-poles (*koźliny* / wind-poles), smoke vents near gables; secondary post-built barns/outbuildings (`4.5m × 3.5m`) with weathered plank/shingle roofs.
   - Infrastructure: Raised timber plank boardwalks connecting homestead yards and leading north to the canal bridge; split-rail wooden fences enclosing livestock yards (cattle, horses, chickens, haystacks, stacked firewood).
2. **Canal & Timber Trestle Bridge**:
   - Heavy vertical oak pilings driven into the canal bed, diagonal cross-bracing, arched/trestled longitudinal stringers, and a walkable `4.2m`-wide plank bridge deck spanning ~`38m` from South Bridgehead `(-54, +78)` to the Lower Rampart South Gate approach `(-24, +113)`.
3. **Góra Zamkowa Double Ramparts**:
   - **Lower Rampart**: Timber-crib (box) wall packed with earth & fieldstone facing (`~3.5m` bank + `~2.2m` covered timber parapet gallery), encircling the mid-slope (`radius ~75–105m` matching the LiDAR ring), with a `3.5m`-wide stone-paved defender's road along the interior and monumental timber gatehouse towers at South `(-22, +116)` and SE `(+90, +160)`.
   - **Upper Rampart**: ~200m oval perimeter crowning the summit plateau around `(+23, +230)`, taller northern earth-and-timber wall, **asymmetric northeast gate** at `(+48, +247)` with taller north flank tower, and upper bailey (*majdan*) containing two log halls, central watchtower/beacon, weapon racks, and shields.

---

## 4. Living World: NPC Cast & 1270 Dialogues (English)

Every NPC has distinct cultural silhouettes/colors, grounded daily animations (walking, smithing, weighing silver, carrying buckets/wood, patrolling with spears), brief ambient barks, and 2–3 choice English dialogues:

1. **Tautvydas** — *Yotvingian Fur & Beeswax Trader* (Targowisko Market): trades beaver/marten pelts and beeswax cakes; remarks on Christian churches buying pagan Yotvingian wax for candles.
2. **Mściwój of Płock** — *Mazovian Merchant* (Targowisko Market): brings salt, ironware, and cloth under a fragile border truce; weighs hack-silver cautiously.
3. **Danylo of Brest** — *Ruthenian Merchant* (Targowisko Market): traveled north from Volhynia with glassware, spindle whorls, and Baltic amber swaps; mentions Prince Vladimir and memories of Daniel's winter campaigns.
4. **Gintaras** — *Yotvingian Blacksmith* (Targowisko Smithy): hammering spearheads and horse bits; speaks of Skomand's 1270 Chełmno raid and the rising demand for weapons.
5. **Dobrawa** — *Mazovian Captive Laborer* (Podgrodzie / Market water & chores): taken in a border raid years ago; speaks quietly about tending cattle and grain stores, guarding her words near armed locals.
6. **Vykintas the Elder** — *Podgrodzie Noble Homestead Head* (Noble *Zagroda*): speaks of the *włość* assembly, the prosperity of Szurpiły's granaries, and ancestral cremation rites beside Mosiężysko pond.
7. **Kęstutis** — *Bridge & Lower Gate Sentry* (South Gate): spear and round shield; explains the canal, the stone-paved defender's road, and winter ice stakes set across frozen lakes.
8. **Skirgaila** — *Hillfort Retinue Warrior* (Góra Zamkowa *Majdan*): conical helmet, mail hauberk, sword/spear; looks west toward the Teutonic Knights and speaks of holding the summit if winter armies march north.

---

## 5. Technical Architecture (Babylon.js + Vite + TypeScript)

```text
src/
  main.ts                     # App bootstrap, URL ?scene= QA hooks, render loop
  world/
    terrainSampler.ts         # Pure TS lossless uint16 DEM sampler, water & zone queries (unit-tested)
    szurpilyLayout.ts         # Canonical metric coordinates for zones, paths, gates, buildings, NPCs
    terrainBuilder.ts         # 1024m mesh, 4 lakes + 1270 canal water, orthophoto↔PBR morph shader
    atmosphereBuilder.ts      # Golden-hour sun, shadows, sky dome, fog, DefaultRenderingPipeline
    morphController.ts        # 2026 modern forest canopy + bird's-eye → 1270 cinematic morph & toggle
    pbrTextures.ts            # Procedural canvas PBR texture generator (albedo + normal + roughness)
    settlementBuilder.ts      # Targowisko market stalls, smithy, Podgrodzie 7×6m log houses, yards, palisade
    hillfortBuilder.ts        # Canal timber bridge, double box-ramparts, stone road, asymmetric gates, majdan
    npcSystem.ts              # Articulated procedural characters, attire/gear variants, routines & animations
    dialogueData.ts           # Historically grounded 1270 English dialogues & ambient barks (unit-tested)
    ambientAudio.ts           # Procedural Web Audio soundscape (wind, birds, market, forge, fire)
  player/
    explorationController.ts  # First-person WASD/sprint/mouse-look, terrain/bridge height & colliders
  ui/
    hud.ts                    # Minimal English HUD: intro overlay, zone indicator, historical notes, morph toggle
    dialogueUi.ts             # Proximity prompt ('E') + clean medieval dialogue panel
tests/                        # Vitest unit tests (terrain, layout, morph state, collision, dialogue)
scripts/
  capture-screenshots.mjs     # Headless Playwright Chromium visual QA & console/WebGL error verifier
public/terrain/               # Runtime DEM binary, meta JSON, and 2026 orthophoto JPEG
```

### Visual QA Strategy
Every milestone is verified via:
1. `npm test` (Vitest unit tests — strict TDD/red-green-refactor on pure logic)
2. `npm run build` (TypeScript strict check + Vite production bundle)
3. Headless Playwright Chromium capturing deterministic views (`?scene=modern|morph|market|dialogue|podgrodzie|bridge|hillfort`) with zero console errors and zero WebGL errors, visually inspected via `read_file`.
