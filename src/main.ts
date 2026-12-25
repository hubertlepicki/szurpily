import "./style.css"
import { ArcRotateCamera } from "@babylonjs/core/Cameras/arcRotateCamera"
import { Engine } from "@babylonjs/core/Engines/engine"
import { Matrix, Vector3 } from "@babylonjs/core/Maths/math.vector"
import { Scene } from "@babylonjs/core/scene"
import { createAtmosphere } from "./world/atmosphereBuilder"
import { landmarks, type Point } from "./world/szurpilyLayout"
import { createTerrain } from "./world/terrainBuilder"
import { TerrainSampler, type TerrainMetadata } from "./world/terrainSampler"

const presets = {
  modern: { label: "Modern overview", at: { x: -20, z: 105 }, alpha: -1.78, beta: 1.18, radius: 640 },
  morph: { label: "Morph", at: landmarks.summit, alpha: -1.92, beta: 0.95, radius: 520 },
  market: { label: "Market", at: landmarks.market, alpha: -1.62, beta: 1.08, radius: 160 },
  dialogue: { label: "Dialogue", at: landmarks.market, alpha: -2.35, beta: 1.16, radius: 60 },
  podgrodzie: { label: "Podgrodzie", at: landmarks.homesteads, alpha: -2.1, beta: 1.03, radius: 165 },
  bridge: { label: "Bridge", at: landmarks.canalCrossing, alpha: -2.3, beta: 1.1, radius: 130 },
  hillfort: { label: "Hillfort", at: landmarks.summit, alpha: -2.18, beta: 1.03, radius: 185 },
} as const

const eraBlend = {
  modern: 0,
  morph: 0.5,
  market: 1,
  dialogue: 1,
  podgrodzie: 1,
  bridge: 1,
  hillfort: 1,
} as const

type Preset = keyof typeof presets
declare global {
  interface Window {
    __SZURPILY_READY__?: boolean
    __SZURPILY_DEBUG__?: {
      scene: Preset
      sampler: TerrainSampler["stats"]
      morphProgress: number
      lakesCount: number
    }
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

function addMapLabels(scene: Scene, camera: ArcRotateCamera, sampler: TerrainSampler, morphProgress: number) {
  const container = document.querySelector<HTMLElement>("#mapLabels")!
  const markers: [string, Point][] = [["Góra Zamkowa", landmarks.summit], ["Targowisko", landmarks.market]]
  const labels = markers.map(([title, { x, z }]) => {
    const node = document.createElement("span")
    node.className = "map-label"
    node.textContent = title
    container.append(node)
    return { node, anchor: new Vector3(x, sampler.getMorphedElevationAt(x, z, morphProgress) + 1, z) }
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
    const meta: TerrainMetadata & { runtime_bin_file: string, runtime_format: string } =
      await (await fetchTerrain("szurpily_dem_meta.json")).json()
    if (meta.runtime_format !== "uint16le") throw new Error("Unsupported DEM encoding")
    const bytes = new DataView(await (await fetchTerrain(meta.runtime_bin_file)).arrayBuffer())
    const data = Uint16Array.from({ length: bytes.byteLength / 2 }, (_, i) => bytes.getUint16(i * 2, true))
    const sampler = new TerrainSampler(data, meta)
    const view = presets[preset]
    const morphProgress = eraBlend[preset]
    const { x, z } = view.at
    const camera = new ArcRotateCamera("Survey camera", view.alpha, view.beta, view.radius,
      new Vector3(x, sampler.getMorphedElevationAt(x, z, morphProgress), z), scene)
    camera.minZ = 0.5
    camera.lowerRadiusLimit = 25
    camera.upperRadiusLimit = 1900
    camera.upperBetaLimit = 1.4
    camera.wheelDeltaPercentage = 0.015
    camera.attachControl(canvas, true)
    if (preset === "modern") camera.fov = 1.28

    const atmosphere = createAtmosphere(scene, camera, engine)
    const terrainView = await createTerrain(scene, sampler, atmosphere.shadows)
    terrainView.setMorphProgress(morphProgress)
    camera.setTarget(new Vector3(x, sampler.getMorphedElevationAt(x, z, terrainView.morphProgress), z))
    if (preset === "modern") addMapLabels(scene, camera, sampler, terrainView.morphProgress)
    await scene.whenReadyAsync()
    scene.onAfterRenderObservable.addOnce(() => {
      status.hidden = true
      window.__SZURPILY_DEBUG__ = {
        scene: preset,
        sampler: sampler.stats,
        morphProgress: terrainView.morphProgress,
        lakesCount: terrainView.lakesCount,
      }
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
