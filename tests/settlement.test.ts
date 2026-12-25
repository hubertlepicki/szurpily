import { readFileSync } from "node:fs"
import { describe, expect, it } from "vitest"
import metadata from "../public/terrain/szurpily_dem_meta.json"
import { CollisionSystem } from "../src/player/collisionSystem"
import { landmarks } from "../src/world/szurpilyLayout"
import {
  marketToBridge,
  planSettlement,
  registerSettlementColliders,
  type Footprint,
} from "../src/world/settlementPlan"
import { TerrainSampler } from "../src/world/terrainSampler"

const file = readFileSync(new URL("../public/terrain/szurpily_heightmap_256.bin", import.meta.url))
const heights = Uint16Array.from({ length: file.length / 2 }, (_, i) => file.readUInt16LE(i * 2))
const terrain = new TerrainSampler(heights, metadata)
const bodyRadius = 0.36

function solids(plan = planSettlement()) {
  return plan.footprints.filter((site) => site.solid)
}

function ofKind(kind: Footprint["kind"]) {
  return planSettlement().footprints.filter((site) => site.kind === kind)
}

describe("Targowisko and Podgrodzie placements", () => {
  it("keeps every house, barn, stall, and yard center on dry land", () => {
    const plan = planSettlement()
    const occupied = plan.footprints.filter((site) =>
      site.kind === "house" || site.kind === "barn" || site.kind === "stall" || site.kind === "yard"
      || site.kind === "smithy" || site.kind === "hall" || site.kind === "granary")
    expect(occupied.length).toBeGreaterThan(0)
    for (const site of occupied) {
      expect(terrain.getWaterSurfaceAt(site.x, site.z), site.id).toBeNull()
    }
  })

  it("rings the market with seven stalls and an open smithy, clear of the spawn", () => {
    const stalls = ofKind("stall")
    expect(stalls).toHaveLength(7)
    expect(ofKind("smithy")).toHaveLength(1)
    const smithy = ofKind("smithy")[0]
    expect(smithy.x).toBeCloseTo(-84, 0)
    expect(smithy.z).toBeCloseTo(4, 0)
    for (const site of stalls) {
      const reach = Math.hypot(site.x - landmarks.market.x, site.z - landmarks.market.z)
      expect(reach).toBeGreaterThan(7 + Math.max(site.halfWidth, site.halfDepth))
      expect(reach).toBeLessThan(15.5)
    }
    const smithyReach = Math.hypot(smithy.x - landmarks.market.x, smithy.z - landmarks.market.z)
    expect(smithyReach).toBeGreaterThan(7 + Math.max(smithy.halfWidth, smithy.halfDepth))
  })

  it("rows twelve log houses, six barns, four livestock yards, and the noble zagroda", () => {
    expect(ofKind("house").length).toBeGreaterThanOrEqual(11)
    expect(ofKind("house").length).toBeLessThanOrEqual(13)
    expect(ofKind("barn")).toHaveLength(6)
    const yards = ofKind("yard")
    expect(yards.filter((site) => site.id.startsWith("yard-"))).toHaveLength(4)
    expect(yards.some((site) => site.id === "noble-yard")).toBe(true)
    expect(ofKind("hall")).toHaveLength(1)
    expect(ofKind("granary")).toHaveLength(1)
    const hall = ofKind("hall")[0]
    expect(Math.hypot(hall.x + 162, hall.z + 28)).toBeLessThan(8)
    for (const house of ofKind("house")) {
      expect(house.halfWidth * 2).toBeCloseTo(7, 5)
      expect(house.halfDepth * 2).toBeCloseTo(6, 5)
      expect(house.x).toBeGreaterThanOrEqual(-165)
      expect(house.x).toBeLessThanOrEqual(-75)
      expect(house.z).toBeGreaterThanOrEqual(-130)
      expect(house.z).toBeLessThanOrEqual(25)
    }
    for (const barn of ofKind("barn")) {
      expect(barn.halfWidth * 2).toBeCloseTo(4.5, 5)
      expect(barn.halfDepth * 2).toBeCloseTo(3.5, 5)
    }
  })
})

describe("walking the 1270 settlement", () => {
  const collision = new CollisionSystem()
  registerSettlementColliders(collision, planSettlement(), () => true)

  it("leaves the market spawn unblocked", () => {
    const step = collision.resolveMovement(
      landmarks.market.x, landmarks.market.z,
      landmarks.market.x + 0.6, landmarks.market.z + 0.8,
      bodyRadius, terrain, 1,
    )
    expect(step.blocked).toBe(false)
    expect(step.x).toBeCloseTo(landmarks.market.x + 0.6, 1)
    expect(step.z).toBeCloseTo(landmarks.market.z + 0.8, 1)
  })

  it("walks the boardwalk from Targowisko to the south bridgehead without a stop", () => {
    const spans = marketToBridge()
    expect(spans[0].ax).toBeCloseTo(landmarks.market.x, 5)
    expect(spans[0].az).toBeCloseTo(landmarks.market.z, 5)
    const last = spans[spans.length - 1]
    expect(last.bx).toBeCloseTo(-54, 5)
    expect(last.bz).toBeCloseTo(78, 5)
    let x = spans[0].ax
    let z = spans[0].az
    for (const span of spans) {
      const length = Math.hypot(span.bx - span.ax, span.bz - span.az)
      const steps = Math.max(1, Math.ceil(length / 1.5))
      for (let i = 1; i <= steps; i++) {
        const t = i / steps
        const nx = span.ax + (span.bx - span.ax) * t
        const nz = span.az + (span.bz - span.az) * t
        const step = collision.resolveMovement(x, z, nx, nz, bodyRadius, terrain, 1)
        expect(step.blocked, `${x},${z} -> ${nx},${nz}`).toBe(false)
        x = step.x
        z = step.z
      }
    }
    expect(Math.hypot(x + 54, z - 78)).toBeLessThan(0.8)
  })

  it("stops a walker at a log house wall", () => {
    const house = solids().find((site) => site.kind === "house")!
    const door = house.halfDepth + bodyRadius + 1.2
    const cos = Math.cos(house.rotationY)
    const sin = Math.sin(house.rotationY)
    const fromX = house.x + sin * (door + 2)
    const fromZ = house.z + cos * (door + 2)
    const intoX = house.x
    const intoZ = house.z
    const step = collision.resolveMovement(fromX, fromZ, intoX, intoZ, bodyRadius, terrain, 1)
    expect(step.blocked).toBe(true)
    expect(Math.hypot(step.x - house.x, step.z - house.z)).toBeGreaterThan(house.halfDepth)
  })
})
