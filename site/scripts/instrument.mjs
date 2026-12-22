import './themes.mjs';
import {palettes} from './palettes.mjs';
import {find,pressed,query,reduced,imagePath,syncURL,previewURL,copy} from './common.mjs';

const clock = find('#clock');
const tick = () => clock.textContent = new Date().toTimeString().slice(0,5);
tick();
setInterval(tick,1000);

const panel = find('#panel');
const strip = find('#strip');
const widen = find('#widen');
const opener = find('#open');
let origin = strip;
let flight;
function display(open,wide=false) {
  flight?.finish();
  const wasOpen = !panel.hidden;
  const from = (wasOpen?panel:strip).getBoundingClientRect();
  const img = find('#panel-image');
  if (open) {
    img.src = imagePath(wide?'wide-range-1d':'midnight');
    img.width = wide?1488:760;
    img.alt = wide?'S&P locked beside a 1D candle chart':'Midnight panel with six quote cards';
    panel.classList.toggle('wide',wide);
    panel.hidden = false;
  }
  for (const button of [opener,strip]) button.setAttribute('aria-expanded',String(open));
  opener.textContent = open?'Dock price strip':'Open price strip';
  strip.setAttribute('aria-label',open?'Dock ticker demonstration':'Open ticker demonstration');
  widen.setAttribute('aria-expanded',String(wide));
  widen.textContent = wide?'Close candle chart':'Open candle chart';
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
document.addEventListener('keydown',e=>{
  if (e.key==='Escape' && !panel.hidden && !find('dialog').open) display(false);
});
reduced.addEventListener('change',()=>flight?.finish());

const notice = find('#notice');
let ultra = true;
let locked = 'S&P';
function lock(symbol) {
  locked = symbol;
  for (const b of document.querySelectorAll('[data-symbol]')) {
    if (ultra) pressed(b,symbol===b.dataset.symbol);
    else b.removeAttribute('aria-pressed');
  }
  find('#chart').hidden = find('#cnbc').hidden = !locked;
  notice.textContent = locked ? `${locked} selected. All six chart captures show S&P.` :
    ultra?'No card selected. Click a quote to open the chart.':'Classic opens quotes directly on CNBC. Demo stays on this page.';
}
for (const b of document.querySelectorAll('[data-build]')) b.onclick = () => {
  const next = b.dataset.build==='Ultra';
  if (next===ultra) return;
  ultra = next;
  for (const opt of document.querySelectorAll('[data-build]')) pressed(opt,b===opt);
  find('#behavior').textContent = ultra?'Click a card to open its candle chart.':'Click a card to preview its CNBC link.';
  lock(null);
};
for (const b of document.querySelectorAll('[data-symbol]')) b.onclick = () => {
  const symbol = b.dataset.symbol;
  if (!ultra) notice.textContent = `Classic would open ${symbol} on CNBC. This demo stays here.`;
  else lock(locked===symbol?null:symbol);
};
find('#cnbc').onclick = () => notice.textContent = `Ultra would open ${locked} on CNBC. This demo keeps ${locked} locked here.`;

const rangeButtons = [...document.querySelectorAll('[data-range]')];
let candleAnim = null;
let candleGhostAnim = null;
function setRange(button) {
  rangeButtons.forEach(opt=>pressed(opt,button===opt));
  const range = button.dataset.range;
  const img = find('#candles');
  const stage = img.parentElement;
  const nextSrc = `./assets/images/wide-range-${range.toLowerCase()}.webp`;
  const prevSrc = img.getAttribute('src');
  if (!reduced.matches && prevSrc && prevSrc !== nextSrc) {
    candleAnim?.cancel();
    candleGhostAnim?.cancel();
    stage.querySelectorAll('.slide-ghost').forEach(el=>el.remove());
    const ghost = document.createElement('img');
    ghost.className = 'slide-ghost';
    ghost.alt = '';
    ghost.setAttribute('aria-hidden','true');
    ghost.src = img.currentSrc || prevSrc;
    stage.append(ghost);
    img.src = stage.href = nextSrc;
    const ease = 'cubic-bezier(.22, 1, .36, 1)';
    const gAnim = candleGhostAnim = ghost.animate([{opacity:1},{opacity:0}],{duration:260,easing:ease,fill:'forwards'});
    const cleanup = ()=>{ghost.remove();if(candleGhostAnim===gAnim)candleGhostAnim=null;};
    gAnim.onfinish = cleanup;
    gAnim.oncancel = cleanup;
    candleAnim = img.animate([{opacity:0.25,transform:'scale(1.012)'},{opacity:1,transform:'scale(1)'}],{duration:260,easing:ease});
    stage.classList.remove('retune');
    void stage.offsetWidth;
    stage.classList.add('retune');
  } else {
    img.src = stage.href = nextSrc;
  }
  img.alt = `Ultra with S&P locked beside the ${range} candle chart`;
  find('#range-name').textContent = range;
}
for (const b of rangeButtons) {
  b.setAttribute('role','button');
  b.onclick = e=>{e.preventDefault();setRange(b);syncURL();};
  b.onkeydown = e=>{if (e.key===' ') {e.preventDefault();b.click();}};
}
setRange(rangeButtons.find(b=>b.dataset.range===query.get('range'))??rangeButtons[0]);
if (query.has('theme') || query.has('range')) syncURL();

for (const button of document.querySelectorAll('[data-state]')) button.onclick = () => {
  const stale = button.dataset.state==='stale';
  for (const option of document.querySelectorAll('[data-state]')) pressed(option,option===button);
  document.body.classList.toggle('stale',stale);
  find('#tray').setAttribute('aria-label',stale?'Stale quote':'Fresh quote');
  find('#value').textContent = stale?'XAU 3,880.04 USD':'BTC 65,161 USD';
  find('#age').textContent = stale?'Market closed (2h 58m 37s ago)':'Updated 8 s ago';
  find('#alarm').textContent = stale?'Last close kept, alerts silenced':'Alerts active';
};
copy('#copy',()=>find('.terminal code').textContent,'#copy-result');
copy('#share',()=>{const url=previewURL();url.hash='themes';return url.href;},'#share-status');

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
    ranges:rangeButtons.map(b=>['wide-range-'+b.dataset.range.toLowerCase(),'S&P · '+b.dataset.range]),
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
