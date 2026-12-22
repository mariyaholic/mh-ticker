export {find,reduced,pressed,imagePath,query,previewURL,syncURL,copy};
const find = selector => document.querySelector(selector);
const reduced = matchMedia('(prefers-reduced-motion: reduce)');
const pressed = (button,on) => button.setAttribute('aria-pressed',String(on));
const imagePath = name => `./assets/images/${name}.webp`;
const query = new URLSearchParams(location.search);
function previewURL() {
  const url = new URL(location.href);
  const selected = find('#theme-jump')?.value ?? 'pc98';
  const range = find('.ranges [aria-pressed=true]')?.dataset.range ?? '1D';
  url.search = new URLSearchParams({theme:selected, range});
  return url;
}
function syncURL() {
  if (location.protocol !== 'file:') history.replaceState(null,'',previewURL());
}
function copy(button,content,status) {
  find(button).onclick = async () => {
    const value = content();
    try {
      await navigator.clipboard.writeText(value);
      find(status).textContent = 'Copied.';
    } catch {
      find(status).textContent = value;
      getSelection().selectAllChildren(find(status));
    }
  };
}
function setFinish(paper) {
  document.documentElement.dataset.desk = paper?'paper':'dark';
  pressed(find('#finish'),paper);
  find('#finish span').textContent = paper?'Paper':'Dark';
}
try { setFinish(localStorage.getItem('mh-ticker-desk')==='paper'); } catch {}
find('#finish').onclick = () => {
  setFinish(document.documentElement.dataset.desk!=='paper');
  try { localStorage.setItem('mh-ticker-desk',document.documentElement.dataset.desk); } catch {}
};
