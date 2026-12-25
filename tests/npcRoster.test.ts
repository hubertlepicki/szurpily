import { readFileSync } from "node:fs"
import { describe, expect, it } from "vitest"
import metadata from "../public/terrain/szurpily_dem_meta.json"
import { getBridgeDeckHeightAt } from "../src/world/hillfortPlan"
import { npcRoster, type NpcCategory, type NpcCulture } from "../src/world/npcRoster"
import { type Point } from "../src/world/szurpilyLayout"
import { TerrainSampler } from "../src/world/terrainSampler"

const file = readFileSync(new URL("../public/terrain/szurpily_heightmap_256.bin", import.meta.url))
const heights = Uint16Array.from({ length: file.length / 2 }, (_, i) => file.readUInt16LE(i * 2))
const terrain = new TerrainSampler(heights, metadata)
const playableLimit = 480
const cliffSlope = 1.15

const namedIds = [
  "tautvydas",
  "msciwoj",
  "danylo",
  "gintaras",
  "dobrawa",
  "vykintas",
  "kestutis",
  "skirgaila",
] as const

const cultures: NpcCulture[] = ["yotvingian", "mazovian", "ruthenian"]
const categories: NpcCategory[] = ["trader", "merchant", "craftsman", "captive", "elder", "warrior", "villager"]

function onDryWalkableGround(point: Point, label: string) {
  expect(Math.abs(point.x), label).toBeLessThanOrEqual(playableLimit)
  expect(Math.abs(point.z), label).toBeLessThanOrEqual(playableLimit)
  if (getBridgeDeckHeightAt(point.x, point.z, terrain) !== null) return
  expect(terrain.getWaterSurfaceAt(point.x, point.z), label).toBeNull()
  expect(terrain.getSlopeAt(point.x, point.z), label).toBeLessThanOrEqual(cliffSlope)
}

describe("1270 NPC roster", () => {
  it("lists 24 distinct people, with the eight named characters ready to speak", () => {
    expect(npcRoster).toHaveLength(24)
    const ids = npcRoster.map((npc) => npc.id)
    expect(new Set(ids).size).toBe(24)
    for (const id of namedIds) {
      const npc = npcRoster.find((entry) => entry.id === id)
      expect(npc, id).toBeDefined()
      expect(npc?.interactable, id).toBe(true)
    }
    expect(npcRoster.filter((npc) => npc.interactable)).toHaveLength(8)
  })

  it("includes Yotvingian, Mazovian, and Ruthenian people in every key social role", () => {
    for (const culture of cultures) {
      expect(npcRoster.some((npc) => npc.culture === culture), culture).toBe(true)
    }
    for (const category of categories) {
      expect(npcRoster.some((npc) => npc.category === category), category).toBe(true)
    }
  })

  it("keeps every spawn and patrol waypoint on dry walkable ground inside the playable map", () => {
    for (const npc of npcRoster) {
      onDryWalkableGround(npc.spawn, `${npc.id} spawn`)
      for (const [index, point] of npc.waypoints.entries()) {
        onDryWalkableGround(point, `${npc.id} waypoint ${index}`)
      }
    }
  })
})
