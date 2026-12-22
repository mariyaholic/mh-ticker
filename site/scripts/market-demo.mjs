export const SYMBOLS = [
  {
    id: 'XAU',
    name: 'Gold Spot',
    price: 4155.24,
    unit: 'USD',
    decimals: 2,
    change: '+24.64',
    pct: '+0.62%',
    up: true,
    prev: 4130.60,
    dayLow: 4102.50,
    dayHigh: 4190.00,
    w52Low: 3940,
    w52High: 4381,
    source: 'CNBC · 4s',
    url: 'https://www.cnbc.com/quotes/XAU=',
    spark: [4126, 4132, 4129, 4138, 4144, 4140, 4148, 4152, 4147, 4151, 4158, 4155.24],
  },
  {
    id: 'XAG',
    name: 'Silver Spot',
    price: 56.590,
    unit: 'USD',
    decimals: 3,
    change: '-0.176',
    pct: '-0.31%',
    up: false,
    prev: 56.766,
    dayLow: 56.020,
    dayHigh: 57.100,
    w52Low: 38,
    w52High: 59,
    source: 'CNBC · 4s',
    url: 'https://www.cnbc.com/quotes/XAG=',
    spark: [56.82, 56.76, 56.79, 56.71, 56.66, 56.72, 56.63, 56.58, 56.64, 56.60, 56.54, 56.590],
  },
  {
    id: 'BTC',
    name: 'Bitcoin',
    price: 112480,
    unit: 'USD',
    decimals: 0,
    change: '+2,140',
    pct: '+1.94%',
    up: true,
    prev: 110340,
    dayLow: 109800,
    dayHigh: 113200,
    w52Low: 74200,
    w52High: 126500,
    source: 'CNBC · 4s · 24.8B',
    url: 'https://www.cnbc.com/quotes/BTC.CM=',
    spark: [110420, 110950, 110680, 111240, 111080, 111560, 111940, 111710, 112180, 112320, 112090, 112480],
  },
  {
    id: 'DOW',
    name: 'Dow Jones',
    price: 52048,
    unit: '',
    decimals: 0,
    change: '-219',
    pct: '-0.42%',
    up: false,
    prev: 52267,
    dayLow: 51980,
    dayHigh: 52410,
    w52Low: 39800,
    w52High: 53120,
    source: 'CNBC delayed · 10m',
    url: 'https://www.cnbc.com/quotes/.DJI',
    spark: [52310, 52264, 52290, 52218, 52242, 52186, 52140, 52175, 52110, 52088, 52024, 52048],
  },
  {
    id: 'S&P',
    name: 'S&P 500',
    price: 6712.30,
    unit: '',
    decimals: 2,
    change: '+12.10',
    pct: '+0.18%',
    up: true,
    prev: 6700.20,
    dayLow: 6681.00,
    dayHigh: 6733.00,
    w52Low: 4810,
    w52High: 6802,
    source: 'CNBC delayed · 10m',
    url: 'https://www.cnbc.com/quotes/.SPX',
    spark: [6692, 6698, 6695, 6701, 6697, 6704, 6708, 6703, 6711, 6709, 6716, 6712.30],
  },
  {
    id: 'NAS',
    name: 'Nasdaq Composite',
    price: 29801.50,
    unit: '',
    decimals: 2,
    change: '+163.50',
    pct: '+0.55%',
    up: true,
    prev: 29638.00,
    dayLow: 29600.00,
    dayHigh: 29910.00,
    w52Low: 20600,
    w52High: 29910,
    source: 'CNBC delayed · 10m',
    url: 'https://www.cnbc.com/quotes/.IXIC',
    spark: [29642, 29674, 29660, 29695, 29712, 29698, 29736, 29724, 29768, 29782, 29774, 29801.50],
  },
];

const RANGE_META = {
  '1D': { count: 44, interval: '5m', volScale: 0.0055, driftScale: 0.004, labels: ['22:00', '00:00', '02:00', '04:00'] },
  '5D': { count: 44, interval: '1h', volScale: 0.011, driftScale: 0.014, labels: ['Mon', 'Tue', 'Wed', 'Thu', 'Fri'] },
  '1M': { count: 44, interval: '1d', volScale: 0.022, driftScale: 0.036, labels: ['Wk 1', 'Wk 2', 'Wk 3', 'Wk 4'] },
  '6M': { count: 44, interval: '3d', volScale: 0.048, driftScale: 0.085, labels: ['Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'] },
  '1Y': { count: 44, interval: '1w', volScale: 0.075, driftScale: 0.145, labels: ['Jan', 'Apr', 'Jul', 'Oct', 'Dec'] },
  '5Y': { count: 44, interval: '1m', volScale: 0.14, driftScale: 0.34, labels: ['2022', '2023', '2024', '2025', '2026'] },
};

const SVG_NS = 'http://www.w3.org/2000/svg';

function svgEl(tag, attrs = {}) {
  const node = document.createElementNS(SVG_NS, tag);
  for (const [k, v] of Object.entries(attrs)) node.setAttribute(k, String(v));
  return node;
}

function hashSeed(text) {
  let h = 2166136261;
  for (let i = 0; i < text.length; i++) {
    h ^= text.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

function makeRng(seed) {
  let s = seed || 1;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function fmtPrice(val, decimals = 2) {
  return val.toLocaleString('en-US', { minimumFractionDigits: decimals, maximumFractionDigits: decimals });
}

function fmtVol(v) {
  if (v >= 1e9) return (v / 1e9).toFixed(1) + 'B';
  if (v >= 1e6) return (v / 1e6).toFixed(1) + 'M';
  if (v >= 1e3) return (v / 1e3).toFixed(0) + 'K';
  return String(Math.round(v));
}

function barLabel(range, i, count) {
  const frac = i / Math.max(1, count - 1);
  if (range === '1D') {
    const mins = Math.round(frac * 390);
    const h = (21 + Math.floor((30 + mins) / 60)) % 24;
    const m = (30 + mins) % 60;
    return `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}`;
  }
  if (range === '5D') {
    const days = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri'];
    const d = Math.min(4, Math.floor(frac * 5));
    const hr = 9 + Math.round((frac * 5 - d) * 7);
    return `${days[d]} ${String(hr).padStart(2, '0')}:00`;
  }
  if (range === '1M') return `Day ${Math.max(1, Math.round(frac * 30))}`;
  if (range === '6M') {
    const m = ['Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
    return m[Math.min(5, Math.floor(frac * 6))] + ` ${Math.max(1, Math.round(((frac * 6) % 1) * 28))}`;
  }
  if (range === '1Y') {
    const m = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
    return m[Math.min(11, Math.floor(frac * 12))] + ' 2026';
  }
  const yr = 2022 + Math.min(4, Math.floor(frac * 5));
  const m = ['Jan', 'Apr', 'Jul', 'Oct'];
  return `${m[Math.min(3, Math.floor(((frac * 5) % 1) * 4))]} ${yr}`;
}

export function getSymbol(id) {
  return SYMBOLS.find(s => s.id === id) ?? SYMBOLS[4];
}

export function generateSeries(symId, range) {
  const sym = getSymbol(symId);
  const meta = RANGE_META[range] ?? RANGE_META['1D'];
  const rng = makeRng(hashSeed(`${sym.id}:${range}`));
  const n = meta.count;
  const end = sym.price;
  const direction = sym.up ? 1 : -1;
  const start = range === '1D'
    ? sym.prev * (1 + (rng() - 0.5) * 0.002)
    : end / (1 + direction * meta.driftScale * (0.45 + rng() * 0.55));

  // Build smoothed random walk anchored at start and exact current price at end.
  const raw = [start];
  const stepVol = (end * meta.volScale) / Math.sqrt(n) * 1.45;
  for (let i = 1; i < n; i++) {
    raw.push(raw[i - 1] + (rng() - 0.485) * stepVol);
  }
  const delta = end - raw[n - 1];
  const closes = raw.map((v, i) => v + delta * (i / (n - 1)));
  closes[n - 1] = end;

  const baseVol = sym.id === 'BTC' ? 680000 : sym.id === 'NAS' ? 42000000 : sym.id === 'S&P' ? 28000000 : 1200000;
  const candles = [];
  for (let i = 0; i < n; i++) {
    const o = i === 0 ? start : closes[i - 1];
    const c = closes[i];
    const body = Math.abs(c - o);
    const wickScale = Math.max(stepVol * 0.35, body * 0.45);
    const h = Math.max(o, c) + rng() * wickScale;
    const l = Math.min(o, c) - rng() * wickScale;
    const vol = baseVol * (0.45 + rng() * 1.15 + (body / Math.max(stepVol, 1e-6)) * 0.55);
    candles.push({
      o, h, l, c, vol,
      time: barLabel(range, i, n),
      up: c >= o,
    });
  }
  return { sym, meta, candles };
}

export function sparkPath(values, width = 180, height = 34) {
  const min = Math.min(...values);
  const max = Math.max(...values);
  const span = Math.max(max - min, 1e-6);
  return values.map((v, i) => {
    const x = (i / Math.max(1, values.length - 1)) * width;
    const y = 3 + (1 - (v - min) / span) * (height - 6);
    return `${x.toFixed(1)},${y.toFixed(1)}`;
  }).join(' ');
}

export function renderCandles(svg, symId, range, { compact = false, onHover = null } = {}) {
  const { sym, meta, candles } = generateSeries(symId, range);
  const W = compact ? 340 : 620;
  const H = compact ? 186 : 304;
  const padL = 8;
  const padR = compact ? 52 : 66;
  const padT = compact ? 12 : 16;
  const padB = compact ? 22 : 26;
  const plotW = W - padL - padR;
  const plotH = H - padT - padB;
  const priceH = plotH * 0.78;
  const volTop = padT + priceH + 8;
  const volH = plotH - priceH - 8;

  let hi = Math.max(...candles.map(c => c.h));
  let lo = Math.min(...candles.map(c => c.l));
  if (range === '1D') {
    hi = Math.max(hi, sym.prev);
    lo = Math.min(lo, sym.prev);
  }
  const padPrice = Math.max((hi - lo) * 0.08, sym.price * 0.0005);
  hi += padPrice;
  lo -= padPrice;
  const maxVol = Math.max(...candles.map(c => c.vol), 1);

  const yOf = p => padT + (1 - (p - lo) / (hi - lo)) * priceH;
  const slot = plotW / candles.length;
  const bodyW = Math.max(2, Math.floor(slot * 0.62));
  const xOf = i => padL + i * slot + slot / 2;

  svg.setAttribute('viewBox', `0 0 ${W} ${H}`);
  svg.replaceChildren();

  // Subtle horizontal gridlines + right price ticks (skip tick label when overlapping live tag)
  const lastY = yOf(sym.price);
  const ticks = compact ? 3 : 5;
  for (let i = 0; i < ticks; i++) {
    const val = lo + ((hi - lo) * i) / (ticks - 1);
    const y = yOf(val);
    svg.append(svgEl('line', { x1: padL, x2: W - padR, y1: y.toFixed(1), y2: y.toFixed(1), class: 'cg-grid' }));
    if (Math.abs(y - lastY) >= 16) {
      const label = svgEl('text', { x: W - padR + 6, y: (y + 3.5).toFixed(1), class: 'cg-axis' });
      label.textContent = fmtPrice(val, sym.decimals);
      svg.append(label);
    }
  }

  // Previous close reference line on 1D
  if (range === '1D') {
    const py = yOf(sym.prev);
    svg.append(svgEl('line', { x1: padL, x2: W - padR, y1: py.toFixed(1), y2: py.toFixed(1), class: 'cg-prev' }));
    const pt = svgEl('text', { x: padL + 4, y: (py - 4).toFixed(1), class: 'cg-prev-lbl' });
    pt.textContent = 'prev';
    svg.append(pt);
  }

  // Candles & volume bars
  const group = svgEl('g', { class: 'cg-series' });
  candles.forEach((c, i) => {
    const cx = xOf(i);
    const cls = c.up ? 'cg-up' : 'cg-dn';
    const vh = Math.max(2, (c.vol / maxVol) * volH);
    group.append(svgEl('rect', {
      x: (cx - bodyW / 2).toFixed(1),
      y: (volTop + volH - vh).toFixed(1),
      width: bodyW,
      height: vh.toFixed(1),
      class: `${cls} cg-vol`,
    }));
    group.append(svgEl('line', {
      x1: cx.toFixed(1), x2: cx.toFixed(1),
      y1: yOf(c.h).toFixed(1), y2: yOf(c.l).toFixed(1),
      class: `${cls} cg-wick`,
    }));
    const yo = yOf(c.o);
    const yc = yOf(c.c);
    group.append(svgEl('rect', {
      x: (cx - bodyW / 2).toFixed(1),
      y: Math.min(yo, yc).toFixed(1),
      width: bodyW,
      height: Math.max(1.6, Math.abs(yc - yo)).toFixed(1),
      rx: 0.6,
      class: `${cls} cg-body`,
    }));
  });
  svg.append(group);

  // Live price tag on right axis
  const tagCls = sym.up ? 'cg-tag-up' : 'cg-tag-dn';
  svg.append(svgEl('rect', { x: W - padR + 2, y: (lastY - 9).toFixed(1), width: padR - 4, height: 18, rx: 3, class: tagCls }));
  const tagText = svgEl('text', { x: W - padR + 6, y: (lastY + 3.5).toFixed(1), class: 'cg-tag-txt' });
  tagText.textContent = fmtPrice(sym.price, sym.decimals);
  svg.append(tagText);

  // Bottom time labels
  const labels = meta.labels;
  labels.forEach((txt, i) => {
    const lx = padL + (plotW * i) / Math.max(1, labels.length - 1);
    const anchor = i === 0 ? 'start' : i === labels.length - 1 ? 'end' : 'middle';
    const lt = svgEl('text', { x: lx.toFixed(1), y: H - 6, 'text-anchor': anchor, class: 'cg-axis' });
    lt.textContent = txt;
    svg.append(lt);
  });

  // Crosshair overlay for interactive inspection
  const cross = svgEl('g', { class: 'cg-cross', visibility: 'hidden' });
  const cv = svgEl('line', { y1: padT, y2: padT + plotH });
  const ch = svgEl('line', { x1: padL, x2: W - padR });
  const dot = svgEl('circle', { r: 3.5 });
  cross.append(cv, ch, dot);
  svg.append(cross);

  if (onHover) {
    svg.onpointermove = e => {
      const rect = svg.getBoundingClientRect();
      if (!rect.width) return;
      const sx = ((e.clientX - rect.left) / rect.width) * W;
      const idx = Math.max(0, Math.min(candles.length - 1, Math.floor((sx - padL) / slot)));
      const c = candles[idx];
      const cx = xOf(idx);
      const cy = yOf(c.c);
      cv.setAttribute('x1', cx.toFixed(1));
      cv.setAttribute('x2', cx.toFixed(1));
      ch.setAttribute('y1', cy.toFixed(1));
      ch.setAttribute('y2', cy.toFixed(1));
      dot.setAttribute('cx', cx.toFixed(1));
      dot.setAttribute('cy', cy.toFixed(1));
      cross.setAttribute('visibility', 'visible');
      onHover(`${c.time} · O ${fmtPrice(c.o, sym.decimals)} · H ${fmtPrice(c.h, sym.decimals)} · L ${fmtPrice(c.l, sym.decimals)} · C ${fmtPrice(c.c, sym.decimals)} · Vol ${fmtVol(c.vol)}`);
    };
    svg.onpointerleave = () => {
      cross.setAttribute('visibility', 'hidden');
      onHover(null);
    };
  }

  return { sym, meta, candles };
}
