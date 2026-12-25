import { readFileSync } from "node:fs"
import { describe, expect, it } from "vitest"
import metadata from "../public/terrain/szurpily_dem_meta.json"
import { TerrainSampler } from "../src/world/terrainSampler"

const file = readFileSync(new URL("../public/terrain/szurpily_heightmap_256.bin", import.meta.url))
const heights = Uint16Array.from({ length: file.length / 2 }, (_, i) => file.readUInt16LE(i * 2))
const terrain = new TerrainSampler(heights, metadata)

describe("Szurpiły LiDAR in world meters", () => {
  it("places the Góra Zamkowa summit above its surrounding ramparts", () => {
    expect(terrain.getElevationAt(23, 230)).toBeGreaterThan(43)
    expect(terrain.getElevationAt(23, 230)).toBeLessThan(48)
    expect(terrain.getZoneAt(23, 230)).toEqual({ id: "gora_zamkowa_hillfort", name: "Gora Zamkowa Hillfort" })
  })

  it("places the dry market square on the Targowisko rise", () => {
    expect(terrain.getElevationAt(-104, -13)).toBeGreaterThan(19)
    expect(terrain.getElevationAt(-104, -13)).toBeLessThan(22)
    expect(terrain.getWaterSurfaceAt(-104, -13)).toBeNull()
    expect(terrain.getZoneAt(-104, -13)).toEqual({ id: "targowisko_market", name: "Targowisko Market" })
  })

  it.each([
    [108, 32, 0], [0, -400, 0], [-162, 122, 3.31], [68, 462, 1.94], [-292, 482, 3.36],
  ])("recognises the lake at (%i, %i) with surface Y=%f", (x, z, y) => {
    expect(Math.abs(terrain.getElevationAt(x, z) - y)).toBeLessThan(0.15)
    expect(terrain.getRealElevationMetersAt(x, z)).toBeCloseTo(terrain.getElevationAt(x, z) + 183.34, 8)
    expect(terrain.getWaterSurfaceAt(x, z)).toBe(y)
    expect(terrain.getZoneAt(x, z).id).toBe("surrounding_lakes_forest")
  })

  it("keeps isolated low land dry even at the elevation of Kluczysko", () => {
    expect(terrain.getElevationAt(-378, -382)).toBeCloseTo(3.31, 0)
    expect(terrain.getWaterSurfaceAt(-378, -382)).toBeNull()
  })

  it.each([
    [-127, -78, "podgrodzie_homesteads"], [-162, -28, "noble_zagroda"],
    [-42, 94, "canal_wooden_bridge"], [-22, 116, "lower_rampart_road"],
    [90, 160, "lower_rampart_road"], [-60, 237, "lower_rampart_road"],
    [48, 247, "gora_zamkowa_hillfort"],
  ] as const)("classifies the landmark at (%i, %i)", (x, z, id) => {
    expect(terrain.getZoneAt(x, z).id).toBe(id)
  })
})

describe("runtime grid sampling", () => {
  // A 2 × 2 ramp with cell centers one meter from the map edges.
  const ramp = new TerrainSampler(new Uint16Array([0, 21845, 43690, 65535]), {
    ...metadata, world_size_m: 4, runtime_grid_size: 2, runtime_meters_per_cell: 2,
    min_elev_m: 200, max_elev_m: 206,
  })

  it("interpolates between cell centers with row zero in the north", () => {
    expect(ramp.getRealElevationMetersAt(-1, 1)).toBe(200)
    expect(ramp.getRealElevationMetersAt(0.5, 0.5)).toBe(202.5)
    expect(ramp.getRealElevationMetersAt(2, -2)).toBe(206)
  })

  it("returns the slope angle in radians", () => {
    expect(ramp.getSlopeAt(0, 0)).toBeCloseTo(Math.atan(Math.hypot(1, 2)), 8)
  })

  it("rejects mismatched raster dimensions", () => {
    expect(() => new TerrainSampler(new Uint16Array(1), metadata)).toThrow()
  })
})
