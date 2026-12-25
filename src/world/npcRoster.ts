import { type Point } from "./szurpilyLayout"

export type NpcCulture = "yotvingian" | "mazovian" | "ruthenian"
export type NpcCategory = "trader" | "merchant" | "craftsman" | "captive" | "elder" | "warrior" | "villager"
export type NpcRoutine = "trade" | "smith" | "carry" | "patrol" | "guard" | "converse" | "stroll"
export type NpcHeadwear = "wool-cap" | "braids" | "fur-cap" | "tall-fur-hat" | "headscarf" | "bare" | "spangenhelm"
export type NpcWeapon = "spear" | "axe" | "hammer" | "none"
export type NpcCarry = "bucket" | "firewood" | "none"

export interface NpcAppearance {
  skin: string
  tunic: string
  cloak?: string
  headwear: NpcHeadwear
  feminine: boolean
  beard: boolean
  mail: boolean
  weapon: NpcWeapon
  shield: boolean
  carry: NpcCarry
  brooch: boolean
  torc: boolean
  apron: boolean
}

export interface NpcDefinition {
  id: string
  name: string
  role: string
  culture: NpcCulture
  category: NpcCategory
  routine: NpcRoutine
  spawn: Point
  waypoints: Point[]
  facingYaw: number
  interactable: boolean
  appearance: NpcAppearance
}

const skin = {
  fair: "#c49a78",
  warm: "#b68462",
  deep: "#8d5a3c",
} as const

function look(from: Point, to: Point) {
  return Math.atan2(to.x - from.x, to.z - from.z)
}

function person(
  id: string,
  name: string,
  role: string,
  culture: NpcCulture,
  category: NpcCategory,
  routine: NpcRoutine,
  spawn: Point,
  waypoints: Point[],
  facingYaw: number,
  interactable: boolean,
  appearance: NpcAppearance,
): NpcDefinition {
  return { id, name, role, culture, category, routine, spawn, waypoints, facingYaw, interactable, appearance }
}

function yotvingian(tunic: string, headwear: NpcHeadwear, extras: Partial<NpcAppearance> = {}): NpcAppearance {
  return {
    skin: skin.warm, tunic, headwear, feminine: false, beard: headwear !== "braids",
    mail: false, weapon: "none", shield: false, carry: "none", brooch: true, torc: false, apron: false,
    ...extras,
  }
}

const market = { x: -104, z: -13 }

export const npcRoster: readonly NpcDefinition[] = [
  person("tautvydas", "Tautvydas", "Yotvingian Fur & Beeswax Trader", "yotvingian", "trader", "trade",
    { x: -99, z: -8 }, [{ x: -99, z: -8 }], look({ x: -99, z: -8 }, market), true,
    yotvingian("#6e5340", "wool-cap", { cloak: "#5c4034", beard: true })),
  person("msciwoj", "Mściwój of Płock", "Mazovian Merchant", "mazovian", "merchant", "converse",
    { x: -109, z: -11 }, [{ x: -109, z: -11 }], look({ x: -109, z: -11 }, { x: -99, z: -8 }), true,
    { skin: skin.fair, tunic: "#8a7048", cloak: "#2f6a45", headwear: "fur-cap", feminine: false, beard: true, mail: false, weapon: "none", shield: false, carry: "none", brooch: false, torc: false, apron: false }),
  person("danylo", "Danylo of Brest", "Ruthenian Merchant", "ruthenian", "merchant", "converse",
    { x: -96, z: -15 }, [{ x: -96, z: -15 }], look({ x: -96, z: -15 }, market), true,
    { skin: skin.warm, tunic: "#6a2438", cloak: "#2c3a6e", headwear: "tall-fur-hat", feminine: false, beard: true, mail: false, weapon: "none", shield: false, carry: "none", brooch: false, torc: false, apron: false }),
  person("gintaras", "Gintaras", "Yotvingian Blacksmith", "yotvingian", "craftsman", "smith",
    { x: -88, z: -2 }, [{ x: -88, z: -2 }], look({ x: -88, z: -2 }, { x: -84, z: 4 }), true,
    yotvingian("#6a5844", "wool-cap", { apron: true, weapon: "hammer", beard: true })),
  person("dobrawa", "Dobrawa", "Mazovian Captive Laborer", "mazovian", "captive", "carry",
    { x: -118, z: -68 }, [{ x: -118, z: -68 }, { x: -110, z: -60 }, { x: -126, z: -88 }], look({ x: -118, z: -68 }, { x: -110, z: -60 }), true,
    { skin: skin.fair, tunic: "#c8b89a", headwear: "headscarf", feminine: true, beard: false, mail: false, weapon: "none", shield: false, carry: "bucket", brooch: false, torc: false, apron: false }),
  person("vykintas", "Vykintas the Elder", "Podgrodzie Noble Homestead Head", "yotvingian", "elder", "converse",
    { x: -152, z: -28 }, [{ x: -152, z: -28 }], look({ x: -152, z: -28 }, { x: -162, z: -28 }), true,
    yotvingian("#4a4038", "fur-cap", { cloak: "#3d342c", torc: true, beard: true })),
  person("kestutis", "Kęstutis", "Bridge & Lower Gate Sentry", "yotvingian", "warrior", "guard",
    { x: -30, z: 106 }, [{ x: -30, z: 106 }], look({ x: -30, z: 106 }, { x: -54, z: 78 }), true,
    yotvingian("#5c4a38", "wool-cap", { weapon: "spear", shield: true, beard: true })),
  person("skirgaila", "Skirgaila", "Hillfort Retinue Warrior", "yotvingian", "warrior", "patrol",
    { x: 24, z: 224 }, [{ x: 24, z: 224 }, { x: 30, z: 230 }, { x: 28, z: 236 }], look({ x: 24, z: 224 }, { x: -40, z: 180 }), true,
    yotvingian("#4e463c", "spangenhelm", { cloak: "#6a2a2a", mail: true, weapon: "spear", shield: true, beard: true, brooch: true })),

  person("audra", "Audra", "Baltic pelt trader", "yotvingian", "trader", "trade",
    { x: -101, z: -4 }, [{ x: -101, z: -4 }], look({ x: -101, z: -4 }, market), false,
    yotvingian("#7a5a40", "braids", { feminine: true, beard: false, cloak: "#5a4638" })),
  person("przybor", "Przybor", "Mazovian cloth merchant", "mazovian", "merchant", "converse",
    { x: -110, z: -22 }, [{ x: -110, z: -22 }], look({ x: -110, z: -22 }, market), false,
    { skin: skin.fair, tunic: "#c4a05a", cloak: "#c47a28", headwear: "fur-cap", feminine: false, beard: false, mail: false, weapon: "none", shield: false, carry: "none", brooch: false, torc: false, apron: false }),
  person("yaroslav", "Yaroslav", "Ruthenian amber trader", "ruthenian", "trader", "trade",
    { x: -94, z: -20 }, [{ x: -94, z: -20 }], look({ x: -94, z: -20 }, market), false,
    { skin: skin.deep, tunic: "#24386a", cloak: "#7a2848", headwear: "tall-fur-hat", feminine: false, beard: true, mail: false, weapon: "none", shield: false, carry: "none", brooch: false, torc: false, apron: false }),
  person("ausra", "Aušra", "Yotvingian potter", "yotvingian", "craftsman", "stroll",
    { x: -86, z: -12 }, [{ x: -86, z: -12 }, { x: -86, z: -18 }, { x: -80, z: -14 }], look({ x: -86, z: -12 }, { x: -92, z: -8 }), false,
    yotvingian("#8a6848", "braids", { feminine: true, beard: false, apron: true })),
  person("jona", "Jona", "Market shopper", "yotvingian", "villager", "stroll",
    { x: -100, z: -20 }, [{ x: -100, z: -20 }, { x: -104, z: -18 }, { x: -98, z: -16 }], look({ x: -100, z: -20 }, market), false,
    yotvingian("#6e7a58", "wool-cap", { beard: false })),
  person("milosz", "Miłosz", "Mazovian shopper", "mazovian", "villager", "stroll",
    { x: -108, z: -6 }, [{ x: -108, z: -6 }, { x: -112, z: -8 }, { x: -106, z: -10 }], look({ x: -108, z: -6 }, { x: -105, z: -2 }), false,
    { skin: skin.fair, tunic: "#7a6848", headwear: "wool-cap", feminine: false, beard: false, mail: false, weapon: "none", shield: false, carry: "none", brooch: false, torc: false, apron: false }),

  person("zosie", "Zosie", "Podgrodzie villager", "yotvingian", "villager", "stroll",
    { x: -140, z: -60 }, [{ x: -140, z: -60 }, { x: -136, z: -56 }, { x: -144, z: -64 }], look({ x: -140, z: -60 }, { x: -127, z: -78 }), false,
    yotvingian("#8d6a48", "braids", { feminine: true, beard: false })),
  person("aldonija", "Aldonija", "Podgrodzie villager", "yotvingian", "villager", "converse",
    { x: -130, z: -40 }, [{ x: -130, z: -40 }], look({ x: -130, z: -40 }, { x: -140, z: -60 }), false,
    yotvingian("#5e6a48", "wool-cap", { beard: true })),
  person("bronek", "Bronek", "Captive wood carrier", "mazovian", "captive", "carry",
    { x: -122, z: -100 }, [{ x: -122, z: -100 }, { x: -116, z: -108 }, { x: -128, z: -92 }], look({ x: -122, z: -100 }, { x: -116, z: -108 }), false,
    { skin: skin.fair, tunic: "#b4a488", headwear: "bare", feminine: false, beard: false, mail: false, weapon: "none", shield: false, carry: "firewood", brooch: false, torc: false, apron: false }),
  person("hanna", "Hanna", "Captive water carrier", "ruthenian", "captive", "carry",
    { x: -136, z: -78 }, [{ x: -136, z: -78 }, { x: -128, z: -76 }, { x: -140, z: -84 }], look({ x: -136, z: -78 }, { x: -128, z: -76 }), false,
    { skin: skin.warm, tunic: "#c2b49a", headwear: "headscarf", feminine: true, beard: false, mail: false, weapon: "none", shield: false, carry: "bucket", brooch: false, torc: false, apron: false }),

  person("erdvilas", "Erdvilas", "Lower gate sentry", "yotvingian", "warrior", "guard",
    { x: -20, z: 118 }, [{ x: -20, z: 118 }], look({ x: -20, z: 118 }, { x: -30, z: 106 }), false,
    yotvingian("#5a4634", "wool-cap", { weapon: "spear", shield: true })),
  person("minigaila", "Minigaila", "Rampart road sentry", "yotvingian", "warrior", "patrol",
    { x: -28, z: 128 }, [{ x: -28, z: 128 }, { x: -8, z: 150 }, { x: 8, z: 140 }], look({ x: -28, z: 128 }, { x: 8, z: 140 }), false,
    yotvingian("#4a4034", "wool-cap", { weapon: "axe", shield: true })),

  person("sirputis", "Sirputis", "Watchtower sentry", "yotvingian", "warrior", "guard",
    { x: 18, z: 228 }, [{ x: 18, z: 228 }], look({ x: 18, z: 228 }, { x: 14, z: 232 }), false,
    yotvingian("#464038", "spangenhelm", { mail: true, weapon: "spear", shield: true, cloak: "#3a332c" })),
  person("treniotas", "Treniota", "Majdan patrol", "yotvingian", "warrior", "patrol",
    { x: 12, z: 220 }, [{ x: 12, z: 220 }, { x: 8, z: 226 }, { x: 6, z: 234 }], look({ x: 12, z: 220 }, { x: 24, z: 224 }), false,
    yotvingian("#504638", "spangenhelm", { mail: true, weapon: "spear", shield: true })),
  person("barde", "Barde", "Hall sentry", "yotvingian", "warrior", "guard",
    { x: 32, z: 220 }, [{ x: 32, z: 220 }], look({ x: 32, z: 220 }, { x: 40, z: 214 }), false,
    yotvingian("#463c34", "spangenhelm", { mail: true, weapon: "axe", shield: true, cloak: "#5a3030" })),
  person("linge", "Lingė", "Summit sentry", "yotvingian", "warrior", "patrol",
    { x: 30, z: 230 }, [{ x: 30, z: 230 }, { x: 16, z: 240 }, { x: 28, z: 236 }], 0.4, false,
    yotvingian("#4c4438", "spangenhelm", { mail: true, weapon: "spear", shield: true })),
]
