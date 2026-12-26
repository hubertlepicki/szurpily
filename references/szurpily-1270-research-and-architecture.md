# Szurpiły 1270 AD — Historical Research & Technical Architecture Brief

## 1. Historical & Archaeological Grounding (c. 1270 AD)

This interactive 3D educational reconstruction depicts the Yotvingian (*Jaćwingowie* / Sudovian) hillfort and settlement complex at **Szurpiły** (Suwałki Landscape Park, NE Poland) around **1270 AD** — at the peak of its fortification and trade prosperity (Marcin Engel's **Phase I**), just over a decade before the political collapse of independent Yotvingia (1283).

Where organic timber superstructures, market layouts, or everyday personas have not survived archaeologically, historically informed interpretive reconstructions are used to form a coherent, explorable educational experience grounded in published scholarship.

### Primary Sources Used
- **Medieval Chronicles**: Galician–Volhynian Chronicle (*Kronika halicko-wołyńska* / Hypatian Codex, including the 1273 peace embassy naming Yotvingian chiefs such as **Šjurpa** / *Шурпа*, *Mincela*, and *Mudiejko*), and Peter of Dusburg (*Chronicon terrae Prussiae*, 1326).
- **Marcin Engel**, *Jaćwieskie ośrodki grodowe* (State Archaeological Museum in Warsaw & University of Warsaw Faculty of Archaeology, Warsaw 2020), plates extracted to `references/images/engel_p162-162.png`, `engel_p170-170.png`, `engel_p171-171.png`, `engel_p173-173.png`.
- **Tomasz Żebrowski & Cezary Sobczak** 3D archaeological visualizations (`references/images/04_podgrodzie_rekonstrukcja.png`, `03_plan_gory_zamkowej.png`, `izba_pamieci_gora_zamkowa.jpg`).
- **Mosiężysko (Site 8a) Excavations**: archaeological findings on the Yotvingian cremation ground ("cemetery without graves").
- **Polish Geoportal (GUGiK) 1 m LiDAR DTM (`NMT GRID1`)**: real elevation data (`EPSG:2180`) for the `1024 m × 1024 m` 1 m core (`N=[714000, 715024], E=[752500, 753524]`) stitched into a `4096 m × 4096 m` 4 m outer Suwałki basin.

### Key Historical Facts to Reflect Visually & Narratively
- **Political Context (1270) & Chief Šjurpa (*Kunigas*)**: Independent Yotvingian *włości* (territorial communities) were led by regional noble chiefs known by the Baltic title ***kunigas*** (Old Prussian/Yotvingian *kunigs*, cognate with Proto-Germanic *\*kuningaz* and Slavic *książę*; in 13th-century Baltic it meant **chief, prince, or warlord**, centuries before Christianization narrowed Lithuanian *kunigas* to "priest"). Chronicled Yotvingian leaders include *Skomand*, *Kantegerd*, *Skurdo*, *Stejkint*, *Komat*, *Jedet*, and **Šjurpa** (*Szurpa*, recorded as *Шурпа* in the 1273 Volhynian peace entry). The toponym **Szurpiły** (*Šiurpilis*) is linked by scholars to two complementary Baltic etymologies: *Šjurpa + pilis* ("Šjurpa's Hillfort") and *šiurpus + pilis* ("Fearsome Fortress"). Around 1270, Skomand leads a major raid into Chełmno Land against the Teutonic Order during the late Great Prussian Uprising, while relations with Mazovia and Halych-Volhynia alternate between border raids, truces, and trade.
- **Economy & Trade**: Prosperous grain agriculture (barley, wheat, rye, oats, millet across cleared glacial slopes), livestock (cattle, sheep, goats, swine, prized light cavalry horses), lake fisheries (pike, perch, woven hemp nets, oak dugout canoes), woodland wealth (beaver & marten pelts, wild forest honey, beeswax prized by Christian churches for altar candles, Baltic amber), weighed silver (**hack-silver** — no native Yotvingian coinage), and captives/servants brought from Mazovian and Ruthenian raids.
- **Material Culture & Dress**: Wool and linen tunics, leather turnshoes, bronze/copper-alloy/silver penannular brooches (horseshoe fibulae), twisted neck rings (torcs / *Totenkrone*), belts with iron knives, wheel-thrown wave-decorated pottery (related to eastern Mazovian/Podlasie wares), and bog-iron blacksmithing (bearded axes, spearheads, horse bits, farming tools).
- **Elite Regalia of a Baltic *Kunigas***: A chief such as **Šjurpa** stands apart immediately through richly dyed crimson/burgundy wool garments with tablet-woven gold/bronze border trim, a heavy beaver- or marten-fur-lined shoulder mantle fastened with an oversized silver/gilt penannular brooch, a twisted silver-bronze neck torc, a fur-trimmed noble cap (with metallic band/brooch), a bronze-studded sword belt with pommeled sword, and an authoritative staff or inlaid spear.
- **Warfare & Defenses**: Nimble light cavalry and dismounted spearmen armed with spears, light javelins, bearded axes, round wooden shields, and bows; wealthier nobles and hillfort retinue with swords, conical helmets, and mail hauberks. Winter lake ice approaches were defended with sharpened timber stakes.
- **Beliefs & Ritual**: Reverence for sun, thunder, sacred groves and waters, pre-raid divination, and the distinctive **Mosiężysko (Site 8a)** cremation ritual ("cemetery without graves": cremated remains and intentionally bent or cut bronze ornaments and iron weapons scattered over stone settings).

---

## 2. Real Topography & Coordinate System (`1 unit = 1 meter`)

All spatial logic uses a single right-handed metric frame aligned to Polish `EPSG:2180`, derived from GUGiK 1 m LiDAR DTM (`assets/gis/`):

- **Origin**: Easting `753012.0`, Northing `714512.0` (`MapPoint { east_m: 0.0, north_m: 0.0 }`).
- **Core & Horizon**: `1024 m × 1024 m` 1 m core (`[-512, +512]`) seamlessly stitched to a `4096 m × 4096 m` 4 m outer horizon (`[-2048, +2048]`).
- **Domain to Bevy World Conversion** (`crates/szurpily-domain/src/coordinates.rs`):
  - **World `X` (East)**: `east_m`
  - **World `Y` (Up)**: `elevation_m - 183.34` (Lake Szurpiły surface = `Y = 0.0 m`; Castle Hill summit = `Y = +47.5 m`)
  - **World `Z` (South)**: `-north_m` (so facing North `-Z` places West / Lake Kluczysko on the left and East / Lake Szurpiły on the right, matching real terrain).

### Verified Landmark Coordinates (`MapPoint { east_m, north_m }`)

| Landmark | Domain `(east_m, north_m)` | Real Elev | World `Y` | Archaeological Role |
|---|---:|---:|---:|---|
| **Góra Zamkowa Summit (*Majdan*)** | `(+23, +230)` | `227.8–230.9 m` | `+44.4–47.5 m` | Upper fortified citadel (~200 m perimeter oval; seat of *kunigas* Šjurpa) |
| **Upper Rampart NE Asymmetric Gate** | `(+48, +247)` | `227.6 m` | `+44.3 m` | Asymmetric bastion gate — taller northern tower (Engel, pl. p. 171) |
| **Lower Rampart South Gate** | `(-22, +116)` | `201.3 m` | `+17.9 m` | Twin-towered monumental gatehouse facing the canal bridge |
| **Lower Rampart SE Gate** | `(+90, +160)` | `201.6 m` | `+18.2 m` | Fortified approach from Eastern Pond Settlement (Site 3b) |
| **Lower Rampart West Curve** | `(-60, +237)` | `199.3 m` | `+16.0 m` | 3.5 m stone-paved defender's road behind box-timber rampart |
| **Canal (*Przekop*) Crossing** | `(-42, +94)` | `187.3–190.0 m` | `+4.0–6.7 m` | Water-filled 13th-c. defensive trench (carved to `Y ≈ -0.6 m` beneath bridge) |
| **South Bridgehead** | `(-52, +82)` | `189.0 m` | `+5.7 m` | Southern ramp of ~38 m reconstructed oak trestle bridge |
| **Targowisko Market Square (Spawn)** | `(-104, -13)` | `203.8 m` | `+20.5 m` | Trade plaza, smithy, potter's kiln & craft quarter (Site 4 North) |
| **Targowisko Outer Rampart (East)** | `(-50, -18)` | `195.9 m` | `+12.5 m` | Curved earth bank & timber palisade guarding east shore |
| **Podgrodzie Central Homesteads** | `(-127, -78)` | `198.8 m` | `+15.5 m` | Organically rotated fenced 7×6 m log homesteads & boardwalks (Site 4 South) |
| **Nobleman's Estate (*Zagroda możnego*)** | `(-162, -28)` | `199.7 m` | `+16.3 m` | Palisaded noble compound & adjacent log-hive apiary meadow |
| **Eastern Pond Settlement (Site 3b)** | `(+164, +247)` | `~195.0 m` | `~+11.7 m` | 13 log dwellings & outbuildings around natural glacial kettle pond |
| **Eastern Frontier Rampart (Site 12)** | `(+265, +255)` | `~192.0 m` | `~+8.7 m` | Czajewszczyzna stone-earth isthmus barrier & gate between Szurpiły and Jegłówek |
| **Mosiężysko Cremation Ground (Site 8a)** | `(-235, -42)` | `~201.0 m` | `~+17.7 m` | Pre-Christian Yotvingian cremation stone settings ("cemetery without graves") |
| **Lake Jegłówek Watchtower Island** | `(+42, +428)` | `~188.0 m` | `~+4.7 m` | Small northern island supporting a timber signal watchtower |
| **Pustelnia Peninsula** | `(+210, -195)` | `~190.0 m` | `~+6.7 m` | Wooded refuge/grove peninsula linked by a timber-piling causeway |
| **Lake Szurpiły / Czarne** | `(+108, +32)` | `183.34 m` | `0.00 m` | Main southeastern & southern glacial lake and fishery |
| **Lake Kluczysko** | `(-162, +122)` | `186.65 m` | `+3.31 m` | Western deep kettle lake (3.31 m above Szurpiły, feeding the *przekop* slope) |
| **Lake Jegłówek** | `(+68, +462)` | `185.28 m` | `+1.94 m` | Northern glacial ribbon lake |
| **Lake Tchliczysko** | `(-292, +482)` | `186.70 m` | `+3.36 m` | Northwestern woodland glacial lake |

---

## 3. Architectural Specifications (Engel & Żebrowski)

1. **Podgrodzie & Targowisko Houses (Site 4)**:
   - Dimensions: ~`7 m × 6 m` horizontal notched-log construction seated on sloped earthen-turf pads and low glacial fieldstone footings (`0.35 m` stone plinth), clay-daubed chinking between weathered pine logs.
   - Roofs: Steep pitched thatched roofs held down by paired crossed wooden ridge-poles (*koźliny*), smoke vents near gables; secondary post-built barns, elevated granaries (`4.5 m × 3.5 m`), open-fronted smithy pavilion, and updraft clay pottery kiln.
   - Infrastructure: Curved raised timber plank boardwalks connecting homestead yards toward the canal bridge; split-rail wooden fences enclosing livestock yards (horses, cattle, sheep, swine, chickens), haystacks, firewood stacks, vegetable plots, and 30 terrain-draped furrowed grain strips.
2. **Defensive Canal (*Przekop*) & Reconstructed Oak Trestle Bridge**:
   - Water-filled artificial channel joining Lakes Kluczysko and Szurpiły, turning Castle Hill into a fortified island.
   - Heavy vertical oak pilings driven into the canal bed, diagonal cross-bracing, arched longitudinal stringers, and a walkable `4.2 m`-wide plank bridge deck spanning ~`38 m` from South Bridgehead `(-52, +82)` to the Lower South Gate approach `(-22, +116)` (interpretive reconstruction following Engel, pl. p. 170).
3. **Góra Zamkowa Double Box-Timber (*Skrzyniowe*) Ramparts**:
   - **Lower Rampart**: Timber-crib wall packed with earth & glacial fieldstone glacis (`~3.5 m` bank + `~2.2 m` shingled fighting gallery), encircling the mid-slope, backed by a `3.5 m`-wide stone-paved defender's road and monumental timber gatehouses at South `(-22, +116)` and SE `(+90, +160)`.
   - **Upper Rampart**: ~200 m oval perimeter crowning the summit plateau around `(+23, +230)`, taller northern wall, **asymmetric northeast bastion gate** at `(+48, +247)` with taller north flank tower (exposing attackers' unshielded right sides), and upper citadel (*majdan*) containing two log garrison/feasting halls, central signal watchtower/beacon, weapon racks, and Yotvingian shields.
4. **Eastern Settlement (Site 3b), Frontier Rampart (Site 12) & Waterfronts**:
   - 13 log dwellings & 8 outbuildings clustered around the Site 3b glacial kettle pond; linear stone-earth barrier & gatehouse across the Site 12 Czajewszczyzna isthmus.
   - Timber fishing piers & dugout-canoe (*dłubanka*) jetties on Lakes Kluczysko and Szurpiły, wooden A-frame net-drying racks (*kozły*) with hemp nets and glacial stone sinkers, stone-ringed fish-smoking hearths, and the Pustelnia peninsula timber-piling causeway.

---

## 4. Living World: Named NPC Cast, Chief Šjurpa & Humorous–Educational Dialogues (PL / EN)

The 1270 AD settlement is inhabited by **72 living NPCs** (including **Chief Šjurpa**, artisans, merchants, fishermen, wall & watchtower guards, mounted warriors, villagers, and children) alongside **42 animated livestock and wildlife actors**.

### 4.1. Interaction UX & Minimap Highlighting Design

1. **Universal Named-NPC Interactivity**:
   - Walking within an NPC's `interaction_radius_m` (`3.0–4.2 m`) displays a compact, localized proximity prompt (`[E] Porozmawiaj z: <Imię>` / `[E] Talk to: <Name>`, plus a tappable `Talk` / `Rozmawiaj` HUD button on touch/mobile devices).
   - Pressing `E` (or tapping the prompt) opens a clean, quick **medieval dialogue card** (localized dynamically with `L` / `PL | EN` toggle) displaying:
     - Speaker name, title/role badge (with gold crown accent for **Šjurpa**), and district;
     - A snappy, humorous **opening greeting** (`1–2` sentences);
     - **2 clickable / hotkey (`1` / `2`) player dialogue options** — funny yet curious prompts that unlock genuine 1270 AD archaeological/historical facts;
     - A brief closing `Bye / Do zobaczenia` (`Esc` / `E` / `3`) dismissal.
   - While conversing, the NPC pauses their patrol/work turn smoothly to face the player, and Free-Fly/Walk movement pauses or auto-closes cleanly if the player steps away (`> radius + 2.5 m`).
2. **Minimap Highlighting for Named NPCs**:
   - **Featured Named Characters (18 core named personas across all districts)** are rendered as live, crisp pins on the top-right historical minimap (updated in real time for moving riders/villagers):
     - **Šjurpa (*Kunigas*)**: Distinct **Gold Crown / Star pin** (`#F5C842` with dark crimson border) at the Upper Citadel (*Majdan*), always immediately recognizable.
     - **17 Core Named Residents**: Warm amber/ivory character dots color-coded subtly by role (amber = craft/trade, sage = noble/rural, steel = garrison/cavalry, teal = waterfront).
   - **Active Target & Proximity Highlight**:
     - Whichever named NPC is **nearest inside interaction range** (or currently in dialogue) **pulses / enlarges with a bright highlight ring and floating name tag** on the minimap — and secondary named NPCs (rampart sentries, watchtower lookouts, outer patrols, village children) also light up on the minimap whenever they become the active nearby/targeted speaker, keeping the minimap legible without visual clutter.
   - **Name Uniqueness Cleanup**: Rename the 3 duplicate first names currently shared by secondary guards/riders in `crates/szurpily-domain/src/npcs.rs` (`wall-guard-lower-south-west` → *Tautmantas*, `tower-guard-majdan-south` → *Giedrius*, `cavalry-outer-east-site12` → *Vykis*) so every named inhabitant in Szurpiły has a unique identity.

### 4.2. New Hero NPC: Šjurpa — Yotvingian Chief (*Kunigas*)

- **ID**: `sjurpa-kunigas-chief`
- **Role**: `NpcRole::Chief` (new variant; optional drop-in override `assets/models/npcs/chief.glb`)
- **Station**: **Góra Zamkowa — Upper Citadel (*Majdan*)**, patrolling slowly / holding court between the main Chief's Hall entrance and the central signal watchtower overlook around `(+18.5, +226.0)` to `(+24.0, +235.5)` — literally commanding *Šjurpa's pilis* above the four lakes.
- **Visual Silhouette (Visibly Better Dressed & Authoritative)**:
  - Slightly taller, broader commanding posture (`body_scale = 1.07`).
  - Deep crimson-burgundy fine wool tunic (`[0.54, 0.11, 0.13]`) with gold-bronze decorative hem & cuff trim band.
  - Heavy dark-fur-lined nobleman's cloak/mantle draped over the shoulders (`[0.18, 0.12, 0.10]` with warm sable/beaver fur trim) fastened at the right shoulder by an oversized gleaming **gilt/silver penannular brooch**.
  - Gleaming **twisted bronze/silver neck torc** (*naszyjnik*) visible at the collar.
  - Tall **fur-trimmed noble cap** encircled by a metallic gold-bronze brow band.
  - **Bronze-studded belt with pommeled sword** slung at the left hip + an **inlaid ceremonial chief's spear/staff** held in the right hand.
  - Full sculpted beard and dignified slow-paced walk/stance animation.

---

### 4.3. Core Named Characters & Bilingual Humorous–Educational Dialogues (18 Personas)

Every dialogue is crafted to be **short, genuinely funny, historically accurate to c. 1270 AD**, and written in natural **Polish (`PL`)** and natural **English (`EN`)** (avoiding awkward Polish-English hybrids in English text).

---

#### 1. Šjurpa — Yotvingian Chief (*Kunigas*) · `sjurpa-kunigas-chief`
*Upper Citadel (Majdan) · Gold Crown Minimap Pin*

- **PL (`Kunigas Šjurpa — Wódz Szurpił`)**
  - **Powitanie**: „Witaj na szczycie! Wszyscy się spierają, czy Szurpiły to *gród Šjurpy*, czy *straszny gród* od słowa *šiurpus*. Oba opisy świetnie oddają mój humor przed śniadaniem.”
  - **Opcja 1**: „*Kunigas*? Czyli jesteś kapłanem?”
    - **Odpowiedź**: „Kapłanem?! Haha, zapytaj o to za pięćset lat na Litwie! Dziś *kunigas* znaczy wódz i pan włości — to samo stare słowo co *książę*. Modlić się potrafię, ale lepiej wychodzi mi pilnowanie spichlerzy i wałów.”
  - **Opcja 2**: „Nieźle się tu okopaliście. Po co aż przekop między jeziorami?”
    - **Odpowiedź**: „Jeśli masz dwa jeziora i górę, to aż prosi się połączyć wodę rowem i zrobić wyspę. Goście wchodzą grzecznie jednym mostem, a jak przyjdzie rok 1273, może sam pojadę na Wołyń układać pokój — ktoś musi dać kronikarzom robotę!”
- **EN (`Chief Šjurpa — Kunigas of Szurpiły`)**
  - **Greeting**: "Welcome to the summit! Folk argue whether *Szurpiły* means *Šjurpa's hillfort* or *the fearsome fortress* from *šiurpus*. Honestly, both describe my mood before breakfast."
  - **Choice 1**: "*Kunigas*? Does that mean you're a priest?"
    - **Reply**: "A priest?! Ask me again in five hundred years! In 1270, *kunigas* means chief and warlord — the same root as *king*. I respect the sacred groves, sure, but mostly I command the retinue and guard the granaries."
  - **Choice 2**: "Impressive walls — why dig a whole canal between two lakes?"
    - **Reply**: "When nature hands you a hilltop and two lakes, you connect the water and turn your castle into an island! Visitors cross one bridge on my terms — and if we keep this up, even the Volhynian chroniclers will have to write my name down by 1273."

---

#### 2. Gintaras — Blacksmith · `gintaras-blacksmith`
*Market Square & Craft Quarter — Smithy Interior*

- **PL (`Kowal Gintaras`)**
  - **Powitanie**: „Ostrożnie, iskry gryzą! Skomand szykuje wyprawę na ziemię chełmińską, więc każdy woj chce dziesięć grotów na wczoraj. A żelazo z rudy darniowej nie rośnie na sosnach!”
  - **Opcja 1**: „Kujesz głównie broń, czy też narzędzia?”
    - **Odpowiedź**: „Rano topór brodaty i grot włóczni, po południu sierp, krzesiwo i wędzidło dla konia. Na wojnie wygrywa ten, kto ma ostrą włócznię — ale po wojnie wszyscy i tak muszą czymś zżąć jęczmień.”
  - **Opcja 2**: „Kęstis mówi, że to on tu robi najcięższą robotę.”
    - **Odpowiedź**: „Ha! Mały ma płuca jak miech, ale gdyby nie dymił węglem drzewnym z dębiny, nie nagrzałbym żelaza do białości. Tylko mu tego nie powtarzaj, bo zażąda własnego konia!”
- **EN (`Gintaras the Blacksmith`)**
  - **Greeting**: "Watch your cloak — sparks bite! Skomand is rallying riders for Chełmno Land, so every warrior wants ten spearheads by yesterday. Bog iron doesn't grow on pine trees!"
  - **Choice 1**: "Do you forge mostly weapons or farm tools?"
    - **Reply**: "Bearded axes and spearheads before noon; sickles, fire-steels, and horse bits after. Sharp spears win a raid, sure — but someone still has to harvest the barley when the riders come home."
  - **Choice 2**: "Kęstis claims he does all the real work in here."
    - **Reply**: "Hah! The lad has lungs like a bellows — and truth be told, without his steady oak-charcoal blast I'd never get bog iron white-hot. Just don't tell him I said that, or he'll demand a horse!"

---

#### 3. Kęstis — Smithy Bellows Boy · `child-chore-smithy-helper`
*Market Square & Craft Quarter — Smithy Interior*

- **PL (`Kęstis — pomocnik kowala`)**
  - **Powitanie**: „*Puff, puff!* Widzisz? Gintaras tylko macha młotkiem, a ja tu naprawdę rządzę ogniem! Mam sadzę nawet za uszami — matka mówi, że wyglądam jak węgiel z mielerza.”
  - **Opcja 1**: „Nie męczy cię to dmuchanie?”
    - **Odpowiedź**: „Trochę, ale za rok kowal obiecał nauczyć mnie kuć żelazne nożyki do pasa. Każdy Jaćwing nosi taki nóż od dziecka — do chleba, do strugania i żeby wyglądać bardzo poważnie!”
  - **Opcja 2**: „A jak kowal patrzy w drugą stronę?”
    - **Odpowiedź**: „To dmucham dwa razy mocniej, aż iskry lecą pod samą strzechę! Raz przypaliłem mu brodę i potem tydzień nosiłem wodę z Kluczyska. Nie polecam.”
- **EN (`Kęstis — Smithy Bellows Boy`)**
  - **Greeting**: "*Whoosh, whoosh!* See that? Gintaras just swings the hammer — I'm the one actually running the fire! I've got soot behind my ears; mother says I look like a charcoal pit."
  - **Choice 1**: "Doesn't pumping those bellows wear you out?"
    - **Reply**: "My arms ache, sure, but next year he promised to teach me how to forge belt knives. Every Yotvingian carries an iron knife at the belt — for bread, whittling, and looking very important!"
  - **Choice 2**: "What happens when Gintaras looks away?"
    - **Reply**: "I pump twice as fast until sparks shoot toward the thatch! Once I singed his beard and spent a whole week hauling water from Lake Kluczysko. Not worth it."

---

#### 4. Tautvydas — Yotvingian Fur & Beeswax Trader · `tautvydas-fur-trader`
*Market Square & Craft Quarter*

- **PL (`Tautvydas z Szurpił — kupiec futer i wosku`)**
  - **Powitanie**: „Skórki bobrowe, kunie, złoty wosk pszczeli! Kupuj, póki krążki ciepłe — zanim znowu wykupią je kupcy dla chrześcijańskich kościołów.”
  - **Opcja 1**: „Kościoły kupują wosk od pogańskich Jaćwingów?”
    - **Odpowiedź**: „A jakże! Biskupi na zachodzie i południu złoszczą się na nasze święte gaje, ale ich ołtarze uwielbiają nasz pachnący, puszczański wosk. Nasze pszczoły nie pytają nikogo o wyznanie — byle srebro się zgadzało!”
  - **Opcja 2**: „Ile srebra kosztuje dobra skóra bobrowa?”
    - **Odpowiedź**: „Zależy, jak puszysty ogon i jak ostra zima! Nie bijemy własnych monet — kładziesz na szalkę srebro siekane albo kawałek bransolety i ważymy co do okruszka.”
- **EN (`Tautvydas — Fur & Beeswax Trader`)**
  - **Greeting**: "Prime beaver pelts, marten furs, and golden beeswax cakes! Buy them while they're fragrant — before the southern merchants haul every last cake away for Christian churches."
  - **Choice 1**: "Christian churches buy beeswax from pagan Yotvingians?"
    - **Reply**: "Every single season! Bishops frown at our sacred groves, yet their altar candles burn our forest wax. Turns out our bees don't care who you pray to — as long as the silver weighs true!"
  - **Choice 2**: "How much does a good beaver pelt cost?"
    - **Reply**: "Depends on the winter coat! We don't mint our own coins — drop cut hack-silver or a piece of arm-ring onto the balance pan, and we weigh it to the last crumb."

---

#### 5. Mściwój of Płock — Mazovian Merchant · `msciwoj-mazovian-merchant`
*Market Square & Craft Quarter*

- **PL (`Mściwój z Płocka — kupiec mazowiecki`)**
  - **Powitanie**: „Sól, sukno, żelazne okucia prosto z Mazowsza! Handluję tu na mocy rozejmu — a rozejm na pograniczu jest jak cienki lód w marcu: niby trzyma, ale lepiej mówić cicho i szybko ważyć.”
  - **Opcja 1**: „Nie boisz się przyjeżdżać po tylu najazdach?”
    - **Odpowiedź**: „Strach nie solił jeszcze żadnego śledzia! Jaćwingowie potrzebują soli i tkanin, a my w Płocku potrzebujemy ich futer i miodu. Handel godzi sąsiadów szybciej niż dziesięciu posłów.”
  - **Opcja 2**: „Czemu tak mrużysz oczy nad tą wagą?”
    - **Odpowiedź**: „Bo w Szurpiłach płaci się srebrem siekanym! Utniesz srebrny drut albo arabski dirhem na ćwiartki i patrzysz, czy szalka drgnie. Jak okruszek wpadnie w błoto, człowiek płacze do wieczora.”
- **EN (`Mściwój of Płock — Mazovian Merchant`)**
  - **Greeting**: "Fine salt, dyed wool, and iron fittings straight from Mazovia! I trade here under a border truce — which is rather like March lake ice: it holds your weight, provided you don't stomp."
  - **Choice 1**: "Aren't you nervous coming here after all the border raids?"
    - **Reply**: "Nerves never salted a single herring! Yotvingians need salt and fine cloth, and Płock needs their furs and honey. Good trade makes neighbors polite faster than ten envoys."
  - **Choice 2**: "Why are you squinting so hard at those little scales?"
    - **Reply**: "Because nobody here uses whole coins — it's all weighed hack-silver! Chop a silver arm-ring into bits and watch the balance beam. Drop one sliver in the mud and you'll weep till sundown."

---

#### 6. Danylo of Brest — Ruthenian Merchant · `danylo-ruthenian-merchant`
*Market Square & Craft Quarter*

- **PL (`Danyło z Brześcia — kupiec ruski`)**
  - **Powitanie**: „Z Wołynia przywiozłem różowe przęśliki z łupku owruckiego i szklane bransolety! Panie w Szurpiłach przepadają za nimi, a ja wracam na południe z bałtyckim bursztynem.”
  - **Opcja 1**: „Długa droga z Brześcia — nie było po drodze wojów?”
    - **Odpowiedź**: „Pamiętam, jak książę Daniel szedł tędy zimą ze swoimi pułkami — mróz taki, że wąsy pękały! Wolę przyjeżdżać latem z koralikami niż zimą z włócznią. Zdecydowanie cieplej i mniej siniaków.”
  - **Opcja 2**: „Do czego właściwie służą te różowe kamienne kółka?”
    - **Odpowiedź**: „Przęśliki! Zakładasz je na wrzeciono, żeby równiej się kręciło przy przędzeniu lnu i wełny. Modne od Kijowa po Suwalszczyznę — i do tego nie tłuką się jak glina!”
- **EN (`Danylo of Brest — Ruthenian Merchant`)**
  - **Greeting**: "All the way from Volhynia with pink Ovruch slate spindle whorls and glass bracelets! The ladies of Szurpiły love them, and I head south with pockets full of Baltic amber."
  - **Choice 1**: "Long road from Brest — any trouble along the frontier?"
    - **Reply**: "I still remember Prince Daniel's winter campaigns up this way — so cold your mustache snapped! Give me a summer cart full of glass beads over a winter raid with spears any day."
  - **Choice 2**: "What are those little pink stone rings for?"
    - **Reply**: "Spindle whorls! Slip one onto a wooden spindle to weight it while spinning flax and wool. Fashionable from Kyiv all the way to Suwałki — and far tougher than clay!"

---

#### 7. Jurgis — Potter · `potter-targowisko`
*Market Square & Craft Quarter — Kiln*

- **PL (`Garncarz Jurgis`)**
  - **Powitanie**: „Nie dotykaj tego garnka, jeszcze gorący z pieca! I nie śmiej się z falistego wzoru — to nie drżące ręce, tylko najlepsza moda XIII wieku!”
  - **Opcja 1**: „Robisz je ręcznie czy na kole garncarskim?”
    - **Odpowiedź**: „Na kole obtaczane, z chudzonej gliny i zdobione grzebykiem w fale i żłobki — podobne naczynia znają aż na Mazowszu i Podlasiu. Mówię ci, za siedemset lat badacze będą układać moje skorupy jak zagadkę!”
  - **Opcja 2**: „Często coś pęka przy wypale?”
    - **Odpowiedź**: „Gdy w glinie zostanie bąbel powietrza, piec potrafi strzelić głośniej niż piorun Perkuna! Wtedy mam nowe skorupy na podsypkę pod palenisko i bardzo zły humor.”
- **EN (`Jurgis the Potter`)**
  - **Greeting**: "Hands off that jar — fresh out of the kiln! And don't tease me about the wavy lines: that's not shaky hands, that's peak thirteenth-century Baltic craftsmanship!"
  - **Choice 1**: "Are these hand-coiled or wheel-thrown?"
    - **Reply**: "Shaped on the potter's wheel and combed with crisp wave grooves — closely akin to eastern Mazovian and Podlasie wares. Mark my words, diggers seven centuries from now will puzzle over every broken sherd!"
  - **Choice 2**: "Do many pots crack in the kiln?"
    - **Reply**: "Leave one tiny air bubble in the clay and the kiln pops louder than thunder! Leaves me with instant hearth-packing rubble and a thoroughly ruined afternoon."

---

#### 8. Birutė — Grain & Honey Stallholder · `stallholder-grain`
*Market Square & Craft Quarter*

- **PL (`Birutė z Targowiska — kram ze zbożem i miodem`)**
  - **Powitanie**: „Jęczmień, żyto, pszenica, owies i proso — pięć zbóż z naszych wykarczowanych pagórków! A do tego miód lipowy, bo wojownicy na samej odwadze daleko nie zajadą.”
  - **Opcja 1**: „Mówią, że Jaćwingowie tylko polują i walczą.”
    - **Odpowiedź**: „To mówią kronikarze, którzy nigdy nie widzieli naszych trzydziestu zagonów za osadą! Dobrze nakarmiona osada stawia potężne wały — z pustym brzuchem nikt nie podniesie dębowej kłody.”
  - **Opcja 2**: „Co najczęściej gotujecie na co dzień?”
    - **Odpowiedź**: „Gęstą kaszę jęczmienną albo jaglaną, podpłomyki z żytniej mąki, groch, rzepę i wędzone ryby z jeziora. A w święta? Miód pitny taki mocny, że nawet kunigas śpiewa!”
- **EN (`Birutė — Grain & Honey Stallholder`)**
  - **Greeting**: "Barley, rye, wheat, oats, and millet — five good grains from our cleared moraine slopes! Plus wild linden honey, because warriors can't ride far on bravery alone."
  - **Choice 1**: "Foreign chronicles make it sound like Yotvingians only hunt and raid."
    - **Reply**: "That's because chroniclers never walked past our thirty ploughed crop strips! Well-fed granaries build mighty ramparts — nobody hauls oak timbers on an empty stomach."
  - **Choice 2**: "What's on a typical dinner table in Szurpiły?"
    - **Reply**: "Hearty barley or millet porridge, rye flatbreads, peas, turnips, and smoked pike from the lake. And on feast days? Mead strong enough to make even the *kunigas* sing!"

---

#### 9. Vykintas — Noble Elder · `vykintas-noble-elder`
*Nobleman's Estate (Zagroda możnego)*

- **PL (`Starszy Vykintas — gospodarz zagrody możnego`)**
  - **Powitanie**: „Wejdź na dziedziniec, tylko nie przestrasz ogierów! Właśnie skończyliśmy wiec naszej włości — trzy godziny krzyku, a na koniec i tak wszyscy przyznali rację Šjurpie.”
  - **Opcja 1**: „Po co wam aż taki duży spichlerz na palach?”
    - **Odpowiedź**: „Żeby myszy i wilgoć nie zeżarły zapasów dla czterystu dusz przed zimą! Kiedy włości żyją w zgodzie, nasze zagrody są bogate w zboże, bydło i konie — dlatego sąsiedzi patrzą na Szurpiły z zazdrością.”
  - **Opcja 2**: „Co to za kamienne kręgi na zachodzie, w Mosiężysku?”
    - **Odpowiedź**: „Nasze święte cmentarzysko bez grobów. Zmarłych oddajemy ogniowi, a spalone kości z celowo pogiętymi brązowymi ozdobami rozsypujemy wśród kamieni. Duch nie potrzebuje trumny — potrzebuje wolności.”
- **EN (`Vykintas the Elder — Nobleman's Estate`)**
  - **Greeting**: "Step into the yard — just don't spook the stallions! We just wrapped up the district assembly: three hours of shouting, and in the end everyone agreed with Šjurpa anyway."
  - **Choice 1**: "Why build your granary up on stout timber posts?"
    - **Reply**: "To keep damp and mice out of the winter grain for four hundred souls! A prosperous *włość* rests on full granaries, fat herds, and swift horses — that's why neighbors eye Szurpiły with envy."
  - **Choice 2**: "What are those stone settings out west at Mosiężysko?"
    - **Reply**: "Our ancestral cremation ground — a cemetery without graves. We commit the dead to fire, intentionally bend or cut their bronze ornaments, and scatter the ashes among stones so nothing binds the spirit."

---

#### 10. Žygimantas — Beekeeper (*Bartnik*) · `zygimantas-beekeeper`
*Nobleman's Estate & Apiary Meadow*

- **PL (`Bartnik Žygimantas`)**
  - **Powitanie**: „*Ciiicho!* Nie machaj rękami, pszczoły tego nie lubią. Wiesz, jaka jest różnica między królową pszczół a kunigasem? Królową przekonasz odrobiną dymu!”
  - **Opcja 1**: „Trzymasz pszczoły w wydrążonych pniach?”
    - **Odpowiedź**: „Tak jest — to barcie i kłody bartne! W puszczy wspinamy się po leziwie wysoko na sosny, a tu przy zagrodzie mam kłody pod ręką. Dają złoty miód na uczty i wosk wart więcej niż niejeden wóz siana.”
  - **Opcja 2**: „Ile razy w tygodniu cię użądlą?”
    - **Odpowiedź**: „Przestałem liczyć po setce! Ale za to nigdy nie łamie mnie w kościach — no i żaden złodziej nie odważy się zakraść w nocy po mój miód.”
- **EN (`Žygimantas the Beekeeper`)**
  - **Greeting**: "*Shhh!* Don't wave your arms — the bees hate theatrics. Know the difference between a queen bee and a *kunigas*? A little smoke actually calms the queen down!"
  - **Choice 1**: "You keep your hives inside hollowed-out tree logs?"
    - **Reply**: "Aye — traditional forest log-hives! Deep in the woods we climb pines with ropes to tend wild tree cavities, and here by the estate I keep hollowed logs close at hand. Honey for feasts, beeswax for silver!"
  - **Choice 2**: "How many stings do you take in a week?"
    - **Reply**: "Stopped counting after a hundred! On the bright side, my joints never ache — and not a single thief dares sneak into my apiary after dark."

---

#### 11. Dobrawa — Mazovian Captive Laborer · `dobrawa-captive-laborer`
*Lower Settlement (Podgrodzie)*

- **PL (`Dobrawa — branka z Mazowsza`)**
  - **Powitanie**: „*Ciszej, strażnik patrzy...* Oni nazywają to «wyprawą po łupy», a ja nazywam to przymusową przeprowadzką znad Narwi. Przynajmniej powietrze nad jeziorami jest świeże.”
  - **Opcja 1**: „Czym zajmujesz się tu na podgrodziu?”
    - **Odpowiedź**: „Karmię bydło, noszę wodę po drewnianych pomostach, mielę ziarno i przędę len. W XIII wieku jeńcy z Mazowsza i Rusi utrzymywali na barkach pół gospodarstwa — choć nikt o nas pieśni nie układa.”
  - **Opcja 2**: „Dobrze cię tu traktują?”
    - **Odpowiedź**: „Gospodyni nie skąpi kaszy i ciepłej chusty na mróz, dopóki praca idzie żwawo. Ale czasem patrzę na południe za jezioro i myślę o domu... Cicho, już idą, wracam do wiadra!”
- **EN (`Dobrawa — Mazovian Captive Laborer`)**
  - **Greeting**: "*Keep your voice down, a guard's watching...* They call it a 'border raid'; I call it an uninvited relocation from the Narew valley. At least the lake air is crisp."
  - **Choice 1**: "What sort of work do you do here in the lower settlement?"
    - **Reply**: "Tending cattle, hauling water along the timber boardwalks, grinding grain, and spinning flax. In the thirteenth century, Mazovian and Ruthenian captives kept half the farmsteads running — even if bards never sing about us."
  - **Choice 2**: "Do the locals treat you fairly?"
    - **Reply**: "The mistress shares warm porridge and a wool shawl in winter, so long as the chores get done. Still, I catch myself looking south past the lake and thinking of home... Hush, back to my bucket!"

---

#### 12. Kęstutis — Bridge & Lower Gate Sentry · `kestutis-bridge-sentry`
*Defensive Canal & Oak Trestle Bridge / Lower South Gate*

- **PL (`Kęstutis — strażnik mostu i bramy dolnej`)**
  - **Powitanie**: „Stój! Wycieraj buty, zanim wejdziesz na nasz piękny, trzydziestoośmiometrowy dębowy most. Przekopaliśmy cały przesmyk, żeby każdy gość wiedział, kto tu rządzi!”
  - **Opcja 1**: „A co, jeśli wróg zaatakuje zimą po lodzie?”
    - **Odpowiedź**: „Ha, pomyśleliśmy o tym! Gdy Szurpiły i Kluczysko zamarzają, wbijamy w lód rzędy zaostrzonych pali. Kawaleria wroga albo łamie nogi, albo bierze bardzo zimną kąpiel!”
  - **Opcja 2**: „Po co ta kamienna droga tuż za dolnym wałem?”
    - **Odpowiedź**: „To trzyipółmetrowy bruk dla obrońców! Gdy przeciwnik uderzy z drugiej strony wzgórza, możemy w mgnieniu oka przerzucić wojów z południowej bramy na wschodnią — bez grzęźnięcia w błocie.”
- **EN (`Kęstutis — Bridge & Lower Gate Sentry`)**
  - **Greeting**: "Halt! Wipe your boots before crossing our fine thirty-eight-meter oak trestle bridge. We dug an entire canal across this neck of land so guests arrive strictly on our schedule!"
  - **Choice 1**: "What if raiders march across the frozen lakes in winter?"
    - **Reply**: "Hah, way ahead of them! Once Lakes Szurpiły and Kluczysko freeze, we drive rows of sharpened stakes right into the ice. Enemy horsemen either turn back or take an unforgettable cold bath!"
  - **Choice 2**: "Why is there a stone-paved road right behind the lower rampart?"
    - **Reply**: "That's our three-and-a-half-meter defender's road! If attackers pivot from the South Gate to the Southeast Gate, we sprint armored spearmen across dry cobblestones without sinking ankle-deep in mud."

---

#### 13. Skirgaila — Upper Citadel Retinue Warrior · `skirgaila-majdan-retinue`
*Upper Citadel (Majdan)*

- **PL (`Skirgaila z drużyny grodowej`)**
  - **Powitanie**: „Podoba ci się kolczuga i stożkowy hełm? Kosztuje tyle co małe stado krów, waży jak głaz polodowcowy, ale świetnie zatrzymuje krzyżackie bełty!”
  - **Opcja 1**: „Czemu północno-wschodnia brama górna jest krzywa?”
    - **Odpowiedź**: „Nie krzywa, tylko genialna! Ta wyższa północna wieża zmusza napastnika, by odsłonił swój prawy bok — ten bez tarczy — prosto pod nasze oszczepy. Architektura obronna z prawdziwego zdarzenia!”
  - **Opcja 2**: „Wypatrujecie tu Zakonu Krzyżackiego?”
    - **Odpowiedź**: „Cały czas. Na zachodzie płonie wielkie powstanie pruskie, a Krzyżacy z roku na rok prą bliżej naszych lasów. Dopóki stoją oba wały skrzyniowe i cztery jeziora, nie oddamy Góry Zamkowej bez walki!”
- **EN (`Skirgaila of the Hillfort Retinue`)**
  - **Greeting**: "Admiring the mail hauberk and conical helm? Costs as much as a small herd of cattle, weighs like a glacial boulder, and does wonders for keeping Teutonic crossbow bolts out of my ribs!"
  - **Choice 1**: "Why is the northeast upper gate built crooked?"
    - **Reply**: "Not crooked — brilliant! That taller northern bastion tower forces attackers to expose their unshielded right flank straight under our javelins. Proper Yotvingian engineering!"
  - **Choice 2**: "Are you watching the west for the Teutonic Knights?"
    - **Reply**: "Every single day. The Great Prussian Uprising is raging out west, and the Knights edge closer to our forests each year. So long as our twin box-timber ramparts and four lakes hold, Castle Hill stands!"

---

#### 14. Daumantas — Mounted Retinue · `cavalry-daumantas`
*Western Ridge & Lower Settlement Boardwalk*

- **PL (`Daumantas — konny drużynnik`)**
  - **Powitanie**: „*Prrr!* Z drogi, piechurze! Na koniu jestem tu dwa razy szybszy, a mój wierzchowiec zna każdą kładkę od Targowiska po Podgrodzie.”
  - **Opcja 1**: „Czemu wasze konie są mniejsze od rycerskich rumaków?”
    - **Odpowiedź**: „Bo ciężki koń w pełnej zbroi ugrzęźnie w pierwszym suwalskim bagnie po brzuch! Nasze lekkie, wytrzymałe konie przeskakują strumienie, przemykają lasem i są z powrotem na kolację.”
  - **Opcja 2**: „Czym walczy jaćwieska jazda?”
    - **Odpowiedź**: „Lekki oszczep do rzutu w galopie, włócznia, okrągła drewniana tarcza i topór. Zanim ciężka piechota zdąży ustawić szyk, my już znikamy za pagórkiem!”
- **EN (`Daumantas — Mounted Retinue`)**
  - **Greeting**: "*Whoa!* Make way, foot-walker! On horseback I cover twice the ground, and my mount knows every plank and turn from the Market Square to the Lower Settlement."
  - **Choice 1**: "Why are Yotvingian horses smaller than Western knights' chargers?"
    - **Reply**: "Because an armored warhorse sinks belly-deep in the first Suwałki bog! Our nimble, hardy horses leap creeks, weave through pine woods, and still make it home for supper."
  - **Choice 2**: "How does Yotvingian cavalry fight?"
    - **Reply**: "Light javelins thrown at a gallop, spear, round wooden shield, and bearded axe. Before heavy infantry can even form a shield-wall, we're already over the next moraine ridge!"

---

#### 15. Algirdas — Mounted Scout · `cavalry-algirdas`
*Western Fields, Nobleman's Estate & Mosiężysko Meadow*

- **PL (`Algirdas — konny zwiadowca`)**
  - **Powitanie**: „O świcie we mgle już myślałem, że z zachodu idzie wrogi podjazd... ale okazało się, że to trzy krowy sąsiada uciekły na jęczmień. Na szczęście nie zapaliłem jeszcze ognia sygnałowego!”
  - **Opcja 1**: „Czego pilnujesz na tych zachodnich polach?”
    - **Odpowiedź**: „Zagonów ze zbożem, drogi do zagrody możnego i spokoju nad Mosiężyskiem. Jak obcy jeździec pojawi się przy Jeziorze Tchliczysko, mój koń pędzi do bramy, zanim zdążą zsiąść z siodeł.”
  - **Opcja 2**: „Dlaczego zwalniasz konia przy Mosiężysku?”
    - **Odpowiedź**: „Z szacunku dla przodków. Na tych kamiennych brukach spoczywają prochy naszych wojów i starszyzny — nawet najlepszy zwiadowca nie galopuje po świętym miejscu.”
- **EN (`Algirdas — Mounted Scout`)**
  - **Greeting**: "In the dawn mist I swore a raiding column was coming from the west... turned out to be three runaway cows munching the barley. Good thing I didn't light the signal beacon!"
  - **Choice 1**: "What are you watching out here on the western slopes?"
    - **Reply**: "The grain strips, the approach to the Nobleman's Estate, and quiet over Mosiężysko. If strange riders skirt Lake Tchliczysko, my horse reaches the gate before they can even dismount."
  - **Choice 2**: "Why do you slow your horse near Mosiężysko?"
    - **Reply**: "Out of respect for the ancestors. Our warriors' and elders' ashes rest across those stone settings — even a scout in a hurry never gallops over sacred ground."

---

#### 16. Mindaugas — Eastern Outrider · `cavalry-mindaugas`
*Eastern Pond Settlement (Site 3b) & Frontier Rampart (Site 12)*

- **PL (`Mindaugas — wschodni podjazd`)**
  - **Powitanie**: „Przejechałem właśnie od bramy południowo-wschodniej przez osadę nad oczkiem wodnym aż pod wał na przesmyku Czajewszczyzna. Spokój — tylko kaczki robią zamieszanie!”
  - **Opcja 1**: „Po co wam osobny wał aż na stanowisku 12?”
    - **Odpowiedź**: „Spójrz na mapę: jezioro Szurpiły z południa, Jegłówek z północy, a między nimi wąski przesmyk lądu. Jeden kamienno-ziemny wał z bramą zamyka całą wschodnią drogę jak korek w dzbanie!”
  - **Opcja 2**: „Jak żyje się ludziom w osadzie wschodniej?”
    - **Odpowiedź**: „Wygodnie! Mają własne polodowcowe oczko wodne dla bydła, blisko na pola jęczmienia i żyta, a w razie alarmu pięć minut drogi pod ochronę dolnej bramy grodu.”
- **EN (`Mindaugas — Eastern Outrider`)**
  - **Greeting**: "Just rode from the Southeast Gate past the kettle-pond homesteads all the way to the frontier wall at Site 12. All quiet — unless you count some very loud ducks!"
  - **Choice 1**: "Why build a whole separate rampart way out at Site 12?"
    - **Reply**: "Check the map: Lake Szurpiły to the south, Lake Jegłówek to the north, and one narrow land neck in between. A single stone-and-earth barrier with a gate plugs the entire eastern approach like a cork in a jug!"
  - **Choice 2**: "What's life like in the Eastern Pond Settlement?"
    - **Reply**: "Cozy! They have their own glacial kettle pond for livestock, barley and rye strips right next door, and a five-minute dash to the Lower Southeast Gate if the watchtower horn blows."

---

#### 17. Naras — Lake Szurpiły Fisherman · `fisherman-szurpily-pier`
*Lake Szurpiły East Pier*

- **PL (`Rybak Naras — pomost nad jeziorem Szurpiły`)**
  - **Powitanie**: „*Cii!* Przed chwilą miałem na haku szczupaka taaakiego długiego — prawie jak dłubanka! No dobra, może jak pół dłubanki... ale uciekł, bo ktoś głośno tupał po pomoście!”
  - **Opcja 1**: „Czym jeszcze łowicie ryby poza wędką?”
    - **Odpowiedź**: „Wielkimi konopnymi sieciami! Na dole wiążemy otoczaki polodowcowe jako ciężarki, a po połowie suszymy sieci na drewnianych kozłach i wędzimy okonie oraz szczupaki na kamiennych paleniskach.”
  - **Opcja 2**: „Co to za zalesiony półwysep tam w wodzie?”
    - **Odpowiedź**: „Pustelnia! Łączy go z lądem drewniana grobla na palach. Ciche miejsce między drzewami i wodą — idealne na schronienie, obserwację jeziora i zadumę w świętym gaju.”
- **EN (`Naras — Lake Szurpiły Fisherman`)**
  - **Greeting**: "*Shhh!* Just had a pike THIS big on my line — nearly as long as a dugout canoe! Alright, maybe half a canoe... and it bolted because somebody stomped onto the pier!"
  - **Choice 1**: "Do you fish mostly with rods, or with nets too?"
    - **Reply**: "Big woven hemp drag-nets! We tie smooth glacial pebbles along the bottom as sinkers, dry the nets on wooden A-frames onshore, and smoke pike and perch over stone-ringed hearths."
  - **Choice 2**: "What's that wooded peninsula jutting into the lake?"
    - **Reply**: "Pustelnia! A timber-piling causeway links it to the mainland. Quiet trees surrounded by water — good for watching the lake approaches, taking shelter, or respecting the old lakeside grove."

---

#### 18. Gediminas — Lake Kluczysko Fisherman · `fisherman-kluczysko-pier`
*Lake Kluczysko Boat Landing*

- **PL (`Gediminas z Kluczyska`)**
  - **Powitanie**: „Jezioro Szurpiły jest dla tych, co lubią tłumy. Tutaj nad Kluczyskiem woda jest głęboka, ciemna i trzy metry wyżej — dlatego ryby są tu bardziej tajemnicze, a przynajmniej tak mówię, gdy nic nie bierze.”
  - **Opcja 1**: „Naprawdę Kluczysko leży trzy metry wyżej niż Szurpiły?”
    - **Odpowiedź**: „Dokładnie trzy metry i kawałek! To polodowcowe jezioro wytopiskowe — właśnie ta różnica poziomów pozwala wodzie spływać przekopem pod mostem w stronę jeziora Szurpiły.”
  - **Opcja 2**: „Sam wydrążyłeś te łodzie przy pomoście?”
    - **Odpowiedź**: „Dłubanki z jednego dębowego pnia! Wypala się środek żarem i wybiera ciosłem. Pływa lekko jak kaczka — tylko nie wstawaj w niej nagle, jeśli nie chcesz sprawdzić, jak zimne jest dno!”
- **EN (`Gediminas of Kluczysko`)**
  - **Greeting**: "Lake Szurpiły is for folks who like crowds. Here on Kluczysko the water is deep, dark, and three meters higher — makes the fish moodier, or at least that's my excuse when nothing bites."
  - **Choice 1**: "Is Lake Kluczysko really three meters higher than Lake Szurpiły?"
    - **Reply**: "Three meters and a handspan! It's a glacial kettle lake — that exact height difference is why water flows down through the carved defensive canal beneath the bridge toward Lake Szurpiły."
  - **Choice 2**: "Did you carve those canoes tied to the jetty?"
    - **Reply**: "Hollowed from a single oak trunk! We char the core with embers and adze it smooth. Glides like a duck — just don't stand up suddenly unless you fancy testing how cold the kettle bottom is!"

---

### 4.4. Secondary Named NPC Groups (Shared Humorous–Educational Dialogue Pools)

To ensure **every** named NPC in the world responds meaningfully when approached (and lights up on the minimap when in range/conversation), the remaining named inhabitants use personalized headers (`<Name> — <Role>`) paired with rotating witty, historically grounded bilingual exchanges:

1. **Rampart Gallery Sentries** (*Tautmantas, Rimgaudas, Narimantas, Butvydas, Žvelgaitis, Vaišvilkas, Karijotas, Girdenis, Tautvilas, Mantvydas*):
   - *PL*: „Z tej galerii na wale skrzyniowym widać cztery jeziora naraz — widok lepszy niż u niejednego księcia, tylko wiatr podwiewa pod płaszcz!” / „Drewniane skrzynie wypchane ziemią i głazami nie boją się ani taranu, ani deszczu. Jedyny wróg na warcie? Zasnąć na stojąco!”
   - *EN*: "Four glacial lakes in one sweep from this box-timber fighting gallery — best view in Yotvingia, though the wind bites right through a wool cloak!" / "Earth-and-boulder timber cribs shrug off rams and rain alike. The only real enemy on gallery watch? Falling asleep standing up!"
2. **Watchtower Signal Lookouts** (*Giedrius, Šarūnas, Vytenis, Butegeidis*):
   - *PL*: „Mam tu stos suchej smolnej sosny na ogień sygnałowy. Zasada jest prosta: jak widzisz obcych jeźdźców — podpalasz. Jak przypadkiem podpalisz przez wronę — sprzątasz majdan przez miesiąc!”
   - *EN*: "Dry resinous pine stacked and ready for the signal beacon. Simple rule: spot enemy riders, light the fire. Light it by mistake over a flock of crows, sweep the citadel yard for a month!"
3. **Outer Mounted Patrols** (*Vykis, Kęsgaila, Jaunutis, Lubartas*):
   - *PL*: „Objazd zewnętrzny to najlepsza służba: zero kłótni na targu, świeże powietrze z puszczy i nikt nie każe nosić worków ze zbożem. Tylko koń zawsze chce skręcić w owies!”
   - *EN*: "Outer cavalry patrol is the finest duty in Szurpiły: no market haggling, fresh pine air, and nobody asks you to haul grain sacks. If only my horse didn't keep steering into the oat fields!"
4. **Village Children** (*Vytautas, Aldona, Dovydas, Laima, Žygis, Danutė, Rasa, Eglė, Povilas, Giedrė, Lukas, Aušra, Tomas*):
   - *PL*: „Nie zatrzymuj mnie, bawimy się w berka — jak mnie dogonią, będę musiał nieść chrust do chaty!” / „Karmię kury i noszę glinę garncarzowi, a potem lecimy patrzeć, jak rybacy ciągną sieci. Dorosłym ciągle się spieszy!”
   - *EN*: "Don't block the boardwalk, we're playing tag — if they catch me, I have to haul kindling!" / "Feeding chickens and fetching clay for the potter now, then we're running down to watch the fishermen haul nets. Grown-ups always look so serious!"

---

## 5. Technical Architecture (Rust + Bevy 0.20 — Native Vulkan & WebAssembly/WebGL2)

*(The legacy Babylon.js/Vite browser prototype is archived under git tag `v1-babylon-demo`.)*

```text
crates/
  szurpily-domain/            # Pure Rust (zero Bevy dependency) — strict TDD
    src/
      coordinates.rs          # EPSG:2180 <-> MapPoint <-> Bevy WorldPoint, 16 landmarks, 4 lakes
      terrain.rs              # Lossless uint16 GUGiK LiDAR DTM (1m core + 4m outer), water & slope queries
      canal.rs                # Carved 1270 przekop channel profile & water slope
      hillfort.rs             # Góra Zamkowa double box-timber ramparts, asymmetric NE gate, oak bridge
      settlement.rs           # Site 4 Targowisko & Podgrodzie, Noble Estate, Site 3b, Site 12, 30 crop fields
      architecture.rs         # Metric building specs, sloped foundation seating, local<->map transforms
      forest.rs               # 5-species Baltic forest & clearing masks
      waterfront.rs           # Piers, dugout canoes, A-frame net racks, fish-smoking hearths, Pustelnia
      props.rs                # Market stalls, carts, barrels, apiary hives, walkable_surface_y
      collision.rs            # Solid 2D ground-walk / NPC obstacles & 3D collision-safe flight bounds
      controls.rs             # Walk / Water-float / Free-Fly kinematics & keybindings
      npcs.rs                 # 72 1270 AD NPCs (incl. Chief Šjurpa), attire specs, patrols & dialogue hooks
      dialogue.rs             # [Planned] Bilingual PL/EN humorous-educational dialogue trees & topic lookup
      animals.rs              # 42 animated horses, cattle, sheep, swine, chickens & waterbirds
      minimap.rs              # Top-down hillshaded minimap baking, POI markers & live named-NPC projection
      lore.rs                 # Source-verified bilingual PL/EN historical area descriptions
      i18n.rs                 # Bilingual PL/EN localization, browser locale detection & natural EN place names
      presets.rs              # 10 canonical historical viewpoints & capture presets
  szurpily-app/               # Rust + Bevy 0.20 Vulkan & WASM/WebGL2 renderer
    src/
      main.rs                 # App bootstrap, native CLI & WASM web startup
      scene.rs                # Baltic golden-hour atmosphere, CSM shadows, ACES tonemapping
      terrain_builder.rs      # Core + outer stitched terrain & custom PBR/water shaders
      architecture.rs         # Parametric multi-part notched-log, thatch, stone & timber kit
      hillfort.rs             # Rampart rings, gatehouses, cobbled road, bridge & majdan
      settlement.rs           # Homesteads, stalls, smithy, kiln, crop strips, Mosiężysko & Site 12
      waterfront.rs           # Piers, canoes, net racks & smoking hearths
      foliage.rs              # 5-species Baltic forest & wind-sway grass
      props.rs                # Storytelling micro-props & optional .glb overrides
      npcs.rs                 # Articulated 1270 characters, Chief Šjurpa regalia, animations & glTF horses
      animals.rs              # Rigged CC0 glTF & procedural livestock/waterbirds
      camera.rs               # Walk / Water / Free-Fly controller, mouse-look & touch controls
      minimap.rs              # Top-right historical minimap HUD with player cone, POIs & named-NPC highlights
      hud.rs                  # Bilingual HUD, area lore card, touch controls & [Planned] NPC dialogue UI
      headless.rs             # Deterministic 1280×720 Vulkan screenshot capture CLI
web/                          # GitHub Pages WASM wrapper (auto-detected PL/EN splash & controls)
assets/
  gis/                        # Committed GUGiK LiDAR binaries & metadata
  generated/                  # Baltic foliage cards & 1270 historical textures
  manifest.toml               # Reproducible CC0 ambientCG & Poly Haven photoscan manifest
  models/{props,npcs}/        # Optional zero-code drop-in metric .glb overrides
scripts/                      # GIS/asset fetchers & WASM dist packager
```

### Verification & Visual QA Strategy
Every slice is verified before merge via:
1. `cargo test --workspace` — pure-domain & integration unit tests (TDD, `#![deny(warnings)]`).
2. `cargo clippy --workspace --all-targets -- -D warnings` — zero warnings.
3. Headless Vulkan screenshot capture (`cargo run --release -p szurpily-app -- --capture-all --out-dir qa_output`) with zero Vulkan/runtime errors, visually inspected against `references/images/` and GUGiK LiDAR.
4. WebAssembly (`wasm32-unknown-unknown`) build & GitHub Pages deployment verification.
