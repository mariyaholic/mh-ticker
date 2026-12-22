import { find, selectRadio, setRange } from './common.mjs';

const query = new URLSearchParams(location.search);
const links = document.querySelectorAll('[data-theme]');
const theme = () => find('[name=theme]:checked');
const range = () => find('[name=range]:checked').value;

function showTheme() {
  const selected = theme();
  const name = selected.value;
  const tier = selected.closest('[role=group]').getAttribute('aria-label');
  const path = '../assets/images/' + name + '.png';
  const frame = find('#chosen-link');
  frame.href = path;
  find('#original').href = path;
  frame.classList.toggle('pixel', tier === 'Retro');
  find('#chosen').src = path;
  find('#chosen').alt = name + ' quote panel at original resolution';
  find('#selection-name').textContent =
    name + ' · ' + tier + ' · ' + selected.dataset.seconds + ' s cycle';
}

function showRange(load = true) {
  setRange(range(), load);
  for (const link of links) {
    link.href = './?theme=' + link.dataset.theme + '&range=' + range() + '#selection';
  }
}

function syncURL() {
  const params = new URLSearchParams({ theme: theme().value, range: range() });
  history.replaceState(null, '', '?' + params + location.hash);
}

selectRadio('theme', query.get('theme'), 'pc98');
selectRadio('range', query.get('range'), '1D');
showTheme();
showRange(false);
if (query.has('theme') || query.has('range')) syncURL();

find('#themes').addEventListener('change', () => {
  showTheme();
  syncURL();
});
find('.ranges').addEventListener('change', () => {
  showRange();
  syncURL();
});
// Keep distant captures outside the browser's initial lazy-load margin.
const nearby = new IntersectionObserver(entries => {
  for (const { target, isIntersecting } of entries) {
    if (!isIntersecting) continue;
    nearby.unobserve(target);
    const template = target.querySelector('template');
    if (template) template.replaceWith(template.content);
    else setRange(range());
  }
}, { rootMargin: '120px' });
nearby.observe(find('.chart'));

for (const link of links) {
  nearby.observe(link);
  link.addEventListener('click', event => {
    if (event.ctrlKey || event.shiftKey || event.metaKey || event.altKey) return;
    event.preventDefault();
    const input = selectRadio('theme', link.dataset.theme, 'pc98');
    showTheme();
    syncURL();
    input.focus({ preventScroll: true });
    find('#selection').scrollIntoView();
  });
}
