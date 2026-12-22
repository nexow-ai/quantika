// The opening intro's timeline and its sound, as the app's (desktop/src/intro.rs): the picture is
// drawn by scripts/intro.ts.

/** How long it lasts, in seconds. */
export const LENGTH = 3.0;
/** When the cyan edge flashes, the wordmark is written, it glitches and the scan passes, in seconds. */
export const FLASH = 0.98;
export const WRITE = [1.05, 1.6];
export const GLITCHES = [[1.62, 1.68], [1.74, 1.77], [1.83, 1.87]];
export const SCAN = [1.7, 2.1];
/** The sound's samples a second. */
export const RATE = 44100;

/**
 * The sound, timed to the picture: a charge rising as the line comes on, air rushing, a click as
 * each facet locks, a deep hit and a bright chord when the edge flashes, a blip a letter, crackles
 * as it glitches, a glide as it's scanned, and an echo. One channel at `RATE`, peaking at 0.85.
 */
export function sound() {
  const TAU = 2 * Math.PI;
  const out = new Float32Array(Math.floor(RATE * LENGTH));
  const add = (from: number, to: number, voice: (t: number) => number) => {
    const last = Math.min(Math.floor(to * RATE), out.length);
    for (let at = Math.floor(from * RATE); at < last; at++) out[at] += voice(at / RATE - from);
  };
  /** Noise from -1 to 1, the app's xorshift. */
  const noise = (seed: number) => () => {
    seed = (seed ^ (seed << 13)) >>> 0;
    seed = (seed ^ (seed >>> 17)) >>> 0;
    seed = (seed ^ (seed << 5)) >>> 0;
    return (seed / 0xffffffff) * 2 - 1;
  };
  // The charge: two voices a fifth apart, sweeping up, louder as they go, cut as the facets come.
  for (const [ratio, gain] of [[1, 0.16], [1.5, 0.08]]) {
    let phase = 0;
    add(0, 0.62, (t) => {
      phase = (phase + (ratio * 110 * 8 ** (t / 0.6)) / RATE) % 1;
      const wave = Math.sin(TAU * phase) + 0.3 * Math.sin(2 * TAU * phase);
      return gain * wave * (t / 0.6) ** 2 * Math.min(1, Math.max(0, (0.62 - t) / 0.06));
    });
  }
  // Air rushing: noise, brighter as it rises, gone by the flash.
  const air = noise(0x9e3779b9);
  let low = 0;
  add(0, 0.95, (t) => {
    low += (0.03 + 0.25 * (t / 0.95)) * (air() - low);
    return 0.22 * low * Math.sin((Math.PI * t) / 0.95) ** 2;
  });
  // Each facet locking in: a short metallic click, a little higher each time.
  for (let i = 0; i < 5; i++) {
    const at = 0.56 + 0.08 * i;
    const freq = 2600 + 180 * i;
    add(at, at + 0.08, (t) => 0.09 * (Math.sin(TAU * freq * t) + 0.5 * Math.sin(TAU * freq * 1.47 * t)) * Math.exp(-t / 0.018));
  }
  // The flash: a hit that falls in pitch, and a bright chord, each note beating with a twin.
  let hit = 0;
  add(FLASH, LENGTH, (t) => {
    hit = (hit + (36 + 40 * Math.exp(-t / 0.12)) / RATE) % 1;
    return 0.55 * Math.sin(TAU * hit) * Math.exp(-t / 0.45) * Math.min(1, t / 0.004);
  });
  for (const [note, gain] of [[880, 0.07], [1318.5, 0.06], [1760, 0.05], [2217.5, 0.04], [2637, 0.03]]) {
    add(FLASH, LENGTH, (t) => {
      const pair = Math.sin(TAU * note * t) + Math.sin(TAU * (note + 2.5) * t);
      return gain * pair * (1 + 0.25 * Math.sin(TAU * 7 * t)) * Math.exp(-t / 0.6) * Math.min(1, t / 0.006);
    });
  }
  // A blip a letter, up a pentatonic scale, as the wordmark is written.
  const letters = [1046.5, 1174.7, 1318.5, 1568, 1760, 2093, 2349.3, 2637];
  letters.forEach((note, i) => {
    const at = WRITE[0] + ((WRITE[1] - WRITE[0]) * i) / letters.length;
    add(at, at + 0.07, (t) => 0.05 * Math.sin(TAU * note * t) * Math.exp(-t / 0.02));
  });
  // The wordmark torn: crackles of crushed noise, held for a few samples at a time.
  const crackle = noise(0x12345678);
  for (const [from, to] of GLITCHES) {
    let held = 0;
    add(from, to + 0.02, (t) => {
      const n = crackle();
      if (Math.floor(t * RATE) % 9 === 0) held = Math.sign(n);
      return 0.08 * held * (1 - t / (to + 0.02 - from));
    });
  }
  // The scan: a soft tone gliding up.
  let glide = 0;
  add(SCAN[0], SCAN[1], (t) => {
    const p = t / (SCAN[1] - SCAN[0]);
    glide = (glide + (520 + 700 * p) / RATE) % 1;
    return 0.04 * Math.sin(TAU * glide) * Math.sin(Math.PI * p);
  });
  // Space: an echo, then nothing over full scale, and a quiet end.
  const delay = Math.floor(0.17 * RATE);
  for (let at = delay; at < out.length; at++) out[at] += 0.3 * out[at - delay];
  let peak = 1e-6;
  for (const s of out) peak = Math.max(peak, Math.abs(s));
  const fade = 0.08 * RATE;
  return out.map((s, at) => ((s * 0.85) / peak) * Math.min(1, (out.length - at) / fade));
}
