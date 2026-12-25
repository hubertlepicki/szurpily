import { readFileSync } from "node:fs"
import { describe, expect, it } from "vitest"
import metadata from "../public/terrain/szurpily_dem_meta.json"
import {
  MORPH_DURATION_SECONDS,
  START_YEAR,
  TARGET_YEAR,
  computeMedievalEmergence,
  computeModernForestScale,
  easeInOutCubic,
  formatEraYear,
  initialMorphSnapshot,
  interpolateYear,
  reduceMorph,
  sampleCinematicCamera,
  toControllerMode,
} from "../src/world/morphState"
import { TerrainSampler } from "../src/world/terrainSampler"

const file = readFileSync(new URL("../public/terrain/szurpily_heightmap_256.bin", import.meta.url))
const heights = Uint16Array.from({ length: file.length / 2 }, (_, i) => file.readUInt16LE(i * 2))
const terrain = new TerrainSampler(heights, metadata)

const summit = { x: 23, z: 230 }
const market = { x: -104, z: -13 }
const bridge = { x: -42, z: 94 }
const kluczysko = { x: -162, z: 122 }
const szurpilyLake = { x: 108, z: 32 }

describe("the rewind from 2026 to 1270", () => {
  it("names the modern year, the Yotvingian year, and a seven-second flight", () => {
    expect(START_YEAR).toBe(2026)
    expect(TARGET_YEAR).toBe(1270)
    expect(MORPH_DURATION_SECONDS).toBe(7)
  })

  it("reads 2026 at the start, 1270 at the end, and about 1686 halfway through the morph view", () => {
    expect(interpolateYear(0)).toBe(2026)
    expect(interpolateYear(1)).toBe(1270)
    expect(interpolateYear(-0.4)).toBe(2026)
    expect(interpolateYear(2)).toBe(1270)
    expect(interpolateYear(Number.NaN)).toBe(2026)
    expect(interpolateYear(0.5)).toBeCloseTo(1648, 5)
    expect(Math.round(interpolateYear(0.45))).toBe(1686)
  })

  it("prints the live year as 2026, then as an AD year once the rewind leaves the present", () => {
    expect(formatEraYear(2026)).toBe("2026")
    expect(formatEraYear(interpolateYear(0.45))).toBe("1686 AD")
    expect(formatEraYear(1270)).toBe("1270 AD")
  })

  it("eases in and out so the flight starts and settles gently", () => {
    expect(easeInOutCubic(0)).toBe(0)
    expect(easeInOutCubic(1)).toBe(1)
    expect(easeInOutCubic(0.5)).toBeCloseTo(0.5, 5)
    expect(easeInOutCubic(0.25)).toBeLessThan(0.25)
    expect(easeInOutCubic(0.75)).toBeGreaterThan(0.75)
    expect(easeInOutCubic(-1)).toBe(0)
    expect(easeInOutCubic(3)).toBe(1)
  })
})

describe("forest clearing and the return of the settlement", () => {
  it("holds today's canopy at full size, then shrinks it away by the two-thirds mark", () => {
    expect(computeModernForestScale(0)).toBe(1)
    expect(computeModernForestScale(0.34)).toBeCloseTo(0.5, 5)
    expect(computeModernForestScale(0.5)).toBeLessThan(0.2)
    expect(computeModernForestScale(0.68)).toBe(0)
    expect(computeModernForestScale(1)).toBe(0)
    expect(computeModernForestScale(1.4)).toBe(0)
    let previous = computeModernForestScale(0)
    for (let step = 1; step <= 16; step++) {
      const scale = computeModernForestScale((0.68 * step) / 16)
      expect(scale).toBeLessThan(previous)
      previous = scale
    }
  })

  it("keeps the medieval hillfort and settlement hidden until the rewind is underway", () => {
    expect(computeMedievalEmergence(0)).toBe(0)
    expect(computeMedievalEmergence(0.25)).toBe(0)
    expect(computeMedievalEmergence(0.92)).toBe(1)
    expect(computeMedievalEmergence(1)).toBe(1)
    expect(computeMedievalEmergence(-1)).toBe(0)
    const midpoint = 0.25 + (0.92 - 0.25) / 2
    expect(computeMedievalEmergence(midpoint)).toBeCloseTo(0.5, 5)
    expect(computeMedievalEmergence(0.4)).toBeGreaterThan(0)
    expect(computeMedievalEmergence(0.4)).toBeLessThan(0.5)
  })
})

describe("the cinematic flight into Targowisko", () => {
  const start = sampleCinematicCamera(0, terrain)
  const middle = sampleCinematicCamera(0.45, terrain)
  const end = sampleCinematicCamera(1, terrain)

  it("opens on a bird's-eye that still holds Castle Hill, the market, Kluczysko, and Lake Szurpiły", () => {
    expect(start.position.y).toBeGreaterThan(200)
    const framed = [summit, market, kluczysko, szurpilyLake]
    for (const place of framed) {
      const height = terrain.getMorphedElevationAt(place.x, place.z, 0)
      expect(angleFromView(start, { x: place.x, y: height, z: place.z })).toBeLessThan(0.72)
    }
  })

  it("is partway down at the morph preset, still above the hill", () => {
    expect(middle.position.y).toBeLessThan(start.position.y - 40)
    expect(middle.position.y).toBeGreaterThan(end.position.y + 40)
  })

  it("lands at eye level in the market, looking north-northeast toward the bridge and Castle Hill", () => {
    expect(end.position.x).toBeCloseTo(market.x, 5)
    expect(end.position.z).toBeCloseTo(market.z, 5)
    expect(end.position.y).toBeCloseTo(terrain.getMorphedElevationAt(market.x, market.z, 1) + 1.7, 5)
    expect(Math.hypot(end.target.x - bridge.x, end.target.z - bridge.z)).toBeLessThan(8)
    const bearing = Math.atan2(end.target.x - end.position.x, end.target.z - end.position.z)
    expect(bearing).toBeGreaterThan((15 * Math.PI) / 180)
    expect(bearing).toBeLessThan((45 * Math.PI) / 180)
    const summitBearing = Math.atan2(summit.x - end.position.x, summit.z - end.position.z)
    expect(Math.abs(summitBearing - bearing)).toBeLessThan((12 * Math.PI) / 180)
  })
})

describe("aerial, morphing, and grounded states", () => {
  it("plays from the 2026 aerial, through the rewind, into 1270, then back to an aerial scrub", () => {
    let state = initialMorphSnapshot(0)
    expect(state.mode).toBe("aerial_2026")
    expect(state.progress).toBe(0)
    expect(toControllerMode(state.mode)).toBe("aerial")

    state = reduceMorph(state, { type: "start" })
    expect(state.mode).toBe("morphing")
    expect(toControllerMode(state.mode)).toBe("morphing")

    state = reduceMorph(state, { type: "tick", dt: 3.5 })
    expect(state.mode).toBe("morphing")
    expect(state.progress).toBeCloseTo(0.5, 5)
    expect(state.year).toBeCloseTo(interpolateYear(0.5), 5)

    state = reduceMorph(state, { type: "tick", dt: 10 })
    expect(state.mode).toBe("ground_1270")
    expect(state.progress).toBe(1)
    expect(state.year).toBe(1270)
    expect(toControllerMode(state.mode)).toBe("exploring")

    state = reduceMorph(state, { type: "enterAerial" })
    expect(state.mode).toBe("aerial")
    expect(state.progress).toBe(1)
    expect(toControllerMode(state.mode)).toBe("aerial")

    state = reduceMorph(state, { type: "scrub", t: 0.45 })
    expect(state.mode).toBe("aerial")
    expect(state.progress).toBeCloseTo(0.45, 5)
    expect(Math.round(state.year)).toBe(1686)
  })

  it("ignores the era slider unless the view is aerial, and can skip straight to 1270", () => {
    const playing = reduceMorph(initialMorphSnapshot(0), { type: "start" })
    expect(reduceMorph(playing, { type: "scrub", t: 0.2 }).progress).toBe(0)
    const grounded = reduceMorph(playing, { type: "skip" })
    expect(grounded.mode).toBe("ground_1270")
    expect(grounded.progress).toBe(1)
    expect(reduceMorph(grounded, { type: "scrub", t: 0.2 }).mode).toBe("ground_1270")
    expect(reduceMorph(grounded, { type: "tick", dt: 1 }).progress).toBe(1)
  })

  it("opens a partial rewind in the aerial scrub instead of the 2026 title state", () => {
    const mid = initialMorphSnapshot(0.45)
    expect(mid.mode).toBe("aerial")
    expect(mid.progress).toBeCloseTo(0.45, 5)
    expect(Math.round(mid.year)).toBe(1686)
    expect(initialMorphSnapshot(1).mode).toBe("ground_1270")
    expect(initialMorphSnapshot(Number.NaN).mode).toBe("aerial_2026")
  })

  it("pauses a running rewind back into the aerial scrub without moving the year", () => {
    const started = reduceMorph(initialMorphSnapshot(0), { type: "start" })
    const midway = reduceMorph(started, { type: "tick", dt: 7 * 0.45 })
    const paused = reduceMorph(midway, { type: "enterAerial" })
    expect(paused.mode).toBe("aerial")
    expect(paused.progress).toBeCloseTo(0.45, 5)
    expect(reduceMorph(paused, { type: "start" }).mode).toBe("morphing")
  })
})

function angleFromView(
  camera: { position: { x: number, y: number, z: number }, target: { x: number, y: number, z: number } },
  point: { x: number, y: number, z: number },
) {
  const forward = unit(sub(camera.target, camera.position))
  const toward = unit(sub(point, camera.position))
  const dot = clamp(forward.x * toward.x + forward.y * toward.y + forward.z * toward.z, -1, 1)
  return Math.acos(dot)
}

function sub(a: { x: number, y: number, z: number }, b: { x: number, y: number, z: number }) {
  return { x: a.x - b.x, y: a.y - b.y, z: a.z - b.z }
}

function unit(v: { x: number, y: number, z: number }) {
  const length = Math.hypot(v.x, v.y, v.z)
  return { x: v.x / length, y: v.y / length, z: v.z / length }
}

function clamp(value: number, min: number, max: number) {
  return Math.min(max, Math.max(min, value))
}
