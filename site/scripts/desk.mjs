// Lightweight ambient SVG overlays layered on top of the painted desk and lake WebPs.
const fx = document.querySelector('.scene-fx');
if (fx) {
  fx.innerHTML = `<svg viewBox="0 0 1440 810" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
    <defs>
      <radialGradient id="lampBreath" cx="89%" cy="42%" r="34%">
        <stop offset="0%" stop-color="#ffd27d" stop-opacity=".34"/>
        <stop offset="55%" stop-color="#ffaa48" stop-opacity=".08"/>
        <stop offset="100%" stop-color="#ffaa48" stop-opacity="0"/>
      </radialGradient>
    </defs>
    <rect class="lamp-glow" width="1440" height="810" fill="url(#lampBreath)"/>
    <g class="steam" fill="none" stroke="#ffecd2" stroke-width="2.5" stroke-linecap="round">
      <path d="M126 600q-10-22 2-44t-2-42"/>
      <path d="M144 596q10-20-1-40t2-36"/>
    </g>
  </svg>`;
}

const lakeFx = document.querySelector('.lake-fx');
if (lakeFx) {
  lakeFx.innerHTML = `<svg viewBox="0 0 960 540" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
    <g fill="#ffdfa0">
      <rect class="glint" style="animation-delay:-.6s" x="515" y="380" width="46" height="2" opacity=".36"/>
      <rect class="glint" style="animation-delay:-2.1s" x="502" y="398" width="72" height="2" opacity=".32"/>
      <rect class="glint" style="animation-delay:-3.7s" x="524" y="418" width="38" height="2" opacity=".28"/>
      <rect class="glint" style="animation-delay:-1.4s" x="492" y="440" width="84" height="2" opacity=".26"/>
    </g>
  </svg>`;
}

const tools = document.querySelector('#tools');
if (tools) tools.innerHTML = '';
