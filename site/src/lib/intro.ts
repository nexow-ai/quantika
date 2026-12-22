// The opening intro's timeline and its sound, as the app's (desktop/src/intro.rs): the picture is
// drawn by scripts/intro.ts.

/** How long it lasts, in seconds. */
export const LENGTH = 3.0;
/** When the cyan edge flashes, the wordmark is written, it glitches and the scan passes, in seconds. */
export const FLASH = 0.98;
export const WRITE = [1.05, 1.6];
export const GLITCHES = [[1.62, 1.68], [1.74, 1.77], [1.83, 1.87]];
export const SCAN = [1.7, 2.1];
/** When the status line is typed, in seconds. */
export const TYPE = [1.65, 2.0];
/** The sound's samples a second. */
export const RATE = 44100;

/** From 0 to 1 as `t` does, slowing at the end. */
export const ease = (t: number) => 1 - (1 - Math.min(1, Math.max(0, t))) ** 3;
/** A number from 0 to 1 that looks random, the same for the same seed: the app's `noise`. */
export function noise(seed: number) {
  let x = (Math.imul(seed, 0x9e3779b9) ^ 0x85ebca6b) >>> 0;
  x = Math.imul(x ^ (x >>> 15), 0x2c1b3c6d) >>> 0;
  x = Math.imul(x ^ (x >>> 12), 0x297a2d39) >>> 0;
  return ((x ^ (x >>> 15)) >>> 0) / 0xffffffff;
}

/** A resonant state-variable filter: one step gives its low-pass and its band-pass. */
function filter() {
  let low = 0;
  let band = 0;
  return (input: number, cutoff: number, damping: number) => {
    const tune = 2 * Math.sin((Math.PI * cutoff) / RATE);
    low += tune * band;
    band += tune * (input - low - damping * band);
    return [low, band];
  };
}

/**
 * The sound, timed to the picture, of a ship's computer waking: a hum swelling as its filter
 * opens and a warp rising, data chattering as the facets lock and the wordmark is written, a deep
 * pulse, a choir sliding from "oo" to "ah" and a crystal bell when the edge flashes, a sonar ping
 * for the scan and two notes up for "systems online", all in a wide space. One channel at `RATE`,
 * peaking at 0.85.
 */
export function sound() {
  const TAU = 2 * Math.PI;
  const out = new Float32Array(Math.floor(RATE * LENGTH));
  const add = (from: number, to: number, voice: (t: number) => number) => {
    const last = Math.min(Math.floor(to * RATE), out.length);
    for (let at = Math.floor(from * RATE); at < last; at++) out[at] += voice(at / RATE - from);
  };
  /** Detuned saws, summed: the raw stuff of the hum and the choir. */
  const saws = (freqs: number[]) => {
    const phases = freqs.map(() => 0);
    return () => {
      let sum = 0;
      freqs.forEach((freq, i) => {
        phases[i] = (phases[i] + freq / RATE) % 1;
        sum += 2 * phases[i] - 1;
      });
      return sum;
    };
  };
  // The hum: saws a fifth apart under a resonant filter opening up to the flash and closing
  // behind it, over a sub.
  const hum = saws([110, 110.6, 164.8, 165.3]);
  const humFilter = filter();
  add(0, LENGTH, (t) => {
    const swell = t < FLASH ? t / FLASH : Math.exp(-(t - FLASH) / 1.2);
    const [low] = humFilter(hum(), 140 + 2200 * swell * swell, 0.3);
    return (0.05 * low + 0.12 * Math.sin(TAU * 55 * t)) * Math.max(swell, 0.25) * Math.min(1, t / 0.3);
  });
  // The warp: noise through a narrow band sweeping up, cut at the flash.
  const warp = filter();
  add(0, FLASH, (t) => {
    const [, band] = warp(2 * noise(Math.floor(t * RATE)) - 1, 250 * 24 ** (t / FLASH), 0.1);
    return 0.03 * band * (t / FLASH) ** 3 * Math.min(1, (FLASH - t) / 0.02);
  });
  // The computer thinking: quick blips at random notes of a pentatonic scale.
  const scale = [0, 3, 5, 7, 10, 12, 15, 17, 19, 22];
  for (let at = 0.3, blip = 1_000_003; at < WRITE[1]; blip += 3) {
    const note = 1046.5 * 2 ** (scale[Math.floor(noise(blip) * 9.99)] / 12);
    const length = 0.03 + 0.03 * noise(blip + 1);
    add(at, at + length, (t) => {
      const gate = Math.min(1, t / 0.003) * Math.min(1, Math.max(0, (length - t) / 0.005));
      return 0.03 * gate * (Math.sin(TAU * note * t) + 0.25 * Math.sin(3 * TAU * note * t));
    });
    at += length + 0.01 + 0.05 * noise(blip + 2);
  }
  // The flash: a pulse falling deep.
  let pulse = 0;
  add(FLASH, LENGTH, (t) => {
    pulse = (pulse + (32 + 60 * Math.exp(-t / 0.15)) / RATE) % 1;
    return 0.45 * Math.sin(TAU * pulse) * Math.exp(-t / 0.6) * Math.min(1, t / 0.005);
  });
  // The choir: an A chord of saws through three formants gliding from "oo" to "ah".
  const chord = saws([220, 220.8, 329.6, 330.5, 440, 441.1]);
  const formants = ([[300, 800, 1], [870, 1150, 0.6], [2240, 2900, 0.3]] as const).map(
    ([from, to, gain]) => [from, to, gain, filter()] as const,
  );
  add(FLASH, LENGTH, (t) => {
    const raw = chord();
    const open = ease(t / 0.5);
    let voice = 0;
    for (const [from, to, gain, run] of formants) voice += gain * run(raw, from + (to - from) * open, 0.15)[1];
    return 0.012 * voice * Math.min(1, t / 0.15) * Math.exp(-t / 1.0);
  });
  // The bell: frequency modulation at an odd ratio, its brightness dying first.
  add(FLASH, LENGTH, (t) => {
    const bend = 4 * Math.exp(-t / 0.25) * Math.sin(TAU * 1760 * 1.4 * t);
    return 0.07 * Math.sin(TAU * 1760 * t + bend) * Math.exp(-t / 0.8) * Math.min(1, t / 0.002);
  });
  // The scan: a sonar ping.
  add(SCAN[0], LENGTH, (t) => 0.08 * Math.sin(TAU * 1975.5 * t) * Math.exp(-t / 0.3) * Math.min(1, t / 0.002));
  // Systems online: two notes up, a fourth apart.
  for (const [at, note] of [[TYPE[1] + 0.02, 1318.5], [TYPE[1] + 0.14, 1760]]) {
    add(at, LENGTH, (t) => 0.06 * Math.sin(TAU * note * t) * Math.exp(-t / 0.35) * Math.min(1, t / 0.004));
  }
  // Space: a reverb of four damped combs and two all-passes, then an echo.
  let wet = new Float32Array(out.length);
  for (const seconds of [0.0297, 0.0371, 0.0411, 0.0437]) {
    const delay = Math.floor(seconds * RATE);
    const comb = new Float32Array(out.length);
    let damped = 0;
    for (let at = delay; at < out.length; at++) {
      damped += 0.4 * (comb[at - delay] - damped);
      comb[at] = out[at] + 0.84 * damped;
      wet[at] += 0.25 * comb[at];
    }
  }
  for (const seconds of [0.005, 0.0017]) {
    const delay = Math.floor(seconds * RATE);
    const input = wet;
    wet = Float32Array.from(input);
    for (let at = delay; at < wet.length; at++) wet[at] = -0.7 * input[at] + input[at - delay] + 0.7 * wet[at - delay];
  }
  const delay = Math.floor(0.23 * RATE);
  for (let at = 0; at < out.length; at++) {
    out[at] += 0.5 * wet[at];
    if (at >= delay) out[at] += 0.3 * out[at - delay];
  }
  // Nothing over full scale, and a quiet end.
  let peak = 1e-6;
  for (const s of out) peak = Math.max(peak, Math.abs(s));
  const fade = 0.08 * RATE;
  return out.map((s, at) => ((s * 0.85) / peak) * Math.min(1, (out.length - at) / fade));
}
