import { type ArcRotateCamera } from "@babylonjs/core/Cameras/arcRotateCamera"
import { Vector3 } from "@babylonjs/core/Maths/math.vector"
import { type Scene } from "@babylonjs/core/scene"
import {
  type CinematicSampler,
  type ControllerMode,
  type MorphSnapshot,
  easeInOutCubic,
  reduceMorph,
  sampleCinematicCamera,
  toControllerMode,
} from "./morphState"

const aerialFov = 1.28
const groundFov = 0.95

export interface MorphWorld {
  setMorphProgress(t: number): void
}

export interface MorphListener {
  (progress: number): void
}

export interface SzurpilyMorph {
  readonly progress: number
  readonly year: number
  readonly mode: ControllerMode
  readonly cinematicMode: MorphSnapshot["mode"]
  startMorphTo1270(): void
  enterAerialMode(): void
  skipTo1270(): void
  setMorphProgress(t: number): void
  toggleAerial(): void
  onMorphProgress(listener: MorphListener): () => void
}

export function createMorphController(options: {
  scene: Scene
  camera: ArcRotateCamera
  canvas: HTMLCanvasElement
  sampler: CinematicSampler
  terrain: MorphWorld
  forest: MorphWorld
  initial: MorphSnapshot
  followCamera: boolean
}): SzurpilyMorph {
  let snapshot = options.initial
  let followCamera = options.followCamera
  let appliedProgress = Number.NaN
  const listeners = new Set<MorphListener>()
  const position = new Vector3()
  const target = new Vector3()

  const morph: SzurpilyMorph = {
    get progress() { return snapshot.progress },
    get year() { return snapshot.year },
    get mode() { return toControllerMode(snapshot.mode) },
    get cinematicMode() { return snapshot.mode },
    startMorphTo1270() {
      followCamera = true
      commit(reduceMorph(snapshot, { type: "start" }))
    },
    enterAerialMode() {
      followCamera = true
      commit(reduceMorph(snapshot, { type: "enterAerial" }))
    },
    skipTo1270() {
      followCamera = true
      commit(reduceMorph(snapshot, { type: "skip" }))
    },
    setMorphProgress(t: number) {
      commit(reduceMorph(snapshot, { type: "scrub", t }))
    },
    toggleAerial() {
      if (morph.mode === "aerial") {
        if (snapshot.progress >= 1) morph.skipTo1270()
        else morph.startMorphTo1270()
        return
      }
      morph.enterAerialMode()
    },
    onMorphProgress(listener: MorphListener) {
      listeners.add(listener)
      return () => listeners.delete(listener)
    },
  }

  options.scene.onBeforeRenderObservable.add(() => {
    if (snapshot.mode !== "morphing") return
    const dt = options.scene.getEngine().getDeltaTime() / 1000
    if (!Number.isFinite(dt) || dt <= 0) return
    commit(reduceMorph(snapshot, { type: "tick", dt: Math.min(dt, 0.1) }))
  })
  commit(snapshot)
  return morph

  function commit(next: MorphSnapshot) {
    snapshot = next
    if (snapshot.progress !== appliedProgress) {
      appliedProgress = snapshot.progress
      options.terrain.setMorphProgress(snapshot.progress)
      options.forest.setMorphProgress(snapshot.progress)
    }
    if (followCamera) {
      const frame = sampleCinematicCamera(snapshot.progress, options.sampler)
      const blend = easeInOutCubic(snapshot.progress)
      options.camera.fov = aerialFov + (groundFov - aerialFov) * blend
      options.camera.upperBetaLimit = 1.85
      options.camera.lowerBetaLimit = 0.12
      target.set(frame.target.x, frame.target.y, frame.target.z)
      position.set(frame.position.x, frame.position.y, frame.position.z)
      options.camera.setTarget(target)
      options.camera.setPosition(position)
      options.camera.inertialAlphaOffset = 0
      options.camera.inertialBetaOffset = 0
      options.camera.inertialRadiusOffset = 0
      options.camera.inertialPanningX = 0
      options.camera.inertialPanningY = 0
      if (snapshot.mode === "morphing") options.camera.detachControl()
      else options.camera.attachControl(options.canvas, true)
    }
    for (const listener of listeners) listener(snapshot.progress)
  }
}
