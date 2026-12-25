import { ParticleSystem } from "@babylonjs/core/Particles/particleSystem"
import { DynamicTexture } from "@babylonjs/core/Materials/Textures/dynamicTexture"
import { PBRMaterial } from "@babylonjs/core/Materials/PBR/pbrMaterial"
import { Color3, Color4 } from "@babylonjs/core/Maths/math.color"
import { Matrix, Quaternion, Vector3 } from "@babylonjs/core/Maths/math.vector"
import { CreatePlane } from "@babylonjs/core/Meshes/Builders/planeBuilder"
import { Mesh } from "@babylonjs/core/Meshes/mesh"
import "@babylonjs/core/Meshes/thinInstanceMesh"
import { type Scene } from "@babylonjs/core/scene"
import { planSettlement } from "./settlementPlan"
import { landmarks } from "./szurpilyLayout"

export interface ShoreSampler {
  getMorphedElevationAt(x: number, z: number, morphProgress: number): number
  getWaterSurfaceAt(x: number, z: number): number | null
}

export interface AtmosphereDetails {
  setMorphProgress(t: number): void
  update(dt: number): void
  dispose(): void
}

interface Cluster {
  x: number
  y: number
  z: number
  yaw: number
  scale: number
  phase: number
}

const market = landmarks.market
const smithy = { x: -84, z: 4 }
const watchtower = { x: 14, z: 232 }
const houseVents = [
  { x: -156, z: -50 },
  { x: -148, z: -96 },
] as const
const settlementPlan = planSettlement()

export function createAtmosphereDetails(scene: Scene, sampler: ShoreSampler): AtmosphereDetails {
  const puff = puffTexture(scene)
  const reeds = buildClusterMesh(scene, "Lakeshore reeds", "#6d7a3e")
  const grass = buildClusterMesh(scene, "Meadow grass", "#8a8344")
  const reedSites = placeReeds(sampler)
  const grassSites = placeMeadow(sampler)
  const reedBuffer = new Float32Array(reedSites.length * 16)
  const grassBuffer = new Float32Array(grassSites.length * 16)
  const smoke = [
    plume(scene, puff, "Market hearth smoke", market.x, market.z, 1.4, sampler),
    plume(scene, puff, "Smithy smoke", smithy.x, smithy.z, 1.8, sampler),
    plume(scene, puff, "House vent smoke 1", houseVents[0].x, houseVents[0].z, 3.1, sampler),
    plume(scene, puff, "House vent smoke 2", houseVents[1].x, houseVents[1].z, 3.1, sampler),
    plume(scene, puff, "Watchtower beacon smoke", watchtower.x, watchtower.z, 6.4, sampler),
  ]
  const embers = [
    sparks(scene, puff, "Smithy embers", smithy.x, smithy.z, 1.3, sampler),
    sparks(scene, puff, "Beacon embers", watchtower.x, watchtower.z, 5.8, sampler),
  ]
  const dust = motes(scene, puff, sampler)
  const systems = [...smoke, ...embers, dust]
  let progress = 0
  let time = 0
  let particlesOn = false

  const details: AtmosphereDetails = {
    setMorphProgress(t) {
      progress = clamp01(t)
      const shownReeds = Math.round(smooth(progress) * reedSites.length)
      const shownGrass = Math.round(smooth(progress) * grassSites.length)
      reeds.thinInstanceCount = shownReeds
      grass.thinInstanceCount = shownGrass
      reeds.setEnabled(shownReeds > 0)
      grass.setEnabled(shownGrass > 0)
      writeClusters(reeds, reedSites, reedBuffer, shownReeds, time, progress)
      writeClusters(grass, grassSites, grassBuffer, shownGrass, time, progress)
      const live = progress > 0.55
      if (live !== particlesOn) {
        particlesOn = live
        for (const system of systems) {
          if (live) system.start()
          else system.stop()
        }
      }
    },
    update(dt) {
      time += dt
      const shownReeds = reeds.thinInstanceCount
      const shownGrass = grass.thinInstanceCount
      if (shownReeds > 0) writeClusters(reeds, reedSites, reedBuffer, shownReeds, time, progress)
      if (shownGrass > 0) writeClusters(grass, grassSites, grassBuffer, shownGrass, time, progress)
    },
    dispose() {
      for (const system of systems) system.dispose()
      reeds.dispose()
      grass.dispose()
      puff.dispose()
    },
  }
  details.setMorphProgress(0)
  return details
}

function placeReeds(sampler: ShoreSampler) {
  const sites: Cluster[] = []
  const random = mulberry32(1270)
  for (let z = -500; z <= 500 && sites.length < 280; z += 9) {
    for (let x = -500; x <= 500 && sites.length < 280; x += 9) {
      const px = x + (random() - 0.5) * 3.5
      const pz = z + (random() - 0.5) * 3.5
      if (!onShore(sampler, px, pz) || blocked(px, pz)) continue
      const surface = nearestWater(sampler, px, pz)
      const ground = sampler.getMorphedElevationAt(px, pz, 1)
      sites.push({
        x: px,
        y: Math.max(ground, surface),
        z: pz,
        yaw: random() * Math.PI,
        scale: 0.85 + random() * 0.7,
        phase: random() * Math.PI * 2,
      })
    }
  }
  return sites
}

function placeMeadow(sampler: ShoreSampler) {
  const sites: Cluster[] = []
  const random = mulberry32(1271)
  for (let z = -180; z <= 280 && sites.length < 220; z += 6) {
    for (let x = -220; x <= 90 && sites.length < 220; x += 6) {
      const px = x + (random() - 0.5) * 2.4
      const pz = z + (random() - 0.5) * 2.4
      if (!inMeadow(px, pz) || sampler.getWaterSurfaceAt(px, pz) !== null || blocked(px, pz)) continue
      sites.push({
        x: px,
        y: sampler.getMorphedElevationAt(px, pz, 1),
        z: pz,
        yaw: random() * Math.PI,
        scale: 0.45 + random() * 0.4,
        phase: random() * Math.PI * 2,
      })
    }
  }
  return sites
}

function onShore(sampler: ShoreSampler, x: number, z: number) {
  if (sampler.getWaterSurfaceAt(x, z) !== null) return false
  const surface = nearestWater(sampler, x, z)
  if (surface === Number.NEGATIVE_INFINITY) return false
  const ground = sampler.getMorphedElevationAt(x, z, 1)
  return ground < surface + 1.6 && ground > surface - 0.35
}

function nearestWater(sampler: ShoreSampler, x: number, z: number) {
  let level = Number.NEGATIVE_INFINITY
  for (let i = 0; i < 8; i++) {
    const angle = (i / 8) * Math.PI * 2
    const surface = sampler.getWaterSurfaceAt(x + Math.cos(angle) * 5, z + Math.sin(angle) * 5)
    if (surface !== null) level = Math.max(level, surface)
  }
  return level
}

function inMeadow(x: number, z: number) {
  const marketDistance = Math.hypot(x - market.x, z - market.z)
  const homesteadDistance = Math.hypot(x - landmarks.homesteads.x, z - landmarks.homesteads.z)
  const hillDistance = Math.hypot(x - landmarks.summit.x, z - landmarks.summit.z)
  const marketEdge = marketDistance > 28 && marketDistance < 54
  const homesteadEdge = homesteadDistance > 42 && homesteadDistance < 82
  const rampartSlope = hillDistance > 32 && hillDistance < 58
  return marketEdge || homesteadEdge || rampartSlope
}

function blocked(x: number, z: number) {
  if (Math.hypot(x - market.x, z - market.z) < 16) return true
  for (const span of settlementPlan.boardwalk) {
    if (distanceToSpan(x, z, span.ax, span.az, span.bx, span.bz) < span.width * 0.55) return true
  }
  for (const site of settlementPlan.footprints) {
    if (Math.abs(x - site.x) < site.halfWidth + 0.4 && Math.abs(z - site.z) < site.halfDepth + 0.4) return true
  }
  return false
}

function distanceToSpan(x: number, z: number, ax: number, az: number, bx: number, bz: number) {
  const abx = bx - ax
  const abz = bz - az
  const lengthSq = abx * abx + abz * abz
  const t = lengthSq === 0 ? 0 : Math.min(1, Math.max(0, ((x - ax) * abx + (z - az) * abz) / lengthSq))
  return Math.hypot(x - (ax + abx * t), z - (az + abz * t))
}

function buildClusterMesh(scene: Scene, name: string, hex: string) {
  const material = new PBRMaterial(name, scene)
  material.albedoColor = Color3.FromHexString(hex).toLinearSpace()
  material.roughness = 0.9
  material.metallic = 0
  material.specularIntensity = 0.02
  material.backFaceCulling = false
  material.maxSimultaneousLights = 2
  const parts: Mesh[] = []
  for (let blade = 0; blade < 3; blade++) {
    const plane = CreatePlane(`${name} blade ${blade}`, { width: 0.28, height: 1.2 }, scene)
    plane.position.y = 0.6
    plane.rotation.y = blade * Math.PI / 3
    plane.material = material
    parts.push(plane)
  }
  const merged = Mesh.MergeMeshes(parts, true, true, undefined, false, true)
  if (!merged) throw new Error(`Could not build ${name}`)
  merged.name = name
  merged.position.set(0, 0, 0)
  merged.renderingGroupId = 1
  merged.alwaysSelectAsActiveMesh = true
  merged.isPickable = false
  merged.receiveShadows = false
  merged.material = material
  merged.thinInstanceCount = 0
  return merged
}

function writeClusters(mesh: Mesh, sites: Cluster[], buffer: Float32Array, count: number, time: number, progress: number) {
  const rise = smooth(progress)
  const matrix = new Matrix()
  const scale = new Vector3()
  const rotation = new Quaternion()
  const position = new Vector3()
  for (let i = 0; i < count; i++) {
    const site = sites[i]
    const sway = Math.sin(time * 1.35 + site.phase) * 0.12
    scale.set(site.scale, site.scale * (0.75 + 0.25 * rise), site.scale)
    Quaternion.FromEulerAnglesToRef(sway, site.yaw, sway * 0.45, rotation)
    position.set(site.x, site.y - (1 - rise) * 0.35, site.z)
    Matrix.ComposeToRef(scale, rotation, position, matrix)
    matrix.copyToArray(buffer, i * 16)
  }
  mesh.thinInstanceSetBuffer("matrix", buffer, 16, false)
  mesh.thinInstanceCount = count
}

function puffTexture(scene: Scene) {
  const texture = new DynamicTexture("Smoke puff", { width: 64, height: 64 }, scene, false)
  texture.hasAlpha = true
  const ctx = texture.getContext()
  const gradient = ctx.createRadialGradient(32, 32, 1, 32, 32, 30)
  gradient.addColorStop(0, "rgba(255,255,255,0.95)")
  gradient.addColorStop(0.4, "rgba(255,255,255,0.4)")
  gradient.addColorStop(1, "rgba(255,255,255,0)")
  ctx.clearRect(0, 0, 64, 64)
  ctx.fillStyle = gradient
  ctx.fillRect(0, 0, 64, 64)
  texture.update(false)
  return texture
}

function plume(scene: Scene, texture: DynamicTexture, name: string, x: number, z: number, lift: number, sampler: ShoreSampler) {
  const system = new ParticleSystem(name, 48, scene)
  system.particleTexture = texture
  system.renderingGroupId = 1
  system.emitter = new Vector3(x, sampler.getMorphedElevationAt(x, z, 1) + lift, z)
  system.minEmitBox = new Vector3(-0.25, 0, -0.25)
  system.maxEmitBox = new Vector3(0.25, 0.2, 0.25)
  system.color1 = new Color4(0.62, 0.56, 0.5, 0.28)
  system.color2 = new Color4(0.42, 0.4, 0.38, 0.05)
  system.colorDead = new Color4(0.35, 0.34, 0.33, 0)
  system.minSize = 0.45
  system.maxSize = 2.1
  system.minLifeTime = 2.4
  system.maxLifeTime = 4.6
  system.emitRate = 7
  system.direction1 = new Vector3(-0.25, 0.8, -0.15)
  system.direction2 = new Vector3(0.35, 1.5, 0.25)
  system.minEmitPower = 0.45
  system.maxEmitPower = 0.9
  system.gravity = new Vector3(0.04, 0.12, 0)
  system.blendMode = ParticleSystem.BLENDMODE_STANDARD
  system.renderingGroupId = 1
  return system
}

function sparks(scene: Scene, texture: DynamicTexture, name: string, x: number, z: number, lift: number, sampler: ShoreSampler) {
  const system = new ParticleSystem(name, 36, scene)
  system.particleTexture = texture
  system.renderingGroupId = 1
  system.emitter = new Vector3(x, sampler.getMorphedElevationAt(x, z, 1) + lift, z)
  system.minEmitBox = new Vector3(-0.2, 0, -0.2)
  system.maxEmitBox = new Vector3(0.2, 0.15, 0.2)
  system.color1 = new Color4(1, 0.62, 0.18, 0.9)
  system.color2 = new Color4(1, 0.82, 0.35, 0.7)
  system.colorDead = new Color4(0.4, 0.12, 0.02, 0)
  system.minSize = 0.05
  system.maxSize = 0.16
  system.minLifeTime = 0.6
  system.maxLifeTime = 1.5
  system.emitRate = 10
  system.direction1 = new Vector3(-0.35, 1, -0.25)
  system.direction2 = new Vector3(0.4, 1.8, 0.3)
  system.minEmitPower = 0.8
  system.maxEmitPower = 1.7
  system.gravity = new Vector3(0, -0.35, 0)
  system.blendMode = ParticleSystem.BLENDMODE_ADD
  system.renderingGroupId = 1
  return system
}

function motes(scene: Scene, texture: DynamicTexture, sampler: ShoreSampler) {
  const y = sampler.getMorphedElevationAt(market.x, market.z, 1) + 1.6
  const system = new ParticleSystem("Market dust motes", 70, scene)
  system.particleTexture = texture
  system.renderingGroupId = 1
  system.emitter = new Vector3(market.x, y, market.z)
  system.minEmitBox = new Vector3(-16, 0, -10)
  system.maxEmitBox = new Vector3(16, 2.2, 10)
  system.color1 = new Color4(1, 0.86, 0.55, 0.18)
  system.color2 = new Color4(1, 0.93, 0.72, 0.05)
  system.colorDead = new Color4(1, 0.9, 0.7, 0)
  system.minSize = 0.04
  system.maxSize = 0.12
  system.minLifeTime = 4
  system.maxLifeTime = 8
  system.emitRate = 8
  system.direction1 = new Vector3(-0.15, -0.02, -0.05)
  system.direction2 = new Vector3(0.2, 0.05, 0.08)
  system.minEmitPower = 0.15
  system.maxEmitPower = 0.45
  system.gravity = new Vector3(0.02, 0.01, 0)
  system.blendMode = ParticleSystem.BLENDMODE_ADD
  system.renderingGroupId = 1
  return system
}

function mulberry32(seed: number) {
  let state = seed
  return () => {
    state = (state + 0x6d2b79f5) | 0
    let t = Math.imul(state ^ (state >>> 15), 1 | state)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

function smooth(t: number) {
  const u = clamp01(t)
  return u * u * (3 - 2 * u)
}

function clamp01(t: number) {
  if (!Number.isFinite(t)) return 0
  return Math.min(1, Math.max(0, t))
}
