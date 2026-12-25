import { type CollisionSystem } from "../player/collisionSystem"
import { canalWaterLevelAt } from "./canalProfile"
import { landmarks, type Point } from "./szurpilyLayout"

export interface BridgeSampler {
  getMorphedElevationAt(x: number, z: number, morphProgress: number): number
}

export interface WallSpan {
  x1: number
  z1: number
  x2: number
  z2: number
  halfThickness: number
  crownExtra: number
  blocksProbe: boolean
}

export interface SolidFootprint {
  id: string
  x: number
  z: number
  halfWidth: number
  halfDepth: number
  rotationY: number
  height: number
}

export interface HillfortPlan {
  bridgeSouth: Point
  bridgeNorth: Point
  bridgeWidth: number
  lowerRing: readonly Point[]
  upperRing: readonly Point[]
  lowerWalls: readonly WallSpan[]
  upperWalls: readonly WallSpan[]
  road: readonly Point[]
  roadWidth: number
  southPiers: readonly SolidFootprint[]
  southeastPiers: readonly SolidFootprint[]
  upperPiers: readonly SolidFootprint[]
  halls: readonly SolidFootprint[]
  racks: readonly SolidFootprint[]
  watchtower: Point
}

const bridgeSouth = { x: -54, z: 78 }
const bridgeNorth = { x: -24, z: 113 }
const bridgeWidth = 4.4
const archClearance = 1.6
const roadWidth = 3.6
const wallHalf = 0.72
const lowerOpening = 6.5
const upperOpening = 6.2

const lowerCorners: readonly Point[] = [
  landmarks.lowerSouthGate,
  { x: -50, z: 167 },
  landmarks.lowerWestCurve,
  { x: -45, z: 290 },
  { x: -2, z: 314 },
  { x: 83, z: 267 },
  landmarks.lowerSoutheastGate,
  { x: 35, z: 125 },
]

const road: readonly Point[] = [
  bridgeNorth,
  landmarks.lowerSouthGate,
  { x: 22, z: 135 },
  { x: 76, z: 168 },
  { x: 78, z: 220 },
  { x: 60, z: 244 },
  landmarks.upperGate,
  landmarks.summit,
]

const watchtower = { x: 14, z: 232 }

export function planHillfort(): HillfortPlan {
  const lowerRing = bulgeRing(lowerCorners, landmarks.summit, 7)
  const upper = upperOval()
  const lowerWalls = wallsFromRing(lowerRing, [
    { at: landmarks.lowerSouthGate, opening: lowerOpening },
    { at: landmarks.lowerSoutheastGate, opening: lowerOpening },
  ], 0)
  const upperWalls = wallsFromRing(upper.ring, [
    { at: upper.gateOnWall, opening: upperOpening },
  ], 1.4)
  const passage = heading(bridgeNorth, { x: 22, z: 135 })
  const southPiers = flank(landmarks.lowerSouthGate, passage, 1.15, 1.35, 7.2, "lower-south-pier")
  const southeastPiers = flank(landmarks.lowerSoutheastGate, heading(
    { x: 70, z: 150 },
    { x: 100, z: 168 },
  ), 1.05, 1.2, 5.6, "lower-se-pier")
  const upperHeading = heading({ x: 60, z: 244 }, landmarks.summit)
  const upperPiers = asymmetricFlank(upper.gateOnWall, upperHeading)
  return {
    bridgeSouth,
    bridgeNorth,
    bridgeWidth,
    lowerRing,
    upperRing: upper.ring,
    lowerWalls,
    upperWalls,
    road,
    roadWidth,
    southPiers,
    southeastPiers,
    upperPiers,
    halls: [
      { id: "garrison-west", x: 4, z: 216, halfWidth: 4.3, halfDepth: 2.5, rotationY: 0.55, height: 2.4 },
      { id: "garrison-east", x: 40, z: 214, halfWidth: 4.1, halfDepth: 2.45, rotationY: -0.35, height: 2.35 },
    ],
    racks: [
      { id: "spear-rack", x: 8, z: 242, halfWidth: 1.3, halfDepth: 0.35, rotationY: 0.4, height: 1.5 },
    ],
    watchtower,
  }
}

export function getBridgeDeckHeightAt(x: number, z: number, sampler: BridgeSampler) {
  const dx = bridgeNorth.x - bridgeSouth.x
  const dz = bridgeNorth.z - bridgeSouth.z
  const lengthSquared = dx * dx + dz * dz
  const t = ((x - bridgeSouth.x) * dx + (z - bridgeSouth.z) * dz) / lengthSquared
  if (t < -0.05 || t > 1.08) return null
  const clamped = clamp01(t)
  const px = bridgeSouth.x + dx * clamped
  const pz = bridgeSouth.z + dz * clamped
  if (Math.hypot(x - px, z - pz) > bridgeWidth / 2) return null
  const southY = sampler.getMorphedElevationAt(bridgeSouth.x, bridgeSouth.z, 1)
  const northY = sampler.getMorphedElevationAt(bridgeNorth.x, bridgeNorth.z, 1)
  const chord = southY + (northY - southY) * smoothstep(clamped)
  const deck = chord + Math.sin(clamped * Math.PI) * archClearance
  return Math.max(deck, canalWaterLevelAt(x, z) + archClearance)
}

export function getDefenderRoadHeightAt(x: number, z: number, sampler: BridgeSampler) {
  if (distanceToPolyline(x, z, road) > roadWidth / 2) return null
  return sampler.getMorphedElevationAt(x, z, 1) + 0.06
}

export function registerHillfortColliders(collision: CollisionSystem, active: () => boolean) {
  const plan = planHillfort()
  for (const wall of [...plan.lowerWalls, ...plan.upperWalls]) {
    collision.addWall(wall.x1, wall.z1, wall.x2, wall.z2, wall.halfThickness, active)
  }
  for (const box of [...plan.southPiers, ...plan.southeastPiers, ...plan.upperPiers, ...plan.halls, ...plan.racks]) {
    collision.addBox(box.x, box.z, box.halfWidth, box.halfDepth, box.rotationY, active)
  }
  collision.addCircle(plan.watchtower.x, plan.watchtower.z, 1.2, active)
}

export function registerHillfortDecks(
  collision: CollisionSystem,
  sampler: BridgeSampler,
  active: () => boolean,
) {
  collision.addWalkableSurface((x, z) => active() ? getBridgeDeckHeightAt(x, z, sampler) : null)
  collision.addWalkableSurface((x, z) => active() ? getDefenderRoadHeightAt(x, z, sampler) : null)
}

function upperOval() {
  const center = landmarks.summit
  const rx = 36
  const rz = 34
  const crossing = ellipseCrossing({ x: 60, z: 244 }, landmarks.upperGate, center, rx, rz)
  const gateAngle = Math.atan2(crossing.x - center.x, crossing.z - center.z)
  const count = 20
  const ring: Point[] = []
  for (let i = 0; i < count; i++) {
    const angle = gateAngle + (i / count) * Math.PI * 2
    ring.push({ x: center.x + Math.sin(angle) * rx, z: center.z + Math.cos(angle) * rz })
  }
  return { ring, gateOnWall: ring[0] }
}

function ellipseCrossing(from: Point, to: Point, center: Point, rx: number, rz: number) {
  const dx = to.x - from.x
  const dz = to.z - from.z
  const fx = from.x - center.x
  const fz = from.z - center.z
  const a = (dx * dx) / (rx * rx) + (dz * dz) / (rz * rz)
  const b = 2 * ((fx * dx) / (rx * rx) + (fz * dz) / (rz * rz))
  const c = (fx * fx) / (rx * rx) + (fz * fz) / (rz * rz) - 1
  const disc = b * b - 4 * a * c
  if (disc < 0 || a === 0) return from
  const root = Math.sqrt(disc)
  const candidates = [(-b - root) / (2 * a), (-b + root) / (2 * a)].filter((t) => t >= 0 && t <= 1)
  const t = candidates.sort((left, right) => left - right)[0] ?? 0
  return { x: from.x + dx * t, z: from.z + dz * t }
}

function bulgeRing(corners: readonly Point[], interior: Point, bulge: number) {
  const ring: Point[] = []
  for (let i = 0; i < corners.length; i++) {
    const a = corners[i]
    const b = corners[(i + 1) % corners.length]
    ring.push(a)
    for (const t of [1 / 3, 2 / 3]) {
      const point = lerp(a, b, t)
      const away = outwardFrom(point, interior)
      ring.push({ x: point.x + away.x * bulge, z: point.z + away.z * bulge })
    }
  }
  return ring
}

function wallsFromRing(ring: readonly Point[], gates: readonly { at: Point, opening: number }[], northExtra: number) {
  const walls: WallSpan[] = []
  for (let i = 0; i < ring.length; i++) {
    const a = ring[i]
    const b = ring[(i + 1) % ring.length]
    for (const span of trimToGates(a, b, gates)) {
      const length = Math.hypot(span.x2 - span.x1, span.z2 - span.z1)
      if (length < 1.2) continue
      const midZ = (span.z1 + span.z2) / 2
      const nearGate = gates.some((gate) => distanceToSegment(gate.at.x, gate.at.z, span) < 6)
      walls.push({
        ...span,
        halfThickness: wallHalf,
        crownExtra: northExtra > 0 && midZ > landmarks.summit.z + 4 ? northExtra : 0,
        blocksProbe: length > 8 && !nearGate,
      })
    }
  }
  return walls
}

function trimToGates(a: Point, b: Point, gates: readonly { at: Point, opening: number }[]) {
  const length = Math.hypot(b.x - a.x, b.z - a.z)
  if (length < 0.01) return []
  let spans = [{ t0: 0, t1: 1 }]
  for (const gate of gates) {
    const t = ((gate.at.x - a.x) * (b.x - a.x) + (gate.at.z - a.z) * (b.z - a.z)) / (length * length)
    const clamped = clamp01(t)
    const closest = lerp(a, b, clamped)
    if (Math.hypot(gate.at.x - closest.x, gate.at.z - closest.z) > 2.2) continue
    const half = (gate.opening / 2) / length
    spans = spans.flatMap((span) => subtractSpan(span, clamped - half, clamped + half))
  }
  return spans.map((span) => ({
    x1: lerp(a, b, span.t0).x,
    z1: lerp(a, b, span.t0).z,
    x2: lerp(a, b, span.t1).x,
    z2: lerp(a, b, span.t1).z,
  }))
}

function subtractSpan(span: { t0: number, t1: number }, cut0: number, cut1: number) {
  const start = Math.max(span.t0, cut0)
  const end = Math.min(span.t1, cut1)
  if (end <= start) return [span]
  const pieces = []
  if (start - span.t0 > 0.001) pieces.push({ t0: span.t0, t1: start })
  if (span.t1 - end > 0.001) pieces.push({ t0: end, t1: span.t1 })
  return pieces
}

function flank(at: Point, yaw: number, halfWidth: number, halfDepth: number, height: number, id: string) {
  const across = yaw + Math.PI / 2
  const offset = 2.75 + halfWidth
  return [-1, 1].map((side) => ({
    id: `${id} ${side}`,
    x: at.x + Math.sin(across) * offset * side,
    z: at.z + Math.cos(across) * offset * side,
    halfWidth,
    halfDepth,
    rotationY: yaw,
    height,
  }))
}

function asymmetricFlank(at: Point, yaw: number): SolidFootprint[] {
  const across = yaw + Math.PI / 2
  const northSide = Math.cos(across) >= 0 ? 1 : -1
  return [-1, 1].map((side) => {
    const tall = side === northSide
    const halfWidth = tall ? 1.45 : 0.85
    const offset = 3.05 + halfWidth
    return {
      id: tall ? "upper-ne-bastion" : "upper-ne-flank",
      x: at.x + Math.sin(across) * offset * side,
      z: at.z + Math.cos(across) * offset * side,
      halfWidth,
      halfDepth: tall ? 1.7 : 1.15,
      rotationY: yaw,
      height: tall ? 7.5 : 4.5,
    }
  })
}

function heading(from: Point, to: Point) {
  return Math.atan2(to.x - from.x, to.z - from.z)
}

function distanceToPolyline(x: number, z: number, line: readonly Point[]) {
  let best = Infinity
  for (let i = 0; i < line.length - 1; i++) {
    best = Math.min(best, distanceToSegment(x, z, { x1: line[i].x, z1: line[i].z, x2: line[i + 1].x, z2: line[i + 1].z }))
  }
  return best
}

function distanceToSegment(x: number, z: number, wall: { x1: number, z1: number, x2: number, z2: number }) {
  const vx = wall.x2 - wall.x1
  const vz = wall.z2 - wall.z1
  const lengthSquared = vx * vx + vz * vz
  const t = lengthSquared === 0 ? 0 : clamp01(((x - wall.x1) * vx + (z - wall.z1) * vz) / lengthSquared)
  return Math.hypot(x - (wall.x1 + vx * t), z - (wall.z1 + vz * t))
}

function outwardFrom(point: Point, interior: Point) {
  const dx = point.x - interior.x
  const dz = point.z - interior.z
  const length = Math.hypot(dx, dz) || 1
  return { x: dx / length, z: dz / length }
}

function lerp(a: Point, b: Point, t: number) {
  return { x: a.x + (b.x - a.x) * t, z: a.z + (b.z - a.z) * t }
}

function smoothstep(t: number) {
  return t * t * (3 - 2 * t)
}

function clamp01(t: number) {
  return Math.min(1, Math.max(0, t))
}
