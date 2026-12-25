import { type ShadowGenerator } from "@babylonjs/core/Lights/Shadows/shadowGenerator"
import { PBRMaterial } from "@babylonjs/core/Materials/PBR/pbrMaterial"
import { DynamicTexture } from "@babylonjs/core/Materials/Textures/dynamicTexture"
import { Texture } from "@babylonjs/core/Materials/Textures/texture"
import { Color3 } from "@babylonjs/core/Maths/math.color"
import { Matrix, Quaternion, Vector3 } from "@babylonjs/core/Maths/math.vector"
import { CreateCylinder } from "@babylonjs/core/Meshes/Builders/cylinderBuilder"
import { CreateIcoSphere } from "@babylonjs/core/Meshes/Builders/icoSphereBuilder"
import { Mesh } from "@babylonjs/core/Meshes/mesh"
import "@babylonjs/core/Meshes/thinInstanceMesh"
import { type Scene } from "@babylonjs/core/scene"
import { computeModernForestScale } from "./morphState"
import { landmarks, type Point } from "./szurpilyLayout"

const spruceGreen = "#223d23"
const spruceTip = "#3b5d31"
const leafGreens = ["#3b612a", "#4f7634", "#66853c"] as const
const persistentSpacing = 20
const modernSpacing = 8
const mapLimit = 496
const hillClearRadius = 150
const watchtowerIsland = { x: 142, z: 493, radius: 24 }
const canalWest = { x: -64, z: 104 }
const canalEast = { x: -26, z: 72 }

export interface ForestSampler {
  getElevationAt(x: number, z: number): number
  getWaterSurfaceAt(x: number, z: number): number | null
  getSlopeAt(x: number, z: number): number
}

export type TreeSpecies = "spruce" | "pine" | "birch" | "oak"

export interface ForestSite {
  species: TreeSpecies
  x: number
  y: number
  z: number
  rotation: number
  scale: number
  modern: boolean
}

export interface SzurpilyForest {
  readonly treeCount: number
  setMorphProgress(t: number): void
}

export function planForest(sampler: ForestSampler, random: () => number = mulberry32(1270)): ForestSite[] {
  const sites: ForestSite[] = []
  scatter(sampler, random, sites, modernSpacing, true)
  scatter(sampler, random, sites, persistentSpacing, false)
  return sites
}

export function createForest(scene: Scene, sampler: ForestSampler, shadows: ShadowGenerator): SzurpilyForest {
  const sites = planForest(sampler)
  const prototypes = {
    spruce: buildSpruce(scene),
    pine: buildPine(scene),
    birch: buildBirch(scene),
    oak: buildOak(scene),
  }
  const entries = (Object.keys(prototypes) as TreeSpecies[]).map((species) => {
    const mesh = prototypes[species]
    const group = sites.filter((site) => site.species === species)
    const buffer = new Float32Array(Math.max(1, group.length) * 16)
    mesh.thinInstanceSetBuffer("matrix", buffer, 16, false)
    shadows.addShadowCaster(mesh)
    return { mesh, group, buffer }
  })

  let appliedScale = Number.NaN
  const forest: SzurpilyForest = {
    treeCount: sites.length,
    setMorphProgress(t: number) {
      const scale = computeModernForestScale(t)
      if (scale === appliedScale) return
      appliedScale = scale
      const showModern = scale > 0.015
      for (const entry of entries) {
        let count = 0
        for (const site of entry.group) {
          if (site.modern && !showModern) continue
          writeInstance(entry.buffer, count, site, site.modern ? scale : 1)
          count += 1
        }
        entry.mesh.thinInstanceCount = count
        entry.mesh.setEnabled(count > 0)
        entry.mesh.thinInstanceBufferUpdated("matrix")
        entry.mesh.thinInstanceRefreshBoundingInfo(true)
      }
    },
  }
  forest.setMorphProgress(0)
  return forest
}

function scatter(sampler: ForestSampler, random: () => number, sites: ForestSite[], spacing: number, modern: boolean) {
  for (let z = -mapLimit; z <= mapLimit; z += spacing) {
    for (let x = -mapLimit; x <= mapLimit; x += spacing) {
      const px = x + (random() - 0.5) * spacing
      const pz = z + (random() - 0.5) * spacing
      if (Math.abs(px) > mapLimit || Math.abs(pz) > mapLimit) continue
      if (sampler.getWaterSurfaceAt(px, pz) !== null) continue
      if (sampler.getSlopeAt(px, pz) > (modern ? 0.9 : 0.62)) continue
      const elevation = sampler.getElevationAt(px, pz)
      if (modern ? !isModernForest(px, pz) : !isPersistentForest(px, pz, elevation)) continue
      sites.push({
        species: chooseSpecies(random, elevation, pz),
        x: px,
        y: elevation,
        z: pz,
        rotation: random() * Math.PI * 2,
        scale: 0.86 + random() * 0.38,
        modern,
      })
    }
  }
}

function isModernForest(x: number, z: number) {
  if (Math.hypot(x - landmarks.summit.x, z - landmarks.summit.z) < 115) return true
  if (canalMargin(x, z)) return true
  const fromMarket = Math.hypot(x - landmarks.market.x, z - landmarks.market.z)
  return fromMarket > 38 && fromMarket < 96
    && Math.hypot(x - landmarks.homesteads.x, z - landmarks.homesteads.z) > 70
    && Math.hypot(x - landmarks.nobleZagroda.x, z - landmarks.nobleZagroda.z) > 42
}

function isPersistentForest(x: number, z: number, elevation: number) {
  if (isModernForest(x, z)) return false
  if (Math.hypot(x - landmarks.summit.x, z - landmarks.summit.z) < hillClearRadius) return false
  if (Math.hypot(x - landmarks.market.x, z - landmarks.market.z) < 125) return false
  if (Math.hypot(x - landmarks.homesteads.x, z - landmarks.homesteads.z) < 105) return false
  if (Math.hypot(x - landmarks.nobleZagroda.x, z - landmarks.nobleZagroda.z) < 55) return false
  if (Math.hypot(x - watchtowerIsland.x, z - watchtowerIsland.z) < watchtowerIsland.radius) return true
  if (z > 500) return true
  if (z > 470 && x > -30 && x < 210) return true
  if (x > 150 && z < 360) return true
  if (x < -300 || z < -300) return true
  return elevation > 28
}

function canalMargin(x: number, z: number) {
  const distance = distanceToSegment(x, z, canalWest, canalEast)
  return distance > 5 && distance < 18
}

function distanceToSegment(x: number, z: number, a: Point, b: Point) {
  const abx = b.x - a.x
  const abz = b.z - a.z
  const lengthSq = abx * abx + abz * abz
  const t = lengthSq === 0 ? 0 : Math.min(1, Math.max(0, ((x - a.x) * abx + (z - a.z) * abz) / lengthSq))
  return Math.hypot(x - (a.x + abx * t), z - (a.z + abz * t))
}

function chooseSpecies(random: () => number, elevation: number, z: number): TreeSpecies {
  const roll = random()
  if (elevation > 28 || z > 300) {
    if (roll < 0.5) return "spruce"
    if (roll < 0.82) return "pine"
    return "birch"
  }
  if (roll < 0.34) return "oak"
  if (roll < 0.62) return "birch"
  if (roll < 0.84) return "pine"
  return "spruce"
}

function buildSpruce(scene: Scene) {
  return buildConifer(scene, "Norway spruce", true, mulberry32(11))
}

function buildPine(scene: Scene) {
  return buildConifer(scene, "Scots pine", false, mulberry32(29))
}

function buildBirch(scene: Scene) {
  return buildBroadleaf(scene, "Silver birch", true, mulberry32(47))
}

function buildOak(scene: Scene) {
  return buildBroadleaf(scene, "Baltic oak", false, mulberry32(71))
}

function buildConifer(scene: Scene, name: string, spruce: boolean, random: () => number) {
  const bark = surfaceMaterial(scene, `${name} bark`, null, speckledBark(
    scene, `${name} bark texture`, spruce ? "#2a241c" : "#4a3828", spruce ? "#120e0c" : "#241910", false,
  ))
  const trunkHeight = spruce ? 3.4 : 6.6
  const trunk = CreateCylinder(`${name} trunk`, {
    height: trunkHeight,
    diameterTop: spruce ? 0.28 : 0.34,
    diameterBottom: spruce ? 0.62 : 0.72,
    tessellation: 7,
  }, scene)
  trunk.position.y = trunkHeight / 2
  trunk.material = bark
  const parts: Mesh[] = [trunk]
  const tiers = 4
  for (let i = 0; i < tiers; i++) {
    const t = i / (tiers - 1)
    const diameter = (spruce ? 7.4 : 8.6) * (1 - t * 0.7)
    const coneHeight = spruce ? 5.2 : 3.1
    const cone = CreateCylinder(`${name} bough ${i}`, {
      height: coneHeight,
      diameterTop: Math.max(0.12, diameter * 0.05),
      diameterBottom: diameter,
      tessellation: 8,
    }, scene)
    cone.position.set((random() - 0.5) * 0.8, (spruce ? 2.6 : 5.8) + i * (spruce ? 2.45 : 1.75), (random() - 0.5) * 0.8)
    cone.rotation.y = random() * Math.PI
    cone.material = surfaceMaterial(scene, `${name} needles ${i}`, Color3.Lerp(
      Color3.FromHexString(spruceGreen), Color3.FromHexString(spruceTip), t,
    ))
    parts.push(cone)
  }
  return hideMaster(mergeParts(name, parts))
}

function buildBroadleaf(scene: Scene, name: string, birch: boolean, random: () => number) {
  const bark = surfaceMaterial(scene, `${name} bark`, null, speckledBark(
    scene,
    `${name} bark texture`,
    birch ? "#ddd8cc" : "#5a4030",
    birch ? "#667068" : "#2a2118",
    birch,
  ))
  const trunkHeight = birch ? 8.5 : 4.4
  const trunk = CreateCylinder(`${name} trunk`, {
    height: trunkHeight,
    diameterTop: birch ? 0.2 : 0.52,
    diameterBottom: birch ? 0.42 : 0.98,
    tessellation: 7,
  }, scene)
  trunk.position.y = trunkHeight / 2
  trunk.material = bark
  const parts: Mesh[] = [trunk]
  for (let i = 0; i < 5; i++) {
    const radius = birch ? 2.05 + random() * 0.85 : 2.7 + random() * 1.15
    const crown = CreateIcoSphere(`${name} crown ${i}`, { radius, subdivisions: 1, flat: false }, scene)
    crown.scaling.set(1, 0.74, 1)
    const spread = birch ? 1.5 : 2.6
    crown.position.set(
      (random() - 0.5) * spread,
      (birch ? 6.4 : 4.6) + (i % 3) * (birch ? 1.15 : 1.35) + random() * 0.4,
      (random() - 0.5) * spread,
    )
    crown.material = surfaceMaterial(scene, `${name} leaves ${i}`, Color3.FromHexString(leafGreens[i % leafGreens.length]))
    parts.push(crown)
  }
  return hideMaster(mergeParts(name, parts))
}

function mergeParts(name: string, parts: Mesh[]) {
  const merged = Mesh.MergeMeshes(parts, true, true, undefined, true, true)
  if (!merged) throw new Error(`Could not build ${name}`)
  merged.name = name
  merged.renderingGroupId = 1
  merged.alwaysSelectAsActiveMesh = true
  merged.isPickable = false
  merged.receiveShadows = false
  return merged
}

function hideMaster(mesh: Mesh) {
  // Thin instance matrices multiply by the master mesh's world matrix, and Babylon skips
  // drawing the master mesh whenever thinInstanceCount > 0, so keep the origin at (0, 0, 0).
  mesh.position.set(0, 0, 0)
  return mesh
}

function surfaceMaterial(scene: Scene, name: string, color: Color3 | null, albedo?: DynamicTexture) {
  const material = new PBRMaterial(name, scene)
  material.albedoColor = color ? color.toLinearSpace() : Color3.White()
  if (albedo) material.albedoTexture = albedo
  material.roughness = 0.92
  material.metallic = 0
  material.specularIntensity = 0.04
  material.environmentIntensity = 0.45
  material.directIntensity = 1.25
  material.maxSimultaneousLights = 2
  return material
}

function speckledBark(scene: Scene, name: string, base: string, mark: string, stripes: boolean) {
  const size = 64
  const texture = new DynamicTexture(name, { width: size, height: size }, scene, false)
  const context = texture.getContext()
  context.fillStyle = base
  context.fillRect(0, 0, size, size)
  context.fillStyle = mark
  const random = mulberry32(stripes ? 17 : 43)
  if (stripes) {
    for (let y = 3; y < size; y += 6) context.fillRect(0, y, size, random() > 0.4 ? 2 : 1)
  }
  for (let i = 0; i < 48; i++) context.fillRect(random() * size, random() * size, 1 + random() * 2, 1)
  texture.update(false)
  texture.wrapU = Texture.WRAP_ADDRESSMODE
  texture.wrapV = Texture.WRAP_ADDRESSMODE
  return texture
}

const scaling = new Vector3()
const rotation = new Quaternion()
const position = new Vector3()
const composed = new Matrix()

function writeInstance(buffer: Float32Array, index: number, site: ForestSite, scaleMul: number) {
  const scale = site.scale * scaleMul
  scaling.set(scale, scale, scale)
  Quaternion.RotationYawPitchRollToRef(site.rotation, 0, 0, rotation)
  position.set(site.x, site.y, site.z)
  Matrix.ComposeToRef(scaling, rotation, position, composed)
  composed.copyToArray(buffer, index * 16)
}

function mulberry32(seed: number) {
  let state = seed >>> 0
  return () => {
    state = (state + 0x6d2b79f5) | 0
    let value = Math.imul(state ^ (state >>> 15), 1 | state)
    value = (value + Math.imul(value ^ (value >>> 7), 61 | value)) ^ value
    return ((value ^ (value >>> 14)) >>> 0) / 4294967296
  }
}
