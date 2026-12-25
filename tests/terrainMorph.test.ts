import { readFileSync } from "node:fs"
import { describe, expect, it } from "vitest"
import metadata from "../public/terrain/szurpily_dem_meta.json"
import {
  canalWaterLevelAt,
  clampMorphProgress,
  getWaterBodies,
} from "../src/world/canalProfile"
import { TerrainSampler } from "../src/world/terrainSampler"

const file = readFileSync(new URL("../public/terrain/szurpily_heightmap_256.bin", import.meta.url))
const heights = Uint16Array.from({ length: file.length / 2 }, (_, i) => file.readUInt16LE(i * 2))
const terrain = new TerrainSampler(heights, metadata)

describe("era morph", () => {
  it("clamps the blend to the closed unit interval", () => {
    expect(clampMorphProgress(-0.4)).toBe(0)
    expect(clampMorphProgress(0)).toBe(0)
    expect(clampMorphProgress(0.35)).toBe(0.35)
    expect(clampMorphProgress(1)).toBe(1)
    expect(clampMorphProgress(2.5)).toBe(1)
    expect(clampMorphProgress(Number.NaN)).toBe(0)
    expect(clampMorphProgress(Number.POSITIVE_INFINITY)).toBe(0)
  })

  it("ignores morph values outside 0 and 1 when cutting the isthmus", () => {
    expect(terrain.getCanalDepthOffsetAt(-42, 94, -1)).toBe(0)
    expect(terrain.getMorphedElevationAt(-42, 94, 3)).toBeCloseTo(terrain.getMorphedElevationAt(-42, 94, 1), 6)
  })
})

describe("the 1270 przekop", () => {
  it("leaves the silted 2026 isthmus uncut", () => {
    expect(terrain.getCanalDepthOffsetAt(-42, 94, 0)).toBe(0)
    expect(terrain.getMorphedElevationAt(-42, 94, 0)).toBeCloseTo(terrain.getElevationAt(-42, 94), 6)
    expect(terrain.getCanalDepthOffsetAt(-64, 104, 0)).toBe(0)
    expect(terrain.getCanalDepthOffsetAt(-26, 72, 0)).toBe(0)
  })

  it("cuts the bridge crossing and both mouths below Lake Szurpiły", () => {
    for (const [x, z] of [[-64, 104], [-42, 94], [-26, 72]] as const) {
      const bed = terrain.getMorphedElevationAt(x, z, 1)
      expect(bed).toBeLessThan(0)
      expect(bed).toBeCloseTo(-1.2, 1)
      expect(terrain.getCanalDepthOffsetAt(x, z, 1)).toBeLessThan(0)
    }
  })

  it("opens the ditch partway at the middle of the morph", () => {
    const lidar = terrain.getElevationAt(-42, 94)
    const mid = terrain.getMorphedElevationAt(-42, 94, 0.5)
    const open = terrain.getMorphedElevationAt(-42, 94, 1)
    expect(mid).toBeLessThan(lidar)
    expect(mid).toBeGreaterThan(open)
    expect(terrain.getMorphedElevationAt(-42, 94, 0.25)).toBeGreaterThan(mid)
    expect(terrain.getMorphedElevationAt(-42, 94, 0.75)).toBeLessThan(mid)
  })

  it("does not cut the Góra Zamkowa summit, the Targowisko market, or the lower gate abutment", () => {
    for (const [x, z] of [[23, 230], [-104, -13], [-22, 116]] as const) {
      expect(terrain.getCanalDepthOffsetAt(x, z, 1)).toBe(0)
      expect(terrain.getMorphedElevationAt(x, z, 1)).toBeCloseTo(terrain.getElevationAt(x, z), 6)
    }
  })
})

describe("glacial water bodies", () => {
  it("lists the four lakes at their surveyed surfaces and the przekop at Lake Szurpiły", () => {
    expect(getWaterBodies().map(({ id, kind, worldY }) => [id, kind, worldY])).toEqual([
      ["szurpily_czarne", "lake", 0],
      ["jeglowek", "lake", 1.94],
      ["kluczysko", "lake", 3.31],
      ["tchliczysko", "lake", 3.36],
      ["przekop", "canal", 0],
    ])
    const canal = getWaterBodies().find((body) => body.id === "przekop")
    expect(canal?.bedWorldY).toBeCloseTo(-1.2, 5)
    expect(canal?.bedWorldY).toBeLessThan(canal?.worldY ?? 0)
  })

  it("meets Kluczysko at the west mouth and holds Szurpiły's surface under the bridge", () => {
    expect(canalWaterLevelAt(-64, 104)).toBeCloseTo(3.31, 2)
    expect(canalWaterLevelAt(-42, 94)).toBe(0)
    expect(canalWaterLevelAt(-26, 72)).toBe(0)
  })
})
