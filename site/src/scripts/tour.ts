// The tour: quantika-cli at work, replayed in three of its panes with the real keys. A step draws
// the screen as it is after it; jumping to a chapter replays every step before it instantly.
// The step engine is kalipso.sh's.
import { rng } from '../lib/lab.ts';

const $ = <T extends HTMLElement = HTMLElement>(sel: string, root: ParentNode = document) => root.querySelector<T>(sel)!;
const $$ = <T extends HTMLElement = HTMLElement>(sel: string, root: ParentNode = document) => [...root.querySelectorAll<T>(sel)];
const esc = (s: string) => s.replace(/[&<>]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' })[c]!);
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
const screen = $('#screen');
const panes = $$('.dp', screen);
const footEl = $('.dfoot', screen);
const popEl = $('.dpop', screen);
const keyEl = $('.dkey', screen);
const caption = $('#caption');
const VERSION = document.body.dataset.version;
const STOP = Symbol('stop');
const FOOTER = (screen.dataset.footer ?? '').split('|');
let token = 0;
let instant = false;

const wait = (ms: number) =>
  instant ? Promise.resolve() : new Promise<void>((ok, no) => {
    const mine = token;
    setTimeout(() => (mine === token ? ok() : no(STOP)), ms);
  });
/** A pane's title, and its row of actions, each led by its key. */
const title = (n: number, text: string) => ($('.dt', panes[n - 1]).textContent = text);
const actions = (n: number, list: string[]) =>
  ($('.dtabs', panes[n - 1]).innerHTML = list
    .map((a) => `<span><span class="a">${esc(a.split(' ')[0])}</span> ${esc(a.split(' ').slice(1).join(' '))}</span>`)
    .join(''));
const body = (n: number, html: string) => ($('.dbody', panes[n - 1]).innerHTML = html);
const caret = '<span class="caret"> </span>';
let status = '';
const foot = () =>
  (footEl.innerHTML = `${FOOTER.map((b) => `<span>${b} <i>▴</i></span>`).join('')}${status}<span class="m">D1 SP500 6,912.40 <span class="g">▲0.41%</span>  BTC 46,861.02 <span class="r">▼1.72%</span></span><span class="grow"></span><span class="m">v${VERSION} ▴</span>`);
function focus(n: number) {
  panes.forEach((p, i) => p.classList.toggle('on', i === n - 1));
  foot();
}
function pop(title: string, html = '', low = false) {
  popEl.hidden = !title;
  popEl.classList.toggle('low', low);
  popEl.innerHTML = title ? `<b class="dt">${title}</b>${html}` : '';
}
async function press(combo: string) {
  keyEl.innerHTML = combo.split('+').map((k) => `<kbd>${esc(k)}</kbd>`).join('<i>+</i>');
  keyEl.classList.add('show');
  if (!instant) setTimeout(() => keyEl.classList.remove('show'), 1100);
  else keyEl.classList.remove('show');
  await wait(420);
}
async function type(set: (text: string) => void, text: string, ms = 40) {
  for (let i = 1; i <= text.length; i++) {
    set(text.slice(0, i));
    await wait(ms);
  }
}

// ---- What the panes show ----

// In the app's groups: a title with its icon, then its markets.
const WATCH: (string | [string, string, number])[] = [
  '∑ Indices', ['SP500', '6,912.40', 0.0041], ['NASDAQ', '23,118.7', 0.0072], ['DAX', '24,301.5', -0.0008], ['NIKKEI', '49,870.1', 0.0153],
  '≋ Volatility', ['VIX', '15.82', -0.0412],
  '% Bonds & rates', ['US10Y', '4.1320', -0.0062],
  '↔ Currencies', ['EURUSD', '1.1712', -0.0021], ['USDJPY', '149.870', 0.0034],
  '◆ Metals', ['GOLD', '4,182.30', -0.0091],
  'ϟ Energy', ['WTI', '66.840', 0.0117],
  '₿ Crypto', ['BTC', '46,861.0', -0.0172], ['ETH', '1,453.41', -0.0139],
];
/** The watchlist with its `sel`th market selected: titles are never. */
const watchlist = (sel = -1) => {
  let at = -1;
  const rows = WATCH.map((row) => {
    if (typeof row === 'string') return `<b><span class="a">${row[0]}</span><span class="m">${row.slice(1)}</span></b>`;
    const [s, p, c] = row;
    const line = `${s.padEnd(7)}${p.padStart(9)}  <span class="${c < 0 ? 'r' : 'g'}">${c < 0 ? '▼' : '▲'}${Math.abs(c * 100).toFixed(2)}%</span>`;
    return ++at === sel ? `<span class="sel">${line.replace(/<[^>]+>/g, '')} </span>` : line;
  });
  return '           price      D1\n' + rows.join('\n');
};
/** Where BTC is, which the tour charts. */
const BTC = WATCH.filter((row) => typeof row !== 'string').findIndex(([s]) => s === 'BTC');

/** Candles in cells: bodies of █, wicks of │, rising in cyan and falling in red, a price on the left. */
function candles(seed: number, n = 52, h = 15, start = 46_000) {
  const u = rng(seed);
  let p = start;
  const cs = Array.from({ length: n }, () => {
    const o = p;
    p = o * (1 + (u() - 0.5) * 0.05);
    return { o, c: p, hi: Math.max(o, p) * (1 + u() * 0.012), lo: Math.min(o, p) * (1 - u() * 0.012) };
  });
  const top = Math.max(...cs.map((c) => c.hi));
  const bot = Math.min(...cs.map((c) => c.lo));
  const row = (v: number) => Math.round(((top - v) / (top - bot)) * (h - 1));
  const lines: string[] = [];
  for (let y = 0; y < h; y++) {
    const label = y === 0 ? top : y === h - 1 ? bot : null;
    let line = label ? `${Math.round(label).toLocaleString('en-US').padStart(7)} ` : '        ';
    for (const c of cs) {
      const [bt, bb] = [row(Math.max(c.o, c.c)), row(Math.min(c.o, c.c))];
      const ch = y >= bt && y <= bb ? '█' : y >= row(c.hi) && y <= row(c.lo) ? '│' : ' ';
      line += ch === ' ' ? ' ' : `<span class="${c.c >= c.o ? 'g' : 'r'}">${ch}</span>`;
    }
    lines.push(line);
  }
  return lines.join('\n');
}
const CHART = ['[ Shorter', '] Longer', 'c Line', 'l Low-pass', '! Alert'];
const timeframes = (on: string) => ' ' + ['1m', '5m', '15m', '30m', '1h', '4h', '1d', '1wk'].map((t) => (t === on ? `<span class="sel">${t}</span>` : t)).join('  ') + '   candles';

/** A curve in eighths of a cell: `h` rows of ▁▂▃▄▅▆▇█. */
function spark(values: number[], h: number, cls: string) {
  const [lo, hi] = [Math.min(...values), Math.max(...values)];
  const eighths = values.map((v) => Math.round(((v - lo) / (hi - lo || 1)) * (h * 8 - 1)) + 1);
  const rows: string[] = [];
  for (let y = h - 1; y >= 0; y--) rows.push(`<span class="${cls}">${eighths.map((e) => (e >= (y + 1) * 8 ? '█' : e > y * 8 ? '▁▂▃▄▅▆▇█'[e - y * 8 - 1] : ' ')).join('')}</span>`);
  return rows.join('\n');
}
const EQUITY = (() => {
  const u = rng(42);
  let v = 100_000;
  return Array.from({ length: 56 }, (_, i) => (v *= 1 + (u() - 0.46) * 0.03 + (i > 30 ? 0.002 : 0)));
})();
const DD = (() => {
  let peak = 0;
  return EQUITY.map((v) => ((peak = Math.max(peak, v)), v / peak - 1));
})();

const claudeHead = '<span class="m">claude · opus 5.5 · ~/algos/zscore</span>\n<span class="m">──────────────────────────────────────</span>\n';
const ASK = 'write a zscore strategy: the close\'s z-score over `window` bars, long below -z, short above z, flat when it crosses 0';
const asked = `${claudeHead}<span class="a">&gt;</span> ${esc(ASK)}\n\n`;
const METRICS: [string, string][] = [
  ['total return', '18.42%'], ['cagr', '9.81%'], ['volatility', '17.36%'], ['sharpe', '0.63'],
  ['sortino', '0.91'], ['max drawdown', '11.07%'], ['max drawdown days', '64 d'], ['calmar', '0.89'],
  ['trades', '212'], ['win rate', '53.30%'], ['profit factor', '1.21'], ['exposure', '61.12%'],
  ['turnover', '96.40×/y'], ['fees', '1,384.06'], ['final equity', '118,421.77'],
];
const metricsTable = () => {
  const half = Math.ceil(METRICS.length / 2);
  return METRICS.slice(0, half)
    .map(([a, av], i) => {
      const [b, bv] = METRICS[half + i] ?? ['', ''];
      return ` <span class="m">${a.padEnd(18)}</span>${av.padStart(10)}   <span class="m">${b.padEnd(17)}</span>${bv.padStart(10)}`;
    })
    .join('\n');
};

// What Claude is asked for, beside the chart, and the widget it makes.
const ASK_HEAT = 'a heat map of the top cryptos\' returns over a year, a month, a week and a day';
const COINS = ['BTC', 'ETH', 'SOL', 'XRP', 'BNB', 'DOGE', 'ADA', 'AVAX', 'LINK', 'SUI'];
const PERIODS: [string, number][] = [['1y', 0.6], ['1m', 0.2], ['1w', 0.08], ['1d', 0.03]];
const RETURNS = (() => {
  const u = rng(5);
  return COINS.map(() => PERIODS.map(([, scale]) => (u() - 0.48) * 2 * scale));
})();
/** The widget's heat map: each column on a scale of its own, a number in every cell. */
function heat(moved = 0) {
  const level = (v: number, scale: number) => {
    const x = v / scale;
    return x <= -0.6 ? 'h-2' : x <= -0.15 ? 'h-1' : x < 0.15 ? 'h0' : x < 0.6 ? 'h1' : 'h2';
  };
  const pct = (v: number) => `${v >= 0 ? '+' : ''}${(v * 100).toFixed(2)}%`;
  const head = '      ' + PERIODS.map(([p]) => p.padStart(9)).join('');
  const rows = COINS.map((coin, i) => {
    const cells = RETURNS[i].map((v, j) => {
      const now = j === 3 ? v + moved * (i % 3 === 0 ? 0.004 : -0.002) : v;
      return `<span class="${level(now, PERIODS[j][1])}">${pct(now).padStart(9)}</span>`;
    });
    return `${coin.padStart(5)} ${cells.join('')}`;
  });
  return ` <span class="m">each column on a scale of its own</span>\n${head}\n${rows.join('\n')}`;
}

type Step = { chapter?: string; caption: string; hold: number; run: () => Promise<void> | void };
const STEPS: Step[] = [
  {
    chapter: 'open',
    caption: '<b>quantika</b> opens your project on panes you split as you like: <b>Alt+Shift+</b>an arrow splits one, and a grid asks what it shows. Here, the Watchlist, Claude Code and a chart.',
    hold: 2400,
    run() {
      status = '';
      title(1, '1 Watchlist');
      actions(1, ['↵ Chart', 'a Add', '! Alert']);
      body(1, watchlist());
      title(2, '2 Claude Code');
      actions(2, []);
      body(2, `${claudeHead}<span class="a">&gt;</span> ${caret}`);
      title(3, '3 Chart');
      actions(3, ['↵ Symbol']);
      body(3, '<span class="m">No symbol yet. Enter asks for one, or Enter on\na symbol in the Watchlist charts it here.</span>');
      pop('');
      focus(2);
    },
  },
  {
    chapter: 'chart',
    caption: '<b>Alt+←</b> goes to the pane on the left. The Watchlist groups some 85 markets, from indices and rates to currencies, commodities, crypto and stocks; <b>↓</b> picks one.',
    hold: 700,
    async run() {
      await press('Alt+←');
      focus(1);
      for (let i = 0; i <= BTC; i++) {
        body(1, watchlist(i));
        await wait(70);
      }
    },
  },
  {
    caption: '<b>Enter</b> charts it in the chart pane, fetched from Yahoo or Binance by its venue and kept in the project’s catalog.',
    hold: 1800,
    async run() {
      await press('Enter');
      title(3, '3 BTC-USD 1d');
      actions(3, CHART);
      body(3, `${timeframes('1d')}\n${candles(7)}`);
      focus(3);
    },
  },
  {
    caption: '<b>[</b> and <b>]</b> step the timeframe from 1m to 1wk; <b>c</b> flips candles and line, <b>!</b> sets an alert on its price.',
    hold: 1800,
    async run() {
      await press('[');
      title(3, '3 BTC-USD 4h');
      body(3, `${timeframes('4h')}\n${candles(11)}`);
      await press('[');
      title(3, '3 BTC-USD 1h');
      body(3, `${timeframes('1h')}\n${candles(23)}`);
    },
  },
  {
    chapter: 'build',
    caption: 'Strategies are Rust, in your project’s <b>strategies/</b>. Ask Claude for one, beside the chart.',
    hold: 500,
    async run() {
      await press('Alt+2');
      focus(2);
      body(2, `${claudeHead}<span class="a">&gt;</span> ${caret}`);
      await wait(300);
      await type((t) => body(2, `${claudeHead}<span class="a">&gt;</span> ${esc(t)}${caret}`), ASK, 22);
    },
  },
  {
    caption: 'Claude reads the shipped strategies, writes <b>zscore.rs</b> in your project and checks that it compiles.',
    hold: 2600,
    async run() {
      await press('Enter');
      const lines = [
        'Read ~/quantika/docs/strategies.md',
        'Read ~/quantika/crates/strategies/src/sma_cross.rs',
        'Wrote strategies/zscore.rs <span class="g">+71</span>',
        'Ran quantika-cli strategies <span class="g">zscore listed</span>',
      ];
      for (let i = 0; i <= lines.length; i++) {
        body(2, asked + lines.map((l, j) => (j < i ? `<span class="g">●</span> ${l}` : j === i ? `<span class="y">●</span> ${l.replace(/<[^>]+>.*$/, '')}…` : '')).filter(Boolean).join('\n'));
        await wait(520);
      }
      body(2, `${asked}${lines.map((l) => `<span class="g">●</span> ${l}`).join('\n')}\n\n  <span class="m">zscore is in quantika-cli strategies:\n  window=100 z=2. Long and short need --short.</span>\n\n<span class="a">&gt;</span> ${caret}`);
    },
  },
  {
    chapter: 'backtest',
    caption: 'The footer’s <b>Runs</b> starts a backtest, opens a past run, or goes live.',
    hold: 1300,
    async run() {
      await press('Runs ▴');
      pop(
        'Runs: Enter opens one',
        `\n <span class="sel"> New backtest…${' '.repeat(52)}</span>\n  Live run…\n  #6    sma_cross       +41.20%  sharpe   0.94  dd   28.31%  BTC-USD\n  #5    buy_hold        +12.07%  sharpe   0.41  dd   33.80%  SPY,QQQ\n`,
        true,
      );
    },
  },
  {
    caption: '<b>Enter</b> asks for the run: the strategy, its symbols, interval and parameters.',
    hold: 500,
    async run() {
      await press('Enter');
      const spec = 'zscore --symbols binance:BTCUSDT --interval 1h --short --fee-bps 7.5 window=50 z=2';
      const title = 'Backtest: buy_hold|sma_cross|zscore --symbols A,B [--interval 1d] [param=value…]';
      pop(title, `\n <span class="a">&gt;</span> ${caret}\n`);
      await wait(300);
      await type((t) => pop(title, `\n <span class="a">&gt;</span> ${esc(t)}${caret}\n                                                      <span class="m">Enter ok  Esc cancel</span>`), spec, 24);
    },
  },
  {
    caption: 'The run shows in the pane: the engine’s fifteen metrics, the equity curve, drawdowns and every fill, kept in the catalog.',
    hold: 3200,
    async run() {
      await press('Enter');
      pop('');
      status = '<span class="y">⟳ backtest…</span>';
      foot();
      await wait(700);
      status = '';
      title(3, '3 #7 zscore');
      actions(3, ['e Edit', 'm Monte Carlo', 'p Replay', 'x Delete']);
      body(
        3,
        `<span class="m">╭ #7 · 2025-12-14 to 2026-12-14 ─────────────────────────╮</span>\n${metricsTable()}\n<span class="m">╰───────────────────────────────────────────────────────╯</span>\n <span class="m">equity</span>                                    <span class="g">+18.42%</span>\n${spark(EQUITY, 5, 'g')}\n <span class="m">drawdown</span>\n${spark(DD.map((d) => -d), 2, 'r')}`,
      );
      focus(3);
    },
  },
  {
    chapter: 'widget',
    caption: 'Ask Claude for any chart, and it builds a <b>widget</b>: a program of the project’s that prints what to draw, as a live pane.',
    hold: 500,
    async run() {
      await press('Alt+2');
      focus(2);
      body(2, `${claudeHead}<span class="a">&gt;</span> ${caret}`);
      await wait(300);
      await type((t) => body(2, `${claudeHead}<span class="a">&gt;</span> ${esc(t)}${caret}`), ASK_HEAT, 22);
    },
  },
  {
    caption: 'It reads the format, writes the widget, checks its first frame, and opens it with <b>quantika-cli app</b>, the agents’ way of driving the app.',
    hold: 2200,
    async run() {
      await press('Enter');
      const head = `${claudeHead}<span class="a">&gt;</span> ${esc(ASK_HEAT)}\n\n`;
      const lines = [
        'Ran quantika-cli widget --help',
        'Wrote widgets/crypto-heat.json and crypto_heat.py <span class="g">+58</span>',
        'Ran quantika-cli widget check crypto-heat <span class="g">a frame in 6.0 s</span>',
        'Ran quantika-cli app open widget crypto-heat',
      ];
      for (let i = 0; i <= lines.length; i++) {
        body(2, head + lines.map((l, j) => (j < i ? `<span class="g">●</span> ${l}` : j === i ? `<span class="y">●</span> ${l.replace(/<[^>]+>.*$/, '')}…` : '')).filter(Boolean).join('\n'));
        await wait(520);
      }
      title(3, '3 Crypto returns');
      actions(3, ['r Run again']);
      body(3, heat());
    },
  },
  {
    caption: 'The first time, Quantika asks you before it runs a project’s programs. Then the widget keeps drawing as the market moves, and stays in the project.',
    hold: 2600,
    async run() {
      focus(3);
      for (let i = 1; i <= 3; i++) {
        await wait(700);
        body(3, heat(i));
      }
    },
  },
  {
    chapter: 'live',
    caption: '<b>Runs ▸ Live run…</b> runs the strategy, through the same engine, against the live market. <b>w</b> keeps it as one of the project’s bots.',
    hold: 500,
    async run() {
      await press('Runs ▴');
      pop('Runs: Enter opens one', `\n  New backtest…\n <span class="sel"> Live run…${' '.repeat(56)}</span>\n  #7    zscore          +18.42%  sharpe   0.63  dd   11.07%  BTCUSDT\n  #6    sma_cross       +41.20%  sharpe   0.94  dd   28.31%  BTC-USD\n`, true);
      await press('Enter');
      const title = 'Live: NAME --symbols binance:A,B [--interval 1m] [--paper | --mainnet] [param=value…]';
      pop(title, `\n <span class="a">&gt;</span> ${caret}\n`);
      await wait(250);
      await type((t) => pop(title, `\n <span class="a">&gt;</span> ${esc(t)}${caret}\n`), 'zscore --symbols binance:BTCUSDT --short --paper --budget 25000 --max-drawdown 1000 window=50 z=2', 24);
    },
  },
  {
    caption: 'Testnet by default, <b>--paper</b> fills on live ticks, <b>--mainnet</b> when you say yes, never when an agent asks. It trades 25,000 of the account and stops 1,000 below its best. Every tick is recorded, so <b>backtest --ticks</b> replays the run.',
    hold: 3600,
    async run() {
      await press('Enter');
      pop('');
      status = '<span class="g">● live zscore</span>';
      title(3, '3 Live');
      actions(3, ['e Edit', '↵ Start', 's Stop', 'b Bots', 'w Save as bot']);
      const log = [
        '<span class="m">09:41:07</span> warming up on 1,000 bars of 1m',
        '<span class="m">09:41:08</span> binance feed: BTCUSDT quotes and trades',
        '<span class="m">09:41:08</span> recording BTCUSDT ticks for replay',
        '<span class="m">09:43:00</span> <span class="r">sell</span> 0.53351 BTCUSDT market',
        '<span class="m">09:43:00</span> filled 0.53351 @ 46,859.88 <span class="m">paper</span>',
      ];
      for (let i = 1; i <= log.length; i++) {
        body(
          3,
          ` <span class="m">zscore · binance:BTCUSDT · 1m · paper</span>\n <span class="m">Account · equity</span> 100,000.00 <span class="m">· P&amp;L</span> ${i < 5 ? '+0.00' : '<span class="g">+3.08</span>'}\n\n <span class="m">position</span>  ${i < 5 ? 'flat' : '<span class="r">-0.53351</span> BTCUSDT @ 46,859.88'}\n <span class="m">orders</span>    none open\n\n${spark(EQUITY.slice(0, 12 + i * 6), 3, 'g')}\n\n${log.slice(0, i).join('\n')}`,
        );
        foot();
        await wait(600);
      }
    },
  },
];

const chapterList = $('#chapters');
const chapters = STEPS.flatMap((s, i) => (s.chapter ? [{ name: s.chapter, start: i }] : []));
chapterList.innerHTML = chapters.map((c, i) => `<li><button data-chapter="${i}">${i + 1} ${c.name}</button></li>`).join('');
const chapterButtons = $$('button', chapterList);
const playButton = $('#play');
let at = 0;
let wanted = !calm;
let visible = false;

function mark(i: number) {
  const c = chapters.findLastIndex((ch) => ch.start <= i);
  const end = chapters[c + 1]?.start ?? STEPS.length;
  chapterButtons.forEach((b, j) => {
    b.classList.toggle('on', j === c);
    b.style.setProperty('--p', j < c ? '100%' : j === c ? `${((i - chapters[c].start + 1) / (end - chapters[c].start)) * 100}%` : '0%');
  });
  caption.innerHTML = STEPS[i].caption;
}
async function loop() {
  const mine = ++token;
  try {
    while (mine === token) {
      mark(at);
      await STEPS[at].run();
      await wait(STEPS[at].hold);
      at = (at + 1) % STEPS.length;
    }
  } catch (e) {
    if (e !== STOP) throw e;
  }
}
/** Rebuilds the screen as it is before step i, then plays step i, or just shows it when paused. */
async function jump(i: number) {
  const mine = ++token;
  instant = true;
  for (let j = 0; j < i; j++) await STEPS[j].run();
  instant = false;
  if (mine !== token) return;
  at = i;
  if (wanted && visible) return loop();
  instant = true;
  await STEPS[i].run();
  instant = false;
  mark(i);
}
function setPlaying(on: boolean) {
  wanted = on;
  playButton.textContent = on ? '❚❚' : '▶';
  playButton.setAttribute('aria-label', on ? 'Pause' : 'Play');
  if (on) jump(at);
  else token++;
}
playButton.addEventListener('click', () => setPlaying(!wanted));
chapterList.addEventListener('click', (e) => {
  const b = (e.target as Element).closest<HTMLElement>('[data-chapter]');
  if (b) jump(chapters[Number(b.dataset.chapter)].start);
});
new IntersectionObserver(
  ([e]) => {
    visible = e.isIntersecting;
    if (visible && wanted) jump(at);
    else token++;
  },
  { threshold: 0.35 },
).observe(screen);
setPlaying(wanted);
if (!wanted) jump(0);
