import { type CollisionSystem } from "../player/collisionSystem"
import { landmarks } from "./szurpilyLayout"

export type StructureKind = "house" | "barn" | "stall" | "smithy" | "hall" | "granary" | "yard"
export type YardGate = "east" | "north" | "south" | "west"

export interface Footprint {
  id: string
  kind: StructureKind
  x: number
  z: number
  halfWidth: number
  halfDepth: number
  rotationY: number
  solid: boolean
  gate?: YardGate
}

export interface BoardwalkSpan {
  ax: number
  az: number
  bx: number
  bz: number
  width: number
}

export interface SettlementPlan {
  footprints: readonly Footprint[]
  boardwalk: readonly BoardwalkSpan[]
  palisade: readonly { x: number, z: number }[]
}

const house = { halfWidth: 3.5, halfDepth: 3 }
const barn = { halfWidth: 2.25, halfDepth: 1.75 }
const stall = { halfWidth: 2.1, halfDepth: 1.6 }
const yard = { halfWidth: 4.6, halfDepth: 3.8 }

function site(
  id: string,
  kind: StructureKind,
  x: number,
  z: number,
  size: { halfWidth: number, halfDepth: number },
  solid: boolean,
  gate?: YardGate,
): Footprint {
  return { id, kind, x, z, halfWidth: size.halfWidth, halfDepth: size.halfDepth, rotationY: 0, solid, gate }
}

const footprints: readonly Footprint[] = [
  site("stall-fur", "stall", -105, -2, stall, true),
  site("stall-wax", "stall", -112, -2, stall, true),
  site("stall-amber", "stall", -90, -14, stall, true),
  site("stall-pottery", "stall", -92, -8, stall, true),
  site("stall-salt", "stall", -104, -26, stall, true),
  site("stall-grain", "stall", -116, -18, stall, true),
  site("stall-glass", "stall", -96, -22, stall, true),
  site("smithy", "smithy", -84, 4, { halfWidth: 3.2, halfDepth: 2.4 }, true),
  site("house-1", "house", -156, -50, house, true),
  site("house-2", "house", -144, -50, house, true),
  site("house-3", "house", -132, -50, house, true),
  site("house-4", "house", -156, -68, house, true),
  site("house-5", "house", -144, -68, house, true),
  site("house-6", "house", -132, -68, house, true),
  site("house-7", "house", -148, -96, house, true),
  site("house-8", "house", -134, -96, house, true),
  site("house-9", "house", -120, -96, house, true),
  site("house-10", "house", -148, -114, house, true),
  site("house-11", "house", -132, -114, house, true),
  site("house-12", "house", -116, -114, house, true),
  site("barn-1", "barn", -118, -40, barn, true),
  site("barn-2", "barn", -104, -58, barn, true),
  site("barn-3", "barn", -136, -84, barn, true),
  site("barn-4", "barn", -108, -96, barn, true),
  site("barn-5", "barn", -160, -96, barn, true),
  site("barn-6", "barn", -104, -120, barn, true),
  site("yard-cattle", "yard", -108, -72, yard, false, "west"),
  site("yard-horses", "yard", -160, -80, yard, false, "east"),
  site("yard-chickens", "yard", -156, -110, yard, false, "east"),
  site("yard-mixed", "yard", -100, -84, yard, false, "north"),
  site("hall", "hall", landmarks.nobleZagroda.x, landmarks.nobleZagroda.z, { halfWidth: 5, halfDepth: 3.5 }, true),
  site("granary", "granary", -151, -34, { halfWidth: 2.25, halfDepth: 1.75 }, true),
  site("noble-yard", "yard", landmarks.nobleZagroda.x, landmarks.nobleZagroda.z, { halfWidth: 12, halfDepth: 8.5 }, false, "east"),
]

const boardwalkWidth = 2.6

function span(ax: number, az: number, bx: number, bz: number): BoardwalkSpan {
  return { ax, az, bx, bz, width: boardwalkWidth }
}

const yardBoardwalk: readonly BoardwalkSpan[] = [
  span(-140, -122, -138, -104),
  span(-138, -104, -138, -84),
  span(-138, -84, -124, -60),
  span(-124, -60, -114, -30),
  span(-114, -30, landmarks.market.x, landmarks.market.z),
]

const bridgeBoardwalk: readonly BoardwalkSpan[] = [
  span(landmarks.market.x, landmarks.market.z, -90, 10),
  span(-90, 10, -76, 40),
  span(-76, 40, -68, 70),
  span(-68, 70, -54, 78),
]

const palisade = [
  { x: -52, z: -78 },
  { x: -50, z: -18 },
  { x: -56, z: 32 },
  { x: -58, z: 72 },
] as const

export function planSettlement(): SettlementPlan {
  return {
    footprints,
    boardwalk: [...yardBoardwalk, ...bridgeBoardwalk],
    palisade,
  }
}

export function marketToBridge(): readonly BoardwalkSpan[] {
  return bridgeBoardwalk
}

export function registerSettlementColliders(collision: CollisionSystem, plan: SettlementPlan, active: () => boolean) {
  for (const site of plan.footprints) {
    if (site.solid) {
      collision.addBox(site.x, site.z, site.halfWidth, site.halfDepth, site.rotationY, active)
      continue
    }
    addFence(collision, site, active)
  }
  for (let i = 0; i < plan.palisade.length - 1; i++) {
    const a = plan.palisade[i]
    const b = plan.palisade[i + 1]
    collision.addWall(a.x, a.z, b.x, b.z, 0.2, active)
  }
}

function addFence(collision: CollisionSystem, site: Footprint, active: () => boolean) {
  const { halfWidth: hw, halfDepth: hd } = site
  const edge: Record<YardGate, [[number, number], [number, number]]> = {
    south: [[-hw, -hd], [hw, -hd]],
    north: [[-hw, hd], [hw, hd]],
    west: [[-hw, -hd], [-hw, hd]],
    east: [[hw, -hd], [hw, hd]],
  }
  for (const side of Object.keys(edge) as YardGate[]) {
    const [from, to] = edge[side]
    const start = place(site, from[0], from[1])
    const end = place(site, to[0], to[1])
    if (side !== site.gate) {
      collision.addWall(start.x, start.z, end.x, end.z, 0.16, active)
      continue
    }
    const length = Math.hypot(end.x - start.x, end.z - start.z)
    const gap = Math.min(3.4, length * 0.45)
    const inset = (length - gap) / (2 * length)
    const left = lerp(start, end, inset)
    const right = lerp(start, end, 1 - inset)
    collision.addWall(start.x, start.z, left.x, left.z, 0.16, active)
    collision.addWall(right.x, right.z, end.x, end.z, 0.16, active)
  }
}

function place(site: Footprint, lx: number, lz: number) {
  const cos = Math.cos(site.rotationY)
  const sin = Math.sin(site.rotationY)
  return { x: site.x + lx * cos - lz * sin, z: site.z + lx * sin + lz * cos }
}

function lerp(a: { x: number, z: number }, b: { x: number, z: number }, t: number) {
  return { x: a.x + (b.x - a.x) * t, z: a.z + (b.z - a.z) * t }
}
