# Szurpiły · 1270 AD

Interactive Babylon.js walkthrough of the Yotvingian settlement complex at Szurpiły. The view opens on the modern Suwałki Landscape Park, then morphs the same LiDAR ground into the fortified landscape of 1270: Targowisko market, Podgrodzie homesteads, the canal bridge, and the Góra Zamkowa hillfort.

## Historical and GIS sources

- `chatgpt_story1.md` — narrative brief for the 1270 peak and the people in the market, suburb, and hillfort.
- Marcin Engel, *Jaćwieskie ośrodki grodowe* — hillfort centres, ramparts, and the suburb layout used for the settlement plan.
- Tomasz Żebrowski’s visualizations — massing and timber character of the houses, bridge, and ramparts.
- Polish Geoportal, GUGiK — 1 m LiDAR DTM and orthophoto, cropped into the runtime heightmap and 2026 ground texture under `public/terrain/`.

## Controls

| Input | Action |
| --- | --- |
| WASD or arrow keys | Walk |
| Shift | Sprint |
| Click and drag | Look |
| E | Talk to a nearby person |
| 1, 2, 3 | Choose a dialogue reply |
| Esc | Close dialogue |
| H | Historical notes for the current zone |
| M | Aerial view and the 2026↔1270 era slider |
| V | Mute or restore the procedural soundscape |

The bottom bar repeats these shortcuts. Sound is synthesized in the browser (wind, birds, market, smithy, hearth). It starts after the first click or key press.

## Local development

```bash
npm install
npm run dev
npm test
npm run build
npm run qa:screenshots
```

`npm run dev` serves the Vite app. `npm test` runs the Vitest suite. `npm run build` typechecks and writes `dist/`. `npm run qa:screenshots` previews that build and writes seven 1280×720 frames to `artifacts/screenshots/`:

1. `01-modern-birdseye.png` — modern park
2. `02-mid-morph.png` — era halfway
3. `03-targowisko-market.png` — market
4. `04-npc-dialogue.png` — dialogue
5. `05-podgrodzie-homesteads.png` — homesteads
6. `06-bridge-and-approach.png` — canal bridge
7. `07-hillfort-ramparts-soldiers.png` — hillfort

A single scene still works: `node scripts/capture-screenshots.mjs market`. Each capture fails the run if the page logs a console error, a page error, or a WebGL error.
