import { readFileSync } from "node:fs"
import { describe, expect, it } from "vitest"
import metadata from "../public/terrain/szurpily_dem_meta.json"
import { CollisionSystem } from "../src/player/collisionSystem"
import { getHistoricalNote } from "../src/world/historicalNotes"
import { type Zone } from "../src/world/szurpilyLayout"
import { type TerrainSampler as TerrainSamplerType, TerrainSampler } from "../src/world/terrainSampler"

const file = readFileSync(new URL("../public/terrain/szurpily_heightmap_256.bin", import.meta.url))
const heights = Uint16Array.from({ length: file.length / 2 }, (_, i) => file.readUInt16LE(i * 2))
const terrain = new TerrainSampler(heights, metadata)

const zoneIds = [
  "targowisko_market",
  "podgrodzie_homesteads",
  "noble_zagroda",
  "canal_wooden_bridge",
  "lower_rampart_road",
  "gora_zamkowa_hillfort",
  "surrounding_lakes_forest",
] as const satisfies readonly Zone["id"][]

function openGround(): TerrainSamplerType {
  return {
    getMorphedElevationAt: () => 12,
    getWaterSurfaceAt: () => null,
    getSlopeAt: () => 0.05,
  } as unknown as TerrainSamplerType
}

describe("walls, houses, and gates", () => {
  it("stops at a palisade wall and at a house, and walks through an open gate", () => {
    const walls = new CollisionSystem()
    walls.addWall(0, -6, 0, 6, 0.25)
    const againstWall = walls.resolveMovement(-3, 0, 2, 0, 0.4, openGround(), 1)
    expect(againstWall.blocked).toBe(true)
    expect(againstWall.x).toBeLessThan(-0.5)
    expect(againstWall.x).toBeGreaterThan(-1.2)
    expect(againstWall.z).toBeCloseTo(0, 1)

    const houses = new CollisionSystem()
    houses.addBox(0, 0, 1.5, 1.5)
    const againstHouse = houses.resolveMovement(0, -4, 0, 0, 0.4, openGround(), 1)
    expect(againstHouse.blocked).toBe(true)
    expect(againstHouse.z).toBeLessThan(-1.7)
    expect(againstHouse.z).toBeGreaterThan(-2.4)
    expect(againstHouse.x).toBeCloseTo(0, 1)

    const gate = new CollisionSystem()
    gate.addWall(0, -10, 0, -2, 0.25)
    gate.addWall(0, 2, 0, 10, 0.25)
    const throughGate = gate.resolveMovement(-3, 0, 3, 0, 0.4, openGround(), 1)
    expect(throughGate.blocked).toBe(false)
    expect(throughGate.x).toBeCloseTo(3, 1)
    expect(throughGate.z).toBeCloseTo(0, 1)

    const trees = new CollisionSystem()
    trees.addCircle(0, 0, 1)
    const againstTree = trees.resolveMovement(0, -4, 0, 0, 0.4, openGround(), 1)
    expect(againstTree.blocked).toBe(true)
    expect(againstTree.z).toBeLessThan(-1.2)
    expect(againstTree.z).toBeGreaterThan(-1.8)
  })

  it("slides along a wall when the step comes in on a diagonal", () => {
    const collision = new CollisionSystem()
    collision.addWall(-10, 0, 10, 0, 0.25)
    const slid = collision.resolveMovement(-4, -3, 4, 3, 0.4, openGround(), 1)
    expect(slid.blocked).toBe(true)
    expect(slid.x).toBeGreaterThan(1)
    expect(slid.z).toBeLessThan(-0.45)
    expect(slid.z).toBeGreaterThan(-1.6)
  })

  it("keeps the walker inside the playable ground and off a vertical cliff", () => {
    const collision = new CollisionSystem()
    const edge = collision.resolveMovement(470, 0, 520, 8, 0.4, openGround(), 1)
    expect(edge.blocked).toBe(true)
    expect(edge.x).toBe(480)
    expect(edge.z).toBeCloseTo(8, 1)

    const cliff = {
      getMorphedElevationAt: () => 8,
      getWaterSurfaceAt: () => null,
      getSlopeAt: (x: number) => x >= 1 ? 1.3 : 0.1,
    } as unknown as TerrainSamplerType
    const stopped = collision.resolveMovement(0, 0, 4, 0, 0.4, cliff, 1)
    expect(stopped.blocked).toBe(true)
    expect(stopped.x).toBeLessThan(1)
    expect(stopped.z).toBeCloseTo(0, 1)
  })
})

describe("lakes, the canal, and a bridge deck", () => {
  it("refuses a step into Lake Szurpiły or Lake Kluczysko", () => {
    const collision = new CollisionSystem()
    const szurpily = collision.resolveMovement(108, 140, 108, 32, 0.4, terrain, 1)
    expect(szurpily.blocked).toBe(true)
    expect(szurpily.z).toBeGreaterThan(32)
    expect(terrain.getWaterSurfaceAt(szurpily.x, szurpily.z)).toBeNull()

    const kluczysko = collision.resolveMovement(-162, 220, -162, 122, 0.4, terrain, 1)
    expect(kluczysko.blocked).toBe(true)
    expect(kluczysko.z).toBeGreaterThan(122)
    expect(terrain.getWaterSurfaceAt(kluczysko.x, kluczysko.z)).toBeNull()

    const inland = collision.resolveMovement(108, 130, 112, 140, 0.4, terrain, 1)
    expect(inland.blocked).toBe(false)
    expect(inland.x).toBeCloseTo(112, 1)
    expect(inland.z).toBeCloseTo(140, 1)
  })

  it("blocks the carved canal until a walkable bridge deck is registered over it", () => {
    const open = new CollisionSystem()
    const refused = open.resolveMovement(-70, 78, -15, 100, 0.4, terrain, 1)
    expect(refused.blocked).toBe(true)
    expect(terrain.getMorphedElevationAt(refused.x, refused.z, 1)).toBeGreaterThan(-0.2)

    const bridged = new CollisionSystem()
    bridged.addWalkableSurface((x, z) => {
      const along = (x + 70) / 55
      const across = Math.abs((z - 78) - along * 22)
      if (x >= -72 && x <= -12 && across <= 6) return 6.4
      return null
    })
    const crossed = bridged.resolveMovement(-70, 78, -15, 100, 0.4, terrain, 1)
    expect(crossed.blocked).toBe(false)
    expect(crossed.x).toBeCloseTo(-15, 0)
    expect(crossed.z).toBeCloseTo(100, 0)

    const bed = terrain.getMorphedElevationAt(-42, 94, 1)
    expect(bed).toBeLessThan(-0.5)
    expect(bridged.getWalkableHeightAt(-42, 94, terrain, 1)).toBeGreaterThan(bed + 4)
    expect(open.getWalkableHeightAt(-42, 94, terrain, 1)).toBeCloseTo(bed, 5)
  })
})

describe("historical notes for the seven zones", () => {
  it("returns an English note and a source citation for every zone", () => {
    for (const zoneId of zoneIds) {
      const note = getHistoricalNote(zoneId)
      expect(note.zoneId).toBe(zoneId)
      expect(note.title.trim().length).toBeGreaterThan(3)
      expect(note.eraTag).toMatch(/1270/)
      expect(note.summary.trim().length).toBeGreaterThan(40)
      expect(note.summary).toMatch(/[A-Za-z]{4}/)
      expect(note.source).toMatch(/Engel/)
      expect(note.source).toMatch(/Żebrowski/)
      expect(note.source).toMatch(/Dusburg/)
      expect(note.source).toMatch(/Galician–Volhynian Chronicle/)
    }
  })
})
