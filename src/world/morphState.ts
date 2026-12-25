import { landmarks } from "./szurpilyLayout"

export const START_YEAR = 2026
export const TARGET_YEAR = 1270
export const MORPH_DURATION_SECONDS = 7

const forestClearAt = 0.68
const settlementHiddenUntil = 0.25
const settlementPresentAt = 0.92

// Same south vantage as the modern survey orbit: alpha, beta, radius.
const aerialOrbit = { alpha: -1.78, beta: 1.18, radius: 640, x: -20, z: 105 }
const marketSpawn = landmarks.market
const bridgeLook = landmarks.canalCrossing
const eyeHeightMeters = 1.7
const bridgeGazeLiftMeters = 6

export interface Vec3 {
  x: number
  y: number
  z: number
}

export interface CameraFrame {
  position: Vec3
  target: Vec3
}

export interface CinematicSampler {
  getMorphedElevationAt(x: number, z: number, morphProgress: number): number
}

export type MorphMode = "aerial_2026" | "morphing" | "ground_1270" | "aerial"
export type ControllerMode = "aerial" | "morphing" | "exploring"

export interface MorphSnapshot {
  mode: MorphMode
  progress: number
  year: number
}

export type MorphAction =
  | { type: "start" }
  | { type: "tick", dt: number }
  | { type: "enterAerial" }
  | { type: "skip" }
  | { type: "scrub", t: number }

function clamp01(t: number) {
  if (!Number.isFinite(t)) return 0
  return Math.min(1, Math.max(0, t))
}

export function interpolateYear(t: number) {
  return START_YEAR + (TARGET_YEAR - START_YEAR) * clamp01(t)
}

export function formatEraYear(year: number) {
  const rounded = Math.round(year)
  return rounded === START_YEAR ? "2026" : `${rounded} AD`
}

export function easeInOutCubic(t: number) {
  const u = clamp01(t)
  return u < 0.5 ? 4 * u * u * u : 1 - ((-2 * u + 2) ** 3) / 2
}

export function computeModernForestScale(t: number) {
  const u = clamp01(t)
  if (u >= forestClearAt) return 0
  return 1 - easeInOutCubic(u / forestClearAt)
}

export function computeMedievalEmergence(t: number) {
  const u = clamp01(t)
  if (u <= settlementHiddenUntil) return 0
  if (u >= settlementPresentAt) return 1
  return easeInOutCubic((u - settlementHiddenUntil) / (settlementPresentAt - settlementHiddenUntil))
}

export function sampleCinematicCamera(t: number, sampler: CinematicSampler): CameraFrame {
  const u = clamp01(t)
  const eased = easeInOutCubic(u)
  const aerialTarget = {
    x: aerialOrbit.x,
    y: sampler.getMorphedElevationAt(aerialOrbit.x, aerialOrbit.z, 0),
    z: aerialOrbit.z,
  }
  const aerialPosition = orbitPosition(aerialTarget, aerialOrbit.alpha, aerialOrbit.beta, aerialOrbit.radius)
  const ground = {
    position: {
      x: marketSpawn.x,
      y: sampler.getMorphedElevationAt(marketSpawn.x, marketSpawn.z, u) + eyeHeightMeters,
      z: marketSpawn.z,
    },
    target: {
      x: bridgeLook.x,
      y: sampler.getMorphedElevationAt(bridgeLook.x, bridgeLook.z, u) + bridgeGazeLiftMeters,
      z: bridgeLook.z,
    },
  }
  return {
    position: lerpVec(aerialPosition, ground.position, eased),
    target: lerpVec(aerialTarget, ground.target, eased),
  }
}

export function initialMorphSnapshot(progress = 0): MorphSnapshot {
  const t = clamp01(progress)
  if (t >= 1) return { mode: "ground_1270", progress: 1, year: TARGET_YEAR }
  if (t <= 0) return { mode: "aerial_2026", progress: 0, year: START_YEAR }
  return { mode: "aerial", progress: t, year: interpolateYear(t) }
}

export function toControllerMode(mode: MorphMode): ControllerMode {
  if (mode === "morphing") return "morphing"
  if (mode === "ground_1270") return "exploring"
  return "aerial"
}

export function reduceMorph(state: MorphSnapshot, action: MorphAction): MorphSnapshot {
  switch (action.type) {
    case "start":
      if (state.progress >= 1) return grounded()
      if (state.mode === "morphing") return state
      return { ...state, mode: "morphing" }
    case "tick": {
      if (state.mode !== "morphing") return state
      const progress = clamp01(state.progress + action.dt / MORPH_DURATION_SECONDS)
      if (progress >= 1) return grounded()
      return { mode: "morphing", progress, year: interpolateYear(progress) }
    }
    case "enterAerial":
      if (state.mode === "aerial" || state.mode === "aerial_2026") return state
      return { ...state, mode: "aerial" }
    case "skip":
      return grounded()
    case "scrub": {
      if (state.mode !== "aerial" && state.mode !== "aerial_2026") return state
      const progress = clamp01(action.t)
      const mode = state.mode === "aerial_2026" && progress === 0 ? "aerial_2026" : "aerial"
      return { mode, progress, year: interpolateYear(progress) }
    }
  }
}

function grounded(): MorphSnapshot {
  return { mode: "ground_1270", progress: 1, year: TARGET_YEAR }
}

function orbitPosition(target: Vec3, alpha: number, beta: number, radius: number): Vec3 {
  return {
    x: target.x + radius * Math.cos(alpha) * Math.sin(beta),
    y: target.y + radius * Math.cos(beta),
    z: target.z + radius * Math.sin(alpha) * Math.sin(beta),
  }
}

function lerpVec(a: Vec3, b: Vec3, t: number): Vec3 {
  return { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t, z: a.z + (b.z - a.z) * t }
}
