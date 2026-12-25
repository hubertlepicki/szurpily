export interface SoundscapeMix {
  wind: number
  birds: number
  market: number
  forge: number
  fire: number
}

const smithy = { x: -84, z: 4 }
const watchtower = { x: 14, z: 232 }
const marketHearth = { x: -104, z: -13 }

const openLanes = new Set([
  "podgrodzie_homesteads",
  "noble_zagroda",
  "canal_wooden_bridge",
  "lower_rampart_road",
])

export function computeSoundscapeMix(
  x: number,
  z: number,
  zoneId: string,
  morphProgress: number,
  mode: string,
  muted: boolean,
): SoundscapeMix {
  if (muted) return { wind: 0, birds: 0, market: 0, forge: 0, fire: 0 }
  if (mode !== "exploring") return { wind: 0.35, birds: 0.15, market: 0, forge: 0, fire: 0 }

  const medieval = clamp01(morphProgress)
  if (zoneId === "gora_zamkowa_hillfort") {
    return {
      wind: 0.75,
      birds: 0.25,
      market: 0,
      forge: 0,
      fire: clamp01(0.7 * near(x, z, watchtower, 24) * medieval),
    }
  }
  if (zoneId === "targowisko_market") {
    return {
      wind: 0.28,
      birds: 0.12,
      market: 0.55,
      forge: clamp01(0.92 * near(x, z, smithy, 32) * medieval),
      fire: clamp01(Math.max(
        0.48 * near(x, z, marketHearth, 16),
        0.62 * near(x, z, smithy, 14),
      ) * medieval),
    }
  }
  if (openLanes.has(zoneId)) {
    return {
      wind: 0.42,
      birds: 0.55,
      market: clamp01(0.28 * near(x, z, marketHearth, 110) * medieval),
      forge: 0,
      fire: 0,
    }
  }
  return {
    wind: 0.48,
    birds: 0.4,
    market: 0,
    forge: 0,
    fire: 0,
  }
}

function near(x: number, z: number, place: { x: number, z: number }, radius: number) {
  if (!Number.isFinite(x) || !Number.isFinite(z)) return 0
  return clamp01(1 - Math.hypot(x - place.x, z - place.z) / radius)
}

function clamp01(value: number) {
  if (!Number.isFinite(value)) return 0
  return Math.min(1, Math.max(0, value))
}
