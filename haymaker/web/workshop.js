// The Workshop. It edits the game's own files as text, so comments and layout
// survive, and hands every change to the running engine at once. Nothing here
// knows a rule of the game: change a file and the engine says what it thinks.
'use strict';
(() => {
  const $ = (s) => document.querySelector(s);
  const lab = $('#lab'), shop = $('#shop'), app = $('#app'), canvas = $('#game');
  const h = (tag, props, ...kids) => {
    const e = document.createElement(tag);
    for (const k in props || {}) {
      const v = props[k];
      if (v == null || v === false) continue;
      if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
      else if (k === 'style' || k === 'dataset') Object.assign(e[k], v);
      else if (k in e && k !== 'list') e[k] = v; else e.setAttribute(k, v === true ? '' : v);
    }
    e.append(...kids.flat(3).filter((x) => x != null && x !== false));
    return e;
  };
  const clone = (v) => JSON.parse(JSON.stringify(v));
  const dig = (o, path) => path.reduce((a, k) => (a == null ? a : a[k]), o);
  const trim = (n) => +(+n).toFixed(3);
  const nice = (s) => s.replace(/_/g, ' ').replace(/^./, (c) => c.toUpperCase());

  // ---------------------------------------------------------------------------
  // Text surgery: change one value in a commented JSON file, touch nothing else.
  // ---------------------------------------------------------------------------
  const Doc = (() => {
    const parse = (t) => {
      let i = 0;
      const bad = (m) => { const l = t.slice(0, i).split('\n'); throw new Error(`line ${l.length}, column ${l[l.length - 1].length + 1}: ${m}`); };
      const ws = () => { for (;;) { const c = t[i]; if (c === ' ' || c === '\n' || c === '\t' || c === '\r') i++; else if (c === '/' && t[i + 1] === '/') { while (i < t.length && t[i] !== '\n') i++; } else return; } };
      const str = () => { const s = i++; while (t[i] !== '"') { if (i >= t.length || t[i] === '\n') bad('this quote never closes'); if (t[i] === '\\') i++; i++; } i++; try { return JSON.parse(t.slice(s, i)); } catch (e) { i = s; return bad('this text has a bad escape in it'); } };
      const val = () => {
        ws();
        const s = i, c = t[i], items = [];
        if (c === '{' || c === '[') {
          const obj = c === '{', end = obj ? '}' : ']';
          i++; ws();
          if (t[i] === end) { i++; return { k: c, s, e: i, items }; }
          for (;;) {
            ws();
            const at = i; let key = items.length;
            if (obj) { if (t[i] !== '"') bad('a name in quotes belongs here'); key = str(); ws(); if (t[i] !== ':') bad(`a colon belongs after "${key}"`); i++; }
            const v = val(); items.push({ key, s: at, v }); ws();
            if (t[i] === ',') { i++; ws(); if (t[i] === end) bad('one comma too many'); continue; }
            if (t[i] === end) { i++; return { k: c, s, e: i, items }; }
            bad(`expected a comma or ${end}`);
          }
        }
        if (c === '"') { const v = str(); return { k: 'v', s, e: i, v }; }
        const m = /^(-?(0|[1-9]\d*)(\.\d+)?([eE][-+]?\d+)?|true|false|null)(?![\w.])/.exec(t.slice(i, i + 40));
        if (!m) bad(i >= t.length ? 'the file stops too early' : 'a value belongs here');
        i += m[0].length;
        return { k: 'v', s, e: i, v: JSON.parse(m[0]) };
      };
      const r = val(); ws();
      if (i < t.length) bad('something is left over after the end');
      return r;
    };
    const plain = (n) => n.k === 'v' ? n.v : n.k === '[' ? n.items.map((x) => plain(x.v)) : Object.fromEntries(n.items.map((x) => [x.key, plain(x.v)]));
    const fmt = (v) => Array.isArray(v) ? '[' + v.map(fmt).join(',') + ']' : v && typeof v === 'object' ? '{' + Object.entries(v).map(([k, x]) => JSON.stringify(k) + ':' + fmt(x)).join(',') + '}' : typeof v === 'number' ? String(+v.toFixed(4)) : JSON.stringify(v);
    const child = (n, k) => n.k !== 'v' && n.items.find((x) => x.key === k);
    // Leaves out what a record holds only by default.
    const lean = (v) => Array.isArray(v) ? v.map(lean) : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).filter(([, x]) => x !== '' && x !== null && x !== false && !(Array.isArray(x) && !x.length)).map(([k, x]) => [k, lean(x)])) : v;
    const set = (t, path, v, full) => {
      let n = parse(t), i = 0;
      while (i < path.length) { const c = child(n, path[i]); if (!c) break; n = c.v; i++; }
      if (i === path.length) return t.slice(0, n.s) + fmt(v) + t.slice(n.e);
      // A list the file only inherits is copied in whole before it is changed.
      const li = path.findIndex((p, k) => k >= i && typeof p === 'number');
      if (li >= 0 && !(li === i && n.k === '[' && path[i] === n.items.length)) {
        const at = path.slice(0, li), list = lean(clone(dig(full || {}, at) || []));
        let o = list;
        for (let k = li; k < path.length - 1; k++) o = o[path[k]] = o[path[k]] || {};
        o[path[path.length - 1]] = v;
        return set(t, at, list);
      }
      for (let k = path.length - 1; k > i; k--) v = typeof path[k] === 'number' ? [v] : { [path[k]]: v };
      const bit = (n.k === '{' ? JSON.stringify(path[i]) + ':' : '') + fmt(v), last = n.items[n.items.length - 1];
      if (!last) return t.slice(0, n.s + 1) + bit + t.slice(n.e - 1);
      const prev = n.items.length > 1 ? n.items[n.items.length - 2].v.e : n.s + 1, gap = /\n[ \t]*$/.exec(t.slice(prev, last.s));
      return t.slice(0, last.v.e) + ',' + (gap ? gap[0] : '') + bit + t.slice(last.v.e);
    };
    const del = (t, path) => {
      let n = parse(t), up = null, at = 0;
      for (const k of path) { at = n.items ? n.items.findIndex((x) => x.key === k) : -1; if (at < 0) return t; up = n; n = n.items[at].v; }
      const L = up.items;
      if (L.length === 1) return t.slice(0, up.s + 1) + t.slice(up.e - 1);
      return at > 0 ? t.slice(0, L[at - 1].v.e) + t.slice(L[at].v.e) : t.slice(0, L[0].s) + t.slice(L[1].s);
    };
    return { parse, plain, fmt, set, del, lean, read: (t) => plain(parse(t)) };
  })();

  // ---------------------------------------------------------------------------
  // The files, what has changed in them, and the way back.
  // ---------------------------------------------------------------------------
  let shipped = {}, files = {}, past = [], ahead = [], names = null;
  const S = { tab: 'play', who: '', move: '', hit: 0, stage: '', sel: null, wave: 0, talk: '', sound: '', song: '', file: 'tuning.jsonc', item: '', perk: '', night: 7, fight: 1, dummy: '', loop: false, ring: [], from: 0, kin: 0, share: 1 };
  const cmd = (o) => HM.cmd(o);
  const N = () => names || (names = cmd({ do: 'names' }));
  const F = (id) => N().fighters.find((f) => f.id === id);
  const file = { fighter: (id) => `fighters/${id}.jsonc`, stage: (id) => `stages/${id}.jsonc` };
  const memo = new Map();
  const get = (what, id) => { const k = what + '/' + (id || ''); if (!memo.has(k)) memo.set(k, cmd({ do: 'get', what, id: id || '' })); return memo.get(k); };
  const whole = (name) => {
    const [dir, base] = name.replace('.jsonc', '').split('/');
    const what = { fighters: 'fighter', stages: 'stage', scenes: 'picture', tuning: 'tuning', items: 'items', perks: 'perks', story: 'story', night: 'night' }[dir];
    return what ? get(what, base) : Doc.read(files[name]);
  };

  const say = (t, bad) => { const e = $('#w-say'); if (!e) return; e.textContent = t; e.className = bad ? 'bad' : ''; e.hidden = !t; clearTimeout(say.t); if (t && !bad) say.t = setTimeout(() => { e.hidden = true; }, 2600); };

  const settle = (changed) => {
    memo.clear(); names = null;
    const e = {};
    for (const k of new Set([...Object.keys(shipped), ...Object.keys(files)])) if (files[k] !== shipped[k]) e[k] = files[k] === undefined ? null : files[k];
    if (!HM.setEdits(e)) say('This browser has no room to keep your changes: they last until you leave the page.', true);
    if (changed.some((k) => k === 'band.jsonc')) HM.audio.forget();
    for (const k of changed) if (k.startsWith('songs/')) HM.audio.forget(k.slice(6, -6));
    chrome();
  };
  const write = (change) => {
    const r = cmd({ do: 'write', files: change });
    if (r.err) { say(r.err.replace(/ at line \d+ column \d+$/, ''), true); return false; }
    for (const k in change) { if (change[k] == null) delete files[k]; else files[k] = change[k]; }
    say('');
    settle(Object.keys(change));
    redraw(r.stale);
    return true;
  };
  const commit = (change, tag) => {
    const was = {};
    for (const k in change) was[k] = files[k] === undefined ? null : files[k];
    if (Object.keys(change).every((k) => change[k] === was[k])) return true;
    if (!write(change)) return false;
    const top = past[past.length - 1], now = performance.now();
    if (tag && top && top.tag === tag && now - top.at < 900) { top.at = now; Object.assign(top.now, change); } else past.push({ was, now: { ...change }, tag, at: now });
    if (past.length > 200) past.shift();
    ahead = [];
    chrome();
    return true;
  };
  const back = () => { const p = past.pop(); if (p && write(p.was)) { ahead.push(p); show(); } chrome(); };
  const forth = () => { const p = ahead.pop(); if (p && write(p.now)) { past.push(p); show(); } chrome(); };
  // ed([file, ...path], value): the one way anything below changes the game.
  const ed = (path, v) => { const [f, ...p] = path; let t; try { t = Doc.set(files[f], p, v, whole(f)); } catch (e) { say(`${f}: ${e.message}`, true); return false; } return commit({ [f]: t }, path.join('/')); };
  const cut = (path) => {
    const [f, ...p] = path, own = p.reduce((n, k) => n && n.items && (n.items.find((x) => x.key === k) || {}).v, Doc.parse(files[f]));
    if (own) return commit({ [f]: Doc.del(files[f], p) });
    const list = Doc.lean(clone(dig(whole(f), p.slice(0, -1)))); list.splice(p[p.length - 1], 1);
    return commit({ [f]: Doc.set(files[f], p.slice(0, -1), list) });
  };

  // ---- characters and scenery redraw themselves in the background ----
  let queue = [], gen = 0, busy = false, wait = 0;
  const redraw = (stale) => { queue = stale || []; gen++; clearTimeout(wait); if (queue.length && !busy) wait = setTimeout(work, 260); if (!queue.length) progress(null); };
  const work = async () => {
    if (busy) return;
    busy = true;
    try {
      while (queue.length) {
        const mine = gen, t0 = performance.now(), ids = [...queue].sort((a, b) => (b === S.who) - (a === S.who));
        progress(ids[0], 0, ids.length);
        await HM.sculpt(ids, (id, i, n) => { progress(ids[i] || id, i, n); freshFaces(id); });
        const left = cmd({ do: 'stale' }), still = [...left.first, ...left.rest];
        if (gen === mine) { queue = []; if (!still.length) say(`Sculpted in ${((performance.now() - t0) / 1000).toFixed(1)} seconds.`); } else queue = still;
      }
    } catch (e) { say('Could not sculpt them: ' + e.message, true); }
    busy = false; progress(null);
  };
  const progress = (id, i, n) => { const b = $('#w-prog'); if (!b) return; b.hidden = !id; if (!id) return; b.firstChild.textContent = `Sculpting ${(F(id) || { name: id }).name}`; b.lastChild.style.width = `${Math.round(((i + 0.5) / n) * 100)}%`; };

  // ---------------------------------------------------------------------------
  // Controls
  // ---------------------------------------------------------------------------
  // Every control has one change waiting at most, and none loses its to another.
  let late = 0;
  const next = new Map();
  const live = (who, fn) => { next.set(who, fn); const go = () => { late = 0; if (!next.size) return; const all = [...next.values()]; next.clear(); all.forEach((f) => f()); late = setTimeout(go, 60); }; if (!late) go(); };
  const row = (label, ...kids) => h('div', { className: 'w-row' }, h('span', { className: 'w-l' }, label), ...kids);
  const slider = (label, v, [lo, hi, st], on, tip) => {
    const r = h('input', { type: 'range', min: lo, max: hi, step: st, value: v ?? 0, 'aria-label': label }), n = h('input', { type: 'number', step: st, value: trim(v ?? 0), 'aria-label': label });
    r.addEventListener('input', () => { n.value = trim(r.value); live(r, () => on(+r.value)); });
    n.addEventListener('change', () => { if (n.value === '' || isNaN(+n.value)) return; r.value = n.value; on(+n.value); });
    return h('label', { className: 'w-row', title: tip }, h('span', { className: 'w-l' }, label), r, n);
  };
  const pick = (label, v, list, on) => {
    const L = list.map((x) => (typeof x === 'object' ? x : { id: x, name: x === '' ? 'none' : nice(x) }));
    if (v != null && !L.some((x) => x.id === v)) L.unshift({ id: v, name: v || 'none' });
    return h('label', { className: 'w-row' }, h('span', { className: 'w-l' }, label), h('select', { onchange: (e) => on(e.target.value) }, L.map((x) => h('option', { value: x.id, selected: x.id === v }, x.name))));
  };
  const word = (label, v, on, big) => { const e = h(big ? 'textarea' : 'input', { value: v ?? '', rows: big ? 2 : null, 'aria-label': label, onchange: (x) => on(x.target.value) }); return h('label', { className: 'w-row' + (big ? ' tall' : '') }, label && h('span', { className: 'w-l' }, label), e); };
  const flip = (label, v, on, tip) => h('label', { className: 'w-flip', title: tip }, h('input', { type: 'checkbox', checked: !!v, onchange: (e) => on(e.target.checked) }), h('span', {}, label));
  const colour = (label, v, on) => {
    const [c = '#808080', shine = '', ...rest] = (v || '').split(' ').filter(Boolean);
    const e = h('input', { type: 'color', value: /^#[0-9a-f]{6}$/i.test(c) ? c : '#808080', 'aria-label': label });
    e.addEventListener('input', () => live(e, () => on([e.value, shine, ...rest].filter(Boolean).join(' '))));
    return h('label', { className: 'w-swatch', title: label }, e, h('span', {}, label));
  };
  const chips = (label, list, all, on) => row(label, h('div', { className: 'w-chips' }, all.map((g) => h('button', { type: 'button', className: list.includes(g) ? 'on' : '', 'aria-pressed': list.includes(g), onclick: (e) => { const has = list.includes(g); list = has ? list.filter((x) => x !== g) : [...list, g]; e.target.classList.toggle('on', !has); on(list); } }, nice(g)))));
  const tap = (label, on, cls) => h('button', { type: 'button', className: 'w-b ' + (cls || ''), onclick: (e) => { on(e); if (e.detail && document.activeElement === e.currentTarget) canvas.focus({ preventScroll: true }); } }, label);
  const sure = (label, on) => { const b = tap(label, () => { if (b.dataset.sure) { on(); return; } b.dataset.sure = 1; b.textContent = 'Really?'; setTimeout(() => { delete b.dataset.sure; b.textContent = label; }, 2500); }, 'risky'); return b; };
  const box = (title, ...kids) => h('section', { className: 'w-box' }, title && h('h3', {}, title), ...kids);
  const fold = (title, open, ...kids) => { const d = h('details', { className: 'w-box', open: folds[title] ?? open }, h('summary', {}, title), ...kids); d.addEventListener('toggle', () => { folds[title] = d.open; }); return d; };
  const folds = {};
  const namer = (label, hint, on) => { const i = h('input', { placeholder: hint, 'aria-label': label }); const go = () => { const id = i.value.trim().toLowerCase().replace(/[^a-z0-9]+/g, '_').replace(/^_|_$/g, ''); if (id) on(id, i.value.trim().toUpperCase()); }; i.addEventListener('keydown', (e) => { if (e.key === 'Enter') go(); }); return h('div', { className: 'w-row' }, i, tap(label, go, 'go')); };

  // Faces and scenery, filmed over the big canvas and copied before anybody
  // sees.
  const copy = (c, w, h, x, y, sw, sh) => {
    const k = Math.min(self.devicePixelRatio || 1, 2);
    c.width = Math.max(1, Math.round(w * k)); c.height = Math.max(1, Math.round(h * k));
    const g = c.getContext('2d'); g.imageSmoothingQuality = 'high';
    g.drawImage(canvas, x, y, sw, sh, 0, 0, c.width, c.height);
  };
  let film = [], wall = null;
  const later = () => { if (!later.on) { later.on = true; requestAnimationFrame(develop); } };
  const develop = () => {
    later.on = false;
    if (wall) { const f = wall; wall = null; f(); }
    const set = film.splice(0, 32), k = canvas.width / 8;
    if (set.length && cmd({ do: 'portraits', who: set.map((c) => [c.dataset.who, c.dataset.tint]) }).ok) set.forEach((c, i) => copy(c, 51, 49, (i % 8) * k, (i >> 3) * k + k * 0.02, k, k * 0.96));
    // Put the game back before the screen is shown.
    HM.ex.paint(canvas.width, canvas.height);
    if (film.length) later();
  };
  const face = (who, tint) => { const c = h('canvas', { className: 'w-face', 'aria-hidden': 'true' }); c.dataset.who = who; c.dataset.tint = tint || ''; film.push(c); later(); return c; };
  const freshFaces = (id) => { for (const c of lab.querySelectorAll('.w-face')) if ((!id || c.dataset.who === id) && !film.includes(c)) film.push(c); later(); };
  const people = (cur, on, filter) => h('div', { className: 'w-people' }, N().fighters.filter(filter || (() => true)).map((f) => h('button', { type: 'button', className: f.id === cur ? 'on' : '', title: f.name, onclick: () => on(f.id) }, face(f.id), h('span', {}, f.name))));

  // ---------------------------------------------------------------------------
  // The room behind the panel
  // ---------------------------------------------------------------------------
  let st = {};
  // Whoever and wherever comes first, in place of anything that no longer exists.
  const tidy = () => {
    const n = N(), hero = (n.fighters.find((f) => f.hero) || n.fighters[0]).id, foe = (n.fighters.find((f) => !f.hero) || n.fighters[0]).id;
    if (!F(S.who)) S.who = hero;
    if (!F(S.dummy)) S.dummy = foe;
    S.ring = [F(S.ring[0]) ? S.ring[0] : hero, F(S.ring[1]) ? S.ring[1] : ''];
    if (!n.stages.some((x) => x.id === S.stage)) S.stage = n.first;
    if (!n.sounds.includes(S.sound)) S.sound = n.sounds.includes('hit_heavy') ? 'hit_heavy' : n.sounds[0];
    if (!n.songs.some((x) => x.id === S.song)) S.song = (n.songs.find((x) => x.id === get('stage', S.stage).music) || n.songs[0]).id;
    if (!n.items.some((x) => x.id === S.item)) S.item = n.items[0].id;
  };
  const start = (o = {}) => { tidy(); const r = cmd({ do: 'stage', stage: S.stage, heroes: S.ring.filter(Boolean), ...(S.pal && S.ring[1] ? { pal: 1 } : {}), ...(S.from ? { at: S.from } : {}), ...o }); if (r.err) say(r.err, true); st = cmd({ do: 'state' }); };
  const inRoom = () => { st = cmd({ do: 'state' }); if (st.screen !== 'lab') start(); };
  const rehearse = () => { inRoom(); if (S.ring[0] !== S.who) { S.ring = [S.who]; start(); } const r = cmd({ do: 'rehearse', name: S.move, who: S.dummy }); rested = performance.now(); return r.ok; };
  let rested = 0, again = 0;
  const replay = () => { clearTimeout(again); again = setTimeout(() => { if (S.tab === 'moves' && S.move) rehearse(); }, 140); };

  // ---------------------------------------------------------------------------
  // Tabs
  // ---------------------------------------------------------------------------
  const TABS = {};

  // The busiest fight there is, played by bots for six seconds.
  const measure = async () => {
    const out = (t) => { S.speed = t; const o = document.querySelector('#w-speed'); if (o) o.textContent = t; };
    if (S.timing) return; S.timing = true;
    const g = HM.gauge, was = !!g.show;
    cmd({ do: 'stage', stage: N().stages.some((s) => s.id === 'lighthouse') ? 'lighthouse' : S.stage, heroes: S.ring.filter(Boolean).slice(0, 1) }); cmd({ do: 'bot', skill: 0.85 });
    const all = N().fighters.filter((f) => F(f.id) && !get('fighter', f.id).hero).slice(0, 6);
    for (const f of all) cmd({ do: 'spawn', who: f.id, n: 2, from: 'right' });
    g.open(true); out('Everybody in. Measuring …');
    await new Promise((r) => setTimeout(r, 2500));
    const at = []; let last = 0, run = true; const beat = (t) => { if (last) at.push(t - last); last = t; if (run) requestAnimationFrame(beat); }; requestAnimationFrame(beat);
    await new Promise((r) => setTimeout(r, 6000)); run = false;
    at.sort((a, b) => a - b); const mid = at[at.length >> 1] || 0, bad = at[Math.floor(at.length * 0.99)] || 0, card = g.total(), most = card ? [...g.gpu].map((v, i) => [v, g.parts[i]]).sort((a, b) => b[0] - a[0]).slice(0, 3).map(([v, n]) => `${n.toLowerCase()} ${v.toFixed(1)}`).join(', ') : '';
    out(`${(1000 / mid).toFixed(0)} frames a second with ${all.length * 2 + 1} fighters, 99 in 100 under ${bad.toFixed(0)} ms. Rules ${g.sim.toFixed(2)} ms, drawing orders ${g.draw.toFixed(2)} ms` + (card ? `, graphics card ${card.toFixed(1)} ms (${most})` : ', graphics card: this browser does not say') + `. Picture ${canvas.width} × ${canvas.height}, drawn at ${Math.round(HM.ex.share() * 100)}%.`);
    cmd({ do: 'bot' }); if (!was) g.open(false); S.timing = false; st = cmd({ do: 'state' });
  };

  TABS.play = ['Play', () => {
    const n = N(), flag = (k, label, tip) => flip(label, st[k], (on) => { cmd(k === 'boxes' ? { do: 'boxes', on } : k === 'bot' ? { do: 'bot', ...(on ? { skill: 0.85 } : {}) } : { do: 'room', [k]: on }); }, tip);
    const rate = h('div', { className: 'w-seg' }, [[0, 'Stop'], [0.1, '10%'], [0.25, '25%'], [0.5, '50%'], [1, 'Full']].map(([r, l]) => h('button', { type: 'button', className: Math.abs((st.rate ?? 1) - r) < 0.01 ? 'on' : '', onclick: (e) => { cmd({ do: 'rate', rate: r }); for (const b of e.target.parentNode.children) b.classList.toggle('on', b === e.target); } }, l)));
    const L = (n.stages.find((s) => s.id === S.stage), get('stage', S.stage).length || 1000);
    return [
      box('Set the scene',
        pick('Stage', S.stage, n.stages, (v) => { S.stage = v; S.from = 0; start(); show(); }),
        people(S.ring[0], (id) => { S.ring[0] = id; if (F(id)) S.who = id; start(); show(); }),
        pick('Partner', S.ring[1] || '', [{ id: '', name: 'nobody' }, ...n.fighters], (v) => { S.ring[1] = v; start(); }),
        flip('The partner plays along', !!S.pal, (on) => { S.pal = on; cmd({ do: 'room', pal: on }); }),
        slider('Start at', S.from, [0, Math.max(0, L - 640), 10], (v) => { S.from = v; }),
        h('div', { className: 'w-bar' }, tap('Start here', () => start(), 'go'), tap('Heal and fill super', () => cmd({ do: 'heal' })), tap('Half their health', () => cmd({ do: 'wound', share: 0.49 })), tap('Clear the room', () => cmd({ do: 'clear' })))),
      box('Time', rate, h('div', { className: 'w-bar' }, tap('One frame', () => { cmd({ do: 'step' }); for (const b of rate.children) b.classList.toggle('on', b === rate.firstChild); }), h('output', { id: 'w-tick' }))),
      box('Rules of the room', h('div', { className: 'w-flips' },
        flag('boxes', 'Show hit areas', 'Teal can be hit, red does the hitting, grey is safe'), flag('calm', 'Enemies wait', 'Nobody swings first'), flag('still', 'No arrivals', 'The stage sends nobody'), flag('tough', 'Cannot lose', 'Heroes stay above one health'), flag('bot', 'The game plays itself', 'A bot takes the controls'))),
      box('Speed', h('p', { className: 'w-note' }, 'The gauge shows what a frame costs, part by part. The key above Tab opens it too, at any time.'),
        h('div', { className: 'w-bar' }, flip('Show the gauge', !!HM.gauge.show, (on) => HM.gauge.open(on)), tap('Measure this machine', () => measure())), h('output', { id: 'w-speed', className: 'w-note' }, S.speed || '')),
      box('Bring somebody in', people('', (id) => { inRoom(); cmd({ do: 'spawn', who: id, n: 1, from: Math.random() < 0.5 ? 'left' : 'right' }); })),
      box('Jump to any part of the story', h('div', { className: 'w-bar wrap' }, tap('Title', () => cmd({ do: 'goto', node: 'title' })), tap('Pick a hero', () => cmd({ do: 'goto', node: 'select' })), n.nodes.map((x) => tap(`${nice(x.kind)}: ${x.id}`, () => cmd({ do: 'goto', node: x.id }))))),
    ];
  }];

  // ---- moves ----------------------------------------------------------------
  const JOINTS = ['hand_r', 'hand_l', 'foot_r', 'foot_l', 'knee_r', 'elbow_r', 'head', 'chest', 'around', 'item', 'butt'], REACT = ['high', 'low', 'launch', 'slam', 'stun'];
  const FX = ['spark', 'bang', 'super', 'slash', 'ice', 'zap', 'fire', 'grab', 'slam', 'wood', 'block'];
  const GRIP = [{ id: '', name: 'nothing' }, { id: 'nape', name: 'the nape' }, { id: 'neck', name: 'the throat' }, { id: 'ear', name: 'an ear' }, { id: 'chest', name: 'the collar' }, { id: 'back', name: 'the back' }, { id: 'belt', name: 'the belt' }, { id: 'waist', name: 'the waist' }, { id: 'thigh', name: 'a thigh' }, { id: 'ankle_r', name: 'the near ankle' }, { id: 'ankle_l', name: 'the far ankle' }, { id: 'wrist_r', name: 'the near wrist' }, { id: 'wrist_l', name: 'the far wrist' }];
  const HIT = { dmg: ['Damage', 0, 60, 1], r: ['Reach', 4, 120, 1], push: ['Push', -10, 14, 0.2], lift: ['Lift', -6, 14, 0.2], stop: ['Freeze', 0, 30, 1], stun: ['Stagger', 0, 60, 1], shake: ['Shake', 0, 20, 1], z: ['Depth reach', 0, 80, 1] };
  const BINDS = { back: 'Back + hit', dash: 'Run, hit', charge: 'Hold hit', finish_lift: 'Finish, up held', finish_push: 'Finish, forward held', air: 'Jump, hit', air_neutral: 'Jump straight up, hit', air_down: 'Jump, down + hit', special: 'Special', special_dir: 'Forward + special', special_air: 'Jump, special', superm: 'Super', pummel: 'Clinch, hit', throw_fwd: 'Clinch, forward + hit', throw_back: 'Clinch, back + hit', swing: 'Swing a weapon', stab: 'Stab with a weapon', toss: 'Throw a weapon', flick: 'Weapon at their feet, hands full' };
  let head = null, frames = [];
  const timeline = (path, mv, T) => {
    const pc = (t) => `${(t / T) * 100}%`, w = h('div', { className: 'w-time' });
    const span = (cls, label, a, b, set, pickIt) => {
      const bar = h('div', { className: `w-span ${cls}`, title: `${label}: ${a} to ${b}` }, h('i', { className: 'l' }), h('b', {}, label), h('i', { className: 'r' }));
      const put = () => { bar.style.left = pc(a); bar.style.width = pc(Math.max(1, b - a + 1)); };
      put();
      bar.addEventListener('pointerdown', (e) => {
        e.preventDefault(); bar.setPointerCapture(e.pointerId);
        if (pickIt) pickIt();
        const side = e.target.className, x0 = e.clientX, a0 = a, b0 = b, px = lane.getBoundingClientRect().width / T;
        const move = (m) => { const d = Math.round((m.clientX - x0) / px); if (side === 'l') a = Math.max(0, Math.min(b0, a0 + d)); else if (side === 'r') b = Math.max(a0, Math.min(T + 20, b0 + d)); else { a = Math.max(0, a0 + d); b = b0 + (a - a0); } put(); live(() => set(a, b)); };
        const done = () => { bar.removeEventListener('pointermove', move); bar.removeEventListener('pointerup', done); bar.removeEventListener('pointercancel', done); if (a !== a0 || b !== b0) { replay(); setTimeout(show, 80); } else if (pickIt) show(); };
        bar.addEventListener('pointermove', move); bar.addEventListener('pointerup', done); bar.addEventListener('pointercancel', done);
      });
      const lane = h('div', { className: 'w-lane' }, bar);
      return lane;
    };
    w.append(h('div', { className: 'w-ruler' }, Array.from({ length: Math.floor(T / 5) + 1 }, (_, i) => h('span', { style: { left: pc(i * 5) } }, i % 2 ? '' : String(i * 5)))));
    mv.hits.forEach((x, i) => w.append(span('hit' + (i === S.hit ? ' on' : ''), `Hit ${i + 1}`, x.at, Math.max(x.at, x.to), (a, b) => { ed([...path, 'hits', i, 'at'], a); ed([...path, 'hits', i, 'to'], b); }, () => { S.hit = i; })));
    mv.glide.forEach((x, i) => w.append(span('glide', x.vy ? 'Leap' : 'Step', x.at, x.to, (a, b) => { ed([...path, 'glide', i, 'at'], a); ed([...path, 'glide', i, 'to'], b); })));
    if (mv.invuln) w.append(span('safe', 'Cannot be hit', mv.invuln[0], mv.invuln[1], (a, b) => ed([...path, 'invuln'], [a, b])));
    if (mv.armor) w.append(span('armor', 'Armour', mv.armor[0], mv.armor[1], (a, b) => ed([...path, 'armor'], [a, b])));
    if (mv.cancel) w.append(h('div', { className: 'w-mark', style: { left: pc(mv.cancel) }, title: `Can flow into the next move from frame ${mv.cancel}` }));
    head = h('div', { className: 'w-head' }); head.T = T;
    w.append(head);
    return w;
  };
  TABS.moves = ['Moves', () => {
    const d = get('fighter', S.who), f = file.fighter(S.who);
    if (!d.moves[S.move]) S.move = (d.binds.chain && d.binds.chain[0]) || Object.keys(d.moves)[0];
    frames = cmd({ do: 'frames', who: S.who });
    if (!d.moves[S.move]) {
      // Some people only run.
      return [
        people(S.who, (id) => { S.who = id; S.move = ''; S.ring = [id]; S.hit = 0; start(); show(); }),
        box('No moves', h('p', { className: 'w-note' }, `${d.name} does not fight.`),
          h('div', { className: 'w-bar' }, tap('Teach a punch', () => { ed([f, 'moves'], { jab: { clip: 'jab', hits: [{ ...Doc.lean(get('hit')), at: 3, to: 7, joint: 'hand_l', dmg: 5 }] } }); S.move = 'jab'; show(); }, 'go'))),
      ];
    }
    const mv = d.moves[S.move], path = [f, 'moves', S.move], put = (k, v) => { if (ed([...path, ...k], v)) replay(); };
    const info = (Array.isArray(frames) ? frames : []).find((x) => x.move === S.move) || { total: 40 };
    S.hit = Math.min(S.hit, Math.max(0, mv.hits.length - 1));
    const hit = mv.hits[S.hit], hp = ['hits', S.hit], T = Math.max(info.total, ...mv.hits.map((x) => x.to), 10);
    const keys = {}; for (const k in d.binds) for (const m of [].concat(d.binds[k])) if (m) (keys[m] = keys[m] || []).push(BINDS[k] || (k === 'chain' ? 'Combo' : k));
    const max = Math.max(...frames.map((x) => x.total), 1);
    const clips = [...new Set([...N().clips, ...Object.keys((d.anims && d.anims.clips) || {})])].sort();
    return [
      people(S.who, (id) => { S.who = id; S.move = ''; S.ring = [id]; S.hit = 0; start(); show(); }),
      box(mv.name || nice(S.move),
        timeline(path, mv, T),
        h('p', { className: 'w-note' }, `Lands on frame ${info.startup ?? '-'}, stays out for ${info.active ?? 0}, over at ${info.total}. Drag the bars.`),
        h('div', { className: 'w-bar' }, tap('Play it', () => rehearse(), 'go'), flip('Repeat', S.loop, (v) => { S.loop = v; if (v) rehearse(); }), flip('Hit areas', st.boxes, (on) => cmd({ do: 'boxes', on })), flip('Slow', (st.rate ?? 1) < 0.9, (on) => cmd({ do: 'rate', rate: on ? 0.25 : 1 })), pick('Against', S.dummy, N().fighters, (v) => { S.dummy = v; rehearse(); }))),
      hit && box(mv.hits.length > 1 ? `Hit ${S.hit + 1} of ${mv.hits.length}` : 'The hit',
        Object.entries(HIT).map(([k, [l, ...r]]) => slider(l, hit[k], r, (v) => put([...hp, k], v))),
        pick('Strikes with', hit.joint, JOINTS, (v) => put([...hp, 'joint'], v)), pick('They', hit.react, [{ id: 'high', name: 'snap back' }, { id: 'low', name: 'fold over' }, { id: 'launch', name: 'fly' }, { id: 'slam', name: 'get spiked into the floor' }, { id: 'stun', name: 'go dizzy' }], (v) => put([...hp, 'react'], v)),
        pick('Sound', hit.sfx, N().sounds, (v) => { put([...hp, 'sfx'], v); cmd({ do: 'sound', name: v }); }), pick('Flash', hit.fx, FX, (v) => put([...hp, 'fx'], v)),
        h('div', { className: 'w-flips' }, flip('Bowls others over', hit.bowl, (v) => put([...hp, 'bowl'], v)), flip('Hits bodies on the floor', hit.otg, (v) => put([...hp, 'otg'], v)), flip('Cannot be deflected', hit.heavy, (v) => put([...hp, 'heavy'], v)), flip('Spares who is in the air', hit.spares, (v) => put([...hp, 'spares'], v)))),
      h('div', { className: 'w-bar' }, tap('Add a hit', () => { const l = mv.hits[mv.hits.length - 1]; const at = l ? l.to + 3 : 5; ed([...path, 'hits', mv.hits.length], { ...Doc.lean(l || get('hit')), at, to: at + 4 }); S.hit = mv.hits.length; show(); replay(); }), hit && tap('Remove this hit', () => { cut([...path, 'hits', S.hit]); show(); replay(); })),
      fold('The move', false,
        word('Name', mv.name, (v) => put(['name'], v)), pick('Animation', mv.clip, clips, (v) => { put(['clip'], v); setTimeout(show, 300); }),
        slider('Speed', mv.speed, [0.3, 2.5, 0.05], (v) => put(['speed'], v)), slider('Wind-up', mv.windup, [0, 60, 1], (v) => put(['windup'], v), 'Frames spent holding the first pose: an enemy\'s warning'),
        slider('Flows on from', mv.cancel, [0, 60, 1], (v) => put(['cancel'], v), 'First frame at which the next move may cut in after a hit'),
        slider('Costs health', mv.cost_hp, [0, 40, 1], (v) => put(['cost_hp'], v)), slider('Costs super', mv.cost_meter, [0, 100, 5], (v) => put(['cost_meter'], v)),
        h('div', { className: 'w-bar' }, tap('Add a step', () => { ed([...path, 'glide', mv.glide.length], { at: 2, to: 8, vx: 3 }); show(); }), !mv.invuln && tap('Add safety', () => { ed([...path, 'invuln'], [0, 10]); show(); }), !mv.armor && tap('Add armour', () => { ed([...path, 'armor'], [0, 14]); show(); })),
        mv.glide.map((g, i) => box(`Step ${i + 1}`, slider('Forward', g.vx, [-10, 14, 0.2], (v) => put(['glide', i, 'vx'], v)), slider('Up', g.vy, [-10, 12, 0.2], (v) => put(['glide', i, 'vy'], v)), tap('Remove', () => { cut([...path, 'glide', i]); show(); }))),
        mv.shot && [pick('Throws', mv.shot.item, [{ id: 'held', name: 'what is in the hand' }, { id: 'floor', name: 'what lies at their feet' }, ...N().items.filter((x) => ['weapon', 'shot'].includes(x.kind)).map((x) => ({ id: x.id, name: x.name }))], (v) => put(['shot', 'item'], v)), slider('Throwing speed', mv.shot.vx, [2, 24, 0.5], (v) => put(['shot', 'vx'], v)), slider('Leaves the hand on frame', mv.shot.at, [0, 60, 1], (v) => put(['shot', 'at'], v)),
          (get('items')[mv.shot.item] || {}).reels && pick('If they will not budge', mv.shot.pull || '', ['', ...Object.keys(d.moves).filter((k) => d.moves[k].hits.length)], (v) => put(['shot', 'pull'], v))],
        mv.beam ? box('The lamp', h('p', { className: 'w-note' }, 'Whoever looks into it stands there blind. A turned back, a dodge, or somebody to stand behind, and it has passed.'),
          slider('Width', mv.beam.wide, [10, 300, 2], (v) => put(['beam', 'wide'], v)), slider('Blind for', mv.beam.stun, [0, 120, 2], (v) => put(['beam', 'stun'], v), 'Frames. One of the gang for twice as long'),
          slider('On at frame', mv.beam.at, [0, T, 1], (v) => put(['beam', 'at'], v)), slider('Off at frame', mv.beam.to, [0, T, 1], (v) => put(['beam', 'to'], v)),
          mv.beam.path.map((p, i) => slider(`How far off at frame ${p[0]}`, p[1], [0, 640, 5], (v) => put(['beam', 'path', i, 1], v))), tap('Remove', () => { cut([...path, 'beam']); show(); }))
          : tap('Add a lamp', () => { const at = hit ? hit.at : 9; ed([...path, 'beam'], { at, to: at + 35, path: [[at, 70], [at + 27, 330]], wide: 74, stun: 50 }); show(); }),
        mv.throw && h('div', { className: 'w-flips' }, flip('On a rope', mv.throw.rope, (v) => put(['throw', 'rope'], v)), flip('Mows the others down', mv.throw.sweep, (v) => put(['throw', 'sweep'], v))),
        mv.throw && slider('Net', (mv.throw.net || [0, 0])[1], [0, 400, 10], (v) => put(['throw', 'net'], [(mv.throw.net || [0, 0])[0] || (hit ? hit.at : 8), v]), 'Takes everybody this near along. 0 for only the one in hand'),
        mv.throw && ['right', 'left'].map((side, i) => pick(`The ${side} hand holds`, (mv.throw.grip || [])[i] || '', GRIP, (v) => put(['throw', 'grip'], [0, 1].map((k) => (k === i ? v : (mv.throw.grip || [])[k] || ''))))), mv.throw && flip('Puts them down on a belt', mv.throw.onto_belt, (v) => put(['throw', 'onto_belt'], v), 'The nearest one, deeper into the street or nearer')),
      fold(`Staging (${mv.cues.length})`, false,
        h('p', { className: 'w-note' }, 'What the page does while the move plays: sounds, words, silence and camera angles.'),
        h('div', { className: 'w-flips' }, flip('Black and white throughout', mv.ink, (v) => put(['ink'], v))),
        pick('Draws', mv.with, ['', ...N().items.filter((x) => ['weapon', 'shot'].includes(x.kind)).map((x) => ({ id: x.id, name: x.name }))], (v) => put(['with'], v)), pick('Heard as it begins', mv.sfx, ['', ...N().sounds], (v) => { put(['sfx'], v); if (v) cmd({ do: 'sound', name: v }); }),
        slider('Feet land on frame', mv.land, [0, 200, 1], (v) => put(['land'], v), 'For moves that leap: the clip waits just before this frame until the ground is reached. 0 for none'),
        mv.cues.map((c, i) => { const cp = ['cues', i]; return box(`Frame ${c.at}${c.say ? `: ${c.say}` : ''}`,
          slider('Frame', c.at, [0, Math.max(T, c.at), 1], (v) => put([...cp, 'at'], v)),
          pick('Sound', c.sfx, ['', ...N().sounds], (v) => { put([...cp, 'sfx'], v); if (v) cmd({ do: 'sound', name: v }); }), pick('Effect', c.fx, ['', 'dust', 'quake', 'burst'], (v) => put([...cp, 'fx'], v)),
          word('Shouts', c.say, (v) => put([...cp, 'say'], v)), c.say && slider('Loudness', c.loud || 1, [0.5, 3, 0.05], (v) => put([...cp, 'loud'], v)),
          word('Raises the cue', c.raise, (v) => put([...cp, 'raise'], v.toLowerCase().trim())),
          pick('From here on fights with', c.wield || '', [{ id: '', name: 'the same' }, ...N().items.filter((x) => x.kind === 'weapon').map((x) => ({ id: x.id, name: x.name }))], (v) => put([...cp, 'wield'], v)),
          c.burn && [['It burns in front by', -200, 400, 2], ['As wide as', 0, 120, 2], ['For', 0, 600, 10]].map(([l, ...r], k) => slider(l, c.burn[k], r, (v) => put([...cp, 'burn', k], v))),
          slider('Silence', c.hold, [0, 60, 1], (v) => put([...cp, 'hold'], v), 'Frames for which everybody else stands still'),
          c.shot && ['Closeness', 'Tilt', 'Height'].map((l, k) => slider(l, c.shot[k], [[0.8, 2.4, 0.02], [-14, 14, 1], [-0.5, 1, 0.02]][k], (v) => put([...cp, 'shot', k], v))),
          h('div', { className: 'w-flips' }, flip('Turns round', c.turn, (v) => put([...cp, 'turn'], v)), flip('The floor burns', !!c.burn, (on) => { if (on) put([...cp, 'burn'], [60, 40, 240]); else cut([...path, ...cp, 'burn']); show(); }), flip('Camera angle', !!c.shot, (on) => { if (on) put([...cp, 'shot'], [1.3, 0, 0]); else cut([...path, ...cp, 'shot']); show(); })),
          tap('Remove', () => { cut([...path, ...cp]); show(); })); }),
        h('div', { className: 'w-bar' }, tap('Add a moment', () => { ed([...path, 'cues', mv.cues.length], { at: hit ? hit.at : 2, sfx: 'whoosh' }); show(); }))),
      fold('All moves', true, h('div', { className: 'w-moves' }, frames.map((x) => h('button', { type: 'button', className: x.move === S.move ? 'on' : '', onclick: () => { S.move = x.move; S.hit = 0; show(); rehearse(); } },
        h('b', {}, x.name || nice(x.move)), h('small', {}, (keys[x.move] || []).join(', ')), h('span', { className: 'w-mini', style: { width: `${(x.total / max) * 100}%` } }, x.startup != null && h('i', { style: { left: `${(x.startup / x.total) * 100}%`, width: `${(x.active / x.total) * 100}%` } })), h('em', {}, x.damage ? `${trim(x.damage)}` : ''))))),
      (d.hero || (d.binds.chain || []).length > 0) && fold('Buttons', false,
        d.binds.chain.map((m, i) => pick(`Combo ${i + 1}`, m, Object.keys(d.moves), (v) => ed([f, 'binds', 'chain', i], v))),
        h('div', { className: 'w-bar' }, tap('Longer combo', () => { ed([f, 'binds', 'chain', d.binds.chain.length], d.binds.chain[d.binds.chain.length - 1]); show(); }), d.binds.chain.length > 1 && tap('Shorter combo', () => { cut([f, 'binds', 'chain', d.binds.chain.length - 1]); show(); })),
        Object.entries(BINDS).map(([k, l]) => pick(l, d.binds[k], ['', ...Object.keys(d.moves)], (v) => ed([f, 'binds', k], v)))),
    ];
  }];

  // ---- fighters ---------------------------------------------------------------
  const WEAR = {
    hair: ['bald', 'buzz', 'short', 'flattop', 'slick', 'spiky', 'mohawk', 'undercut', 'ponytail', 'topknot', 'bun', 'braid', 'twintails', 'bob', 'long', 'waves', 'mane', 'curly', 'afro', 'dreads', 'shock', 'quiff', 'whip', 'loaf', 'fallen'],
    hat: ['none', 'beanie', 'cap', 'bucket', 'bandana', 'durag', 'captain', 'hood', 'souwester', 'helmet', 'diver', 'hankie', 'topper', 'welder', 'lantern', 'bicorne', 'fishhead', 'drowned'],
    top: ['bare', 'tank', 'singlet', 'crop', 'tee', 'shirt', 'longsleeve', 'hoodie'], over: ['none', 'vest', 'jacket', 'coat', 'cloak', 'robe', 'gown', 'lifevest', 'plate', 'bell', 'oilskin'],
    legs: ['jeans', 'cargo', 'baggy', 'bells', 'camo', 'shorts', 'trunks', 'tights', 'overalls'], shoes: ['boots', 'ankle', 'sneakers', 'waders', 'heels', 'bare'], hands: ['bare', 'wraps', 'gloves', 'fingerless', 'gauntlets', 'opera', 'boxing', 'rubbers'],
  };
  const FACE = ['stubble', 'moustache', 'handlebar', 'walrus', 'goatee', 'chops', 'beard', 'bigbeard', 'seabeard', 'mask', 'kerchief', 'gasmask', 'shades', 'goggles', 'eyepatch', 'scar', 'lipstick', 'warpaint', 'stripesface', 'plaster', 'cigar', 'wisps', 'bulbnose', 'hooknose', 'brokennose', 'broadnose', 'roundcheeks', 'bolt', 'lens', 'ruddy', 'freckles', 'mole', 'fulllips', 'heavylids', 'stare', 'smirk', 'sour', 'pebbles'];
  const BLACKS = ['plain', 'half', 'jaw', 'shards', 'weathered', 'soot', 'under', 'brim', 'night', 'fringe', 'lamplit', 'slash', 'salt'];
  const GEAR = ['belt', 'disc', 'clasp', 'studs', 'title', 'sash', 'rope', 'chain', 'scarf', 'suspenders', 'bandolier', 'satchel', 'pouches', 'pockets', 'backpack', 'tank', 'apron', 'padr', 'padl', 'epaulets', 'armband', 'bracers', 'kneepads', 'longwraps', 'rings', 'earrings', 'badge', 'tattoo', 'blackwork', 'stripe', 'stripes', 'plaid', 'floral', 'legcamo', 'highcollar', 'turtle', 'tight', 'panel', 'long', 'torn', 'nofringe', 'spikes', 'fur', 'knives', 'loot', 'candle', 'anchor', 'legplaid', 'loadline', 'bands', 'toecaps', 'horns', 'headlamp', 'jaws', 'peg', 'starfish', 'mitt', 'pins', 'hull', 'lifering'];
  const MARKS = ['none', 'rook', 'moon', 'undertow', 'bones', 'loadline'];
  const STATURE = { shoulders: [0.8, 1.35], chest: [0.8, 1.35], belly: [-0.4, 1.4], arms: [0.75, 1.4], legs: [0.75, 1.4], leg_len: [0.8, 1.18] };
  const HURT = ['nosebleed', 'plaster', 'blackeye', 'bandage', 'knuckles', 'torn', 'scuffs', 'sweat', 'cuts', 'cracked', 'panting'];
  const USUAL = [['nosebleed', 'scuffs'], ['plaster', 'blackeye', 'torn', 'knuckles'], ['bandage', 'cuts', 'sweat', 'panting']];
  const PAINT = { skin: 'Skin', hair: 'Hair', beard: 'Beard', lip: 'Lips', hat: 'Hat', top: 'Top', top2: 'Top trim', over: 'Coat', over2: 'Coat trim', legs: 'Legs', legs2: 'Leg trim', shoe: 'Shoes', sole: 'Soles', glove: 'Gloves', belt: 'Belt', leather: 'Leather', metal: 'Metal', accent: 'Accent', glow: 'Glow' };
  const BODY = { height: [1.4, 2.4], shoulders: [0.6, 1.8], chest: [0.6, 1.8], waist: [0.6, 2], belly: [0, 3], hips: [0.6, 1.6], bust: [0, 1.4], arms: [0.6, 1.8], forearms: [0.6, 2.4], hands: [0.6, 2], thighs: [0.6, 1.8], calves: [0.6, 1.8], feet: [0.6, 1.8], heel: [0, 40], arm_len: [0.8, 1.3], leg_len: [0.8, 1.3], torso_len: [0.8, 1.3], muscle: [0, 1.4], head: [0.7, 1.4], neck: [0.6, 2], jaw: [0.6, 1.8], crown: [0.7, 1.4], chin: [0.4, 2], jowls: [0, 1.5], nose: [0.4, 2.2], brow: [0.4, 1.8], gaunt: [0, 1.4], eyes: [0.5, 1.6], slant: [-0.3, 0.4], brows: [0.4, 1.8], mouth: [0.6, 1.4] };
  const STATS = { hp: ['Health', 10, 900, 5], walk: ['Walk', 0.4, 4, 0.05], run: ['Run', 1, 8, 0.1], depth: ['Walk in depth', 0.3, 3, 0.05], jump: ['Jump', 3, 11, 0.1], power: ['Strength', 0.2, 3, 0.02], weight: ['Weight', 0.4, 3, 0.05], poise: ['Poise', 0, 80, 1], guard: ['Shield holds', 0, 200, 2], score: ['Worth', 0, 20000, 50] };
  const MIND = { nerve: ['Nerve', 0, 1, 0.05], ring: ['Keeps away by', 30, 260, 2], far: ['Fights from', 0, 300, 5], evade: ['Sidesteps', 0, 1, 0.05], flees: ['Runs off after', 0, 1800, 20] };
  // How somebody gets about: what each slider writes into the clip's style.
  const GAIT = [['Leans into it', 'add', 'ch', 1, -25, 35, 1], ['Rides', 'add', 'hip', 1, -0.25, 0.12, 0.005], ['Chin', 'add', 'hd', 1, -30, 35, 1], ['Rolls side to side', 'sway', 'hip', 2, -0.02, 0.16, 0.005],
    ['Rocks the shoulders', 'sway', 'ch', 2, -20, 20, 1], ['Rocks them late', 'late', 'ch', 2, -20, 20, 1], ['Swings the hips', 'late', 'pel', 2, -16, 16, 1], ['Bounces', 'bob', 'hip', 1, -0.08, 0.08, 0.002], ['Nods', 'dip', 'hd', 1, -14, 14, 1]];
  const FEET = ['walk', 'run', 'strut', 'prowl', 'stomp', 'prance', 'scurry'];
  const gait = (d, put) => {
    const clips = (d.anims && d.anims.clips) || {}, way = (S.gait ||= 'walk'), c = clips[way] || { like: way };
    const pace = () => { if (S.ring[0] !== S.who) { S.ring = [S.who]; start(); } inRoom(); cmd({ do: 'pace', run: S.gait === 'run' }); };
    const set = (path, v) => { put(['anims', 'clips', way, ...path], v); };
    const key = (l, ch) => (c[l] && Object.keys(c[l]).find((k) => k.replace('+', '') === ch)) || '+' + ch;
    return fold('Ways of getting about', false, h('p', { className: 'w-note' }, 'The same steps, done their way. The first press sends them up and down the street so you can watch.'),
      h('div', { className: 'w-seg' }, ['walk', 'run'].map((w) => h('button', { type: 'button', className: way === w ? 'on' : '', onclick: () => { S.gait = w; pace(); show(); } }, nice(w)))),
      c.keys ? h('p', { className: 'w-note' }, 'This one is drawn from scratch, frame by frame. Edit it in the file.') : [
        pick('Steps like', c.like, FEET, (v) => { ed([file.fighter(S.who), 'anims', 'clips', way], { ...c, like: v }); pace(); show(); }),
        slider('Stride', c.stride ?? 1.4, [0.5, 3.6, 0.02], (v) => { set(['stride'], v); pace(); }, 'Metres covered by two steps: longer means slower feet'),
        GAIT.map(([label, l, ch, i, lo, hi, st]) => { const k = key(l, ch), was = (c[l] && c[l][k]) || []; return slider(label, was[i] || 0, [lo, hi, st], (v) => { const n = [0, 1, 2].map((q) => (q === i ? v : was[q] || 0)); if (c[l]) set([l, k], n); else set([l], { [k]: n }); was.splice(0, 3, ...n); c[l] = { ...(c[l] || {}), [k]: n }; pace(); }); })]);
  };
  TABS.looks = ['Fighters', () => {
    const d = get('fighter', S.who), f = file.fighter(S.who), L = d.look, B = L.build;
    const put = (p, v) => ed([f, ...p], v);
    // Tries on one of the gang, or a beating, in the ring and in the panels.
    const wear = () => cmd(S.kin || S.share < 1 ? { do: 'wear', who: S.who, kin: S.kin, share: S.share } : { do: 'wear' });
    // As they are by now: a page is not drawn again for every change on it.
    const gang = () => get('fighter', S.who).kin, steps = () => { const l = get('fighter', S.who).look.hurt; return l.length ? l : USUAL; };
    if (S.kin > d.kin.length) S.kin = 0;
    const hurt = steps(), K = S.kin > 0 && d.kin[S.kin - 1];
    const kin = (o) => put(['kin'], gang().map((k, i) => { if (i !== S.kin - 1) return k; const n = { ...k, ...o }; for (const x in n) if (n[x] === '') delete n[x]; return n; }));
    const own = (k, l) => pick(nice(k), K[k] || '', [{ id: '', name: 'as the rest' }, ...l.map((x) => ({ id: x, name: x }))], (v) => kin({ [k]: v }));
    wear();
    return [
      people(S.who, (id) => { S.who = id; S.ring = [id]; S.kin = 0; S.share = 1; start(); show(); }),
      box(null, word('Name', d.name, (v) => { put(['name'], v.toUpperCase()); show(); }), word('Known as', d.title, (v) => put(['title'], v.toUpperCase())), word('In a line', d.tag, (v) => put(['tag'], v.toUpperCase())), d.hero && word('Story', d.bio, (v) => put(['bio'], v), true), d.hero && h('div', { className: 'w-pair' }, pick('On the cover', d.cover || 'idle', N().clips, (v) => { put(['cover'], v); }), tap('See it', () => cmd({ do: 'goto', node: 'cover', heroes: [S.who] }))), h('div', { className: 'w-flips' }, flip('Can be picked by players', d.hero, (v) => { put(['hero'], v); show(); }))),
      box('Colours', h('div', { className: 'w-swatches' }, Object.entries(PAINT).map(([k, l]) => colour(l, L.palette[k], (v) => { put(['look', 'palette', k], v); clearTimeout(freshFaces.t); freshFaces.t = setTimeout(freshFaces, 250); })), d.hero && colour('Signature', d.color, (v) => put(['color'], v)))),
      box('Wardrobe', h('p', { className: 'w-note' }, 'A change here sculpts the body again, in the ring, in a second or two.'), Object.entries(WEAR).map(([k, l]) => pick(nice(k), L[k], l, (v) => put(['look', k], v))), chips('Face', L.face, FACE, (v) => put(['look', 'face'], v)), pick('Shadows on the face', L.blacks, BLACKS, (v) => put(['look', 'blacks'], v)), chips('Gear', L.gear, GEAR, (v) => put(['look', 'gear'], v)), pick('Printed on it', L.mark, MARKS, (v) => put(['look', 'mark'], v)),
        slider('Stands over the head', d.crest, [0, 0.6, 0.01], (v) => put(['crest'], v), 'Hair or a hat, in metres: portraits step back to have it in')),
      box('A beating', h('p', { className: 'w-note' }, 'What losing health does to the drawing. Pull the slider to see it, and it stays while this page is open.'), slider('Health left', S.share, [0, 1, 0.01], (v) => { S.share = v; wear(); }),
        hurt.map((s, i) => chips(`At ${Math.round(100 - 100 * (i + 1) / (hurt.length + 1))}%`, s, HURT, (v) => put(['look', 'hurt'], steps().map((x, j) => (j === i ? v : x)))))),
      !d.hero && box('The gang', h('p', { className: 'w-note' }, 'Others who turn up under this name. They take turns, and share all that is not written here.'),
        h('div', { className: 'w-seg' }, [d.name, ...d.kin.map((_, i) => `No. ${i + 2}`)].map((l, i) => h('button', { type: 'button', className: i === S.kin ? 'on' : '', onclick: () => { S.kin = i; wear(); show(); } }, l))),
        K && [own('hat', WEAR.hat), own('hair', WEAR.hair), own('blacks', BLACKS), chips('Face', K.face || L.face, FACE, (v) => kin({ face: v })), chips('Gear', K.gear || L.gear, GEAR, (v) => kin({ gear: v })), slider('Size', K.size ?? 1, [0.85, 1.12, 0.01], (v) => kin({ size: v })), slider('Bulk', K.bulk ?? 0, [-1, 3, 0.1], (v) => kin({ bulk: v })),
          Object.entries(STATURE).map(([k, r]) => slider(nice(k), (K.build || {})[k] ?? (k === 'belly' ? 0 : 1), [...r, 0.02], (v) => kin({ build: { ...gang()[S.kin - 1].build, [k]: v } }))),
          h('div', { className: 'w-swatches' }, ['skin', 'hair', 'beard', 'hat', 'legs', 'accent'].map((c) => colour(PAINT[c], (K.palette || {})[c] || L.palette[c], (v) => kin({ palette: { ...gang()[S.kin - 1].palette, [c]: v } }))))],
        h('div', { className: 'w-bar' }, tap('One more', () => { put(['kin'], [...gang(), { hat: 'cap' }]); S.kin = gang().length; show(); }), K && sure('Take them out', () => { put(['kin'], gang().filter((_, i) => i !== S.kin - 1)); S.kin = 0; show(); }))),
      fold('Body', true, Object.entries(BODY).map(([k, r]) => slider(nice(k), B[k], [...r, 0.02], (v) => put(['look', 'build', k], v)))),
      fold('Fights with', false, pick('Takes a blow like', (d.anims || {}).takes || '', [{ id: '', name: 'a brawler' }, ...[['boxer', 'a boxer: rolls with it'], ['ox', 'an ox: only the head hears of it'], ['reed', 'a reed: bends all the way'], ['staff', 'somebody armed: the weapon flies wide'], ['imp', 'an imp: leaves the floor'], ['diva', 'a diva: makes a scene'], ['lord', 'a lord: takes note of who did it']].map(([id, name]) => ({ id, name }))], (v) => put(['anims', 'takes'], v)), pick('Always in hand', d.wields || '', [{ id: '', name: 'nothing' }, ...N().items.filter((x) => x.kind === 'weapon').map((x) => ({ id: x.id, name: x.name }))], (v) => put(['wields'], v)), h('p', { className: 'w-note' }, 'How long it is, and the line it may be on, is under Feel, Weapons and things.')),
      fold('Numbers', true, Object.entries(STATS).map(([k, [l, ...r]]) => slider(l, d.stats[k], r, (v) => put(['stats', k], v))), h('div', { className: 'w-flips' }, flip('Can be grabbed', d.stats.grab, (v) => put(['stats', 'grab'], v)))),
      gait(d, put),
      !d.hero && fold('Temper', true, Object.entries(MIND).map(([k, [l, ...r]]) => slider(l, d.brain[k], r, (v) => put(['brain', k], v))), h('div', { className: 'w-flips' }, flip('Runs at you', d.brain.runs, (v) => put(['brain', 'runs'], v)), flip('Is a boss', d.brain.boss, (v) => put(['brain', 'boss'], v))),
        d.brain.last && word('Says when left alone', d.brain.last.join(' | '), (v) => put(['brain', 'last'], v.split('|').map((x) => x.trim()).filter(Boolean))),
        d.brain.boss && flip('Rides the belts', d.brain.rides, (v) => put(['brain', 'rides'], v), 'Stands with folded arms on whatever goes the right way'),
        d.brain.boss && flip('Fair', d.brain.fair, (v) => put(['brain', 'fair'], v), 'Holds off while you are in the air, or reeling from what others did'),
        d.brain.exit && box('How they go', pick('Animation', d.brain.exit.clip, [...new Set([...N().clips, ...Object.keys((d.anims && d.anims.clips) || {})])].sort(), (v) => put(['brain', 'exit', 'clip'], v)), slider('It takes', d.brain.exit.ticks, [30, 600, 5], (v) => put(['brain', 'exit', 'ticks'], v)), slider('Speaks at', d.brain.exit.say, [0, 600, 5], (v) => put(['brain', 'exit', 'say'], v)), slider('Gone at', d.brain.exit.gone, [10, 600, 5], (v) => put(['brain', 'exit', 'gone'], v)), pick('Leaves', d.brain.exit.leaves, ['', ...N().items.map((x) => ({ id: x.id, name: x.name }))], (v) => put(['brain', 'exit', 'leaves'], v))),
        d.brain.boss && word('When finished, the gang', d.brain.release, (v) => put(['brain', 'release'], v.toLowerCase().trim())),
        word('Spills when beaten', d.brain.sack.join(', '), (v) => put(['brain', 'sack'], v.split(',').map((x) => x.trim()).filter((x) => N().items.some((i) => (i.id || i) === x)))),
        d.brain.tactics.map((t, i) => box(`${nice(t.move)}`, slider('How often', t.weight, [0, 6, 0.1], (v) => put(['brain', 'tactics', i, 'weight'], v)), slider('From', t.min, [0, 300, 2], (v) => put(['brain', 'tactics', i, 'min'], v)), slider('Up to', t.max, [10, 400, 2], (v) => put(['brain', 'tactics', i, 'max'], v)), slider('Rest after', t.cool, [0, 300, 5], (v) => put(['brain', 'tactics', i, 'cool'], v)), d.brain.boss && [slider('While they have less than', t.below, [0, 1, 0.05], (v) => put(['brain', 'tactics', i, 'below'], v), 'A share of their health'), slider('And more than', t.above, [0, 1, 0.05], (v) => put(['brain', 'tactics', i, 'above'], v)), pick('With the lights', t.dark == null ? '' : String(t.dark), [{ id: '', name: 'on or off' }, { id: 'true', name: 'off' }, { id: 'false', name: 'on' }], (v) => put(['brain', 'tactics', i, 'dark'], v ? v === 'true' : null)), flip('Never twice running', t.trick, (v) => put(['brain', 'tactics', i, 'trick'], v))], d.brain.rides && slider('And this near a press', t.mouth, [0, 400, 5], (v) => put(['brain', 'tactics', i, 'mouth'], v), 'Whenever the belt they stand on has less than this to go. 0 for never')))),
      box('Somebody new', h('p', { className: 'w-note' }, `Starts as a copy of ${d.name}: same moves, own looks and numbers. They get a body of their own.`), namer(`New from ${d.name}`, 'Name them', (id, name) => {
        if (files[file.fighter(id)]) { say(`There is already a ${id}.`, true); return; }
        const t = `// Based on ${d.name}. Only what differs is written here.\n{\n  "base": "${S.who}",\n  "name": ${JSON.stringify(name)}, "title": "NEW IN TOWN", "order": ${20 + N().fighters.length},\n  "look": {"palette": {}}\n}\n`;
        if (commit({ [file.fighter(id)]: t })) { S.who = id; S.ring = [id]; show(); say(`${name} is being sculpted. They step in when they are ready.`); const w = setInterval(() => { if (!busy && !queue.length) { clearInterval(w); start(); show(); } }, 300); }
      }), !shipped[f] && sure(`Remove ${d.name}`, () => { const gone = S.who; const h = N().fighters.find((x) => x.hero && x.id !== gone).id; S.who = h; S.ring = [h]; start(); commit({ [file.fighter(gone)]: null }); show(); })),
    ];
  }];

  // ---- stages -------------------------------------------------------------------
  const ARGS = { cannery: { show: ['gate', 'tins', 'vats', 'hooks', 'office'], sign: 't' }, shop: { sign: 't', vert: 't', goods: ['', 'noodle', 'fish', 'arcade', 'flash'], shutter: 'b', neon: 'c' }, alley: { steam: 'b' }, warehouse: { sign: 't', number: 't' }, icehouse: { sign: 't', neon: 'c' }, tramcab: { sign: 't' }, boxcar: { sign: 't' }, hut: { sign: 't' }, tunnel: { grate: 'b', stash: 'b' }, ferry: { sign: 't' }, drape: { sign: 't', neon: 'c' }, bandstand: { sign: 't', band: 't', neon: 'c' }, bar: { sign: 't', neon: 'c' }, booth: { sign: 't' }, foyer: { sign: 't', neon: 'c' }, shaft: { kind: ['landing', 'window', 'works'], sign: 't' }, lens: { lit: 'b' } };
  const SKY = { sky: ['night', 'stormsky'], floor: ['asphalt', 'deck', 'flags', 'tiles', 'water', 'void'] };
  const Z = 1 / 3;
  let view = null;
  const strip = (s, f) => {
    const wide = Math.round(s.length * Z), top = 96, floor = Math.round(s.depth * Z) + 6;
    const m = h('div', { className: 'w-map', style: { width: wide + 'px', height: top + floor + 26 + 'px' } });
    const on = (k, i) => S.sel && S.sel[0] === k && S.sel[1] === i;
    const drag = (e, k, i, at, ax, ay) => {
      e.classList.toggle('on', !!on(k, i));
      e.addEventListener('pointerdown', (p) => {
        p.preventDefault(); p.stopPropagation(); e.setPointerCapture(p.pointerId);
        const x0 = p.clientX, y0 = p.clientY, o = clone(at); let moved = false;
        const move = (q) => { const dx = Math.round((q.clientX - x0) / Z), dy = Math.round((q.clientY - y0) / Z); if (!moved && Math.abs(dx) + Math.abs(dy) < 6) return; moved = true; at[ax] = Math.round(o[ax] + dx); if (ay) at[ay] = Math.round(Math.max(0, o[ay] + dy * (ay === 'y' ? -1 : 1))); e.style.transform = `translate(${(at[ax] - o[ax]) * Z}px,${ay ? (at[ay] - o[ay]) * Z * (ay === 'y' ? -1 : 1) : 0}px)`; };
        const done = () => { e.removeEventListener('pointermove', move); e.removeEventListener('pointerup', done); S.sel = [k, i]; if (moved) { let t = Doc.set(files[f], [k, i, ax], at[ax], s); if (ay) t = Doc.set(t, [k, i, ay], at[ay], s); commit({ [f]: t }); } show(); };
        e.addEventListener('pointermove', move); e.addEventListener('pointerup', done);
      });
      m.append(e);
    };
    const views = [];
    wall = () => { const { wide } = cmd({ do: 'wall', stage: S.stage }), k = canvas.width / (wide * 80); if (wide) for (const [c, x, w] of views) copy(c, w * Z, top, x * k, canvas.height - (top / Z) * k, w * k, (top / Z) * k); };
    later();
    for (const k of ['wall', 'front']) s[k].forEach((p, i) => {
      const c = h('canvas', { className: 'w-piece ' + k, title: p.kit }), w = Math.max(1, p.w);
      if (k === 'wall') views.push([c, p.x, w]);
      Object.assign(c.style, { left: p.x * Z + 'px', width: w * Z + 'px', height: (k === 'front' ? 24 : top) + 'px', top: (k === 'front' ? top + floor - 24 : 0) + 'px' });
      drag(c, k, i, p, 'x');
    });
    s.hazards.forEach((p, i) => drag(h('div', { className: 'w-haz', title: p.kind, style: { left: (p.x - p.w / 2) * Z + 'px', width: p.w * Z + 'px', top: top + (p.z - p.d / 2) * Z + 'px', height: p.d * Z + 'px' } }), 'hazards', i, p, 'x', 'z'));
    s.lamps.forEach((p, i) => drag(h('div', { className: 'w-lamp', title: 'lamp', style: { left: p.x * Z - 6 + 'px', top: top - p.y * Z - 6 + 'px', background: p.color } }), 'lamps', i, p, 'x', 'y'));
    s.props.forEach((p, i) => drag(h('div', { className: 'w-prop', title: p.item + (p.holds ? `, holding ${p.holds}` : ''), style: { left: p.x * Z - 6 + 'px', top: top + p.z * Z - 11 + 'px' } }, p.item[0].toUpperCase()), 'props', i, p, 'x', 'z'));
    s.encounters.forEach((p, i) => drag(h('div', { className: 'w-fight' + (p.boss ? ' boss' : ''), style: { left: p.x * Z + 'px', width: 640 * Z - 3 + 'px', top: top + floor + 4 + 'px' } }, p.boss ? 'Boss' : `Fight ${i + 1}`), 'encounters', i, p, 'x'));
    view = h('div', { className: 'w-view', style: { width: 640 * Z + 'px', height: top + floor + 'px' } });
    m.append(view);
    const sc = h('div', { className: 'w-scroll' }, m);
    sc.addEventListener('scroll', () => { S.scroll = sc.scrollLeft; });
    requestAnimationFrame(() => { sc.scrollLeft = S.scroll ?? Math.max(0, (st.cam || 0) * Z - 60); });
    return sc;
  };
  const inspect = (s, f) => {
    if (!S.sel) return h('p', { className: 'w-note' }, 'Drag anything on the strip to move it. Click it to change it.');
    const [k, i] = S.sel, it = s[k] && s[k][i];
    if (!it) { S.sel = null; return null; }
    const put = (p, v, re) => { if (ed([f, k, i, ...[].concat(p)], v) && re) show(); };
    const foot = h('div', { className: 'w-bar' }, tap('Go there', () => { S.from = Math.max(0, Math.min(s.length - 640, it.x - (k === 'encounters' ? 90 : 320))); cmd({ do: 'warp', x: S.from }); }), tap('Copy', () => { ed([f, k, s[k].length], { ...Doc.lean(it), x: it.x + (it.w || 40) }); S.sel = [k, s[k].length]; show(); }), tap('Remove', () => { cut([f, k, i]); S.sel = null; show(); }));
    if (k === 'wall' || k === 'front') return box(nice(it.kit), pick('Piece', it.kit, N().kits, (v) => put('kit', v, 1)), slider('Width', it.w, [40, 900, 5], (v) => { clearTimeout(put.t); put.t = setTimeout(() => put('w', v, 1), 200); }),
      Object.entries(ARGS[it.kit] || {}).map(([a, t]) => (t === 't' ? word(nice(a), it[a], (v) => put(a, v.toUpperCase(), 1)) : t === 'b' ? flip(nice(a), it[a], (v) => put(a, v, 1)) : t === 'c' ? null : pick(nice(a), it[a] || '', t, (v) => put(a, v, 1)))),
      h('div', { className: 'w-swatches' }, colour('Paint', it.color, (v) => put('color', v)), (ARGS[it.kit] || {}).neon && colour('Neon', it.neon, (v) => put('neon', v)), Array.isArray(it.awning) && it.awning.map((c, j) => colour(`Awning ${j + 1}`, c, (v) => { clearTimeout(put.t); put.t = setTimeout(() => put(['awning', j], v), 250); }))), foot);
    if (k === 'lamps') return box('Lamp', h('div', { className: 'w-swatches' }, colour('Light', it.color, (v) => put('color', v))), slider('Reach', it.r, [30, 500, 5], (v) => put('r', v)), slider('Power', it.power, [0, 3, 0.05], (v) => put('power', v)), slider('Out from wall', it.z, [-20, 120, 1], (v) => put('z', v)), pick('Manner', it.mode, ['steady', 'buzz', 'flame', 'ember', 'pulse'], (v) => put('mode', v)), flip('Lampshade', it.cone, (v) => put('cone', v)), foot);
    const things = N().items, kinds = (...a) => ['', ...things.filter((x) => a.includes(x.kind)).map((x) => x.id)];
    if (k === 'props') return box(nice(it.item), pick('Thing', it.item, things.filter((x) => x.kind !== 'shot'), (v) => put('item', v, 1)), pick('Holds', it.holds || '', kinds('weapon', 'food', 'cash'), (v) => put('holds', v, 1)), foot);
    if (k === 'hazards') return box('Hazard', pick('Kind', it.kind, ['shock', 'steam', 'wave', 'wire', 'glare', 'belt', 'press'], (v) => { if (v === 'press' && !it.makes) put('makes', 'tin'); if (v === 'belt' && !it.speed) put('speed', 1); put('kind', v, 1); }), ['belt', 'press'].includes(it.kind) && slider(it.kind === 'belt' ? 'Speed and way' : 'Sends them out', it.speed, it.kind === 'belt' ? [-3, 3, 0.05] : [-1, 1, 2], (v) => put('speed', v)), it.kind === 'press' && pick('Makes them into', it.makes, things.filter((x) => x.kind === 'weapon'), (v) => put('makes', v)), [['w', 'Width', 10, 600, 5], ['d', 'Depth', 5, 120, 5], ['every', 'Every (frames)', 30, 600, 10], ['on', 'Stays on', 5, 300, 5], ['dmg', 'Damage', 0, 40, 1]].filter(([a]) => it.kind === 'glare' ? a === 'every' || a === 'on' : it.kind !== 'belt' || a === 'w' || a === 'd').map(([a, l, ...r]) => slider(it.kind === 'glare' ? { every: 'Comes round (frames)', on: 'Blinds for' }[a] : l, it[a], r, (v) => put(a, v))),
      word('Sleeps until the cue', it.when, (v) => put('when', v.toLowerCase().trim())), it.when && tap('Wake it now', () => cmd({ do: 'cue', cue: it.when })),
      it.kind === 'press' && [slider('Rail to the other end', it.rail, [-600, 600, 4], (v) => put('rail', v), 'Where it goes when the belts are turned round, from where it stands. 0 if it stays'), flip('Does not wait for its time', it.keen, (v) => put('keen', v), 'If one of the gang lies under it'), h('div', { className: 'w-bar wrap' }, tap('Feed it somebody', () => cmd({ do: 'feed' }), 'go'))],
      ['belt', 'press'].includes(it.kind) && h('div', { className: 'w-bar wrap' }, [['Turn the belts', 'turn'], ['Jolt', 'jolt'], ['Stop', 'stop'], ['Go', 'go'], ['Faster', 'x1.5'], ['As built', '1']].map(([l, c]) => tap(l, () => cmd({ do: 'cue', cue: `belts:${c}` })))), foot);
    const talks = [{ id: '', name: 'nothing' }, ...N().talks];
    return box(it.boss ? 'Boss fight' : `Fight ${i + 1}`,
      it.waves.map((w, wi) => h('div', { className: 'w-wave' }, h('span', { className: 'w-l' }, `Wave ${wi + 1}`), w.map((e, ei) => h('button', { type: 'button', className: S.sel[2] === wi && S.sel[3] === ei ? 'on' : '', title: F(e.who) ? F(e.who).name : e.who, onclick: () => { S.sel = [k, i, wi, ei]; show(); } }, face(e.who, e.tint))),
        h('select', { 'aria-label': 'Add to this wave', onchange: (e) => { put(['waves', wi, w.length], { who: e.target.value, from: w.length % 2 ? 'left' : 'right', delay: w.length * 12 }, 0); S.sel = [k, i, wi, w.length]; show(); } }, h('option', { value: '' }, '+'), N().fighters.map((x) => h('option', { value: x.id }, x.name))))),
      (() => { const [, , wi, ei] = S.sel, e = it.waves[wi] && it.waves[wi][ei]; if (!e) return h('p', { className: 'w-note' }, 'Click a face to change them, or + to add one.'); const p = (a) => ['waves', wi, ei, a]; const tints = (F(e.who) || { tints: [] }).tints;
        return box(F(e.who).name, pick('Who', e.who, N().fighters, (v) => put(p('who'), v, 1)), tints.length > 0 && pick('Colours', e.tint, [{ id: '', name: 'usual' }, ...tints], (v) => put(p('tint'), v, 1)), get('fighter', e.who).kin.length > 0 && pick('Which of them', String(e.kin), [{ id: '-1', name: 'whoever is next' }, ...[0, ...get('fighter', e.who).kin.keys()].map((_, i) => ({ id: String(i), name: `No. ${i + 1}` }))], (v) => put(p('kin'), +v, 1)), pick('Arrives', e.from, [{ id: 'left', name: 'from the left' }, { id: 'right', name: 'from the right' }, { id: 'drop', name: 'from above' }, { id: 'door', name: 'out of a door' }, { id: 'sea', name: 'out of the sea' }, { id: 'tin', name: 'in a tin, on a belt' }, { id: 'wait', name: 'already there' }], (v) => put(p('from'), v, 1)), ['drop', 'door', 'sea', 'wait'].includes(e.from) && slider('Where', e.x, [0, 640, 5], (v) => put(p('x'), v)), slider('After', e.delay, [0, 300, 5], (v) => put(p('delay'), v)), slider('Health', e.hp, [0.2, 4, 0.05], (v) => put(p('hp'), v)), pick('Carries', e.item || '', kinds('weapon'), (v) => put(p('item'), v)), tap('Take them out', () => { cut([f, k, i, 'waves', wi, ei]); S.sel = [k, i]; show(); })); })(),
      h('div', { className: 'w-bar' }, tap('Add a wave', () => { put(['waves', it.waves.length], [{ who: S.dummy, from: 'right' }], 1); }), it.waves.length > 1 && tap('Drop last wave', () => { cut([f, k, i, 'waves', it.waves.length - 1]); show(); })),
      slider('Next wave when', it.overlap, [0, 6, 1], (v) => put('overlap', v), 'The next wave comes when this many are left standing'), pick('Talk before', it.before, talks, (v) => put('before', v)), pick('Talk after', it.after, talks, (v) => put('after', v)), flip('This is the boss', it.boss, (v) => put('boss', v, 1)), flip('Somebody too tall for the page', !!it.lens, (on) => put('lens', on ? [1, 0.2] : null, 1)), it.lens && [slider('Camera no nearer than', it.lens[0], [0.6, 1.4, 0.01], (v) => put(['lens', 0], v), '1 is the usual street, less is further off'), slider('And higher by', it.lens[1], [-0.3, 0.8, 0.02], (v) => put(['lens', 1], v), 'Metres')], slider('Quiet before it', it.wait, [0, 600, 10], (v) => put('wait', v)), s.brink[1] > s.brink[0] && flip('The floor is whole here', it.whole, (v) => put('whole', v, 1)),
      it.waves.flat().length > 1 && flip('The first two are tied together', !!it.tie, (v) => put('tie', v ? { name: 'TWO OF THEM', title: 'ON ONE LINE' } : null, 1)),
      it.tie && box('The line between them', word('Called', it.tie.name, (v) => put(['tie', 'name'], v)), word('Under that', it.tie.title, (v) => put(['tie', 'title'], v)), colour('Line', it.tie.color, (v) => put(['tie', 'color'], v)),
        slider('Length', it.tie.len, [90, 320, 5], (v) => put(['tie', 'len'], v)), slider('Hurts', it.tie.dmg, [0, 40, 1], (v) => put(['tie', 'dmg'], v)),
        slider('Run with it every', it.tie.every, [0, 1200, 20], (v) => put(['tie', 'every'], v), 'Ticks between one run down the street with it and the next; 0 is never'), slider('How fast', it.tie.speed, [2, 10, 0.1], (v) => put(['tie', 'speed'], v))),
      h('div', { className: 'w-bar' }, tap('Fight it now', () => { S.from = Math.max(0, it.x - 60); start(); if (s.encounters.some((e, j) => j < i && e.x >= it.x)) cmd({ do: 'stage', stage: S.stage, heroes: S.ring.filter(Boolean), fight: i }); }, 'go')), foot);
  };
  TABS.stage = ['Stages', () => {
    const s = get('stage', S.stage), f = file.stage(S.stage), M = s.mood, mood = (k, v) => ed([f, 'mood', ...[].concat(k)], v), mid = () => Math.round((st.cam || 0) + 320);
    const add = (k, v) => { ed([f, k, s[k].length], v); S.sel = [k, s[k].length]; show(); };
    return [
      pick('Stage', S.stage, N().stages, (v) => { S.stage = v; S.sel = null; S.from = 0; S.scroll = 0; start(); show(); }),
      strip(s, f),
      h('div', { className: 'w-bar wrap' }, tap('+ Scenery', () => add('wall', { kit: 'shop', x: mid() - 120, w: 240, color: '#6a5a4e', sign: 'NEW', neon: '#3fe0c8' })), tap('+ Lamp', () => add('lamps', { x: mid(), y: 126, z: 0, color: '#ffc27a', r: 200, power: 1, mode: 'steady' })), tap('+ Thing', () => add('props', { item: 'crate', x: mid(), z: 12, holds: 'apple' })), tap('+ Hazard', () => add('hazards', { kind: 'steam', x: mid(), z: 60, w: 60, d: 50, every: 200, on: 60, dmg: 8 })), tap('+ Fight', () => { add('encounters', { x: mid() - 320, waves: [[{ who: S.dummy, from: 'right' }, { who: S.dummy, from: 'left', delay: 20 }]], overlap: 1 }); })),
      inspect(s, f),
      s.reef && box('Ships', h('p', { className: 'w-note' }, 'What comes through the wall when somebody with a lamp waves, and where it can.'),
        slider('How wide', s.reef.w, [40, 300, 2], (v) => ed([f, 'reef', 'w'], v)), slider('Warning', s.reef.tell, [60, 300, 2], (v) => ed([f, 'reef', 'tell'], v), 'Frames between the horn and the wall'), slider('Lies there for', s.reef.stay, [10, 300, 2], (v) => ed([f, 'reef', 'stay'], v)),
        slider('Costs you', s.reef.dmg, [0, 100, 1], (v) => ed([f, 'reef', 'dmg'], v)), slider('Costs a boss', s.reef.boss, [0, 0.6, 0.01], (v) => ed([f, 'reef', 'boss'], v), 'A share of all their health'),
        s.reef.berths.map((x, i) => slider(`Place ${i + 1}`, x, [0, s.length, 4], (v) => ed([f, 'reef', 'berths', i], v))),
        word('Called', s.reef.names.join(', '), (v) => ed([f, 'reef', 'names'], v.toUpperCase().split(',').map((x) => x.trim()).filter(Boolean))),
        h('div', { className: 'w-bar wrap' }, tap('Call one in', () => cmd({ do: 'cue', cue: 'ship:call' }), 'go'), tap('Lights out', () => cmd({ do: 'cue', cue: 'dark' })), tap('Lights on', () => cmd({ do: 'cue', cue: 'light' })))),
      s.brake && box('Brakes', h('p', { className: 'w-note' }, 'It is a train. When it brakes, whoever has both feet on the deck goes flying, and whoever is in the air does not.'),
        slider('Every (frames)', s.brake.every, [0, 2000, 20], (v) => ed([f, 'brake', 'every'], v), '0: only when somebody pulls the cord'), slider('Warning', s.brake.tell, [30, 160, 2], (v) => ed([f, 'brake', 'tell'], v)), slider('Stands still for', s.brake.halt, [0, 240, 2], (v) => ed([f, 'brake', 'halt'], v)),
        slider('Throws them', s.brake.push, [-9, 9, 0.2], (v) => ed([f, 'brake', 'push'], v), 'Below 0: to the left'), slider('Costs', s.brake.dmg, [0, 40, 1], (v) => ed([f, 'brake', 'dmg'], v)),
        word('Shouted', s.brake.call, (v) => ed([f, 'brake', 'call'], v.toUpperCase())), word('When it works', s.brake.thrown, (v) => ed([f, 'brake', 'thrown'], v.toUpperCase())),
        h('div', { className: 'w-bar' }, tap('Pull the cord', () => cmd({ do: 'cue', cue: 'brake' }), 'go'))),
      s.hoists && s.hoists.length > 0 && box('Over their heads', h('p', { className: 'w-note' }, 'A load on a crane. Hit the winch, or throw somebody into it, and it comes down on whoever is under it.'),
        ...s.hoists.flatMap((q, i) => [h('p', { className: 'w-note' }, 'Load ' + (i + 1)),
          slider('Where', q.x, [0, s.length, 5], (v) => ed([f, 'hoists', i, 'x'], v)), slider('Winch', q.winch[0], [0, s.length, 5], (v) => ed([f, 'hoists', i, 'winch', 0], v)),
          slider('Swings', q.swing, [0, 200, 2], (v) => ed([f, 'hoists', i, 'swing'], v)), slider('There and back (frames)', q.beat, [60, 600, 5], (v) => ed([f, 'hoists', i, 'beat'], v)),
          slider('Reach', q.r, [20, 160, 2], (v) => ed([f, 'hoists', i, 'r'], v)), slider('Costs', q.dmg, [0, 120, 1], (v) => ed([f, 'hoists', i, 'dmg'], v)),
          slider('Slippery for', q.slick, [0, 1200, 20], (v) => ed([f, 'hoists', i, 'slick'], v)), slider('Another one after', q.again, [0, 2000, 20], (v) => ed([f, 'hoists', i, 'again'], v), '0: never')]),
        h('div', { className: 'w-bar' }, tap('Let them go', () => cmd({ do: 'cue', cue: 'hoist' }), 'go'))),
      s.sling && box('The ropes', h('p', { className: 'w-note' }, 'The deck hangs. Down it goes where people stand, and whoever lies there slides.'),
        slider('Leans', s.sling.most, [0, 14, 0.5], (v) => ed([f, 'sling', 'most'], v), 'Degrees at the most'), slider('What a person weighs', s.sling.weigh, [0, 0.5, 0.01], (v) => ed([f, 'sling', 'weigh'], v)), slider('Slippery', s.sling.slide, [0, 8, 0.1], (v) => ed([f, 'sling', 'slide'], v)),
        slider('Warning', s.sling.tell, [20, 200, 2], (v) => ed([f, 'sling', 'tell'], v)), slider('Hurts', s.sling.dmg, [0, 40, 1], (v) => ed([f, 'sling', 'dmg'], v)),
        word('Shouted', s.sling.call, (v) => ed([f, 'sling', 'call'], v.toUpperCase())), word('Goes', s.sling.gone, (v) => ed([f, 'sling', 'gone'], v.toUpperCase())),
        h('div', { className: 'w-bar' }, tap('Cut a rope', () => cmd({ do: 'cue', cue: 'snap' }), 'go'))),
      s.sluice && box('The sluice', h('p', { className: 'w-note' }, 'The sea is on the other side of a gate. What lies on the ground goes where the water goes, and the water brings kegs.'),
        slider('Every (frames)', s.sluice.every, [0, 2000, 20], (v) => ed([f, 'sluice', 'every'], v), '0: only on the cue'), flip('Against a boss too', s.sluice.bosses, (v) => ed([f, 'sluice', 'bosses'], v)), slider('Warning', s.sluice.tell, [30, 200, 2], (v) => ed([f, 'sluice', 'tell'], v)), slider('Runs for', s.sluice.run, [40, 1200, 10], (v) => ed([f, 'sluice', 'run'], v)),
        slider('Pulls', s.sluice.pull, [-3, 3, 0.05], (v) => ed([f, 'sluice', 'pull'], v), 'Below 0: to the left'), slider('How deep', s.sluice.deep, [0.06, 0.8, 0.01], (v) => ed([f, 'sluice', 'deep'], v), 'Metres'), slider('Kegs', s.sluice.kegs, [0, 16, 1], (v) => ed([f, 'sluice', 'kegs'], v)),
        word('Shouted', s.sluice.call, (v) => ed([f, 'sluice', 'call'], v.toUpperCase())), word('Two with one keg', s.sluice.bowled, (v) => ed([f, 'sluice', 'bowled'], v.toUpperCase())),
        h('div', { className: 'w-bar' }, tap('Open the gate', () => cmd({ do: 'cue', cue: 'sluice' }), 'go'))),
      s.house && box('The house', h('p', { className: 'w-note' }, 'While the lights are out, whoever stands in the spot for long enough has bottles thrown at them. Whichever side they are on.'),
        slider('Patience', s.house.patience, [20, 400, 5], (v) => ed([f, 'house', 'patience'], v)), slider('How wide the light is', s.house.wide, [80, 480, 5], (v) => ed([f, 'house', 'wide'], v)), slider('How quick', s.house.quick, [0.1, 4, 0.1], (v) => ed([f, 'house', 'quick'], v)),
        slider('Bottles', s.house.throws, [1, 12, 1], (v) => ed([f, 'house', 'throws'], v)), slider('One costs', s.house.dmg, [0, 40, 1], (v) => ed([f, 'house', 'dmg'], v)), slider('The gang is dizzy for', s.house.daze, [0, 240, 5], (v) => ed([f, 'house', 'daze'], v)),
        word('They shout', s.house.call, (v) => ed([f, 'house', 'call'], v.toUpperCase())), word('When it hits the star', s.house.thrown, (v) => ed([f, 'house', 'thrown'], v.toUpperCase())),
        h('div', { className: 'w-bar wrap' }, tap('Lights out', () => cmd({ do: 'cue', cue: 'dark' }), 'go'), tap('Lights on', () => cmd({ do: 'cue', cue: 'light' })))),
      s.bonus && box('Bonus round', h('p', { className: 'w-note' }, 'No fights: something big to break, and a clock.'),
        slider('Seconds', s.bonus.seconds, [5, 90, 1], (v) => ed([f, 'bonus', 'seconds'], v)),
        slider('Points', s.bonus.score, [0, 50000, 500], (v) => ed([f, 'bonus', 'score'], v)), slider('Each second left', s.bonus.spare, [0, 5000, 50], (v) => ed([f, 'bonus', 'spare'], v)),
        word('The call', s.bonus.call, (v) => ed([f, 'bonus', 'call'], v.toUpperCase())),
        s.props.map((q) => q.item).filter((q, i, all) => all.indexOf(q) === i).map((q) => [q, get('items')[q]]).filter(([, d]) => d && d.half && d.half[0] > 0).map(([q, d]) => slider('Toughness', d.hp, [50, 3000, 10], (v) => ed(['items.jsonc', q, 'hp'], v)))),
      box('Inks', h('p', { className: 'w-note' }, 'Scenery is printed in five colours. People keep their own.'), h('div', { className: 'w-swatches' }, ['Ink', 'Cool wash', 'Warm wash', 'Paper', 'Spot colour'].map((l, i) => colour(l, M.page[i] || M.key, (v) => { const p = [0, 1, 2, 3, 4].map((k) => M.page[k] || ['#0c0b12', M.ambient, M.key, '#f0e6d2', M.rim][k]); p[i] = v; mood('page', p); }))), flip('Ink and paper only', s.stark, (v) => ed([f, 'stark'], v), 'Two tones, and only the hot colours kept')),
      box('Other inks', h('p', { className: 'w-note' }, 'A fight can print the street again in other colours. Give its start the cue page: and the name.'),
        Object.entries(M.pages || {}).map(([n, p]) => h('div', null, h('div', { className: 'w-swatches' }, p.map((c, i) => colour([n, 'Cool', 'Warm', 'Paper', 'Spot'][i], c, (v) => mood(['pages', n, i], v)))),
          h('div', { className: 'w-bar' }, tap('Turn the page', () => cmd({ do: 'cue', cue: 'page:' + n })), tap('Turn it back', () => cmd({ do: 'cue', cue: 'page:' })), sure('Remove', () => { const q = { ...M.pages }; delete q[n]; mood('pages', q); show(); })))),
        h('div', { className: 'w-bar' }, tap('Lights out', () => cmd({ do: 'cue', cue: 'dark' })), tap('Tunnel', () => cmd({ do: 'cue', cue: 'tunnel' })), tap('Lights on', () => cmd({ do: 'cue', cue: 'light' }))),
        namer('New inks', 'Name them', (id) => { mood('pages', { ...M.pages, [id]: [...(M.page.length === 5 ? M.page : ['#0c0b12', '#5a6276', '#b8783c', '#f0e6d2', '#ff3f7c'])] }); show(); })),
      box('Weather and light', h('div', { className: 'w-swatches' }, colour('Key light', M.key, (v) => mood('key', v)), colour('Shade', M.ambient, (v) => mood('ambient', v)), colour('Edge light', M.rim, (v) => mood('rim', v)), colour('Haze', M.haze, (v) => mood('haze', v)), M.sky.map((c, i) => colour(['Sky top', 'Sky', 'Sky low', 'Horizon'][i] || 'Sky', c, (v) => mood(['sky', i], v)))),
        [['rain', 'Rain', 0, 2], ['wind', 'Wind', -1, 1.5], ['wet', 'Wet floor', 0, 1], ['haze_amount', 'Haze', 0, 1.5], ['saturation', 'Colour', 0, 1.8], ['contrast', 'Contrast', 0.6, 1.6], ['drift', 'Rolling by', 0, 8], ['slab', 'Light behind a fight', 0, 1]].map(([k, l, a, b]) => slider(l, M[k], [a, b, 0.05], (v) => mood(k, v))), flip('Thunderstorm', M.storm, (v) => mood('storm', v))),
      box('The edge and the lift', flip('The floor has an end', s.brink[1] > s.brink[0], (v) => { ed([f, 'brink'], v ? [86, s.length - 86] : [0, 0]); start(); show(); }, 'Whoever is knocked past it is gone'),
        s.brink[1] > s.brink[0] && [['Left end', 0, 0, 300], ['Right end', 1, s.length - 300, s.length]].map(([l, i, a, b]) => slider(l, s.brink[i], [a, b, 2], (v) => ed([f, 'brink', i], v))),
        s.lift[1] > 0 && [slider('Lift speed', s.lift[0], [0, 6, 0.1], (v) => ed([f, 'lift', 0], v)), h('div', { className: 'w-bar' }, tap('Going up', () => cmd({ do: 'cue', cue: 'rise' })), tap('To the top', () => cmd({ do: 'cue', cue: 'top' })), tap('Light the lamp', () => cmd({ do: 'cue', cue: 'lens' })))]),
      fold('The stage', false, word('Name', s.name, (v) => ed([f, 'name'], v.toUpperCase())), word('Place', s.place, (v) => ed([f, 'place'], v.toUpperCase())), word('Clock', s.clock, (v) => ed([f, 'clock'], v.toUpperCase())), slider('Length', s.length, [640, 6000, 20], (v) => { clearTimeout(S.lt); S.lt = setTimeout(() => { ed([f, 'length'], v); show(); }, 250); }), pick('Floor', s.floor.kit, SKY.floor, (v) => ed([f, 'floor', 'kit'], v)), pick('Light behind a fight', M.light || '', [{ id: '', name: 'a street lamp' }, { id: 'blinds', name: 'a window with blinds' }, { id: 'door', name: 'an open door' }, { id: 'arch', name: 'a vault' }, { id: 'headlamps', name: 'headlamps' }, { id: 'beam', name: 'a beam, slantwise' }, { id: 'spot', name: 'a follow spot' }], (v) => ed([f, 'mood', 'light'], v)), pick('Shadow across it', s.floor.shadow || '', [{ id: '', name: 'none' }, { id: 'window', name: 'a window' }, { id: 'crane', name: 'a crane' }, { id: 'rigging', name: 'a mast and its ropes' }, { id: 'pillars', name: 'pillars' }], (v) => ed([f, 'floor', 'shadow'], v)), pick('Sky', s.sky.kit, SKY.sky, (v) => ed([f, 'sky', 'kit'], v)), pick('Music', s.music, N().songs, (v) => ed([f, 'music'], v)), pick('Boss music', s.boss_music, N().songs, (v) => ed([f, 'boss_music'], v))),
      box('Somewhere new', h('p', { className: 'w-note' }, `Starts as a copy of ${s.name}. Add it to the story in the Story tab.`), namer('New stage', 'Name the place', (id, name) => { if (files[file.stage(id)]) { say(`There is already a ${id}.`, true); return; } if (commit({ [file.stage(id)]: Doc.set(files[f], ['name'], name) })) { S.stage = id; S.sel = null; start(); show(); } }), !shipped[f] && sure('Remove this stage', () => { const g = f; S.stage = N().first; start(); commit({ [g]: null }); show(); })),
    ];
  }];

  // ---- story ----------------------------------------------------------------------
  // Fights nobody wrote: how fast they get worse, and what they are made of.
  const longNight = () => {
    const f = 'night.jsonc', q = get('night'), n = N(), at = (...k) => [f, ...k], put = (k, v) => ed(at(...[].concat(k)), v);
    const words = (l, k, v) => word(l, v.join(', '), (t) => put(k, t.split(',').map((x) => x.trim()).filter(Boolean)));
    const fights = Math.floor((q.to - q.from) / Math.max(1, q.step)) + 1; S.fight = Math.min(S.fight, fights);
    return box(nice(q.name.toLowerCase()), h('p', { className: 'w-note' }, 'Every fight of it is made up from what is here, and the same night can be played again by its number.'),
      h('div', { className: 'w-pair' }, slider('Night', S.night, [1, 99, 1], (v) => { S.night = v; }), slider('Fight', S.fight, [1, fights, 1], (v) => { S.fight = v; })),
      h('div', { className: 'w-bar' }, tap('Play it from there', () => cmd({ do: 'goto', node: 'night', seed: S.night, n: S.fight - 1 }), 'go')),
      word('Under its name', q.line, (v) => put('line', v)), word('When it is lost', q.lost, (v) => put('lost', v)), word('When it gets light', q.won, (v) => put('won', v)),
      slider('First gang may cost', q.purse, [1, 20, .25], (v) => put('purse', v)), slider('More with each fight', q.grow, [0, 3, .05], (v) => put('grow', v)),
      slider('At once, first', q.crowd[0], [1, 8, 1], (v) => put(['crowd', 0], v)), slider('At once, last', q.crowd[1], [1, 8, 1], (v) => put(['crowd', 1], v)), slider('Tougher with each', q.harder, [0, .2, .005], (v) => put('harder', v)),
      slider('Health back after each', q.rest, [0, 1, .01], (v) => put('rest', v)), slider('Health back on the hour', q.supper, [0, 1, .05], (v) => put('supper', v)), slider('Lives', q.lives, [1, 9, 1], (v) => put('lives', v)), slider('Lives on the hour', q.spare, [0, 3, 1], (v) => put('spare', v)),
      slider('A trick every', q.trick, [1, 12, 1], (v) => put('trick', v)), slider('How often a twist', q.odds, [0, 1, .05], (v) => put('odds', v)), slider('Minutes a fight', q.step, [5, 60, 5], (v) => { put('step', v); show(); }),
      fold('Who comes', false, q.gang.map((g, i) => h('div', { className: 'w-panel' }, h('div', { className: 'w-pair' }, pick('', g.who, n.fighters.filter((x) => !x.hero), (v) => { ed(at('gang', i), { ...g, who: v, tints: [] }); show(); }), tap('Remove', () => { cut(at('gang', i)); show(); })),
        slider('Costs', g.cost, [.25, 12, .05], (v) => put(['gang', i, 'cost'], v)), slider('How often', g.weight, [0, 8, .1], (v) => put(['gang', i, 'weight'], v)), slider('From fight', g.from, [0, fights, 1], (v) => put(['gang', i, 'from'], v)), words('May carry', ['gang', i, 'items'], g.items.filter(Boolean)))),
        tap('Add somebody', () => { ed(at('gang', q.gang.length), { who: S.dummy, cost: 2 }); show(); })),
      fold('Who comes on the hour', false, h('p', { className: 'w-note' }, 'One of these, by chance. A + brings two together.'), q.hours.map((l, i) => words(`${i + 1} o\u2019clock`, ['hours', i], l))),
      fold('Twists', false, q.twists.map((t, i) => h('div', { className: 'w-panel' }, h('div', { className: 'w-pair' }, word('', t.name, (v) => put(['twists', i, 'name'], v.toUpperCase())), tap('Remove', () => { cut(at('twists', i)); show(); })),
        slider('How often', t.weight, [0, 5, .1], (v) => put(['twists', i, 'weight'], v)), slider('From fight', t.from, [0, fights, 1], (v) => put(['twists', i, 'from'], v)), slider('Gang costs times', t.purse, [.5, 3, .05], (v) => put(['twists', i, 'purse'], v)),
        words('Only', ['twists', i, 'only'], t.only), words('Carrying', ['twists', i, 'items'], t.items), words('Standing about', ['twists', i, 'props'], t.props), flip('Ink and paper', t.stark, (v) => put(['twists', i, 'stark'], v)), slider('Rain', t.rain, [0, 1, .05], (v) => put(['twists', i, 'rain'], v)))),
        tap('Add a twist', () => { ed(at('twists', q.twists.length), { name: 'NO MERCY', purse: 1.5 }); show(); })));
  };

  TABS.story = ['Story', () => {
    const f = 'story.jsonc', s = get('story'), n = N(), to = [{ id: '', name: 'the end' }, ...s.nodes.map((x) => ({ id: x.id, name: `${nice(x.kind)}: ${x.id}` }))];
    const moods = ['calm', 'angry', 'hurt', 'laugh', 'smug', 'shock', 'sad', 'grim'];
    if (!s.scenes[S.talk]) S.talk = Object.keys(s.scenes)[0] || '';
    const fresh = (kind) => { let i = 1; while (s.nodes.some((x) => x.id === `${kind}${i}`)) i++; return `${kind}${i}`; };
    const heroes = n.fighters.filter((x) => x.hero);
    // A panel can be laid on the page, and its camera aimed, by hand.
    const panelBox = (x, q, j, p) => {
      const at = (k) => p('panels', j, k), look = () => cmd({ do: 'goto', node: x.id, panel: j });
      let wait = 0; const put = (path, v) => { ed(path, v); clearTimeout(wait); wait = setTimeout(look, 180); };
      const nums = (k, names, [lo, hi, st]) => names.map((l, i) => slider(l, q[k][i], Array.isArray(lo) ? lo[i] : [lo, hi, st], (v) => { q[k][i] = v; put(at(k), [...q[k]]); }));
      return fold(`Picture ${j + 1} of ${x.id}: on the page`, false,
        h('div', { className: 'w-bar' }, tap('Show it', look, 'go'), j > 0 && flip('Starts a new page', q.turn, (v) => put(at('turn'), v))),
        pick('Words go', q.corner, [{ id: '', name: 'wherever' }, { id: 'tl', name: 'top left' }, { id: 'tr', name: 'top right' }, { id: 'bl', name: 'bottom left' }, { id: 'br', name: 'bottom right' }], (v) => put(at('corner'), v)),
        slider('People step out', q.burst, [0, 40, 1], (v) => put(at('burst'), v)), pick('Sound', q.sfx, ['', ...n.sounds], (v) => { put(at('sfx'), v); if (v) cmd({ do: 'sound', name: v }); }),
        q.cam[2] > 0 ? [nums('cam', ['Look along', 'Look up', 'How near'], [[[0, 900, 2], [0, 260, 1], [0.6, 5, 0.05]]]), tap('Use the scene\u2019s own view', () => { put(at('cam'), [0, 0, 0]); show(); })]
          : tap('Aim the camera', () => { put(at('cam'), [330, 90, 1.2]); show(); }),
        flip('Seen from eye level', q.slope > 0 && q.slope < 0.2, (v) => put(at('slope'), v ? 0.02 : 0.335)), slider('Dark before the lamp', q.dark, [0, 240, 5], (v) => put(at('dark'), v)),
        pick('Their shadow in the beam', q.shade || '', ['', ...n.clips], (v) => put(at('shade'), v)), pick('Whoever plays says', q.say || '', [{ id: '', name: 'nothing' }, ...Object.keys(Object.values(s.lead_lines)[0] || {}).map((k) => ({ id: k, name: k }))], (v) => { put(at('say'), v); show(); }),
        q.say && heroes.map((hh) => word(hh.name, (s.lead_lines[hh.id] || {})[q.say], (v) => { ed([f, 'lead_lines', hh.id, q.say], v); look(); }, true)),
        q.pane[2] > 0 ? [nums('pane', ['Left', 'Top', 'Width', 'Height'], [[[0, 600, 2], [0, 330, 2], [30, 640, 2], [30, 360, 2]]]), nums('skew', ['Left side leans', 'Right side leans', 'Top slopes', 'Foot slopes'], [-60, 60, 1]), tap('Lay it out for me', () => { put(at('pane'), [0, 0, 0, 0]); show(); })]
          : tap('Place it by hand', () => { put(at('pane'), [12, 12, 300, 200]); show(); }));
    };
    // The two roads: where each picture is taken from, and who is standing in it.
    const roadBox = (x, j, p) => {
      const view = x.views[j] || { cam: [320, 48, 1.2], cast: [] }, at = (...k) => p('views', j, ...k);
      let wait = 0; const put = (path, v) => { if (!x.views[j]) { while (x.views.length < j) { ed(p('views', x.views.length), { cam: [320, 48, 1.2] }); x.views.push({}); } } ed(path, v); clearTimeout(wait); wait = setTimeout(() => cmd({ do: 'goto', node: x.id, sel: j }), 180); };
      const people = [{ id: 'lead', name: 'Player one' }, { id: 'second', name: 'Player two' }, ...n.fighters];
      return fold(`The picture of road ${j + 1}`, false, h('p', { className: 'w-note' }, 'A glimpse of the stage this road goes to.'),
        ['Look along', 'Look up', 'How near'].map((l, i) => slider(l, view.cam[i], [[0, 4000, 4], [0, 200, 1], [0.6, 3, 0.02]][i], (v) => { view.cam[i] = v; put(at('cam'), [...view.cam]); })),
        view.cast.map((c, k) => h('div', { className: 'w-panel' }, h('div', { className: 'w-pair' }, pick('', c.who, people, (v) => put(at('cast', k, 'who'), v)), pick('', c.clip, n.clips, (v) => put(at('cast', k, 'clip'), v)), tap('Remove', () => { cut(at('cast', k)); show(); })),
          slider('Along', c.x, [0, 4000, 2], (v) => put(at('cast', k, 'x'), v)), slider('Nearer', c.z, [-10, 110, 1], (v) => put(at('cast', k, 'z'), v)), flip('Faces left', c.left, (v) => put(at('cast', k, 'left'), v)))),
        tap('Add somebody', () => { put(at('cast', view.cast.length), { who: S.dummy, clip: 'guard', x: Math.round(view.cam[0] + 60), z: 40, left: true }); show(); }));
    };
    const MOMENT = { big: 'A big hit', combo: 'A long combo', super: 'A finisher', blast: 'An explosion', splat: 'Somebody hits the page', over: 'Somebody goes over the edge', boss: 'A boss comes in', down: 'Somebody goes down', last: 'The last blow' };
    return [
      box(null, word('Title', s.title, (v) => ed([f, 'title'], v.toUpperCase())), word('Tagline', s.subtitle, (v) => ed([f, 'subtitle'], v.toUpperCase())), pick('Opens with', s.start, to, (v) => ed([f, 'start'], v)), pick('Behind the hero on the cover', s.villain, [{ id: '', name: 'nobody' }, ...N().fighters], (v) => ed([f, 'villain'], v))),
      s.nodes.map((x, i) => { const p = (...a) => [f, 'nodes', i, ...a]; return h('section', { className: 'w-box w-node ' + x.kind },
        h('h3', {}, `${nice(x.kind)}: ${x.id}`, tap('Show', () => cmd({ do: 'goto', node: x.id }))),
        x.kind === 'stage' && pick('Where', x.stage, n.stages, (v) => ed(p('stage'), v)),
        x.kind === 'choice' && word('Question', x.title, (v) => ed(p('title'), v.toUpperCase())),
        x.panels.map((q, j) => h('div', { className: 'w-panel' }, pick(`Picture ${j + 1}`, q.art, n.pictures, (v) => ed(p('panels', j, 'art'), v)), word('', q.text, (v) => ed(p('panels', j, 'text'), v), true), panelBox(x, q, j, p), x.panels.length > 1 && tap('Remove', () => { cut(p('panels', j)); show(); }))),
        x.kind === 'panels' && tap('Add a picture', () => { ed(p('panels', x.panels.length), { art: n.pictures[0], text: 'And then...' }); show(); }),
        x.choices.map((c, j) => h('div', {}, word(`Option ${j + 1}`, c[0], (v) => ed(p('choices', j, 0), v)), pick('goes to', c[1], to, (v) => ed(p('choices', j, 1), v)), roadBox(x, j, p))),
        x.kind !== 'choice' && x.kind !== 'credits' && pick('Then', x.next, to, (v) => ed(p('next'), v)),
        sure('Remove', () => { cut(p()); show(); })); }),
      h('div', { className: 'w-bar wrap' }, h('span', { className: 'w-l' }, 'Add a'), [['panels', 'story page', () => ({ panels: [{ art: n.pictures[0], text: 'Meanwhile...' }] })], ['stage', 'stage', () => ({ stage: S.stage })], ['choice', 'fork in the road', () => ({ title: 'WHICH WAY?', choices: [['LEFT: the short way', s.nodes[0].id], ['RIGHT: the long way', s.nodes[0].id]] })], ['perk', 'new trick', () => ({})]].map(([k, l, make]) => tap(l, () => { ed([f, 'nodes', s.nodes.length], { kind: k, id: fresh(k), ...make(), ...(k === 'choice' ? {} : { next: '' }) }); show(); }))),
      fold('What the narrator says', false, h('p', { className: 'w-note' }, 'The best moments of a fight are kept, and the clear screen lays them out as a comic page. One line for each moment on a row of its own; {who}, {foe} and {n} are filled in.'),
        Object.entries(MOMENT).map(([k, l]) => word(l, (s.asides[k] || []).join('\n'), (v) => ed([f, 'asides', k], v.split('\n').map((q) => q.trim()).filter(Boolean)), true))),
      fold('How a hero is picked', false, h('p', { className: 'w-note' }, 'One blow at the glass of their panel as they are chosen.'), heroes.map((hh) => {
        const q = s.picks[hh.id]; if (!q) return null;
        let wait = 0; const put = (k, v) => { ed([f, 'picks', hh.id, ...[].concat(k)], v); clearTimeout(wait); wait = setTimeout(() => cmd({ do: 'goto', node: 'select' }), 180); };
        const nums = (k, rows) => rows.map(([l, ...r], i) => slider(l, q[k][i], r, (v) => { q[k][i] = v; put(k, [...q[k]]); }));
        return fold(hh.name, false, pick('Does', q.clip, n.clips, (v) => put('clip', v)), slider('Lands at', q.at, [0, 60, 1], (v) => put('at', v)), pick('Sound', q.sfx, ['', ...n.sounds], (v) => { put('sfx', v); if (v) cmd({ do: 'sound', name: v }); }),
          nums('lens', [['Seen from the front', 0, 90, 1], ['How far off', 0.8, 6, 0.05], ['How much is seen', 0.5, 3, 0.05]]), nums('aim', [['Aimed across', -1, 1, 0.01], ['Aimed up', -1, 1, 0.01]]), nums('on', [['Cracks across', 0, 1, 0.01], ['Cracks down', 0, 1, 0.01], ['Cracks run', 0, 120, 2]]));
      })),
      fold('What a mark asks for', false, h('p', { className: 'w-note' }, 'The best is tried first. The last is for everybody.'), s.ranks.slice(0, -1).map((q, i) => { const put = (k, v) => ed([f, 'ranks', i, k], v); return h('div', { className: 'w-panel' }, h('div', { className: 'w-l' }, q.mark),
        slider('Bars of health lost', Math.min(q.taken, 5), [0, 5, 0.05], (v) => put('taken', v)), slider('Lives lost', Math.min(q.falls, 9), [0, 9, 1], (v) => put('falls', v)), slider('Seconds over', Math.min(q.over, 600), [-120, 600, 5], (v) => put('over', v)), slider('Hits in a row', q.combo, [0, 60, 1], (v) => put('combo', v))); })),
      longNight(),
      box('Conversations', pick('Scene', S.talk, Object.keys(s.scenes), (v) => { S.talk = v; show(); }),
        (s.scenes[S.talk] || []).map((l, i) => { const p = (...a) => [f, 'scenes', S.talk, i, ...a], key = l.who === 'lead' && l.text.startsWith('@') ? l.text.slice(1) : ''; return h('div', { className: 'w-line' }, l.who === 'lead' ? h('span', { className: 'w-face lead' }, '1P') : face(l.who),
          h('div', {}, h('div', { className: 'w-pair' }, pick('', l.who, [{ id: 'lead', name: 'Player one' }, ...n.fighters], (v) => { ed(p('who'), v); show(); }), pick('', l.mood || 'calm', moods, (v) => ed(p('mood'), v)), pick('', l.then || '', [{ id: '', name: 'and stays so' }, ...moods.map((m) => ({ id: m, name: 'then ' + m }))], (v) => ed(p('then'), v)), tap('Remove', () => { cut(p()); show(); })),
            key ? heroes.map((hh) => word(hh.name, (s.lead_lines[hh.id] || {})[key], (v) => ed([f, 'lead_lines', hh.id, key], v), true)) : word('', l.text, (v) => ed(p('text'), v), true))); }),
        h('div', { className: 'w-bar' }, tap('Play it', () => { inRoom(); cmd({ do: 'scene', name: S.talk }); }, 'go'), tap('Add a line', () => { ed([f, 'scenes', S.talk, s.scenes[S.talk].length], { who: s.scenes[S.talk].length % 2 ? 'lead' : S.dummy, side: s.scenes[S.talk].length % 2 ? 'left' : 'right', text: 'Say something.', mood: 'calm' }); show(); })),
        namer('New conversation', 'Name the scene', (id) => { ed([f, 'scenes', id], [{ who: S.dummy, side: 'right', text: 'You again.', mood: 'angry' }]); S.talk = id; show(); })),
    ];
  }];

  // ---- sound --------------------------------------------------------------------------
  const KNOB = { gain: [0, 2, 0.02], amp: [0, 2.5, 0.05], d: [0.004, 1.2, 0.002], a: [0, 0.3, 0.002], at: [0, 0.8, 0.002], fk: [0.004, 0.6, 0.002], drive: [0, 2, 0.05], q: [0.3, 12, 0.1], wide: [0, 1, 0.05], hp: [20, 9000, 20], lp: [60, 14000, 20], gate: [0.02, 1.5, 0.01], duck: [0, 0.95, 0.05], climb: [0, 1, 0.02] };
  const KNOBS = { gain: 'Loudness', amp: 'Loudness', d: 'Fades over', a: 'Swells for', at: 'Starts after', fk: 'Sweep time', drive: 'Grit', q: 'Focus', wide: 'Width', hp: 'Cut below', lp: 'Cut above', bp: 'Band', f: 'Pitch', fm: 'Ring (ratio, depth, fade)', trem: 'Flutter (rate, depth)', rep: 'Repeat (times, gap, fade)', room: 'Echo (amount, length)', gate: 'Chop at', duck: 'Hushes the music', climb: 'Climbs with a combo', rand: 'Scatter' };
  const VOX = { f: ['Pitch (start, peak, end)', [1.1, 1.2, 0.8]], top: ['Peak comes at', 0.25, [0, 1, 0.02]], h: ['Breath before', 0, [0, 0.3, 0.005]], d: ['Lasts', 0.16, [0.03, 1.4, 0.01]], gap: ['Silence after', 0, [0, 0.4, 0.01]], a: ['Swells for', 0.012, [0.002, 0.2, 0.002]], keep: ['Left at the end', 0.2, [0, 1, 0.02]], amp: ['Loudness', 1, [0, 1.5, 0.05]], air: ['Breath in it', 0.25, [0, 1, 0.02]], rough: ['Gravel', 0.3, [0, 1, 0.02]] };
  let hush = 0;
  TABS.sound = ['Sound', () => {
    const f = 'sounds.jsonc', p = get('sound', S.sound), hear = () => { clearTimeout(hush); hush = setTimeout(() => cmd({ do: 'sound', name: S.sound, who: S.throat }), 90); };
    const put = (path, v) => { if (ed([f, S.sound, ...path], v)) hear(); };
    const knob = (path, k, v) => (typeof v === 'number' ? slider(KNOBS[k] || nice(k), v, KNOB[k] || [0, Math.max(1, v * 3), 0.01], (x) => put([...path, k], x)) : Array.isArray(v) ? h('div', { className: 'w-row' }, h('span', { className: 'w-l' }, KNOBS[k] || nice(k)), v.map((n, i) => h('input', { type: 'number', step: 'any', value: n, 'aria-label': `${KNOBS[k] || k} ${i + 1}`, onchange: (e) => put([...path, k, i], +e.target.value) }))) : typeof v === 'boolean' ? flip(nice(k), v, (x) => put([...path, k], x)) : null);
    const wobble = (v, k) => (typeof v === 'number' ? (['room', 'rand'].includes(k) ? v : trim(Math.max(k === 'q' ? 0.3 : 0, v * (0.72 + Math.random() * 0.62)))) : Array.isArray(v) ? v.map((x) => wobble(x, k)) : v && typeof v === 'object' ? Object.fromEntries(Object.entries(v).map(([q, x]) => [q, q === 'rep' ? x : wobble(x, q)])) : v);
    const song = get('song', S.song);
    return [
      box('Music', h('div', { className: 'w-chips' }, N().songs.map((x) => h('button', { type: 'button', className: x.id === S.song ? 'on' : '', onclick: () => { S.song = x.id; cmd({ do: 'song', name: x.id }); show(); } }, nice(x.name.toLowerCase())))),
        h('p', { className: 'w-note' }, 'Every song has two halves: one while you walk, and one that joins when a fight starts. A changed song is played again from the top once it has been rendered.'),
        h('div', { className: 'w-seg' }, [[undefined, 'As the game likes'], [false, 'Walking'], [true, 'Fighting']].map(([v, l]) => h('button', { type: 'button', className: S.heat === v ? 'on' : '', onclick: () => { S.heat = v; cmd(v === undefined ? { do: 'heat' } : { do: 'heat', on: v }); inRoom(); show(); } }, l))),
        slider('Tempo', song.bpm, [50, 220, 1], (v) => { clearTimeout(S.bt); S.bt = setTimeout(() => { ed([`songs/${S.song}.jsonc`, 'bpm'], v); cmd({ do: 'song', name: S.song }); }, 400); }), slider('Swing', song.swing || 0, [0, 0.4, 0.01], (v) => { clearTimeout(S.bt); S.bt = setTimeout(() => { ed([`songs/${S.song}.jsonc`, 'swing'], v); cmd({ do: 'song', name: S.song }); }, 400); }),
        fold('Mixing desk', false, Object.entries(song.tracks || {}).map(([k, t]) => slider(nice(k), t.gain ?? 1, [0, 2, 0.05], (v) => { clearTimeout(S.bt); S.bt = setTimeout(() => { ed([`songs/${S.song}.jsonc`, 'tracks', k, 'gain'], v); cmd({ do: 'song', name: S.song }); }, 500); }))),
        h('div', { className: 'w-bar' }, tap('Edit the notes', () => { S.file = `songs/${S.song}.jsonc`; go('files'); }), tap('Edit the instruments', () => { S.file = 'band.jsonc'; go('files'); }))),
      box('Effects', h('div', { className: 'w-chips' }, N().sounds.map((x) => h('button', { type: 'button', className: x === S.sound ? 'on' : '', onclick: () => { S.sound = x; hear(); show(); } }, nice(x))))),
      box(nice(S.sound), h('div', { className: 'w-bar' }, tap('Hear it', hear, 'go'), tap('Surprise me', () => { ed([f, S.sound], wobble(clone(p))); hear(); show(); })), Object.entries({ duck: 0, climb: 0, ...p }).filter(([k]) => k !== 'layers' && k !== 'say').map(([k, v]) => knob([], k, v)),
        // A voice: several takes of a cry, each a few syllables, and a throat to try it in.
        p.say && [pick('Out of the mouth of', S.throat || 'rook', N().fighters.map((x) => ({ id: x.id, name: x.name })), (v) => { S.throat = v; hear(); }), h('p', { className: 'w-note' }, 'One of the takes is picked each time somebody cries out. Vowels: a father, o thought, v strut, e dress, i kit, u book, w oo, r nurse. Two letters go from one to the other.'),
          p.say.map((take, t) => h('section', { className: 'w-box' }, h('b', null, `Take ${t + 1}`), take.map((y, i) => fold(`Syllable ${i + 1}`, take.length === 1, word('Says', y.say || 'va', (v) => put(['say', t, i, 'say'], v)), Object.entries(VOX).map(([k, [name, was, range]]) => (range ? slider(name, y[k] ?? was, range, (v) => put(['say', t, i, k], v)) : knob(['say', t, i], k, y[k] || was)))))))],
        !p.say && [p.layers.map((l, i) => h('section', { className: 'w-box' }, pick(`Layer ${i + 1}`, l.wave, ['sine', 'tri', 'saw', 'square', 'noise', 'metal'], (v) => put(['layers', i, 'wave'], v)), Object.entries(l).filter(([k]) => k !== 'wave').map(([k, v]) => knob(['layers', i], k, v)), p.layers.length > 1 && tap('Remove layer', () => { cut([f, S.sound, 'layers', i]); hear(); show(); }))),
        h('div', { className: 'w-bar' }, tap('Add a thump', () => { ed([f, S.sound, 'layers', p.layers.length], { wave: 'sine', f: [180, 45], fk: 0.04, d: 0.16, amp: 1.2, drive: 0.6 }); hear(); show(); }), tap('Add a crack', () => { ed([f, S.sound, 'layers', p.layers.length], { wave: 'noise', bp: [3200, 1500], q: 0.8, d: 0.012, fk: 0.012, amp: 1.2 }); hear(); show(); }), tap('Add a ring', () => { ed([f, S.sound, 'layers', p.layers.length], { wave: 'sine', f: [1800, 1780], d: 0.3, amp: 0.4, fm: [2.76, 2, 0.5] }); hear(); show(); }))]),
    ];
  }];

  // ---- feel ---------------------------------------------------------------------------
  const FEEL = {
    'How hits land': { hitstop: ['Freeze on impact', 0, 3, 0.05], shake: ['Screen shake', 0, 3, 0.05], knockback: ['Knockback', 0.2, 3, 0.05], slowmo_ko: ['Slow motion on a last blow', 0, 120, 5], insets: ['Close-up panels', 0, 2, 0.05], voices: ['Grunts and shouts', 0, 2, 0.05], prowl: ['How far the waiting ones pace', 0, 40, 1], ease: ['Those not called stand easy from', 0, 400, 4], press: ['One more goes in after a quiet of', 0, 240, 5], shove: ['Blows shove those still standing', 0, 5, 0.1], room: ['Room between fighters', 20, 110, 2], give: ['How far a fight may spill over', 0, 200, 5], skid: ['Slides when stopping a run', 0.6, 0.97, 0.01] },
    'In the air': { gravity: ['Gravity', 0.1, 0.8, 0.01], juggle_weight: ['Bodies get heavier', 0, 0.5, 0.01], wall_bounce: ['Wall bounce', 0, 1.2, 0.02], limp: ['Limp limbs', 0, 1, 0.02] },
    'Under your thumbs': { buffer: ['Early presses kept for', 0, 30, 1], chain_window: ['Time to continue a combo', 6, 80, 1], combo_timeout: ['Combo counter lasts', 30, 400, 5], parry_window: ['Deflect window', 2, 30, 1], dodge_invuln: ['Dodge is safe for', 0, 50, 1], depth_range: ['Depth forgiveness', 4, 50, 1] },
    'The odds': { hero_damage: ['Heroes hit for', 0.2, 4, 0.05], enemy_damage: ['Enemies hit for', 0, 4, 0.05], enemy_hp: ['Enemy health', 0.2, 4, 0.05], attackers: ['Attack at once', 1, 8, 1], aggression: ['Aggression', 0, 1, 0.05], lurk: ['Those who wait, in the dark', 0, 1, 0.05], regain: ['Health won back', 0, 2, 0.05] },
  };
  const PRESETS = {
    'As shipped': null,
    "Arcade '89": { hitstop: 0.8, knockback: 1.25, juggle_weight: 0.5, wall_bounce: 0, chain_window: 16, buffer: 4, regain: 0, attackers: 3, slowmo_ko: 0, enemy_damage: 1.4 },
    'Combo heaven': { hitstop: 1.1, knockback: 0.7, gravity: 0.26, juggle_weight: 0.02, wall_bounce: 0.95, chain_window: 44, combo_timeout: 260, buffer: 18, regain: 0.9 },
    'Wrecking ball': { hitstop: 1.8, shake: 1.9, knockback: 2.1, wall_bounce: 1.05, hero_damage: 1.7, slowmo_ko: 80, enemy_hp: 1.3 },
    'On the Moon': { gravity: 0.13, juggle_weight: 0.01, wall_bounce: 1.1, knockback: 1.3 },
  };
  // What is won between stages: what it does, and the picture on its card.
  const GAIN = { power: ['Hits harder', .5, 2.5, .01], hp: ['Health', .5, 2.5, .05], speed: ['Moves faster', .5, 2, .01], meter: ['Super fills faster', .5, 4, .05], regain: ['Wins back lost health', .5, 5, .05], throw: ['Throws harder', .5, 3, .05], weapon: ['Weapons last longer', .5, 5, .1], reach: ['Reaches further', .5, 2, .01] };
  const KNACK = { shock_finish: 'Finishers shock', burn_air: 'Air hits burn', blast_throw: 'Throws blow up', slow_dodge: 'A close dodge slows time', echo_parry: 'A parry hits everybody near', thorns: 'Whoever hits you is hurt' };
  // The few seconds of a fight on a trick's card: who is there, and who does what when.
  const cardShow = (q, put, hero) => {
    const s = q.show, n = N(), set = (k, v) => { s[k] = v; put(['show', k], v); }, foes = n.fighters.filter((x) => !x.hero);
    const keys = ['+hit', '+jump', '+dodge', '+super', '+right', '+right*60', '+dodge+right', '+right+jump'], binds = Object.entries(hero.binds).filter(([, v]) => v && typeof v === 'string').map(([k]) => k);
    const can = (w) => (w ? Object.keys((get('fighter', (s.gang[w - 1] || [])[0]) || {}).moves || {}) : [...binds, ...keys]);
    const row = (k, i, j, v) => { s[k][i][j] = v; set(k, s[k].map((x) => [...x])); }, drop = (k, i) => { set(k, s[k].filter((_, j) => j !== i)); show(); };
    // Who is there and what they do have to agree, so they are written together.
    const all = (gang, play) => { put('show', { ...s, gang, play }); show(); };
    return fold('What its card shows', false,
      s.gang.map((g, i) => h('div', { className: 'w-panel' }, h('div', { className: 'w-pair' }, pick('', g[0], foes, (v) => { s.gang[i][0] = v; const m = can(i + 1); all(s.gang, s.play.filter((x) => x[1] !== i + 1 || m.length).map((x) => (x[1] !== i + 1 || m.includes(x[2]) ? x : [x[0], x[1], m[0]]))); }),
          tap('Remove', () => all(s.gang.filter((_, j) => j !== i), s.play.filter((x) => x[1] !== i + 1).map((x) => [x[0], x[1] > i + 1 ? x[1] - 1 : x[1], x[2]])))),
        slider('In front', g[1], [-160, 200, 2], (v) => row('gang', i, 1, v)), slider('Nearer', g[2], [-20, 20, 1], (v) => row('gang', i, 2, v)), slider('Health', g[3], [0.02, 3, 0.02], (v) => row('gang', i, 3, v)))),
      tap('Add somebody', () => { set('gang', [...s.gang, [foes[0].id, 60, 0, 1]]); show(); }),
      s.play.map((c, i) => h('div', { className: 'w-panel' }, h('div', { className: 'w-pair' }, pick('', String(c[1]), [{ id: '0', name: 'The hero' }, ...s.gang.map((g, j) => ({ id: String(j + 1), name: `${j + 1}: ${nice(g[0])}` }))], (v) => { const w = +v, m = can(w)[0]; if (!m) { say('They have no moves.', true); show(); return; } s.play[i] = [c[0], w, m]; set('play', [...s.play]); show(); }),
        pick('', c[2], [...new Set([...can(c[1]), c[2]])], (v) => row('play', i, 2, v)), tap('Remove', () => drop('play', i))), slider('At', c[0], [0, 200, 1], (v) => row('play', i, 0, v)))),
      tap('Add a move', () => { set('play', [...s.play, [10, 0, 'charge']]); show(); }),
      slider('Lasts', s.long, [30, 300, 2], (v) => set('long', v)), slider('Waits at', s.still, [0, 200, 1], (v) => set('still', v)), ['Look along', 'Look up', 'How much is seen'].map((l, i) => slider(l, s.lens[i], [[-100, 200, 2], [0, 3, 0.05], [1, 6, 0.1]][i], (v) => { s.lens[i] = v; set('lens', [...s.lens]); })),
      flip('The camera goes along', s.follow, (v) => set('follow', v)), pick('A bar', s.bar, [{ id: '', name: 'none' }, { id: 'hp', name: 'health' }, { id: 'meter', name: 'super meter' }], (v) => set('bar', v)),
      slider('Starts with health', s.hp, [0.05, 1, 0.05], (v) => set('hp', v)), slider('and to win back', s.green, [0, 1, 0.05], (v) => set('green', v)), slider('Super meter', s.meter, [0, 100, 1], (v) => set('meter', v)));
  };
  const trick = () => {
    const f = 'perks.jsonc', all = get('perks'), n = N(); if (!all[S.perk]) S.perk = n.perks[0];
    const q = all[S.perk], where = (get('story').nodes.find((x) => x.kind === 'perk') || {}).id;
    const look = () => where && cmd({ do: 'goto', node: where, perk: S.perk });
    let wait = 0; const put = (k, v) => { ed([f, S.perk, ...[].concat(k)], v); clearTimeout(wait); wait = setTimeout(look, 180); };
    const hero = get('fighter', n.fighters.find((x) => x.hero).id);
    return box('Tricks won between stages', pick('Trick', S.perk, Object.entries(all).map(([id, x]) => ({ id, name: x.name })), (v) => { S.perk = v; show(); look(); }), h('div', { className: 'w-bar' }, tap('Show its card', look, 'go')),
      word('Name', q.name, (v) => put('name', v.toUpperCase())), word('Words', q.text, (v) => put('text', v), true), colour('Colour', q.color, (c) => put('color', c)),
      cardShow(q, put, hero), pick('With', q.item || '', ['', ...n.items.filter((x) => x.kind === 'weapon').map((x) => x.id)], (v) => put('item', v)),
      Object.entries(GAIN).map(([k, [l, ...r]]) => slider(l, q.stat[k] ?? 1, r, (v) => { const s = { ...q.stat, [k]: v }; if (v === 1) delete s[k]; q.stat = s; put('stat', s); })),
      Object.entries(KNACK).map(([k, l]) => flip(l, q.flags.includes(k), (v) => { q.flags = q.flags.filter((x) => x !== k).concat(v ? [k] : []); put('flags', q.flags); })));
  };

  TABS.feel = ['Feel', () => {
    const f = 'tuning.jsonc', t = get('tuning'), it = get('items')[S.item];
    const put = (k, v) => ed(['items.jsonc', S.item, k], v);
    return [
      box('Whole other games', h('div', { className: 'w-bar wrap' }, Object.entries(PRESETS).map(([k, v]) => tap(k, () => { let s = shipped[f]; for (const q in v || {}) s = Doc.set(s, [q], v[q]); commit({ [f]: s }); show(); say(`${k}. Go and hit somebody.`); })))),
      Object.entries(FEEL).map(([title, rows]) => box(title, Object.entries(rows).map(([k, [l, ...r]]) => slider(l, t[k], r, (v) => ed([f, k], v))))),
      box('Two at once', h('p', { className: 'w-note' }, 'Both heroes strike the same body at nearly the same time, and it goes flying.'),
        Object.entries({ window: ['Time between the two blows', 0, 40, 1], every: ['Least time to the next one', 0, 600, 10], dmg: ['Hits for', 1, 4, 0.05], push: ['Away', 0, 14, 0.2], lift: ['Up', 0, 14, 0.2], meter: ['Super for both', 0, 50, 1] }).map(([k, [l, ...r]]) => slider(l, t.duet[k], r, (v) => ed([f, 'duet', k], v))),
        word('What it is called', t.duet.call, (v) => ed([f, 'duet', 'call'], v)), word('From both sides', t.duet.vice, (v) => ed([f, 'duet', 'vice'], v))),
      box('Beaten, and still in the air', h('p', { className: 'w-note' }, 'What it is worth to keep somebody up who has had enough.'),
        Object.entries({ blows: ['Blows until the last', 0, 12, 1], pay: ['Points for the first', 0, 1000, 50], last: ['Points for the last', 0, 10000, 100], meter: ['Super for the last', 0, 100, 1], push: ['How far they go', 0, 20, 0.5] }).map(([k, [l, ...r]]) => slider(l, t.spite[k], r, (v) => ed([f, 'spite', k], v))),
        word('What is written over it', t.spite.call, (v) => ed([f, 'spite', 'call'], v))),
      box('Weapons and things', pick('Thing', S.item, N().items, (v) => { S.item = v; show(); }), it && [word('Name', it.name, (v) => put('name', v.toUpperCase())),
        ['weapon', 'shot'].includes(it.kind) && [slider('Damage', it.dmg, [0, 60, 1], (v) => put('dmg', v)), pick('They', it.react, REACT, (v) => put('react', v)), pick('Sound', it.sfx, N().sounds, (v) => { put('sfx', v); cmd({ do: 'sound', name: v }); })], ['weapon', 'shot'].includes(it.kind) && flip('On a line', it.reels, (v) => put('reels', v), 'Pulls whoever it catches back to the thrower'), it.kind === 'shot' && slider('Rolls for', it.fuse, [0, 600, 5], (v) => put('fuse', v), 'Runs along the floor for so long, then goes off. 0 breaks at once'), it.reels && [slider('Length of line', it.line, [60, 500, 10], (v) => put('line', v)), slider('Drags at', it.haul, [2, 20, 0.2], (v) => put('haul', v)), slider('Comes home at', it.home, [4, 40, 1], (v) => put('home', v)), slider('Sets them down at', it.near, [24, 100, 2], (v) => put('near', v)), slider('Heaviest it will drag', it.pulls, [0.4, 9, 0.1], (v) => put('pulls', v), 'By weight. A hero is pulled to whoever is heavier')], it.kind === 'weapon' && [slider('Reach', it.reach, [8, 160, 2], (v) => put('reach', v)), slider('Behind the hand', it.butt, [0, 120, 2], (v) => put('butt', v), 'How far the other end sticks out. Blows can land with that too'), it.hangs && [slider('Length of chain', it.hangs.chain, [0.1, 1.2, 0.02], (v) => ed(['items.jsonc', S.item, 'hangs', 'chain'], v), 'Metres. What swings from it'), slider('Hangs from, along', it.hangs.at[0], [-1, 2.5, 0.01], (v) => ed(['items.jsonc', S.item, 'hangs', 'at', 0], v)), slider('Hangs from, across', it.hangs.at[1], [-2, 2, 0.01], (v) => ed(['items.jsonc', S.item, 'hangs', 'at', 1], v))], slider('Lasts for', it.uses, [1, 99, 1], (v) => put('uses', v))],
        it.kind === 'food' && slider('Heals', it.heal, [0, 200, 1], (v) => put('heal', v)), it.kind === 'cash' && slider('Worth', it.score, [0, 5000, 50], (v) => put('score', v)), it.kind === 'prop' && [slider('Hits to break', it.hp, [1, 20, 1], (v) => put('hp', v)), slider('Blast', it.blast, [0, 300, 5], (v) => put('blast', v)), slider('Damage', it.dmg, [0, 100, 1], (v) => put('dmg', v))],
        h('div', { className: 'w-swatches' }, Object.entries(it.palette).map(([k, v]) => colour(PAINT[k] || nice(k), v, (c) => ed(['items.jsonc', S.item, 'palette', k], c))))]),
      trick(),
    ];
  }];

  // ---- files --------------------------------------------------------------------------
  TABS.files = ['Files', () => {
    const all = [...new Set([...Object.keys(files), ...Object.keys(shipped)])].sort();
    if (files[S.file] === undefined) S.file = 'tuning.jsonc';
    const area = h('textarea', { className: 'w-code', spellcheck: false, value: files[S.file], 'aria-label': S.file });
    let t = 0;
    const take = () => { try { Doc.parse(area.value); } catch (e) { say(`${S.file}: ${e.message}`, true); return; } commit({ [S.file]: area.value }, 'type/' + S.file); };
    area.addEventListener('input', () => { clearTimeout(t); t = setTimeout(take, 500); });
    area.addEventListener('keydown', (e) => { if (e.key === 'Tab') { e.preventDefault(); area.setRangeText('  ', area.selectionStart, area.selectionEnd, 'end'); } });
    const n = Object.keys(HM.edits()).length, bundle = h('textarea', { className: 'w-code small', spellcheck: false, 'aria-label': 'Your changes as text', placeholder: 'Paste somebody\'s changes here, then press Load.' });
    return [
      pick('File', S.file, all.map((k) => ({ id: k, name: (files[k] !== shipped[k] ? '* ' : '') + k })), (v) => { S.file = v; show(); }),
      area,
      h('p', { className: 'w-note' }, 'Changes go live half a second after you stop typing. If a file does not make sense the game keeps the last version that did.'),
      h('div', { className: 'w-bar' }, files[S.file] !== shipped[S.file] && shipped[S.file] !== undefined && sure('Put this file back', () => { commit({ [S.file]: shipped[S.file] }); show(); })),
      box('Your changes', h('p', { className: 'w-note' }, n ? `${n} changed ${n === 1 ? 'file' : 'files'}, kept in this browser. Copy them out to share them, or to put them in the project with "haymaker apply".` : 'Nothing changed yet. This is the game as shipped.'),
        bundle, h('div', { className: 'w-bar wrap' }, tap('Copy my changes', () => { bundle.value = JSON.stringify(HM.edits(), null, 1); bundle.select(); const ok = () => say('Copied.'); try { navigator.clipboard.writeText(bundle.value).then(ok, () => say('Selected. Press Ctrl or Cmd + C.')); } catch (e) { say('Selected. Press Ctrl or Cmd + C.'); } }, 'go'),
          tap('Load', () => { let o; try { o = JSON.parse(bundle.value); } catch (e) { say('That is not a set of changes: ' + e.message, true); return; } if (commit(o)) { show(); say('Loaded.'); } }), n > 0 && sure('Throw all changes away', () => { const c = {}; for (const k in HM.edits()) c[k] = shipped[k] === undefined ? null : shipped[k]; S.who = S.stage = ''; S.ring = []; if (Object.values(c).includes(null)) start(); commit(c); show(); }))),
    ];
  }];

  // ---------------------------------------------------------------------------
  // The panel
  // ---------------------------------------------------------------------------
  let body = null, built = false;
  const show = () => {
    if (!body) return;
    tidy(); st = cmd({ do: 'state' });
    const y = body.scrollTop, same = body.dataset.tab === S.tab;
    head = view = null;
    try { body.replaceChildren(...[TABS[S.tab][1]()].flat(4).filter(Boolean)); } catch (e) { console.error(e); body.replaceChildren(h('p', { className: 'w-note' }, 'This page could not be drawn: ' + e.message)); }
    body.dataset.tab = S.tab;
    body.scrollTop = same ? y : 0;
    chrome();
  };
  const go = (t) => { S.tab = t; if (t !== 'looks') cmd({ do: 'wear' }); if (['moves', 'looks', 'stage'].includes(t)) inRoom(); if (t === 'stage' && st.stage !== S.stage) { S.stage = st.stage || S.stage; } show(); };
  const chrome = () => {
    if (!built) return;
    for (const b of lab.querySelectorAll('.w-tabs button')) { const on = b.dataset.t === S.tab; b.classList.toggle('on', on); b.setAttribute('aria-selected', on); }
    $('#w-undo').disabled = !past.length; $('#w-redo').disabled = !ahead.length;
    const n = Object.keys(HM.edits()).length; $('#w-count').textContent = n ? `${n} ${n === 1 ? 'file' : 'files'} changed` : '';
  };
  const build = () => {
    built = true;
    body = h('div', { className: 'w-body' });
    lab.replaceChildren(
      h('header', { className: 'w-top' }, h('strong', {}, 'Workshop'), h('span', { id: 'w-count' }), h('button', { type: 'button', id: 'w-undo', title: 'Undo', onclick: back }, 'Undo'), h('button', { type: 'button', id: 'w-redo', title: 'Redo', onclick: forth }, 'Redo'), h('button', { type: 'button', title: 'Close the Workshop', onclick: toggle }, 'Close')),
      h('nav', { className: 'w-tabs', role: 'tablist' }, Object.entries(TABS).map(([k, [l]]) => h('button', { type: 'button', role: 'tab', dataset: { t: k }, onclick: () => go(k) }, l))),
      h('div', { id: 'w-prog', hidden: true }, h('span', {}), h('i', {})), h('div', { id: 'w-say', hidden: true, role: 'status' }), body);
  };
  const toggle = () => {
    const open = lab.hidden;
    lab.hidden = !open; app.classList.toggle('lab-open', open); shop.setAttribute('aria-expanded', open);
    if (open) { if (!built) build(); show(); if (busy) progress('fighter/' + S.who, 0, 1); } else { for (const c of [{ do: 'rate', rate: 1 }, { do: 'boxes', on: false }, { do: 'room', calm: false, still: false, tough: false }, { do: 'heat' }, { do: 'bot' }, { do: 'wear' }]) cmd(c); S.loop = false; }
    HM.fit(); canvas.focus({ preventScroll: true });
  };
  shop.addEventListener('click', toggle);
  addEventListener('keydown', (e) => {
    if (lab.hidden || !(e.ctrlKey || e.metaKey) || e.key.toLowerCase() !== 'z' || /^(TEXTAREA|INPUT)$/.test(e.target.tagName) && e.target.type !== 'range' && e.target.type !== 'checkbox') return;
    e.preventDefault(); if (e.shiftKey) forth(); else back();
  });
  let seen = 0;
  HM.each = (now) => {
    if (lab.hidden || now - seen < 33) return;
    seen = now; st = cmd({ do: 'state' });
    if (head) { const p = st.move === S.move && st.hero ? st.hero.ct : -1; head.hidden = p < 0; if (p >= 0) { head.style.left = `${Math.min(100, (p / head.T) * 100)}%`; rested = now; } if (S.loop && p < 0 && now - rested > 420 && st.screen === 'lab' && !st.menu) rehearse(); }
    if (view) view.style.left = (st.cam || 0) * Z + 'px';
    const o = $('#w-tick'); if (o && st.hero) o.textContent = `${st.hero.clip} ${Math.floor(st.hero.ct)} / ${st.hero.frames}`;
  };
  HM.ready = () => {
    shipped = cmd({ do: 'files' }); files = { ...shipped };
    if (HM.saved) {
      let r = cmd({ do: 'write', files: HM.saved });
      if (r.err) {
        // The game has moved on under them. What still fits stays, one file at a time; the rest is kept aside.
        console.warn('saved edits no longer fit: ' + r.err);
        const fits = {}, lost = {}, stale = new Set();
        for (const k in HM.saved) { const q = cmd({ do: 'write', files: { ...fits, [k]: HM.saved[k] } }); if (q.err) lost[k] = HM.saved[k]; else { fits[k] = HM.saved[k]; q.stale.forEach((i) => stale.add(i)); r = { stale: [...stale] }; } }
        HM.saved = fits; HM.lose(lost);
      }
      if (r.err) HM.setEdits({}); else { for (const k in HM.saved) { if (HM.saved[k] == null) delete files[k]; else files[k] = HM.saved[k]; } HM.setEdits(HM.saved); cmd({ do: 'goto', node: 'title' }); redraw(r.stale); }
    }
  };
  HM.shop = { S, Doc, ed, cut, go, show, toggle, commit, back, forth, get files() { return files; }, get busy() { return busy || queue.length > 0; }, start, rehearse };
})();
