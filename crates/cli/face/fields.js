// Every setting of every avatar the kwami library draws, as kwami.io's panels offer them (ranges and
// defaults from its stores), each with the setter that applies it. quantika-cli draws the controls
// from AVATARS, and the values it keeps are flat: { key: value } for each avatar.

import { avatarBlackHolePresets, avatarBlobPresets, avatarEyeIrisPresets, elevenPalettePresets, jarvisPalettePresets } from 'kwami'
import { BLOB, ELEVEN, JARVIS } from './looks.js'

const range = (key, label, min, max, step, value, set, more = {}) => ({ key, label, kind: 'range', min, max, step, value, set, ...more })
const toggle = (key, label, value, set, more = {}) => ({ key, label, kind: 'toggle', value, set, ...more })
const choice = (key, label, options, value, set, derive) => ({ key, label, kind: 'choice', options, value, set, derive })
const color = (key, label, value, set) => ({ key, label, kind: 'color', value, set })
const text = (key, label, value, max, set) => ({ key, label, kind: 'text', value, max, set })
/** An X, Y and Z of one setting, linked unless unlinked: quantika-cli moves all three at once. */
const xyz = (key, label, min, max, step, [x, y, z], set) =>
  ['X', 'Y', 'Z'].map((axis, i) => range(key + axis, `${label} ${axis}`, min, max, step, [x, y, z][i], set, { link: key }))
const options = (values, label = (v) => v) => values.map((v) => [v, label(v)])
const words = (v) => v.replace(/-/g, ' ').replace(/^./, (c) => c.toUpperCase())
const RAD = Math.PI / 180

const SKINS = {
  core: ['radial', 'banded', 'striped', 'marble', 'fresnel', 'iridescent', 'spiral', 'plasma', 'gradient'],
  material: ['matte', 'glossy', 'metallic', 'subsurface', 'chrome', 'clay', 'jade'],
  stylized: ['toon-matcap', 'hologram', 'flat', 'stepped', 'halftone', 'outlined']
}
const skins = Object.entries(SKINS).flatMap(([kind, all]) => all.map((s) => [s, `${words(s)} · ${kind}`]))

// The blob's: what the library's setters take come in threes.
const spikes = (b, v) => b.setSpikes(v.spikesX, v.spikesY, v.spikesZ)
const amplitude = (b, v) => b.setAmplitude(v.amplitudeX, v.amplitudeY, v.amplitudeZ)
const time = (b, v) => b.setTime(v.timeX, v.timeY, v.timeZ)
const rotation = (b, v) => b.setRotation(v.rotationX, v.rotationY, v.rotationZ)
const orientation = (b, v) => b.getMesh().rotation.set(v.orientationX * RAD, v.orientationY * RAD, v.orientationZ * RAD)
const colors = (b, v) => b.setColors(v.colorX, v.colorY, v.colorZ)
const effect = (name) => (b, v) => { b.audioEffects[name] = v[name] }

const blob = {
  name: 'Kwami',
  renderer: 'blob-xyz',
  get: (a) => a.getBlob(),
  avatar: [
    { title: 'Skin', fields: [choice('skin', 'Skin', skins, 'radial', (b, v) => {
      // Skin first: a new skin takes the colour, shine and see-through over from the old.
      b.setSkin(v.skin)
      colors(b, v)
      b.setOpacity(v.opacity)
      b.setShininess(v.shininess)
      b.setLightIntensity(v.lightIntensity)
      b.setWireframe(v.wireframe)
    })] },
    { title: 'Colours', palettes: true, fields: [color('colorX', 'Colour X', '#ff0066', colors), color('colorY', 'Colour Y', '#00ff66', colors), color('colorZ', 'Colour Z', '#6600ff', colors)] },
    { title: 'Material', fields: [
      range('opacity', 'Opacity', 0.05, 1, 0.01, 1, (b, v) => b.setOpacity(v.opacity), { random: false }),
      range('shininess', 'Shininess', 1, 200, 1, 50, (b, v) => b.setShininess(v.shininess)),
      range('lightIntensity', 'Light', 0, 7.5, 0.1, 0, (b, v) => b.setLightIntensity(v.lightIntensity)),
      range('resolution', 'Detail', 32, 512, 8, 180, (b, v) => b.setResolution(v.resolution), { random: false }),
      toggle('wireframe', 'Wireframe', false, (b, v) => b.setWireframe(v.wireframe)),
      toggle('glass', 'Glass', false, (b, v) => b.setGlassMode(v.glass))
    ] },
    { title: 'Size', fields: [range('scale', 'Scale', 0.5, 5, 0.1, 3.2, () => {}, { random: false })] },
    { title: 'Orientation', fields: xyz('orientation', 'Turn', 0, 360, 1, [0, 0, 0], orientation) },
    { title: 'Spikes', fields: xyz('spikes', 'Spikes', 0, 8, 0.05, [3.1, 3.6, 2.8], spikes) },
    { title: 'Wave amplitude', fields: xyz('amplitude', 'Amplitude', 0, 4, 0.05, [0.95, 1, 0.88], amplitude) },
    { title: 'Animation speed', fields: xyz('time', 'Speed', 0, 15, 0.1, [1, 1, 1], time) },
    { title: 'Auto rotation', fields: xyz('rotation', 'Rotation', 0, 0.02, 0.001, [0.002, 0.003, 0.001], rotation) },
    { title: 'Idle breathing', fields: [range('breathing', 'Breathing', 0, 0.2, 0.005, 0.035, effect('breathing'))] }
  ],
  audio: [
    { title: 'Voice reaction', fields: [
      toggle('enabled', 'React to the voice', true, effect('enabled'), { random: false }),
      range('reactivity', 'Intensity', 0.1, 4, 0.05, 1.45, effect('reactivity')),
      range('spikeDensity', 'Spike density', 0, 4, 0.05, 1.18, effect('spikeDensity')),
      range('sensitivity', 'Threshold', 0.01, 0.2, 0.005, 0.075, effect('sensitivity')),
      range('responseSpeed', 'Response speed', 0, 1, 0.05, 0.65, effect('responseSpeed')),
      range('transientBoost', 'Punch', 0, 1, 0.05, 0.24, effect('transientBoost')),
      toggle('rotateWhilePlaying', 'Turn while speaking', true, effect('rotateWhilePlaying'))
    ] },
    { title: 'Frequency bands', fields: [
      range('bassSpike', 'Bass', 0, 2, 0.05, 0.55, effect('bassSpike')),
      range('midSpike', 'Mid', 0, 2, 0.05, 0.58, effect('midSpike')),
      range('highSpike', 'High', 0, 2, 0.05, 0.35, effect('highSpike'))
    ] }
  ]
}

const eleven = {
  name: 'Eleven orb',
  renderer: 'eleven',
  get: (a) => a.getEleven(),
  avatar: [
    { title: 'Colours', palettes: true, fields: [
      choice('palette', 'Palette', options(Object.keys(elevenPalettePresets), words), 'eleven', null, (v) => {
        const [darker, lighter] = elevenPalettePresets[v.palette]
        return { darker, lighter }
      }),
      color('darker', 'Darker', '#cadcfc', (e, v) => e.setColors([v.darker, v.lighter])),
      color('lighter', 'Lighter', '#a0b9d1', (e, v) => e.setColors([v.darker, v.lighter]))
    ] },
    { title: 'Size', fields: [range('fill', 'Size', 0.2, 1, 0.01, 0.66, (e, v) => e.setFill(v.fill))] }
  ],
  audio: []
}

const jarvisColors = (j, v) => j.setColors({ primary: v.primary, secondary: v.secondary, accent: v.accent, alert: v.alert })
const jarvis = {
  name: 'Jarvis',
  renderer: 'jarvis',
  get: (a) => a.getJarvis(),
  avatar: [
    { title: 'Colours', palettes: true, fields: [
      choice('palette', 'Palette', options(Object.keys(jarvisPalettePresets), words), 'holo-cyan', null, (v) => {
        const { primary, secondary, accent, alert } = jarvisPalettePresets[v.palette]
        return { primary, secondary, accent, alert }
      }),
      color('primary', 'Lines', '#3ef2ff', jarvisColors),
      color('secondary', 'Structure', '#127f8c', jarvisColors),
      color('accent', 'Highlights', '#e8ffff', jarvisColors),
      color('alert', 'Alert', '#ff3d6e', jarvisColors)
    ] },
    { title: 'Behaviour', fields: [
      range('intensity', 'Intensity', 0.3, 2, 0.01, 1, (j, v) => j.setIntensity(v.intensity)),
      range('rotationSpeed', 'Rotation speed', 0, 3, 0.05, 1, (j, v) => j.setRotationSpeed(v.rotationSpeed)),
      range('parallax', 'Pointer parallax', 0, 1.5, 0.05, 1, (j, v) => j.setParallax(v.parallax)),
      range('depth', '3D depth', 0, 2, 0.05, 1, (j, v) => j.setDepth(v.depth)),
      range('scale', 'Scale', 0.5, 1.6, 0.01, 1, (j, v) => j.setScale(v.scale), { random: false })
    ] },
    { title: 'Interface', fields: [
      text('title', 'Title', 'KWAMI', 24, (j, v) => j.setTitle(v.title)),
      choice('quality', 'Quality', [['auto', 'By size'], ['low', 'Low'], ['medium', 'Medium'], ['high', 'High']], 'auto', null),
      toggle('labels', 'Labels', true, null),
      toggle('panels', 'Panels', true, null),
      toggle('grid', 'Grid', true, null),
      toggle('backdrop', 'Backdrop', false, (j, v) => j.setBackdrop(v.backdrop))
    ] }
  ],
  audio: [{ title: 'Voice reaction', fields: [range('reactivity', 'Reactivity', 0, 2.5, 0.05, 1, (j, v) => j.setReactivity(v.reactivity))] }]
}

const diskColors = (h, v) => h.setColors({ hot: v.hot, mid1: v.mid1, mid2: v.mid2, mid3: v.mid3, outer: v.outer })
const call = (setter) => (key) => (h, v) => h[setter](v[key])
const hole = (key, label, min, max, step, value, setter, more) => range(key, label, min, max, step, value, call(setter)(key), more)
const blackHole = {
  name: 'Black hole',
  renderer: 'black-hole',
  get: (a) => a.getBlackHole(),
  avatar: [
    { title: 'Colours', fields: [
      choice('colorScheme', 'Scheme', options(['classic', 'fire', 'ice', 'nebula', 'void'], words), 'classic', null, (v, h) => {
        h.setColorScheme(v.colorScheme)
        return h.getColors()
      }),
      color('hot', 'Hot', '#ffffff', diskColors), color('mid1', 'Mid 1', '#ff7733', diskColors), color('mid2', 'Mid 2', '#ff4477', diskColors),
      color('mid3', 'Mid 3', '#7744ff', diskColors), color('outer', 'Outer', '#4477ff', diskColors)
    ] },
    { title: 'Size', fields: [
      hole('scale', 'Scale', 0.3, 2, 0.05, 1, 'setScale', { random: false }),
      // Zoomed out from the library's 1, which fills a whole page: the pane's stage is smaller.
      hole('cameraZoom', 'Camera zoom', 0.5, 3, 0.05, 0.7, 'setCameraZoom', { random: false })
    ] },
    { title: 'Core', fields: [
      hole('blackHoleRadius', 'Black hole radius', 0.5, 3, 0.05, 1.3, 'setBlackHoleRadius'),
      hole('eventHorizonRadius', 'Event horizon', 0.5, 4, 0.05, 1.365, 'setEventHorizonRadius'),
      hole('glowIntensity', 'Glow', 0, 3, 0.05, 1, 'setGlowIntensity'),
      hole('pulseSpeed', 'Pulse speed', 0, 6, 0.1, 2.5, 'setPulseSpeed')
    ] },
    { title: 'Accretion disk', fields: [
      hole('diskInnerRadius', 'Inner gap', 0, 2, 0.05, 0.2, 'setDiskInnerRadius'),
      hole('diskOuterRadius', 'Outer radius', 3, 15, 0.1, 8, 'setDiskOuterRadius'),
      hole('diskFlowSpeed', 'Flow', 0, 1, 0.01, 0.22, 'setDiskFlowSpeed'),
      hole('diskNoiseScale', 'Noise scale', 0.5, 6, 0.1, 2.5, 'setDiskNoiseScale'),
      hole('diskDensity', 'Density', 0.2, 3, 0.05, 1.3, 'setDiskDensity'),
      range('diskTilt', 'Tilt', 0, 90, 1, 60, (h, v) => h.setDiskTiltAngle(v.diskTilt * RAD), { unit: '°' })
    ] },
    { title: 'Effects', fields: [
      hole('bloomIntensity', 'Bloom', 0, 3, 0.05, 0.8, 'setBloomIntensity'),
      hole('bloomThreshold', 'Bloom threshold', 0, 1, 0.05, 0.8, 'setBloomThreshold'),
      hole('bloomRadius', 'Bloom radius', 0, 1.5, 0.05, 0.7, 'setBloomRadius'),
      hole('lensingStrength', 'Lensing', 0, 0.5, 0.01, 0.12, 'setLensingStrength'),
      hole('lensingRadius', 'Lensing radius', 0, 1, 0.02, 0.3, 'setLensingRadius'),
      hole('chromaticAberration', 'Chromatic aberration', 0, 0.03, 0.001, 0.005, 'setChromaticAberration')
    ] },
    { title: 'Motion', fields: [
      toggle('autoRotate', 'Turn by itself', false, call('setAutoRotate')('autoRotate')),
      hole('diskRotationSpeed', 'Disk rotation', 0, 0.05, 0.001, 0.005, 'setDiskRotationSpeed'),
      hole('starsRotationSpeed', 'Stars rotation', 0, 0.02, 0.0005, 0.003, 'setStarsRotationSpeed'),
      hole('twinkleSpeed', 'Twinkle', 0, 6, 0.1, 2.5, 'setTwinkleSpeed')
    ] },
    { title: 'Orientation', fields: xyz('orientation', 'Turn', 0, 360, 1, [0, 0, 0], (h, v) => h.setOrientation(v.orientationX * RAD, v.orientationY * RAD, v.orientationZ * RAD)) }
  ],
  audio: [{ title: 'Voice reaction', fields: [
    toggle('audioEnabled', 'React to the voice', true, call('setAudioEnabled')('audioEnabled'), { random: false }),
    hole('audioReactivity', 'Reactivity', 0, 3, 0.05, 1, 'setAudioReactivity')
  ] }]
}

const eyeColors = (e, v) => e.setColors({ base: v.base, secondary: v.secondary, accent: v.accent, limbal: v.limbal, collarette: v.collarette, crypt: v.crypt, streak: v.streak })
const eyeSet = (key, label, min, max, step, value, setter, more) => range(key, label, min, max, step, value, call(setter)(key), more)
const eye = {
  name: 'Eye',
  renderer: 'eye-iris',
  get: (a) => a.getEyeIris(),
  avatar: [
    { title: 'Colours', fields: [
      choice('palettePreset', 'Palette', options(['light-brown', 'hazel', 'blue-grey', 'green-blue'], words), 'hazel', null, (v, e) => {
        e.setPalettePreset(v.palettePreset)
        const { base, secondary, accent, limbal, collarette, crypt, streak } = e.getConfig().color
        return { base, secondary, accent, limbal, collarette, crypt, streak }
      }),
      color('base', 'Base', '#6b4b23', eyeColors), color('secondary', 'Secondary', '#a37229', eyeColors), color('accent', 'Accent', '#d0a73c', eyeColors),
      color('limbal', 'Limbal ring', '#2b190a', eyeColors), color('collarette', 'Collarette', '#845223', eyeColors), color('crypt', 'Crypts', '#1d1208', eyeColors),
      color('streak', 'Streaks', '#d6b45b', eyeColors)
    ] },
    { title: 'Geometry', fields: [
      eyeSet('irisRadius', 'Iris', 0.5, 1.2, 0.01, 0.94, 'setIrisRadius'),
      eyeSet('pupilRadius', 'Pupil', 0.08, 0.5, 0.01, 0.22, 'setPupilRadius'),
      eyeSet('limbalRingWidth', 'Limbal ring', 0, 0.2, 0.01, 0.06, 'setLimbalRingWidth'),
      eyeSet('scale', 'Scale', 1.5, 8, 0.05, 4.2, 'setScale', { random: false })
    ] },
    { title: 'Fibers', fields: [
      eyeSet('fiberDensity', 'Density', 40, 1000, 1, 168, 'setFiberDensity'),
      eyeSet('fiberSharpness', 'Sharpness', 0, 3, 0.01, 1, 'setFiberSharpness'),
      eyeSet('radialStreakStrength', 'Radial streaks', 0, 2, 0.01, 0.98, 'setRadialStreakStrength'),
      eyeSet('noiseStrength', 'Noise', 0, 3, 0.01, 0.28, 'setNoiseStrength')
    ] },
    { title: 'Structures', fields: [
      eyeSet('collaretteStrength', 'Collarette', 0, 2, 0.01, 0.72, 'setCollaretteStrength'),
      eyeSet('cryptStrength', 'Crypts', 0, 2, 0.01, 0.9, 'setCryptStrength'),
      eyeSet('furrowStrength', 'Furrows', 0, 2, 0.01, 0.72, 'setFurrowStrength'),
      eyeSet('innerRingStrength', 'Inner ring', 0, 2, 0.01, 0.92, 'setInnerRingStrength'),
      eyeSet('limbalIntensity', 'Limbal intensity', 0, 2, 0.01, 1.02, 'setLimbalIntensity'),
      eyeSet('ringContrast', 'Ring contrast', 0, 2, 0.01, 0.82, 'setRingContrast')
    ] },
    { title: 'Pigment', fields: [
      eyeSet('sectorMix', 'Sector mix', 0, 1, 0.01, 0.56, 'setSectorMix'),
      eyeSet('pigmentMottleStrength', 'Mottle', 0, 2, 0.01, 0.95, 'setPigmentMottleStrength'),
      eyeSet('spokesStrength', 'Spokes', 0, 2, 0.01, 0.9, 'setSpokesStrength')
    ] },
    { title: 'Pattern motion', fields: [
      eyeSet('shimmerSpeed', 'Shimmer speed', 0, 1, 0.01, 0.16, 'setShimmerSpeed'),
      eyeSet('shimmerStrength', 'Shimmer', 0, 0.7, 0.01, 0.1, 'setShimmerStrength'),
      eyeSet('patternFlow', 'Flow', 0, 1, 0.01, 0.24, 'setPatternFlow'),
      eyeSet('patternRotation', 'Rotation', -0.2, 0.5, 0.01, 0.08, 'setPatternRotation')
    ] }
  ],
  audio: [{ title: 'Voice reaction', fields: [
    toggle('audioEnabled', 'React to the voice', true, call('setAudioEnabled')('audioEnabled'), { random: false }),
    eyeSet('audioReactivity', 'Reactivity', 0, 3, 0.05, 1, 'setAudioReactivity'),
    eyeSet('pupilResponse', 'Pupil response', 0, 1, 0.01, 0.22, 'setPupilResponse'),
    eyeSet('shimmerResponse', 'Shimmer response', 0, 1, 0.01, 0.35, 'setShimmerResponse'),
    eyeSet('audioSmoothing', 'Smoothing', 0.6, 0.99, 0.01, 0.82, 'setAudioSmoothing')
  ] }]
}

const face = (key, label, min, max, step, value, setter, more) => range(key, label, min, max, step, value, call(setter)(key), more)
const particles = {
  name: 'Particle face',
  renderer: 'particles-face',
  get: (a) => a.getParticlesFace(),
  avatar: [
    { title: 'Colours', fields: [color('color', 'Primary', '#aaccff', call('setColor')('color')), color('secondaryColor', 'Secondary', '#7744dd', call('setSecondaryColor')('secondaryColor'))] },
    { title: 'Appearance', fields: [
      // Bigger than the library's 0.1, which is about a pixel at this size.
      face('particleSize', 'Particle size', 0.02, 0.3, 0.005, 0.16, 'setParticleSize'),
      face('opacity', 'Opacity', 0.1, 1, 0.05, 0.9, 'setOpacity', { random: false }),
      face('faceScale', 'Face', 1.5, 4.5, 0.1, 2.8, 'setFaceScale'),
      face('scale', 'Scale', 0.2, 3, 0.05, 1, 'setScale', { random: false }),
      face('depthSpread', 'Depth', 0.2, 2, 0.05, 1.1, 'setDepthSpread')
    ] },
    { title: 'Motion', fields: [
      face('breathingSpeed', 'Breathing speed', 0.1, 4, 0.1, 1, 'setBreathingSpeed'),
      face('breathingAmplitude', 'Breathing', 0, 0.03, 0.001, 0.006, 'setBreathingAmplitude'),
      face('driftSpeed', 'Drift speed', 0, 2, 0.05, 0.18, 'setDriftSpeed'),
      face('driftAmplitude', 'Drift', 0, 0.02, 0.001, 0.002, 'setDriftAmplitude'),
      face('listeningPulse', 'Listening pulse', 0, 2, 0.05, 0.35, 'setListeningPulse'),
      face('thinkingSpeed', 'Thinking speed', 0.5, 6, 0.1, 1.8, 'setThinkingSpeed')
    ] },
    { title: 'Ambient', fields: [
      face('ambientParticles', 'Particles', 0, 200, 5, 40, 'setAmbientParticles'),
      face('ambientRadius', 'Radius', 1, 10, 0.5, 4.2, 'setAmbientRadius')
    ] }
  ],
  audio: [{ title: 'Speaking', fields: [
    face('mouthAmplitude', 'Mouth', 0, 2, 0.05, 0.7, 'setMouthAmplitude'),
    face('speakingReactivity', 'Reactivity', 0, 3, 0.1, 1.6, 'setSpeakingReactivity')
  ] }]
}

export const AVATARS = { blob, eleven, jarvis, 'black-hole': blackHole, eye, particles }

/** Each avatar's settings, every one of them, at their defaults. */
export const defaults = (id) => Object.fromEntries(fields(id).map((f) => [f.key, f.value]))
export const fields = (id) => ['avatar', 'audio'].flatMap((tab) => AVATARS[id][tab].flatMap((s) => s.fields))

// Templates: LexDictum's, then the library's own, each as the settings it changes.
const blobLook = (l) => {
  const calm = Math.min(1, 1.5 / Math.max(l.spikes.x, l.spikes.y, l.spikes.z))
  return {
    skin: l.skin, colorX: l.colors.x, colorY: l.colors.y, colorZ: l.colors.z, scale: l.scale, opacity: l.opacity, shininess: l.shininess,
    lightIntensity: l.lightIntensity, wireframe: l.wireframe, resolution: l.resolution, breathing: l.breathing,
    ...trio('spikes', l.spikes), ...trio('amplitude', l.amplitude), ...trio('time', l.time), ...trio('rotation', l.rotation), ...trio('orientation', l.orientation),
    // LexDictum's: the more lobes a look has, the less a voice adds, so it keeps the spikes it has at rest.
    reactivity: 1.45 * calm, spikeDensity: 1.18 * calm
  }
}
const trio = (key, { x, y, z }) => ({ [key + 'X']: x, [key + 'Y']: y, [key + 'Z']: z })
const blobPreset = ({ skin = {}, shape = {}, animation = {} }) => ({
  ...(skin.type && { skin: skin.type }),
  ...(skin.colors && { colorX: skin.colors.x, colorY: skin.colors.y, colorZ: skin.colors.z }),
  ...pick(skin, ['opacity', 'shininess', 'lightIntensity', 'wireframe', 'resolution']),
  ...(skin.glassMode !== undefined && { glass: skin.glassMode }),
  ...(shape.scale && { scale: shape.scale }),
  ...(shape.spikes && trio('spikes', shape.spikes)), ...(shape.amplitude && trio('amplitude', shape.amplitude)),
  ...(animation.time && trio('time', animation.time)), ...(animation.rotation && trio('rotation', animation.rotation)),
  ...(animation.breathing !== undefined && { breathing: animation.breathing })
})
const pick = (from, keys) => Object.fromEntries(keys.filter((k) => from[k] !== undefined).map((k) => [k, from[k]]))
const holePreset = ({ colorScheme, colors = {}, core = {}, disk = {}, effects = {}, animation = {} }) => ({
  ...(colorScheme && { colorScheme: colorScheme.preset }), ...colors,
  ...(core.blackHoleRadius && { blackHoleRadius: core.blackHoleRadius }), ...(core.eventHorizonRadius && { eventHorizonRadius: core.eventHorizonRadius }),
  ...pick(core, ['glowIntensity', 'pulseSpeed']),
  ...(disk.innerRadius !== undefined && { diskInnerRadius: disk.innerRadius }), ...(disk.outerRadius && { diskOuterRadius: disk.outerRadius }),
  ...(disk.flowSpeed !== undefined && { diskFlowSpeed: disk.flowSpeed }), ...(disk.noiseScale && { diskNoiseScale: disk.noiseScale }),
  ...(disk.density && { diskDensity: disk.density }), ...(disk.tiltAngle && { diskTilt: Math.round(disk.tiltAngle / RAD) }),
  ...effects, ...pick(animation, ['autoRotate', 'diskRotationSpeed', 'starsRotationSpeed'])
})
const eyePreset = ({ palettePreset, geometry = {}, detail = {}, color = {}, animation = {}, audioEffects = {}, scale }) => ({
  ...(palettePreset && { palettePreset }), ...geometry, ...detail, ...color, ...animation,
  ...(audioEffects.reactivity !== undefined && { audioReactivity: audioEffects.reactivity }),
  ...pick(audioEffects, ['pupilResponse', 'shimmerResponse']), ...(audioEffects.smoothing !== undefined && { audioSmoothing: audioEffects.smoothing }),
  ...(scale && { scale })
})

export const TEMPLATES = [
  ...Object.entries(BLOB).map(([id, l]) => ({ id, name: words(id), avatar: 'blob', values: blobLook(l), colors: [l.colors.x, l.colors.y, l.colors.z] })),
  ...avatarBlobPresets.map((p) => ({ id: `kwami-${p.id}`, name: p.name, avatar: 'blob', values: blobPreset(p.blob), colors: Object.values(p.blob.skin?.colors ?? {}) })),
  ...Object.entries(ELEVEN).map(([id, [darker, lighter]]) => ({ id, name: words(id), avatar: 'eleven', values: { palette: elevenPalettePresets[id] ? id : 'eleven', darker, lighter }, colors: [darker, lighter] })),
  ...Object.entries(JARVIS).map(([id, c]) => ({ id: `lex-${id}`, name: words(id), avatar: 'jarvis', values: { ...c, alert: '#ff3d6e' }, colors: [c.primary, c.secondary, c.accent] })),
  ...Object.entries(jarvisPalettePresets).map(([id, c]) => ({ id, name: words(id), avatar: 'jarvis', values: { palette: id, primary: c.primary, secondary: c.secondary, accent: c.accent, alert: c.alert }, colors: [c.primary, c.secondary, c.accent] })),
  ...avatarBlackHolePresets.map((p) => ({ id: p.id, name: p.name, avatar: 'black-hole', values: holePreset(p.blackHole), colors: Object.values(p.blackHole.colors ?? {}).slice(0, 3) })),
  ...avatarEyeIrisPresets.map((p) => ({ id: p.id, name: p.name, avatar: 'eye', values: eyePreset(p.eyeIris), colors: [p.eyeIris.color?.base, p.eyeIris.color?.secondary, p.eyeIris.color?.accent].filter(Boolean) }))
]

// kwami.io's quick palettes: three colours in harmony, drawn at random.
const hsl = (h, s, l) => {
  h = ((h % 360) + 360) % 360
  s = Math.min(100, s) / 100
  l = Math.min(100, l) / 100
  const k = (n) => (n + h / 30) % 12
  const a = s * Math.min(l, 1 - l)
  const f = (n) => Math.round(255 * (l - a * Math.max(-1, Math.min(k(n) - 3, 9 - k(n), 1)))).toString(16).padStart(2, '0')
  return `#${f(0)}${f(8)}${f(4)}`
}
const r = (lo, span) => lo + Math.random() * span
export const PALETTES = {
  complementary: () => { const h = r(0, 360), s = r(60, 30), l = r(45, 20); return [hsl(h, s, l), hsl(h + 180, s, l), hsl(h + 180, s * 0.7, l + 15)] },
  analogous: () => { const h = r(0, 360), s = r(55, 35), l = r(45, 20); return [hsl(h, s, l), hsl(h + 30, s, l + 5), hsl(h - 30, s, l - 5)] },
  triadic: () => { const h = r(0, 360), s = r(60, 30), l = r(50, 15); return [hsl(h, s, l), hsl(h + 120, s, l), hsl(h + 240, s, l)] },
  split: () => { const h = r(0, 360), s = r(60, 30), l = r(50, 15); return [hsl(h, s, l), hsl(h + 150, s, l), hsl(h + 210, s, l)] },
  mono: () => { const h = r(0, 360), s = r(50, 40); return [hsl(h, s, r(30, 15)), hsl(h, s * 0.8, r(50, 10)), hsl(h, s * 0.6, r(70, 10))] },
  warm: () => { const h = r(0, 60), s = r(65, 30), l = r(50, 15); return [hsl(h, s, l), hsl(h + r(20, 20), s, l + 5), hsl(h + r(-10, 10), s * 0.9, l - 5)] },
  cool: () => { const h = r(180, 80), s = r(55, 35), l = r(45, 20); return [hsl(h, s, l), hsl(h + r(25, 20), s, l + 5), hsl(h + r(-20, 15), s * 0.85, l - 5)] },
  pastel: () => { const a = r(0, 360), b = a + r(60, 60), c = b + r(60, 60); return [hsl(a, r(40, 20), r(80, 10)), hsl(b, r(35, 25), r(78, 12)), hsl(c, r(38, 22), r(82, 8))] },
  vibrant: () => { const a = r(0, 360), b = a + r(90, 60), c = b + r(90, 60); return [hsl(a, r(85, 15), r(50, 10)), hsl(b, r(80, 20), r(52, 10)), hsl(c, r(82, 18), r(48, 12))] },
  sunset: () => [hsl(r(15, 20), r(80, 20), r(55, 15)), hsl(r(330, 30), r(70, 25), r(60, 15)), hsl(r(270, 40), r(50, 30), r(45, 20))],
  ocean: () => [hsl(r(200, 20), r(70, 25), r(45, 15)), hsl(r(175, 25), r(60, 30), r(50, 15)), hsl(r(210, 30), r(55, 35), r(55, 20))],
  forest: () => [hsl(r(90, 40), r(40, 35), r(35, 20)), hsl(r(30, 20), r(35, 30), r(30, 20)), hsl(r(70, 50), r(45, 30), r(45, 20))]
}

/** A field's value at random: within its range, one of its options, any colour. */
export function random(f) {
  if (f.kind === 'range') return Math.round((f.min + Math.random() * (f.max - f.min)) / f.step) * f.step
  if (f.kind === 'toggle') return Math.random() < 0.5
  if (f.kind === 'choice') return f.options[Math.floor(Math.random() * f.options.length)][0]
  if (f.kind === 'color') return hsl(r(0, 360), r(50, 45), r(40, 35))
  return f.value
}
