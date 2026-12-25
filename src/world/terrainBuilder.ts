import { VertexBuffer } from "@babylonjs/core/Buffers/buffer"
import { Constants } from "@babylonjs/core/Engines/constants"
import { type IShadowLight } from "@babylonjs/core/Lights/shadowLight"
import { type ShadowGenerator } from "@babylonjs/core/Lights/Shadows/shadowGenerator"
import { Effect } from "@babylonjs/core/Materials/effect"
import { type MaterialDefines } from "@babylonjs/core/Materials/materialDefines"
import { MaterialPluginBase } from "@babylonjs/core/Materials/materialPluginBase"
import { ShaderLanguage } from "@babylonjs/core/Materials/shaderLanguage"
import { ShaderMaterial } from "@babylonjs/core/Materials/shaderMaterial"
import { PBRMaterial } from "@babylonjs/core/Materials/PBR/pbrMaterial"
import { DynamicTexture } from "@babylonjs/core/Materials/Textures/dynamicTexture"
import { RawTexture } from "@babylonjs/core/Materials/Textures/rawTexture"
import { Texture } from "@babylonjs/core/Materials/Textures/texture"
import { type UniformBuffer } from "@babylonjs/core/Materials/uniformBuffer"
import { Color3 } from "@babylonjs/core/Maths/math.color"
import { Vector3 } from "@babylonjs/core/Maths/math.vector"
import { Mesh } from "@babylonjs/core/Meshes/mesh"
import { CreateGround } from "@babylonjs/core/Meshes/Builders/groundBuilder"
import { VertexData } from "@babylonjs/core/Meshes/mesh.vertexData"
import { type Scene } from "@babylonjs/core/scene"
import {
  canalWaterLevelAt,
  CANAL_WATER_WORLD_Y,
  getCanalCarveWeight,
  getWaterBodies,
  traceCanal,
} from "./canalProfile"
import { createTerrainTextureLibrary, type SurfaceMaps } from "./pbrTextures"
import { landmarks, lakes, WORLD, type Point } from "./szurpilyLayout"
import { type TerrainSampler } from "./terrainSampler"

const tile = WORLD.size
const halfTile = WORLD.max
const skirtReach = 420
const skirtRings = [0, 12, 28, 52, 88, 140, 210, 300, skirtReach]
const deepWater = Color3.FromHexString("#1b4252")
const shallowWater = Color3.FromHexString("#28596b")
const waterSky = new Color3(0.72, 0.8, 0.86)
const surfaceLift = 0.18
const reliefBias = 4
const reliefSpan = 56

export interface SzurpilyTerrain {
  readonly morphProgress: number
  readonly lakesCount: number
  setMorphProgress(t: number): void
}

export async function createTerrain(scene: Scene, sampler: TerrainSampler, shadows: ShadowGenerator): Promise<SzurpilyTerrain> {
  const ortho = await loadOrthophoto(scene)
  const library = createTerrainTextureLibrary(512)
  const meadow = uploadSurface(scene, "Meadow", library.meadow)
  const woodland = uploadSurface(scene, "Woodland", library.woodland)
  const earth = uploadSurface(scene, "Packed earth", library.packedEarth)
  const moraine = uploadSurface(scene, "Moraine", library.moraine)
  const detailNormal = uploadCanvas(scene, "Detail normal", library.meadow.normal, true)
  const material = new PBRMaterial("Szurpiły ground", scene)
  material.albedoTexture = ortho
  material.metallic = 0
  material.roughness = 0.86
  material.specularIntensity = 0.18
  material.environmentIntensity = 0.55
  material.directIntensity = 1.45
  material.backFaceCulling = true
  material.maxSimultaneousLights = 2
  const era = new EraTerrainPlugin(material, {
    meadow, woodland, earth, moraine, detailNormal, fog: scene.fogColor,
  })

  const ground = buildGround(scene, sampler, material, shadows)
  const horizonAlbedo = uploadCanvas(scene, "Horizon woodland", library.woodland.albedo, true)
  buildSkirt(scene, sampler, horizonMaterial(scene, horizonAlbedo))
  const relief = createReliefMap(scene, sampler)
  const water = createWaterMaterial(scene, uploadCanvas(scene, "Water normal", library.waterNormal, true), relief.texture, sampler.stats.gridSize, shadows.getLight())
  const lakesCount = buildLakes(scene, sampler, water.lakes)
  const canal = buildCanal(scene, water.canal)
  let morphProgress = 0

  const view: SzurpilyTerrain = {
    get morphProgress() { return morphProgress },
    lakesCount,
    setMorphProgress(t: number) {
      morphProgress = ground.applyMorph(t)
      relief.update(morphProgress)
      era.morphProgress = morphProgress
      const reveal = ground.bridgeBed < CANAL_WATER_WORLD_Y
        ? Math.min(1, (CANAL_WATER_WORLD_Y - ground.bridgeBed) / 0.8)
        : 0
      canal.setEnabled(reveal > 0.01)
      water.canal.setFloat("reveal", reveal)
    },
  }
  view.setMorphProgress(0)
  return view
}

function loadOrthophoto(scene: Scene) {
  const url = `${import.meta.env.BASE_URL}terrain/szurpily_ortho_1024.jpg`
  return new Promise<Texture>((resolve, reject) => {
    const texture = new Texture(url, scene, false, true, Texture.TRILINEAR_SAMPLINGMODE,
      () => resolve(texture), () => reject(new Error("Could not load the Geoportal orthophoto")))
    texture.wrapU = Texture.CLAMP_ADDRESSMODE
    texture.wrapV = Texture.CLAMP_ADDRESSMODE
  })
}

function uploadCanvas(scene: Scene, name: string, source: HTMLCanvasElement, mipmaps: boolean) {
  const texture = new DynamicTexture(name, { width: source.width, height: source.height }, scene, mipmaps, Texture.TRILINEAR_SAMPLINGMODE)
  texture.getContext().drawImage(source, 0, 0)
  texture.update(false)
  texture.wrapU = Texture.WRAP_ADDRESSMODE
  texture.wrapV = Texture.WRAP_ADDRESSMODE
  texture.anisotropicFilteringLevel = 8
  return texture
}

function uploadSurface(scene: Scene, name: string, maps: SurfaceMaps) {
  const packed = document.createElement("canvas")
  packed.width = maps.albedo.width
  packed.height = maps.albedo.height
  const context = packed.getContext("2d")!
  context.drawImage(maps.albedo, 0, 0)
  const color = context.getImageData(0, 0, packed.width, packed.height)
  const roughCanvas = document.createElement("canvas")
  roughCanvas.width = maps.roughness.width
  roughCanvas.height = maps.roughness.height
  const roughContext = roughCanvas.getContext("2d")!
  roughContext.drawImage(maps.roughness, 0, 0)
  const rough = roughContext.getImageData(0, 0, packed.width, packed.height)
  for (let i = 0; i < color.data.length; i += 4) color.data[i + 3] = rough.data[i]
  context.putImageData(color, 0, 0)
  return uploadCanvas(scene, name, packed, true)
}

interface GroundHandle {
  applyMorph(t: number): number
  bridgeBed: number
}

function buildGround(scene: Scene, sampler: TerrainSampler, material: PBRMaterial, shadows: ShadowGenerator): GroundHandle {
  const ground = CreateGround("Szurpiły ground", { width: tile, height: tile, subdivisions: sampler.stats.gridSize }, scene)
  const positions = new Float32Array(ground.getVerticesData(VertexBuffer.PositionKind)!)
  const baseY = new Float32Array(positions.length / 3)
  const shore = new Float32Array(baseY.length)
  for (let i = 0; i < baseY.length; i++) {
    const x = positions[i * 3]
    const z = positions[i * 3 + 2]
    baseY[i] = sampler.getElevationAt(x, z)
    positions[i * 3 + 1] = baseY[i]
    shore[i] = lakeShore(sampler, x, z, baseY[i])
  }
  const indices = ground.getIndices()!
  const normals = new Float32Array(positions.length)
  VertexData.ComputeNormals(positions, indices, normals)
  const splat = splatColors(positions, normals, shore)
  ground.setVerticesData(VertexBuffer.PositionKind, positions, true)
  ground.setVerticesData(VertexBuffer.NormalKind, normals, true)
  ground.setVerticesData("splat", splat, true, 4)
  ground.material = material
  ground.receiveShadows = true
  ground.renderingGroupId = 1
  shadows.addShadowCaster(ground)
  ground.freezeWorldMatrix()

  return {
    bridgeBed: 0,
    applyMorph(t: number) {
      let bridge = 0
      for (let i = 0; i < baseY.length; i++) {
        const x = positions[i * 3]
        const z = positions[i * 3 + 2]
        const y = sampler.getMorphedElevationAt(x, z, t)
        positions[i * 3 + 1] = y
        if (Math.abs(x + 42) < 3 && Math.abs(z - 94) < 3) bridge = y
      }
      VertexData.ComputeNormals(positions, indices, normals)
      const nextSplat = splatColors(positions, normals, shore)
      ground.updateVerticesData(VertexBuffer.PositionKind, positions)
      ground.updateVerticesData(VertexBuffer.NormalKind, normals)
      ground.updateVerticesData("splat", nextSplat)
      ground.refreshBoundingInfo()
      this.bridgeBed = bridge
      return clampStored(t)
    },
  }
}

function clampStored(t: number) {
  if (!Number.isFinite(t)) return 0
  return Math.min(1, Math.max(0, t))
}

function splatColors(positions: Float32Array, normals: Float32Array, shore: Float32Array) {
  const splat = new Float32Array(shore.length * 4)
  for (let i = 0; i < shore.length; i++) {
    const weights = surfaceWeights(positions[i * 3], positions[i * 3 + 2], positions[i * 3 + 1], normals[i * 3 + 1], shore[i])
    splat[i * 4] = weights.earth
    splat[i * 4 + 1] = weights.rock
    splat[i * 4 + 2] = weights.moss
    splat[i * 4 + 3] = weights.shore
  }
  return splat
}

function horizonMaterial(scene: Scene, albedo: Texture) {
  if (!Effect.ShadersStore["horizonHillsVertexShader"]) {
    Effect.ShadersStore["horizonHillsVertexShader"] = `
      precision highp float;
      attribute vec3 position;
      attribute vec3 normal;
      attribute vec2 uv;
      uniform mat4 world;
      uniform mat4 worldViewProjection;
      varying vec3 vPositionW;
      varying vec3 vNormalW;
      varying vec2 vUV;
      void main(void) {
        vec4 worldPosition = world * vec4(position, 1.0);
        vPositionW = worldPosition.xyz;
        vNormalW = normalize(mat3(world) * normal);
        vUV = uv;
        gl_Position = worldViewProjection * vec4(position, 1.0);
      }`
    Effect.ShadersStore["horizonHillsFragmentShader"] = `
      precision highp float;
      varying vec3 vPositionW;
      varying vec3 vNormalW;
      varying vec2 vUV;
      uniform sampler2D albedoSampler;
      uniform vec3 fogColor;
      uniform vec3 sunDirection;
      vec3 linear(vec3 color) { return pow(max(color, vec3(0.0)), vec3(2.2)); }
      void main(void) {
        float outside = max(abs(vPositionW.x), abs(vPositionW.z)) - 512.0;
        float sun = clamp(dot(normalize(vNormalW), normalize(-sunDirection)), 0.0, 1.0);
        float fade = smoothstep(0.0, 180.0, outside);
        float alpha = 0.9 * (1.0 - smoothstep(24.0, 260.0, outside));
        vec3 grass = linear(texture2D(albedoSampler, vUV).rgb) * (0.7 + 0.75 * sun);
        vec3 color = mix(grass, linear(fogColor), fade);
        gl_FragColor = vec4(color, alpha);
      }`
  }
  const material = new ShaderMaterial("Horizon woodland", scene, { vertex: "horizonHills", fragment: "horizonHills" }, {
    attributes: ["position", "normal", "uv"],
    uniforms: ["world", "worldViewProjection", "fogColor", "sunDirection"],
    samplers: ["albedoSampler"],
    needAlphaBlending: true,
  })
  material.backFaceCulling = true
  material.fogEnabled = false
  material.disableDepthWrite = true
  material.setTexture("albedoSampler", albedo)
  material.setColor3("fogColor", scene.fogColor)
  material.setVector3("sunDirection", sunRayDirection())
  return material
}

function sunRayDirection() {
  return new Vector3(0.74, -0.46, 0.34)
}

function buildSkirt(scene: Scene, sampler: TerrainSampler, material: ShaderMaterial) {
  const around = sampler.stats.gridSize * 4
  const columns = around
  const rings = skirtRings.length
  const positions = new Float32Array(columns * rings * 3)
  const uvs = new Float32Array(columns * rings * 2)
  for (let ring = 0; ring < rings; ring++) {
    for (let column = 0; column < columns; column++) {
      const edge = perimeterPoint(column, columns)
      const outward = perimeterOutward(column, columns)
      const distance = skirtRings[ring]
      const x = edge.x + outward.x * distance
      const z = edge.z + outward.z * distance
      const index = ring * columns + column
      positions[index * 3] = x
      positions[index * 3 + 1] = skirtElevation(sampler, edge, distance)
      positions[index * 3 + 2] = z
      uvs[index * 2] = x / 28
      uvs[index * 2 + 1] = z / 28
    }
  }
  const indices: number[] = []
  for (let ring = 0; ring < rings - 1; ring++) {
    for (let column = 0; column < columns; column++) {
      const next = (column + 1) % columns
      const a = ring * columns + column
      const b = ring * columns + next
      const c = (ring + 1) * columns + column
      const d = (ring + 1) * columns + next
      indices.push(a, c, b, b, c, d)
    }
  }
  const normals = new Float32Array(positions.length)
  const indexArray = new Uint32Array(indices)
  orientUp(positions, indexArray, normals)
  const skirt = new Mesh("Suwałki horizon", scene)
  const data = new VertexData()
  data.positions = positions
  data.indices = indexArray
  data.normals = normals
  data.uvs = uvs
  data.applyToMesh(skirt)
  skirt.material = material
  skirt.receiveShadows = false
  skirt.renderingGroupId = 1
  skirt.freezeWorldMatrix()
}

function perimeterPoint(index: number, columns: number): Point {
  const edge = columns / 4
  const side = Math.floor(index / edge) % 4
  const along = (index % edge) / edge
  if (side === 0) return { x: -halfTile + along * tile, z: halfTile }
  if (side === 1) return { x: halfTile, z: halfTile - along * tile }
  if (side === 2) return { x: halfTile - along * tile, z: -halfTile }
  return { x: -halfTile, z: -halfTile + along * tile }
}

function perimeterOutward(index: number, columns: number) {
  const edge = columns / 4
  const side = Math.floor(index / edge) % 4
  const corner = index % edge === 0
  if (!corner) {
    if (side === 0) return { x: 0, z: 1 }
    if (side === 1) return { x: 1, z: 0 }
    if (side === 2) return { x: 0, z: -1 }
    return { x: -1, z: 0 }
  }
  const diagonal = Math.SQRT1_2
  if (side === 0) return { x: -diagonal, z: diagonal }
  if (side === 1) return { x: diagonal, z: diagonal }
  if (side === 2) return { x: diagonal, z: -diagonal }
  return { x: -diagonal, z: -diagonal }
}

function skirtElevation(sampler: TerrainSampler, edge: Point, distance: number) {
  const edgeY = sampler.getElevationAt(edge.x, edge.z)
  if (distance <= 0) return edgeY
  const fade = smooth(Math.min(1, distance / 340))
  const roll = Math.sin(edge.x * 0.007 + distance * 0.01) * 2.4
    + Math.cos(edge.z * 0.006 + distance * 0.008) * 1.8
    + Math.sin((edge.x - edge.z) * 0.004 + distance * 0.006) * 3.2
  return edgeY * (1 - fade) + (3.5 + roll) * fade
}

// 8-bit relief sampled on the same grid as the ground, so water can follow the real slope.
function createReliefMap(scene: Scene, sampler: TerrainSampler) {
  const cells = sampler.stats.gridSize
  const verts = cells + 1
  const bytes = new Uint8Array(verts * verts * 4)
  const write = (morph: number) => {
    for (let row = 0; row < verts; row++) {
      const z = -halfTile + (row / cells) * tile
      for (let col = 0; col < verts; col++) {
        const x = -halfTile + (col / cells) * tile
        const y = sampler.getMorphedElevationAt(x, z, morph)
        const byte = Math.min(255, Math.max(0, Math.round(((y + reliefBias) / reliefSpan) * 255)))
        const index = (row * verts + col) * 4
        bytes[index] = byte
        bytes[index + 1] = byte
        bytes[index + 2] = byte
        bytes[index + 3] = 255
      }
    }
  }
  write(0)
  const texture = new RawTexture(bytes, verts, verts, Constants.TEXTUREFORMAT_RGBA, scene, false, false,
    Texture.BILINEAR_SAMPLINGMODE, Constants.TEXTURETYPE_UNSIGNED_BYTE)
  texture.wrapU = Texture.CLAMP_ADDRESSMODE
  texture.wrapV = Texture.CLAMP_ADDRESSMODE
  texture.gammaSpace = false
  return {
    texture,
    update(morph: number) {
      write(morph)
      texture.update(bytes)
    },
  }
}

function buildLakes(scene: Scene, sampler: TerrainSampler, material: ShaderMaterial) {
  const bodies = getWaterBodies().filter((body) => body.kind === "lake")
  const size = sampler.stats.gridSize
  const cell = sampler.stats.metersPerCell
  const ids = new Int8Array(size * size).fill(-1)
  for (let row = 0; row < size; row++) {
    for (let col = 0; col < size; col++) {
      const x = (col + 0.5) * cell - halfTile
      const z = halfTile - (row + 0.5) * cell
      const level = sampler.getWaterSurfaceAt(x, z)
      if (level === null) continue
      const index = bodies.findIndex((body) => Math.abs(body.worldY - level) < 0.02)
      if (index >= 0) ids[row * size + col] = index
    }
  }
  bodies.forEach((body, index) => {
    const cover = expandUnderBanks(ids, index, sampler, body.worldY, size, cell)
    const mesh = lakeMesh(scene, body.name, body.worldY + surfaceLift, cover, size, cell)
    if (!mesh) return
    mesh.material = material
    mesh.renderingGroupId = 1
    mesh.receiveShadows = true
  })
  return bodies.length
}

// Tuck the sheet under banks above this lake. Flat shelves get a few extra cells.
// Cells at or below the lake, and every other basin, stay dry.
function expandUnderBanks(ids: Int8Array, lakeIndex: number, sampler: TerrainSampler, worldY: number, size: number, cell: number) {
  const cover = new Uint8Array(size * size)
  const steps = new Uint8Array(size * size)
  const queue: number[] = []
  for (let i = 0; i < ids.length; i++) {
    if (ids[i] !== lakeIndex) continue
    cover[i] = 1
    queue.push(i)
  }
  const minRings = 3
  const maxRings = 8
  for (let head = 0; head < queue.length; head++) {
    const cursor = queue[head]
    if (steps[cursor] >= maxRings) continue
    const col = cursor % size
    const row = (cursor - col) / size
    for (const [dc, dr] of [[1, 0], [-1, 0], [0, 1], [0, -1]] as const) {
      const nextCol = col + dc
      const nextRow = row + dr
      if (nextCol < 0 || nextRow < 0 || nextCol >= size || nextRow >= size) continue
      const neighbor = nextRow * size + nextCol
      if (cover[neighbor] || ids[neighbor] >= 0) continue
      const x = (nextCol + 0.5) * cell - halfTile
      const z = halfTile - (nextRow + 0.5) * cell
      const elev = sampler.getElevationAt(x, z)
      const nextStep = steps[cursor] + 1
      if (elev <= worldY) continue
      if (nextStep > minRings && elev > worldY + 0.55) continue
      cover[neighbor] = 1
      steps[neighbor] = nextStep
      queue.push(neighbor)
    }
  }
  return cover
}

function lakeMesh(scene: Scene, name: string, worldY: number, cover: Uint8Array, size: number, cell: number) {
  const isLake = (col: number, row: number) => col >= 0 && row >= 0 && col < size && row < size && cover[row * size + col] === 1
  const distance = new Float32Array(size * size).fill(Number.POSITIVE_INFINITY)
  const queue: number[] = []
  for (let row = 0; row < size; row++) {
    for (let col = 0; col < size; col++) {
      if (!isLake(col, row)) continue
      if (!isLake(col - 1, row) || !isLake(col + 1, row) || !isLake(col, row - 1) || !isLake(col, row + 1)) {
        distance[row * size + col] = 0
        queue.push(row * size + col)
      }
    }
  }
  if (!queue.length) return null
  for (let head = 0; head < queue.length; head++) {
    const cursor = queue[head]
    const col = cursor % size
    const row = (cursor - col) / size
    const next = distance[cursor] + cell
    for (const [dc, dr] of [[1, 0], [-1, 0], [0, 1], [0, -1]] as const) {
      const neighborCol = col + dc
      const neighborRow = row + dr
      if (!isLake(neighborCol, neighborRow)) continue
      const neighbor = neighborRow * size + neighborCol
      if (next < distance[neighbor]) {
        distance[neighbor] = next
        queue.push(neighbor)
      }
    }
  }
  const lookup = new Map<number, number>()
  const positions: number[] = []
  const colors: number[] = []
  const uvs: number[] = []
  const indices: number[] = []
  const corner = (col: number, row: number) => {
    const key = row * (size + 1) + col
    const known = lookup.get(key)
    if (known !== undefined) return known
    const index = positions.length / 3
    lookup.set(key, index)
    positions.push(col * cell - halfTile, worldY, halfTile - row * cell)
    let nearest = Number.POSITIVE_INFINITY
    for (const [dc, dr] of [[0, 0], [-1, 0], [0, -1], [-1, -1]] as const) {
      if (!isLake(col + dc, row + dr)) continue
      nearest = Math.min(nearest, distance[(row + dr) * size + col + dc])
    }
    const depth = Math.min(6.5, (Number.isFinite(nearest) ? nearest : 0) * 0.16 + 0.25)
    colors.push(depth, depth, depth, 1)
    uvs.push(col / size, 1 - row / size)
    return index
  }
  for (let row = 0; row < size; row++) {
    for (let col = 0; col < size; col++) {
      if (!isLake(col, row)) continue
      const a = corner(col, row)
      const b = corner(col + 1, row)
      const c = corner(col, row + 1)
      const d = corner(col + 1, row + 1)
      indices.push(a, c, b, b, c, d)
    }
  }
  const mesh = new Mesh(name, scene)
  const data = new VertexData()
  const positionArray = new Float32Array(positions)
  const indexArray = new Uint32Array(indices)
  const normals = new Float32Array(positionArray.length)
  orientUp(positionArray, indexArray, normals)
  data.positions = positionArray
  data.indices = indexArray
  data.normals = normals
  data.uvs = new Float32Array(uvs)
  data.colors = new Float32Array(colors)
  data.applyToMesh(mesh)
  return mesh
}

function ribbonWaterY(along: number, length: number) {
  const t = length <= 0 ? 1 : Math.min(1, Math.max(0, along / length))
  const slope = t * t * (3 - 2 * t)
  return lakes.kluczysko.world_y + (CANAL_WATER_WORLD_Y - lakes.kluczysko.world_y) * slope
}

function buildCanal(scene: Scene, material: ShaderMaterial) {
  const traced = traceCanal(4)
  const first = traced[0]
  const second = traced[1]
  const lead = { ...extend(first, second, -22), halfBed: first.halfBed, bank: first.bank, bedWorldY: first.bedWorldY }
  const last = traced[traced.length - 1]
  const before = traced[traced.length - 2]
  const tail = { ...extend(last, before, -20), halfBed: last.halfBed, bank: last.bank, bedWorldY: last.bedWorldY }
  const length = last.along
  const samples = [
    { ...lead, along: 0, waterWorldY: ribbonWaterY(0, length) + surfaceLift },
    ...traced.map((sample) => ({ ...sample, waterWorldY: ribbonWaterY(sample.along, length) + surfaceLift })),
    { ...tail, along: length, waterWorldY: ribbonWaterY(length, length) + surfaceLift },
  ]
  const positions: number[] = []
  const colors: number[] = []
  const uvs: number[] = []
  for (let i = 0; i < samples.length; i++) {
    const sample = samples[i]
    const previous = samples[Math.max(0, i - 1)]
    const next = samples[Math.min(samples.length - 1, i + 1)]
    let tx = next.x - previous.x
    let tz = next.z - previous.z
    const length = Math.hypot(tx, tz) || 1
    tx /= length
    tz /= length
    const half = sample.halfBed * 1.05
    const depth = Math.max(0.25, sample.waterWorldY - sample.bedWorldY)
    positions.push(sample.x - tz * half, sample.waterWorldY, sample.z + tx * half)
    positions.push(sample.x + tz * half, sample.waterWorldY, sample.z - tx * half)
    colors.push(depth, depth, depth, 1, depth, depth, depth, 1)
    uvs.push(0, i, 1, i)
  }
  const indices: number[] = []
  for (let i = 0; i < samples.length - 1; i++) {
    const a = i * 2
    indices.push(a, a + 2, a + 1, a + 1, a + 2, a + 3)
  }
  const mesh = new Mesh("Przekop", scene)
  const data = new VertexData()
  const positionArray = new Float32Array(positions)
  const indexArray = new Uint32Array(indices)
  const normals = new Float32Array(positionArray.length)
  orientUp(positionArray, indexArray, normals)
  data.positions = positionArray
  data.indices = indexArray
  data.normals = normals
  data.uvs = new Float32Array(uvs)
  data.colors = new Float32Array(colors)
  data.applyToMesh(mesh)
  mesh.material = material
  mesh.renderingGroupId = 1
  mesh.receiveShadows = true
  mesh.setEnabled(false)
  return mesh
}

function extend(from: Point, away: Point, meters: number): Point & { bedWorldY: number, halfBed: number, bank: number, waterWorldY: number, along: number } {
  const dx = from.x - away.x
  const dz = from.z - away.z
  const length = Math.hypot(dx, dz) || 1
  return {
    x: from.x + dx / length * Math.abs(meters),
    z: from.z + dz / length * Math.abs(meters),
    bedWorldY: 0,
    halfBed: 6,
    bank: 8,
    waterWorldY: canalWaterLevelAt(from.x, from.z),
    along: 0,
  }
}

function orientUp(positions: Float32Array, indices: Uint32Array, normals: Float32Array) {
  VertexData.ComputeNormals(positions, indices, normals)
  if (normals[1] >= 0) return
  for (let i = 0; i < indices.length; i += 3) {
    const swap = indices[i + 1]
    indices[i + 1] = indices[i + 2]
    indices[i + 2] = swap
  }
  VertexData.ComputeNormals(positions, indices, normals)
}

function lakeShore(sampler: TerrainSampler, x: number, z: number, y: number) {
  const here = sampler.getWaterSurfaceAt(x, z)
  if (here !== null) return 0.62
  let nearest = 40
  let waterY = 0
  for (const radius of [6, 14]) {
    for (let turn = 0; turn < 4; turn++) {
      const angle = turn * Math.PI / 2
      const level = sampler.getWaterSurfaceAt(x + Math.cos(angle) * radius, z + Math.sin(angle) * radius)
      if (level !== null && radius < nearest) {
        nearest = radius
        waterY = level
      }
    }
  }
  if (nearest > 18) return 0
  return (1 - smooth((y - waterY - 0.15) / 2.4)) * (1 - smooth((nearest - 3) / 14))
}

function surfaceWeights(x: number, z: number, y: number, normalY: number, shore: number) {
  const steep = smooth((1 - Math.min(1, Math.max(0, normalY)) - 0.16) / 0.34)
  const zones = Math.min(
    ellipse(x, z, landmarks.market, 58, 40),
    ellipse(x, z, landmarks.homesteads, 70, 54),
    ellipse(x, z, landmarks.nobleZagroda, 26, 26),
  )
  let earth = zones < 1.25 ? 1 - smooth((zones - 0.4) / 0.75) : 0
  earth = Math.max(earth, corridor(x, z, landmarks.market, landmarks.homesteads, 8))
  earth = Math.max(earth, corridor(x, z, landmarks.market, landmarks.canalCrossing, 7))
  earth = Math.max(earth, corridor(x, z, landmarks.homesteads, landmarks.canalCrossing, 6))
  earth = Math.max(earth, corridor(x, z, landmarks.canalCrossing, landmarks.lowerSouthGate, 5.5) * (1 - steep))
  let rock = steep * (0.45 + 0.55 * smooth((y - 6) / 16))
  const away = smooth((Math.hypot(x - landmarks.market.x, z - landmarks.market.z) - 30) / 120)
  let moss = smooth((y - 9) / 14) * (1 - steep) * (1 - earth * 0.85)
  moss = Math.max(moss, away * (1 - steep) * (1 - earth) * smooth((y - 4) / 12) * (z > -30 ? 1 : 0.4))
  const canal = getCanalCarveWeight(x, z)
  let damp = Math.max(shore, canal * (1 - smooth((y - 0.05) / 1.6)) * (1 - steep * 0.45))
  damp *= 1 - earth * 0.65
  rock *= (1 - earth * 0.82) * (1 - damp * 0.25)
  moss *= (1 - damp) * (1 - rock * 0.7)
  const sum = earth + rock + moss + damp
  if (sum > 1) {
    const scale = 1 / sum
    return { earth: earth * scale, rock: rock * scale, moss: moss * scale, shore: damp * scale }
  }
  return { earth, rock, moss, shore: damp }
}

function ellipse(x: number, z: number, center: Point, rx: number, rz: number) {
  return ((x - center.x) / rx) ** 2 + ((z - center.z) / rz) ** 2
}

function corridor(x: number, z: number, a: Point, b: Point, radius: number) {
  const vx = b.x - a.x
  const vz = b.z - a.z
  const length = vx * vx + vz * vz
  const t = length === 0 ? 0 : Math.min(1, Math.max(0, ((x - a.x) * vx + (z - a.z) * vz) / length))
  const distance = Math.hypot(x - (a.x + vx * t), z - (a.z + vz * t))
  return 1 - smooth((distance - radius * 0.35) / (radius * 0.75))
}

function smooth(value: number) {
  const t = Math.min(1, Math.max(0, value))
  return t * t * (3 - 2 * t)
}

interface EraTextures {
  meadow: Texture
  woodland: Texture
  earth: Texture
  moraine: Texture
  detailNormal: Texture
  fog: Color3
}

class EraTerrainPlugin extends MaterialPluginBase {
  morphProgress = 0

  constructor(material: PBRMaterial, private readonly textures: EraTextures) {
    super(material, "EraTerrain", 220, { ERA_TERRAIN: false })
    this._enable(true)
  }

  isCompatible(shaderLanguage: ShaderLanguage) {
    return shaderLanguage === ShaderLanguage.GLSL
  }

  prepareDefines(defines: MaterialDefines) {
    defines["ERA_TERRAIN"] = true
  }

  getAttributes(attributes: string[]) {
    attributes.push("splat")
  }

  getSamplers(samplers: string[]) {
    samplers.push("meadowSampler", "woodlandSampler", "earthSampler", "moraineSampler", "detailNormalSampler")
  }

  getUniforms() {
    return {
      ubo: [
        { name: "morphProgress", size: 1, type: "float" },
      ],
    }
  }

  bindForSubMesh(uniformBuffer: UniformBuffer) {
    uniformBuffer.updateFloat("morphProgress", this.morphProgress)
    uniformBuffer.setTexture("meadowSampler", this.textures.meadow)
    uniformBuffer.setTexture("woodlandSampler", this.textures.woodland)
    uniformBuffer.setTexture("earthSampler", this.textures.earth)
    uniformBuffer.setTexture("moraineSampler", this.textures.moraine)
    uniformBuffer.setTexture("detailNormalSampler", this.textures.detailNormal)
  }

  isReadyForSubMesh() {
    return this.textures.meadow.isReady() && this.textures.woodland.isReady()
      && this.textures.earth.isReady() && this.textures.moraine.isReady() && this.textures.detailNormal.isReady()
  }

  getCustomCode(shaderType: string): Record<string, string> | null {
    if (shaderType === "vertex") {
      return {
        CUSTOM_VERTEX_DEFINITIONS: "attribute vec4 splat;varying vec4 vSplat;",
        CUSTOM_VERTEX_MAIN_END: "vSplat=splat;",
      }
    }
    if (shaderType !== "fragment") return null
    return {
      CUSTOM_FRAGMENT_DEFINITIONS: `
        uniform sampler2D meadowSampler;
        uniform sampler2D woodlandSampler;
        uniform sampler2D earthSampler;
        uniform sampler2D moraineSampler;
        uniform sampler2D detailNormalSampler;
        varying vec4 vSplat;
        float eraRoughness;
        vec3 eraAlbedo;
        float eraHash(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
        float eraNoise(vec2 p){
          vec2 i=floor(p);vec2 f=fract(p);vec2 u=f*f*(3.0-2.0*f);
          return mix(mix(eraHash(i),eraHash(i+vec2(1.0,0.0)),u.x),mix(eraHash(i+vec2(0.0,1.0)),eraHash(i+vec2(1.0,1.0)),u.x),u.y);
        }
        vec4 eraSample(sampler2D tex, vec2 xz){
          vec2 rotated=vec2(xz.x*0.80-xz.y*0.60,xz.x*0.60+xz.y*0.80);
          vec4 broad=texture2D(tex,xz/22.0);
          vec4 fine=texture2D(tex,rotated/7.5);
          float breakup=eraNoise(xz*0.31);
          return mix(broad,fine,0.58+0.2*breakup);
        }
      `,
      CUSTOM_FRAGMENT_BEFORE_LIGHTS: `
        eraRoughness=0.86;
        eraAlbedo=surfaceAlbedo;
        vec2 xz=vPositionW.xz;
        if(morphProgress>0.001){
          vec3 detailA=texture2D(detailNormalSampler,xz/11.0).xyz*2.0-1.0;
          vec3 detailB=texture2D(detailNormalSampler,xz*0.16+vec2(0.37,0.18)).xyz*2.0-1.0;
          float n=eraNoise(xz*0.041);
          float n2=eraNoise(xz*0.093+vec2(5.2,1.7));
          float earth=clamp(vSplat.r,0.0,1.0);
          float rock=clamp(vSplat.g+(n-0.5)*0.22,0.0,1.0);
          float moss=clamp(vSplat.b+(n2-0.5)*0.18,0.0,1.0);
          float shore=clamp(vSplat.a,0.0,1.0);
          float grass=clamp(1.0-earth-rock-moss-shore,0.0,1.0);
          float sum=max(grass+earth+rock+moss+shore,0.001);
          vec4 meadowTex=eraSample(meadowSampler,xz);
          vec4 mossTex=eraSample(woodlandSampler,xz);
          vec4 earthTex=eraSample(earthSampler,xz);
          vec4 rockTex=eraSample(moraineSampler,xz);
          vec4 shoreTex=mix(earthTex,rockTex,0.35);
          vec4 medieval=meadowTex*grass+mossTex*moss+earthTex*earth+rockTex*rock+shoreTex*shore;
          float macro=eraNoise(xz*0.013);
          normalW=normalize(normalW+vec3(detailA.x+detailB.x,0.0,detailA.y+detailB.y)*0.62);
          grass/=sum;earth/=sum;rock/=sum;moss/=sum;shore/=sum;
          medieval=meadowTex*grass+mossTex*moss+earthTex*earth+rockTex*rock+shoreTex*shore;
          medieval.rgb*=mix(0.96,1.08,macro);
          medieval.rgb=min(vec3(1.0),medieval.rgb*vec3(1.12,1.16,1.05));
          eraAlbedo=toLinearSpace(medieval.rgb);
          eraRoughness=clamp(medieval.a,0.55,0.95);
        }
      `,
      // Metallic workflow copies surfaceAlbedo again after BEFORE_LIGHTS.
      "!surfaceAlbedo=reflectivityOut\\.surfaceAlbedo;":
        "surfaceAlbedo=mix(reflectivityOut.surfaceAlbedo, eraAlbedo, morphProgress);",
      "!float roughness=reflectivityOut\\.roughness;":
        "float roughness=mix(reflectivityOut.roughness, eraRoughness, morphProgress);",
    }
  }
}

function createWaterMaterial(scene: Scene, normalTexture: Texture, relief: RawTexture, reliefCells: number, sun: IShadowLight) {
  if (!Effect.ShadersStore["glacialWaterVertexShader"]) {
    Effect.ShadersStore["glacialWaterVertexShader"] = `
      precision highp float;
      attribute vec3 position;
      attribute vec3 normal;
      attribute vec2 uv;
      attribute vec4 color;
      uniform mat4 world;
      uniform mat4 worldViewProjection;
      varying vec3 vPositionW;
      varying vec3 vNormalW;
      varying vec4 vColor;
      void main(void) {
        vec4 worldPosition = world * vec4(position, 1.0);
        vPositionW = worldPosition.xyz;
        vNormalW = normalize(mat3(world) * normal);
        vColor = color;
        gl_Position = worldViewProjection * vec4(position, 1.0);
      }`
    Effect.ShadersStore["glacialWaterFragmentShader"] = `
      precision highp float;
      varying vec3 vPositionW;
      varying vec3 vNormalW;
      varying vec4 vColor;
      uniform sampler2D normalSampler;
      uniform sampler2D heightSampler;
      uniform vec3 cameraPosition;
      uniform vec3 sunDirection;
      uniform vec3 sunColor;
      uniform vec3 deepColor;
      uniform vec3 shallowColor;
      uniform vec3 reflectColor;
      uniform vec3 fogColor;
      uniform float fogStart;
      uniform float fogEnd;
      uniform float time;
      uniform float reveal;
      uniform float reliefHalf;
      uniform float reliefCells;
      uniform float reliefSpan;
      uniform float reliefBias;
      vec3 linear(vec3 color) { return pow(max(color, vec3(0.0)), vec3(2.2)); }
      void main(void) {
        vec3 normalA = texture2D(normalSampler, vPositionW.xz * 0.07 + vec2(time * 0.015, time * 0.008)).xyz * 2.0 - 1.0;
        vec3 normalB = texture2D(normalSampler, vPositionW.xz * 0.17 + vec2(-time * 0.011, time * 0.013)).xyz * 2.0 - 1.0;
        vec3 normal = normalize(vec3(vNormalW.x + (normalA.x + normalB.x) * 0.07, vNormalW.y, vNormalW.z + (normalA.y + normalB.y) * 0.07));
        vec3 viewDirection = normalize(cameraPosition - vPositionW);
        float facing = clamp(dot(normal, viewDirection), 0.0, 1.0);
        float fresnel = pow(1.0 - facing, 3.2);
        float shore = clamp(1.0 - vColor.r / 6.0, 0.0, 1.0) * 0.16;
        vec3 lightDirection = normalize(-sunDirection);
        float spec = pow(clamp(dot(normal, normalize(lightDirection + viewDirection)), 0.0, 1.0), 160.0);
        float distanceToCamera = length(cameraPosition - vPositionW);
        float fogFactor = clamp((distanceToCamera - fogStart) / max(fogEnd - fogStart, 1.0), 0.0, 1.0);
        vec3 water = mix(linear(deepColor), linear(shallowColor), shore);
        water = mix(water, linear(reflectColor), fresnel * 0.28);
        water += linear(sunColor) * spec * (0.42 + fresnel * 0.35);
        water *= 1.22;
        water = mix(water, linear(fogColor), fogFactor);
        gl_FragColor = vec4(water, mix(0.96, 0.88, shore) * reveal);
      }`
  }
  const shared = () => {
    const material = new ShaderMaterial("Glacial water", scene, { vertex: "glacialWater", fragment: "glacialWater" }, {
      attributes: ["position", "normal", "uv", "color"],
      uniforms: ["world", "worldViewProjection", "cameraPosition", "sunDirection", "sunColor", "deepColor", "shallowColor", "reflectColor", "fogColor", "fogStart", "fogEnd", "time", "reveal", "reliefHalf", "reliefCells", "reliefSpan", "reliefBias"],
      samplers: ["normalSampler", "heightSampler"],
      needAlphaBlending: true,
    })
    material.backFaceCulling = false
    material.zOffset = 0
    material.setTexture("normalSampler", normalTexture)
    material.setTexture("heightSampler", relief)
    material.setFloat("reliefHalf", halfTile)
    material.setFloat("reliefCells", reliefCells)
    material.setFloat("reliefSpan", reliefSpan)
    material.setFloat("reliefBias", reliefBias)
    material.setColor3("deepColor", deepWater)
    material.setColor3("shallowColor", shallowWater)
    material.setColor3("reflectColor", waterSky)
    material.setColor3("sunColor", sun.specular)
    material.setColor3("fogColor", scene.fogColor)
    material.setVector3("sunDirection", sun.direction)
    material.setFloat("fogStart", scene.fogStart)
    material.setFloat("fogEnd", scene.fogEnd)
    material.setFloat("time", 0)
    material.setFloat("reveal", 1)
    material.setVector3("cameraPosition", Vector3.Zero())
    return material
  }
  const lakesMaterial = shared()
  const canalMaterial = shared()
  canalMaterial.zOffset = -2
  let elapsed = 0
  scene.onBeforeRenderObservable.add(() => {
    const camera = scene.activeCamera
    elapsed += scene.getEngine().getDeltaTime() * 0.001
    for (const material of [lakesMaterial, canalMaterial]) {
      material.setFloat("time", elapsed)
      material.setVector3("sunDirection", sun.direction)
      if (camera) material.setVector3("cameraPosition", camera.position)
    }
  })
  return { lakes: lakesMaterial, canal: canalMaterial }
}
