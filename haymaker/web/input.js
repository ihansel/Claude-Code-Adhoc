// Keyboards, pads and thumbs, all boiled down to one number per player.
'use strict';
const BTN = { left: 1, right: 2, up: 4, down: 8, hit: 16, jump: 32, special: 64, dodge: 128, super: 256, start: 512 };

const KEYS = {
  one: {
    ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'up', ArrowDown: 'down', KeyA: 'left', KeyD: 'right', KeyW: 'up', KeyS: 'down',
    KeyJ: 'hit', KeyZ: 'hit', KeyK: 'jump', KeyX: 'jump', Space: 'jump', KeyL: 'special', KeyC: 'special', KeyI: 'dodge', KeyV: 'dodge', ShiftLeft: 'dodge', ShiftRight: 'dodge', KeyU: 'super', KeyB: 'super', Enter: 'start', Escape: 'start',
  },
  left: { KeyA: 'left', KeyD: 'right', KeyW: 'up', KeyS: 'down', KeyJ: 'hit', KeyK: 'jump', Space: 'jump', KeyL: 'special', KeyI: 'dodge', KeyU: 'super', Enter: 'start', Escape: 'start' },
  right: { ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'up', ArrowDown: 'down', Numpad1: 'hit', Numpad2: 'jump', Numpad3: 'special', Numpad5: 'dodge', Numpad6: 'super', Comma: 'hit', Period: 'jump', Slash: 'special', Semicolon: 'dodge', Quote: 'super', NumpadEnter: 'start', Backslash: 'start' },
};

function makeInput(stage) {
  const down = new Set();
  let players = 1, touched = 0;
  const typing = (e) => e.target && (e.target.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName));
  addEventListener('keydown', (e) => {
    if (typing(e) || e.ctrlKey || e.metaKey || e.altKey) return;
    if (/^(BUTTON|SUMMARY)$/.test(e.target.tagName) && (e.code === 'Enter' || e.code === 'Space')) return;
    if (KEYS.one[e.code] || KEYS.right[e.code]) { e.preventDefault(); if (!e.repeat) down.add(e.code); }
  });
  addEventListener('keyup', (e) => down.delete(e.code));
  addEventListener('blur', () => { down.clear(); touched = 0; });

  const read = (map) => { let b = 0; for (const c of down) if (map[c]) b |= BTN[map[c]]; return b; };
  const PAD = { 0: 'jump', 1: 'special', 2: 'hit', 3: 'super', 4: 'dodge', 5: 'dodge', 6: 'super', 7: 'dodge', 9: 'start', 12: 'up', 13: 'down', 14: 'left', 15: 'right' };
  const pads = () => {
    const out = [];
    let list = [];
    try { list = navigator.getGamepads ? navigator.getGamepads() : []; } catch (e) { /* not allowed here */ }
    for (const p of list) {
      if (!p || !p.connected) continue;
      let b = 0;
      for (const k in PAD) if (p.buttons[k] && p.buttons[k].pressed) b |= BTN[PAD[k]];
      const [x, y] = p.axes;
      if (x < -0.45) b |= 1; if (x > 0.45) b |= 2; if (y < -0.45) b |= 4; if (y > 0.45) b |= 8;
      out.push(b);
    }
    return out;
  };

  // Thumbs: a stick that appears where you put it, and a fan of buttons.
  const ui = document.createElement('div');
  ui.id = 'touch'; ui.hidden = true;
  ui.innerHTML = '<div class="zone"><div class="ring"><div class="nub"></div></div></div>' +
    ['hit:HIT', 'jump:JUMP', 'special:SPECIAL', 'dodge:DODGE', 'super:SUPER', 'start:II'].map((b) => { const [k, t] = b.split(':'); return `<button type="button" class="tb ${k}" data-b="${k}" aria-label="${k}">${t}</button>`; }).join('');
  stage.appendChild(ui);
  const zone = ui.querySelector('.zone'), ring = ui.querySelector('.ring'), nub = ui.querySelector('.nub');
  let stick = null, dir = 0, dash = 0;
  const place = (e) => {
    const r = 46, dx = e.clientX - stick.x, dy = e.clientY - stick.y, d = Math.hypot(dx, dy);
    const k = d > r ? r / d : 1;
    nub.style.transform = `translate(${dx * k}px,${dy * k}px)`;
    let b = 0;
    if (d > 13) { const a = Math.atan2(dy, dx) / (Math.PI / 4); const o = (Math.round(a) + 8) % 8; b = [2, 10, 8, 9, 1, 5, 4, 6][o]; }
    // Shoving the stick well past its edge breaks into a run.
    const far = d > r * 1.45 && (b === 1 || b === 2);
    if (far && !stick.far) dash = 5;
    stick.far = far; dir = b;
  };
  zone.addEventListener('pointerdown', (e) => { e.preventDefault(); zone.setPointerCapture(e.pointerId); const o = zone.getBoundingClientRect(); stick = { id: e.pointerId, x: e.clientX, y: e.clientY, far: false }; ring.style.left = e.clientX - o.left + 'px'; ring.style.top = e.clientY - o.top + 'px'; ring.classList.add('on'); });
  zone.addEventListener('pointermove', (e) => { if (stick && e.pointerId === stick.id) place(e); });
  const lift = (e) => { if (stick && e.pointerId === stick.id) { stick = null; dir = 0; ring.classList.remove('on'); nub.style.transform = ''; } };
  zone.addEventListener('pointerup', lift); zone.addEventListener('pointercancel', lift);
  for (const b of ui.querySelectorAll('.tb')) {
    const bit = BTN[b.dataset.b];
    b.addEventListener('pointerdown', (e) => { e.preventDefault(); b.setPointerCapture(e.pointerId); touched |= bit; b.classList.add('on'); });
    const up = () => { touched &= ~bit; b.classList.remove('on'); };
    b.addEventListener('pointerup', up); b.addEventListener('pointercancel', up);
  }
  addEventListener('contextmenu', (e) => { if (e.target.closest && e.target.closest('#touch')) e.preventDefault(); });
  const thumbs = () => {
    let d = dir;
    if (dash > 0) { dash--; if (dash === 4 || dash === 3) d = 0; }
    return d | touched;
  };

  return {
    poll(n) {
      players = n;
      const g = pads();
      if (players < 2) return [read(KEYS.one) | thumbs() | g.reduce((a, b) => a | b, 0), read(KEYS.right) & BTN.start && 0];
      return g.length > 1 ? [read(KEYS.left) | thumbs() | g[0], read(KEYS.right) | g[1]] : g.length === 1 ? [read(KEYS.left) | read(KEYS.right) & 0 | thumbs(), read(KEYS.right) | g[0]] : [read(KEYS.left) | thumbs(), read(KEYS.right)];
    },
    join() { return down.has('Backslash') || down.has('NumpadEnter'); },
    touch(on) { ui.hidden = !on; },
    clear() { down.clear(); },
  };
}
