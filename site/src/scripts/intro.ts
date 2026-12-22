// The app's opening intro (desktop/src/intro.rs) over the home page: a HUD frames it, the cube's
// facets fly in and lock, its cyan edge flashes with a ring and sparks, the wordmark is written in
// and glitches, a scan passes over it and the tagline is typed, then it all fades to the page.
// Once a visit, never with reduced motion. The first click plays its sound, from where the
// picture is, as browsers keep sound until one; the next click, a key or a scroll ends it.
import LOGO from '../../../assets/brand/logo-dark.svg?raw';
import { FLASH, GLITCHES, LENGTH, RATE, SCAN, WRITE, sound } from '../lib/intro.ts';

/** When it starts fading out. */
const OUT = LENGTH - 0.45;
const CYAN = '91 233 245';
/** The facets' lines in `LOGO`, as they come in, each with where it comes from in the logo's heights. */
const FACETS: [number, [number, number]][] = [
  [5, [0, -1.2]],
  [6, [-1.4, -0.2]],
  [3, [1.4, 0.4]],
  [2, [-0.8, 1.2]],
  [4, [0, 0]],
];
const GLOW = 7;
const WORDMARK = 8;
const TYPE = [1.65, 2.0];
const TAGLINE = 'A L G O R I T H M I C   ·   A G E N T I C   ·   T R A D I N G';
const STATUS = `QUANTIKA v${document.body.dataset.version ?? ''}  //  SYSTEMS ONLINE`;
const HINT = '▶ CLICK FOR SOUND';
const SPARKS = 110;
/** The logo's viewBox: 1218 by 244, from 78 down. */
const LOGO_W = 1218;
const LOGO_H = 244;
const SEEN = 'quantika.intro';

/** From 0 to 1 as `t` does, slowing at the end. */
const ease = (t: number) => 1 - (1 - Math.min(1, Math.max(0, t))) ** 3;
/** A number from 0 to 1 that looks random, the same for the same seed: the app's sparks. */
function noise(seed: number) {
  let x = (Math.imul(seed, 0x9e3779b9) ^ 0x85ebca6b) >>> 0;
  x = Math.imul(x ^ (x >>> 15), 0x2c1b3c6d) >>> 0;
  x = Math.imul(x ^ (x >>> 12), 0x297a2d39) >>> 0;
  return ((x ^ (x >>> 15)) >>> 0) / 0xffffffff;
}

/** A canvas `w` by `h` pixels and its pen. */
function sheet(w: number, h: number): [HTMLCanvasElement, CanvasRenderingContext2D] {
  const c = document.createElement('canvas');
  c.width = Math.max(1, Math.ceil(w));
  c.height = Math.max(1, Math.ceil(h));
  return [c, c.getContext('2d')!];
}

/** One of the logo's lines alone, drawn `w` pixels wide, in `tint` if there's one. */
async function layer(line: number, w: number, tint?: string) {
  const lines = LOGO.split('\n');
  const h = (w * LOGO_H) / LOGO_W;
  const svg = `${lines[0].replace('<svg ', `<svg width="${w}" height="${h}" `)}\n${lines[1]}\n${lines[line]}\n</svg>`;
  const img = new Image();
  img.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
  await img.decode();
  const [c, pen] = sheet(w, h);
  pen.drawImage(img, 0, 0, c.width, c.height);
  if (tint) {
    pen.globalCompositeOperation = 'source-in';
    pen.fillStyle = tint;
    pen.fillRect(0, 0, c.width, c.height);
  }
  return c;
}

/** A soft dot for the sparks, white at the head or cyan in the trail. */
function dot(color: string) {
  const [c, pen] = sheet(16, 16);
  const g = pen.createRadialGradient(8, 8, 0, 8, 8, 8);
  g.addColorStop(0, `rgb(${color})`);
  g.addColorStop(0.35, `rgb(${color} / .45)`);
  g.addColorStop(1, `rgb(${color} / 0)`);
  pen.fillStyle = g;
  pen.fillRect(0, 0, 16, 16);
  return c;
}

async function play() {
  const dpr = Math.min(2, window.devicePixelRatio || 1);
  let W = innerWidth;
  let H = innerHeight;
  const logoW = Math.min(1100, W < 800 ? 0.86 * W : 0.42 * W);
  const logoH = (logoW * LOGO_H) / LOGO_W;
  const px = logoW * dpr;
  const [facets, glow, wordmark, red, cyan] = await Promise.all([
    Promise.all(FACETS.map(([line]) => layer(line, px))),
    layer(GLOW, px),
    layer(WORDMARK, px),
    layer(WORDMARK, px, 'rgb(255 40 90)'),
    layer(WORDMARK, px, `rgb(${CYAN})`),
  ]);
  const head = dot('230 255 255');
  const trail = dot(CYAN);

  const canvas = document.createElement('canvas');
  canvas.className = 'intro';
  canvas.setAttribute('aria-hidden', 'true');
  document.body.append(canvas);
  const pen = canvas.getContext('2d')!;
  let start = performance.now();
  const skip = () => {
    const t = (performance.now() - start) / 1000;
    if (t < OUT) start -= (OUT - t) * 1000;
  };
  // The sound, from the first click on and from where the picture is.
  let audio: AudioContext | undefined;
  const click = () => {
    if (audio) return skip();
    audio = new AudioContext();
    const samples = sound();
    const buffer = audio.createBuffer(1, samples.length, RATE);
    buffer.copyToChannel(samples, 0);
    const source = audio.createBufferSource();
    source.buffer = buffer;
    source.connect(audio.destination);
    source.onended = () => audio?.close();
    source.start(0, Math.min(LENGTH, (performance.now() - start) / 1000));
  };
  const SKIPS = ['keydown', 'wheel', 'touchmove'] as const;
  SKIPS.forEach((e) => addEventListener(e, skip, { passive: true }));
  addEventListener('click', click);

  /** A cyan line across `y`, from and to the x given, soft above and below. */
  const line = (y: number, from: number, to: number, a: number) => {
    if (a <= 0) return;
    const g = pen.createLinearGradient(0, y - 8, 0, y + 8);
    for (let dy = -8; dy <= 8; dy++) {
      const part = a * Math.exp(-((dy / 2.5) ** 2));
      g.addColorStop((dy + 8) / 16, Math.abs(dy) <= 1 ? `rgb(235 255 255 / ${part})` : `rgb(${CYAN} / ${part})`);
    }
    pen.fillStyle = g;
    pen.fillRect(from, y - 8, to - from, 16);
  };

  const frame = (now: number) => {
    const t = (now - start) / 1000;
    if (t >= LENGTH) {
      canvas.remove();
      SKIPS.forEach((e) => removeEventListener(e, skip));
      removeEventListener('click', click);
      return;
    }
    if (W !== innerWidth || H !== innerHeight || canvas.width !== Math.round(W * dpr)) {
      [W, H] = [innerWidth, innerHeight];
      canvas.width = Math.round(W * dpr);
      canvas.height = Math.round(H * dpr);
    }
    pen.setTransform(dpr, 0, 0, dpr, 0, 0);
    pen.clearRect(0, 0, W, H);
    // In, then out at the end: the logo and the HUD first, then the dark.
    const shown = Math.min(ease(t / 0.12), 1 - ease((t - OUT) / 0.45));
    const a = (1 - ease((t - (LENGTH - 0.7)) / 0.35)) * shown;
    pen.fillStyle = `rgb(4 6 9 / ${0.99 * shown})`;
    pen.fillRect(0, 0, W, H);

    // Brackets in the corners, drawn out as it starts.
    const inset = 0.045 * Math.min(W, H);
    const arm = ease((t - 0.1) / 0.5) * 0.09 * Math.min(W, H);
    if (arm >= 1 && a > 0) {
      pen.strokeStyle = `rgb(${CYAN} / ${0.85 * a})`;
      pen.lineWidth = 2;
      pen.beginPath();
      for (const [x, y, sx, sy] of [[inset, inset, 1, 1], [W - inset, inset, -1, 1], [inset, H - inset, 1, -1], [W - inset, H - inset, -1, -1]]) {
        pen.moveTo(x + sx * arm, y);
        pen.lineTo(x, y);
        pen.lineTo(x, y + sy * arm);
      }
      pen.stroke();
    }

    const at = [(W - logoW) / 2, (H - logoH) / 2];
    const scale = logoW / LOGO_W;
    const middle = [at[0] + 94.2 * scale, at[1] + (226.3 - 78) * scale];

    // A line across, as if switched on.
    const across = ease((t - 0.05) / 0.4);
    if (across > 0 && t < 0.8) {
      const half = (across * W) / 2;
      line(middle[1], W / 2 - half, W / 2 + half, (1 - ease((t - 0.45) / 0.35)) * a);
    }
    // A bloom, a ring and sparks out from the cyan edge when it flashes.
    const flash = Math.exp(-(((t - FLASH) / 0.12) ** 2));
    const reach = 1.8 * logoH;
    if (flash * a > 0.004) {
      const g = pen.createRadialGradient(middle[0], middle[1], 0, middle[0], middle[1], reach);
      for (const f of [0, 0.25, 0.5, 0.75, 1]) g.addColorStop(f, `rgb(${CYAN} / ${0.55 * flash * a * (1 - f * f) ** 2})`);
      pen.fillStyle = g;
      pen.fillRect(middle[0] - reach, middle[1] - reach, 2 * reach, 2 * reach);
    }
    const wave = (t - FLASH) / 0.8;
    if (wave >= 0 && wave < 1) {
      pen.save();
      pen.strokeStyle = `rgb(${CYAN} / ${(1 - wave) ** 1.5 * a})`;
      pen.shadowColor = `rgb(${CYAN})`;
      pen.shadowBlur = 12;
      pen.lineWidth = 2;
      pen.beginPath();
      pen.arc(middle[0], middle[1], ease(wave) * 0.6 * W, 0, 2 * Math.PI);
      pen.stroke();
      pen.restore();
    }
    const since = t - FLASH;
    if (since > 0) {
      for (let s = 0; s < SPARKS; s++) {
        const p = since / (0.5 + 0.6 * noise(s * 3));
        if (p >= 1) continue;
        const angle = 2 * Math.PI * noise(s * 3 + 1);
        const far = logoH * (0.6 + 2.6 * noise(s * 3 + 2));
        for (let k = 0; k < 5; k++) {
          const along = ease(Math.max(0, p - 0.035 * k)) * far;
          pen.globalAlpha = Math.min(1, 1.6 * a * (1 - p) ** 2 * (1 - 0.2 * k));
          pen.drawImage(k ? trail : head, middle[0] + Math.cos(angle) * along - 4, middle[1] + Math.sin(angle) * along - 4, 8, 8);
        }
      }
      pen.globalAlpha = 1;
    }
    // The facets fly in and lock, then the cyan edge glows.
    facets.forEach((facet, i) => {
      const p = ease((t - 0.2 - 0.08 * i) / 0.42);
      const off = (1 - p) ** 2;
      const [fx, fy] = FACETS[i][1];
      pen.globalAlpha = p * a;
      pen.drawImage(facet, at[0] + fx * logoH * off, at[1] + fy * logoH * off, logoW, logoH);
    });
    pen.globalAlpha = Math.min(1, 0.55 * ease((t - 0.85) / 0.15) + flash) * a;
    pen.drawImage(glow, at[0], at[1], logoW, logoH);

    // The wordmark written in from the left, torn into red and cyan when it glitches.
    const written = ease((t - WRITE[0]) / (WRITE[1] - WRITE[0]));
    if (written > 0) {
      const glitch = GLITCHES.findIndex(([from, to]) => t >= from && t < to);
      if (glitch >= 0) {
        const apart = [7, -5, 4][glitch];
        pen.globalAlpha = 0.8 * a;
        pen.drawImage(red, at[0] + apart, at[1] - apart / 3, logoW, logoH);
        pen.drawImage(cyan, at[0] - apart, at[1] + apart / 3, logoW, logoH);
        pen.globalAlpha = 0.6 * a;
      } else {
        pen.globalAlpha = a;
      }
      pen.drawImage(wordmark, 0, 0, written * wordmark.width, wordmark.height, at[0], at[1], written * logoW, logoH);
      pen.globalAlpha = 1;
      if (written < 1) {
        const edge = at[0] + written * logoW;
        const g = pen.createLinearGradient(edge - 12, 0, edge + 12, 0);
        g.addColorStop(0, `rgb(${CYAN} / 0)`);
        g.addColorStop(0.5, `rgb(235 255 255 / ${a})`);
        g.addColorStop(1, `rgb(${CYAN} / 0)`);
        pen.fillStyle = g;
        pen.fillRect(edge - 12, at[1] + 0.25 * logoH, 24, 0.5 * logoH);
      }
    }
    pen.globalAlpha = 1;
    // A scan down over the logo, as a hologram's.
    const scanned = (t - SCAN[0]) / (SCAN[1] - SCAN[0]);
    if (scanned >= 0 && scanned < 1) {
      line(at[1] + ease(scanned) * logoH, at[0] - 0.05 * logoW, at[0] + 1.05 * logoW, 0.7 * (1 - scanned) * a);
    }

    // The tagline typed under it, and the status in the corner.
    const typed = Math.min(1, Math.max(0, (t - TYPE[0]) / (TYPE[1] - TYPE[0])));
    const size = Math.min(14, (0.92 * W) / (TAGLINE.length * 0.6));
    pen.font = `${size}px 'JetBrains Mono', ui-monospace, monospace`;
    pen.textBaseline = 'top';
    if (typed > 0 && a > 0) {
      const cursor = typed < 1 || Math.floor(t * 4) % 2 === 0;
      pen.fillStyle = `rgb(150 236 245 / ${a})`;
      const text = TAGLINE.slice(0, Math.ceil(typed * TAGLINE.length)) + (cursor ? '█' : '');
      pen.fillText(text, (W - pen.measureText(TAGLINE).width) / 2, at[1] + logoH + 1.6 * size);
    }
    const status = Math.min(1, Math.max(0, (t - 0.45) / 0.5));
    if (status > 0 && a > 0) {
      pen.font = `${Math.min(12, size)}px 'JetBrains Mono', ui-monospace, monospace`;
      pen.fillStyle = `rgb(120 130 150 / ${a})`;
      const x = W - inset - 8 - pen.measureText(STATUS).width;
      pen.fillText(STATUS.slice(0, Math.ceil(status * STATUS.length)), x, H - inset - 28);
      if (!audio) {
        pen.fillStyle = `rgb(${CYAN} / ${0.8 * a})`;
        pen.fillText(HINT.slice(0, Math.ceil(status * HINT.length)), inset + 8, H - inset - 28);
      }
    }
    requestAnimationFrame(frame);
  };
  start = performance.now();
  requestAnimationFrame(frame);
}

const seen = (() => {
  try {
    if (sessionStorage.getItem(SEEN)) return true;
    sessionStorage.setItem(SEEN, '1');
  } catch {
    // Storage blocked: play it anyway.
  }
  return false;
})();
if (!seen && !matchMedia('(prefers-reduced-motion: reduce)').matches) play().catch(() => {});
