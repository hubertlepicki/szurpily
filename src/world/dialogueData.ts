import { type NpcCategory, type NpcCulture } from "./npcRoster"

export interface DialogueChoice {
  label: string
  nextId: string | null
}

export interface DialogueNode {
  line: string
  choices: DialogueChoice[]
}

export interface DialogueTree {
  start: string
  nodes: Record<string, DialogueNode>
}

const trees: Record<string, DialogueTree> = {
  tautvydas: tree({
    start: {
      line: "Prime beaver and marten, friend — and beeswax cakes the colour of late honey. I weigh them against hack-silver. We mint no coins of our own.",
      choices: [
        { label: "Show me the pelts.", nextId: "pelts" },
        { label: "Who buys the wax?", nextId: "wax" },
        { label: "Another day.", nextId: null },
      ],
    },
    pelts: {
      line: "Winter beaver, thick through the guard hairs, and marten dark as wet pine. Mazovian buyers turn them over twice before the silver leaves their pouch.",
      choices: [
        { label: "And the wax cakes?", nextId: "wax" },
        { label: "Do the churches pay fairly?", nextId: "churches" },
        { label: "I will look again later.", nextId: null },
      ],
    },
    wax: {
      line: "Golden cakes, clean enough for altar candles. Christian churches take them gladly — the same churches that preach a crusade against Yotvingia.",
      choices: [
        { label: "They buy from the people they damn?", nextId: "churches" },
        { label: "Back to the furs.", nextId: "pelts" },
        { label: "Keep your silver and your wax.", nextId: null },
      ],
    },
    churches: {
      line: "They call us pagans on Sunday and send a factor on Monday. I take the silver. The forest still belongs to us, whatever their sermon says.",
      choices: [
        { label: "Weigh a cake for me.", nextId: "wax" },
        { label: "Trade is trade.", nextId: null },
      ],
    },
  }),
  msciwoj: tree({
    start: {
      line: "Mściwój of Płock. Salt, ironware, and wool dyed in madder — brought up under a truce that both sides pretend will last the season.",
      choices: [
        { label: "Is the road safe?", nextId: "truce" },
        { label: "What do you want from us?", nextId: "wants" },
        { label: "Safe journey home.", nextId: null },
      ],
    },
    truce: {
      line: "Safe enough while the nobles are counting harvest, not spears. One raid and my carts turn back at the border. I still come. The profit is real.",
      choices: [
        { label: "What are you buying?", nextId: "wants" },
        { label: "And if the truce breaks?", nextId: "risk" },
        { label: "I will not keep you.", nextId: null },
      ],
    },
    wants: {
      line: "Baltic pelts, and amber if any has come up from the coast. In return: salt for the meat, iron for your smith, and cloth your elders will actually wear.",
      choices: [
        { label: "You sound wary.", nextId: "risk" },
        { label: "Ask Tautvydas about the furs.", nextId: null },
      ],
    },
    risk: {
      line: "I sleep with the silver under my cloak. Your warriors know the forest paths better than my drivers. Eagerness and caution can share one purse.",
      choices: [
        { label: "Then trade while the truce holds.", nextId: "wants" },
        { label: "Go with care.", nextId: null },
      ],
    },
  }),
  danylo: tree({
    start: {
      line: "Danylo of Brest. I came north from Volhynia with glassware, spindle whorls, and news from Brest and Halych.",
      choices: [
        { label: "What winters do you mean?", nextId: "daniel" },
        { label: "What did you bring to sell?", nextId: "goods" },
        { label: "Another time.", nextId: null },
      ],
    },
    daniel: {
      line: "Prince Daniel's winter campaigns. I was a boy in Halych when the sleighs went out. We still trade with the people those armies marched against. Markets outlive princes.",
      choices: [
        { label: "And the news from home?", nextId: "news" },
        { label: "Show me the glass.", nextId: "goods" },
        { label: "That is enough of old wars.", nextId: null },
      ],
    },
    goods: {
      line: "Cups that ring if you flick them, and clay whorls for the women who spin here. I will take amber, wax, or weighed silver. Coin is scarce on both sides of the river.",
      choices: [
        { label: "Any word from Halych?", nextId: "news" },
        { label: "I have heard enough.", nextId: null },
      ],
    },
    news: {
      line: "Brest is crowded with merchants who would rather bargain than burn. Halych watches the Order in the west and the steppe in the east. Tell your elders the roads are open — for now.",
      choices: [
        { label: "Open enough for glassware.", nextId: "goods" },
        { label: "Carry that word to the stalls.", nextId: null },
      ],
    },
  }),
  gintaras: tree({
    start: {
      line: "Stand clear of the scale. Spearheads, bearded axes, and horse bits — I forge them by day and keep the coals alive at night. Skomand's riders will not wait on a cold hearth.",
      choices: [
        { label: "Skomand rides this year?", nextId: "skomand" },
        { label: "What are you finishing?", nextId: "work" },
        { label: "I will leave you the fire.", nextId: null },
      ],
    },
    skomand: {
      line: "About 1270 he led a raid into Chełmno Land, straight at the Teutonic Order. The warriors who rode west wanted edges that would not fold. I still hear the hammers in my sleep.",
      choices: [
        { label: "Will more ride west?", nextId: "west" },
        { label: "Show me the axe.", nextId: "work" },
        { label: "Keep your strength for the iron.", nextId: null },
      ],
    },
    work: {
      line: "A bearded axe for close work in the trees, a spearhead socketed so it will not spin off, and bits for horses that must turn fast on a frozen track.",
      choices: [
        { label: "Who carries them west?", nextId: "west" },
        { label: "Good iron. I will go.", nextId: null },
      ],
    },
    west: {
      line: "Men from this włość and the next. No king calls them — the nobles agree, and they ride. If the Order answers, the hill above us will need every socket I can finish.",
      choices: [
        { label: "Then finish the spearheads.", nextId: "work" },
        { label: "May the edge hold.", nextId: null },
      ],
    },
  }),
  dobrawa: tree({
    start: {
      line: "Speak softly. I am Dobrawa. They took me in a border raid years ago. I tend the granaries and the cattle pens, and I watch my words when armed men pass.",
      choices: [
        { label: "How were you taken?", nextId: "raid" },
        { label: "What work do they give you?", nextId: "work" },
        { label: "I will not keep you in the open.", nextId: null },
      ],
    },
    raid: {
      line: "A Mazovian hamlet, smoke at dawn, and a rope. I do not say the name of the man who led it. People who name raiders too loudly end up counting grain in the dark.",
      choices: [
        { label: "Do they treat you cruelly?", nextId: "careful" },
        { label: "The granaries, then.", nextId: "work" },
        { label: "I heard nothing.", nextId: null },
      ],
    },
    work: {
      line: "Barley and rye into the pits before the damp gets them. Cattle in the pens, water from the lake, and a count at dusk. The harvest is good. It is not mine.",
      choices: [
        { label: "You measure every sentence.", nextId: "careful" },
        { label: "Go back to the pens.", nextId: null },
      ],
    },
    careful: {
      line: "A Yotvingian with a spear hears more than he pretends. I am alive, and fed. That is the bargain. Do not ask me to call it kindness where they can hear.",
      choices: [
        { label: "Then I will ask nothing more.", nextId: null },
        { label: "Tell me only about the grain.", nextId: "work" },
      ],
    },
  }),
  vykintas: tree({
    start: {
      line: "I am Vykintas. This homestead answers to the włość, not to a king. No man wears a crown over Yotvingia. We meet, we argue, and the harvest decides who is listened to.",
      choices: [
        { label: "How rich is the harvest?", nextId: "harvest" },
        { label: "And the dead?", nextId: "dead" },
        { label: "I will not trouble the yard.", nextId: null },
      ],
    },
    harvest: {
      line: "Barley and rye in the pits, horses in the meadows, cattle fat enough to argue over. Szurpiły eats well when the lakes stay kind. Wealth here is grain, beasts, and silver by weight.",
      choices: [
        { label: "Who speaks for the włość?", nextId: "assembly" },
        { label: "You mentioned the ancestors.", nextId: "dead" },
        { label: "A good year, then.", nextId: null },
      ],
    },
    dead: {
      line: "Beside Mosiężysko pond we burn the dead. Bronze ornaments are bent and cut, then scattered with the ashes and the stones. A cemetery without graves. The ancestors are not shut in the ground.",
      choices: [
        { label: "Does the assembly meet near there?", nextId: "assembly" },
        { label: "I will walk quietly past the pond.", nextId: null },
      ],
    },
    assembly: {
      line: "Nobles of the włość gather when raids, truces, or a bad winter demand it. Skomand may lead a war band. He does not rule us. Remember that if a priest tells you we have a heathen king.",
      choices: [
        { label: "The granaries seem full.", nextId: "harvest" },
        { label: "I understand.", nextId: null },
      ],
    },
  }),
  kestutis: tree({
    start: {
      line: "Hold there. I am Kęstutis, on the bridge and the lower gate. The canal between Kluczysko and Szurpiły is not a ditch. It is a cut, and it keeps boats and armies where we want them.",
      choices: [
        { label: "Who dug the canal?", nextId: "canal" },
        { label: "What lies inside the rampart?", nextId: "road" },
        { label: "I will cross and say no more.", nextId: null },
      ],
    },
    canal: {
      line: "Our people cut it between the lakes. In summer it is water and a timber bridge. In winter the ice itself becomes the wall — if we stake it in time.",
      choices: [
        { label: "Stakes on the ice?", nextId: "ice" },
        { label: "And the road behind you?", nextId: "road" },
        { label: "I see the cut. Thank you.", nextId: null },
      ],
    },
    road: {
      line: "Inside the lower rampart runs a stone-paved road for the defenders. A man with a spear can move from this gate toward the southeast without climbing the bank in the mud.",
      choices: [
        { label: "And in a hard winter?", nextId: "ice" },
        { label: "I will keep to the bridge.", nextId: null },
      ],
    },
    ice: {
      line: "When the lakes freeze we drive stakes into the ice, thick enough to break a charge and mark the safe path for our own. A stranger who guesses wrong goes through.",
      choices: [
        { label: "The canal does half that work in summer.", nextId: "canal" },
        { label: "I will watch my footing.", nextId: null },
      ],
    },
  }),
  skirgaila: tree({
    start: {
      line: "Skirgaila, of the retinue on the majdan. From this summit I look west. The Prussian uprising is burning out, and the Teutonic Knights will not forget who rode with it.",
      choices: [
        { label: "What do you watch for?", nextId: "west" },
        { label: "How is the hill held?", nextId: "gate" },
        { label: "I will leave the majdan to you.", nextId: null },
      ],
    },
    west: {
      line: "Banners on the Chełmno roads. If a winter army marches north, it comes for this hill, not for a stall in the market. Castle Hill is the lock on the lakes.",
      choices: [
        { label: "Where would they try the gate?", nextId: "gate" },
        { label: "Can the majdan hold?", nextId: "hold" },
        { label: "Then I will not linger on the skyline.", nextId: null },
      ],
    },
    gate: {
      line: "The northeast gate is asymmetric — the north flank tower is the taller. Attackers who hug the easy side meet the higher wall. We do not build a door to be polite.",
      choices: [
        { label: "And if they pass it?", nextId: "hold" },
        { label: "I will remember the north tower.", nextId: null },
      ],
    },
    hold: {
      line: "Two halls, a beacon, spears on the rack, and men who know the bank. We hold Góra Zamkowa until the ice breaks or the włość sends relief. The market can bargain. Up here we count shields.",
      choices: [
        { label: "The west still worries you.", nextId: "west" },
        { label: "Hold the hill.", nextId: null },
      ],
    },
  }),
}

function tree(nodes: Record<string, DialogueNode>): DialogueTree {
  return { start: "start", nodes }
}

const namedBarks: Record<string, readonly string[]> = {
  tautvydas: [
    "Beaver this thick will take a heavier weight of silver.",
    "The wax cakes are for church candles, pagan or not.",
    "Turn the marten to the light before you haggle.",
  ],
  msciwoj: [
    "Salt and iron, and no questions about last year's raid.",
    "If the truce holds, I sleep in my cart tonight.",
    "Amber, if you have it. Cloth, if you do not.",
  ],
  danylo: [
    "Glass from the south, news from Halych with it.",
    "Prince Daniel's winters were colder than this market.",
    "A spindle whorl for a measure of beeswax.",
  ],
  gintaras: [
    "Another spearhead before the coals die.",
    "Skomand's riders wore out more axes than horses.",
    "Hold the bit steady. The horse will not.",
  ],
  dobrawa: [
    "The rye is dry enough. Say nothing else.",
    "I count the cattle when the spearmen look away.",
    "Water for the pens, and a quiet path back.",
  ],
  vykintas: [
    "The włość meets when the harvest is counted.",
    "No king sits above this yard.",
    "Bend the bronze before it goes to the ashes.",
  ],
  kestutis: [
    "The canal takes the boats where the lakes refuse them.",
    "Stay on the paved road inside the bank.",
    "In winter we stake the ice before dawn.",
  ],
  skirgaila: [
    "West is where the Order's banners gather.",
    "The northeast gate is taller on the north side.",
    "If they march, we hold the majdan.",
  ],
}

const categoryBarks: Record<NpcCategory, Record<NpcCulture, readonly string[]>> = {
  trader: {
    yotvingian: [
      "Pelts on the left, wax on the right.",
      "Weigh the silver where I can see the scale.",
      "Amber only if the price is honest.",
    ],
    mazovian: [
      "I came for furs, not for a sermon.",
      "Show me the beaver before the marten.",
      "My cart leaves before the gate shuts.",
    ],
    ruthenian: [
      "Southern glass for northern fur.",
      "Halych silver spends slowly up here.",
      "Keep the wax dry in the chest.",
    ],
  },
  merchant: {
    yotvingian: [
      "The truce is a story we tell the carts.",
      "Salt first, cloth if the silver lasts.",
      "Count it twice. The border moves.",
    ],
    mazovian: [
      "Płock cloth, if your elder will wear red.",
      "I trade while the spears stay sheathed.",
      "Iron pots, and no credit past the lakes.",
    ],
    ruthenian: [
      "News from Brest travels with the cups.",
      "Volhynia is far, and the profit is here.",
      "Spindle whorls for the women by the stalls.",
    ],
  },
  craftsman: {
    yotvingian: [
      "The forge eats charcoal faster than men eat rye.",
      "A bearded axe needs a straight grain in the haft.",
      "Horse bits before ornaments. War first.",
    ],
    mazovian: [
      "I mend what the road shook loose.",
      "Good iron is worth the nervous journey.",
      "Keep your fingers off the hot scale.",
    ],
    ruthenian: [
      "I shape fittings, not speeches.",
      "Southern files bite this Baltic iron well.",
      "Leave the hammer where the smith set it.",
    ],
  },
  captive: {
    yotvingian: [
      "Even our own poor carry water when told.",
      "The pen gate sticks. I will lift it.",
      "Grain first, talk later.",
    ],
    mazovian: [
      "I was taken on a raid. I still know the work.",
      "Do not ask my village where spearmen listen.",
      "The cattle are watered. That is all I owe aloud.",
    ],
    ruthenian: [
      "A bucket is lighter than a question.",
      "I remember Halych and I do not say so.",
      "Firewood by the hall before dark.",
    ],
  },
  elder: {
    yotvingian: [
      "The włość has nobles, not a king.",
      "Mosiężysko keeps the ancestors in the open air.",
      "A full granary argues better than a loud voice.",
    ],
    mazovian: [
      "Your duke is far from this yard.",
      "I respect a harvest more than a title.",
      "Sit, if you came to talk and not to count our spears.",
    ],
    ruthenian: [
      "Princes pass. The ponds remain.",
      "We bury no one under a stone slab here.",
      "Bring the matter to the assembly, not to me alone.",
    ],
  },
  warrior: {
    yotvingian: [
      "Eyes on the bank, not on the market.",
      "A spear on the road is worth two in the hall.",
      "The hill is held. Keep walking.",
    ],
    mazovian: [
      "I stand where the truce posted me.",
      "No blade out unless the gate says so.",
      "Point me to the captain, not the stalls.",
    ],
    ruthenian: [
      "I guard a merchant's chest, not a throne.",
      "The west road is the one I distrust.",
      "Shields up if the horn sounds from the majdan.",
    ],
  },
  villager: {
    yotvingian: [
      "Rye is in, and the horses look sound.",
      "The boardwalk is slick after the rain.",
      "Someone is burning charcoal by the smithy again.",
    ],
    mazovian: [
      "I only came to buy salt.",
      "Your hill is steeper than the talk in Płock.",
      "I will be gone before the gate watch changes.",
    ],
    ruthenian: [
      "The pond smells of iron and wet ash.",
      "I am looking for the glass seller from Brest.",
      "A strange place to live well, between so many lakes.",
    ],
  },
}

export function getDialogueTree(npcId: string): DialogueTree | undefined {
  return trees[npcId]
}

export function getAmbientBark(npcId: string, category: NpcCategory, culture: NpcCulture, index: number): string {
  const lines = namedBarks[npcId] ?? categoryBarks[category][culture]
  const safe = Number.isFinite(index) ? Math.abs(Math.trunc(index)) : 0
  return lines[safe % lines.length]
}
