export interface SurfaceMaps {
  albedo: HTMLCanvasElement
  normal: HTMLCanvasElement
  roughness: HTMLCanvasElement
}

type RGB = readonly [number, number, number]

export interface PaintableSurface {
  readonly size: number
  fill(color: RGB, height: number, roughness: number): void
  shade(scale: number, amount: number, color: RGB, height: number, roughness: number): void
  disc(x: number, y: number, radius: number, color: RGB, height: number, roughness: number, cover: number): void
  stroke(x: number, y: number, length: number, angle: number, width: number, color: RGB, height: number, roughness: number): void
}

export interface SurfaceRecipe {
  id: string
  paint(surface: PaintableSurface, random: () => number): void
}

const recipes = new Map<string, SurfaceRecipe>()

export function registerSurface(recipe: SurfaceRecipe) {
  recipes.set(recipe.id, recipe)
}

export function createSurfaceMaps(id: string, size = 512): SurfaceMaps {
  const recipe = recipes.get(id)
  if (!recipe) throw new Error(`No surface recipe for ${id}`)
  const surface = new SurfaceCanvas(size)
  recipe.paint(surface, mulberry32(hashId(id)))
  return surface.toMaps()
}

export function createWaterNormalMap(size = 512) {
  const height = new Float32Array(size * size)
  for (let y = 0; y < size; y++) {
    const v = y / size
    for (let x = 0; x < size; x++) {
      const u = x / size
      height[y * size + x] =
        Math.sin((u * 4 + v * 7) * Math.PI * 2) * 0.16 +
        Math.sin((u * 9 - v * 5) * Math.PI * 2) * 0.12 +
        Math.sin((u * 17 + v * 13) * Math.PI * 2) * 0.08 +
        Math.sin((u * 29 - v * 23) * Math.PI * 2) * 0.05 +
        Math.sin((u * 47 + v * 31) * Math.PI * 2) * 0.03
    }
  }
  return normalsFromHeight(height, size, 1.4)
}

export interface TerrainTextureLibrary {
  meadow: SurfaceMaps
  woodland: SurfaceMaps
  packedEarth: SurfaceMaps
  moraine: SurfaceMaps
  waterNormal: HTMLCanvasElement
}

export function createTerrainTextureLibrary(size = 512): TerrainTextureLibrary {
  return {
    meadow: createSurfaceMaps("meadow", size),
    woodland: createSurfaceMaps("woodland", size),
    packedEarth: createSurfaceMaps("packed-earth", size),
    moraine: createSurfaceMaps("moraine", size),
    waterNormal: createWaterNormalMap(size),
  }
}

export interface SettlementTextureLibrary {
  logWall: SurfaceMaps
  thatch: SurfaceMaps
  shinglePlank: SurfaceMaps
  fieldstone: SurfaceMaps
  linen: SurfaceMaps
}

export function createSettlementTextureLibrary(size = 256): SettlementTextureLibrary {
  return {
    logWall: createSurfaceMaps("log-wall", size),
    thatch: createSurfaceMaps("thatch", size),
    shinglePlank: createSurfaceMaps("shingle-plank", size),
    fieldstone: createSurfaceMaps("fieldstone", size),
    linen: createSurfaceMaps("linen", size),
  }
}

export interface HillfortTextureLibrary {
  cobbleRoad: SurfaceMaps
  rampartEarth: SurfaceMaps
}

export function createHillfortTextureLibrary(size = 256): HillfortTextureLibrary {
  return {
    cobbleRoad: createSurfaceMaps("cobble-road", size),
    rampartEarth: createSurfaceMaps("rampart-earth", size),
  }
}

registerSurface({
  id: "meadow",
  paint(surface, random) {
    surface.fill([107, 145, 64], 0.48, 0.84)
    surface.shade(96, 0.55, [115, 145, 70], 0.1, 0)
    surface.shade(28, 0.35, [89, 122, 56], 0.14, 0.03)
    surface.shade(180, 0.5, [115, 145, 70], 0.2, 0.02)
    const count = Math.round(surface.size * 1.35)
    for (let i = 0; i < count; i++) {
      const x = random() * surface.size
      const y = random() * surface.size
      const angle = random() * Math.PI
      const tone = random()
      const color: RGB = tone > 0.72 ? [115, 145, 70] : tone > 0.35 ? [107, 145, 64] : [89, 122, 56]
      surface.stroke(x, y, 4 + random() * 7, angle, 0.85, color, 0.66 + random() * 0.22, 0.88)
    }
    for (let i = 0; i < surface.size * 0.12; i++) {
      const x = random() * surface.size
      const y = random() * surface.size
      for (let leaf = 0; leaf < 3; leaf++) {
        const angle = leaf * 2.1 + random()
        surface.disc(x + Math.cos(angle) * 3.2, y + Math.sin(angle) * 3.2, 2.1, [78, 140, 58], 0.62, 0.82, 0.9)
      }
      const flower: RGB = random() > 0.7 ? [230, 186, 190] : [236, 236, 224]
      surface.disc(x, y, 1.15, flower, 0.7, 0.7, 0.95)
    }
  },
})

registerSurface({
  id: "woodland",
  paint(surface, random) {
    surface.fill([58, 86, 48], 0.44, 0.9)
    surface.shade(70, 0.55, [46, 70, 40], 0.06, 0.02)
    surface.shade(18, 0.4, [78, 108, 58], 0.16, -0.02)
    for (let i = 0; i < surface.size * 0.4; i++) {
      const x = random() * surface.size
      const y = random() * surface.size
      const moss: RGB = random() > 0.5 ? [72, 108, 58] : [52, 82, 46]
      surface.disc(x, y, 3 + random() * 8, moss, 0.52 + random() * 0.22, 0.92, 0.55 + random() * 0.35)
    }
    for (let i = 0; i < surface.size * 0.5; i++) {
      const x = random() * surface.size
      const y = random() * surface.size
      surface.stroke(x, y, 6 + random() * 14, random() * Math.PI, 0.8, [62, 48, 32], 0.48, 0.88)
    }
    for (let i = 0; i < surface.size * 0.04; i++) {
      surface.disc(random() * surface.size, random() * surface.size, 1.4, [92, 78, 52], 0.66, 0.8, 0.8)
    }
  },
})

registerSurface({
  id: "packed-earth",
  paint(surface, random) {
    surface.fill([158, 132, 92], 0.46, 0.8)
    surface.shade(80, 0.45, [186, 158, 112], 0.07, -0.04)
    surface.shade(22, 0.35, [132, 108, 70], 0.1, 0.05)
    surface.shade(150, 0.4, [176, 148, 102], 0.12, 0.02)
    for (let i = 0; i < surface.size * 0.22; i++) {
      const x = random() * surface.size
      const y = random() * surface.size
      surface.stroke(x, y, 8 + random() * 16, random() * Math.PI, 1.1 + random() * 0.6, [132, 108, 70], 0.36, 0.84)
    }
    for (let i = 0; i < surface.size * 0.28; i++) {
      const pebble: RGB = random() > 0.6 ? [112, 96, 82] : [86, 70, 56]
      surface.disc(random() * surface.size, random() * surface.size, 0.8 + random() * 2.2, pebble, 0.64, 0.68, 0.85)
    }
  },
})

registerSurface({
  id: "log-wall",
  paint(surface, random) {
    surface.fill([110, 88, 62], 0.55, 0.78)
    const courses = 11
    const pitch = surface.size / courses
    for (let course = 0; course < courses; course++) {
      const y = course * pitch + pitch * 0.5
      const tone = random()
      const log: RGB = tone > 0.55 ? [110, 88, 62] : [92, 73, 52]
      surface.stroke(surface.size / 2, y, surface.size * 1.05, 0, pitch * 0.34, log, 0.72, 0.62)
      surface.stroke(surface.size / 2, y + pitch * 0.42, surface.size * 1.05, 0, pitch * 0.1, [184, 170, 142], 0.28, 0.92)
      surface.stroke(surface.size / 2, y + pitch * 0.46, surface.size * 1.05, 0, pitch * 0.04, [58, 48, 36], 0.18, 0.95)
      for (let knot = 0; knot < 3; knot++) {
        surface.disc(random() * surface.size, y + (random() - 0.5) * pitch * 0.3, 1.4 + random() * 2.2, [78, 54, 34], 0.8, 0.55, 0.8)
      }
    }
  },
})

registerSurface({
  id: "thatch",
  paint(surface, random) {
    surface.fill([164, 148, 106], 0.5, 0.92)
    surface.shade(36, 0.28, [123, 110, 76], 0.06, 0.02)
    const strands = Math.round(surface.size * 0.55)
    for (let i = 0; i < strands; i++) {
      const x = (i / strands) * surface.size
      const reed: RGB = random() > 0.55 ? [191, 178, 138] : [123, 110, 76]
      surface.stroke(x, surface.size / 2, surface.size * 1.05, Math.PI / 2 + (random() - 0.5) * 0.08, 0.7, reed, 0.74, 0.9)
    }
    for (let course = 8; course < surface.size; course += 18) {
      surface.stroke(surface.size / 2, course, surface.size, 0, 1.1, [123, 110, 76], 0.34, 0.82)
    }
  },
})

registerSurface({
  id: "shingle-plank",
  paint(surface, random) {
    surface.fill([124, 108, 86], 0.48, 0.74)
    const courses = 8
    const pitch = surface.size / courses
    for (let course = 0; course < courses; course++) {
      const y = course * pitch
      const offset = course % 2 === 0 ? 0 : pitch * 0.7
      for (let x = -pitch; x < surface.size + pitch; x += pitch * 1.4) {
        const plank: RGB = random() > 0.5 ? [124, 108, 86] : [102, 88, 69]
        surface.stroke(x + offset, y + pitch * 0.45, pitch * 1.15, Math.PI / 2, pitch * 0.55, plank, 0.7, 0.58)
        surface.stroke(x + offset + pitch * 0.62, y + pitch * 0.45, pitch * 1.15, Math.PI / 2, 0.8, [48, 34, 24], 0.22, 0.86)
      }
    }
  },
})

registerSurface({
  id: "fieldstone",
  paint(surface, random) {
    surface.fill([92, 88, 80], 0.4, 0.7)
    surface.shade(24, 0.3, [74, 70, 64], 0.06, 0.04)
    for (let i = 0; i < surface.size * 0.22; i++) {
      const x = random() * surface.size
      const y = random() * surface.size
      const radius = 6 + random() * 16
      const stone: RGB = random() > 0.6 ? [128, 122, 112] : random() > 0.3 ? [78, 76, 72] : [150, 142, 130]
      surface.disc(x, y, radius, stone, 0.78, 0.48, 0.94)
      surface.disc(x - radius * 0.22, y - radius * 0.28, radius * 0.35, [176, 170, 160], 0.9, 0.36, 0.4)
      surface.stroke(x, y + radius * 0.8, radius * 1.6, random() * Math.PI, 1.3, [58, 54, 48], 0.24, 0.8)
    }
  },
})

registerSurface({
  id: "linen",
  paint(surface, random) {
    surface.fill([214, 198, 170], 0.5, 0.82)
    const warp = 18
    for (let i = 0; i < warp; i++) {
      const x = (i + 0.5) * surface.size / warp
      surface.stroke(x, surface.size / 2, surface.size, Math.PI / 2, 1.15, [186, 166, 136], 0.62, 0.74)
    }
    const weft = 18
    for (let i = 0; i < weft; i++) {
      const y = (i + 0.5) * surface.size / weft
      surface.stroke(surface.size / 2, y, surface.size, 0, 1.15, [228, 214, 188], 0.66, 0.7)
    }
    for (let i = 0; i < surface.size * 0.08; i++) {
      surface.disc(random() * surface.size, random() * surface.size, 0.8, [160, 140, 112], 0.4, 0.9, 0.35)
    }
  },
})

registerSurface({
  id: "cobble-road",
  paint(surface, random) {
    surface.fill([168, 160, 146], 0.42, 0.78)
    const cols = 9
    const rows = 14
    for (let row = 0; row < rows; row++) {
      const y = ((row + 0.5) / rows) * surface.size
      const shift = row % 2 === 0 ? 0 : surface.size / cols / 2
      for (let col = 0; col < cols; col++) {
        const x = ((col + 0.5) / cols) * surface.size + shift
        const tone = random()
        const stone: RGB = tone > 0.66 ? [176, 168, 154] : tone > 0.33 ? [148, 140, 122] : [132, 124, 110]
        surface.disc(x, y, surface.size / cols * 0.42, stone, 0.74, 0.55, 0.96)
        surface.disc(x - 2, y - 2, surface.size / cols * 0.16, [196, 188, 174], 0.9, 0.4, 0.35)
      }
    }
    for (let i = 0; i < surface.size * 0.08; i++) {
      surface.stroke(random() * surface.size, random() * surface.size, 10 + random() * 18, random() * Math.PI, 1.2, [112, 104, 92], 0.28, 0.86)
    }
  },
})

registerSurface({
  id: "rampart-earth",
  paint(surface, random) {
    surface.fill([154, 140, 112], 0.46, 0.86)
    surface.shade(40, 0.35, [132, 118, 92], 0.08, 0.04)
    const courses = 8
    const pitch = surface.size / courses
    for (let course = 0; course < courses; course++) {
      const y = course * pitch + pitch * 0.5
      const timber: RGB = random() > 0.5 ? [128, 108, 78] : [112, 94, 68]
      surface.stroke(surface.size / 2, y - pitch * 0.28, surface.size * 1.05, 0, pitch * 0.16, timber, 0.7, 0.64)
      surface.stroke(surface.size / 2, y + pitch * 0.28, surface.size * 1.05, 0, pitch * 0.16, timber, 0.66, 0.66)
      for (let stone = 0; stone < 5; stone++) {
        const x = random() * surface.size
        const rock: RGB = random() > 0.5 ? [168, 160, 146] : [138, 130, 116]
        surface.disc(x, y, 4 + random() * 7, rock, 0.78, 0.5, 0.9)
      }
    }
  },
})

registerSurface({
  id: "moraine",
  paint(surface, random) {
    surface.fill([124, 115, 90], 0.42, 0.72)
    surface.shade(64, 0.4, [108, 98, 74], 0.08, 0.04)
    surface.shade(16, 0.28, [150, 138, 108], 0.06, -0.05)
    surface.shade(140, 0.35, [140, 128, 100], 0.14, 0.03)
    for (let i = 0; i < surface.size * 0.16; i++) {
      const x = random() * surface.size
      const y = random() * surface.size
      const radius = 3 + random() * 11
      const stone: RGB = random() > 0.55 ? [92, 88, 82] : random() > 0.3 ? [140, 132, 120] : [74, 70, 66]
      surface.disc(x, y, radius, stone, 0.72 + random() * 0.22, 0.52 + random() * 0.15, 0.92)
      surface.disc(x - radius * 0.2, y - radius * 0.25, radius * 0.45, [168, 160, 148], 0.88, 0.42, 0.35)
    }
    for (let i = 0; i < surface.size * 0.08; i++) {
      surface.disc(random() * surface.size, random() * surface.size, 2 + random() * 5, [96, 112, 72], 0.5, 0.8, 0.4)
    }
    for (let i = 0; i < surface.size * 0.1; i++) {
      surface.disc(random() * surface.size, random() * surface.size, 2 + random() * 5, [140, 108, 74], 0.44, 0.8, 0.45)
    }
  },
})

function hashId(id: string) {
  let hash = 2166136261
  for (let i = 0; i < id.length; i++) hash = Math.imul(hash ^ id.charCodeAt(i), 16777619)
  return hash >>> 0
}

function mulberry32(seed: number) {
  let state = seed >>> 0
  return () => {
    state = (state + 0x6d2b79f5) >>> 0
    let t = Math.imul(state ^ (state >>> 15), 1 | state)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
}

function wrap(value: number, size: number) {
  const mod = value % size
  return mod < 0 ? mod + size : mod
}

function periodicNoise(period: number, seed: number) {
  const span = Math.max(2, period)
  const random = mulberry32(seed)
  const lattice = new Float32Array(span * span)
  for (let i = 0; i < lattice.length; i++) lattice[i] = random()
  const at = (x: number, y: number) => lattice[wrap(y, span) * span + wrap(x, span)]
  return (x: number, y: number, size: number) => {
    const gx = (x / size) * span
    const gy = (y / size) * span
    const x0 = Math.floor(gx)
    const y0 = Math.floor(gy)
    const tx = gx - x0
    const ty = gy - y0
    const sx = tx * tx * (3 - 2 * tx)
    const sy = ty * ty * (3 - 2 * ty)
    const a = at(x0, y0)
    const b = at(x0 + 1, y0)
    const c = at(x0, y0 + 1)
    const d = at(x0 + 1, y0 + 1)
    return a * (1 - sx) * (1 - sy) + b * sx * (1 - sy) + c * (1 - sx) * sy + d * sx * sy
  }
}

class SurfaceCanvas implements PaintableSurface {
  readonly size: number
  private readonly albedo: ImageData
  private readonly height: Float32Array
  private readonly roughness: Float32Array
  private noiseSeed = 1

  constructor(size: number) {
    this.size = size
    const canvas = document.createElement("canvas")
    this.albedo = canvas.getContext("2d")!.createImageData(size, size)
    this.height = new Float32Array(size * size)
    this.roughness = new Float32Array(size * size)
  }

  fill(color: RGB, height: number, roughness: number) {
    const { data } = this.albedo
    for (let i = 0, p = 0; i < data.length; i += 4, p++) {
      data[i] = color[0]
      data[i + 1] = color[1]
      data[i + 2] = color[2]
      data[i + 3] = 255
      this.height[p] = height
      this.roughness[p] = roughness
    }
  }

  shade(scale: number, amount: number, color: RGB, height: number, roughness: number) {
    const period = Math.max(2, Math.round(this.size / scale))
    const noise = periodicNoise(period, this.noiseSeed++ * 97 + scale)
    for (let y = 0; y < this.size; y++) {
      for (let x = 0; x < this.size; x++) {
        const n = noise(x, y, this.size)
        this.blend(x, y, color, this.height[y * this.size + x] + height * (n - 0.5), this.roughness[y * this.size + x] + roughness * (n - 0.5), (n - 0.35) * amount)
      }
    }
  }

  disc(x: number, y: number, radius: number, color: RGB, height: number, roughness: number, cover: number) {
    const reach = Math.ceil(radius)
    for (let oy = -reach; oy <= reach; oy++) {
      for (let ox = -reach; ox <= reach; ox++) {
        const falloff = 1 - Math.hypot(ox, oy) / radius
        if (falloff <= 0) continue
        this.blend(x + ox, y + oy, color, height, roughness, cover * falloff * falloff)
      }
    }
  }

  stroke(x: number, y: number, length: number, angle: number, width: number, color: RGB, height: number, roughness: number) {
    const steps = Math.max(2, Math.ceil(length))
    for (let step = 0; step <= steps; step++) {
      const t = step / steps - 0.5
      this.disc(x + Math.cos(angle) * t * length, y + Math.sin(angle) * t * length, width, color, height, roughness, 0.75)
    }
  }

  toMaps(): SurfaceMaps {
    return {
      albedo: this.canvasFrom(this.albedo),
      normal: normalsFromHeight(this.height, this.size, 8),
      roughness: this.roughnessCanvas(),
    }
  }

  private blend(x: number, y: number, color: RGB, height: number, roughness: number, amount: number) {
    const px = wrap(Math.round(x), this.size)
    const py = wrap(Math.round(y), this.size)
    const pixel = py * this.size + px
    const weight = Math.min(1, Math.max(0, amount))
    const keep = 1 - weight
    const index = pixel * 4
    const { data } = this.albedo
    data[index] = data[index] * keep + color[0] * weight
    data[index + 1] = data[index + 1] * keep + color[1] * weight
    data[index + 2] = data[index + 2] * keep + color[2] * weight
    this.height[pixel] = this.height[pixel] * keep + height * weight
    this.roughness[pixel] = Math.min(1, Math.max(0, this.roughness[pixel] * keep + roughness * weight))
  }

  private canvasFrom(image: ImageData) {
    const canvas = document.createElement("canvas")
    canvas.width = this.size
    canvas.height = this.size
    const context = canvas.getContext("2d")!
    const copy = context.createImageData(this.size, this.size)
    copy.data.set(image.data)
    context.putImageData(copy, 0, 0)
    return canvas
  }

  private roughnessCanvas() {
    const canvas = document.createElement("canvas")
    canvas.width = this.size
    canvas.height = this.size
    const context = canvas.getContext("2d")!
    const pixels = context.createImageData(this.size, this.size)
    for (let i = 0; i < this.roughness.length; i++) {
      const value = Math.round(Math.min(1, Math.max(0, this.roughness[i])) * 255)
      const index = i * 4
      pixels.data[index] = value
      pixels.data[index + 1] = value
      pixels.data[index + 2] = value
      pixels.data[index + 3] = 255
    }
    context.putImageData(pixels, 0, 0)
    return canvas
  }
}

function normalsFromHeight(height: Float32Array, size: number, strength: number) {
  const canvas = document.createElement("canvas")
  canvas.width = size
  canvas.height = size
  const context = canvas.getContext("2d")!
  const image = context.createImageData(size, size)
  const sample = (x: number, y: number) => height[wrap(y, size) * size + wrap(x, size)]
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const dx = (sample(x + 1, y) - sample(x - 1, y)) * strength
      const dy = (sample(x, y + 1) - sample(x, y - 1)) * strength
      const inverse = 1 / Math.hypot(dx, dy, 1)
      const index = (y * size + x) * 4
      image.data[index] = (-dx * inverse * 0.5 + 0.5) * 255
      image.data[index + 1] = (-dy * inverse * 0.5 + 0.5) * 255
      image.data[index + 2] = (inverse * 0.5 + 0.5) * 255
      image.data[index + 3] = 255
    }
  }
  context.putImageData(image, 0, 0)
  return canvas
}
