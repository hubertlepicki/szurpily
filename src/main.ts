import "./style.css"
import { ArcRotateCamera } from "@babylonjs/core/Cameras/arcRotateCamera"
import { Engine } from "@babylonjs/core/Engines/engine"
import { DirectionalLight } from "@babylonjs/core/Lights/directionalLight"
import { HemisphericLight } from "@babylonjs/core/Lights/hemisphericLight"
import { StandardMaterial } from "@babylonjs/core/Materials/standardMaterial"
import { Texture } from "@babylonjs/core/Materials/Textures/texture"
import { Color3, Color4 } from "@babylonjs/core/Maths/math.color"
import { Matrix, Vector3 } from "@babylonjs/core/Maths/math.vector"
import { CreateGround } from "@babylonjs/core/Meshes/Builders/groundBuilder"
import { VertexData } from "@babylonjs/core/Meshes/mesh.vertexData"
import { Scene } from "@babylonjs/core/scene"
import { landmarks, WORLD, type Point } from "./world/szurpilyLayout"
import { TerrainSampler, type TerrainMetadata } from "./world/terrainSampler"

const presets = {
  modern: { label: "Modern overview", at: { x: -40, z: -85 }, alpha: -1.99, beta: 0.85, radius: 1410 },
  morph: { label: "Morph", at: landmarks.summit, alpha: -1.92, beta: 0.95, radius: 520 },
  market: { label: "Market", at: landmarks.market, alpha: -1.62, beta: 1.08, radius: 160 },
  dialogue: { label: "Dialogue", at: landmarks.market, alpha: -2.35, beta: 1.16, radius: 60 },
  podgrodzie: { label: "Podgrodzie", at: landmarks.homesteads, alpha: -2.1, beta: 1.03, radius: 165 },
  bridge: { label: "Bridge", at: landmarks.canalCrossing, alpha: -2.3, beta: 1.1, radius: 130 },
  hillfort: { label: "Hillfort", at: landmarks.summit, alpha: -2.18, beta: 1.03, radius: 185 },
} as const

type Preset = keyof typeof presets
declare global {
  interface Window {
    __SZURPILY_READY__?: boolean
    __SZURPILY_DEBUG__?: { scene: Preset, sampler: TerrainSampler["stats"] }
  }
}

const canvas = document.querySelector<HTMLCanvasElement>("#renderCanvas")!
const status = document.querySelector<HTMLElement>("#status")!
const select = document.querySelector<HTMLSelectElement>("#preset")!
const requested = new URLSearchParams(location.search).get("scene") ?? "modern"
const preset: Preset = Object.hasOwn(presets, requested) ? requested as Preset : "modern"
for (const [id, view] of Object.entries(presets)) select.add(new Option(view.label, id))
select.value = preset
select.addEventListener("change", () => {
  const url = new URL(location.href)
  url.searchParams.set("scene", select.value)
  location.assign(url)
})

async function fetchTerrain(file: string) {
  const response = await fetch(`${import.meta.env.BASE_URL}terrain/${file}`)
  if (!response.ok) throw new Error(`Could not load ${file} (HTTP ${response.status})`)
  return response
}

function buildGround(scene: Scene, sampler: TerrainSampler, ortho: Texture) {
  const ground = CreateGround("Geoportal LiDAR", {
    width: WORLD.size, height: WORLD.size, subdivisions: sampler.stats.gridSize,
  }, scene)
  const positions = ground.getVerticesData("position")!
  for (let i = 0; i < positions.length; i += 3) {
    positions[i + 1] = sampler.getElevationAt(positions[i], positions[i + 2])
  }
  const normals = ground.getVerticesData("normal")!
  VertexData.ComputeNormals(positions, ground.getIndices()!, normals)
  ground.setVerticesData("position", positions)
  ground.setVerticesData("normal", normals)
  const material = new StandardMaterial("Orthophoto", scene)
  material.diffuseTexture = ortho
  material.specularColor = Color3.Black()
  ground.material = material
}

function addMapLabels(scene: Scene, camera: ArcRotateCamera, sampler: TerrainSampler) {
  const container = document.querySelector<HTMLElement>("#mapLabels")!
  const markers: [string, Point][] = [["Góra Zamkowa", landmarks.summit], ["Targowisko", landmarks.market]]
  const labels = markers.map(([title, { x, z }]) => {
    const node = document.createElement("span")
    node.className = "map-label"
    node.textContent = title
    container.append(node)
    return { node, anchor: new Vector3(x, sampler.getElevationAt(x, z) + 1, z) }
  })
  const identity = Matrix.Identity()
  scene.onAfterRenderObservable.add(() => {
    const viewport = camera.viewport.toGlobal(canvas.clientWidth, canvas.clientHeight)
    for (const { node, anchor } of labels) {
      const p = Vector3.Project(anchor, identity, scene.getTransformMatrix(), viewport)
      node.hidden = p.z < 0 || p.z > 1 || camera.beta > 1.15
      node.style.transform = `translate(${p.x}px, ${p.y}px) translateY(-50%)`
    }
  })
}

async function start() {
  const engine = new Engine(canvas, true, { stencil: true }, true)
  try {
    const scene = new Scene(engine)
    scene.clearColor = Color4.FromHexString("#191e1cff")
    const meta: TerrainMetadata & { runtime_bin_file: string, runtime_format: string } =
      await (await fetchTerrain("szurpily_dem_meta.json")).json()
    if (meta.runtime_format !== "uint16le") throw new Error("Unsupported DEM encoding")
    const bytes = new DataView(await (await fetchTerrain(meta.runtime_bin_file)).arrayBuffer())
    const data = Uint16Array.from({ length: bytes.byteLength / 2 }, (_, i) => bytes.getUint16(i * 2, true))
    const sampler = new TerrainSampler(data, meta)
    const view = presets[preset]
    const { x, z } = view.at
    const camera = new ArcRotateCamera("Survey camera", view.alpha, view.beta, view.radius,
      new Vector3(x, sampler.getElevationAt(x, z), z), scene)
    camera.minZ = 0.5
    camera.maxZ = 5000
    camera.lowerRadiusLimit = 25
    camera.upperRadiusLimit = 1900
    camera.upperBetaLimit = 1.4
    camera.wheelDeltaPercentage = 0.015
    camera.attachControl(canvas, true)

    const sky = new HemisphericLight("Sky", Vector3.Up(), scene)
    sky.intensity = 0.85
    const sun = new DirectionalLight("Afternoon sun", new Vector3(0.65, -0.8, 0.4), scene)
    sun.diffuse = new Color3(1, 0.91, 0.75)
    sun.intensity = 0.72
    const ortho = await new Promise<Texture>((resolve, reject) => {
      const texture = new Texture(`${import.meta.env.BASE_URL}terrain/szurpily_ortho_1024.jpg`, scene,
        false, true, Texture.TRILINEAR_SAMPLINGMODE, () => resolve(texture),
        () => reject(new Error("Could not load the Geoportal orthophoto")))
    })
    ortho.wrapU = ortho.wrapV = Texture.CLAMP_ADDRESSMODE
    buildGround(scene, sampler, ortho)
    if (preset === "modern") addMapLabels(scene, camera, sampler)
    await scene.whenReadyAsync()
    scene.onAfterRenderObservable.addOnce(() => {
      status.hidden = true
      window.__SZURPILY_DEBUG__ = { scene: preset, sampler: sampler.stats }
      window.__SZURPILY_READY__ = true
    })
    window.addEventListener("resize", () => engine.resize())
    engine.runRenderLoop(() => scene.render())
  } catch (error) {
    engine.dispose()
    throw error
  }
}

start().catch((error: unknown) => {
  status.textContent = `Terrain preview unavailable. ${error instanceof Error ? error.message : String(error)}`
  status.setAttribute("role", "alert")
  console.error(error)
})
