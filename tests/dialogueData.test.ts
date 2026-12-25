import { describe, expect, it } from "vitest"
import { getAmbientBark, getDialogueTree } from "../src/world/dialogueData"
import { npcRoster, type NpcCategory } from "../src/world/npcRoster"

const namedIds = [
  "tautvydas",
  "msciwoj",
  "danylo",
  "gintaras",
  "dobrawa",
  "vykintas",
  "kestutis",
  "skirgaila",
] as const

const categories: NpcCategory[] = ["trader", "merchant", "craftsman", "captive", "elder", "warrior", "villager"]

function reachableIds(start: string, nodes: Record<string, { choices: { nextId: string | null }[] }>) {
  const seen = new Set<string>()
  const pending = [start]
  while (pending.length > 0) {
    const id = pending.pop()!
    if (seen.has(id)) continue
    seen.add(id)
    for (const choice of nodes[id].choices) {
      if (choice.nextId) pending.push(choice.nextId)
    }
  }
  return seen
}

describe("1270 dialogue trees", () => {
  it("gives every named speaker a start node, linked choices, a reachable tree, and a way to leave", () => {
    const interactable = npcRoster.filter((npc) => npc.interactable).map((npc) => npc.id)
    expect(interactable).toEqual(expect.arrayContaining([...namedIds]))
    expect(interactable).toHaveLength(namedIds.length)

    for (const id of namedIds) {
      const tree = getDialogueTree(id)
      expect(tree, id).toBeDefined()
      const start = tree!.nodes[tree!.start]
      expect(start, `${id} start`).toBeDefined()
      expect(start.line.trim().length, id).toBeGreaterThan(20)
      const ids = Object.keys(tree!.nodes)
      expect(ids.length, id).toBeGreaterThanOrEqual(3)
      expect(ids.length, id).toBeLessThanOrEqual(4)
      let exit = false
      for (const node of Object.values(tree!.nodes)) {
        expect(node.choices.length, id).toBeGreaterThanOrEqual(2)
        expect(node.choices.length, id).toBeLessThanOrEqual(3)
        for (const choice of node.choices) {
          expect(choice.label.trim().length, id).toBeGreaterThan(0)
          if (choice.nextId === null) exit = true
          else expect(ids, `${id} -> ${choice.nextId}`).toContain(choice.nextId)
        }
      }
      expect(exit, id).toBe(true)
      expect([...reachableIds(tree!.start, tree!.nodes)].sort()).toEqual([...ids].sort())
    }
  })
})

describe("overheard 1270 barks", () => {
  it("returns a spoken English line for every person on the ground", () => {
    for (const npc of npcRoster) {
      for (const index of [0, 1, 2]) {
        const line = getAmbientBark(npc.id, npc.category, npc.culture, index)
        expect(line.trim().length, npc.id).toBeGreaterThan(8)
        expect(line, npc.id).toMatch(/[A-Za-z]{3}/)
      }
    }
    for (const category of categories) {
      const line = getAmbientBark(`passer-${category}`, category, "yotvingian", 0)
      expect(line.trim().length, category).toBeGreaterThan(8)
    }
  })
})
