export const find = selector => document.querySelector(selector);

const desk = find('#desk');
function setDesk(paper) {
  document.documentElement.dataset.desk = paper ? 'paper' : 'dark';
  find('#finish').textContent = paper ? 'Paper' : 'Dark';
  desk.setAttribute('aria-pressed', String(paper));
}

try {
  setDesk(localStorage.getItem('mh-ticker-desk') === 'paper');
} catch {
  setDesk(false);
}
desk.addEventListener('click', () => {
  setDesk(document.documentElement.dataset.desk !== 'paper');
  try {
    localStorage.setItem('mh-ticker-desk', document.documentElement.dataset.desk);
  } catch {
    // The switch still works when the browser blocks storage.
  }
});

export function selectRadio(name, requested, fallback) {
  const options = [...document.getElementsByName(name)];
  const match = options.find(input => input.value === requested)
    ?? options.find(input => input.value === fallback);
  match.checked = true;
  return match;
}

export function setRange(range, load = true) {
  const image = find('#candles');
  const link = image.closest('a');
  const src = link.getAttribute('href').replace(/wide-range-.*$/, 'wide-range-' + range.toLowerCase() + '.png');
  if (load) image.src = src;
  image.alt = 'S&P card locked beside the ' + range + ' candle chart';
  link.href = src;
  find('#range-name').textContent = range;
}
