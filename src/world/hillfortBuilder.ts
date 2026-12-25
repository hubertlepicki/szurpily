import { type ShadowGenerator } from "@babylonjs/core/Lights/Shadows/shadowGenerator"
import { PointLight } from "@babylonjs/core/Lights/pointLight"
import { PBRMaterial } from "@babylonjs/core/Materials/PBR/pbrMaterial"
import { DynamicTexture } from "@babylonjs/core/Materials/Textures/dynamicTexture"
import { Texture } from "@babylonjs/core/Materials/Textures/texture"
import { Color3 } from "@babylonjs/core/Maths/math.color"
import { Vector3 } from "@babylonjs/core/Maths/math.vector"
import { CreateBox } from "@babylonjs/core/Meshes/Builders/boxBuilder"
import { CreateCylinder } from "@babylonjs/core/Meshes/Builders/cylinderBuilder"
import { CreateSphere } from "@babylonjs/core/Meshes/Builders/sphereBuilder"
import { Mesh } from "@babylonjs/core/Meshes/mesh"
import { TransformNode } from "@babylonjs/core/Meshes/transformNode"
import { type Scene } from "@babylonjs/core/scene"
import { type CollisionSystem } from "../player/collisionSystem"
import { computeMedievalEmergence } from "./morphState"
import { createHillfortTextureLibrary, createSettlementTextureLibrary, type SurfaceMaps } from "./pbrTextures"
import {
  getBridgeDeckHeightAt,
  planHillfort,
  registerHillfortColliders,
  registerHillfortDecks,
  type BridgeSampler,
  type SolidFootprint,
  type WallSpan,
} from "./hillfortPlan"
import { landmarks, type Point } from "./szurpilyLayout"

export interface SzurpilyHillfort {
  readonly structureCount: number
  setMorphProgress(t: number): void
}

interface Materials {
  oak: PBRMaterial
  deck: PBRMaterial
  stone: PBRMaterial
  thatch: PBRMaterial
  shingle: PBRMaterial
  earth: PBRMaterial
  cobble: PBRMaterial
  recess: PBRMaterial
  fire: PBRMaterial
  shieldRed: PBRMaterial
  shieldOchre: PBRMaterial
  shieldGreen: PBRMaterial
}

const oak = "#6c5840"
const stone = "#948c7a"
const thatch = "#a4946a"

export function createHillfort(
  scene: Scene,
  sampler: BridgeSampler,
  shadows: ShadowGenerator,
  collision: CollisionSystem,
): SzurpilyHillfort {
  const plan = planHillfort()
  const root = new TransformNode("Góra Zamkowa 1270", scene)
  const materials = buildMaterials(scene)
  let progress = 0
  const emerged = () => progress > 0.35
  registerHillfortColliders(collision, emerged)
  registerHillfortDecks(collision, sampler, emerged)

  buildBridge(scene, root, sampler, shadows, materials)
  for (const wall of plan.lowerWalls) buildRampart(scene, root, sampler, shadows, materials, wall, landmarks.summit, true)
  for (const wall of plan.upperWalls) buildRampart(scene, root, sampler, shadows, materials, wall, landmarks.summit, false)
  buildGatehouse(scene, root, sampler, shadows, materials, plan.southPiers, 4.2, true)
  buildGatehouse(scene, root, sampler, shadows, materials, plan.southeastPiers, 3.6, true)
  buildGatehouse(scene, root, sampler, shadows, materials, plan.upperPiers, 4.2, false)
  buildRoad(scene, root, sampler, shadows, materials, plan.road, plan.roadWidth)
  for (const hall of plan.halls) buildHall(scene, root, sampler, shadows, materials, hall)
  buildWatchtower(scene, root, sampler, shadows, materials)
  buildArmoury(scene, root, sampler, shadows, materials, plan.racks[0])

  const hillfort: SzurpilyHillfort = {
    structureCount: plan.lowerWalls.length + plan.upperWalls.length + plan.halls.length + plan.racks.length + 6,
    setMorphProgress(t: number) {
      progress = t
      const emerge = computeMedievalEmergence(t)
      root.position.y = -(1 - emerge) * 6
      root.setEnabled(emerge > 0.01)
    },
  }
  hillfort.setMorphProgress(0)
  return hillfort
}

function buildBridge(scene: Scene, root: TransformNode, sampler: BridgeSampler, shadows: ShadowGenerator, materials: Materials) {
  const plan = planHillfort()
  const node = new TransformNode("canal timber bridge", scene)
  node.parent = root
  const bays = 8
  for (let bay = 0; bay <= bays; bay++) {
    const t = bay / bays
    const at = lerp(plan.bridgeSouth, plan.bridgeNorth, t)
    const deck = getBridgeDeckHeightAt(at.x, at.z, sampler) ?? sampler.getMorphedElevationAt(at.x, at.z, 1)
    const yaw = heading(plan.bridgeSouth, plan.bridgeNorth)
    const side = yaw + Math.PI / 2
    for (const sign of [-1, 1]) {
      const x = at.x + Math.sin(side) * 1.55 * sign
      const z = at.z + Math.cos(side) * 1.55 * sign
      const top = deck - 0.28
      const bottom = -4
      cylinder(scene, node, `piling ${bay} ${sign}`, materials.oak, 0.38, top - bottom, x, (top + bottom) / 2, z, shadows, true)
    }
    const brace = box(scene, node, `brace ${bay}`, materials.oak, 3.1, 0.16, 0.16, at.x, deck - 1.55, at.z, shadows, true)
    brace.rotation.y = yaw
    brace.rotation.z = signLean(bay)
    if (bay === bays) continue
    const next = lerp(plan.bridgeSouth, plan.bridgeNorth, (bay + 1) / bays)
    const nextDeck = getBridgeDeckHeightAt(next.x, next.z, sampler) ?? deck
    const mid = lerp(at, next, 0.5)
    const span = Math.hypot(next.x - at.x, next.z - at.z)
    const deckPitch = -Math.atan2(nextDeck - deck, span)
    const plank = box(scene, node, `deck ${bay}`, materials.deck, plan.bridgeWidth, 0.14, span + 0.14, mid.x, (deck + nextDeck) / 2, mid.z, shadows, true, true)
    plank.rotation.y = yaw
    plank.rotation.x = deckPitch
    for (const sign of [-1, 1]) {
      const railY = (deck + nextDeck) / 2 + 0.95
      const rail = box(scene, node, `rail ${bay} ${sign}`, materials.oak, 0.1, 0.1, span + 0.1, mid.x + Math.sin(side) * 2.05 * sign, railY, mid.z + Math.cos(side) * 2.05 * sign, shadows, false)
      rail.rotation.y = yaw
      rail.rotation.x = deckPitch
      const post = cylinder(scene, node, `rail post ${bay} ${sign}`, materials.oak, 0.14, 1.15, at.x + Math.sin(side) * 2.05 * sign, deck + 0.45, at.z + Math.cos(side) * 2.05 * sign, shadows, false)
      post.rotation.y = yaw
    }
  }
  buildAbutment(scene, node, sampler, shadows, materials, plan.bridgeSouth, heading(plan.bridgeSouth, plan.bridgeNorth), "south abutment")
  buildAbutment(scene, node, sampler, shadows, materials, plan.bridgeNorth, heading(plan.bridgeNorth, plan.bridgeSouth), "north abutment")
}

function signLean(bay: number) {
  return bay % 2 === 0 ? 0.55 : -0.55
}

function buildAbutment(
  scene: Scene,
  parent: TransformNode,
  sampler: BridgeSampler,
  shadows: ShadowGenerator,
  materials: Materials,
  at: Point,
  yaw: number,
  name: string,
) {
  const ground = sampler.getMorphedElevationAt(at.x, at.z, 1)
  const deck = getBridgeDeckHeightAt(at.x, at.z, sampler) ?? ground
  const bottom = ground - 2.5
  const top = Math.min(ground, deck) - 0.05
  const pier = box(scene, parent, name, materials.stone, 5.6, Math.max(0.5, top - bottom), 3.0, at.x, (top + bottom) / 2, at.z, shadows, true, true)
  pier.rotation.y = yaw
  const cap = box(scene, parent, `${name} timber`, materials.oak, 5.4, 0.16, 2.8, at.x, top + 0.04, at.z, shadows, true)
  cap.rotation.y = yaw
}

function buildRampart(
  scene: Scene,
  root: TransformNode,
  sampler: BridgeSampler,
  shadows: ShadowGenerator,
  materials: Materials,
  wall: WallSpan,
  interior: Point,
  palisade: boolean,
) {
  const length = Math.hypot(wall.x2 - wall.x1, wall.z2 - wall.z1)
  const yaw = Math.atan2(wall.x2 - wall.x1, wall.z2 - wall.z1)
  const node = new TransformNode("rampart", scene)
  node.parent = root
  node.position.set((wall.x1 + wall.x2) / 2, 0, (wall.z1 + wall.z2) / 2)
  node.rotation.y = yaw
  const y1 = sampler.getMorphedElevationAt(wall.x1, wall.z1, 1)
  const y2 = sampler.getMorphedElevationAt(wall.x2, wall.z2, 1)
  const foot = Math.min(y1, y2) - 2.5
  const crest = Math.max(y1, y2) + 3.5 + wall.crownExtra
  box(scene, node, "earth crib", materials.earth, 6.4, crest - foot, length + 0.7, 0, (crest + foot) / 2, 0, null, false, true)
  box(scene, node, "stone toe", materials.stone, 5.2, 0.7, length + 0.4, 0, foot + 0.55, 0, null, false, true)
  const parapet = 2.2
  box(scene, node, "breastwork", materials.oak, 1.25, parapet, length, 0, crest + parapet / 2, 0, null, false)
  const slots = Math.max(2, Math.round(length / 2.4))
  for (let slot = 0; slot < slots; slot++) {
    const z = -length / 2 + ((slot + 0.5) * length) / slots
    box(scene, node, `embrasure ${slot}`, materials.recess, 0.38, 0.42, 0.7, 0.55, crest + 1.35, z, null, false)
  }
  const roof = box(scene, node, "gallery roof", materials.shingle, 2.5, 0.14, length + 0.3, 0.35, crest + parapet + 0.2, 0, null, false)
  roof.rotation.z = 0.22
  box(scene, node, "gallery beam", materials.oak, 0.18, 0.18, length, 0, crest + parapet + 0.05, 0, shadows, false)
  if (!palisade) return
  const mid = { x: node.position.x, z: node.position.z }
  const away = outwardFrom(mid, interior)
  const localOut = away.x * Math.cos(yaw) - away.z * Math.sin(yaw)
  const side = localOut >= 0 ? 1 : -1
  const stakes = Math.max(3, Math.round(length / 1.6))
  for (let stake = 0; stake < stakes; stake++) {
    const z = -length / 2 + ((stake + 0.5) * length) / stakes
    const post = cylinder(scene, node, `stake ${stake}`, materials.oak, 0.18, 2.6, side * 2.7, Math.min(y1, y2) + 0.55, z, null, false, 0.08)
    post.scaling.x = 0.7
    post.scaling.y = 1
    post.scaling.z = 0.7
    post.rotation.z = side * 0.08
  }
}

function buildGatehouse(
  scene: Scene,
  root: TransformNode,
  sampler: BridgeSampler,
  shadows: ShadowGenerator,
  materials: Materials,
  piers: readonly SolidFootprint[],
  passageClear: number,
  roof: boolean,
) {
  for (const pier of piers) {
    const ground = sampler.getMorphedElevationAt(pier.x, pier.z, 1)
    const bottom = ground - 2.5
    const top = ground + pier.height
    const node = place(scene, root, pier.id, pier.x, pier.z, pier.rotationY)
    box(scene, node, "pier", materials.oak, pier.halfWidth * 2, top - bottom, pier.halfDepth * 2, 0, (top + bottom) / 2, 0, shadows, true)
    box(scene, node, "plinth", materials.stone, pier.halfWidth * 2 + 0.4, 0.8, pier.halfDepth * 2 + 0.35, 0, bottom + 0.7, 0, shadows, true, true)
    box(scene, node, "slit", materials.recess, 0.28, 0.7, 0.16, 0, ground + pier.height * 0.62, pier.halfDepth + 0.02, null, false)
  }
  const [a, b] = piers
  const ground = sampler.getMorphedElevationAt((a.x + b.x) / 2, (a.z + b.z) / 2, 1)
  const span = Math.hypot(b.x - a.x, b.z - a.z) + a.halfWidth + b.halfWidth
  const node = place(scene, root, `${a.id} chamber`, (a.x + b.x) / 2, (a.z + b.z) / 2, a.rotationY)
  const chamberBottom = ground + passageClear
  const chamberHeight = Math.max(1.3, Math.min(a.height, b.height) - passageClear)
  box(scene, node, "chamber", materials.oak, span, chamberHeight, Math.max(a.halfDepth, b.halfDepth) * 2 + 0.5, 0, chamberBottom + chamberHeight / 2, 0, shadows, true)
  box(scene, node, "firing slit", materials.recess, span * 0.35, 0.38, 0.12, 0, chamberBottom + chamberHeight * 0.55, Math.max(a.halfDepth, b.halfDepth) + 0.3, null, false)
  if (!roof) return
  layRoof(scene, node, shadows, materials.shingle, "gate roof", span + 0.8, Math.max(a.halfDepth, b.halfDepth) * 2 + 1.3, chamberBottom + chamberHeight, 0.42)
}

function buildRoad(
  scene: Scene,
  root: TransformNode,
  sampler: BridgeSampler,
  shadows: ShadowGenerator,
  materials: Materials,
  road: readonly Point[],
  width: number,
) {
  const node = new TransformNode("defender road", scene)
  node.parent = root
  for (let i = 0; i < road.length - 1; i++) {
    const a = road[i]
    const b = road[i + 1]
    const length = Math.hypot(b.x - a.x, b.z - a.z)
    const steps = Math.max(1, Math.round(length / 3.2))
    for (let step = 0; step < steps; step++) {
      const t0 = step / steps
      const t1 = (step + 1) / steps
      const p0 = lerp(a, b, t0)
      const p1 = lerp(a, b, t1)
      const mid = lerp(p0, p1, 0.5)
      const y0 = sampler.getMorphedElevationAt(p0.x, p0.z, 1)
      const y1 = sampler.getMorphedElevationAt(p1.x, p1.z, 1)
      const span = Math.hypot(p1.x - p0.x, p1.z - p0.z)
      const slab = box(scene, node, `cobble ${i} ${step}`, materials.cobble, width, 0.16, span + 0.12, mid.x, Math.min(y0, y1) + 0.04, mid.z, shadows, false, true)
      slab.rotation.y = Math.atan2(p1.x - p0.x, p1.z - p0.z)
      slab.rotation.x = -Math.atan2(y1 - y0, span)
    }
  }
}

function buildHall(scene: Scene, root: TransformNode, sampler: BridgeSampler, shadows: ShadowGenerator, materials: Materials, hall: SolidFootprint) {
  const ground = sampler.getMorphedElevationAt(hall.x, hall.z, 1)
  const node = place(scene, root, hall.id, hall.x, hall.z, hall.rotationY)
  const width = hall.halfWidth * 2
  const depth = hall.halfDepth * 2
  const plinthTop = ground + 0.35
  const plinthBottom = ground - 2.5
  box(scene, node, "plinth", materials.stone, width + 0.6, plinthTop - plinthBottom, depth + 0.55, 0, (plinthTop + plinthBottom) / 2, 0, shadows, true, true)
  box(scene, node, "logs", materials.oak, width, hall.height, depth, 0, plinthTop + hall.height / 2, 0, shadows, true)
  box(scene, node, "door", materials.recess, 1.15, 1.9, 0.12, 0, plinthTop + 0.95, depth / 2 + 0.02, null, false)
  const eaves = plinthTop + hall.height
  layRoof(scene, node, shadows, materials.thatch, "roof", width + 1.1, depth + 0.8, eaves, 0.48)
  for (const end of [-1, 1]) {
    const pole = cylinder(scene, node, `ridge ${end}`, materials.oak, 0.1, depth * 0.55, end * 0.35, eaves + depth * 0.46, end * depth * 0.15, shadows, false)
    pole.rotation.x = end * 0.7
    pole.rotation.z = 0.35
  }
}

function buildWatchtower(scene: Scene, root: TransformNode, sampler: BridgeSampler, shadows: ShadowGenerator, materials: Materials) {
  const at = planHillfort().watchtower
  const ground = sampler.getMorphedElevationAt(at.x, at.z, 1)
  const node = place(scene, root, "watchtower", at.x, at.z, 0)
  const postTop = ground + 6.4
  for (const [sx, sz] of [[-1, -1], [1, -1], [-1, 1], [1, 1]] as const) {
    cylinder(scene, node, `post ${sx}${sz}`, materials.oak, 0.28, postTop - (ground - 1.6), sx * 1.15, (postTop + ground - 1.6) / 2, sz * 1.15, shadows, true)
  }
  box(scene, node, "platform", materials.oak, 3.1, 0.16, 3.1, 0, ground + 4.6, 0, shadows, true)
  box(scene, node, "rail n", materials.oak, 2.6, 0.1, 0.1, 0, ground + 5.55, 1.2, shadows, false)
  box(scene, node, "rail s", materials.oak, 2.6, 0.1, 0.1, 0, ground + 5.55, -1.2, shadows, false)
  box(scene, node, "rail w", materials.oak, 0.1, 0.1, 2.6, -1.2, ground + 5.55, 0, shadows, false)
  layRoof(scene, node, shadows, materials.shingle, "cap", 3.4, 3.4, ground + 6.3, 0.55)
  cylinder(scene, node, "hearth", materials.stone, 0.9, 0.28, 0, ground + 4.82, 0, null, false)
  const flame = sphere(scene, node, "brazier", materials.fire, 0.42, 0, ground + 5.15, 0, null, false)
  flame.scaling.y = 1.3
  const light = new PointLight("beacon", new Vector3(0, ground + 5.4, 0), scene)
  light.parent = node
  light.diffuse = Color3.FromHexString("#ff7a3a").toLinearSpace()
  light.specular = Color3.FromHexString("#ffb080").toLinearSpace()
  light.intensity = 6
  light.range = 22
}

function buildArmoury(scene: Scene, root: TransformNode, sampler: BridgeSampler, shadows: ShadowGenerator, materials: Materials, rack: SolidFootprint) {
  const ground = sampler.getMorphedElevationAt(rack.x, rack.z, 1)
  const node = place(scene, root, rack.id, rack.x, rack.z, rack.rotationY)
  box(scene, node, "beam", materials.oak, rack.halfWidth * 2, 0.12, 0.12, 0, ground + 1.35, 0, shadows, false)
  cylinder(scene, node, "leg l", materials.oak, 0.1, 1.35, -rack.halfWidth + 0.1, ground + 0.67, 0, shadows, false)
  cylinder(scene, node, "leg r", materials.oak, 0.1, 1.35, rack.halfWidth - 0.1, ground + 0.67, 0, shadows, false)
  for (let spear = 0; spear < 6; spear++) {
    const x = -rack.halfWidth + 0.25 + spear * 0.38
    const shaft = cylinder(scene, node, `spear ${spear}`, materials.oak, 0.045, 2.3, x, ground + 1.35, 0, shadows, false)
    shaft.rotation.z = 0.04
  }
  const shields: [string, PBRMaterial, number, number][] = [
    ["red", materials.shieldRed, 16, 214],
    ["ochre", materials.shieldOchre, 30, 218],
    ["green", materials.shieldGreen, 12, 246],
  ]
  for (const [name, material, x, z] of shields) {
    const y = sampler.getMorphedElevationAt(x, z, 1)
    const shield = cylinder(scene, root, `shield ${name}`, material, 0.92, 0.08, x, y + 0.7, z, null, false)
    shield.rotation.z = Math.PI / 2
    shield.rotation.y = 0.4
  }
}

function layRoof(
  scene: Scene,
  node: TransformNode,
  shadows: ShadowGenerator,
  material: PBRMaterial,
  name: string,
  width: number,
  depth: number,
  eaves: number,
  pitch: number,
) {
  const rise = depth * pitch
  const slopeLength = Math.hypot(depth / 2, rise)
  const tilt = Math.atan2(rise, depth / 2)
  for (const side of [-1, 1]) {
    const slope = box(scene, node, `${name} ${side}`, material, width, 0.12, slopeLength, 0, eaves + rise / 2, side * depth / 4, shadows, true)
    slope.rotation.x = side * tilt
  }
  box(scene, node, `${name} ridge`, material, width, 0.1, 0.16, 0, eaves + rise, 0, shadows, false)
}

function place(scene: Scene, root: TransformNode, name: string, x: number, z: number, yaw: number) {
  const node = new TransformNode(name, scene)
  node.parent = root
  node.position.set(x, 0, z)
  node.rotation.y = yaw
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
  topRatio = 0.9,
) {
  const mesh = CreateCylinder(name, { diameter, diameterTop: diameter * topRatio, height, tessellation: 7 }, scene)
  return adopt(mesh, parent, material, x, y, z, shadows, cast, false)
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
) {
  const mesh = CreateSphere(name, { diameter, segments: 6 }, scene)
  return adopt(mesh, parent, material, x, y, z, shadows, cast, false)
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

function heading(from: Point, to: Point) {
  return Math.atan2(to.x - from.x, to.z - from.z)
}

function lerp(a: Point, b: Point, t: number) {
  return { x: a.x + (b.x - a.x) * t, z: a.z + (b.z - a.z) * t }
}

function outwardFrom(point: Point, interior: Point) {
  const dx = point.x - interior.x
  const dz = point.z - interior.z
  const length = Math.hypot(dx, dz) || 1
  return { x: dx / length, z: dz / length }
}

function buildMaterials(scene: Scene): Materials {
  const settlement = createSettlementTextureLibrary()
  const hillfort = createHillfortTextureLibrary()
  return {
    oak: textured(scene, "hillfort oak", settlement.logWall, oak, 0.84),
    deck: textured(scene, "bridge deck", settlement.shinglePlank, "#8e7b62", 0.74),
    stone: textured(scene, "hillfort stone", settlement.fieldstone, stone, 0.9),
    thatch: textured(scene, "hillfort thatch", settlement.thatch, thatch, 0.94),
    shingle: textured(scene, "hillfort shingle", settlement.shinglePlank, oak, 0.8),
    earth: textured(scene, "rampart earth", hillfort.rampartEarth, stone, 0.92),
    cobble: textured(scene, "cobble road", hillfort.cobbleRoad, stone, 0.88),
    recess: flat(scene, "embrasure", "#4a4036", 0.9),
    fire: emissive(scene, "beacon fire", "#ff6a2a"),
    shieldRed: flat(scene, "shield red", "#8d3d32", 0.7),
    shieldOchre: flat(scene, "shield ochre", "#c2a15a", 0.68),
    shieldGreen: flat(scene, "shield green", "#3f5a45", 0.72),
  }
}

function textured(scene: Scene, name: string, maps: SurfaceMaps, tintHex: string, roughness: number) {
  const material = new PBRMaterial(name, scene)
  const uploaded = upload(scene, name, maps)
  material.albedoColor = Color3.FromHexString(tintHex).toLinearSpace()
  material.albedoTexture = uploaded.albedo
  material.bumpTexture = uploaded.bump
  material.metallicTexture = uploaded.rough
  material.useRoughnessFromMetallicTextureGreen = true
  material.useMetallnessFromMetallicTextureBlue = false
  material.roughness = roughness
  material.metallic = 0
  finish(material)
  return material
}

function flat(scene: Scene, name: string, hex: string, roughness: number) {
  const material = new PBRMaterial(name, scene)
  material.albedoColor = Color3.FromHexString(hex).toLinearSpace()
  material.roughness = roughness
  material.metallic = 0
  finish(material)
  return material
}

function emissive(scene: Scene, name: string, hex: string) {
  const material = flat(scene, name, hex, 0.5)
  material.emissiveColor = Color3.FromHexString(hex).toLinearSpace()
  material.emissiveIntensity = 1.5
  return material
}

function finish(material: PBRMaterial) {
  material.specularIntensity = 0.08
  material.environmentIntensity = 0.45
  material.directIntensity = 1.2
  material.maxSimultaneousLights = 2
}

function upload(scene: Scene, name: string, maps: SurfaceMaps) {
  const albedo = new DynamicTexture(`${name} albedo`, maps.albedo, scene, false)
  const bump = new DynamicTexture(`${name} normal`, maps.normal, scene, false)
  const rough = new DynamicTexture(`${name} rough`, maps.roughness, scene, false)
  bump.level = 0.65
  for (const texture of [albedo, bump, rough]) {
    texture.update(false)
    texture.wrapU = Texture.WRAP_ADDRESSMODE
    texture.wrapV = Texture.WRAP_ADDRESSMODE
  }
  rough.getAlphaFromRGB = true
  return { albedo, bump, rough }
}
