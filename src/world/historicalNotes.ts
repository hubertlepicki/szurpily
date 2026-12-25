import { type Zone } from "./szurpilyLayout"

export interface HistoricalNote {
  zoneId: Zone["id"]
  title: string
  eraTag: string
  summary: string
  source: string
}

const eraTag = "c. 1270 AD"
const source = "Marcin Engel, Jaćwieskie ośrodki grodowe (2020); Tomasz Żebrowski; Peter of Dusburg, Chronicon terrae Prussiae (1326); Galician–Volhynian Chronicle."

const notes: Record<Zone["id"], HistoricalNote> = {
  targowisko_market: {
    zoneId: "targowisko_market",
    title: "Targowisko Market",
    eraTag,
    summary: "The southern market square was the trade floor of the Szurpiły complex: beaver and marten pelts, beeswax, Baltic amber, and weighed hack-silver changed hands here under a fragile truce with Mazovian and Ruthenian merchants. Wheel-thrown pottery, smithing, and craft stalls crowded the plaza inside the outer bank and palisade.",
    source,
  },
  podgrodzie_homesteads: {
    zoneId: "podgrodzie_homesteads",
    title: "Podgrodzie Homesteads",
    eraTag,
    summary: "Rows of small horizontal-log houses, about seven by six meters on fieldstone sills, stood with livestock yards, plank boardwalks, and split-rail fences. Barley, rye, cattle, and horses fed the suburb that climbed from the market toward the canal.",
    source,
  },
  noble_zagroda: {
    zoneId: "noble_zagroda",
    title: "Noble Zagroda",
    eraTag,
    summary: "A larger fenced homestead west of the market belonged to a leading household of the local włość. Elders here weighed the prosperity of the granaries, the assembly of the territory, and the cremation rites practiced beside Mosiężysko.",
    source,
  },
  canal_wooden_bridge: {
    zoneId: "canal_wooden_bridge",
    title: "Canal and Wooden Bridge",
    eraTag,
    summary: "A water-filled ditch, the Przekop, cut the isthmus between Kluczysko and Lake Szurpiły. Oak piles carried a timber trestle deck from the southern bridgehead up to the lower gate, the only dry crossing in the defensive line.",
    source,
  },
  lower_rampart_road: {
    zoneId: "lower_rampart_road",
    title: "Lower Rampart Road",
    eraTag,
    summary: "The lower rampart was a timber-crib wall packed with earth and fieldstone, with a stone-paved road along its inner face. Gatehouses on the south and southeast watched the bridge and the eastern approach.",
    source,
  },
  gora_zamkowa_hillfort: {
    zoneId: "gora_zamkowa_hillfort",
    title: "Góra Zamkowa Hillfort",
    eraTag,
    summary: "The oval upper bailey on Góra Zamkowa crowned the summit, with a taller northern wall and an asymmetric northeast gate. Log halls, a watch post, and the retinue of the stronghold looked west toward the Teutonic wars that would reach Yotvingia in the next decade.",
    source,
  },
  surrounding_lakes_forest: {
    zoneId: "surrounding_lakes_forest",
    title: "Surrounding Lakes and Forest",
    eraTag,
    summary: "Szurpiły, Kluczysko, Jegłówek, and Tchliczysko ring the hillfort with glacial water, while the forest supplied honey, wax, furs, and timber. In winter the frozen lakes became roads, and the chronicle tradition remembers raids launched from this wooded borderland.",
    source,
  },
}

export function getHistoricalNote(zoneId: Zone["id"]): HistoricalNote {
  return notes[zoneId]
}
