import { find, setRange } from './common.mjs';

const reduced = matchMedia('(prefers-reduced-motion: reduce)');
const desktop = find('#desktop');
const panel = find('#panel');
const strip = find('#strip');
const widen = find('#widen');
const outline = find('#outline');
let flight;

// Two half-duration cubic segments reproduce ease_in_out in src/ui.rs.
function glide(from, to, duration, expanding) {
  const base = outline.parentElement.getBoundingClientRect();
  const frame = t => {
    const at = key => from[key] + (to[key] - from[key]) * t;
    return {
      left: at('left') - base.left + 'px', top: at('top') - base.top + 'px',
      width: at('width') + 'px', height: at('height') + 'px'
    };
  };
  const out = 'cubic-bezier(0.333333, 1, 0.666667, 1)';
  const frames = expanding ? [{ ...frame(0), easing: out }, frame(1)] : [
    { ...frame(0), easing: 'cubic-bezier(0.333333, 0, 0.666667, 0)' },
    { ...frame(0.5), easing: out }, frame(1)
  ];
  const settle = () => {
    outline.hidden = true;
    panel.style.visibility = '';
    flight = null;
  };
  if (reduced.matches) return settle();
  panel.style.visibility = 'hidden';
  outline.hidden = false;
  flight = outline.animate(frames, duration);
  flight.onfinish = settle;
}

function display(open, wide = false) {
  if (flight) {
    flight.cancel();
    flight = null;
  }
  const wasOpen = !panel.hidden;
  const from = (wasOpen ? panel : strip).getBoundingClientRect();
  const image = find('#panel-image');
  image.src = wide ? './assets/images/wide-range-1d.png' : './assets/images/midnight.png';
  image.width = wide ? 1488 : 760;
  image.alt = wide ? 'S&P locked beside a 1D candle chart' : 'Midnight panel with six quote cards';
  panel.classList.toggle('wide', wide);
  panel.hidden = !open;
  desktop.classList.toggle('open', open);
  strip.setAttribute('aria-expanded', String(open));
  strip.setAttribute('aria-label', open ? 'Dock ticker demonstration' : 'Open ticker demonstration');
  widen.setAttribute('aria-expanded', String(wide));
  widen.textContent = wide ? 'Close candle chart' : 'Open candle chart';
  const to = (open ? panel : strip).getBoundingClientRect();
  glide(from, to, !open ? 190 : wasOpen ? 210 : 230, !wasOpen);
  const focus = () => (open ? widen : strip).focus({ preventScroll: true });
  if (flight) flight.addEventListener('finish', focus);
  else focus();
}

strip.addEventListener('click', () => display(panel.hidden));
widen.addEventListener('click', () => display(true, !panel.classList.contains('wide')));
find('#dock').addEventListener('click', () => display(false));
desktop.addEventListener('keydown', event => {
  if (event.key === 'Escape' && !panel.hidden) display(false);
});

const card = find('#card');
const notice = find('#cnbc-notice');
const ultra = () => find('[name=build]:checked').value === 'Ultra';
function lock(active) {
  find('#locked').hidden = find('#cnbc').hidden = !active;
  find('#lock').textContent = active ? 'Locked' : 'Unlocked';
  if (ultra()) card.setAttribute('aria-pressed', String(active));
  else card.removeAttribute('aria-pressed');
}

function changeBuild() {
  lock(false);
  find('#behavior').textContent = ultra()
    ? 'Click the S&P card to lock it and open the candle chart. Click again to unlock it.'
    : 'Click the S&P card. Classic opens the symbol on CNBC. The card stays unlocked and Classic has no candle pane.';
  notice.textContent = 'Demonstration only. All quotes and charts stay on this page.';
}
find('#cards fieldset').addEventListener('change', changeBuild);
changeBuild();
card.addEventListener('click', () => {
  if (!ultra()) {
    notice.textContent = 'Classic would open S&P on CNBC. This demonstration keeps you here.';
    return;
  }
  const active = find('#locked').hidden;
  lock(active);
  notice.textContent = active ? 'S&P locked. Choose a candle range below.'
    : 'S&P unlocked. The candle pane is closed.';
});
find('#cnbc').addEventListener('click', event => {
  event.preventDefault();
  notice.textContent = 'Ultra would open S&P on CNBC. This demo leaves the card locked here.';
  notice.focus();
});
find('.ranges').addEventListener('change', event => setRange(event.target.value));
find('#closed fieldset').addEventListener('change', event => {
  find('#fresh').hidden = event.target.value !== 'fresh';
  find('#stale').hidden = event.target.value !== 'stale';
});

const canvas = find('canvas');
const ctx = canvas.getContext('2d');
const pause = find('#pause');
const stops = [[16,20,44], [30,24,62], [44,26,58]];
// Rust's loop_ring uses 32 brushes per segment plus a closing brush.
const ring = stops.flatMap((start, i) =>
  Array.from({ length: 32 }, (_, j) => {
    const end = stops[(i + 1) % 3];
    const rgb = start.map((v, k) => Math.round(v + (end[k] - v) * j / 32));
    return 'rgb(' + rgb.join(',') + ')';
  })
);
ring.push(ring[0]);
let elapsed = 0;
let previous = 0;
let timer;
let visible = false;
let paused = false;
function paint() {
  const offset = Math.floor((elapsed % 12000) / 12000 * ring.length);
  for (let i = 0; i < 96; i++) {
    const top = Math.floor(i * canvas.height / 96);
    ctx.fillStyle = ring[(i + offset) % ring.length];
    ctx.fillRect(0, top, canvas.width, Math.floor((i + 1) * canvas.height / 96) - top);
  }
}
function motion() {
  clearInterval(timer);
  pause.hidden = reduced.matches;
  find('#still').hidden = !reduced.matches;
  if (reduced.matches) elapsed = 0;
  paint();
  if (reduced.matches || paused || !visible || document.hidden || find('#motion').hidden) return;
  previous = performance.now();
  timer = setInterval(() => {
    const now = performance.now();
    elapsed += now - previous;
    previous = now;
    paint();
  }, 100);
}
pause.addEventListener('click', () => {
  paused = !paused;
  pause.textContent = paused ? 'Resume motion' : 'Pause motion';
  motion();
});
new IntersectionObserver(([entry]) => {
  visible = entry.isIntersecting;
  motion();
}).observe(canvas);
document.addEventListener('visibilitychange', motion);
reduced.addEventListener('change', () => {
  flight?.finish();
  motion();
});

const samples = [
  ['midnight', '9 Basic', 'A single background colour fills the panel. Midnight is the Classic theme.'],
  ['aurora', '6 Gradients', 'Aurora blends violet into rose across the panel.'],
  ['drift', '5 Animated', 'Drift cycles through blue, indigo and violet in 12 s. Vaporwave takes 6 s. The swatch shows Drift at 10 frames per second.'],
  ['pc98', '6 Retro', 'PC-98 pairs gold accents with MS Gothic. The background uses 16 bands and a scanline every third row.']
];
function selectTier() {
  const index = Number(find('[name=tier]:checked').value);
  const [name, group, note] = samples[index];
  find('.mechanical').style.setProperty('--index', index);
  find('#tier-title').textContent = name + ' · ' + group + ' themes';
  find('#tier-note').textContent = note;
  find('#preview').src = './assets/images/' + name + '.png';
  find('#preview').alt = name + ' quote panel';
  find('.bezel').classList.toggle('pixel', name === 'pc98');
  find('#detail').hidden = name !== 'pc98';
  find('#motion').hidden = name !== 'drift';
  find('#browse').href = './themes/?theme=' + name + '&range=1D';
  motion();
}
find('.mechanical').addEventListener('change', selectTier);
selectTier();

find('#copy').addEventListener('click', async () => {
  const command = find('.command code');
  const status = find('#copy-result');
  try {
    await navigator.clipboard.writeText(command.textContent);
    status.textContent = 'Probe command copied.';
  } catch {
    const selection = getSelection();
    selection.selectAllChildren(command);
    status.textContent = 'Command selected. Press Ctrl+C to copy.';
  }
});
