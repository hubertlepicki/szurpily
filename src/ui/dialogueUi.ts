import { type ExplorationController } from "../player/explorationController"
import { getAmbientBark, getDialogueTree, type DialogueNode } from "../world/dialogueData"
import { type NpcSnapshot, type SzurpilyNpcSystem } from "../world/npcSystem"

const talkReach = 8
const barkCooldown = 18
const barkVisibleFor = 4

const placeById: Record<string, string> = {
  tautvydas: "Szurpiły",
  msciwoj: "Płock",
  danylo: "Brest",
  gintaras: "Szurpiły",
  dobrawa: "Mazovia",
  vykintas: "Podgrodzie",
  kestutis: "Lower Gate",
  skirgaila: "Góra Zamkowa",
}

export interface DialogueUi {
  updateProximity(npc: NpcSnapshot | null, exploring: boolean): void
  updateAmbient(npcs: readonly NpcSnapshot[], x: number, z: number, exploring: boolean, dt: number): void
  isOpen(): boolean
  activeNpcId(): string | null
  isClosingNode(): boolean
  open(npc: NpcSnapshot, playerX: number, playerZ: number): void
  close(): void
  choose(index: number): void
}

export function createDialogueUi(exploration: ExplorationController, npcSystem: SzurpilyNpcSystem): DialogueUi {
  const prompt = document.querySelector<HTMLElement>("#talkPrompt")!
  const bark = document.querySelector<HTMLElement>("#ambientBark")!
  const panel = document.querySelector<HTMLElement>("#dialoguePanel")!
  const name = document.querySelector<HTMLElement>("#dialogueName")!
  const badge = document.querySelector<HTMLElement>("#dialogueBadge")!
  const line = document.querySelector<HTMLElement>("#dialogueLine")!
  const choices = document.querySelector<HTMLElement>("#dialogueChoices")!
  const closeButton = document.querySelector<HTMLButtonElement>("#dialogueClose")!

  let speaker: NpcSnapshot | null = null
  let nodeId = ""
  let node: DialogueNode | null = null
  let barkLeft = 0
  let primed = false
  const inside = new Set<string>()
  const quietUntil = new Map<string, number>()

  closeButton.addEventListener("click", () => ui.close())

  const ui: DialogueUi = {
    updateProximity(npc, exploring) {
      const show = exploring && !speaker && npc !== null
      prompt.hidden = !show
      if (!show || !npc) return
      prompt.textContent = `Press E — Speak with ${npc.name} · ${npc.role}`
    },
    updateAmbient(npcs, x, z, exploring, dt) {
      const step = Number.isFinite(dt) ? Math.min(Math.max(dt, 0), 0.1) : 0
      for (const [id, remaining] of quietUntil) quietUntil.set(id, remaining - step)
      if (barkLeft > 0) {
        barkLeft -= step
        if (barkLeft <= 0) bark.hidden = true
      }
      if (!primed) {
        primed = true
        for (const npc of npcs) {
          if (Math.hypot(npc.x - x, npc.z - z) <= talkReach) inside.add(npc.id)
        }
        return
      }
      if (!exploring || speaker) return
      for (const npc of npcs) {
        const near = Math.hypot(npc.x - x, npc.z - z) <= talkReach
        if (!near) {
          inside.delete(npc.id)
          continue
        }
        if (inside.has(npc.id)) continue
        inside.add(npc.id)
        if ((quietUntil.get(npc.id) ?? 0) > 0) continue
        quietUntil.set(npc.id, barkCooldown)
        const index = Math.floor(Math.random() * 3)
        bark.textContent = `${npc.name}: “${getAmbientBark(npc.id, npc.category, npc.culture, index)}”`
        bark.hidden = false
        barkLeft = barkVisibleFor
      }
    },
    isOpen: () => speaker !== null,
    activeNpcId: () => speaker?.id ?? null,
    isClosingNode() {
      return !!node && node.choices.length > 0 && node.choices.every((choice) => choice.nextId === null)
    },
    open(npc, playerX, playerZ) {
      const tree = getDialogueTree(npc.id)
      if (!tree) return
      speaker = npc
      nodeId = tree.start
      showNode()
      prompt.hidden = true
      bark.hidden = true
      barkLeft = 0
      document.exitPointerLock?.()
      exploration.setPaused(true)
      npcSystem.setTalkingNpc(npc.id, playerX, playerZ)
    },
    close() {
      if (!speaker) return
      speaker = null
      node = null
      nodeId = ""
      panel.hidden = true
      choices.replaceChildren()
      npcSystem.setTalkingNpc(null)
      exploration.setPaused(false)
    },
    choose(index) {
      if (!speaker || !node) return
      const choice = node.choices[index]
      if (!choice) return
      if (choice.nextId === null) {
        ui.close()
        return
      }
      nodeId = choice.nextId
      showNode()
    },
  }

  return ui

  function showNode() {
    if (!speaker) return
    const tree = getDialogueTree(speaker.id)
    const next = tree?.nodes[nodeId]
    if (!tree || !next) {
      ui.close()
      return
    }
    node = next
    name.textContent = speaker.name
    const place = placeById[speaker.id]
    badge.textContent = place ? `${speaker.role} · ${place}` : speaker.role
    line.textContent = next.line
    choices.replaceChildren(...next.choices.map((choice, index) => {
      const button = document.createElement("button")
      button.type = "button"
      button.className = "dialogue-choice"
      button.textContent = `${index + 1}  ${choice.label}`
      button.addEventListener("click", () => ui.choose(index))
      return button
    }))
    panel.hidden = false
  }
}
