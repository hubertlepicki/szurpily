import { describe, expect, it } from "vitest"
import { computeSoundscapeMix, type SoundscapeMix } from "../src/world/soundscapeMix"

const smithy = { x: -84, z: 4 }
const watchtower = { x: 14, z: 232 }
const market = { x: -104, z: -13 }
const channels = ["wind", "birds", "market", "forge", "fire"] as const

function mix(
  x: number,
  z: number,
  zoneId: string,
  morphProgress = 1,
  mode: "aerial" | "exploring" | "morphing" = "exploring",
  muted = false,
) {
  return computeSoundscapeMix(x, z, zoneId, morphProgress, mode, muted)
}

function expectUnitInterval(gains: SoundscapeMix) {
  for (const channel of channels) {
    expect(gains[channel]).toBeGreaterThanOrEqual(0)
    expect(gains[channel]).toBeLessThanOrEqual(1)
  }
}

describe("soundscape mix", () => {
  it("zeros every channel when the listener mutes the settlement", () => {
    const gains = mix(market.x, market.z, "targowisko_market", 1, "exploring", true)
    expect(gains).toEqual({ wind: 0, birds: 0, market: 0, forge: 0, fire: 0 })
  })

  it("keeps an aerial view to a light breeze and distant birds", () => {
    const gains = mix(0, 0, "surrounding_lakes_forest", 0, "aerial")
    expect(gains.wind).toBeCloseTo(0.35, 2)
    expect(gains.birds).toBeCloseTo(0.15, 2)
    expect(gains.market).toBe(0)
    expect(gains.forge).toBe(0)
    expect(gains.fire).toBe(0)
  })

  it("raises hilltop wind and lights the beacon only beside the watchtower", () => {
    const crest = mix(watchtower.x, watchtower.z, "gora_zamkowa_hillfort")
    const rampart = mix(70, 160, "gora_zamkowa_hillfort")
    expect(crest.wind).toBeCloseTo(0.75, 2)
    expect(crest.birds).toBeCloseTo(0.25, 2)
    expect(crest.market).toBe(0)
    expect(crest.forge).toBe(0)
    expect(crest.fire).toBeGreaterThan(0.5)
    expect(rampart.wind).toBeCloseTo(0.75, 2)
    expect(rampart.fire).toBe(0)
    expect(rampart.market).toBe(0)
    expect(rampart.forge).toBe(0)
  })

  it("fills the market with bustle and brings the smithy forward beside Gintaras", () => {
    const square = mix(market.x, market.z, "targowisko_market")
    const anvil = mix(smithy.x, smithy.z, "targowisko_market")
    expect(square.wind).toBeCloseTo(0.28, 2)
    expect(square.market).toBeCloseTo(0.55, 2)
    expect(square.forge).toBeLessThan(0.4)
    expect(square.fire).toBeGreaterThan(0.3)
    expect(anvil.forge).toBeGreaterThan(0.8)
    expect(anvil.forge).toBeGreaterThan(square.forge)
    expect(anvil.fire).toBeGreaterThan(0.4)
    expect(anvil.market).toBeCloseTo(0.55, 2)
  })

  it("keeps homesteads, the noble yard, the bridge, and the rampart road breezy with birds", () => {
    const places = [
      ["podgrodzie_homesteads", -127, -78],
      ["noble_zagroda", -162, -28],
      ["canal_wooden_bridge", -42, 94],
      ["lower_rampart_road", 18, 200],
    ] as const
    for (const [zoneId, x, z] of places) {
      const gains = mix(x, z, zoneId)
      expect(gains.wind, zoneId).toBeCloseTo(0.42, 2)
      expect(gains.birds, zoneId).toBeCloseTo(0.55, 2)
      expect(gains.forge, zoneId).toBe(0)
    }
    expect(mix(-127, -78, "podgrodzie_homesteads").market).toBeGreaterThan(0.05)
    expect(mix(-127, -78, "podgrodzie_homesteads").market).toBeLessThan(0.25)
    expect(mix(18, 200, "lower_rampart_road").market).toBe(0)
  })

  it("keeps every channel inside the unit interval", () => {
    const samples = [
      mix(smithy.x, smithy.z, "targowisko_market"),
      mix(watchtower.x, watchtower.z, "gora_zamkowa_hillfort", 0.2),
      mix(-400, 400, "surrounding_lakes_forest", 2, "morphing"),
      mix(Number.NaN, 0, "targowisko_market"),
    ]
    for (const gains of samples) expectUnitInterval(gains)
  })
})
