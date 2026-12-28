/* The order book: what rests at each price, the best in the middle. A click on a price has the order panel ask for it. */
/** The step that prices are put together by: `rows` of them show what there is. */
const steps = book => { const fine = 10 ** -book.decimals, wide = Math.max(fine, (book.asks.at(-1)[0] - book.bids.at(-1)[0]) / 2), all = []; for (let ten = fine; all.length < 4 && ten < wide; ten *= 10) for (const n of [1, 5]) if (n * ten < wide && all.length < 4) all.push(n * ten); return all.length ? all : [fine]; };
const stacked = (levels, step, up) => { const made = []; for (const [at, qty] of levels) { const to = (up ? Math.ceil(at / step - 1e-6) : Math.floor(at / step + 1e-6)) * step; if (made.length && Math.abs(made.at(-1)[0] - to) < step / 2) made.at(-1)[1] += qty; else made.push([to, qty]); } return made; };
const short = value => { const size = Math.abs(value), [by, name] = size >= 1e12 ? [1e12, 'T'] : size >= 1e9 ? [1e9, 'B'] : size >= 1e6 ? [1e6, 'M'] : size >= 1e4 ? [1e3, 'K'] : [1, '']; return `${value < 0 ? '−' : ''}${num(size / by, by === 1 ? (size < 1 && size > 0 ? 4 : size < 100 ? 2 : 0) : size / by < 100 ? 1 : 0)}${name}`; };
tool('book', { at: 'right', group: 'Trade', feeds: true, draw: on => {
  const book = feeding(on, 'the order book'); if (!book) return; if (!book.bids?.length || !book.asks?.length) return on.replaceChildren(el('div', { class: 'none' }, 'Getting the order book…'));
  const set = mine('book', { step: 2 }), all = steps(book), step = all[Math.min(set.step, all.length - 1)], digits = Math.max(0, Math.round(-Math.log10(step) + .4)), price_ = value => num(value, Math.min(book.decimals, digits));
  heads('book', `${all.length} ${step} ${book.symbol}`, () => [all.length > 1 && el('span', { class: 'end' }), all.length > 1 && pick(all.map((one, k) => [k, `By ${+one.toFixed(8)}`]), all.indexOf(step), k => { set.step = +k; keep(); draw('book'); }, 'Prices put together by')]);
  const rows = Math.max(3, Math.floor((on.clientHeight - 74) / 38)), bids = stacked(book.bids, step, false).slice(0, rows), asks = stacked(book.asks, step, true).slice(0, rows);
  const most = Math.max(...bids.map(one => one[1]), ...asks.map(one => one[1])), middle = (book.bids[0][0] + book.asks[0][0]) / 2, near = lead() && Math.abs(middle / price(lead()) - 1) < .03;
  if (!on.querySelector('.lad') || on.dataset.rows !== `${rows}`) {
    on.dataset.rows = rows; const row = side => el('button', { class: 'lad', onclick: event => { const at = +event.currentTarget.dataset.at; if (at && near) priced(side, at); } }, el('i'), el('span'), el('span'), el('span'));
    on.replaceChildren(el('div', { style: 'padding:7px 12px 6px;display:grid;gap:6px;height:44px' }, el('div', { style: 'display:flex;justify-content:space-between;white-space:nowrap' }, el('span'), el('span'), el('span')), el('div', { class: 'two-tone' }, el('i'), el('i'))),
      ...Array.from({ length: rows }, () => row('sell')), el('div', { style: 'height:28px;display:flex;align-items:center;gap:8px;padding:0 12px' }, el('b', { style: 'font-size:15px' }), el('span', { class: 'mute' })), ...Array.from({ length: rows }, () => row('buy')));
  }
  const rowsOf = [...on.querySelectorAll('.lad')], paint = (row, one, total, tint) => { row.style.visibility = one ? '' : 'hidden'; if (!one) return; row.dataset.at = one[0]; const [bar, at, qty, sum] = row.children; bar.style.background = tint; bar.style.transform = `scaleX(${(one[1] / most).toFixed(3)})`; at.textContent = price_(one[0]); at.style.color = tint; qty.textContent = short(one[1]); sum.textContent = short(total); sum.className = 'mute'; row.title = near ? `${tint === '#2fc48d' ? 'Buy' : 'Sell'} at ${price_(one[0])}` : ''; };
  let total = 0; for (let k = 0; k < rows; k++) { total += asks[k]?.[1] || 0; paint(rowsOf[rows - 1 - k], asks[k], total, '#f2576b'); }
  const sold = total; total = 0; for (let k = 0; k < rows; k++) { total += bids[k]?.[1] || 0; paint(rowsOf[rows + k], bids[k], total, '#2fc48d'); }
  const part = total / ((total + sold) || 1) * 100, [head, tone_] = on.firstElementChild.children, [left, name, right] = head.children;
  left.textContent = `Buyers ${num(part)}%`; left.className = 'up'; right.textContent = `Sellers ${num(100 - part)}%`; right.className = 'down'; name.textContent = feedName(book.symbol); name.className = 'mute'; name.style.cssText = 'overflow:hidden;text-overflow:ellipsis;white-space:nowrap;padding:0 8px'; tone_.firstElementChild.style.width = `${part}%`; tone_.lastElementChild.style.flex = '1';
  const mid = on.children[rows + 1]; mid.firstElementChild.textContent = num(middle, book.decimals); const gap = book.asks[0][0] - book.bids[0][0]; mid.lastElementChild.textContent = `Spread ${num(gap, book.decimals)}, ${num(gap / middle * 1e4, 2)} bp`;
} });

/* The tape: each trade as a dot at its price, as big as it is, and the last of them. */
tool('tape', { at: 'right', group: 'Trade', feeds: true, draw: on => {
  const has = feeding(on, 'the trades'); if (!has) return;
  const set = mine('tape', { least: 0 }), last = has.trades.at(-1); if (!last) return on.replaceChildren(el('div', { class: 'none' }, 'Waiting for a trade…'));
  heads('tape', set.least, () => [seg([[0, 'All'], [10000, '10K+'], [100000, '100K+']], set.least, least => { set.least = least; keep(); draw('tape'); })]);
  const recent = has.trades.filter(one => one.at > last.at - 60), sum = side => recent.filter(one => one.side === side).reduce((total, one) => total + one.price * one.qty, 0), bought = sum('buy'), sold = sum('sell'), digits = Math.max(has.decimals, 2);
  const shown = has.trades.filter(one => one.price * one.qty >= set.least), dots = shown.slice(-260), W = Math.max(120, on.clientWidth), H = Math.max(90, Math.min(190, on.clientHeight * .42));
  if (!on.querySelector('canvas') || on.dataset.of !== has.symbol) on.dataset.of = has.symbol, on.replaceChildren(el('div', { style: 'padding:7px 12px 6px;display:grid;gap:6px' }, el('div', { style: 'display:flex;justify-content:space-between' }, el('span', { class: 'up' }), el('span', { class: 'mute', title: 'What traded in the last minute' }, feedName(has.symbol)), el('span', { class: 'down' })), el('div', { class: 'two-tone' }, el('i'), el('i', { style: 'flex:1' }))), el('canvas', { role: 'img', style: 'display:block' }), el('div'));
  const [head, canvas, list] = on.children, [left, , right] = head.firstElementChild.children; left.textContent = `Bought ${short(bought)}`; right.textContent = `Sold ${short(sold)}`; head.lastElementChild.firstElementChild.style.width = `${bought / ((bought + sold) || 1) * 100}%`;
  const dpr = devicePixelRatio || 1; if (canvas.width !== Math.round(W * dpr) || canvas.height !== Math.round(H * dpr)) { canvas.width = Math.round(W * dpr); canvas.height = Math.round(H * dpr); canvas.style.width = `${W}px`; canvas.style.height = `${H}px`; }
  canvas.setAttribute('aria-label', `The last ${dots.length} trades, at ${num(last.price, digits)} now`);
  const x = canvas.getContext('2d'); x.setTransform(dpr, 0, 0, dpr, 0, 0); x.clearRect(0, 0, W, H);
  if (dots.length > 1) {
    const from = dots[0].at, span = (last.at - from) || 1, low = Math.min(...dots.map(one => one.price)), high = Math.max(...dots.map(one => one.price)), tall = (high - low) || 1, most = Math.max(...dots.map(one => one.price * one.qty));
    const at = one => [8 + (one.at - from) / span * (W - 74), H - 14 - (one.price - low) / tall * (H - 28)];
    x.strokeStyle = '#ffffff40'; x.lineWidth = 1; x.beginPath(); for (const one of dots) x.lineTo(...at(one)); x.stroke();
    for (const one of dots) { const r = 1.5 + Math.sqrt(one.price * one.qty / most) * 11; x.fillStyle = one.side === 'sell' ? '#f2576b80' : one.side === 'buy' ? '#2fc48d80' : '#8e97ab80'; x.beginPath(); x.arc(...at(one), r, 0, 7); x.fill(); }
    x.fillStyle = '#8e97ab'; x.font = '11px Q'; x.fillText(num(high, digits), W - 60, 14); x.fillText(num(low, digits), W - 60, H - 8); x.fillStyle = '#e4e8f1'; const y = at(last)[1]; if (y > 26 && y < H - 20) x.fillText(num(last.price, digits), W - 60, y + 4);
  }
  const rows = Math.max(0, Math.floor((on.clientHeight - H - 40) / 19)), top = Math.max(...shown.slice(-rows || undefined).map(one => one.price * one.qty), 1);
  while (list.children.length < rows) list.append(el('div', { class: 'lad' }, el('i'), el('span'), el('span'), el('span'))); while (list.children.length > rows) list.lastElementChild.remove();
  [...list.children].forEach((row, k) => { const one = shown[shown.length - 1 - k]; row.style.visibility = one ? '' : 'hidden'; if (!one) return; const [bar, at, cost, time] = row.children, tint = one.side === 'sell' ? '#f2576b' : one.side === 'buy' ? '#2fc48d' : '#8e97ab'; bar.style.background = tint; bar.style.transform = `scaleX(${Math.sqrt(one.price * one.qty / top).toFixed(3)})`; at.textContent = num(one.price, digits); at.style.color = tint; cost.textContent = short(one.price * one.qty); time.textContent = new Date(one.at * 1000).toLocaleTimeString('en-GB'); time.className = 'mute'; });
} });

/* Alerts: how far each price is from where it's waited for. */
tool('alerts', { at: 'right', group: 'Trade', led: true, draw: on => {
  const one = lead(), all = now.alerts || [], waiting = all.filter(had => !had.fired), rang = all.filter(had => had.fired).slice(0, 20), at = one && price(one), known = had => now.live?.[had.symbol] ?? had.now;
  const typing = document.activeElement?.dataset?.alert ? document.activeElement : null; if (typing) return;
  const input = el('input', { class: 'in', style: 'flex:1;width:60px;text-align:right', 'data-alert': '1', 'aria-label': 'Price', value: one ? at.toFixed(one.decimals) : '', onkeydown: event => { if (event.key === 'Enter') set(+input.value.replace(/,/g, '')); } }), set = value => { input.blur(); if (one && value > 0) tell({ do: 'alert', symbol: one.symbol, price: value }); };
  const row = had => { const gap = known(had) === null || known(had) === undefined ? null : (had.price / known(had) - 1) * 100, close = gap === null ? 0 : Math.max(0, 1 - Math.abs(gap) / 10); return el('div', { style: 'padding:8px 12px;border-bottom:1px solid #ffffff0a;display:grid;gap:6px' }, el('div', { style: 'display:flex;gap:8px;align-items:center' }, el('button', { title: `Chart ${had.name}`, onclick: () => chartIt(had.symbol) }, el('b', {}, had.name)), el('span', { style: 'margin-left:auto' }, `${had.above === false ? 'Falls to' : had.above ? 'Rises to' : 'Gets to'} ${num(had.price, Math.max(had.decimals, (String(had.price).split('.')[1] || '').length))}`), button('x', `Remove the alert on ${had.name}`, () => tell({ do: 'unalert', id: had.id }))),
    el('div', { style: 'display:flex;gap:8px;align-items:center' }, el('div', { class: 'meter', style: 'flex:1' }, el('i', { style: `width:${close * 100}%;background:#f0c26a` })), el('span', { class: 'mute' }, gap === null ? 'No price yet' : `${num(Math.abs(gap), 2)}% away`))); };
  on.replaceChildren(el('div', { style: 'padding:10px 12px;display:grid;gap:8px;border-bottom:1px solid var(--line)' }, el('div', { style: 'display:flex;gap:8px;align-items:center' }, el('b', {}, one?.name || ''), input, el('button', { class: 'btn main', onclick: () => set(+input.value.replace(/,/g, '')) }, 'Alert me')),
    el('div', { class: 'chips', style: 'grid-column:1' }, [-5, -2, -1, 1, 2, 5].map(by => el('button', { onclick: () => set(+(at * (1 + by / 100)).toFixed(one.decimals)) }, `${signed(by, 0)}%`)))),
    ...waiting.map(row), ...(waiting.length ? [] : [el('div', { class: 'none' }, 'No alerts are waiting. Set one above, or right-click the chart at a price.')]),
    ...rang.map(had => el('div', { style: 'padding:0 6px 0 12px;height:32px;display:flex;gap:8px;align-items:center;color:var(--mute)' }, el('span', { style: 'color:#f0c26a;display:grid' }, icon('bell')), `${had.name} at ${num(had.fired[1], had.decimals)}`, el('span', { style: 'margin-left:auto' }, new Date(had.fired[0] * 1000).toLocaleString('en-GB', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })), button('again', 'Wait for it again', () => tell({ do: 'realert', id: had.id })), button('x', 'Remove it', () => tell({ do: 'unalert', id: had.id })))));
} });

/* Markets: every one Quantika knows, by kind and place, each with its day. */
const KINDS = { indices: 'Indices', stocks: 'Stocks', etfs: 'ETFs', bonds: 'Bonds', forex: 'Currencies', commodities: 'Commodities', futures: 'Futures', options: 'Options', volatility: 'Volatility', crypto: 'Crypto', 'crypto-futures': 'Crypto futures', 'crypto-options': 'Crypto options', memes: 'Memes', economy: 'Economy' };
const PLACES = new Intl.DisplayNames('en', { type: 'region' });
const flag = code => (/^[A-Z]{2}$/.test(code) ? `${String.fromCodePoint(...[...code].map(letter => 127397 + letter.charCodeAt()))}\u2002` : '');
const region = code => (code === 'EU' ? 'Europe' : /^[A-Z]{2}$/.test(code) ? PLACES.of(code) : code === 'world' ? 'World' : code[0].toUpperCase() + code.slice(1));
/** A market's card: its day, and what to do with it. */
const card = (one, day) => el('div', { class: 'card', role: 'button', tabindex: 0, title: `Chart ${one.name}. Shift-click compares it.`, onclick: event => { chartIt(one.symbol, event.shiftKey); if (kept.mid !== 'chart' && !event.shiftKey) { kept.mid = 'chart'; keep(); desk(); } }, onkeydown: event => { if (event.key === 'Enter' && event.target === event.currentTarget) event.currentTarget.click(); } },
  el('div', { class: 't' }, el('b', {}, one.label || one.symbol), el('span', { class: 'mute' }, one.name === one.label ? '' : one.name)), day?.points?.length ? spark(day.points.map(point => point[1]), 158, 30) : el('div', { style: 'height:30px' }),
  el('div', { class: 't' }, el('span', {}, day ? num(day.price, day.decimals ?? 2) : ''), day && percent(day.change)),
  el('div', { class: 'do' }, el('button', { class: 'buy', onclick: event => { event.stopPropagation(); trade(one, 'buy'); } }, 'Buy'), el('button', { class: 'sell', onclick: event => { event.stopPropagation(); trade(one, 'sell'); } }, 'Sell'), !one.symbol.includes(':') && star(one)));
/** Charts `one`, with the order panel set to `side`. */
const trade = (one, side) => { if (!kept.open.includes('order')) kept.open.push('order'); kept.mid = 'chart'; ticket.side = side; keep(); chartIt(one.symbol); desk(); };
/** The days of `symbols`: Yahoo's by twenties, and the venues' own from their lists. */
const days = (name, symbols, every = 45, range = 2) => {
  const found = new Map(), yahoo = symbols.filter(symbol => !symbol.includes(':')), venues = new Set(symbols.filter(symbol => symbol.includes(':')).map(symbol => symbol.split(':')[0]));
  for (let k = 0; k < yahoo.length; k += 20) for (const one of need(name, ['spark', range, ...yahoo.slice(k, k + 20)], every).value || []) found.set(one.symbol, one);
  for (const venue of venues) if (/^(binance|binance-usdm|binance-coinm|hyperliquid|deribit)$/.test(venue)) for (const one of need(name, ['tickers', venue, '--json'], every).value || []) if (one.price) found.set(one.symbol, { ...one, decimals: Math.min(8, Math.max(2, Math.ceil(3 - Math.log10(one.price)))) });
  return found;
};
tool('markets', { at: 'mid', group: 'Trade', every: 45, find: text => { mine('markets', {}).text = text; }, draw: on => {
  const set = mine('markets', { kind: 'stocks', place: 'US', text: '', sort: 'none', many: 40 }), change_ = changes => { Object.assign(set, { many: 40 }, changes); keep(); draw('markets'); };
  const list = need('markets', set.text ? ['library', '--find', set.text, '--json'] : ['library', set.kind, '--json'], 86400);
  heads('markets', set.sort, () => [seek('Find any market', set.text, text => change_({ text })), el('span', { class: 'end' }), seg([['none', 'All'], ['up', 'Rising'], ['down', 'Falling']], set.sort, sort => change_({ sort }))]);
  if (!on.querySelector('.split')) on.replaceChildren(el('div', { class: 'split' }, el('div'), el('div')));
  const [side, main] = on.firstElementChild.children, top = main.scrollTop;
  side.replaceChildren(...Object.entries(KINDS).map(([key, name]) => el('button', { class: `side-row ${!set.text && key === set.kind ? 'on' : ''}`, onclick: () => { parts.markets.querySelector('.ctl').dataset.key = ''; change_({ kind: key, place: '', text: '' }); } }, name)));
  if (lacks(main, list, 'the markets')) return;
  const places = new Map(); if (!set.text) for (const one of list.value) places.set(one.region, (places.get(one.region) || 0) + 1);
  const at = places.has(set.place) ? set.place : places.size > 6 ? [...places].sort((a, b) => b[1] - a[1])[0][0] : '', all = list.value.filter(one => set.text || !at || one.region === at), found = days('markets', all.slice(0, set.sort === 'none' ? set.many : 160).map(one => one.symbol));
  let shown = all; if (set.sort !== 'none') shown = all.filter(one => found.has(one.symbol)).sort((a, b) => (found.get(b.symbol).change - found.get(a.symbol).change) * (set.sort === 'up' ? 1 : -1));
  main.replaceChildren(...[!set.text && places.size > 1 && el('div', { class: 'wrap', style: 'padding:10px 12px 0' }, chips([...places].sort((a, b) => b[1] - a[1]).filter(([code], k) => set.wide || k < 12 || code === at).map(([code, count]) => [code, flag(code) + region(code), count]), at, place => change_({ place })), places.size > 13 && el('button', { class: 'chip', onclick: () => change_({ wide: !set.wide }) }, set.wide ? 'Fewer' : `${places.size - 12} more`)),
    shown.length ? el('div', { class: 'cards' }, shown.slice(0, set.many).map(one => card(one, found.get(one.symbol)))) : el('div', { class: 'none' }, set.sort === 'none' ? 'No market goes by that.' : 'Getting their day…'),
    shown.length > set.many && el('div', { style: 'text-align:center;padding:4px 0 16px' }, el('button', { class: 'btn', onclick: () => { set.many += 40; draw('markets'); } }, `Show more of ${num(shown.length)}`))].filter(Boolean)); main.scrollTop = top;
} });
