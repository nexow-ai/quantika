// Kwami's face in the Kwami pane: the kwami library draws it in a headless Chrome on the GPU, and
// the pane shows Chrome's frames. quantika-cli drives it through window.kwami (see face.rs):
//
//   kwami.schema()           every avatar's settings, the templates and the quick palettes
//   kwami.look(look)         {avatar, template, edits, scene}: that avatar, as the template with the edits
//                            over it; answers every setting's value
//   kwami.change(key, value) one setting; answers the settings it changed, with any it derives
//   kwami.random(section)    a section's settings at random, or every one's with none; answers them
//   kwami.palette(name, of)  the colours of a quick palette, for the section `of`; answers them
//   kwami.hit(x, y)          whether the avatar's at that point of the page, for a click on it
//   kwami.act(name)          a click's `think` or `pulse`
//   kwami.set(mood, level)   idle, listening, thinking or speaking, and the voice's loudness, 0 to 1
//   kwami.gpu()              what WebGL draws with, which says whether it's software
//   kwami.seen()             that the pane is drawn: at least every second, or the face sleeps

import { Raycaster, Vector2 } from 'three'
import { Avatar, logger, setMaxFps } from 'kwami'
import { AVATARS, PALETTES, TEMPLATES, defaults, fields, random } from './fields.js'
import { MOUSE } from './mouse.js'
import { SCENE } from './scene.js'

/** LexDictum's lens for the blob: 40° from 14 away. The library's 100° from 6 is a fisheye that
 *  flattens it; the other avatars are made for that one, the particle face's points sized by it. */
const CAMERA = { fov: 40, distance: 14 }
const LIBRARY = { fov: 100, distance: 6 }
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
let id = 'blob'
let values = defaults(id)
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

/** What draws the avatar shown. */
const drawn = () => AVATARS[id].get(avatar)

/** What fits the stage: the blob's scale, lobes and all within FILL of it, and Jarvis's detail. */
function fit() {
  const width = innerWidth
  const height = innerHeight
  if (width <= 0 || height <= 0) return
  avatar.getScene().resize(width, height)
  const blob = avatar.getBlob()
  if (blob && id === 'blob') {
    const half = (CAMERA.fov / 2) * (Math.PI / 180)
    const room = Math.atan(FILL * Math.tan(half) * Math.min(1, width / height))
    const reach = Math.max(1.2, 1 + 0.14 * Math.max(values.amplitudeX, values.amplitudeY, values.amplitudeZ))
    blob.setScale(Math.min(values.scale, (CAMERA.distance * Math.sin(room)) / reach))
  }
  const jarvis = avatar.getJarvis()
  if (jarvis && id === 'jarvis') {
    const short = Math.min(width, height)
    const rich = short >= 320
    jarvis.setQuality(values.quality !== 'auto' ? values.quality : short < 300 ? 'low' : 'medium')
    jarvis.setPanels(values.panels && rich)
    jarvis.setLabels(values.labels && rich)
    jarvis.setGrid(values.grid && rich)
  }
}
addEventListener('resize', fit)

// The scene's and the mouse's: the same whichever avatar's shown, and kept together.
const sceneFields = [...SCENE, ...MOUSE].flatMap((section) => section.fields)
const sceneDefaults = Object.fromEntries(sceneFields.map((f) => [f.key, f.value]))
/** What's behind it: the same whichever avatar's shown. */
let scene = { ...sceneDefaults }
const isScene = (key) => key in sceneDefaults

/** Runs the setters of `keys`, each once: the avatar's on its renderer, the scene's on the avatar. */
function apply(keys) {
  const run = (all, target, of) => {
    const setters = new Set(all.filter((f) => keys.includes(f.key) && f.set).map((f) => f.set))
    for (const set of setters) {
      try {
        set(target, of)
      } catch (error) {
        console.warn('kwami: a setting failed', error)
      }
    }
  }
  const r = drawn()
  if (r) run(fields(id), r, values)
  run(sceneFields, avatar, scene)
  fit()
}

const field = (key) => fields(id).find((f) => f.key === key) ?? sceneFields.find((f) => f.key === key)
/** Keeps `changes`, each with the avatar's settings or the scene's. */
const store = (changes) => {
  for (const [key, value] of Object.entries(changes)) (isScene(key) ? scene : values)[key] = value
}
const round = (f, v) => (f.kind === 'range' ? Math.min(f.max, Math.max(f.min, Number(v))) : v)
/** The schema as quantika-cli reads it: without the setters. */
const plain = (sections) => sections.map(({ title, palettes, fields }) => ({ title, palettes: !!palettes, fields: fields.map(({ set, derive, ...f }) => f) }))

window.kwami = {
  schema: () => ({
    avatars: Object.entries(AVATARS).map(([key, a]) => ({ id: key, name: a.name, avatar: plain(a.avatar), audio: plain(a.audio) })),
    templates: TEMPLATES.map(({ id, name, avatar, colors }) => ({ id, name, avatar, colors })),
    scene: plain(SCENE),
    mouse: plain(MOUSE),
    palettes: Object.keys(PALETTES)
  }),
  look({ avatar: next = 'blob', template, edits = {}, scene: kept = {} } = {}) {
    if (!AVATARS[next]) return null
    const switched = next !== id
    if (switched) {
      // Before the renderer's made: some keep where the camera is.
      const { fov, distance } = next === 'blob' ? CAMERA : LIBRARY
      const camera = avatar.getScene().camera
      Object.assign(camera, { fov, zoom: 1 })
      camera.position.set(0, 0, distance)
      camera.updateProjectionMatrix()
      avatar.switchRenderer(AVATARS[next].renderer)
      id = next
      if (id !== 'blob') avatar.setState(mood)
      // The black hole draws a whole square of sky: faded out round it, onto the window's glass.
      canvas.style.maskImage = id === 'black-hole' ? 'radial-gradient(closest-side, #000 70%, transparent)' : ''
    }
    const base = TEMPLATES.find((t) => t.id === template && t.avatar === id)?.values ?? {}
    values = { ...defaults(id), ...base, ...edits }
    // The scene's settings that changed, or all of them with a new renderer.
    const before = scene
    scene = { ...sceneDefaults, ...kept }
    const moved = Object.keys(scene).filter((key) => switched || scene[key] !== before[key])
    apply([...Object.keys(values), ...moved])
    return { ...values, ...scene }
  },
  change(key, value) {
    const f = field(key)
    if (!f) return {}
    const changes = { [key]: round(f, value) }
    store(changes)
    if (f.derive) Object.assign(changes, f.derive(values, drawn()))
    store(changes)
    apply(Object.keys(changes))
    return changes
  },
  random(section) {
    // Everything is the avatar's: the scene's sections only one at a time.
    const all = [...AVATARS[id].avatar, ...AVATARS[id].audio, ...(section ? [...SCENE, ...MOUSE] : [])]
    const sections = all.filter((s) => !section || s.title === section)
    const changes = {}
    for (const s of sections) for (const f of s.fields) if (f.random !== false && ['range', 'toggle', 'choice', 'color'].includes(f.kind)) changes[f.key] = random(f)
    store(changes)
    apply(Object.keys(changes))
    return changes
  },
  palette(name, section) {
    const make = PALETTES[name]
    if (!make) return {}
    const colors = make()
    const sets = section === 'Overlay'
      ? [['stop1', 'stop2', 'stop3'], ['orb1Color', 'orb2Color', 'orb3Color'], ['solidColor']]
      : [{ blob: ['colorX', 'colorY', 'colorZ'], eleven: ['darker', 'lighter'], jarvis: ['primary', 'secondary', 'accent'] }[id] ?? []]
    const changes = Object.fromEntries(sets.flatMap((keys) => keys.map((key, i) => [key, colors[i]])))
    store(changes)
    apply(Object.keys(changes))
    return changes
  },
  /** Whether the avatar's at `(x, y)` on the page: the blob where its mesh is, the rest round the middle. */
  hit(x, y) {
    const blob = avatar.getBlob()
    if (blob && id === 'blob') {
      const ray = new Raycaster()
      ray.setFromCamera(new Vector2((x / innerWidth) * 2 - 1, -(y / innerHeight) * 2 + 1), avatar.getScene().camera)
      return ray.intersectObject(blob.getMesh()).length > 0
    }
    return Math.hypot(x - innerWidth / 2, y - innerHeight / 2) < 0.4 * Math.min(innerWidth, innerHeight)
  },
  /** A click's `think` (two seconds of it) or `pulse` (as if it spoke a word). */
  act(name) {
    if (name === 'pulse') shown = 1
    if (name !== 'think') return
    const blob = avatar.getBlob()
    if (blob && id === 'blob') {
      if (!blob.isThinking) blob.startThinking()
      setTimeout(() => mood !== 'thinking' && blob.isThinking && blob.stopThinking(), 2000)
    } else {
      avatar.setState('thinking')
      setTimeout(() => avatar.setState(mood), 2000)
    }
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
window.kwami.look({ avatar: 'blob', template: 'kwami' })
