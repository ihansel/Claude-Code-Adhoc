// Keyboards, pads and thumbs, all boiled down to one number per player.
'use strict';
const BTN = { left: 1, right: 2, up: 4, down: 8, hit: 16, jump: 32, special: 64, dodge: 128, super: 256, start: 512 };

const ACTS = ['up', 'down', 'left', 'right', 'hit', 'jump', 'special', 'dodge', 'super', 'start'];

// What does what until somebody changes it: one player on the keyboard, the
// left and the right half of it for two, and a pad.
const STOCK = {
  one: { up: ['ArrowUp', 'KeyW'], down: ['ArrowDown', 'KeyS'], left: ['ArrowLeft', 'KeyA'], right: ['ArrowRight', 'KeyD'], hit: ['KeyJ', 'KeyZ'], jump: ['KeyK', 'KeyX', 'Space'], special: ['KeyL', 'KeyC'], dodge: ['KeyI', 'KeyV', 'ShiftLeft', 'ShiftRight'], super: ['KeyU', 'KeyB'], start: ['Enter', 'Escape'] },
  left: { up: ['KeyW'], down: ['KeyS'], left: ['KeyA'], right: ['KeyD'], hit: ['KeyJ'], jump: ['KeyK', 'Space'], special: ['KeyL'], dodge: ['KeyI'], super: ['KeyU'], start: ['Enter', 'Escape'] },
  right: { up: ['ArrowUp'], down: ['ArrowDown'], left: ['ArrowLeft'], right: ['ArrowRight'], hit: ['Numpad1', 'Comma'], jump: ['Numpad2', 'Period'], special: ['Numpad3', 'Slash'], dodge: ['Numpad5', 'Semicolon'], super: ['Numpad6', 'Quote'], start: ['NumpadEnter', 'Backslash'] },
  pad: { up: [12], down: [13], left: [14], right: [15], hit: [2], jump: [0], special: [1], dodge: [4, 5, 7], super: [3, 6], start: [9] },
};
const TABS4 = ['one', 'left', 'right', 'pad'];
const PADS = ['A', 'B', 'X', 'Y', 'LB', 'RB', 'LT', 'RT', 'BACK', 'START', 'LEFT STICK', 'RIGHT STICK', 'UP', 'DOWN', 'LEFT', 'RIGHT', 'GUIDE'];
const SAID = { Space: 'SPACE', Enter: 'ENTER', Escape: 'ESC', NumpadEnter: 'NUM ENTER', Backslash: '\\', Comma: ',', Period: '.', Slash: '/', Semicolon: ';', Quote: "'", BracketLeft: '[', BracketRight: ']', Minus: '-', Equal: '=', Backquote: '`' };

function makeInput(stage, { load = () => null, save = () => {}, told = () => {} } = {}) {
  // What is down, and what went down since the last look, up again or not.
  const down = new Set(), hits = new Set(), mute = new Set();
  let maps = {}, back = {}, layout = null, asking = null, held = [];
  const copy = (o) => JSON.parse(JSON.stringify(o));
  const settle = () => {
    for (const t of TABS4) { maps[t] = maps[t] || copy(STOCK[t]); if (!maps[t].start.length) maps[t].start = STOCK[t].start.slice(-1); back[t] = {}; for (const a of ACTS) for (const c of maps[t][a] || []) back[t][c] = a; }
  };
  try { const o = JSON.parse(load() || '{}'); for (const t of TABS4) if (o[t] && ACTS.every((a) => Array.isArray(o[t][a]))) maps[t] = o[t]; } catch (e) { /* somebody else's file */ }
  settle();
  const say = (t, c) => t === 'pad' ? PADS[c] || `${c}` : SAID[c] || (layout && layout.get(c) || '').toUpperCase() || c.replace(/^(Key|Digit)/, '').replace(/^Numpad/, 'NUM ').replace(/(.)(Left|Right)$/, (m, x) => (c.startsWith('Arrow') ? m : x)).replace(/^Arrow/, '').toUpperCase() || c.toUpperCase();
  const names = () => TABS4.map((t) => ACTS.map((a) => [...new Set((maps[t][a] || []).slice(0, 2).map((c) => say(t, c)))].join(' / ')));
  // The letters printed on this keyboard, where the browser will say.
  if (navigator.keyboard && navigator.keyboard.getLayoutMap) navigator.keyboard.getLayoutMap().then((m) => { layout = m; told(names(), false); }).catch(() => {});
  const give = (code) => {
    const { t, a, late } = asking; asking = null; clearTimeout(late);
    if (code !== null) {
      // A key does one thing: whoever had it before gives it up.
      for (const q of t === 'pad' ? ['pad'] : t === 'one' ? ['one'] : ['left', 'right']) for (const b of ACTS) maps[q][b] = maps[q][b].filter((c) => c !== code);
      maps[t][a] = [code, ...maps[t][a].slice(0, 1)];
      settle(); save(JSON.stringify(maps));
    }
    told(names(), true);
  };
  let players = 1, touched = 0, tapped = 0, hands = matchMedia('(pointer: coarse)').matches ? 2 : 0;
  const typing = (e) => e.target && (e.target.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName));
  addEventListener('keydown', (e) => {
    if (typing(e) || e.ctrlKey || e.metaKey || e.altKey) return;
    if (/^(BUTTON|SUMMARY)$/.test(e.target.tagName) && (e.code === 'Enter' || e.code === 'Space')) return;
    if (asking && asking.t !== 'pad' && !e.repeat) { e.preventDefault(); mute.add(e.code); give(e.code === 'Escape' && asking.a !== 'start' ? null : e.code); return; }
    if (asking && e.code === 'Escape') { mute.add(e.code); give(null); return; }
    if (TABS4.some((t) => t !== 'pad' && back[t][e.code])) { e.preventDefault(); if (!e.repeat) { down.add(e.code); hits.add(e.code); } }
  });
  addEventListener('keyup', (e) => { down.delete(e.code); mute.delete(e.code); });
  addEventListener('blur', () => { down.clear(); hits.clear(); touched = tapped = 0; });

  const bits = (t, keys) => { let b = 0; for (const c of keys) if (back[t][c] && !mute.has(c)) b |= BTN[back[t][c]] | (back[t][c] === 'start' ? c === 'Escape' ? 1024 : 2048 : 0); return b; };
  // Held in the lower sixteen bits, pressed since the last look in the upper.
  const read = (t) => bits(t, down) | bits(t, hits) << 16;
  let seen = [];
  const pads = () => {
    const out = [];
    let list = [];
    try { list = navigator.getGamepads ? navigator.getGamepads() : []; } catch (e) { /* not allowed here */ }
    seen = [];
    for (const p of list) {
      if (!p || !p.connected) continue;
      let b = 0;
      seen.push(p);
      const was = held[p.index] || new Set(), now = held[p.index] = new Set();
      p.buttons.forEach((q, k) => { if (q.pressed) now.add(k); });
      for (const k of now) {
        if (asking && asking.t === 'pad' && !was.has(k)) { mute.add('p' + k); give(k); }
        if (back.pad[k] && !mute.has('p' + k)) b |= BTN[back.pad[k]];
      }
      for (const k of was) if (!now.has(k)) mute.delete('p' + k);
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
    b.addEventListener('pointerdown', (e) => { e.preventDefault(); b.setPointerCapture(e.pointerId); touched |= bit; tapped |= bit; b.classList.add('on'); });
    const up = () => { touched &= ~bit; b.classList.remove('on'); };
    b.addEventListener('pointerup', up); b.addEventListener('pointercancel', up);
  }
  addEventListener('contextmenu', (e) => { if (e.target.closest && e.target.closest('#touch')) e.preventDefault(); });
  const thumbs = () => {
    let d = dir;
    if (dash > 0) { dash--; if (dash === 4 || dash === 3) d = 0; }
    d |= touched | tapped << 16; tapped = 0;
    return d;
  };

  return {
    poll(n) {
      players = n;
      const g = pads();
      if (asking) { hits.clear(); return [0, 0]; }
      const k = read(players < 2 ? 'one' : 'left'), t = thumbs(), p = g.reduce((a, b) => a | b, 0);
      const right = read('right'); hits.clear();
      // Whatever they last touched is what the road is painted for.
      const now = k ? 0 : p ? 1 : t ? 2 : hands;
      if (now !== hands) { hands = now; told(names(), false); }
      // A second player's start button works before there is one.
      const start = BTN.start | BTN.start << 16;
      if (players < 2) return [k | t | p, right & start];
      return g.length > 1 ? [k | t | g[0], right | g[1]] : [k | t, right | (g[0] || 0)];
    },
    /// Waits for the next key or button, which from then on does this. No
    /// action at all puts a whole page back as it was.
    ask(t, a) {
      t = TABS4[t];
      if (ACTS[a]) { asking = { t, a: ACTS[a], late: setTimeout(() => { if (asking) give(null); }, 8000) }; return; }
      maps[t] = null; settle(); save(JSON.stringify(maps)); told(names(), true);
    },
    names,
    hands: () => hands,
    /// A knock in the hands: the pad's two motors, or the phone.
    rumble(who, strong, weak, ms) {
      const p = players < 2 ? seen : seen.length > 1 ? [seen[who]] : who === 1 ? seen : [];
      for (const q of p) {
        const m = q && q.vibrationActuator;
        if (m && m.playEffect) m.playEffect('dual-rumble', { duration: ms, strongMagnitude: Math.min(1, strong), weakMagnitude: Math.min(1, weak) }).catch(() => {});
      }
      if (!ui.hidden && who === 0 && strong > 0.3 && navigator.vibrate) { try { navigator.vibrate(Math.round(Math.min(70, ms * 0.45))); } catch (e) { /* not here */ } }
    },
    touch(on) { ui.hidden = !on; },
    clear() { down.clear(); hits.clear(); },
  };
}
