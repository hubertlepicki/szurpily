import { type ShadowGenerator } from "@babylonjs/core/Lights/Shadows/shadowGenerator"
import { PBRMaterial } from "@babylonjs/core/Materials/PBR/pbrMaterial"
import { DynamicTexture } from "@babylonjs/core/Materials/Textures/dynamicTexture"
import { Texture } from "@babylonjs/core/Materials/Textures/texture"
import { Color3 } from "@babylonjs/core/Maths/math.color"
import { CreateBox } from "@babylonjs/core/Meshes/Builders/boxBuilder"
import { CreateCylinder } from "@babylonjs/core/Meshes/Builders/cylinderBuilder"
import { CreateSphere } from "@babylonjs/core/Meshes/Builders/sphereBuilder"
import { Mesh } from "@babylonjs/core/Meshes/mesh"
import { TransformNode } from "@babylonjs/core/Meshes/transformNode"
import { type Scene } from "@babylonjs/core/scene"
import { type CollisionSystem } from "../player/collisionSystem"
import { type TerrainSampler } from "./terrainSampler"
import {
  npcRoster,
  type NpcAppearance,
  type NpcCategory,
  type NpcCulture,
  type NpcDefinition,
} from "./npcRoster"

export interface NpcSnapshot {
  id: string
  name: string
  role: string
  culture: NpcCulture
  category: NpcCategory
  x: number
  y: number
  z: number
  interactable: boolean
}

export interface SzurpilyNpcSystem {
  readonly npcCount: number
  getNpcSnapshots(): NpcSnapshot[]
  findNearestInteractable(x: number, z: number, maxDistance: number): NpcSnapshot | null
  setTalkingNpc(id: string | null, lookAtX?: number, lookAtZ?: number): void
  setMorphProgress(t: number): void
  update(dtSeconds: number): void
}

interface Figure {
  def: NpcDefinition
  root: TransformNode
  leftLeg: TransformNode
  rightLeg: TransformNode
  leftArm: TransformNode
  rightArm: TransformNode
  head: TransformNode
  chest: TransformNode
  x: number
  z: number
  y: number
  yaw: number
  heading: number
  waypoint: number
  along: number
  phase: number
}

interface Horse {
  root: TransformNode
  legs: TransformNode[]
  head: TransformNode
  x: number
  z: number
}

const horses = [
  { id: "horse-zagroda", x: -148, z: -22, yaw: 0.9 },
  { id: "horse-market", x: -74, z: 16, yaw: -1.1 },
  { id: "horse-gate", x: -16, z: 108, yaw: 2.6 },
] as const

const shieldPaints = ["#8e2e2a", "#efe6d2", "#2f5a40", "#d2a24a"]

export function createNpcSystem(
  scene: Scene,
  sampler: TerrainSampler,
  shadows: ShadowGenerator,
  collision: CollisionSystem,
): SzurpilyNpcSystem {
  const people = new TransformNode("Szurpiły 1270 people", scene)
  const palette = new MaterialPalette(scene)
  const figures = npcRoster.map((def, index) => buildPerson(scene, people, shadows, palette, def, index))
  const mounts = horses.map((horse) => buildHorse(scene, people, shadows, palette, collision, sampler, horse))
  let time = 0
  let talkId: string | null = null
  let lookX = 0
  let lookZ = 0
  let shown = 0

  const ground = (x: number, z: number) => collision.getWalkableHeightAt(x, z, sampler, 1)

  const place = (figure: Figure) => {
    figure.y = ground(figure.x, figure.z)
    figure.root.position.set(figure.x, figure.y, figure.z)
    figure.root.rotation.y = figure.yaw
  }

  for (const figure of figures) place(figure)

  const applyMorph = () => {
    const visible = shown > 0.001
    people.setEnabled(visible)
    for (const figure of figures) figure.root.scaling.setAll(shown)
    for (const horse of mounts) horse.root.scaling.setAll(shown)
  }
  applyMorph()

  return {
    npcCount: figures.length,
    getNpcSnapshots() {
      return figures.map((figure) => ({
        id: figure.def.id,
        name: figure.def.name,
        role: figure.def.role,
        culture: figure.def.culture,
        category: figure.def.category,
        x: figure.x,
        y: figure.y,
        z: figure.z,
        interactable: figure.def.interactable,
      }))
    },
    findNearestInteractable(x, z, maxDistance) {
      let best: Figure | null = null
      let bestDistance = maxDistance
      for (const figure of figures) {
        if (!figure.def.interactable) continue
        const distance = Math.hypot(figure.x - x, figure.z - z)
        if (distance <= bestDistance) {
          best = figure
          bestDistance = distance
        }
      }
      if (!best) return null
      return {
        id: best.def.id,
        name: best.def.name,
        role: best.def.role,
        culture: best.def.culture,
        category: best.def.category,
        x: best.x,
        y: best.y,
        z: best.z,
        interactable: true,
      }
    },
    setTalkingNpc(id, lookAtX, lookAtZ) {
      talkId = id
      if (lookAtX !== undefined) lookX = lookAtX
      if (lookAtZ !== undefined) lookZ = lookAtZ
    },
    setMorphProgress(t) {
      shown = t > 0.72 ? Math.min(1, (t - 0.72) / 0.2) : 0
      applyMorph()
    },
    update(dtSeconds) {
      const dt = Number.isFinite(dtSeconds) ? Math.min(Math.max(dtSeconds, 0), 0.1) : 0
      time += dt
      for (const figure of figures) {
        const talking = talkId === figure.def.id
        stepAlongRoute(figure, dt, talking)
        const routine = figure.def.routine
        let target = figure.def.facingYaw
        if (talking) target = Math.atan2(lookX - figure.x, lookZ - figure.z)
        else if (routine === "guard") target = figure.def.facingYaw + Math.sin(time * 0.42 + figure.phase) * 0.36
        else if (routine === "patrol" || routine === "stroll" || routine === "carry") target = figure.heading
        figure.yaw = talking ? target : dampAngle(figure.yaw, target, dt)
        poseFigure(figure, routine, talking, time)
        place(figure)
      }
      for (const horse of mounts) {
        const bob = Math.sin(time * 1.3 + horse.x) * 0.03
        horse.head.rotation.x = bob
        horse.legs.forEach((leg, index) => {
          leg.rotation.x = Math.sin(time * 1.1 + index) * 0.04
        })
        horse.root.position.y = ground(horse.x, horse.z)
      }
    },
  }
}

function stepAlongRoute(figure: Figure, dt: number, talking: boolean) {
  const points = figure.def.waypoints
  const routine = figure.def.routine
  const walks = routine === "patrol" || routine === "stroll" || routine === "carry"
  if (talking || !walks || points.length < 2) {
    if (!walks) {
      figure.x = figure.def.spawn.x
      figure.z = figure.def.spawn.z
    }
    return
  }
  const speed = routine === "carry" ? 0.82 : routine === "patrol" ? 1.2 : 1.02
  figure.phase += dt * speed * 7.2
  let remaining = speed * dt
  for (let guard = 0; guard < 4 && remaining > 0; guard++) {
    const from = points[figure.waypoint]
    const to = points[(figure.waypoint + 1) % points.length]
    const length = Math.hypot(to.x - from.x, to.z - from.z) || 0.001
    const span = (1 - figure.along) * length
    if (remaining < span) {
      figure.along += remaining / length
      remaining = 0
    } else {
      remaining -= span
      figure.along = 0
      figure.waypoint = (figure.waypoint + 1) % points.length
    }
  }
  const from = points[figure.waypoint]
  const to = points[(figure.waypoint + 1) % points.length]
  figure.x = from.x + (to.x - from.x) * figure.along
  figure.z = from.z + (to.z - from.z) * figure.along
  if (Math.hypot(to.x - from.x, to.z - from.z) > 0.08) {
    figure.heading = Math.atan2(to.x - from.x, to.z - from.z)
  }
}

function poseFigure(figure: Figure, routine: NpcDefinition["routine"], talking: boolean, time: number) {
  const stride = (routine === "patrol" || routine === "stroll" || routine === "carry") && !talking
    ? Math.sin(figure.phase)
    : 0
  figure.leftLeg.rotation.x = stride * 0.28
  figure.rightLeg.rotation.x = -stride * 0.28
  figure.leftArm.rotation.x = 0
  figure.leftArm.rotation.z = 0.08
  figure.rightArm.rotation.x = 0
  figure.rightArm.rotation.z = -0.08
  figure.head.rotation.x = 0
  figure.head.rotation.y = 0
  const breath = 1 + Math.sin(time * 1.7 + figure.phase) * 0.012
  figure.chest.scaling.y = breath

  if (routine === "smith" && !talking) {
    const swing = Math.sin(time * 8.5)
    figure.rightArm.rotation.x = -0.85 + swing * 0.72
    figure.rightArm.rotation.z = -0.18
    figure.leftArm.rotation.x = -0.35
    figure.head.rotation.x = 0.18
    return
  }
  if ((routine === "trade" || routine === "converse") && !talking) {
    const gesture = Math.sin(time * 1.7 + figure.phase)
    figure.rightArm.rotation.x = -0.45 + gesture * 0.28
    figure.leftArm.rotation.x = -0.2
    figure.head.rotation.x = Math.sin(time * 1.4 + figure.phase) * 0.08
    return
  }
  if (routine === "guard" && !talking) {
    figure.rightArm.rotation.x = -0.12
    figure.leftArm.rotation.z = 0.22
    figure.head.rotation.y = Math.sin(time * 0.42 + figure.phase) * 0.2
    return
  }
  if (routine === "carry") {
    figure.leftArm.rotation.x = -0.7
    figure.rightArm.rotation.x = -0.7
    figure.leftLeg.rotation.x = stride * 0.24
    figure.rightLeg.rotation.x = -stride * 0.24
    return
  }
  figure.leftArm.rotation.x = -stride * 0.24
  figure.rightArm.rotation.x = stride * 0.24
  if (figure.def.appearance.shield) figure.leftArm.rotation.z = 0.28
  if (figure.def.appearance.weapon === "spear" || figure.def.appearance.weapon === "axe") {
    figure.rightArm.rotation.x = -0.15
    figure.rightArm.rotation.z = -0.22
  }
}

function dampAngle(current: number, target: number, dt: number) {
  let delta = target - current
  while (delta > Math.PI) delta -= Math.PI * 2
  while (delta < -Math.PI) delta += Math.PI * 2
  return current + delta * (1 - Math.exp(-7 * dt))
}

class MaterialPalette {
  private readonly cache = new Map<string, PBRMaterial>()
  readonly mail: PBRMaterial

  constructor(private readonly scene: Scene) {
    this.mail = this.finish(new PBRMaterial("mail hauberk", scene), "#8b9098", 0.42, 0.84)
    this.mail.albedoTexture = mailRings(scene)
  }

  cloth(hex: string) {
    return this.shared(`cloth ${hex}`, hex, 0.86, 0)
  }

  skin(hex: string) {
    return this.shared(`skin ${hex}`, hex, 0.72, 0)
  }

  leather() {
    return this.shared("leather", "#3a2a22", 0.78, 0)
  }

  bronze() {
    return this.shared("bronze", "#8c6a3a", 0.38, 0.72)
  }

  silver() {
    return this.shared("silver torc", "#c9d0d6", 0.28, 0.9)
  }

  iron() {
    return this.shared("burnished iron", "#5e646c", 0.36, 0.82)
  }

  wood() {
    return this.shared("wood", "#6b5038", 0.84, 0)
  }

  horseHide() {
    return this.shared("horse hide", "#5c4030", 0.78, 0)
  }

  horseDark() {
    return this.shared("horse dark", "#2c241c", 0.8, 0)
  }

  shield(hex: string) {
    return this.shared(`shield ${hex}`, hex, 0.7, 0)
  }

  private shared(key: string, hex: string, roughness: number, metallic: number) {
    const cached = this.cache.get(key)
    if (cached) return cached
    const material = this.finish(new PBRMaterial(key, this.scene), hex, roughness, metallic)
    this.cache.set(key, material)
    return material
  }

  private finish(material: PBRMaterial, hex: string, roughness: number, metallic: number) {
    material.albedoColor = Color3.FromHexString(hex).toLinearSpace()
    material.roughness = roughness
    material.metallic = metallic
    material.specularIntensity = 0.1
    material.maxSimultaneousLights = 2
    return material
  }
}

function mailRings(scene: Scene) {
  const size = 64
  const texture = new DynamicTexture("mail rings", { width: size, height: size }, scene, false)
  const context = texture.getContext()
  context.fillStyle = "#8a9098"
  context.fillRect(0, 0, size, size)
  context.strokeStyle = "#3c424a"
  context.lineWidth = 1.2
  for (let y = 4; y < size; y += 8) {
    for (let x = 4; x < size; x += 8) {
      context.beginPath()
      context.arc(x + ((y / 8) % 2) * 4, y, 2.5, 0, Math.PI * 2)
      context.stroke()
    }
  }
  texture.update(false)
  texture.wrapU = Texture.WRAP_ADDRESSMODE
  texture.wrapV = Texture.WRAP_ADDRESSMODE
  return texture
}

function buildPerson(
  scene: Scene,
  parent: TransformNode,
  shadows: ShadowGenerator,
  palette: MaterialPalette,
  def: NpcDefinition,
  index: number,
): Figure {
  const look = def.appearance
  const root = new TransformNode(def.id, scene)
  root.parent = parent
  const narrow = look.feminine ? 0.9 : 1
  const skin = palette.skin(look.skin)
  const tunic = look.mail ? palette.mail : palette.cloth(look.tunic)
  const leather = palette.leather()
  const leftLeg = limb(scene, root, `${def.id} left hip`, -0.09 * narrow, 0.85)
  const rightLeg = limb(scene, root, `${def.id} right hip`, 0.09 * narrow, 0.85)
  dressLeg(scene, leftLeg, shadows, skin, leather, `${def.id} left`)
  dressLeg(scene, rightLeg, shadows, skin, leather, `${def.id} right`)
  const chest = new TransformNode(`${def.id} chest`, scene)
  chest.parent = root
  chest.position.y = 1.135
  box(scene, `${def.id} torso`, chest, tunic, shadows, 0.36 * narrow, 0.57, 0.2, 0, 0, 0, true)
  cylinder(scene, `${def.id} skirt`, root, tunic, shadows, 0.4, 0.34 * narrow, 0.58 * narrow, 0, 0.66, 0, false)
  box(scene, `${def.id} belt`, root, leather, shadows, 0.38 * narrow, 0.06, 0.22, 0, 0.9, 0.01, false)
  box(scene, `${def.id} knife`, root, palette.iron(), shadows, 0.03, 0.16, 0.02, 0.14 * narrow, 0.84, 0.1, false)
  if (look.apron) {
    box(scene, `${def.id} apron`, root, leather, shadows, 0.28 * narrow, 0.48, 0.04, 0, 0.78, 0.12, false)
  }
  if (look.cloak) {
    box(scene, `${def.id} cloak`, root, palette.cloth(look.cloak), shadows, 0.46 * narrow, 1.05, 0.05, 0, 0.95, -0.16, true)
  }
  if (look.brooch) {
    sphere(scene, `${def.id} brooch`, root, palette.bronze(), shadows, 0.045, 0, 1.28, 0.11, false)
  }
  if (look.torc) {
    const metal = def.category === "elder" ? palette.silver() : palette.bronze()
    cylinder(scene, `${def.id} torc`, root, metal, shadows, 0.025, 0.16, 0.16, 0, 1.4, 0, false)
  }
  const leftArm = limb(scene, root, `${def.id} left shoulder`, -0.22 * narrow, 1.38)
  const rightArm = limb(scene, root, `${def.id} right shoulder`, 0.22 * narrow, 1.38)
  dressArm(scene, leftArm, shadows, skin, tunic, `${def.id} left arm`)
  dressArm(scene, rightArm, shadows, skin, tunic, `${def.id} right arm`)
  const head = limb(scene, root, `${def.id} neck`, 0, 1.56)
  sphere(scene, `${def.id} head`, head, skin, shadows, 0.22, 0, 0, 0, true)
  if (look.beard) box(scene, `${def.id} beard`, head, palette.cloth("#4a3428"), shadows, 0.1, 0.1, 0.06, 0, -0.08, 0.08, false)
  wearHead(scene, head, shadows, palette, look, def.id)
  holdGear(scene, root, leftArm, rightArm, shadows, palette, look, def.id, index)
  return {
    def, root, leftLeg, rightLeg, leftArm, rightArm, head, chest,
    x: def.spawn.x, z: def.spawn.z, y: 0, yaw: def.facingYaw, heading: def.facingYaw,
    waypoint: 0, along: 0, phase: index * 0.7,
  }
}

function wearHead(scene: Scene, head: TransformNode, shadows: ShadowGenerator, palette: MaterialPalette, look: NpcAppearance, id: string) {
  const wool = palette.cloth(look.tunic)
  const fur = palette.leather()
  if (look.headwear === "wool-cap") {
    sphere(scene, `${id} cap`, head, wool, shadows, 0.2, 0, 0.08, 0, false)
  } else if (look.headwear === "braids") {
    cylinder(scene, `${id} braid l`, head, palette.cloth("#3a2a22"), shadows, 0.28, 0.035, 0.035, -0.09, -0.08, 0.02, false)
    cylinder(scene, `${id} braid r`, head, palette.cloth("#3a2a22"), shadows, 0.28, 0.035, 0.035, 0.09, -0.08, 0.02, false)
  } else if (look.headwear === "fur-cap") {
    cylinder(scene, `${id} fur cap`, head, fur, shadows, 0.12, 0.24, 0.24, 0, 0.12, 0, false)
  } else if (look.headwear === "tall-fur-hat") {
    cylinder(scene, `${id} tall hat`, head, fur, shadows, 0.28, 0.2, 0.22, 0, 0.22, 0, false)
    cylinder(scene, `${id} hat brim`, head, palette.cloth("#2c241c"), shadows, 0.04, 0.28, 0.28, 0, 0.08, 0, false)
  } else if (look.headwear === "headscarf") {
    box(scene, `${id} scarf`, head, palette.cloth("#d5c7ae"), shadows, 0.24, 0.06, 0.24, 0, 0.1, 0, false)
  } else if (look.headwear === "bare") {
    sphere(scene, `${id} hair`, head, palette.cloth("#3a2a22"), shadows, 0.16, 0, 0.08, -0.02, false)
  } else if (look.headwear === "spangenhelm") {
    cylinder(scene, `${id} helm`, head, palette.iron(), shadows, 0.18, 0.06, 0.24, 0, 0.16, 0, false)
    cylinder(scene, `${id} nasal`, head, palette.iron(), shadows, 0.1, 0.02, 0.02, 0, 0.04, 0.1, false)
  }
}

function holdGear(
  scene: Scene,
  root: TransformNode,
  leftArm: TransformNode,
  rightArm: TransformNode,
  shadows: ShadowGenerator,
  palette: MaterialPalette,
  look: NpcAppearance,
  id: string,
  index: number,
) {
  if (look.shield) {
    const paint = palette.shield(shieldPaints[index % shieldPaints.length])
    const disc = cylinder(scene, `${id} shield`, leftArm, paint, shadows, 0.05, 0.62, 0.62, 0, -0.42, 0.14, false)
    disc.rotation.x = Math.PI / 2
    sphere(scene, `${id} boss`, leftArm, palette.iron(), shadows, 0.1, 0, -0.42, 0.18, false)
  }
  if (look.weapon === "spear") {
    cylinder(scene, `${id} spear`, root, palette.wood(), shadows, 2.2, 0.035, 0.035, 0.24, 1.1, 0.08, false)
    cylinder(scene, `${id} spearhead`, root, palette.iron(), shadows, 0.28, 0.07, 0.02, 0.24, 2.22, 0.08, false)
  } else if (look.weapon === "axe") {
    cylinder(scene, `${id} axe haft`, rightArm, palette.wood(), shadows, 0.7, 0.035, 0.035, 0, -0.55, 0.06, false)
    box(scene, `${id} axe blade`, rightArm, palette.iron(), shadows, 0.16, 0.12, 0.03, 0.08, -0.82, 0.06, false)
  } else if (look.weapon === "hammer") {
    cylinder(scene, `${id} hammer haft`, rightArm, palette.wood(), shadows, 0.38, 0.03, 0.03, 0, -0.62, 0.04, false)
    box(scene, `${id} hammer head`, rightArm, palette.iron(), shadows, 0.12, 0.06, 0.06, 0, -0.82, 0.04, false)
  }
  if (look.carry === "bucket") {
    cylinder(scene, `${id} bucket`, leftArm, palette.wood(), shadows, 0.28, 0.22, 0.2, 0, -0.62, 0.12, false)
    box(scene, `${id} bucket handle`, leftArm, palette.iron(), shadows, 0.02, 0.16, 0.16, 0, -0.42, 0.12, false)
  } else if (look.carry === "firewood") {
    cylinder(scene, `${id} log a`, root, palette.wood(), shadows, 0.7, 0.07, 0.07, -0.06, 1.02, 0.26, false).rotation.z = 1.2
    cylinder(scene, `${id} log b`, root, palette.wood(), shadows, 0.66, 0.06, 0.06, 0.06, 1.0, 0.28, false).rotation.z = 1.35
    cylinder(scene, `${id} log c`, root, palette.leather(), shadows, 0.62, 0.05, 0.05, 0, 1.06, 0.24, false).rotation.z = 1.05
  }
}

function dressLeg(scene: Scene, hip: TransformNode, shadows: ShadowGenerator, skin: PBRMaterial, leather: PBRMaterial, name: string) {
  cylinder(scene, `${name} leg`, hip, skin, shadows, 0.7, 0.11, 0.12, 0, -0.36, 0, true)
  box(scene, `${name} boot`, hip, leather, shadows, 0.13, 0.14, 0.22, 0, -0.74, 0.03, false)
}

function dressArm(scene: Scene, shoulder: TransformNode, shadows: ShadowGenerator, skin: PBRMaterial, tunic: PBRMaterial, name: string) {
  cylinder(scene, name, shoulder, tunic, shadows, 0.28, 0.09, 0.09, 0, -0.16, 0, false)
  cylinder(scene, `${name} forearm`, shoulder, skin, shadows, 0.26, 0.07, 0.07, 0, -0.42, 0, false)
}

function limb(scene: Scene, parent: TransformNode, name: string, x: number, y: number) {
  const node = new TransformNode(name, scene)
  node.parent = parent
  node.position.set(x, y, 0)
  return node
}

function box(
  scene: Scene,
  name: string,
  parent: TransformNode,
  material: PBRMaterial,
  shadows: ShadowGenerator,
  width: number,
  height: number,
  depth: number,
  x: number,
  y: number,
  z: number,
  cast: boolean,
) {
  const mesh = CreateBox(name, { width, height, depth }, scene)
  return adopt(mesh, parent, material, shadows, x, y, z, cast)
}

function cylinder(
  scene: Scene,
  name: string,
  parent: TransformNode,
  material: PBRMaterial,
  shadows: ShadowGenerator,
  height: number,
  diameterTop: number,
  diameterBottom: number,
  x: number,
  y: number,
  z: number,
  cast: boolean,
) {
  const mesh = CreateCylinder(name, { height, diameterTop, diameterBottom, tessellation: 8 }, scene)
  return adopt(mesh, parent, material, shadows, x, y, z, cast)
}

function sphere(
  scene: Scene,
  name: string,
  parent: TransformNode,
  material: PBRMaterial,
  shadows: ShadowGenerator,
  diameter: number,
  x: number,
  y: number,
  z: number,
  cast: boolean,
) {
  const mesh = CreateSphere(name, { diameter, segments: 6 }, scene)
  return adopt(mesh, parent, material, shadows, x, y, z, cast)
}

function adopt(
  mesh: Mesh,
  parent: TransformNode,
  material: PBRMaterial,
  shadows: ShadowGenerator,
  x: number,
  y: number,
  z: number,
  cast: boolean,
) {
  mesh.parent = parent
  mesh.position.set(x, y, z)
  mesh.material = material
  mesh.renderingGroupId = 1
  mesh.isPickable = false
  if (cast) shadows.addShadowCaster(mesh)
  return mesh
}

function buildHorse(
  scene: Scene,
  parent: TransformNode,
  shadows: ShadowGenerator,
  palette: MaterialPalette,
  collision: CollisionSystem,
  sampler: TerrainSampler,
  spot: { id: string, x: number, z: number, yaw: number },
): Horse {
  const root = new TransformNode(spot.id, scene)
  root.parent = parent
  const y = collision.getWalkableHeightAt(spot.x, spot.z, sampler, 1)
  root.position.set(spot.x, y, spot.z)
  root.rotation.y = spot.yaw
  const hide = palette.horseHide()
  const dark = palette.horseDark()
  const leather = palette.leather()
  box(scene, `${spot.id} body`, root, hide, shadows, 1.45, 0.52, 0.42, 0, 1.18, 0, true)
  box(scene, `${spot.id} neck`, root, hide, shadows, 0.28, 0.48, 0.22, 0, 1.48, 0.48, true)
  const head = limb(scene, root, `${spot.id} poll`, 0, 1.72)
  head.position.z = 0.62
  box(scene, `${spot.id} head`, head, hide, shadows, 0.22, 0.22, 0.42, 0, 0, 0.12, true)
  box(scene, `${spot.id} muzzle`, head, dark, shadows, 0.14, 0.12, 0.18, 0, -0.06, 0.32, false)
  box(scene, `${spot.id} mane`, root, dark, shadows, 0.06, 0.36, 0.12, 0, 1.55, 0.38, false)
  box(scene, `${spot.id} tail`, root, dark, shadows, 0.06, 0.48, 0.06, 0, 1.05, -0.72, false)
  box(scene, `${spot.id} saddle`, root, leather, shadows, 0.36, 0.08, 0.32, 0, 1.46, -0.05, false)
  box(scene, `${spot.id} bridle`, head, leather, shadows, 0.16, 0.03, 0.2, 0, -0.02, 0.16, false)
  const legs = [-0.38, 0.38].flatMap((x) => [-0.42, 0.42].map((z) => {
    const hip = limb(scene, root, `${spot.id} hip ${x} ${z}`, x, 0.98)
    hip.position.z = z
    cylinder(scene, `${spot.id} leg ${x} ${z}`, hip, hide, shadows, 0.78, 0.09, 0.1, 0, -0.36, 0, true)
    box(scene, `${spot.id} hoof ${x} ${z}`, hip, dark, shadows, 0.1, 0.08, 0.12, 0, -0.76, 0.02, false)
    return hip
  }))
  cylinder(scene, `${spot.id} tether post`, root, palette.wood(), shadows, 1.5, 0.08, 0.1, 0.7, 0.75, 0.2, false)
  return { root, legs, head, x: spot.x, z: spot.z }
}
