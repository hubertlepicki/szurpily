// EPSG:2180 local frame. One unit is one meter, +X east, +Z north, +Y up.
export const WORLD = {
  min: -512, max: 512, size: 1024, eastingOrigin: 753012, northingOrigin: 714512,
  baseWaterElevationMeters: 183.34,
} as const

export interface Point {
  x: number
  z: number
}

export const landmarks = {
  summit: { x: 23, z: 230 },
  upperGate: { x: 48, z: 247 },
  lowerSouthGate: { x: -22, z: 116 },
  lowerSoutheastGate: { x: 90, z: 160 },
  lowerWestCurve: { x: -60, z: 237 },
  canalCrossing: { x: -42, z: 94 },
  southBridgehead: { x: -52, z: 82 },
  market: { x: -104, z: -13 },
  marketEastRampart: { x: -50, z: -18 },
  homesteads: { x: -127, z: -78 },
  nobleZagroda: { x: -162, z: -28 },
} as const

// Interior seeds locate each connected basin in the cropped DEM.
export const lakes = {
  szurpily_czarne: { name: "Szurpiły / Czarne", elev_m: 183.34, world_y: 0, seeds: [{ x: 108, z: 32 }, { x: 0, z: -400 }] },
  jeglowek: { name: "Jegłówek", elev_m: 185.28, world_y: 1.94, seeds: [{ x: 68, z: 462 }] },
  kluczysko: { name: "Kluczysko", elev_m: 186.65, world_y: 3.31, seeds: [{ x: -162, z: 122 }] },
  tchliczysko: { name: "Tchliczysko", elev_m: 186.70, world_y: 3.36, seeds: [{ x: -292, z: 482 }] },
} as const

const zones = {
  market: { id: "targowisko_market", name: "Targowisko Market" },
  homesteads: { id: "podgrodzie_homesteads", name: "Podgrodzie Homesteads" },
  noble: { id: "noble_zagroda", name: "Noble Zagroda" },
  bridge: { id: "canal_wooden_bridge", name: "Canal & Wooden Bridge" },
  rampart: { id: "lower_rampart_road", name: "Lower Rampart Road" },
  hillfort: { id: "gora_zamkowa_hillfort", name: "Gora Zamkowa Hillfort" },
  landscape: { id: "surrounding_lakes_forest", name: "Surrounding Lakes & Forest" },
} as const

export type Zone = (typeof zones)[keyof typeof zones]

function ellipse(x: number, z: number, center: Point, rx: number, rz: number) {
  return ((x - center.x) / rx) ** 2 + ((z - center.z) / rz) ** 2
}

// Approximate activity areas around the surveyed landmarks, in local meters.
export function classifyZone(x: number, z: number, isWater: boolean): Zone {
  if (isWater) return zones.landscape
  if (ellipse(x, z, landmarks.summit, 42, 30) <= 1) return zones.hillfort
  const road = ellipse(x, z, { x: 18, z: 224 }, 82, 110)
  if (road >= 0.78 && road <= 1.32) return zones.rampart
  if (ellipse(x, z, landmarks.canalCrossing, 20, 25) <= 1) return zones.bridge
  if (ellipse(x, z, landmarks.nobleZagroda, 23, 24) <= 1) return zones.noble
  if (ellipse(x, z, landmarks.market, 56, 38) <= 1) return zones.market
  if (ellipse(x, z, landmarks.homesteads, 65, 50) <= 1) return zones.homesteads
  return zones.landscape
}
