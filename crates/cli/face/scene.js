// What's behind Kwami, the same for every avatar, as kwami.io's Scene panel has it: a picture, video
// or HDRI, a colour overlay over it (solid, linear, radial or orbs) and the library's star field.
// Pictures and videos are layers under the canvas; an HDRI is the 3D scene's own background.

import { EquirectangularReflectionMapping } from 'three'
import { HDRLoader } from 'three/examples/jsm/loaders/HDRLoader.js'
import { HDRIS, IMAGES, VIDEOS } from './gallery.js'

const range = (key, label, min, max, step, value, set, more = {}) => ({ key, label, kind: 'range', min, max, step, value, set, ...more })
const choice = (key, label, options, value, set, more = {}) => ({ key, label, kind: 'choice', options, value, set, ...more })
const color = (key, label, value, set) => ({ key, label, kind: 'color', value, set })
const toggle = (key, label, value, set, more = {}) => ({ key, label, kind: 'toggle', value, set, ...more })
const text = (key, label, value, max, set) => ({ key, label, kind: 'text', value, max, set })
const listed = (rows) => rows.map(([id, name]) => [id, name])
const url = (rows, id) => rows.find((row) => row[0] === id)?.[2] ?? ''

// The layers, under the canvas: the picture or video, then the overlay.
const layer = () => {
  const div = document.createElement('div')
  div.style.cssText = 'position:fixed;inset:0;pointer-events:none;z-index:-1'
  document.body.prepend(div)
  return div
}
const overlay = layer()
const back = layer()
const video = document.createElement('video')
Object.assign(video, { muted: true, loop: true, autoplay: true, playsInline: true })
video.style.cssText = 'width:100%;height:100%;display:none'
back.append(video)
const loader = new HDRLoader()
let hdri = { url: '', texture: null }

/** The picture, video or HDRI asked for: one's own address or path over the gallery's. */
function media(avatar, v) {
  const fit = { cover: 'cover', contain: 'contain', stretch: '100% 100%' }[v.fit]
  const own = v.mediaUrl.trim()
  const address = (gallery) => (own ? (own.startsWith('/') ? `file://${own}` : own) : gallery)
  const image = v.mediaType === 'image' ? address(url(IMAGES, v.image)) : ''
  back.style.background = image ? `center / ${fit} no-repeat url(${JSON.stringify(image)})` : ''
  back.style.opacity = v.mediaOpacity
  const playing = v.mediaType === 'video' ? address(url(VIDEOS, v.video)) : ''
  if (video.getAttribute('src') !== playing) {
    if (playing) video.src = playing
    else video.removeAttribute('src')
  }
  video.style.display = playing ? 'block' : 'none'
  video.style.objectFit = v.fit === 'stretch' ? 'fill' : v.fit
  if (playing) void video.play().catch(() => {})
  else video.pause()
  const scene = avatar.getScene().scene
  const wanted = v.mediaType === 'hdri' ? address(url(HDRIS, v.hdri)) : ''
  if (wanted !== hdri.url) {
    hdri.texture?.dispose()
    hdri = { url: wanted, texture: null }
    scene.background = null
    if (wanted) {
      loader.load(wanted, (texture) => {
        if (hdri.url !== wanted) return texture.dispose()
        texture.mapping = EquirectangularReflectionMapping
        hdri.texture = texture
        scene.background = texture
      })
    }
  }
  if (hdri.texture) scene.background = hdri.texture
  scene.backgroundIntensity = v.hdriIntensity
  scene.backgroundBlurriness = v.hdriBlur
  scene.backgroundRotation.set(0, (v.hdriRotation * Math.PI) / 180, 0)
}

const ORBS = [1, 2, 3]
/** The overlay as CSS: one colour, a gradient through three stops, or soft orbs. */
function tint(_, v) {
  const stops = [1, 2, 3].map((n) => `${v[`stop${n}`]} ${v[`stop${n}At`]}%`).join(', ')
  overlay.style.background = {
    off: '',
    solid: v.solidColor,
    linear: `linear-gradient(${v.angle}deg, ${stops})`,
    radial: `radial-gradient(circle ${v.radialSize}vmax at ${v.centerX}% ${v.centerY}%, ${stops})`,
    orbs: ORBS.map((n) => {
      const hex = Math.round(v[`orb${n}Opacity`] * 255).toString(16).padStart(2, '0')
      const edge = Math.max(1, 100 - v[`orb${n}Softness`])
      return `radial-gradient(circle ${v[`orb${n}Size`] / 2}vmax at ${v[`orb${n}X`]}% ${v[`orb${n}Y`]}%, ${v[`orb${n}Color`]}${hex} ${edge}%, transparent)`
    }).join(', ')
  }[v.overlay]
  overlay.style.opacity = v.overlayOpacity
  overlay.style.mixBlendMode = v.blend
}

const stars = (avatar, v) => {
  const scene = avatar.getScene()
  scene.setStarFieldEnabled(v.stars)
  if (v.stars) {
    scene.setStarFieldConfig({ count: v.starCount, fieldRadius: v.starRadius, twinkleSpeed: v.twinkle, rotationSpeed: v.starRotation, minSize: v.starMin, maxSize: v.starMax })
  }
}

const orb = (n, [x, y, size, value]) => [
  range(`orb${n}X`, `Orb ${n} across`, 0, 100, 1, x, tint),
  range(`orb${n}Y`, `Orb ${n} down`, 0, 100, 1, y, tint),
  range(`orb${n}Size`, `Orb ${n} size`, 10, 100, 1, size, tint),
  color(`orb${n}Color`, `Orb ${n} colour`, value, tint),
  range(`orb${n}Opacity`, `Orb ${n} opacity`, 0, 1, 0.05, [0.7, 0.6, 0.5][n - 1], tint),
  range(`orb${n}Softness`, `Orb ${n} softness`, 0, 100, 1, [80, 75, 85][n - 1], tint)
]

export const SCENE = [
  { title: 'Background', fields: [
    choice('mediaType', 'Show', [['none', 'Nothing: the glass'], ['image', 'A picture'], ['video', 'A video'], ['hdri', 'An HDRI around it']], 'none', media),
    choice('image', 'Picture', listed(IMAGES), IMAGES[0][0], media, { listed: true }),
    choice('video', 'Video', listed(VIDEOS), VIDEOS[0][0], media, { listed: true }),
    choice('hdri', 'HDRI', listed(HDRIS), HDRIS[0][0], media, { listed: true }),
    text('mediaUrl', 'Own address or path', '', 500, media),
    choice('fit', 'Fit', [['cover', 'Cover'], ['contain', 'Contain'], ['stretch', 'Stretch']], 'cover', media),
    range('mediaOpacity', 'Opacity', 0, 1, 0.05, 1, media, { random: false }),
    range('hdriIntensity', 'HDRI brightness', 0, 3, 0.05, 1, media),
    range('hdriRotation', 'HDRI turn', 0, 360, 1, 0, media, { unit: '°' }),
    range('hdriBlur', 'HDRI blur', 0, 1, 0.05, 0, media)
  ] },
  { title: 'Overlay', palettes: true, fields: [
    choice('overlay', 'Overlay', [['off', 'Off'], ['solid', 'Solid'], ['linear', 'Linear'], ['radial', 'Radial'], ['orbs', 'Orbs']], 'off', tint),
    color('solidColor', 'Solid colour', '#0a0a15', tint),
    color('stop1', 'Stop 1', '#050508', tint), range('stop1At', 'Stop 1 at', 0, 100, 1, 0, tint, { unit: '%' }),
    color('stop2', 'Stop 2', '#0a0a12', tint), range('stop2At', 'Stop 2 at', 0, 100, 1, 50, tint, { unit: '%' }),
    color('stop3', 'Stop 3', '#000000', tint), range('stop3At', 'Stop 3 at', 0, 100, 1, 100, tint, { unit: '%' }),
    range('angle', 'Angle', 0, 360, 1, 180, tint, { unit: '°' }),
    range('centerX', 'Centre across', 0, 100, 1, 50, tint, { unit: '%' }),
    range('centerY', 'Centre down', 0, 100, 1, 50, tint, { unit: '%' }),
    range('radialSize', 'Radial size', 0, 200, 1, 120, tint, { unit: '%' }),
    ...orb(1, [25, 30, 55, '#1a3a6e']), ...orb(2, [75, 65, 50, '#4a1a5e']), ...orb(3, [50, 50, 65, '#0e2a4a']),
    range('overlayOpacity', 'Opacity', 0, 1, 0.05, 1, tint, { random: false }),
    choice('blend', 'Blend', [['normal', 'Normal'], ['multiply', 'Multiply'], ['screen', 'Screen'], ['overlay', 'Overlay'], ['soft-light', 'Soft light']], 'normal', tint)
  ] },
  { title: 'Star field', fields: [
    toggle('stars', 'Stars', false, stars),
    range('starCount', 'Count', 1000, 20000, 500, 7000, stars),
    range('starRadius', 'Field radius', 200, 1000, 10, 500, stars),
    range('twinkle', 'Twinkle', 0, 5, 0.1, 1.4, stars),
    range('starRotation', 'Rotation', 0, 0.002, 0.00005, 0.00025, stars),
    range('starMin', 'Smallest', 0.1, 3, 0.1, 0.6, stars),
    range('starMax', 'Largest', 0.5, 6, 0.1, 3, stars)
  ] },
  { title: 'Reset', fields: [{ key: 'resetScene', label: 'Back to the glass', kind: 'action', value: null, set: null }] }
]
