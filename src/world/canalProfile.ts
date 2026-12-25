import { lakes, landmarks, type Point } from "./szurpilyLayout"

// Standing water in the ditch matches Lake Szurpiły. The bed sits below that surface.
export const CANAL_BED_WORLD_Y = -1.2
export const CANAL_WATER_WORLD_Y = lakes.szurpily_czarne.world_y

interface CanalNode extends Point {
  bed: number
  halfBed: number
  bank: number
}

// The deep cut is the surveyed isthmus. The outlet continues down the dry valley to Lake Szurpiły.
const nodes: CanalNode[] = [
  { x: -64, z: 104, bed: CANAL_BED_WORLD_Y, halfBed: 6.2, bank: 8.8 },
  { x: -42, z: 94, bed: CANAL_BED_WORLD_Y, halfBed: 6.4, bank: 9.2 },
  { x: -26, z: 72, bed: CANAL_BED_WORLD_Y, halfBed: 5.8, bank: 8.4 },
  { x: -14.9, z: 67.4, bed: -0.7, halfBed: 4.6, bank: 7.2 },
  { x: -5.1, z: 60.9, bed: -0.35, halfBed: 4, bank: 6.2 },
  { x: 1.4, z: 51.1, bed: -0.18, halfBed: 3.4, bank: 5.4 },
  { x: 7.9, z: 41.3, bed: -0.08, halfBed: 2.8, bank: 4.4 },
  { x: 16.8, z: 26, bed: 0, halfBed: 2, bank: 3.2 },
]

const segmentLengths = nodes.slice(1).map((node, index) => Math.hypot(node.x - nodes[index].x, node.z - nodes[index].z))
const canalLength = segmentLengths.reduce((sum, length) => sum + length, 0)
const mouthRampMeters = 9

export interface WaterBody {
  id: string
  name: string
  worldY: number
  kind: "lake" | "canal"
  bedWorldY?: number
}

export function clampMorphProgress(t: number) {
  if (!Number.isFinite(t)) return 0
  return Math.min(1, Math.max(0, t))
}

function smoothMorph(t: number) {
  const u = clampMorphProgress(t)
  return u * u * (3 - 2 * u)
}

function smoothstep(u: number) {
  const t = Math.min(1, Math.max(0, u))
  return t * t * (3 - 2 * t)
}

export function getWaterBodies(): readonly WaterBody[] {
  const lakeBodies = (Object.keys(lakes) as (keyof typeof lakes)[]).map((id) => ({
    id,
    name: lakes[id].name,
    worldY: lakes[id].world_y,
    kind: "lake" as const,
  }))
  return [
    ...lakeBodies,
    {
      id: "przekop",
      name: "Przekop",
      worldY: CANAL_WATER_WORLD_Y,
      kind: "canal",
      bedWorldY: CANAL_BED_WORLD_Y,
    },
  ]
}

interface CanalProjection {
  distance: number
  along: number
  bed: number
  halfBed: number
  bank: number
}

function projectCanal(x: number, z: number): CanalProjection {
  let bestDistance = Number.POSITIVE_INFINITY
  let along = 0
  let bed = nodes[0].bed
  let halfBed = nodes[0].halfBed
  let bank = nodes[0].bank
  let traveled = 0
  for (let index = 0; index < segmentLengths.length; index++) {
    const start = nodes[index]
    const end = nodes[index + 1]
    const length = segmentLengths[index]
    const vx = end.x - start.x
    const vz = end.z - start.z
    const lengthSquared = length * length
    const raw = lengthSquared === 0 ? 0 : ((x - start.x) * vx + (z - start.z) * vz) / lengthSquared
    const t = Math.min(1, Math.max(0, raw))
    const px = start.x + vx * t
    const pz = start.z + vz * t
    const distance = Math.hypot(x - px, z - pz)
    if (distance < bestDistance) {
      bestDistance = distance
      along = traveled + length * t
      bed = start.bed + (end.bed - start.bed) * t
      halfBed = start.halfBed + (end.halfBed - start.halfBed) * t
      bank = start.bank + (end.bank - start.bank) * t
    }
    traveled += length
  }
  return { distance: bestDistance, along, bed, halfBed, bank }
}

function carveWeight(projection: CanalProjection) {
  if (projection.bank <= 0) return 0
  if (projection.distance <= projection.halfBed) return 1
  return 1 - smoothstep((projection.distance - projection.halfBed) / projection.bank)
}

function keptOnNaturalGround(x: number, z: number) {
  const gate = landmarks.lowerSouthGate
  if (Math.hypot(x - gate.x, z - gate.z) <= 18) return true
  const summit = landmarks.summit
  if (Math.hypot(x - summit.x, z - summit.z) <= 46) return true
  const market = landmarks.market
  return ((x - market.x) / 58) ** 2 + ((z - market.z) / 42) ** 2 <= 1
}

/** 0 outside the ditch, 1 on the flat bed. */
export function getCanalCarveWeight(x: number, z: number) {
  if (keptOnNaturalGround(x, z)) return 0
  return carveWeight(projectCanal(x, z))
}

export function canalWaterLevelAt(x: number, z: number) {
  const { along } = projectCanal(x, z)
  if (along >= mouthRampMeters) return CANAL_WATER_WORLD_Y
  const ramp = along / mouthRampMeters
  return lakes.kluczysko.world_y + (CANAL_WATER_WORLD_Y - lakes.kluczysko.world_y) * smoothstep(ramp)
}

export interface CanalSample extends Point {
  along: number
  bedWorldY: number
  halfBed: number
  bank: number
  waterWorldY: number
}

export function traceCanal(step: number): CanalSample[] {
  const spacing = Math.max(1, step)
  const samples: CanalSample[] = []
  let traveled = 0
  for (let index = 0; index < segmentLengths.length; index++) {
    const start = nodes[index]
    const end = nodes[index + 1]
    const length = segmentLengths[index]
    const count = Math.max(1, Math.ceil(length / spacing))
    for (let stepIndex = 0; stepIndex < count; stepIndex++) {
      const t = stepIndex / count
      const x = start.x + (end.x - start.x) * t
      const z = start.z + (end.z - start.z) * t
      const along = traveled + length * t
      samples.push({
        x, z, along,
        bedWorldY: start.bed + (end.bed - start.bed) * t,
        halfBed: start.halfBed + (end.halfBed - start.halfBed) * t,
        bank: start.bank + (end.bank - start.bank) * t,
        waterWorldY: canalWaterLevelAt(x, z),
      })
    }
    traveled += length
  }
  const end = nodes[nodes.length - 1]
  samples.push({
    x: end.x, z: end.z, along: canalLength,
    bedWorldY: end.bed, halfBed: end.halfBed, bank: end.bank,
    waterWorldY: canalWaterLevelAt(end.x, end.z),
  })
  return samples
}

/** Meters added to the LiDAR world Y. Zero on the 2026 surface, negative where the ditch is open. */
export function getCanalDepthOffsetAt(x: number, z: number, morphProgress: number, lidarWorldY: number) {
  if (keptOnNaturalGround(x, z)) return 0
  const projection = projectCanal(x, z)
  const influence = carveWeight(projection) * smoothMorph(morphProgress)
  if (influence <= 0 || lidarWorldY <= projection.bed) return 0
  return (projection.bed - lidarWorldY) * influence
}

export function getMorphedElevationAt(lidarWorldY: number, x: number, z: number, morphProgress: number) {
  return lidarWorldY + getCanalDepthOffsetAt(x, z, morphProgress, lidarWorldY)
}
