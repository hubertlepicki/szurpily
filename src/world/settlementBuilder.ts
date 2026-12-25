import { type ShadowGenerator } from "@babylonjs/core/Lights/Shadows/shadowGenerator"
import { PointLight } from "@babylonjs/core/Lights/pointLight"
import { PBRMaterial } from "@babylonjs/core/Materials/PBR/pbrMaterial"
import { DynamicTexture } from "@babylonjs/core/Materials/Textures/dynamicTexture"
import { Texture } from "@babylonjs/core/Materials/Textures/texture"
import { Color3 } from "@babylonjs/core/Maths/math.color"
import { Matrix, Quaternion, Vector3 } from "@babylonjs/core/Maths/math.vector"
import { CreateBox } from "@babylonjs/core/Meshes/Builders/boxBuilder"
import { CreateCylinder } from "@babylonjs/core/Meshes/Builders/cylinderBuilder"
import { CreateSphere } from "@babylonjs/core/Meshes/Builders/sphereBuilder"
import { Mesh } from "@babylonjs/core/Meshes/mesh"
import "@babylonjs/core/Meshes/thinInstanceMesh"
import { TransformNode } from "@babylonjs/core/Meshes/transformNode"
import { type Scene } from "@babylonjs/core/scene"
import { type CollisionSystem } from "../player/collisionSystem"
import { computeMedievalEmergence } from "./morphState"
import { createSettlementTextureLibrary, type SurfaceMaps } from "./pbrTextures"
import {
  planSettlement,
  registerSettlementColliders,
  type Footprint,
  type BoardwalkSpan,
} from "./settlementPlan"

export interface SettlementSampler {
  getMorphedElevationAt(x: number, z: number, morphProgress: number): number
}

export interface SzurpilySettlement {
  readonly structureCount: number
  setMorphProgress(t: number): void
}

interface Materials {
  log: PBRMaterial
  thatch: PBRMaterial
  shingle: PBRMaterial
  deck: PBRMaterial
  stone: PBRMaterial
  earth: PBRMaterial
  linen: Record<string, PBRMaterial>
  iron: PBRMaterial
  dark: PBRMaterial
  ember: PBRMaterial
  amber: PBRMaterial
  silver: PBRMaterial
  wax: PBRMaterial
  clay: PBRMaterial
  hide: PBRMaterial
  sack: PBRMaterial
  hay: PBRMaterial
  cattle: PBRMaterial
  horse: PBRMaterial
  hen: PBRMaterial
  glass: PBRMaterial
}

const plinthSink = 1.4
const plinthShow = 0.35
const postSink = 0.8

export function createSettlement(
  scene: Scene,
  sampler: SettlementSampler,
  shadows: ShadowGenerator,
  collision: CollisionSystem,
): SzurpilySettlement {
  const plan = planSettlement()
  const root = new TransformNode("Targowisko 1270", scene)
  const materials = buildMaterials(scene)
  let progress = 0
  registerSettlementColliders(collision, plan, () => progress > 0.3)

  for (const site of plan.footprints) buildFootprint(scene, root, sampler, shadows, materials, site)
  buildBoardwalks(scene, root, sampler, materials, plan.boardwalk)
  buildPalisade(scene, root, sampler, shadows, materials, plan.palisade)
  buildMarketDressing(scene, root, sampler, shadows, materials)

  const settlement: SzurpilySettlement = {
    structureCount: plan.footprints.length + 1,
    setMorphProgress(t: number) {
      progress = t
      const emerge = computeMedievalEmergence(t)
      root.position.y = -(1 - emerge) * 6
      root.setEnabled(emerge > 0.01)
    },
  }
  settlement.setMorphProgress(0)
  return settlement
}

function buildFootprint(
  scene: Scene,
  root: TransformNode,
  sampler: SettlementSampler,
  shadows: ShadowGenerator,
  materials: Materials,
  site: Footprint,
) {
  if (site.kind === "yard") {
    buildYard(scene, root, sampler, shadows, materials, site)
    return
  }
  const node = place(scene, root, sampler, site.id, site.x, site.z, -site.rotationY)
  if (site.kind === "stall") buildStall(scene, node, shadows, materials, site)
  else if (site.kind === "smithy") buildSmithy(scene, node, shadows, materials, site)
  else if (site.kind === "barn" || site.kind === "granary") buildBarn(scene, node, shadows, materials, site)
  else buildHouse(scene, node, shadows, materials, site, site.kind === "hall")
}

function buildHouse(
  scene: Scene,
  node: TransformNode,
  shadows: ShadowGenerator,
  materials: Materials,
  site: Footprint,
  noble: boolean,
) {
  const width = site.halfWidth * 2
  const depth = site.halfDepth * 2
  const wallH = noble ? 2.55 : 2.2
  const wallTop = plinthShow + wallH
  layPlinth(scene, node, shadows, materials, site.id, width + 0.55, depth + 0.55, noble ? 0.48 : plinthShow)
  const log = materials.log
  box(scene, node, `${site.id} north`, log, width, wallH, 0.28, 0, plinthShow + wallH / 2, depth / 2 - 0.08, shadows, true)
  box(scene, node, `${site.id} south`, log, width, wallH, 0.28, 0, plinthShow + wallH / 2, -depth / 2 + 0.08, shadows, true)
  box(scene, node, `${site.id} west`, log, 0.28, wallH, depth, -width / 2 + 0.08, plinthShow + wallH / 2, 0, shadows, true)
  box(scene, node, `${site.id} east`, log, 0.28, wallH, depth, width / 2 - 0.08, plinthShow + wallH / 2, 0, shadows, true)
  for (const [sx, sz] of [[-1, -1], [1, -1], [-1, 1], [1, 1]] as const) {
    box(scene, node, `${site.id} zrab ${sx}${sz}`, log, 0.42, wallH + 0.08, 0.42,
      sx * (width / 2), plinthShow + wallH / 2, sz * (depth / 2), shadows, true)
  }
  const doorZ = depth / 2 + 0.02
  box(scene, node, `${site.id} doorway`, materials.dark, 1.05, 1.85, 0.2, 0, plinthShow + 0.92, doorZ, shadows, false)
  box(scene, node, `${site.id} lintel`, log, 1.35, 0.16, 0.22, 0, plinthShow + 1.9, doorZ + 0.02, shadows, false)
  box(scene, node, `${site.id} jamb l`, log, 0.12, 1.9, 0.22, -0.62, plinthShow + 0.95, doorZ + 0.02, shadows, false)
  box(scene, node, `${site.id} jamb r`, log, 0.12, 1.9, 0.22, 0.62, plinthShow + 0.95, doorZ + 0.02, shadows, false)
  box(scene, node, `${site.id} window`, materials.dark, 0.16, 0.55, 0.62, width / 2 + 0.02, plinthShow + 1.45, depth * 0.12, shadows, false)
  box(scene, node, `${site.id} shutter`, materials.shingle, 0.08, 0.62, 0.7, width / 2 + 0.08, plinthShow + 1.45, depth * 0.12, shadows, false)
  layRoof(scene, node, shadows, materials, materials.thatch, site.id, width + 0.9, depth + 0.7, wallTop, noble ? 0.5 : 0.42)
  if (noble) {
    for (const sz of [-1, 1]) {
      const finial = cylinder(scene, node, `${site.id} finial ${sz}`, materials.log, 0.12, 1.5, 0, wallTop + depth * 0.5 + 0.4, sz * (depth / 2), shadows, true)
      finial.rotation.x = sz * 0.15
      sphere(scene, node, `${site.id} finial cap ${sz}`, materials.log, 0.22, 0, wallTop + depth * 0.5 + 1.15, sz * (depth / 2), shadows, false)
    }
  }
}

function buildBarn(
  scene: Scene,
  node: TransformNode,
  shadows: ShadowGenerator,
  materials: Materials,
  site: Footprint,
) {
  const width = site.halfWidth * 2
  const depth = site.halfDepth * 2
  const wallH = 1.7
  layPlinth(scene, node, shadows, materials, site.id, width + 0.3, depth + 0.3, plinthShow)
  box(scene, node, `${site.id} body`, materials.log, width, wallH, depth, 0, plinthShow + wallH / 2, 0, shadows, true)
  box(scene, node, `${site.id} door`, materials.dark, 1.2, 1.45, 0.12, 0, plinthShow + 0.75, depth / 2 + 0.02, shadows, false)
  layRoof(scene, node, shadows, materials, materials.shingle, site.id, width + 0.45, depth + 0.4, plinthShow + wallH, 0.34)
}

function buildStall(
  scene: Scene,
  node: TransformNode,
  shadows: ShadowGenerator,
  materials: Materials,
  site: Footprint,
) {
  const width = site.halfWidth * 2
  const depth = site.halfDepth * 2
  const postH = 2.35
  for (const [sx, sz] of [[-1, -1], [1, -1], [-1, 1], [1, 1]] as const) {
    const post = cylinder(scene, node, `${site.id} post ${sx}${sz}`, materials.log, 0.16, postH + postSink,
      sx * (width / 2 - 0.15), (postH - postSink) / 2, sz * (depth / 2 - 0.15), shadows, true)
    post.receiveShadows = true
  }
  const cloth = stallCloth(materials, site.id)
  layRoof(scene, node, shadows, materials, cloth, site.id, width + 0.35, depth + 0.25, postH - 0.15, 0.28)
  box(scene, node, `${site.id} counter`, materials.shingle, width - 0.5, 0.1, 0.55, 0, 0.95, depth / 2 - 0.45, shadows, false, true)
  box(scene, node, `${site.id} trestle`, materials.log, width - 0.7, 0.9, 0.12, 0, 0.45, depth / 2 - 0.45, shadows, false)
  stockStall(scene, node, materials, site.id, width)
}

function stockStall(scene: Scene, node: TransformNode, materials: Materials, id: string, width: number) {
  const z = 0.15
  if (id.endsWith("fur")) {
    for (let i = 0; i < 4; i++) {
      const pelt = cylinder(scene, node, `${id} pelt ${i}`, materials.hide, 0.22, 0.55, -width * 0.28 + i * 0.28, 1.12, z, null, false)
      pelt.rotation.z = Math.PI / 2
    }
  } else if (id.endsWith("wax")) {
    for (let i = 0; i < 3; i++) {
      cylinder(scene, node, `${id} cake ${i}`, materials.wax, 0.34, 0.1, -0.45 + i * 0.38, 1.08, z - 0.1, null, false)
    }
    cylinder(scene, node, `${id} keg`, materials.log, 0.28, 0.42, 0.7, 1.2, z, null, false)
  } else if (id.endsWith("amber")) {
    for (let i = 0; i < 5; i++) {
      sphere(scene, node, `${id} amber ${i}`, materials.amber, 0.1 + (i % 3) * 0.03, -0.55 + (i % 3) * 0.18, 1.12, z - 0.25 + Math.floor(i / 3) * 0.16, null, false)
    }
    box(scene, node, `${id} beam`, materials.log, 0.7, 0.05, 0.05, 0.45, 1.35, z, null, false)
    box(scene, node, `${id} stand`, materials.log, 0.08, 0.32, 0.08, 0.45, 1.16, z, null, false)
    sphere(scene, node, `${id} pan`, materials.silver, 0.1, 0.15, 1.22, z, null, false)
    box(scene, node, `${id} ingot`, materials.silver, 0.28, 0.06, 0.1, 0.85, 1.08, z, null, false)
  } else if (id.endsWith("pottery")) {
    for (let i = 0; i < 4; i++) {
      const jar = cylinder(scene, node, `${id} jar ${i}`, materials.clay, 0.2, 0.36, -0.55 + i * 0.32, 1.18, z, null, false)
      jar.scaling.x = 1
    }
  } else if (id.endsWith("salt")) {
    for (let i = 0; i < 3; i++) {
      const sack = sphere(scene, node, `${id} sack ${i}`, materials.sack, 0.22, -0.5 + i * 0.32, 1.1, z, null, false)
      sack.scaling.y = 1.35
    }
    const bolt = cylinder(scene, node, `${id} bolt`, materials.linen.madder, 0.16, 0.55, 0.55, 1.16, z, null, false)
    bolt.rotation.z = Math.PI / 2
  } else if (id.endsWith("grain")) {
    for (let i = 0; i < 4; i++) {
      const sack = sphere(scene, node, `${id} sack ${i}`, materials.sack, 0.24, -0.55 + (i % 2) * 0.4, 1.12 + Math.floor(i / 2) * 0.28, z, null, false)
      sack.scaling.y = 1.4
    }
  } else {
    for (let i = 0; i < 4; i++) {
      sphere(scene, node, `${id} glass ${i}`, materials.glass, 0.1, -0.4 + i * 0.22, 1.14, z, null, false)
    }
    cylinder(scene, node, `${id} whorl`, materials.clay, 0.12, 0.04, 0.5, 1.06, z, null, false)
  }
}

function buildSmithy(scene: Scene, node: TransformNode, shadows: ShadowGenerator, materials: Materials, site: Footprint) {
  const width = site.halfWidth * 2
  const depth = site.halfDepth * 2
  layPlinth(scene, node, shadows, materials, site.id, width, depth, 0.22)
  for (const [sx, sz] of [[-1, -1], [1, -1], [-1, 1], [1, 1]] as const) {
    cylinder(scene, node, `${site.id} post ${sx}${sz}`, materials.log, 0.18, 2.4 + postSink,
      sx * (width / 2 - 0.2), (2.4 - postSink) / 2, sz * (depth / 2 - 0.2), shadows, true)
  }
  layRoof(scene, node, shadows, materials, materials.shingle, site.id, width + 0.4, depth + 0.3, 2.35, 0.3)
  for (let i = 0; i < 8; i++) {
    const angle = (i / 8) * Math.PI * 2
    sphere(scene, node, `${site.id} hearth ${i}`, materials.stone, 0.22, Math.cos(angle) * 0.7, 0.16, Math.sin(angle) * 0.55, shadows, false, true)
  }
  cylinder(scene, node, `${site.id} log a`, materials.dark, 0.14, 0.9, -0.15, 0.28, 0, null, false).rotation.z = Math.PI / 2
  cylinder(scene, node, `${site.id} log b`, materials.dark, 0.14, 0.8, 0.1, 0.3, 0.05, null, false).rotation.x = Math.PI / 2
  sphere(scene, node, `${site.id} embers`, materials.ember, 0.28, 0, 0.32, 0, null, false)
  const glow = new PointLight(`${site.id} fire`, new Vector3(0, 1.1, 0), scene)
  glow.diffuse = Color3.FromHexString("#ff6a2a").toLinearSpace()
  glow.specular = Color3.FromHexString("#ffb080").toLinearSpace()
  glow.intensity = 22
  glow.range = 16
  glow.parent = node
  cylinder(scene, node, `${site.id} stump`, materials.log, 0.55, 0.7, 1.15, 0.35, -0.35, shadows, true)
  box(scene, node, `${site.id} anvil`, materials.iron, 0.55, 0.22, 0.22, 1.15, 0.78, -0.35, shadows, true)
  box(scene, node, `${site.id} horn`, materials.iron, 0.28, 0.1, 0.12, 1.45, 0.84, -0.35, shadows, false)
  cylinder(scene, node, `${site.id} quench`, materials.log, 0.42, 0.62, -1.2, 0.35, 0.55, shadows, false)
  box(scene, node, `${site.id} rack`, materials.log, 0.12, 1.1, 1.3, width / 2 - 0.35, 0.7, 0, shadows, false)
  for (let i = 0; i < 4; i++) {
    const spear = cylinder(scene, node, `${site.id} spear ${i}`, materials.iron, 0.05, 0.55, width / 2 - 0.28, 1.15, -0.4 + i * 0.22, null, false)
    spear.rotation.z = 0.4
    box(scene, node, `${site.id} axe ${i}`, materials.iron, 0.22, 0.12, 0.04, width / 2 - 0.45, 0.7 + i * 0.16, 0.35, null, false)
  }
}

function buildYard(
  scene: Scene,
  root: TransformNode,
  sampler: SettlementSampler,
  shadows: ShadowGenerator,
  materials: Materials,
  site: Footprint,
) {
  const node = place(scene, root, sampler, site.id, site.x, site.z, -site.rotationY)
  const posts: { x: number, z: number }[] = []
  fenceLoop(site, posts)
  for (let i = 0; i < posts.length; i++) {
    const post = cylinder(scene, node, `${site.id} post ${i}`, materials.log, 0.12, 1.35 + postSink, posts[i].x, (1.35 - postSink) / 2, posts[i].z, null, false)
    post.receiveShadows = true
    if (i % 2 === 0 && i + 1 < posts.length) {
      const next = posts[i + 1]
      if (Math.hypot(next.x - posts[i].x, next.z - posts[i].z) < 2.2) {
        rail(scene, node, materials, `${site.id} rail ${i}`, posts[i], next, 0.7)
        rail(scene, node, materials, `${site.id} rail b ${i}`, posts[i], next, 1.15)
      }
    }
  }
  if (site.id === "noble-yard") {
    cylinder(scene, node, `${site.id} hitch a`, materials.log, 0.1, 1.3, 6.2, 0.65, 1.2, null, false)
    cylinder(scene, node, `${site.id} hitch b`, materials.log, 0.1, 1.3, 8.2, 0.65, 1.2, null, false)
    const bar = cylinder(scene, node, `${site.id} hitch bar`, materials.log, 0.08, 2.1, 7.2, 1.15, 1.2, null, false)
    bar.rotation.z = Math.PI / 2
    return
  }
  const stock = site.id.endsWith("cattle") ? "cattle" : site.id.endsWith("horses") ? "horses" : site.id.endsWith("chickens") ? "chickens" : "mixed"
  layHay(scene, node, materials, site.id, -1.6, 0.6)
  layWoodpile(scene, node, materials, site.id, 1.5, -1.1)
  box(scene, node, `${site.id} trough`, materials.log, 1.4, 0.28, 0.45, 0.2, 0.2, 1.4, null, false, true)
  if (stock === "cattle" || stock === "mixed") herd(scene, node, materials, site.id, "cattle", stock === "mixed" ? 1 : 2)
  if (stock === "horses") herd(scene, node, materials, site.id, "horses", 2)
  if (stock === "chickens" || stock === "mixed") herd(scene, node, materials, site.id, "chickens", stock === "mixed" ? 3 : 4)
}

function fenceLoop(site: Footprint, posts: { x: number, z: number }[]) {
  const hw = site.halfWidth
  const hd = site.halfDepth
  const gap = 1.7
  const edges: [number, number, number, number, boolean][] = [
    [-hw, -hd, hw, -hd, site.gate === "south"],
    [hw, -hd, hw, hd, site.gate === "east"],
    [hw, hd, -hw, hd, site.gate === "north"],
    [-hw, hd, -hw, -hd, site.gate === "west"],
  ]
  for (const [x1, z1, x2, z2, open] of edges) {
    const length = Math.hypot(x2 - x1, z2 - z1)
    const count = Math.max(2, Math.round(length / 1.55))
    for (let i = 0; i <= count; i++) {
      const t = i / count
      if (open && Math.abs(t - 0.5) < gap / length) continue
      posts.push({ x: x1 + (x2 - x1) * t, z: z1 + (z2 - z1) * t })
    }
  }
}

function rail(scene: Scene, node: TransformNode, materials: Materials, name: string, a: { x: number, z: number }, b: { x: number, z: number }, y: number) {
  const span = cylinder(scene, node, name, materials.log, 0.06, Math.hypot(b.x - a.x, b.z - a.z), (a.x + b.x) / 2, y, (a.z + b.z) / 2, null, false)
  span.rotation.y = Math.atan2(b.x - a.x, b.z - a.z)
  span.rotation.x = Math.PI / 2
}

function layHay(scene: Scene, node: TransformNode, materials: Materials, id: string, x: number, z: number) {
  const stack = CreateCylinder(`${id} hay`, { height: 2.3, diameterTop: 0.12, diameterBottom: 1.85, tessellation: 8 }, scene)
  adopt(stack, node, materials.hay, x, 1.15, z, null, false, true)
}

function layWoodpile(scene: Scene, node: TransformNode, materials: Materials, id: string, x: number, z: number) {
  for (let row = 0; row < 3; row++) {
    for (let i = 0; i < 4 - row; i++) {
      const log = cylinder(scene, node, `${id} wood ${row}${i}`, materials.log, 0.12, 0.9, x - 0.3 + i * 0.18 + row * 0.08, 0.14 + row * 0.2, z, null, false)
      log.rotation.x = Math.PI / 2
    }
  }
}

function herd(scene: Scene, node: TransformNode, materials: Materials, id: string, kind: "cattle" | "horses" | "chickens", count: number) {
  for (let i = 0; i < count; i++) {
    const x = -0.8 + i * 0.9
    const z = kind === "chickens" ? -1.3 : 0.1
    if (kind === "chickens") buildHen(scene, node, materials, `${id} hen ${i}`, x, z)
    else if (kind === "horses") buildHorse(scene, node, materials, `${id} horse ${i}`, x, z)
    else buildCow(scene, node, materials, `${id} cow ${i}`, x, z)
  }
}

function buildCow(scene: Scene, node: TransformNode, materials: Materials, name: string, x: number, z: number) {
  box(scene, node, `${name} body`, materials.cattle, 1.35, 0.7, 0.55, x, 0.85, z, null, false)
  box(scene, node, `${name} head`, materials.cattle, 0.38, 0.36, 0.28, x + 0.78, 1.05, z, null, false)
  for (const sx of [-0.35, 0.35]) {
    for (const sz of [-0.16, 0.16]) {
      cylinder(scene, node, `${name} leg ${sx}${sz}`, materials.cattle, 0.1, 0.55, x + sx, 0.28, z + sz, null, false)
    }
  }
}

function buildHorse(scene: Scene, node: TransformNode, materials: Materials, name: string, x: number, z: number) {
  box(scene, node, `${name} body`, materials.horse, 1.5, 0.62, 0.42, x, 1.15, z, null, false)
  box(scene, node, `${name} neck`, materials.horse, 0.28, 0.55, 0.2, x + 0.72, 1.5, z, null, false)
  box(scene, node, `${name} head`, materials.horse, 0.42, 0.22, 0.18, x + 0.98, 1.7, z, null, false)
  cylinder(scene, node, `${name} tail`, materials.horse, 0.06, 0.5, x - 0.78, 1.15, z, null, false)
  for (const sx of [-0.45, 0.45]) {
    for (const sz of [-0.12, 0.12]) {
      cylinder(scene, node, `${name} leg ${sx}${sz}`, materials.horse, 0.08, 0.85, x + sx, 0.42, z + sz, null, false)
    }
  }
}

function buildHen(scene: Scene, node: TransformNode, materials: Materials, name: string, x: number, z: number) {
  sphere(scene, node, `${name} body`, materials.hen, 0.16, x, 0.28, z, null, false)
  sphere(scene, node, `${name} head`, materials.hen, 0.08, x + 0.14, 0.4, z, null, false)
  cylinder(scene, node, `${name} leg`, materials.dark, 0.025, 0.16, x, 0.08, z, null, false)
}

function buildBoardwalks(scene: Scene, root: TransformNode, sampler: SettlementSampler, materials: Materials, spans: readonly BoardwalkSpan[]) {
  let index = 0
  for (const span of spans) {
    const dx = span.bx - span.ax
    const dz = span.bz - span.az
    const length = Math.hypot(dx, dz)
    const yaw = Math.atan2(dx, dz)
    const yStart = sampler.getMorphedElevationAt(span.ax, span.az, 1)
    const yEnd = sampler.getMorphedElevationAt(span.bx, span.bz, 1)
    const climb = Math.atan2(yEnd - yStart, length)
    const steps = Math.max(1, Math.round(length / 2.2))
    const segLen = length / steps
    for (let i = 0; i < steps; i++) {
      const t = (i + 0.5) / steps
      const x = span.ax + dx * t
      const z = span.az + dz * t
      const y = yStart + (yEnd - yStart) * t + 0.12
      const deck = Quaternion.RotationYawPitchRoll(yaw, -climb, 0)
      const plank = box(scene, root, `board ${index}`, materials.deck, span.width, 0.08, segLen + 0.25, x, y, z, null, false, true)
      plank.rotationQuaternion = deck
      if (i % 2 === 0) {
        const sleeper = box(scene, root, `sleeper ${index}`, materials.log, span.width + 0.4, 0.12, 0.22, x, y - 0.1, z, null, false, true)
        sleeper.rotationQuaternion = deck.clone()
      }
      index += 1
    }
  }
}

function buildPalisade(
  scene: Scene,
  root: TransformNode,
  sampler: SettlementSampler,
  shadows: ShadowGenerator,
  materials: Materials,
  points: readonly { x: number, z: number }[],
) {
  const stake = CreateCylinder("palisade stake", { height: 2.7, diameterTop: 0.02, diameterBottom: 0.18, tessellation: 6 }, scene)
  stake.material = materials.log
  stake.parent = root
  stake.renderingGroupId = 1
  stake.isPickable = false
  stake.receiveShadows = true
  stake.alwaysSelectAsActiveMesh = true
  const centers: { x: number, y: number, z: number, yaw: number }[] = []
  for (let i = 0; i < points.length - 1; i++) {
    const a = points[i]
    const b = points[i + 1]
    const length = Math.hypot(b.x - a.x, b.z - a.z)
    const yaw = Math.atan2(b.x - a.x, b.z - a.z)
    const count = Math.max(2, Math.round(length / 0.48))
    const midX = (a.x + b.x) / 2
    const midZ = (a.z + b.z) / 2
    const ground = sampler.getMorphedElevationAt(midX, midZ, 1)
    const bank = box(scene, root, `palisade bank ${i}`, materials.earth, 1.7, 0.8, length, midX, ground - 0.15, midZ, shadows, true, true)
    bank.rotation.y = yaw
    for (let s = 0; s <= count; s++) {
      const t = s / count
      const x = a.x + (b.x - a.x) * t
      const z = a.z + (b.z - a.z) * t
      const y = sampler.getMorphedElevationAt(x, z, 1) - postSink + 1.35
      centers.push({ x, y, z, yaw })
    }
  }
  const buffer = new Float32Array(centers.length * 16)
  const scaling = new Vector3(1, 1, 1)
  const rotation = new Quaternion()
  const position = new Vector3()
  const composed = new Matrix()
  for (let i = 0; i < centers.length; i++) {
    Quaternion.RotationYawPitchRollToRef(centers[i].yaw, 0, 0, rotation)
    position.set(centers[i].x, centers[i].y, centers[i].z)
    Matrix.ComposeToRef(scaling, rotation, position, composed)
    composed.copyToArray(buffer, i * 16)
  }
  stake.thinInstanceSetBuffer("matrix", buffer, 16, false)
  stake.thinInstanceCount = centers.length
  shadows.addShadowCaster(stake)
}

function buildMarketDressing(scene: Scene, root: TransformNode, sampler: SettlementSampler, shadows: ShadowGenerator, materials: Materials) {
  const hearth = place(scene, root, sampler, "market hearth", -108, -15, 0)
  for (let i = 0; i < 10; i++) {
    const angle = (i / 10) * Math.PI * 2
    sphere(scene, hearth, `hearth stone ${i}`, materials.stone, 0.28, Math.cos(angle) * 0.95, 0.18, Math.sin(angle) * 0.95, shadows, false, true)
  }
  cylinder(scene, hearth, "hearth log", materials.dark, 0.16, 1.1, 0, 0.32, 0, null, false).rotation.z = Math.PI / 2
  sphere(scene, hearth, "hearth coals", materials.ember, 0.34, 0, 0.36, 0, null, false)
  const light = new PointLight("market hearth light", new Vector3(0, 0.8, 0), scene)
  light.diffuse = Color3.FromHexString("#ff7a3a").toLinearSpace()
  light.intensity = 16
  light.range = 14
  light.parent = hearth
  const cartA = place(scene, root, sampler, "cart a", -97, -16, 0.6)
  const cartB = place(scene, root, sampler, "cart b", -112, -8, -0.4)
  buildCart(scene, cartA, materials, "cart a")
  buildCart(scene, cartB, materials, "cart b")
  const stack = place(scene, root, sampler, "market stores", -98, -12, 0.2)
  cylinder(scene, stack, "barrel 1", materials.log, 0.55, 0.85, 0, 0.42, 0, null, false, true)
  cylinder(scene, stack, "barrel 2", materials.log, 0.5, 0.8, 0.7, 0.4, 0.15, null, false, true)
  box(scene, stack, "crate", materials.shingle, 0.7, 0.55, 0.55, -0.7, 0.28, 0.2, null, false, true)
}

function buildCart(scene: Scene, node: TransformNode, materials: Materials, name: string) {
  box(scene, node, `${name} bed`, materials.shingle, 1.6, 0.12, 0.85, 0, 0.55, 0, null, false, true)
  box(scene, node, `${name} side`, materials.log, 1.6, 0.28, 0.08, 0, 0.72, 0.38, null, false)
  cylinder(scene, node, `${name} wheel l`, materials.log, 0.7, 0.1, 0.15, 0.35, 0.48, null, false).rotation.z = Math.PI / 2
  cylinder(scene, node, `${name} wheel r`, materials.log, 0.7, 0.1, 0.15, 0.35, -0.48, null, false).rotation.z = Math.PI / 2
  const tongue = cylinder(scene, node, `${name} tongue`, materials.log, 0.08, 1.3, 1.15, 0.45, 0, null, false)
  tongue.rotation.z = Math.PI / 2
}

function layPlinth(
  scene: Scene,
  node: TransformNode,
  shadows: ShadowGenerator,
  materials: Materials,
  id: string,
  width: number,
  depth: number,
  show: number,
) {
  const height = plinthSink + show
  box(scene, node, `${id} plinth`, materials.stone, width, height, depth, 0, show - height / 2, 0, shadows, true, true)
}

function layRoof(
  scene: Scene,
  node: TransformNode,
  shadows: ShadowGenerator,
  materials: Materials,
  material: PBRMaterial,
  id: string,
  width: number,
  depth: number,
  eaves: number,
  pitch: number,
) {
  const rise = depth * pitch
  const slope = Math.atan(rise / (depth / 2))
  const panel = Math.hypot(depth / 2, rise) + 0.45
  const half = panel / 2
  const ridgeY = eaves + rise
  for (const sign of [-1, 1] as const) {
    const leaf = box(
      scene, node, `${id} roof ${sign}`, material, width, 0.12, panel,
      0, ridgeY - half * Math.sin(slope), sign * half * Math.cos(slope), shadows, true, true,
    )
    leaf.rotation.x = sign * slope
  }
  const ridge = cylinder(scene, node, `${id} ridge`, materials.log, 0.12, width + 0.15, 0, ridgeY + 0.05, 0, null, false)
  ridge.rotation.z = Math.PI / 2
  for (const end of [-1, 1] as const) {
    for (const lean of [-1, 1] as const) {
      const pole = cylinder(scene, node, `${id} kozliny ${end}${lean}`, materials.log, 0.07, depth * 0.62, end * (width / 2), ridgeY - 0.15, 0, null, false)
      pole.rotation.x = lean * 0.85
    }
  }
  box(scene, node, `${id} smoke`, materials.dark, 0.4, 0.32, 0.22, width * 0.22, ridgeY - rise * 0.25, depth * 0.22, null, false)
}

function place(scene: Scene, root: TransformNode, sampler: SettlementSampler, name: string, x: number, z: number, rotationY: number) {
  const node = new TransformNode(name, scene)
  node.parent = root
  node.position.set(x, sampler.getMorphedElevationAt(x, z, 1), z)
  node.rotation.y = rotationY
  return node
}

function box(
  scene: Scene,
  parent: TransformNode,
  name: string,
  material: PBRMaterial,
  width: number,
  height: number,
  depth: number,
  x: number,
  y: number,
  z: number,
  shadows: ShadowGenerator | null,
  cast: boolean,
  receive = false,
) {
  const mesh = CreateBox(name, { width, height, depth }, scene)
  return adopt(mesh, parent, material, x, y, z, shadows, cast, receive)
}

function cylinder(
  scene: Scene,
  parent: TransformNode,
  name: string,
  material: PBRMaterial,
  diameter: number,
  height: number,
  x: number,
  y: number,
  z: number,
  shadows: ShadowGenerator | null,
  cast: boolean,
  receive = false,
) {
  const mesh = CreateCylinder(name, { diameter, height, tessellation: 8 }, scene)
  return adopt(mesh, parent, material, x, y, z, shadows, cast, receive)
}

function sphere(
  scene: Scene,
  parent: TransformNode,
  name: string,
  material: PBRMaterial,
  diameter: number,
  x: number,
  y: number,
  z: number,
  shadows: ShadowGenerator | null,
  cast: boolean,
  receive = false,
) {
  const mesh = CreateSphere(name, { diameter, segments: 6 }, scene)
  return adopt(mesh, parent, material, x, y, z, shadows, cast, receive)
}

function adopt(
  mesh: Mesh,
  parent: TransformNode,
  material: PBRMaterial,
  x: number,
  y: number,
  z: number,
  shadows: ShadowGenerator | null,
  cast: boolean,
  receive: boolean,
) {
  mesh.parent = parent
  mesh.position.set(x, y, z)
  mesh.material = material
  mesh.renderingGroupId = 1
  mesh.isPickable = false
  mesh.receiveShadows = receive
  if (cast && shadows) shadows.addShadowCaster(mesh)
  return mesh
}

function stallCloth(materials: Materials, id: string) {
  if (id.endsWith("fur")) return materials.linen.madder
  if (id.endsWith("wax")) return materials.linen.cream
  if (id.endsWith("amber")) return materials.linen.ochre
  if (id.endsWith("pottery")) return materials.linen.madder
  if (id.endsWith("salt")) return materials.linen.indigo
  if (id.endsWith("grain")) return materials.linen.cream
  return materials.linen.ochre
}

function buildMaterials(scene: Scene): Materials {
  const library = createSettlementTextureLibrary()
  const log = textured(scene, "log wall", library.logWall, "#6e583e", 0.82, 0)
  const thatch = textured(scene, "thatch roof", library.thatch, "#a4946a", 0.94, 0)
  const shingle = textured(scene, "shingle plank", library.shinglePlank, "#7c6c56", 0.76, 0)
  const deck = textured(scene, "boardwalk plank", library.shinglePlank, "#8e7b62", 0.74, 0)
  const stone = textured(scene, "fieldstone", library.fieldstone, "#c8c2b4", 0.86, 0)
  const earth = textured(scene, "embankment", library.fieldstone, "#8d6a45", 0.94, 0)
  const linenTex = uploadSet(scene, "linen", library.linen)
  const linen = {
    cream: tint(scene, "linen cream", linenTex, "#f0e2c4", 0.84),
    ochre: tint(scene, "linen ochre", linenTex, "#e0a050", 0.84),
    madder: tint(scene, "linen madder", linenTex, "#a84848", 0.84),
    indigo: tint(scene, "linen indigo", linenTex, "#3c4c78", 0.84),
  }
  return {
    log, thatch, shingle, deck, stone, earth, linen,
    iron: flat(scene, "iron", "#2c2e32", 0.42, 0.82),
    dark: flat(scene, "charred", "#2a211c", 0.9, 0),
    ember: emissive(scene, "embers", "#ff4a1c"),
    amber: flat(scene, "amber", "#e89420", 0.28, 0.05),
    silver: flat(scene, "silver", "#c9d0d6", 0.32, 0.9),
    wax: flat(scene, "beeswax", "#e2b84a", 0.45, 0),
    clay: flat(scene, "pottery", "#a86448", 0.72, 0),
    hide: flat(scene, "pelts", "#4a3428", 0.88, 0),
    sack: flat(scene, "sacks", "#c2b48a", 0.9, 0),
    hay: flat(scene, "hay", "#d8b056", 0.95, 0),
    cattle: flat(scene, "cattle", "#6e4a32", 0.8, 0),
    horse: flat(scene, "horse", "#5c4030", 0.78, 0),
    hen: flat(scene, "hen", "#c4b49a", 0.8, 0),
    glass: flat(scene, "glass", "#8fbfb0", 0.18, 0.05),
  }
}

interface Uploaded {
  albedo: DynamicTexture
  bump: DynamicTexture
  rough: DynamicTexture
}

function textured(scene: Scene, name: string, maps: SurfaceMaps, tintHex: string, roughness: number, metallic: number) {
  return bind(scene, name, uploadSet(scene, name, maps), tintHex, roughness, metallic)
}

function tint(scene: Scene, name: string, maps: Uploaded, tintHex: string, roughness: number) {
  return bind(scene, name, maps, tintHex, roughness, 0)
}

function bind(scene: Scene, name: string, maps: Uploaded, tintHex: string, roughness: number, metallic: number) {
  const material = new PBRMaterial(name, scene)
  material.albedoColor = Color3.FromHexString(tintHex).toLinearSpace()
  material.albedoTexture = maps.albedo
  material.bumpTexture = maps.bump
  material.metallicTexture = maps.rough
  material.useRoughnessFromMetallicTextureGreen = true
  material.useMetallnessFromMetallicTextureBlue = false
  material.roughness = roughness
  material.metallic = metallic
  finish(material)
  return material
}

function flat(scene: Scene, name: string, hex: string, roughness: number, metallic: number) {
  const material = new PBRMaterial(name, scene)
  material.albedoColor = Color3.FromHexString(hex).toLinearSpace()
  material.roughness = roughness
  material.metallic = metallic
  finish(material)
  return material
}

function emissive(scene: Scene, name: string, hex: string) {
  const material = flat(scene, name, hex, 0.55, 0)
  material.emissiveColor = Color3.FromHexString(hex).toLinearSpace()
  material.emissiveIntensity = 1.4
  return material
}

function finish(material: PBRMaterial) {
  material.specularIntensity = 0.08
  material.environmentIntensity = 0.45
  material.directIntensity = 1.2
  material.maxSimultaneousLights = 4
}

function uploadSet(scene: Scene, name: string, maps: SurfaceMaps): Uploaded {
  return {
    albedo: uploadCanvas(scene, `${name} albedo`, maps.albedo),
    bump: uploadCanvas(scene, `${name} normal`, maps.normal),
    rough: uploadCanvas(scene, `${name} rough`, maps.roughness),
  }
}

function uploadCanvas(scene: Scene, name: string, source: HTMLCanvasElement) {
  const texture = new DynamicTexture(name, { width: source.width, height: source.height }, scene, true, Texture.TRILINEAR_SAMPLINGMODE)
  texture.getContext().drawImage(source, 0, 0)
  texture.update(false)
  texture.wrapU = Texture.WRAP_ADDRESSMODE
  texture.wrapV = Texture.WRAP_ADDRESSMODE
  return texture
}
