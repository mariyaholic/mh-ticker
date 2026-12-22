import {find,pressed,query,imagePath,syncURL,reduced} from './common.mjs';
import {palettes} from './palettes.mjs';

const repeat = (n,f)=>Array.from({length:n},(_,i)=>f(i)).join('');
const rect = (x,y,w,h,color,opacity=1)=>`<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="${color}" opacity="${opacity}"/>`;
const path = (d,stroke,width=2,fill='none')=>`<path d="${d}" fill="${fill}" stroke="${stroke}" stroke-width="${width}"/>`;
const circle = (x,y,r,fill)=>`<circle cx="${x}" cy="${y}" r="${r}" fill="${fill}"/>`;
const nameOf = id=>({pc98:'PC-98',c64:'C64',ega:'EGA',gameboy:'Game Boy','amber-crt':'Amber CRT'}[id]??id.split('-').map(s=>s[0].toUpperCase()+s.slice(1)).join(' '));

function cover({id,tier,cycle,colors},n) {
  const [bg,to,mid,card,label,price,dim,up,down,amber,guide,btn,accent] = colors;
  let face = rect(0,0,180,88,bg);
  if (tier==='Basic') {
    const stamp = [
      circle(34,39,20,accent)+circle(42,31,18,card)+path('M15 16v10m-5-5h10',price),
      path('M34 12 55 39 34 64 13 39Z M34 12V64 M13 39H55',accent,3),
      repeat(4,i=>path(`M12 ${24+i*10}l21-9 22 9`,i===0?price:accent,5)),
      path('M14 60Q6 20 54 16Q61 63 14 60',accent,1,accent)+path('M10 65 45 28M24 48V32M31 41H46',card,3),
      path('M33 13Q-6 62 33 64Q72 62 33 13',accent,1,accent)+path('M22 46q0 8 9 9',price,3),
      path('M8 59 26 21 44 59ZM24 59 43 31 59 59Z',accent,3,card),
      path('M14 14H42L54 26V64H14ZM42 14V26H54M21 36H46M21 44H46M21 52H37',accent,3),
      circle(32,33,16,accent)+path('M7 48Q22 34 38 47T61 43V62H7Z',card,3,amber),
      repeat(6,i=>rect(10+i*8,16,4,46,i%2?price:down))
    ][n];
    face += rect(4,4,172,80,card)+rect(6,70,168,2,accent)+stamp
      +repeat(6,i=>rect(70+i*18,15,1,46,guide))
      +repeat(4,i=>rect(69,16+i*14,98,1,guide))
      +path('M69 53'+repeat(10,i=>`L${77+i*10} ${29+((i*11+n*7+i*n)%25)-i*1.4}`),accent,3)
      +rect(12,76,112,3,to)+rect(124,76,14,3,mid)+rect(140,76,12,3,up)+rect(154,76,12,3,down);
  } else if (tier==='Gradients') {
    const ramp = `r-${id}`;
    face += `<defs><linearGradient id="${ramp}" x2="${n%2}" y2="1"><stop stop-color="${bg}"/><stop offset=".46" stop-color="${mid}"/><stop offset="1" stop-color="${to}"/></linearGradient></defs>`
      +rect(0,0,180,88,`url(#${ramp})`)
      +repeat(12,i=>path(`M${i*21-70} 0l${90-n*29} 90`,accent,13).replace('<path',`<path opacity="${.03+i*.025}"`))
      +circle([34,116,142,91,61,128][n],38,[18,30,22,16,26,32][n],n===4?amber:accent)
      +[
        repeat(12,i=>rect(i*16,21+i*7%30,14,58,card)),
        path('M-4 65Q59-26 112 43T190 25',up,6)+path('M-8 50Q65 0 113 30T185 13',accent,3),
        path('M0 52 53 16 76 44 93 28 144 55 180 32V88H0Z',down,1,card),
        repeat(3,i=>path(`M-8 ${39+i*9}q25-16 50 0t50 0t50 0t50 0`,i%2?up:price,3)),
        path('M0 30 49 58 68 48 84 60 136 24 180 57V88H0Z',down,2,card),
        path('M4 78 47 8 96 78ZM63 78 89 32 122 78Z',price,4,card)
      ][n]+rect(0,59,180,29,bg)
      +repeat(5,i=>rect(11*i,62+i*6,180-i*22,3,accent,.62-i*.12))
      +rect(0,55,180,8,accent,.32)+rect(0,58,180,2,price);
  } else if (tier==='Animated') {
    const x=[123,93,88,43,133][n], y=[88,49,44,76,57][n];
    face+=rect(0,0,180,88,to)+circle(x,y,67,mid)
      +repeat(10,i=>`<circle cx="${x}" cy="${y}" r="${8+i*(6+n)}" fill="none" stroke="${i%3?accent:up}" stroke-width="${i%3?2:4}" opacity="${1-i*.07}"/>`);
    if (id==='vaporwave') {
      face+=circle(x,y,35,down)+repeat(7,i=>rect(51,35+i*7,75,i/2+1,to))
        +rect(0,69,180,19,bg)+repeat(9,i=>path(`M90 69L${i*30-30} 88`,accent,1));
    } else {
      face += [
        path('M0 48Q34 3 82 52T185 23',price,3),
        path('M0 41H64L79 25 90 70 105 7 119 41H180',down,4),
        '',
        path('M-6 81Q80-40 91 33T180 4',up,7),
        circle(x,y,28,amber)+path('M0 69 69 31 136 69 180 51V88H0Z',down,2,card)
      ][n];
    }
    face += rect(7,7,42,21,bg)+`<text x="28" y="23" text-anchor="middle" fill="${price}" font-family="Courier Prime" font-size="16">${cycle}s</text>`;
  } else {
    face+=repeat(16,i=>rect(0,i*5.5,180,5.5,[bg,to,mid,card][i%4]));
    switch (id) {
      case 'pc98':
        face+=path('M135 7H118V12H110V20H106V37H111V44H117V49H135V45H144V39H149V33H137V30H129V22H126V14H135Z',accent,0,accent)
          +repeat(15,i=>rect(i*12,33+i*17%37,11,54,guide)+rect(i*12+2,36+i*17%37,2,4,accent))
          +rect(0,72,180,16,bg)+rect(0,72,180,2,accent)+repeat(8,i=>rect(8+i*12,6+i*13%24,3,3,price));
        break;
      case 'gameboy':
        face+=rect(4,5,172,78,accent)+repeat(28,i=>repeat(12,j=>rect(7+i*6,8+j*6,5,5,[bg,card,label,price][j<9-i*.21+Math.sin(i*.65)*2?2+i%2:Math.floor(i/7)%2])));
        break;
      case 'c64':
        face+=rect(4,4,172,80,label)+rect(13,12,154,64,bg)+path('M65 29H40V35H34V53H40V59H65V51H46V37H65Z',price,1,price)
          +repeat(4,i=>path(`M${80+i*16} 24l-12 40`,[down,amber,up,accent][i],10))
          +rect(143,55,12,12,price);
        break;
      case 'ega':
        face+=repeat(16,i=>rect(i*11+2,70-i*4,10,13+i*4,[guide,btn,label,up,accent,down,amber,price][i%8],i<8?.72:1));
        break;
      default:
        face+=repeat(20,i=>rect(0,4*i,180,1,accent,.2))
          +path(id==='phosphor'?'M0 45H34V26H51V63H70V10H90V72H109V33H126V45H180':'M0 66H19V52H42V58H65V33H85V48H105V14H135V27H180',accent,4);
    }
  }
  return `<svg width="180" height="88" viewBox="0 0 180 88" aria-hidden="true" shape-rendering="${tier==='Retro'?'crispEdges':'geometricPrecision'}">${face}</svg>`;
}

const canvas = find('canvas');
const ctx = canvas.getContext('2d');
let timer,previous,visible,paused=false,elapsed=0;
let ring, sample;
function setSample(theme) {
  sample = theme;
  elapsed = 0;
  const stops = theme.colors.slice(0,3).map(hex=>hex.slice(1).match(/../g).map(c=>parseInt(c,16)));
  ring = stops.flatMap((start,i)=>Array.from({length:32},(_,j)=>{
    const end = stops[(i+1)%3];
    return `rgb(${start.map((v,k)=>Math.round(v+(end[k]-v)*j/32)).join(',')})`;
  }));
  ring.push(ring[0]);
  find('#ring-name').textContent = `${nameOf(theme.id)} · ${theme.cycle} s`;
  canvas.setAttribute('aria-label',`${nameOf(theme.id)} background ring with 96 bands`);
  motion();
}
function paint() {
  const offset = Math.floor((elapsed/1000/sample.cycle%1)*ring.length);
  for (let i=0;i<96;i++) {
    ctx.fillStyle = ring[(i+offset)%ring.length];
    ctx.fillRect(i*4,0,4,112);
  }
  // Index marks identify the three stops as the start of the ring moves.
  for (let i=0;i<3;i++) {
    const x = (i*32-offset+ring.length)%ring.length*4;
    ctx.fillStyle = sample.colors[12];
    ctx.fillRect(x,0,2,18);
    ctx.fillRect(x,94,2,18);
    ctx.fillStyle = sample.colors[5];
    ctx.font = '14px "Courier Prime"';
    ctx.fillText(['bg','bg_to','bg_mid'][i],x+3,60);
  }
}
function motion() {
  clearInterval(timer);
  find('#pause').hidden = reduced.matches;
  find('#still').hidden = !reduced.matches;
  if (reduced.matches) elapsed=0;
  paint();
  if (reduced.matches || !visible || paused || document.hidden) return;
  previous = performance.now();
  timer = setInterval(()=>{
    const now=performance.now();
    elapsed+=now-previous;
    previous=now;
    paint();
  },100);
}
find('#pause').onclick = e=>{
  paused=!paused;
  e.target.textContent=paused?'Resume':'Pause';
  motion();
};
new IntersectionObserver(([entry])=>{visible=entry.isIntersecting;motion();}).observe(canvas);
document.addEventListener('visibilitychange',motion);
reduced.addEventListener('change',motion);

const rack = find('#rack');
for (const tier of new Set(palettes.map(t=>t.tier))) {
  const list=palettes.filter(t=>t.tier===tier);
  rack.insertAdjacentHTML('beforeend',`<div class="shelf" role="group" aria-label="${tier}">
    <h3>${tier}<small>${String(list.length).padStart(2,'0')}</small></h3>
    <div>${list.map((t,i)=>`<button data-theme="${t.id}" title="${t.font}, ${t.cycle} s cycle">
      ${cover(t,i)}<span>${nameOf(t.id)}</span></button>`).join('')}</div></div>`);
}
function select(t) {
  for (const b of rack.querySelectorAll('button')) pressed(b,b.dataset.theme===t.id);
  const img=find('#preview');
  img.src=img.parentElement.href=imagePath(t.id);
  img.alt=nameOf(t.id)+' quote panel';
  find('#selection').textContent=nameOf(t.id);
  find('#spec').textContent=`${t.tier} · ${t.font} · ${t.cycle} s cycle`;
  find('#viewer').classList.toggle('retro',t.tier==='Retro');
  find('#share-status').textContent='';
  setSample(t.tier==='Animated'?t:palettes.find(p=>p.id==='drift'));
}
select(palettes.find(t=>t.id===query.get('theme'))??palettes.find(t=>t.id==='pc98'));
rack.onclick = e=>{
  const b=e.target.closest('button');
  if (!b) return;
  select(palettes.find(t=>t.id===b.dataset.theme));
  syncURL();
  if (find('#viewer').getBoundingClientRect().bottom<100 && e.detail) {
    find('#viewer').scrollIntoView({block:'start'});
  }
};
find('#loupe').onclick = e=>{
  pressed(e.target,find('#viewer').classList.toggle('magnified'));
};
