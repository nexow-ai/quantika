/* What the tools draw with. */
/** Round values between two, about `most` of them, and the decimals they need. */
const nice = (low, high, most) => { const rough = (high - low) / Math.max(1, most) || 1, ten = 10 ** Math.floor(Math.log10(rough)), step = [1, 2, 5, 10].map(n => n * ten).find(n => n >= rough * .999), made = []; for (let k = Math.ceil(low / step - 1e-9); k * step <= high + step * 1e-9; k++) made.push(k * step); return [made, Math.max(0, -Math.floor(Math.log10(step) + 1e-9))]; };
const text = (x, y, said, anchor = 'start', fill = '#8e97ab', more = {}) => el('text', { x, y, 'text-anchor': anchor, 'font-size': 11, fill, ...more }, said);
/** Lines over the same axes, and what each is where the pointer is: `lines` of { name, tint, points, wide, dash, fill }, in order of x. `x` and `y` write a value of each axis, `at` gives the marks along the bottom, `marks` are lines across at a value, `bands` fill between two values at each x, and `dots` are what was bought and sold. */
const plot = (W, H, lines, { x = String, y = (value, digits = 2) => plain(value, digits), at, marks = [], zero = false, shade = [], bands = [], dots = [], low: least, high: most } = {}) => {
  const made = el('svg', { width: W, height: H, style: 'display:block', role: 'img', 'aria-label': lines.map(one => one.name).filter(Boolean).join(', ') }), drawn = lines.filter(one => one.points.length);
  if (!drawn.length || W < 60 || H < 50) return made;
  const values = drawn.flatMap(one => one.points.map(point => point[1])).concat(marks.map(one => one.y), bands.flatMap(one => one.points.flatMap(point => point.slice(1))), zero ? 0 : []), from = Math.min(...drawn.map(one => one.points[0][0])), to = Math.max(...drawn.map(one => one.points.at(-1)[0]));
  let low = least ?? Math.min(...values), high = most ?? Math.max(...values); const room = (high - low) || Math.abs(high) * .1 || 1; if (least === undefined) low -= room * .06; if (most === undefined) high += room * .08;
  const [levels, digits] = nice(low, high, H / 46), pad = Math.max(...levels.map(level => y(level, digits).length)) * 6.6 + 14, end = W - pad, foot = H - 22, X = value => 8 + (value - from) / ((to - from) || 1) * (end - 14), Y = value => foot - (value - low) / (high - low) * (foot - 8);
  for (const level of levels) made.append(el('line', { x1: 0, x2: end, y1: Y(level), y2: Y(level), stroke: '#fff', opacity: Math.abs(level) < 1e-9 ? .28 : .06 }), text(end + 7, Y(level) + 4, y(level, digits)));
  let last = -99; for (const [value, name] of at ? at(from, to, W / 80) : []) if (X(value) > last + name.length * 6 + 14 && X(value) < end - 8) { last = X(value); made.append(text(last, H - 6, name, last < 30 ? 'start' : 'middle')); }
  for (const { from: a, to: b, tint } of shade) made.append(el('rect', { x: X(Math.max(a, from)), width: Math.max(0, X(Math.min(b, to)) - X(Math.max(a, from))), y: 8, height: foot - 8, fill: tint, 'fill-opacity': .07 }));
  for (const mark of marks) made.append(el('line', { x1: 0, x2: end, y1: Y(mark.y), y2: Y(mark.y), stroke: mark.tint || '#f0c26a', 'stroke-dasharray': '4 3', opacity: .8 }), mark.name && text(6, Y(mark.y) - 5, mark.name, 'start', mark.tint || '#f0c26a', { class: 'halo' }));
  for (const one of bands) made.append(el('path', { d: `M${one.points.map(([a, , b]) => `${X(a).toFixed(1)},${Y(b).toFixed(1)}`).join('L')}L${[...one.points].reverse().map(([a, b]) => `${X(a).toFixed(1)},${Y(b).toFixed(1)}`).join('L')}Z`, fill: one.tint, 'fill-opacity': one.alpha }));
  for (const one of [...drawn].reverse()) {
    const d = `M${one.points.map(([a, b]) => `${X(a).toFixed(1)},${Y(b).toFixed(1)}`).join('L')}`;
    if (one.fill) made.append(el('path', { d: `${d}V${Y(Math.max(low, Math.min(high, zero ? 0 : low)))}H${X(one.points[0][0])}Z`, fill: one.tint, 'fill-opacity': .13 }));
    made.append(el('path', { d, fill: 'none', stroke: one.tint, 'stroke-width': one.wide ? 2 : 1.3, opacity: one.faint ? .35 : 1, 'stroke-dasharray': one.dash ? '4 3' : null, 'stroke-linejoin': 'round' }));
  }
  for (const one of dots) if (one.x >= from && one.x <= to && one.y >= low && one.y <= high) { const a = X(one.x), b = Y(one.y) + (one.up ? 5 : -5), way = one.up ? 1 : -1; made.append(el('path', { d: `M${a} ${b}l-4 ${7 * way}h8z`, fill: one.up ? '#2fc48d' : '#f2576b', stroke: '#10151e', 'stroke-width': 1 })); }
  const cross = el('g'); made.append(cross);
  made.addEventListener('pointermove', event => {
    const value = from + (event.offsetX - 8) / (end - 14) * (to - from); if (event.offsetX > end) { cross.replaceChildren(); return hint(); }
    const near = (one, at) => one.points.reduce((best, point) => (Math.abs(point[0] - at) < Math.abs(best[0] - at) ? point : best)), told = drawn.filter(one => !one.faint), place = near(told[0], value)[0], found = told.map(one => [one, near(one, place)]);
    cross.replaceChildren(el('line', { x1: X(place), x2: X(place), y1: 8, y2: foot, stroke: '#fff', opacity: .3 }), ...found.map(([one, [a, b]]) => el('circle', { cx: X(a), cy: Y(b), r: 3.5, fill: one.tint, stroke: '#10151e', 'stroke-width': 1.5 })));
    hint(event, el('b', {}, x(place)), ...found.slice(0, 10).map(([one, [, b]]) => [el('span', {}, el('i', { class: 'dot', style: `background:${one.tint};margin-right:6px` }), one.name || ''), y(b, Math.max(2, digits))]), ...dots.filter(one => Math.abs(X(one.x) - X(place)) < 4).slice(0, 3).flatMap(one => one.said));
  });
  made.addEventListener('pointerleave', () => { cross.replaceChildren(); hint(); });
  return made;
};
/** What each color is. */
const key = lines => el('div', { class: 'wrap key' }, lines.map(one => el('span', {}, el('i', { class: 'dot', style: `background:${one.tint}` }), one.name)));
const dated = (at, year = true) => new Date(at * 1000).toLocaleDateString('en-GB', { day: 'numeric', month: 'short', ...(year ? { year: 'numeric' } : {}) });
/** Rows of a name, a bar from nothing to its value, and the value: `rows` of { name, value, said, tint, note, act, mark, on }. */
const barred = (rows, wide = 116) => {
  const low = Math.min(0, ...rows.map(one => one.value)), high = Math.max(0, ...rows.map(one => one.value)), span = (high - low) || 1, at = value => (value - low) / span * 100;
  return el('div', { class: 'bars', style: `--name:${wide}px` }, rows.map(one => el(one.act ? 'button' : 'div', { class: one.on ? 'on' : '', title: one.note, onclick: one.act }, el('span', {}, one.name), el('span', { class: 'track' }, el('i', { style: `left:${at(Math.min(0, one.value))}%;width:${Math.max(.4, Math.abs(one.value) / span * 100)}%;background:${one.tint || 'var(--s1)'}` }), one.mark !== undefined && one.mark !== null && el('i', { class: 'mark', style: `left:${Math.max(0, Math.min(100, at(one.mark)))}%` })), el('span', {}, one.said))));
};
/** From one color through gray to the other, as `part` goes from −1 to 1. */
const between = (part, strong = .85) => { const size = Math.min(1, Math.abs(part)); return `rgba(${part < 0 ? '230,102,36' : '51,140,237'},${(size * strong).toFixed(3)})`; };
const ago = at => { const past = Date.now() / 1000 - at; return past < 3600 ? `${Math.max(1, Math.round(past / 60))} min` : past < 86400 ? `${Math.round(past / 3600)} h` : `${Math.round(past / 86400)} d`; };
const zulu = time => Date.parse(`${time.replace(' ', 'T')}Z`) / 1000;
const RANGES = [[0, '1D'], [1, '1M'], [2, '3M'], [3, '1Y'], [4, '5Y']];
/** Groups of markets to look at together, by a key of theirs: the chart's, those held, the watchlist's groups and the baskets. */
const bunches = name => [['chart', 'On the chart'], ...(now.account?.positions?.length ? [['held', 'Your positions']] : []), ...[...new Set((now.watch || []).map(one => one.group))].map(group => [`watch:${group}`, group]), ...(need(name, ['baskets'], 3600).value || []).map(([key, title]) => [`basket:${key}`, `${title} basket`])];
const bunch = (name, which) => {
  if (which === 'chart') return now.chart?.lines || [];
  if (which === 'held') return (now.account?.positions || []).filter(one => !one.symbol.includes(':'));
  if (which.startsWith('basket:')) return need(name, ['basket', which.slice(7), 365], 3600).value?.members || [];
  return (now.watch || []).filter(one => `watch:${one.group}` === which);
};
