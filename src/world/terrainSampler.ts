import { getCanalDepthOffsetAt as canalDepthOffset, getMorphedElevationAt as morphedElevation } from "./canalProfile"
import { classifyZone, lakes } from "./szurpilyLayout"

export interface TerrainMetadata {
  runtime_grid_size: number
  runtime_meters_per_cell: number
  world_size_m: number
  min_elev_m: number
  max_elev_m: number
  base_water_elev_m: number
  lakes: Record<keyof typeof lakes, { elev_m: number, world_y: number }>
}

// Shore cells average water and bank elevations in the 4 m raster.
const shoreToleranceMeters = 0.18
const clamp = (n: number, max: number) => Math.min(max, Math.max(0, n))
const lerp = (a: number, b: number, t: number) => a + (b - a) * t

export class TerrainSampler {
  private readonly size: number
  private readonly cell: number
  private readonly half: number
  private readonly scale: number
  private readonly water: Float64Array
  readonly stats: { gridSize: number, metersPerCell: number, minElevationMeters: number, maxElevationMeters: number }

  constructor(private readonly data: Uint16Array, private readonly meta: TerrainMetadata) {
    this.size = meta.runtime_grid_size
    this.cell = meta.runtime_meters_per_cell
    this.half = meta.world_size_m / 2
    if (!Number.isInteger(this.size) || this.size < 2 || data.length !== this.size ** 2 ||
        this.cell <= 0 || this.size * this.cell !== meta.world_size_m) {
      throw new Error("DEM dimensions do not match the runtime grid")
    }
    this.scale = (meta.max_elev_m - meta.min_elev_m) / 65535
    let min = 65535
    let max = 0
    for (const value of data) {
      min = Math.min(value, min)
      max = Math.max(value, max)
    }
    this.stats = {
      gridSize: this.size, metersPerCell: this.cell,
      minElevationMeters: this.decode(min), maxElevationMeters: this.decode(max),
    }
    this.water = new Float64Array(data.length).fill(NaN)
    this.mapLakes()
  }

  private decode(value: number) {
    return this.meta.min_elev_m + value * this.scale
  }

  // DEM values represent cell centers. Extend the outermost samples to the map edges.
  private grid(meters: number) {
    return clamp((meters + this.half) / this.cell - 0.5, this.size - 1)
  }

  getRealElevationMetersAt(x: number, z: number) {
    const col = this.grid(x)
    const row = this.grid(-z)
    const left = Math.floor(col)
    const right = Math.min(left + 1, this.size - 1)
    const top = Math.floor(row) * this.size
    const bottom = Math.min(Math.floor(row) + 1, this.size - 1) * this.size
    const north = lerp(this.data[top + left], this.data[top + right], col - left)
    const south = lerp(this.data[bottom + left], this.data[bottom + right], col - left)
    return this.decode(lerp(north, south, row % 1))
  }

  getElevationAt(x: number, z: number) {
    return this.getRealElevationMetersAt(x, z) - this.meta.base_water_elev_m
  }

  getCanalDepthOffsetAt(x: number, z: number, morphProgress: number) {
    return canalDepthOffset(x, z, morphProgress, this.getElevationAt(x, z))
  }

  getMorphedElevationAt(x: number, z: number, morphProgress: number) {
    return morphedElevation(this.getElevationAt(x, z), x, z, morphProgress)
  }

  /** Slope angle in radians, from zero (level) towards π/2 (vertical). */
  getSlopeAt(x: number, z: number) {
    const edge = this.half - this.cell / 2
    const bound = (v: number) => Math.max(-edge, Math.min(edge, v))
    x = bound(x)
    z = bound(z)
    const west = bound(x - this.cell)
    const east = bound(x + this.cell)
    const south = bound(z - this.cell)
    const north = bound(z + this.cell)
    const dx = (this.getElevationAt(east, z) - this.getElevationAt(west, z)) / (east - west)
    const dz = (this.getElevationAt(x, north) - this.getElevationAt(x, south)) / (north - south)
    return Math.atan(Math.hypot(dx, dz))
  }

  private mapLakes() {
    const queue = new Int32Array(this.data.length)
    for (const id of Object.keys(lakes) as (keyof typeof lakes)[]) {
      const level = this.meta.lakes[id]
      let tail = 0
      const visit = (i: number) => {
        if (Number.isNaN(this.water[i]) && this.decode(this.data[i]) <= level.elev_m + shoreToleranceMeters) {
          this.water[i] = level.world_y
          queue[tail++] = i
        }
      }
      for (const { x, z } of lakes[id].seeds) {
        if (Math.abs(x) <= this.half && Math.abs(z) <= this.half) {
          visit(Math.round(this.grid(-z)) * this.size + Math.round(this.grid(x)))
        }
      }
      for (let head = 0; head < tail; head++) {
        const i = queue[head]
        const col = i % this.size
        if (col > 0) visit(i - 1)
        if (col < this.size - 1) visit(i + 1)
        if (i >= this.size) visit(i - this.size)
        if (i < this.data.length - this.size) visit(i + this.size)
      }
    }
  }

  getWaterSurfaceAt(x: number, z: number): number | null {
    if (Math.abs(x) > this.half || Math.abs(z) > this.half) return null
    const level = this.water[Math.round(this.grid(-z)) * this.size + Math.round(this.grid(x))]
    return this.getElevationAt(x, z) <= level + shoreToleranceMeters ? level : null
  }

  getZoneAt(x: number, z: number) {
    return classifyZone(x, z, this.getWaterSurfaceAt(x, z) !== null)
  }
}
