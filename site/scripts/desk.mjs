// Deterministic city, desk and lake wallpaper. All coordinates are local to their SVG.
let seed = 231117;
const random = n => (seed = seed * 48271 % 2147483647) / 2147483647 * n;
const int = n => Math.floor(random(n));
const repeat = (n, f) => Array.from({length:n}, (_,i)=>f(i)).join('');
const rect = (x,y,w,h,c,a=1) => `<rect x="${x}" y="${y}" width="${w}" height="${h}" fill="${c}" opacity="${a}"/>`;
const gradient = (id,colors,axis='y') => `<linearGradient id="${id}" x2="${axis==='x'?1:0}" y2="${axis==='y'?1:0}">${colors.split(' ').map((c,i,list)=>`<stop offset="${i/(list.length-1)}" stop-color="#${c}"/>`).join('')}</linearGradient>`;
const glow = (id,c) => `<radialGradient id="${id}"><stop stop-color="${c}" stop-opacity=".72"/><stop offset="1" stop-color="${c}" stop-opacity="0"/></radialGradient>`;
const stars = (w,h,n) => repeat(n,()=>rect(int(w),int(h),int(2)+1,1,'#ffe7c5',.22+int(7)/10));
function skyline(layer) {
  let row = '';
  for (let x=-10; x<1600;) {
    const w = 26+int(29+layer*17);
    const y = 360 - int(125+layer*37) + layer*26;
    const wall = ['#665974','#323950','#142435'][layer];
    let lights = '';
    for (let j=x+6; j<x+w-7; j+=10) {
      for (let k=y+10; k<486; k+=12) {
        if (int(10)<6) continue;
        const lit = rect(j,k,3+int(5),2+int(4),['#ffbc6c','#ffd9a3','#81d9ed','#f89e7c'][int(4)],.2+int(8)/10);
        lights += int(17) ? lit : `<g class="glint" style="animation-delay:-${int(9)}s">${lit}</g>`;
      }
    }
    row += rect(x,y,w,500-y,wall)+rect(x+5,y-7,w*.5,7,wall)+rect(x,y,w,2,'#fa967c',.45)
      +rect(x+w*.72,y,w*.28,500-y,'#061826',.35)
      +(int(3) ? '' : rect(x+12,y-38,2,38,wall)+rect(x+12,y-39,3,3,'#ff7853'))+lights;
    x += w+int(9);
  }
  return `<g opacity="${[.56,.85,1][layer]}">${row}</g>`;
}
const skylineArt = `<svg viewBox="0 0 1600 720" preserveAspectRatio="xMidYMid slice">
 <defs>
  ${gradient('sky','0b162b 203859 535677 b97577 ffa366')+gradient('wood','573d33 3d302c 291f21 14202d')}
  ${glow('street','#ff9558')+glow('light','#ffc06b')+gradient('gold','613e20 e7a953 915432 392320','x')}
 </defs>
 ${rect(0,0,1600,500,'url(#sky)')+stars(1600,230,235)}
 <g class="clouds" fill="#bca3bd" opacity=".16">${repeat(19,()=>`<path transform="translate(${int(1750)-180} ${int(196)+53}) scale(${.5+int(10)*.16} 1)" d="M0 9 51 5 85 4 119 -2 146 0 167 5 291 9 182 11 78 10Z"/>`)}</g>
 <circle cx="1330" cy="353" r="340" fill="url(#street)"/>
 ${[0,1,2].map(skyline).join('')}
 ${[116,664,1254,1545].map(x=>rect(x,0,20,510,'#091522')+rect(x+20,0,4,510,'#516073',.54)).join('')}
 ${rect(0,478,1600,38,'#0a111a')+rect(0,479,1600,3,'#886a56')+rect(0,510,1600,210,'url(#wood)')}
 ${repeat(135,()=>rect(int(1600),510+int(185),35+int(280),1,'#fab173',.02+int(4)/100))}
 <ellipse cx="1352" cy="556" rx="406" ry="113" fill="url(#light)"/>
 <g stroke="#171618" stroke-width="13" fill="none">
  <path d="M1490 552 1556 292 1430 115M1515 551 1576 291 1448 111"/>
  <path stroke="#b47c46" stroke-width="3" d="M1485 553 1552 293 1426 116"/>
 </g>
 <ellipse cx="1490" cy="553" rx="94" ry="15" fill="#211e20"/>
 <path fill="url(#gold)" d="M1405 550q18-28 91-23t82 25Z"/>
 <g transform="translate(1416 134) rotate(24)">
  <rect x="-29" y="-50" width="58" height="55" rx="12" fill="url(#gold)"/>
  <path d="M-101 49Q-74-28 0-25T101 49Z" fill="url(#gold)"/>
  <ellipse cy="50" rx="102" ry="15" fill="#ffd087"/>
  <ellipse cy="55" rx="30" ry="16" fill="#fffbd1"/>
  <ellipse cy="91" rx="213" ry="182" fill="url(#light)"/>
 </g>
</svg>`;
document.querySelector('#scene').innerHTML = skylineArt;

function ridge(y,h,c) {
  const points = repeat(51,i=>`${i*20},${y-int(h)-Math.round(Math.abs(25-i)*3)} `);
  return `<polygon fill="${c}" points="0,375 ${points}1000,375"/>`;
}
function pines(x,direction) {
  return repeat(46,i=>{
    const h = int(75)+162-i*3;
    return `<g transform="translate(${x+direction*i*6} 381) scale(${h/100})" fill="#091e28"><path d="M0-100 -8-72 -4-74 -13-52 -8-54 -19-27 -12-30 -24-6 -2-11 -2 0H2V-11L22-6 10-32 18-28 8-55 12-52 4-76 7-73Z"/></g>`;
  });
}
document.querySelector('#wallpaper').innerHTML = `<svg viewBox="0 0 1000 480" preserveAspectRatio="xMidYMid slice">
 <defs>${gradient('lakeSky','0c243e 17556a 479992 ffc27f')+glow('moonGlow','#ffdd94')+gradient('lake','d7a16d 347674 143346 0a202e')}</defs>
 ${rect(0,0,1000,350,'url(#lakeSky)')+stars(1000,221,180)}
 <circle cx="642" cy="148" r="143" fill="url(#moonGlow)"/>
 <circle cx="642" cy="148" r="56" fill="#ffe4a0"/>
 <g fill="#ffdead" opacity=".52"><path d="m195 156 124-7 61-12 62 12 71 6zM560 174l120-5 45-8 38 7 96 6z"/></g>
 ${ridge(312,78,'#506275')+ridge(343,67,'#284558')+ridge(380,60,'#103443')}
 ${rect(0,350,1000,130,'url(#lake)')}
 ${repeat(138,()=>rect(int(1000),355+int(127),int(90)+2,2,'#081f36',.22))}
 ${repeat(55,()=>rect(535+int(171),351+int(115),int(72)+5,2,'#ffcb87',.25+int(6)/10))}
 <path fill="#091e28" d="M0 280 318 379 419 392 196 400 275 408 0 438ZM1000 267 724 377 684 383 888 396 782 402 1000 421Z"/>
 ${pines(0,1)+pines(1000,-1)}
 <path fill="#07151d" d="M0 410 177 431 242 453 464 480H0ZM1000 408 777 451 557 480H1000Z"/>
</svg>`;

document.querySelector('#tools').innerHTML = `<svg viewBox="0 0 1400 200">
 <defs>${gradient('cup','182127 363f43 5a5951 988170 ebaf74','x')+gradient('pages','a58a6a eed39b','x')}</defs>
 <ellipse cx="302" cy="111" rx="292" ry="37" fill="#120e11" opacity=".45"/>
 <g transform="translate(82 53) rotate(6)">
  <path fill="#692f21" stroke="#271616" stroke-width="6" d="M0 20 215 0 269 69 39 103Z"/>
  <path fill="url(#pages)" d="M1 14 212-4 262 60 38 93Z"/>
  ${repeat(7,i=>`<path d="M${21+i*5} ${19+i*9}l197-${18+i*2}" stroke="#885d3d" opacity=".44"/>`)}
  <path stroke="#162635" stroke-width="9" d="M68 73 216 7"/><path stroke="#ffb861" stroke-width="4" d="M175 24 205 11"/>
 </g>
 <g transform="translate(415 30)">
  <ellipse cx="59" cy="98" rx="93" ry="19" fill="#171619"/>
  <path d="M99 28Q164 2 136 66Q130 78 99 78" stroke="#b08a68" stroke-width="13" fill="none"/>
  <path d="M0 8H115L105 88Q60 114 10 88Z" fill="url(#cup)"/>
  <ellipse cx="57" cy="9" rx="57" ry="12" fill="#27161a" stroke="#e4b382" stroke-width="4"/>
  <path d="M32 8q20-6 51 0" fill="none" stroke="#96502d" stroke-width="3"/>
  <path d="M46-8q-24-20 0-42t0-38M67-9q-16-12 1-26t4-29" stroke="#ffdab1" stroke-width="4" opacity=".25" fill="none"/>
 </g>
 <g transform="translate(742 87) skewX(-13)">
  <rect width="432" height="75" rx="9" fill="#0d141c" stroke="#745446" stroke-width="3"/>
  ${repeat(4,r=>repeat(18,c=>rect(10+c*23,6+r*14,20,11,r===0&&!c?'#db8440':'#47505a')+rect(10+c*23,6+r*14,20,2,'#b5a599',.6)))}
  ${rect(111,48,165,11,'#766b61')}
 </g>
 <ellipse cx="1252" cy="129" rx="53" ry="19" fill="#17181a"/>
 <path d="M1200 130q23-85 88-26l11 24q-38 26-99 2" fill="url(#cup)"/>
 <path d="m1252 87-3 20" stroke="#291d19" stroke-width="4"/>
</svg>`;
