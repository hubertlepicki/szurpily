import { readFileSync } from "node:fs"
import { describe, expect, it } from "vitest"
import metadata from "../public/terrain/szurpily_dem_meta.json"
import { CollisionSystem } from "../src/player/collisionSystem"
import { canalWaterLevelAt } from "../src/world/canalProfile"
import {
  getBridgeDeckHeightAt,
  getDefenderRoadHeightAt,
  planHillfort,
  registerHillfortColliders,
} from "../src/world/hillfortPlan"
import { TerrainSampler } from "../src/world/terrainSampler"

const file = readFileSync(new URL("../public/terrain/szurpily_heightmap_256.bin", import.meta.url))
const heights = Uint16Array.from({ length: file.length / 2 }, (_, i) => file.readUInt16LE(i * 2))
const terrain = new TerrainSampler(heights, metadata)
const bodyRadius = 0.4

const route = [
  [-54, 78],
  [-42, 94],
  [-24, 113],
  [-22, 116],
  [22, 135],
  [76, 168],
  [78, 220],
  [60, 244],
  [48, 247],
  [23, 230],
] as const

describe("the timber bridge and Góra Zamkowa ramparts", () => {
  it("holds the canal bridge deck above the water at the carved crossing", () => {
    const deck = getBridgeDeckHeightAt(-42, 94, terrain)
    expect(deck).not.toBeNull()
    expect(deck!).toBeGreaterThan(4)
    expect(deck!).toBeGreaterThan(canalWaterLevelAt(-42, 94) + 1.6)
    expect(getBridgeDeckHeightAt(-42, 120, terrain)).toBeNull()
  })

  it("walks from the south bridgehead across the deck, the gates, and the defender's road into the majdan", () => {
    const collision = new CollisionSystem()
    registerHillfortColliders(collision, () => true)
    collision.addWalkableSurface((x, z) => getBridgeDeckHeightAt(x, z, terrain))
    collision.addWalkableSurface((x, z) => getDefenderRoadHeightAt(x, z, terrain))
    let x: number = route[0][0]
    let z: number = route[0][1]
    for (let index = 1; index < route.length; index++) {
      const [nx, nz] = route[index]
      const length = Math.hypot(nx - x, nz - z)
      const steps = Math.max(1, Math.ceil(length / 1.2))
      for (let step = 1; step <= steps; step++) {
        const t = step / steps
        const tx = x + (nx - x) * t
        const tz = z + (nz - z) * t
        const moved = collision.resolveMovement(x, z, tx, tz, bodyRadius, terrain, 1)
        expect(moved.blocked, `${x.toFixed(1)},${z.toFixed(1)} -> ${tx.toFixed(1)},${tz.toFixed(1)}`).toBe(false)
        x = moved.x
        z = moved.z
      }
    }
    expect(Math.hypot(x - 23, z - 230)).toBeLessThan(1.2)
    expect(getDefenderRoadHeightAt(48, 247, terrain)).not.toBeNull()
  })

  it("stops a walker who tries to cross a solid lower or upper rampart", () => {
    const plan = planHillfort()
    const collision = new CollisionSystem()
    registerHillfortColliders(collision, () => true)
    const lower = plan.lowerWalls.find((wall) => wall.crownExtra === 0 && wall.blocksProbe)
    const upper = plan.upperWalls.find((wall) => wall.crownExtra >= 1.4 && wall.blocksProbe)
    expect(lower).toBeDefined()
    expect(upper).toBeDefined()
    expect(blockedAcross(collision, lower!)).toBe(true)
    expect(blockedAcross(collision, upper!)).toBe(true)
    expect(plan.upperWalls.some((wall) => wall.crownExtra >= 1.4)).toBe(true)
    expect(plan.upperWalls.some((wall) => wall.crownExtra === 0)).toBe(true)
  })
})

function blockedAcross(collision: CollisionSystem, wall: { x1: number, z1: number, x2: number, z2: number }) {
  const mx = (wall.x1 + wall.x2) / 2
  const mz = (wall.z1 + wall.z2) / 2
  const length = Math.hypot(wall.x2 - wall.x1, wall.z2 - wall.z1)
  const nx = -(wall.z2 - wall.z1) / length
  const nz = (wall.x2 - wall.x1) / length
  const step = collision.resolveMovement(mx + nx * 4, mz + nz * 4, mx - nx * 4, mz - nz * 4, bodyRadius, terrain, 1)
  return step.blocked
}
