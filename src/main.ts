import "./style.css"
import { ArcRotateCamera } from "@babylonjs/core/Cameras/arcRotateCamera"
import { Engine } from "@babylonjs/core/Engines/engine"
import { Matrix, Vector3 } from "@babylonjs/core/Maths/math.vector"
import { Scene } from "@babylonjs/core/scene"
import { CollisionSystem } from "./player/collisionSystem"
import { createExplorationController, type ExplorationController } from "./player/explorationController"
import { createDialogueUi } from "./ui/dialogueUi"
import { createExplorationHud } from "./ui/hud"
import { createAmbientAudio } from "./world/ambientAudio"
import { createAtmosphere } from "./world/atmosphereBuilder"
import { createAtmosphereDetails } from "./world/atmosphereDetails"
import { computeSoundscapeMix } from "./world/soundscapeMix"
import { createForest } from "./world/forestBuilder"
import { createMorphController, type SzurpilyMorph } from "./world/morphController"
import { formatEraYear, initialMorphSnapshot, type ControllerMode } from "./world/morphState"
import { landmarks, type Point } from "./world/szurpilyLayout"
import { createHillfort } from "./world/hillfortBuilder"
import { createNpcSystem } from "./world/npcSystem"
import { createSettlement } from "./world/settlementBuilder"
import { createTerrain } from "./world/terrainBuilder"
import { TerrainSampler, type TerrainMetadata } from "./world/terrainSampler"

const presets = {
  modern: { label: "Modern overview", at: { x: -20, z: 105 }, alpha: -1.78, beta: 1.18, radius: 640 },
  morph: { label: "Morph", at: landmarks.summit, alpha: -1.92, beta: 0.95, radius: 520 },
  market: { label: "Market", at: landmarks.market, alpha: -1.62, beta: 1.08, radius: 160 },
  dialogue: { label: "Dialogue", at: landmarks.market, alpha: -2.35, beta: 1.16, radius: 60 },
  podgrodzie: { label: "Podgrodzie", at: landmarks.homesteads, alpha: -2.1, beta: 1.03, radius: 165 },
  bridge: { label: "Bridge", at: { x: -58, z: 72 }, alpha: -2.15, beta: 1.22, radius: 48 },
  hillfort: { label: "Hillfort", at: { x: 36, z: 238 }, alpha: -2.55, beta: 1.15, radius: 42 },
} as const

const eraBlend = {
  modern: 0,
  morph: 0.45,
  market: 1,
  dialogue: 1,
  podgrodzie: 1,
  bridge: 1,
  hillfort: 1,
} as const

const groundViews = {
  market: { x: -104, z: -18, lookAt: landmarks.summit, pitch: -0.05 },
  dialogue: { x: -99.2, z: -16.2, lookAt: { x: -96, z: -15 }, pitch: 0.16 },
  podgrodzie: { x: -124, z: -76, lookAt: landmarks.summit, pitch: 0.02 },
  bridge: { x: -52, z: 80, lookAt: landmarks.lowerSouthGate, pitch: -0.08 },
  hillfort: { x: 36, z: 238, lookAt: { x: 2, z: 198 }, pitch: -0.02 },
} as const

type Preset = keyof typeof presets
declare global {
  interface Window {
    __SZURPILY_READY__?: boolean
    __SZURPILY_MORPH__?: SzurpilyMorph
    __SZURPILY_DEBUG__?: {
      scene: Preset
      sampler: TerrainSampler["stats"]
      morphProgress: number
      year: number
      mode: ControllerMode
      lakesCount: number
      treeCount: number
      settlementStructures: number
      hillfortStructures: number
      npcCount: number
      player: { x: number, y: number, z: number, yaw: number, zoneId: string, zoneName: string }
      historyOpen: boolean
      activeDialogueNpc: string | null
      nearestInteractableNpc: string | null
    }
  }
}

function yawToward(from: Point, to: Point) {
  return Math.atan2(to.x - from.x, to.z - from.z)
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

function addMapLabels(scene: Scene, camera: ArcRotateCamera, sampler: TerrainSampler, morphProgress: () => number, exploring: () => boolean) {
  const container = document.querySelector<HTMLElement>("#mapLabels")!
  const markers: [string, Point][] = [["Góra Zamkowa", landmarks.summit], ["Targowisko", landmarks.market]]
  const labels = markers.map(([title, { x, z }]) => {
    const node = document.createElement("span")
    node.className = "map-label"
    node.textContent = title
    container.append(node)
    return { node, x, z, anchor: new Vector3(x, sampler.getElevationAt(x, z) + 1, z) }
  })
  const identity = Matrix.Identity()
  scene.onAfterRenderObservable.add(() => {
    const viewport = camera.viewport.toGlobal(canvas.clientWidth, canvas.clientHeight)
    const progress = morphProgress()
    for (const label of labels) {
      label.anchor.y = sampler.getMorphedElevationAt(label.x, label.z, progress) + 1
      const p = Vector3.Project(label.anchor, identity, scene.getTransformMatrix(), viewport)
      label.node.hidden = exploring() || p.z < 0 || p.z > 1 || camera.beta > 1.15
      label.node.style.transform = `translate(${p.x}px, ${p.y}px) translateY(-50%)`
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

    const stand = groundViews[preset as keyof typeof groundViews]
    const spawn = stand ?? { x: landmarks.market.x, z: landmarks.market.z, lookAt: landmarks.summit, pitch: -0.04 }
    let morphRef: SzurpilyMorph | undefined
    const collision = new CollisionSystem()
    const exploration: ExplorationController = createExplorationController({
      scene,
      canvas,
      sampler,
      collision,
      morphProgress: () => morphRef?.progress ?? morphProgress,
      initial: { x: spawn.x, z: spawn.z, yaw: yawToward(spawn, spawn.lookAt), pitch: spawn.pitch },
    })
    const atmosphere = createAtmosphere(scene, [camera, exploration.camera], engine)
    const terrainView = await createTerrain(scene, sampler, atmosphere.shadows)
    const forest = createForest(scene, sampler, atmosphere.shadows)
    const settlement = createSettlement(scene, sampler, atmosphere.shadows, collision)
    const hillfort = createHillfort(scene, sampler, atmosphere.shadows, collision)
    const npcs = createNpcSystem(scene, sampler, atmosphere.shadows, collision)
    const details = createAtmosphereDetails(scene, sampler)
    const audio = createAmbientAudio()
    const followCamera = preset === "modern" || preset === "morph"
    const morph = createMorphController({
      scene,
      camera,
      canvas,
      sampler,
      terrain: terrainView,
      forest,
      initial: initialMorphSnapshot(morphProgress),
      followCamera,
    })
    morphRef = morph
    let keepPose = stand !== undefined
    const eraBadge = document.querySelector<HTMLElement>("#eraBadge")!
    const introCard = document.querySelector<HTMLElement>("#introCard")!
    const aerialToggle = document.querySelector<HTMLButtonElement>("#aerialToggle")!
    const eraSliderLabel = document.querySelector<HTMLElement>("#eraSliderLabel")!
    const eraSlider = document.querySelector<HTMLInputElement>("#eraSlider")!
    const footer = document.querySelector<HTMLElement>("footer")!
    const hud = createExplorationHud(sampler, {
      onToggleSound() {
        return audio.toggleMute()
      },
    })
    const dialogue = createDialogueUi(exploration, npcs)
    let stageDanylo = preset === "dialogue"
    const marketYaw = yawToward(landmarks.market, landmarks.summit)
    const syncView = () => {
      const exploring = morph.mode === "exploring"
      if (exploring && !keepPose) {
        exploration.setPose(landmarks.market.x, landmarks.market.z, marketYaw, -0.04)
        keepPose = true
      }
      exploration.setEnabled(exploring)
      if (!exploring && document.pointerLockElement === canvas) document.exitPointerLock()
      scene.activeCamera = exploring ? exploration.camera : camera
      camera.detachControl()
      if (!exploring && morph.mode !== "morphing") camera.attachControl(canvas, true)
      hud.setVisible(exploring)
      footer.hidden = exploring
      if (exploring && stageDanylo) {
        stageDanylo = false
        const danylo = npcs.getNpcSnapshots().find((npc) => npc.id === "danylo")
        if (danylo) dialogue.open(danylo, spawn.x, spawn.z)
      }
      if (!exploring && dialogue.isOpen()) dialogue.close()
      publish()
    }
    const publish = () => {
      eraBadge.hidden = false
      eraBadge.textContent = formatEraYear(morph.year)
      const aerial = morph.mode === "aerial"
      eraSliderLabel.hidden = !aerial
      aerialToggle.setAttribute("aria-pressed", String(aerial))
      if (document.activeElement !== eraSlider) eraSlider.value = String(morph.progress)
      introCard.hidden = preset !== "modern" || morph.cinematicMode !== "aerial_2026"
      const pose = exploration.getPose()
      const zone = sampler.getZoneAt(pose.x, pose.z)
      const nearest = morph.mode === "exploring"
        ? npcs.findNearestInteractable(pose.x, pose.z, 5.2)
        : null
      window.__SZURPILY_DEBUG__ = {
        scene: preset,
        sampler: sampler.stats,
        morphProgress: morph.progress,
        year: morph.year,
        mode: morph.mode,
        lakesCount: terrainView.lakesCount,
        treeCount: forest.treeCount,
        settlementStructures: settlement.structureCount,
        hillfortStructures: hillfort.structureCount,
        npcCount: npcs.npcCount,
        player: { x: pose.x, y: pose.y, z: pose.z, yaw: pose.yaw, zoneId: zone.id, zoneName: zone.name },
        historyOpen: hud.isHistoryOpen(),
        activeDialogueNpc: dialogue.activeNpcId(),
        nearestInteractableNpc: nearest?.id ?? null,
      }
    }
    document.querySelector<HTMLButtonElement>("#rewindButton")!.addEventListener("click", () => morph.startMorphTo1270())
    document.querySelector<HTMLButtonElement>("#exploreNow")!.addEventListener("click", () => morph.skipTo1270())
    aerialToggle.addEventListener("click", () => morph.toggleAerial())
    eraSlider.addEventListener("input", () => morph.setMorphProgress(Number(eraSlider.value)))
    window.addEventListener("keydown", (event) => {
      if (event.repeat) return
      if (event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement || event.target instanceof HTMLSelectElement) return
      if (dialogue.isOpen()) {
        if (event.code === "Escape") {
          event.preventDefault()
          dialogue.close()
          return
        }
        if (event.code === "KeyE" && dialogue.isClosingNode()) {
          event.preventDefault()
          dialogue.close()
          return
        }
        const choice = ["Digit1", "Digit2", "Digit3"].indexOf(event.code)
        if (choice >= 0) {
          event.preventDefault()
          dialogue.choose(choice)
        }
        return
      }
      if (event.code === "KeyE" && morph.mode === "exploring") {
        const pose = exploration.getPose()
        const npc = npcs.findNearestInteractable(pose.x, pose.z, 5.2)
        if (!npc) return
        event.preventDefault()
        dialogue.open(npc, pose.x, pose.z)
      }
    })
    window.addEventListener("keydown", (event) => {
      if (event.key !== "m" && event.key !== "M" || event.repeat) return
      if (event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement || event.target instanceof HTMLSelectElement) return
      event.preventDefault()
      morph.toggleAerial()
    })
    window.addEventListener("keydown", (event) => {
      if (event.code !== "KeyV" || event.repeat) return
      if (event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement || event.target instanceof HTMLSelectElement) return
      event.preventDefault()
      hud.setSoundMuted(audio.toggleMute())
    })
    morph.onMorphProgress((t) => {
      settlement.setMorphProgress(t)
      hillfort.setMorphProgress(t)
      npcs.setMorphProgress(t)
      details.setMorphProgress(t)
      syncView()
    })
    settlement.setMorphProgress(morph.progress)
    hillfort.setMorphProgress(morph.progress)
    npcs.setMorphProgress(morph.progress)
    details.setMorphProgress(morph.progress)
    syncView()
    window.__SZURPILY_MORPH__ = morph
    if (!followCamera) camera.setTarget(new Vector3(x, sampler.getMorphedElevationAt(x, z, morph.progress), z))
    if (preset === "modern") addMapLabels(scene, camera, sampler, () => morph.progress, () => morph.mode === "exploring")
    scene.onBeforeRenderObservable.add(() => {
      const dt = engine.getDeltaTime() / 1000
      const step = Number.isFinite(dt) ? Math.min(Math.max(dt, 0), 0.1) : 0
      exploration.update(step)
      npcs.update(step)
      const pose = exploration.getPose()
      hud.update(pose)
      const exploring = morph.mode === "exploring"
      const nearest = exploring ? npcs.findNearestInteractable(pose.x, pose.z, 5.2) : null
      dialogue.updateProximity(nearest, exploring)
      dialogue.updateAmbient(npcs.getNpcSnapshots(), pose.x, pose.z, exploring, step)
      details.update(step)
      const zoneNow = sampler.getZoneAt(pose.x, pose.z)
      audio.update(computeSoundscapeMix(pose.x, pose.z, zoneNow.id, morph.progress, morph.mode, audio.isMuted()))
      publish()
    })
    await scene.whenReadyAsync()
    scene.onAfterRenderObservable.addOnce(() => {
      status.hidden = true
      publish()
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
