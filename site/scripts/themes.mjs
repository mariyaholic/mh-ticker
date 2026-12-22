import {find,pressed,query,imagePath,reduced,syncURL} from './common.mjs';
import {palettes} from './palettes.mjs';

const nameOf = id=>({pc98:'PC-98',c64:'C64',ega:'EGA',gameboy:'Game Boy','amber-crt':'Amber CRT'}[id]??id.split('-').map(s=>s[0].toUpperCase()+s.slice(1)).join(' '));

const tierNotes = {
  Basic: 'Solid low-contrast palette tuned for reading beside a busy taskbar.',
  Gradients: 'Layered color gradient panel with crisp price typography.',
  Animated: 'Blends gently between three palette stops across a slow cycle.',
  Retro: 'Classic computer and CRT-inspired look with bitmap-style type.'
};

const INTERVAL = 3600;
const viewer = find('#viewer');
const showroom = find('.showroom');
const jump = find('#theme-jump');
const preview = find('#preview');
const bar = find('.slide-progress span');
const pauseBtn = find('#slide-toggle');
const statusEl = find('#slide-status');

let index = Math.max(0, palettes.findIndex(t => t.id === (query.get('theme') ?? 'pc98')));
let manualPaused = reduced.matches;
let hovering = false;
let focused = false;
let inView = false;
let timer = null;

// Populate grouped jump menu without 26 cards cluttering the page.
const tiers = [...new Set(palettes.map(t => t.tier))];
jump.innerHTML = tiers.map(tier =>
  `<optgroup label="${tier}">${palettes.filter(t => t.tier === tier).map(t =>
    `<option value="${t.id}">${nameOf(t.id)}</option>`).join('')}</optgroup>`
).join('');

function isPlaying() {
  return inView && !manualPaused && !hovering && !focused && !reduced.matches && !find('dialog').open;
}

function syncPlayback() {
  clearTimeout(timer);
  const playing = isPlaying();
  showroom.classList.toggle('is-playing', playing);
  if (pauseBtn) {
    pauseBtn.setAttribute('aria-pressed', String(manualPaused));
    pauseBtn.textContent = manualPaused ? 'Play' : 'Pause';
  }
  if (statusEl) {
    statusEl.textContent = reduced.matches ? 'Auto-advance off'
      : manualPaused ? 'Paused'
      : hovering ? 'Paused on hover'
      : focused ? 'Paused'
      : playing ? 'Playing' : 'Ready';
  }
  if (bar) {
    bar.style.transition = 'none';
    bar.style.transform = 'scaleX(0)';
    if (playing) {
      void bar.offsetWidth;
      bar.style.transition = `transform ${INTERVAL}ms linear`;
      bar.style.transform = 'scaleX(1)';
    }
  }
  if (playing) {
    timer = setTimeout(() => step(1, false), INTERVAL);
  }
}

function select(nextIndex, userAction = true) {
  index = (nextIndex + palettes.length) % palettes.length;
  const t = palettes[index];
  preview.style.opacity = '0.35';
  preview.src = preview.parentElement.href = imagePath(t.id);
  preview.alt = nameOf(t.id) + ' quote panel';
  requestAnimationFrame(() => { preview.style.opacity = '1'; });
  find('#selection').textContent = nameOf(t.id);
  find('#slide-count').textContent = `${index + 1} / ${palettes.length}`;
  find('#tier-badge').textContent = t.tier;
  find('#font-badge').textContent = t.font;
  find('#theme-desc').textContent = t.id === 'pc98'
    ? '16-color NEC PC-98 aesthetic with sharp bitmap lettering and an 8 s subtle cycle.'
    : `${tierNotes[t.tier]} ${t.tier === 'Animated' || t.tier === 'Retro' ? `Cycle: ${t.cycle} s.` : ''}`.trim();
  viewer.classList.toggle('retro', t.tier === 'Retro');
  jump.value = t.id;
  find('#share-status').textContent = '';
  if (userAction) syncURL();
  syncPlayback();
}

function step(delta, userAction = true) {
  select(index + delta, userAction);
}

find('#prev-slide').onclick = () => step(-1);
find('#next-slide').onclick = () => step(1);
pauseBtn.onclick = () => {
  manualPaused = !manualPaused;
  syncPlayback();
};
jump.onchange = () => {
  const target = palettes.findIndex(t => t.id === jump.value);
  if (target >= 0) select(target);
};
find('#loupe').onclick = e => {
  pressed(e.target, viewer.classList.toggle('magnified'));
};

showroom.addEventListener('mouseenter', () => { hovering = true; syncPlayback(); });
showroom.addEventListener('mouseleave', () => { hovering = false; syncPlayback(); });
showroom.addEventListener('focusin', () => { focused = true; syncPlayback(); });
showroom.addEventListener('focusout', e => {
  if (!showroom.contains(e.relatedTarget)) { focused = false; syncPlayback(); }
});
document.addEventListener('keydown', e => {
  if (find('dialog').open) return;
  if (!hovering && !focused) return;
  if (e.target.tagName === 'SELECT' || e.target.tagName === 'INPUT') return;
  if (e.key === 'ArrowLeft') { e.preventDefault(); step(-1); }
  if (e.key === 'ArrowRight') { e.preventDefault(); step(1); }
});
reduced.addEventListener('change', () => {
  if (reduced.matches) manualPaused = true;
  syncPlayback();
});
document.addEventListener('visibilitychange', syncPlayback);
new IntersectionObserver(([entry]) => {
  inView = entry.isIntersecting;
  syncPlayback();
}, { threshold: 0.2 }).observe(find('#themes'));

select(index, false);
