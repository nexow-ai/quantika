// Kwami's looks: the kwami app's own blob first, then LexDictum's templates (its
// shared/utils/lex-avatar.ts): Kwami's, Jarvis's and the ElevenLabs orb's.

/** The kwami app's blob: the library's radial skin in pink, green and violet. */
const APP = {
  skin: 'radial',
  colors: { x: '#ff0066', y: '#00ff66', z: '#6600ff' },
  scale: 3.2,
  spikes: { x: 3.1, y: 3.6, z: 2.8 },
  amplitude: { x: 0.95, y: 1, z: 0.88 },
  time: { x: 1, y: 1, z: 1 },
  rotation: { x: 0.002, y: 0.003, z: 0.001 },
  orientation: { x: 0, y: 0, z: 0 },
  breathing: 0.035,
  shininess: 50,
  lightIntensity: 0,
  opacity: 1,
  wireframe: false,
  resolution: 180
}

/** The library's Cotton Candy: a see-through banded wire mesh that swirls. LexDictum's Kwami looks are this in other colours and skins. */
const RECIPE = {
  skin: 'banded',
  scale: 3.2,
  spikes: { x: 1.2, y: 1, z: 0.95 },
  amplitude: { x: 3.6, y: 1.3, z: 0.9 },
  time: { x: 7.3, y: 0.1, z: 6.5 },
  rotation: { x: 0.003, y: 0.002, z: 0.004 },
  orientation: { x: 22, y: 260, z: 260 },
  breathing: 0.025,
  shininess: 176,
  lightIntensity: 1.6,
  opacity: 0.15,
  wireframe: true,
  resolution: 200
}

const kwami = (x, y, z, look = {}) => ({ ...RECIPE, colors: { x, y, z }, ...look })
/** The lit skins only read as solids: see-through wire turns them to mud. */
const solid = { opacity: 1, wireframe: false }
/** Urchins: many more lobes, pushed out evenly and flowing slower, so they read as spikes. */
const spiky = (lobes) => ({ spikes: { x: lobes, y: lobes * 0.9, z: lobes * 1.1 }, amplitude: { x: 1.8, y: 1.8, z: 1.8 }, time: { x: 3, y: 2, z: 3 } })

export const BLOB = {
  'kwami': APP,
  'cotton-candy': kwami('#ffb6c1', '#87ceeb', '#dda0dd'),
  'aurora': kwami('#7cf5c8', '#5b8cff', '#c58bff'),
  'ember': kwami('#ffb36b', '#ff5e7e', '#ffd86b'),
  'glacier': kwami('#bfe9ff', '#7fb2ff', '#e6f7ff'),
  'matcha': kwami('#b8e986', '#6fcf97', '#f2f7a1'),
  'lavender': kwami('#c3b1e1', '#9f86c0', '#f1d1f5'),
  'midnight': kwami('#6366f1', '#0ea5e9', '#a855f7'),
  'opal': kwami('#ffb6c1', '#87ceeb', '#dda0dd', { skin: 'iridescent', ...solid }),
  'soap-bubble': kwami('#ffb6c1', '#87ceeb', '#dda0dd', { skin: 'iridescent' }),
  'chromatic': kwami('#00f5d4', '#9b5de5', '#f15bb5', { skin: 'spiral' }),
  'chrome': kwami('#eef2ff', '#6b7280', '#ffffff', { skin: 'chrome', ...solid }),
  'liquid-gold': kwami('#ffd27a', '#a16207', '#fff4d6', { skin: 'chrome', ...solid }),
  'cobalt': kwami('#a5b4fc', '#1e1b4b', '#e0e7ff', { skin: 'metallic', ...solid }),
  'neon-plasma': kwami('#ff3cac', '#784ba0', '#2b86c5', { skin: 'plasma' }),
  'hologram': kwami('#7df9ff', '#b388ff', '#ff80ab', { skin: 'hologram' }),
  'gummy': kwami('#3ddc97', '#0b6e4f', '#c7f9cc', { skin: 'jade', ...solid }),
  'pop-art': kwami('#00bbf9', '#f15bb5', '#fee440', { skin: 'halftone' }),
  'zebra': kwami('#f8fafc', '#0f172a', '#94a3b8', { skin: 'striped', ...solid }),
  'marble': kwami('#f5f5f4', '#57534e', '#d6b98c', { skin: 'marble', ...solid }),
  'terracotta': kwami('#e2725b', '#8c3b2a', '#f4c7a1', { skin: 'clay', ...solid }),
  'wax': kwami('#ffcf99', '#ff7a59', '#fff1d6', { skin: 'subsurface', ...solid }),
  'cartoon': kwami('#ff6b6b', '#4d96ff', '#ffd93d', { skin: 'toon-matcap', ...solid }),
  'comic-ink': kwami('#fef08a', '#111827', '#f97316', { skin: 'outlined', ...solid }),
  'terraces': kwami('#2dd4bf', '#155e75', '#fde68a', { skin: 'stepped', ...solid }),
  'ghost': kwami('#e0f2fe', '#38bdf8', '#ffffff', { skin: 'fresnel' }),
  'thistle': kwami('#d8b4fe', '#7e22ce', '#f0abfc', spiky(5)),
  'static': kwami('#7df9ff', '#b388ff', '#ff80ab', { skin: 'hologram', ...spiky(7) }),
  'magma': kwami('#ff4d00', '#7f1d1d', '#ffd166', { skin: 'plasma', ...spiky(4) }),
  'sea-urchin': kwami('#6d28d9', '#1e1b4b', '#c4b5fd', { skin: 'metallic', ...solid, ...spiky(7) }),
  'cactus': kwami('#4ade80', '#14532d', '#d9f99d', { skin: 'jade', ...solid, ...spiky(6) }),
  'durian': kwami('#d9e021', '#6b7a0f', '#f7f3a1', { skin: 'clay', ...solid, ...spiky(6.5) }),
  'morning-star': kwami('#e5e7eb', '#374151', '#ffffff', { skin: 'chrome', ...solid, ...spiky(6) }),
  'pufferfish': kwami('#fde047', '#fb923c', '#fef9c3', { skin: 'toon-matcap', ...solid, ...spiky(5) })
}

/** Jarvis's: bright lines, a dim structure and near-white highlights, one for each of LexDictum's themes. */
export const JARVIS = {
  tinta: { primary: '#fcd05b', secondary: '#8a6a1c', accent: '#fff6dc' },
  aurora: { primary: '#22d3ee', secondary: '#7c5cd6', accent: '#e6fffb' },
  oceano: { primary: '#38bdf8', secondary: '#1d4ed8', accent: '#e0f6ff' },
  atardecer: { primary: '#fb923c', secondary: '#be185d', accent: '#fff1e0' },
  esmeralda: { primary: '#34d399', secondary: '#3f7d14', accent: '#e8fff4' },
  violeta: { primary: '#a78bfa', secondary: '#a21caf', accent: '#f3edff' },
  fuego: { primary: '#f87171', secondary: '#b45309', accent: '#ffe9e0' },
  rosa: { primary: '#f472b6', secondary: '#9d4edd', accent: '#ffe8f4' },
  oro: { primary: '#fbbf24', secondary: '#92400e', accent: '#fff8db' },
  grafito: { primary: '#cbd5e1', secondary: '#475569', accent: '#ffffff' }
}

/** The orb's: the darker and the lighter end of its ramp, the library's elevenPalettePresets. */
export const ELEVEN = {
  eleven: ['#cadcfc', '#a0b9d1'],
  sand: ['#f6e7d8', '#e0cfc2'],
  silver: ['#e5e7eb', '#9ca3af'],
  ocean: ['#1e6fd9', '#7cc4ff'],
  sunset: ['#f97316', '#fcd34d'],
  mint: ['#10b981', '#a7f3d0'],
  violet: ['#7c3aed', '#c4b5fd'],
  rose: ['#e11d48', '#fda4af']
}
