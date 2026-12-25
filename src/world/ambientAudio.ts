import { type SoundscapeMix } from "./soundscapeMix"

export interface AmbientAudio {
  update(mix: SoundscapeMix): void
  toggleMute(): boolean
  isMuted(): boolean
  dispose(): void
}

interface Graph {
  wind: GainNode
  birds: GainNode
  market: GainNode
  forge: GainNode
  fire: GainNode
}

const silence: SoundscapeMix = { wind: 0, birds: 0, market: 0, forge: 0, fire: 0 }

export function createAmbientAudio(): AmbientAudio {
  let context: AudioContext | null = null
  let graph: Graph | null = null
  let muted = false
  let armed = false
  let requested = silence
  let nextBird = 0
  let nextStrike = 0
  let nextCrackle = 0

  const unlock = () => {
    armed = true
    const live = ensureContext()
    if (live && live.state === "suspended") void live.resume().catch(() => undefined)
  }
  window.addEventListener("pointerdown", unlock)
  window.addEventListener("keydown", unlock)

  return {
    update(mix) {
      requested = muted ? silence : mix
      if (!armed) return
      const live = ensureContext()
      if (!live || live.state !== "running" || !graph) return
      const now = live.currentTime
      ramp(graph.wind.gain, requested.wind * 0.09, now)
      ramp(graph.birds.gain, requested.birds * 0.2, now)
      ramp(graph.market.gain, requested.market * 0.045, now)
      ramp(graph.fire.gain, requested.fire * 0.04, now)
      ramp(graph.forge.gain, requested.forge > 0.05 ? 1 : 0, now)
      if (requested.birds > 0.05 && now >= nextBird) {
        chirp(live, graph.birds, now + 0.02, requested.birds)
        if (Math.random() > 0.45) chirp(live, graph.birds, now + 0.16, requested.birds * 0.7)
        nextBird = now + 1.6 + Math.random() * 2.8
      }
      if (requested.forge > 0.05 && now >= nextStrike) {
        anvil(live, graph.forge, now + 0.01, requested.forge)
        nextStrike = now + 0.45 + (1 - requested.forge) * 1.1
      }
      if (requested.fire > 0.05 && now >= nextCrackle) {
        crackle(live, graph.fire, now + 0.01, requested.fire)
        nextCrackle = now + 0.08 + Math.random() * 0.22
      }
    },
    toggleMute() {
      muted = !muted
      return muted
    },
    isMuted: () => muted,
    dispose() {
      window.removeEventListener("pointerdown", unlock)
      window.removeEventListener("keydown", unlock)
      void context?.close().catch(() => undefined)
      context = null
      graph = null
    },
  }

  function ensureContext() {
    if (!context) {
      const Ctor = window.AudioContext
        ?? (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext
      if (!Ctor) return null
      try {
        context = new Ctor()
      } catch {
        return null
      }
    }
    if (context.state === "running" && !graph) graph = buildGraph(context)
    return context
  }
}

function buildGraph(context: AudioContext): Graph {
  const noise = noiseBuffer(context)
  const master = context.createGain()
  master.gain.value = 0.8
  master.connect(context.destination)
  const wind = loopNoise(context, noise, master, "lowpass", 380)
  const market = loopNoise(context, noise, master, "bandpass", 520)
  const fire = loopNoise(context, noise, master, "highpass", 1400)
  const birds = context.createGain()
  const forge = context.createGain()
  birds.gain.value = 0
  forge.gain.value = 0
  birds.connect(master)
  forge.connect(master)
  return { wind, birds, market, forge, fire }
}

function loopNoise(context: AudioContext, noise: AudioBuffer, master: GainNode, type: BiquadFilterType, frequency: number) {
  const source = context.createBufferSource()
  source.buffer = noise
  source.loop = true
  const filter = context.createBiquadFilter()
  filter.type = type
  filter.frequency.value = frequency
  filter.Q.value = type === "bandpass" ? 0.7 : 0.6
  const gain = context.createGain()
  gain.gain.value = 0
  source.connect(filter)
  filter.connect(gain)
  gain.connect(master)
  source.start()
  return gain
}

function noiseBuffer(context: AudioContext) {
  const length = context.sampleRate * 2
  const buffer = context.createBuffer(1, length, context.sampleRate)
  const data = buffer.getChannelData(0)
  let seed = 1270
  for (let i = 0; i < length; i++) {
    seed = (seed * 1664525 + 1013904223) >>> 0
    data[i] = (seed / 4294967296) * 2 - 1
  }
  return buffer
}

function ramp(param: AudioParam, value: number, now: number) {
  param.cancelScheduledValues(now)
  param.setValueAtTime(param.value, now)
  param.linearRampToValueAtTime(value, now + 0.12)
}

function chirp(context: AudioContext, bus: GainNode, when: number, amount: number) {
  const osc = context.createOscillator()
  const gain = context.createGain()
  const start = 1700 + Math.random() * 700
  osc.type = "sine"
  osc.frequency.setValueAtTime(start, when)
  osc.frequency.exponentialRampToValueAtTime(start * 1.35, when + 0.07)
  osc.frequency.exponentialRampToValueAtTime(Math.max(900, start * 0.72), when + 0.2)
  gain.gain.setValueAtTime(0.0001, when)
  gain.gain.exponentialRampToValueAtTime(0.07 * amount, when + 0.025)
  gain.gain.exponentialRampToValueAtTime(0.0001, when + 0.22)
  osc.connect(gain)
  gain.connect(bus)
  osc.start(when)
  osc.stop(when + 0.24)
}

function anvil(context: AudioContext, bus: GainNode, when: number, amount: number) {
  const osc = context.createOscillator()
  const gain = context.createGain()
  osc.type = "triangle"
  osc.frequency.setValueAtTime(210 + Math.random() * 30, when)
  osc.frequency.exponentialRampToValueAtTime(90, when + 0.18)
  gain.gain.setValueAtTime(0.0001, when)
  gain.gain.exponentialRampToValueAtTime(0.12 * amount, when + 0.008)
  gain.gain.exponentialRampToValueAtTime(0.0001, when + 0.2)
  osc.connect(gain)
  gain.connect(bus)
  osc.start(when)
  osc.stop(when + 0.22)
}

function crackle(context: AudioContext, bus: GainNode, when: number, amount: number) {
  const osc = context.createOscillator()
  const gain = context.createGain()
  osc.type = "square"
  osc.frequency.setValueAtTime(90 + Math.random() * 140, when)
  gain.gain.setValueAtTime(0.0001, when)
  gain.gain.exponentialRampToValueAtTime(0.03 * amount, when + 0.004)
  gain.gain.exponentialRampToValueAtTime(0.0001, when + 0.04)
  osc.connect(gain)
  gain.connect(bus)
  osc.start(when)
  osc.stop(when + 0.05)
}
