import { getHistoricalNote } from "../world/historicalNotes"
import { landmarks } from "../world/szurpilyLayout"
import { type TerrainSampler } from "../world/terrainSampler"

export interface ExplorationHud {
  setVisible(visible: boolean): void
  isHistoryOpen(): boolean
  setSoundMuted(muted: boolean): void
  update(pose: { x: number, z: number, yaw: number }): void
}

export interface HudActions {
  onToggleSound(): boolean
}

const cardinals = [
  { label: "N", deg: 0 },
  { label: "E", deg: 90 },
  { label: "S", deg: 180 },
  { label: "W", deg: 270 },
]

export function createExplorationHud(sampler: TerrainSampler, actions: HudActions): ExplorationHud {
  const root = document.querySelector<HTMLElement>("#exploreHud")!
  const zoneBadge = document.querySelector<HTMLElement>("#zoneBadge")!
  const drawer = document.querySelector<HTMLElement>("#historyDrawer")!
  const title = document.querySelector<HTMLElement>("#historyTitle")!
  const era = document.querySelector<HTMLElement>("#historyEra")!
  const summary = document.querySelector<HTMLElement>("#historySummary")!
  const source = document.querySelector<HTMLElement>("#historySource")!
  const toggle = document.querySelector<HTMLButtonElement>("#historyToggle")!
  const soundToggle = document.querySelector<HTMLButtonElement>("#soundToggle")!
  const track = document.querySelector<HTMLElement>("#compassTrack")!
  const ticks = cardinals.map(({ label, deg }) => {
    const tick = document.createElement("span")
    tick.className = "compass-tick"
    tick.textContent = label
    tick.dataset.deg = String(deg)
    track.append(tick)
    return tick
  })
  const hill = document.createElement("span")
  hill.className = "compass-hill"
  hill.title = "Góra Zamkowa"
  track.append(hill)

  let visible = false
  let historyOpen = false
  let zoneId = ""

  const hud: ExplorationHud = {
    setVisible(next) {
      visible = next
      root.hidden = !next
      if (!next) drawer.hidden = true
      else drawer.hidden = !historyOpen
    },
    isHistoryOpen: () => historyOpen,
    setSoundMuted(muted) {
      soundToggle.setAttribute("aria-pressed", String(!muted))
      soundToggle.textContent = muted ? "Muted (V)" : "Sound (V)"
    },
    update(pose) {
      const zone = sampler.getZoneAt(pose.x, pose.z)
      zoneBadge.textContent = zone.name
      if (zone.id !== zoneId) {
        zoneId = zone.id
        const note = getHistoricalNote(zone.id)
        title.textContent = note.title
        era.textContent = note.eraTag
        summary.textContent = note.summary
        source.textContent = note.source
      }
      const yawDeg = pose.yaw * 180 / Math.PI
      for (const tick of ticks) place(tick, wrapDegrees(Number(tick.dataset.deg) - yawDeg))
      const bearing = Math.atan2(landmarks.summit.x - pose.x, landmarks.summit.z - pose.z) * 180 / Math.PI
      place(hill, wrapDegrees(bearing - yawDeg))
    },
  }

  toggle.addEventListener("click", () => setHistory(!historyOpen))
  soundToggle.addEventListener("click", () => hud.setSoundMuted(actions.onToggleSound()))
  window.addEventListener("keydown", (event) => {
    if (event.code !== "KeyH" || event.repeat || !visible) return
    const target = event.target
    if (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement || target instanceof HTMLSelectElement) return
    event.preventDefault()
    setHistory(!historyOpen)
  })
  hud.setVisible(false)
  return hud

  function setHistory(open: boolean) {
    historyOpen = open
    drawer.hidden = !visible || !open
    toggle.setAttribute("aria-expanded", String(open))
  }
}

function place(node: HTMLElement, degrees: number) {
  const shown = Math.max(-78, Math.min(78, degrees))
  node.style.transform = `translateX(${shown * 1.7}px)`
  node.classList.toggle("compass-edge", Math.abs(degrees) > 78)
}

function wrapDegrees(degrees: number) {
  return ((degrees + 540) % 360) - 180
}
