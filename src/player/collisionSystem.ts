import { canalWaterLevelAt, getCanalCarveWeight } from "../world/canalProfile"
import { type TerrainSampler } from "../world/terrainSampler"

const playableLimit = 480
const wadingMargin = 0.15
const shoreStand = 0.2
const cliffSlope = 1.15
const stepMeters = 0.2

export interface ResolvedStep {
  x: number
  z: number
  blocked: boolean
}

interface Circle {
  x: number
  z: number
  radius: number
  active: () => boolean
}

interface Box {
  cx: number
  cz: number
  halfW: number
  halfD: number
  rotY: number
  active: () => boolean
}

interface Wall {
  x1: number
  z1: number
  x2: number
  z2: number
  halfThickness: number
  active: () => boolean
}

const always = () => true

type WalkableSurface = (x: number, z: number) => number | null

interface Push {
  x: number
  z: number
}

// LiDAR stores the lake plane, and shore cells up to about 0.18 m above it are
// still marked as water. Standing there is open water, so the walker stops on
// dry ground. The 0.15 m margin is the wading allowance for the carved canal,
// where the bed sits below the waterline.
export class CollisionSystem {
  private readonly circles: Circle[] = []
  private readonly boxes: Box[] = []
  private readonly walls: Wall[] = []
  private readonly decks: WalkableSurface[] = []

  addCircle(x: number, z: number, radius: number, active: () => boolean = always) {
    this.circles.push({ x, z, radius, active })
  }

  addBox(cx: number, cz: number, halfW: number, halfD: number, rotY = 0, active: () => boolean = always) {
    this.boxes.push({ cx, cz, halfW, halfD, rotY, active })
  }

  addWall(x1: number, z1: number, x2: number, z2: number, halfThickness: number, active: () => boolean = always) {
    this.walls.push({ x1, z1, x2, z2, halfThickness, active })
  }

  addWalkableSurface(fn: WalkableSurface) {
    this.decks.push(fn)
  }

  getWalkableHeightAt(x: number, z: number, sampler: TerrainSampler, morphProgress: number) {
    let height = sampler.getMorphedElevationAt(x, z, morphProgress)
    const deck = this.highestDeck(x, z)
    if (deck !== null && deck > height) height = deck
    return height
  }

  resolveMovement(
    fromX: number,
    fromZ: number,
    toX: number,
    toZ: number,
    radius: number,
    sampler: TerrainSampler,
    morphProgress: number,
  ): ResolvedStep {
    if (![fromX, fromZ, toX, toZ, radius].every(Number.isFinite)) {
      return { x: fromX, z: fromZ, blocked: true }
    }
    let x = clampPlayable(fromX)
    let z = clampPlayable(fromZ)
    const destX = clampPlayable(toX)
    const destZ = clampPlayable(toZ)
    let blocked = destX !== toX || destZ !== toZ || x !== fromX || z !== fromZ
    const distance = Math.hypot(destX - x, destZ - z)
    if (distance === 0) return { x, z, blocked }
    const count = Math.max(1, Math.ceil(distance / stepMeters))
    const stepX = (destX - x) / count
    const stepZ = (destZ - z) / count
    let reached = true
    for (let index = 0; index < count; index++) {
      const next = this.slideStep(x, z, x + stepX, z + stepZ, radius, sampler, morphProgress)
      if (next.blocked) {
        blocked = true
        reached = false
      }
      if (next.x === x && next.z === z) {
        reached = false
        break
      }
      x = next.x
      z = next.z
    }
    if (reached) return { x: destX, z: destZ, blocked }
    return { x: clampPlayable(x), z: clampPlayable(z), blocked }
  }

  private slideStep(
    x: number,
    z: number,
    toX: number,
    toZ: number,
    radius: number,
    sampler: TerrainSampler,
    morphProgress: number,
  ): ResolvedStep {
    const contact = this.depenetrate(toX, toZ, radius)
    let nextX = toX
    let nextZ = toZ
    let blocked = false
    if (contact.hit) {
      blocked = true
      const vx = toX - x
      const vz = toZ - z
      const into = vx * contact.nx + vz * contact.nz
      let slideX = vx
      let slideZ = vz
      if (into < 0) {
        slideX -= contact.nx * into
        slideZ -= contact.nz * into
      }
      const slid = this.depenetrate(x + slideX, z + slideZ, radius)
      nextX = slid.x
      nextZ = slid.z
    }
    nextX = clampPlayable(nextX)
    nextZ = clampPlayable(nextZ)
    if (this.feetBlocked(nextX, nextZ, sampler, morphProgress) && !this.feetBlocked(x, z, sampler, morphProgress)) {
      const alongX = clampPlayable(toX)
      const alongZ = clampPlayable(toZ)
      if (this.stepAllowed(alongX, z, radius, sampler, morphProgress)) return { x: alongX, z, blocked: true }
      if (this.stepAllowed(x, alongZ, radius, sampler, morphProgress)) return { x, z: alongZ, blocked: true }
      return { x, z, blocked: true }
    }
    return { x: nextX, z: nextZ, blocked }
  }

  private stepAllowed(x: number, z: number, radius: number, sampler: TerrainSampler, morphProgress: number) {
    if (this.feetBlocked(x, z, sampler, morphProgress)) return false
    return !this.depenetrate(x, z, radius).hit
  }

  private feetBlocked(x: number, z: number, sampler: TerrainSampler, morphProgress: number) {
    if (this.highestDeck(x, z) !== null) return false
    const ground = sampler.getMorphedElevationAt(x, z, morphProgress)
    const lake = sampler.getWaterSurfaceAt(x, z)
    if (lake !== null && ground < lake + shoreStand) return true
    if (getCanalCarveWeight(x, z) > 0 && ground < canalWaterLevelAt(x, z) - wadingMargin) return true
    return sampler.getSlopeAt(x, z) > cliffSlope
  }

  private highestDeck(x: number, z: number) {
    let best: number | null = null
    for (const deck of this.decks) {
      const sample = deck(x, z)
      if (sample === null || !Number.isFinite(sample)) continue
      best = best === null ? sample : Math.max(best, sample)
    }
    return best
  }

  private depenetrate(x: number, z: number, radius: number) {
    let px = x
    let pz = z
    let nx = 0
    let nz = 1
    let hit = false
    for (let pass = 0; pass < 4; pass++) {
      let moved = false
      for (const push of this.penetrations(px, pz, radius)) {
        px += push.x
        pz += push.z
        const length = Math.hypot(push.x, push.z)
        if (length > 1e-8) {
          nx = push.x / length
          nz = push.z / length
        }
        hit = true
        moved = true
      }
      if (!moved) break
    }
    return { x: px, z: pz, nx, nz, hit }
  }

  private penetrations(x: number, z: number, radius: number) {
    const pushes: Push[] = []
    for (const circle of this.circles) {
      if (!circle.active()) continue
      pushes.push(...pushFromPoint(x, z, circle.x, circle.z, radius + circle.radius))
    }
    for (const wall of this.walls) {
      if (!wall.active()) continue
      const nearest = closestOnSegment(x, z, wall.x1, wall.z1, wall.x2, wall.z2)
      pushes.push(...pushFromPoint(x, z, nearest.x, nearest.z, radius + wall.halfThickness))
    }
    for (const box of this.boxes) {
      if (!box.active()) continue
      const push = pushFromBox(x, z, radius, box)
      if (push) pushes.push(push)
    }
    return pushes
  }
}

function clampPlayable(value: number) {
  return Math.min(playableLimit, Math.max(-playableLimit, value))
}

function closestOnSegment(x: number, z: number, x1: number, z1: number, x2: number, z2: number) {
  const vx = x2 - x1
  const vz = z2 - z1
  const lengthSquared = vx * vx + vz * vz
  const t = lengthSquared === 0 ? 0 : Math.min(1, Math.max(0, ((x - x1) * vx + (z - z1) * vz) / lengthSquared))
  return { x: x1 + vx * t, z: z1 + vz * t }
}

function pushFromPoint(x: number, z: number, ox: number, oz: number, minDistance: number) {
  let dx = x - ox
  let dz = z - oz
  let distance = Math.hypot(dx, dz)
  if (distance >= minDistance) return []
  if (distance < 1e-8) {
    dx = minDistance
    dz = 0
    distance = minDistance
  }
  const scale = (minDistance - distance) / distance
  return [{ x: dx * scale, z: dz * scale }]
}

function pushFromBox(x: number, z: number, radius: number, box: Box): Push | null {
  const cos = Math.cos(box.rotY)
  const sin = Math.sin(box.rotY)
  const dx = x - box.cx
  const dz = z - box.cz
  const localX = dx * cos + dz * sin
  const localZ = -dx * sin + dz * cos
  const clampedX = clamp(localX, -box.halfW, box.halfW)
  const clampedZ = clamp(localZ, -box.halfD, box.halfD)
  let offsetX = localX - clampedX
  let offsetZ = localZ - clampedZ
  const outside = Math.hypot(offsetX, offsetZ)
  let localPushX = 0
  let localPushZ = 0
  if (outside === 0) {
    const faceX = box.halfW - Math.abs(localX)
    const faceZ = box.halfD - Math.abs(localZ)
    if (faceX < faceZ) {
      localPushX = Math.sign(localX || 1) * (faceX + radius)
    } else {
      localPushZ = Math.sign(localZ || 1) * (faceZ + radius)
    }
  } else if (outside < radius) {
    const scale = (radius - outside) / outside
    localPushX = offsetX * scale
    localPushZ = offsetZ * scale
  } else {
    return null
  }
  return {
    x: localPushX * cos - localPushZ * sin,
    z: localPushX * sin + localPushZ * cos,
  }
}

function clamp(value: number, min: number, max: number) {
  return Math.min(max, Math.max(min, value))
}
