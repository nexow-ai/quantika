// Kwami's face in the Kwami pane: the kwami library draws it in a headless Chrome on the GPU, and
// the pane shows Chrome's frames. quantika-cli drives it through window.kwami (see face.rs):
//
//   kwami.looks()            the looks it has: {blob, jarvis, eleven}, each [[name, colors], …]
//   kwami.show(kind, name)   that look: kind is blob, jarvis or eleven
//   kwami.set(mood, level)   idle, listening, thinking or speaking, and the voice's loudness, 0 to 1
//   kwami.gpu()              what WebGL draws with, which says whether it's software
//   kwami.seen()             that the pane is drawn: at least every second, or the face sleeps

import { Avatar, logger, setMaxFps } from 'kwami'
import { BLOB, ELEVEN, JARVIS } from './looks.js'

/** LexDictum's lens: 40° from 14 away. The library's 100° from 6 is a fisheye that flattens the blob. */
const CAMERA = { fov: 40, distance: 14 }
/** The library's own voice response, for a look of few broad lobes; spikier looks take less of it. */
const VOICE = { reactivity: 1.45, spikeDensity: 1.18 }
/** How much of the stage's shorter half the blob's outline may reach. */
const FILL = 0.9
/** Frames a second: quiet, it hardly moves. */
const QUIET_FPS = 8
const BUSY_FPS = 15

/** Asleep, unseen this long: no frames drawn, as with the pane out of sight. */
const SLEEPS_AFTER = 3000

// Every renderer draws from requestAnimationFrame: while asleep, its callbacks wait.
let seen = performance.now()
const held = []
const frame = window.requestAnimationFrame.bind(window)
window.requestAnimationFrame = (callback) => {
  if (performance.now() - seen < SLEEPS_AFTER) return frame(callback)
  held.push(callback)
  return 0
}

logger.setLevel('warn')
const canvas = document.getElementById('kwami')
const avatar = new Avatar(canvas, {
  renderer: 'blob-xyz',
  scene: { enableControls: false, enableShadows: false, fov: CAMERA.fov, cameraPosition: { x: 0, y: 0, z: CAMERA.distance }, background: { type: 'transparent' } },
  jarvis: { backdrop: false }
})
let kind = 'blob'
let look = BLOB.kwami
let mood = 'idle'
let target = 0
let shown = 0

// The library opens an AudioContext for a player Kwami never uses: its voice plays in quantika-cli,
// which says how loud it is. A spectrum made from that loudness stands in for the analyser.
const audio = avatar.getAudio()
void audio.getAudioContext()?.close().catch(() => {})
const bins = 256
const spectrum = (out) => {
  const n = out.length
  if (shown <= 0.004) return out.fill(0)
  const t = performance.now()
  for (let i = 0; i < n; i++) {
    const x = i / n
    const shape = Math.exp(-((x - 0.12) ** 2) / 0.035) + 0.35 * Math.exp(-((x - 0.42) ** 2) / 0.06)
    const shimmer = 0.82 + 0.18 * Math.sin(t * 0.011 + i * 0.37)
    out[i] = Math.min(255, Math.round(255 * shown * shape * shimmer))
  }
  return out
}
const data = new Uint8Array(bins)
const analyser = { frequencyBinCount: bins, fftSize: bins * 2, getByteFrequencyData: spectrum }
audio.getAnalyser = () => analyser
audio.getFrequencyData = () => spectrum(data)

/** The loudness eased, fast up and slower down, and the thinking swirl kept going while it thinks. */
function tick() {
  shown += (target - shown) * (target > shown ? 0.5 : 0.12)
  if (shown < 0.002) shown = 0
  const blob = avatar.getBlob()
  if (blob && mood === 'thinking' && !blob.isThinking) blob.startThinking()
  requestAnimationFrame(tick)
}
requestAnimationFrame(tick)

/** The blob's scale for the stage: its own, but lobes and all within FILL of the stage. */
function fit() {
  const width = innerWidth
  const height = innerHeight
  if (width <= 0 || height <= 0) return
  avatar.getScene().resize(width, height)
  const blob = avatar.getBlob()
  if (blob) {
    const half = (CAMERA.fov / 2) * (Math.PI / 180)
    const room = Math.atan(FILL * Math.tan(half) * Math.min(1, width / height))
    const { x, y, z } = look.amplitude
    const reach = Math.max(1.2, 1 + 0.14 * Math.max(x, y, z))
    blob.setScale(Math.min(look.scale, (CAMERA.distance * Math.sin(room)) / reach))
  }
  const jarvis = avatar.getJarvis()
  if (jarvis) {
    const rich = Math.min(width, height) >= 320
    jarvis.setQuality(Math.min(width, height) < 300 ? 'low' : 'medium')
    jarvis.setPanels(rich)
    jarvis.setLabels(rich)
    jarvis.setGrid(rich)
  }
}
addEventListener('resize', fit)

function apply() {
  const blob = avatar.getBlob()
  if (blob && kind === 'blob') {
    const rad = Math.PI / 180
    const { x, y, z } = look.orientation
    blob.getMesh().rotation.set(x * rad, y * rad, z * rad)
    // Skin first: setSkin carries the colour, opacity and shine across.
    blob.setSkin(look.skin)
    blob.setColors(look.colors.x, look.colors.y, look.colors.z)
    blob.setSpikes(look.spikes.x, look.spikes.y, look.spikes.z)
    blob.setAmplitude(look.amplitude.x, look.amplitude.y, look.amplitude.z)
    blob.setTime(look.time.x, look.time.y, look.time.z)
    blob.setRotation(look.rotation.x, look.rotation.y, look.rotation.z)
    blob.setShininess(look.shininess)
    blob.setLightIntensity(look.lightIntensity)
    blob.setOpacity(look.opacity)
    blob.setWireframe(look.wireframe)
    blob.audioEffects.breathing = look.breathing
    // The more lobes a look has, the less a voice adds: it keeps the spikes it has at rest.
    const calm = Math.min(1, 1.5 / Math.max(look.spikes.x, look.spikes.y, look.spikes.z))
    blob.audioEffects.reactivity = VOICE.reactivity * calm
    blob.audioEffects.spikeDensity = VOICE.spikeDensity * calm
  }
  if (kind === 'jarvis') avatar.getJarvis()?.setColors(look)
  if (kind === 'eleven') avatar.getEleven()?.setColors(look)
  fit()
}

const LOOKS = { blob: BLOB, jarvis: JARVIS, eleven: ELEVEN }
const colors = { blob: (l) => [l.colors.x, l.colors.y, l.colors.z], jarvis: (l) => [l.primary, l.secondary, l.accent], eleven: (l) => l }

window.kwami = {
  looks: () => Object.fromEntries(Object.entries(LOOKS).map(([k, all]) => [k, Object.entries(all).map(([name, l]) => [name, colors[k](l)])])),
  show(nextKind, name) {
    const next = LOOKS[nextKind]?.[name]
    if (!next) return false
    if (nextKind !== kind) {
      avatar.switchRenderer(nextKind === 'blob' ? 'blob-xyz' : nextKind)
      kind = nextKind
      if (kind !== 'blob') avatar.setState(mood)
    }
    look = next
    apply()
    return true
  },
  set(nextMood, level) {
    target = Math.min(1, Math.max(0, Number(level) || 0))
    if (nextMood !== mood) {
      mood = nextMood
      const blob = avatar.getBlob()
      if (blob) {
        if (mood === 'thinking' && !blob.isThinking) blob.startThinking()
        else if (mood !== 'thinking' && blob.isThinking) blob.stopThinking()
      } else {
        avatar.setState(mood)
      }
    }
    setMaxFps(mood === 'idle' && target === 0 ? QUIET_FPS : BUSY_FPS)
  },
  seen() {
    seen = performance.now()
    held.splice(0).forEach(frame)
  },
  gpu() {
    const gl = document.createElement('canvas').getContext('webgl2')
    const info = gl?.getExtension('WEBGL_debug_renderer_info')
    return gl ? String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER)) : ''
  }
}
setMaxFps(QUIET_FPS)
apply()
