import './themes.mjs';
import {palettes} from './palettes.mjs';
import {SYMBOLS, fmtPrice, getSymbol, sparkPath, renderCandles} from './market-demo.mjs';
import {find,pressed,query,reduced,imagePath,syncURL,previewURL,copy} from './common.mjs';

const clock = find('#clock');
const dateEl = find('#win-date');
const tick = () => {
  const now = new Date();
  if (clock) clock.textContent = now.toTimeString().slice(0,5);
  if (dateEl) {
    const d = String(now.getDate()).padStart(2,'0');
    const m = String(now.getMonth()+1).padStart(2,'0');
    dateEl.textContent = `${d}/${m}/${now.getFullYear()}`;
  }
};
tick();
setInterval(tick,1000);

// Interactive Windows 11 flyout anchored above the left taskbar strip
const panel = find('#panel');
const strip = find('#strip');
const widen = find('#widen');
const opener = find('#open');
const flyoutGrid = find('#flyout-grid');
const flyoutChart = find('#flyout-chart');
const flyoutSvg = find('#flyout-svg');
let origin = strip;
let flight;
let flyoutSymbol = 'S&P';

function renderFlyoutCards() {
  if (!flyoutGrid) return;
  flyoutGrid.innerHTML = SYMBOLS.map(s => `
    <button type="button" class="mini-card" data-fsym="${s.id}" aria-pressed="${s.id===flyoutSymbol}">
      <div class="mini-top"><b>${s.id}</b><span class="${s.up?'pos':'neg'}">${s.pct}</span></div>
      <div class="mini-price">${fmtPrice(s.price, s.decimals)}</div>
      <svg class="mini-spark ${s.up?'pos':'neg'}" viewBox="0 0 110 22" aria-hidden="true"><polyline points="${sparkPath(s.spark,110,22)}"/></svg>
    </button>
  `).join('');
  for (const btn of flyoutGrid.querySelectorAll('[data-fsym]')) {
    btn.onclick = () => {
      flyoutSymbol = btn.dataset.fsym;
      for (const b of flyoutGrid.querySelectorAll('[data-fsym]')) pressed(b, b.dataset.fsym === flyoutSymbol);
      renderFlyoutChart();
      if (!panel.classList.contains('wide')) display(true, true);
    };
  }
}

function renderFlyoutChart() {
  if (!flyoutSvg) return;
  const s = getSymbol(flyoutSymbol);
  const symEl = find('#flyout-symbol');
  const metaEl = find('#flyout-meta');
  if (symEl) symEl.textContent = `${s.id} · ${fmtPrice(s.price, s.decimals)}`;
  if (metaEl) metaEl.textContent = activeRange;
  renderCandles(flyoutSvg, flyoutSymbol, activeRange, { compact: true });
}

function display(open, wide=false) {
  flight?.finish();
  const wasOpen = !panel.hidden;
  const from = (wasOpen?panel:strip).getBoundingClientRect();
  if (open) {
    renderFlyoutCards();
    panel.classList.toggle('wide', wide);
    flyoutChart.hidden = !wide;
    if (wide) renderFlyoutChart();
    panel.hidden = false;
  }
  for (const button of [opener,strip]) button.setAttribute('aria-expanded',String(open));
  opener.textContent = open?'Dock price strip':'Open price strip';
  strip.setAttribute('aria-label',open?'Dock ticker demonstration':'Open ticker demonstration');
  widen.setAttribute('aria-expanded',String(wide));
  widen.textContent = wide?'Hide chart':'Open chart';
  const to = (open?panel:strip).getBoundingClientRect();
  const bounds = open?to:from;
  const frame = r => ({ transform:`translate(${r.left-bounds.left}px,${r.top-bounds.top}px) scale(${r.width/bounds.width},${r.height/bounds.height})` });
  const settle = () => {
    panel.hidden = !open;
    (open?widen:origin).focus({preventScroll:true});
    flight = null;
  };
  if (reduced.matches) return settle();
  const out = 'cubic-bezier(0.333333, 1, 0.666667, 1)';
  const middle = Object.fromEntries(['left','top','width','height'].map(k=>[k,(from[k]+to[k])/2]));
  const frames = !wasOpen ? [{...frame(from),easing:out},frame(to)] : [
    {...frame(from),easing:'cubic-bezier(0.333333, 0, 0.666667, 0)'},
    {...frame(middle),easing:out},frame(to)
  ];
  const animation = flight = panel.animate(frames,!open?190:wasOpen?210:230);
  animation.onfinish = () => { if (animation===flight) settle(); };
}
for (const button of [opener,strip]) button.onclick = () => {
  if (panel.hidden) origin = button;
  display(panel.hidden);
};
find('#dock').onclick = () => display(false);
widen.onclick = () => display(true,!panel.classList.contains('wide'));
for (const icon of document.querySelectorAll('.win-icon')) {
  icon.onclick = () => { if (!panel.hidden) display(false); };
}
document.addEventListener('keydown',e=>{
  if (e.key==='Escape' && !panel.hidden && !find('dialog').open) display(false);
});
reduced.addEventListener('change',()=>flight?.finish());

// Interactive 6-card + 6-range candlestick workbench (#cards)
const cardsApp = find('#cards-app');
const cardsGrid = find('#cards-grid');
const cardsWorkspace = find('#cards-workspace');
const cardsTitlebar = find('#cards-titlebar');
const chartPane = find('#chart');
const candlesSvg = find('#candles-svg');
const chartSymbolEl = find('#chart-symbol');
const chartPriceEl = find('#chart-price');
const chartChangeEl = find('#chart-change');
const chartOhlcEl = find('#chart-ohlc');
const cnbcLink = find('#cnbc');
const notice = find('#notice');
const rangeButtons = [...document.querySelectorAll('[data-range]')];

let ultra = true;
let activeSymbol = 'S&P';
let activeRange = rangeButtons.some(b => b.dataset.range === query.get('range')) ? query.get('range') : '1D';
let chartInitialized = false;

function renderWorkbenchCards() {
  if (!cardsGrid) return;
  cardsGrid.innerHTML = SYMBOLS.map(s => {
    const pos = Math.max(0, Math.min(100, ((s.price - s.dayLow) / Math.max(s.dayHigh - s.dayLow, 1e-6)) * 100));
    return `
      <button type="button" class="card-tile" data-symbol="${s.id}" aria-pressed="${ultra && s.id===activeSymbol}">
        <div class="tile-head">
          <b>${s.id}</b>
          <span class="tile-src">${s.source}</span>
        </div>
        <div class="tile-price">${fmtPrice(s.price, s.decimals)}${s.unit ? ` <small>${s.unit}</small>` : ''}</div>
        <div class="tile-delta ${s.up?'pos':'neg'}">${s.pct} <span>${s.change}</span></div>
        <svg class="tile-spark ${s.up?'pos':'neg'}" viewBox="0 0 180 34" aria-hidden="true"><polyline points="${sparkPath(s.spark,180,34)}"/></svg>
        <div class="tile-range">
          <span>${fmtPrice(s.dayLow, s.decimals)}-${fmtPrice(s.dayHigh, s.decimals)}</span>
          <span class="range-track"><i style="left:${pos.toFixed(1)}%"></i></span>
        </div>
      </button>
    `;
  }).join('');
  for (const b of cardsGrid.querySelectorAll('[data-symbol]')) {
    b.onclick = () => {
      const symId = b.dataset.symbol;
      const sym = getSymbol(symId);
      if (!ultra) {
        cnbcLink.href = sym.url;
        notice.textContent = `Classic opens ${sym.id} (${sym.name}) on CNBC.`;
        return;
      }
      selectSymbol(symId);
    };
  }
}

function updateChart(animate = true) {
  if (!candlesSvg) return;
  const sym = getSymbol(activeSymbol);
  const stage = candlesSvg.parentElement;
  chartSymbolEl.textContent = sym.id;
  chartPriceEl.textContent = fmtPrice(sym.price, sym.decimals);
  chartChangeEl.textContent = sym.pct;
  chartChangeEl.className = sym.up ? 'pos' : 'neg';
  cnbcLink.href = sym.url;
  const defaultOhlc = `${sym.name} · ${activeRange} · Move across candles to inspect OHLC`;
  chartOhlcEl.textContent = defaultOhlc;
  rangeButtons.forEach(opt => pressed(opt, opt.dataset.range === activeRange));

  renderCandles(candlesSvg, activeSymbol, activeRange, {
    compact: false,
    onHover: text => { chartOhlcEl.textContent = text ?? defaultOhlc; }
  });
  candlesSvg.setAttribute('aria-label', `${sym.name} ${activeRange} candlestick chart`);

  if (animate && chartInitialized && !reduced.matches) {
    candlesSvg.animate(
      [{ opacity: 0.25, transform: 'translateY(4px)' }, { opacity: 1, transform: 'translateY(0)' }],
      { duration: 220, easing: 'cubic-bezier(.22, 1, .36, 1)' }
    );
    stage.classList.remove('retune');
    void stage.offsetWidth;
    stage.classList.add('retune');
  }
  chartInitialized = true;
  if (panel && !panel.hidden && panel.classList.contains('wide')) renderFlyoutChart();
}

function selectSymbol(symId) {
  activeSymbol = symId;
  flyoutSymbol = symId;
  const sym = getSymbol(symId);
  for (const b of cardsGrid.querySelectorAll('[data-symbol]')) pressed(b, b.dataset.symbol === symId);
  notice.textContent = `${sym.id} selected · ${sym.name} (${activeRange})`;
  updateChart(true);
}

for (const b of document.querySelectorAll('[data-build]')) b.onclick = () => {
  const next = b.dataset.build === 'Ultra';
  if (next === ultra) return;
  ultra = next;
  for (const opt of document.querySelectorAll('[data-build]')) pressed(opt, b === opt);
  cardsWorkspace.classList.toggle('is-classic', !ultra);
  chartPane.hidden = !ultra;
  cardsTitlebar.innerHTML = `<span class="panel-dot" aria-hidden="true"></span>${ultra ? 'MH Ticker Ultra' : 'MH Ticker Classic'}`;
  find('#behavior').textContent = ultra
    ? 'Click any card to switch the inline candle chart.'
    : 'Classic opens clicked quotes directly on CNBC.';
  for (const card of cardsGrid.querySelectorAll('[data-symbol]')) {
    if (ultra) pressed(card, card.dataset.symbol === activeSymbol);
    else card.removeAttribute('aria-pressed');
  }
  notice.textContent = ultra
    ? `${activeSymbol} selected · ${getSymbol(activeSymbol).name} (${activeRange})`
    : 'Classic mode active · Click any card to preview its CNBC link.';
  if (ultra) updateChart(false);
};

for (const b of rangeButtons) {
  b.onclick = () => {
    activeRange = b.dataset.range;
    notice.textContent = `${activeSymbol} selected · ${getSymbol(activeSymbol).name} (${activeRange})`;
    updateChart(true);
    syncURL();
  };
}

renderWorkbenchCards();
updateChart(false);
if (query.has('theme') || query.has('range')) syncURL();

// Closed market toggle synced with taskbar tray and left strip status dots
for (const button of document.querySelectorAll('[data-state]')) button.onclick = () => {
  const stale = button.dataset.state === 'stale';
  for (const option of document.querySelectorAll('[data-state]')) pressed(option, option === button);
  document.body.classList.toggle('stale', stale);
  find('#tray').setAttribute('aria-label', stale ? 'Stale quote' : 'Fresh quote');
  find('#value').textContent = stale ? 'XAU 3,880.04 USD' : 'BTC 65,161 USD';
  find('#age').textContent = stale ? 'Market closed (2h 58m 37s ago)' : 'Updated 8 s ago';
  find('#alarm').textContent = stale ? 'Last close kept, alerts silenced' : 'Alerts active';
};

copy('#copy',()=>find('.terminal code').textContent,'#copy-result');
copy('#share',()=>{const url=previewURL();url.hash='themes';return url.href;},'#share-status');

// Lightbox dialog for theme and contrast captures
const dialog = find('dialog');
let captures, index;
function showCapture(delta=0) {
  index = (index+delta+captures.length)%captures.length;
  const [id,caption] = captures[index];
  find('#full').src = imagePath(id);
  find('#full').alt = find('#caption').textContent = caption;
  find('.viewport').scrollTo(0,0);
}
for (const link of document.querySelectorAll('[data-gallery]')) link.onclick = event=>{
  if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
  event.preventDefault();
  captures = {
    themes:palettes.map(t=>[t.id,`${t.id} · ${t.tier}`]),
    access:[...document.querySelectorAll('.samples a')].map(a=>[a.getAttribute('href').split('/').pop().slice(0,-4),a.querySelector('img').alt])
  }[link.dataset.gallery];
  index = captures.findIndex(([id])=>link.href.includes('/'+id+'.'));
  pressed(find('#zoom'),false);
  showCapture();
  dialog.showModal();
};
find('#previous').onclick = ()=>showCapture(-1);
find('#next').onclick = ()=>showCapture(1);
find('#close').onclick = ()=>dialog.close();
find('#zoom').onclick = e=>pressed(e.target,e.target.getAttribute('aria-pressed')!=='true');
dialog.onkeydown = e=>{
  if (['ArrowLeft','ArrowRight'].includes(e.key)) {
    e.preventDefault();
    showCapture(e.key==='ArrowLeft'?-1:1);
  }
};

// Scroll-spy & reveals
document.documentElement.classList.add('ready');
const navLinks = [...document.querySelectorAll('header .links a[href^="#"]')];
if (navLinks.length) {
  const spy = () => {
    let active = navLinks[0];
    for (const a of navLinks) {
      const el = find(a.getAttribute('href'));
      if (el && el.getBoundingClientRect().top <= innerHeight * 0.32) active = a;
    }
    for (const a of navLinks) {
      if (a === active) a.setAttribute('aria-current', 'location');
      else a.removeAttribute('aria-current');
    }
  };
  window.addEventListener('scroll', spy, {passive: true});
  spy();
}
if (!reduced.matches) {
  const revealTargets = [...document.querySelectorAll('[data-reveal],.line')];
  const show = el => { el.classList.remove('waiting'); el.classList.add('in-view'); };
  const observer = new IntersectionObserver(entries=>{
    for (const entry of entries) if (entry.isIntersecting) {
      show(entry.target);
      observer.unobserve(entry.target);
    }
  },{rootMargin:'80px'});
  for (const block of revealTargets) {
    if (block.getBoundingClientRect().top < innerHeight) {
      show(block);
      continue;
    }
    block.classList.add('waiting');
    block.onfocusin = ()=>show(block);
    observer.observe(block);
  }
  const sweep = () => {
    for (const block of revealTargets) {
      if (block.classList.contains('waiting') && block.getBoundingClientRect().top <= innerHeight + 80) {
        show(block);
        observer.unobserve(block);
      }
    }
  };
  window.addEventListener('scroll', sweep, {passive: true});
}
