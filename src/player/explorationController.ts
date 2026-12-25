import { UniversalCamera } from "@babylonjs/core/Cameras/universalCamera"
import { Vector3 } from "@babylonjs/core/Maths/math.vector"
import { type Scene } from "@babylonjs/core/scene"
import { type CollisionSystem } from "./collisionSystem"
import { type TerrainSampler } from "../world/terrainSampler"

const eyeHeight = 1.72
const walkSpeed = 4.8
const sprintSpeed = 8.4
const bodyRadius = 0.36
const lookSpeed = 0.0022
const pitchLimit = 1.15

export interface ExplorerPose {
  x: number
  y: number
  z: number
  yaw: number
  pitch: number
}

export interface ExplorationController {
  readonly camera: UniversalCamera
  setPose(x: number, z: number, yaw: number, pitch: number): void
  getPose(): ExplorerPose
  setEnabled(enabled: boolean): void
  setPaused(paused: boolean): void
  update(dtSeconds: number): void
}

export function createExplorationController(options: {
  scene: Scene
  canvas: HTMLCanvasElement
  sampler: TerrainSampler
  collision: CollisionSystem
  morphProgress: () => number
  initial: { x: number, z: number, yaw: number, pitch: number }
}): ExplorationController {
  const camera = new UniversalCamera(
    "First person",
    new Vector3(options.initial.x, eyeHeight, options.initial.z),
    options.scene,
  )
  camera.fov = 1.05
  camera.minZ = 0.2
  camera.maxZ = 12000
  camera.inertia = 0
  camera.angularSensibility = 1
  camera.speed = 0
  camera.checkCollisions = false
  camera.inputs.clear()
  camera.rotationQuaternion = null

  let x = options.initial.x
  let z = options.initial.z
  let y = eyeHeight
  let yaw = options.initial.yaw
  let pitch = clampPitch(options.initial.pitch)
  let enabled = false
  let paused = false
  let dragging = false
  let bobPhase = 0
  let bobBlend = 0
  const keys = new Set<string>()

  const controller: ExplorationController = {
    camera,
    setPose(nextX, nextZ, nextYaw, nextPitch) {
      x = nextX
      z = nextZ
      yaw = nextYaw
      pitch = clampPitch(nextPitch)
      bobPhase = 0
      bobBlend = 0
      y = eyeAt(0)
      apply()
    },
    getPose: () => ({ x, y, z, yaw, pitch }),
    setEnabled(next) {
      enabled = next
      if (!enabled) {
        keys.clear()
        dragging = false
      } else {
        y = eyeAt(0)
        apply()
      }
    },
    setPaused(next) {
      paused = next
      if (paused) dragging = false
    },
    update(dtSeconds) {
      if (!enabled || paused) return
      const dt = Number.isFinite(dtSeconds) ? Math.min(Math.max(dtSeconds, 0), 0.1) : 0
      if (dt <= 0) {
        apply()
        return
      }
      const move = wishDirection()
      const sprint = keys.has("ShiftLeft") || keys.has("ShiftRight")
      const speed = sprint ? sprintSpeed : walkSpeed
      const resolved = options.collision.resolveMovement(
        x, z,
        x + move.x * speed * dt,
        z + move.z * speed * dt,
        bodyRadius,
        options.sampler,
        options.morphProgress(),
      )
      const traveled = Math.hypot(resolved.x - x, resolved.z - z)
      x = resolved.x
      z = resolved.z
      if (traveled > 0.0001) {
        bobBlend = Math.min(1, bobBlend + dt * 5)
        bobPhase += traveled * 2.1
      } else {
        bobBlend = Math.max(0, bobBlend - dt * 5)
      }
      const bob = Math.sin(bobPhase) * 0.05 * bobBlend
      const target = eyeAt(bob)
      y += (target - y) * (1 - Math.exp(-14 * dt))
      apply()
    },
  }

  options.canvas.addEventListener("click", () => {
    if (!enabled || paused) return
    options.canvas.requestPointerLock?.()
  })
  options.canvas.addEventListener("pointerdown", (event) => {
    if (!enabled || paused || event.button !== 0) return
    dragging = true
    options.canvas.setPointerCapture?.(event.pointerId)
  })
  window.addEventListener("pointerup", () => { dragging = false })
  window.addEventListener("pointercancel", () => { dragging = false })
  window.addEventListener("mousemove", (event) => {
    if (!enabled || paused) return
    const locked = document.pointerLockElement === options.canvas
    if (!locked && !dragging) return
    yaw += event.movementX * lookSpeed
    pitch = clampPitch(pitch + event.movementY * lookSpeed)
    apply()
  })
  window.addEventListener("keydown", (event) => {
    if (!enabled || paused || typing(event)) return
    if (!movementCode(event.code)) return
    keys.add(event.code)
    event.preventDefault()
  })
  window.addEventListener("keyup", (event) => {
    keys.delete(event.code)
  })
  window.addEventListener("blur", () => keys.clear())

  controller.setPose(options.initial.x, options.initial.z, options.initial.yaw, options.initial.pitch)
  controller.setEnabled(false)
  return controller

  function eyeAt(bob: number) {
    return options.collision.getWalkableHeightAt(x, z, options.sampler, options.morphProgress()) + eyeHeight + bob
  }

  function wishDirection() {
    const forward = (keys.has("KeyW") || keys.has("ArrowUp") ? 1 : 0) - (keys.has("KeyS") || keys.has("ArrowDown") ? 1 : 0)
    const strafe = (keys.has("KeyD") || keys.has("ArrowRight") ? 1 : 0) - (keys.has("KeyA") || keys.has("ArrowLeft") ? 1 : 0)
    if (forward === 0 && strafe === 0) return { x: 0, z: 0 }
    const length = Math.hypot(forward, strafe)
    const sin = Math.sin(yaw)
    const cos = Math.cos(yaw)
    const fx = sin * (forward / length)
    const fz = cos * (forward / length)
    const rx = cos * (strafe / length)
    const rz = -sin * (strafe / length)
    return { x: fx + rx, z: fz + rz }
  }

  function apply() {
    camera.rotationQuaternion = null
    camera.rotation.x = pitch
    camera.rotation.y = yaw
    camera.rotation.z = 0
    camera.position.set(x, y, z)
  }
}

function clampPitch(pitch: number) {
  return Math.min(pitchLimit, Math.max(-pitchLimit, pitch))
}

function movementCode(code: string) {
  return code === "KeyW" || code === "KeyA" || code === "KeyS" || code === "KeyD"
    || code === "ArrowUp" || code === "ArrowDown" || code === "ArrowLeft" || code === "ArrowRight"
    || code === "ShiftLeft" || code === "ShiftRight"
}

function typing(event: KeyboardEvent) {
  const target = event.target
  return target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement || target instanceof HTMLSelectElement
}
