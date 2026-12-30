// The comic a run turns into. The engine says when a page is worth keeping
// (`env.page_keep`); it is copied off the canvas there and then, kept in
// memory as a JPEG, and bound here into something to leaf through and save.
(() => {
  const HM = self.HM = self.HM || {}, $ = (q) => document.querySelector(q);
  const WIDE = 1600, MOST = 120;
  const KIND = { cover: 'Cover', story: 'Story', place: 'Chapter', meet: 'Enter', road: 'The way there', blow: 'The last blow', stage: 'The day’s takings', end: 'The end' };
  let pages = [], issue = 1, box = null, at = 0, raf = 0, held = 0, leaving = false, saver = null;
  const name = () => `${document.title || 'comic'} no ${issue}`.toLowerCase().replace(/[^a-z0-9]+/g, '-');
  const el = (tag, o = {}, ...kids) => { const e = document.createElement(tag); for (const k in o) if (k.startsWith('on')) e.addEventListener(k.slice(2), o[k]); else if (k.startsWith('aria')) e.setAttribute(k, o[k]); else e[k] = o[k]; e.append(...kids); return e; };
  const label = (p) => p.kind === 'cover' ? `Issue ${p.name}` : p.kind === 'story' || !p.name ? KIND[p.kind] || '' : `${KIND[p.kind]}: ${p.name}`;

  // ---- keeping ----
  const forget = (list) => list.forEach((p) => p.url && URL.revokeObjectURL(p.url));
  const keep = (kind, what, from) => {
    if (kind === 'open') { setTimeout(open); return; }
    if (kind === 'new') { forget(pages); pages = []; issue = +what || 1; tell(); return; }
    // One last blow to a place: the one that ended it.
    const old = pages[pages.length - 1];
    if (kind === 'blow' && old && old.kind === kind && old.name === what) forget(pages.splice(-1));
    const w = Math.min(WIDE, from.width), h = Math.round(w * from.height / from.width), c = el('canvas', { width: w, height: h });
    // Copied now, before the browser takes the picture away; packed later.
    c.getContext('2d').drawImage(from, 0, 0, w, h);
    const p = { kind, name: what, w, h, blob: null, url: '' };
    p.done = new Promise((ok) => c.toBlob((b) => { if (b && pages.includes(p)) { p.blob = b; p.url = URL.createObjectURL(b); } ok(); }, 'image/jpeg', 0.9));
    pages.push(p);
    if (pages.length > MOST) forget(pages.splice(1, 1));
    tell();
  };
  const tell = () => { const b = $('#read'); b.hidden = pages.length < 2; b.textContent = `Read issue ${issue}`; };

  // ---- saving: a PDF is a list of pictures with an index at the back ----
  const pdf = async (list) => {
    const te = new TextEncoder(), out = [], where = []; let n = 0;
    const put = (s) => { const b = typeof s === 'string' ? te.encode(s) : s; out.push(b); n += b.length; };
    const thing = (id, s) => { where[id] = n; put(`${id} 0 obj\n${s}\nendobj\n`); };
    put('%PDF-1.4\n');
    const leaf = (i) => 3 + i * 3;
    thing(1, '<< /Type /Catalog /Pages 2 0 R >>');
    thing(2, `<< /Type /Pages /Count ${list.length} /Kids [${list.map((_, i) => leaf(i) + ' 0 R').join(' ')}] >>`);
    for (const [i, p] of list.entries()) {
      const id = leaf(i), W = 960, H = Math.round(W * p.h / p.w), draw = `q ${W} 0 0 ${H} 0 0 cm /P Do Q`, jpg = new Uint8Array(await p.blob.arrayBuffer());
      thing(id, `<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ${W} ${H}] /Resources << /XObject << /P ${id + 2} 0 R >> >> /Contents ${id + 1} 0 R >>`);
      thing(id + 1, `<< /Length ${draw.length} >>\nstream\n${draw}\nendstream`);
      where[id + 2] = n;
      put(`${id + 2} 0 obj\n<< /Type /XObject /Subtype /Image /Width ${p.w} /Height ${p.h} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length ${jpg.length} >>\nstream\n`);
      put(jpg); put('\nendstream\nendobj\n');
    }
    const end = n, total = 3 + list.length * 3;
    put(`xref\n0 ${total}\n0000000000 65535 f \n` + Array.from({ length: total - 1 }, (_, i) => String(where[i + 1]).padStart(10, '0') + ' 00000 n \n').join(''));
    put(`trailer\n<< /Size ${total} /Root 1 0 R >>\nstartxref\n${end}\n%%EOF\n`);
    return new Blob(out, { type: 'application/pdf' });
  };
  // Inside Claude the page has to ask for a file to be saved; anywhere else a
  // link will do. Where neither works there is no button.
  const way = async () => {
    if (!(self.claude && self.claude.use)) return (filename, data) => { const a = el('a', { href: URL.createObjectURL(data), download: filename }); a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 20000); };
    const d = await self.claude.use('downloads').catch(() => null);
    return d && ((filename, data) => d.save({ filename, data }));
  };
  const say = (s) => { if (box) box.querySelector('.c-say').textContent = s; };
  const save = async (all) => {
    const list = all ? pages.slice() : [pages[at]];
    say(all ? 'Binding it…' : 'Saving…');
    try {
      await Promise.all(list.map((p) => p.done));
      const good = list.filter((p) => p.blob);
      if (all) await saver(name() + '.pdf', await pdf(good)); else await saver(`${name()}-page-${at + 1}.jpg`, good[0].blob);
      say('Saved.');
    } catch (e) {
      const c = e && e.code;
      say(c === 'declined' ? '' : c === 'rate_limited' ? 'One at a time: try again in a moment.' : 'It could not be saved here. Open the page in a browser on a computer.');
    }
  };

  // ---- reading ----
  const go = (i, smooth = true) => { const s = box.querySelector('.c-run'); i = Math.max(0, Math.min(pages.length - 1, i)); s.scrollTo({ left: s.children[i].offsetLeft - (s.clientWidth - s.children[i].clientWidth) / 2, behavior: smooth && !still() ? 'smooth' : 'instant' }); };
  const still = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
  // Each page hangs on its near edge and swings as it goes by.
  const hang = () => {
    if (!box) return;
    const s = box.querySelector('.c-run'), mid = s.scrollLeft + s.clientWidth / 2; let best = 0, near = 1e9;
    for (const [i, f] of [...s.children].entries()) {
      const k = (f.offsetLeft + f.clientWidth / 2 - mid) / f.clientWidth, d = Math.abs(k);
      if (d < near) { near = d; best = i; }
      if (d > 1.6 || still()) { f.firstChild.style.transform = ''; continue; }
      const t = Math.max(-1, Math.min(1, k));
      f.firstChild.style.transformOrigin = t < 0 ? '100% 50%' : '0% 50%';
      f.firstChild.style.transform = `perspective(1600px) rotateY(${(-t * 62).toFixed(2)}deg)`;
      f.firstChild.style.filter = `brightness(${(1 - Math.min(1, d) * 0.55).toFixed(3)})`;
    }
    if (best !== at || !box.dataset.on) {
      at = best; box.dataset.on = 1;
      box.querySelector('.c-what').textContent = label(pages[at]);
      box.querySelector('.c-count').textContent = `${at + 1} of ${pages.length}`;
      box.querySelector('.c-back').disabled = at === 0; box.querySelector('.c-next').disabled = at === pages.length - 1;
      const strip = box.querySelector('.c-strip');
      [...strip.children].forEach((b, i) => b.setAttribute('aria-current', i === at));
      const b = strip.children[at]; strip.scrollTo({ left: b.offsetLeft - strip.clientWidth / 2 + b.clientWidth / 2, behavior: still() ? 'instant' : 'smooth' });
      say('');
    }
  };
  // A pad turns pages too, and nothing of it reaches the game.
  const pad = () => {
    if (!box) return;
    raf = requestAnimationFrame(pad);
    if (!HM.input) return;
    const p = HM.input.poll(1)[0], b = p & 65535, hit = b & ~held | p >>> 16; held = b;
    if (hit & (BTN.left | BTN.up)) go(at - 1);
    if (hit & (BTN.right | BTN.down | BTN.hit)) go(at + 1);
    if (hit & (BTN.special | BTN.dodge | BTN.start | BTN.jump)) leaving = true;
    if (leaving && !b) close();
  };
  const keys = (e) => {
    if (!box) return;
    const on = /^(BUTTON)$/.test(e.target.tagName) && (e.code === 'Enter' || e.code === 'Space');
    e.stopImmediatePropagation();
    if (e.code === 'Tab') {
      const f = [...box.querySelectorAll('button:not(:disabled):not([hidden])')], i = f.indexOf(document.activeElement);
      e.preventDefault(); (f[(i + (e.shiftKey ? f.length - 1 : 1) + (i < 0 && e.shiftKey ? 1 : 0)) % f.length] || box).focus(); return;
    }
    const to = { ArrowLeft: at - 1, ArrowUp: at - 1, PageUp: at - 1, ArrowRight: at + 1, ArrowDown: at + 1, PageDown: at + 1, Space: at + 1, Home: 0, End: pages.length - 1 }[e.code];
    if (e.code === 'Escape') { e.preventDefault(); close(); } else if (to != null && !on) { e.preventDefault(); if (!e.repeat) go(to); }
  };
  let opening = false;
  const open = async () => {
    // One reader, however often it is asked for while the pages still dry.
    if (box || opening || !pages.length) return;
    opening = true;
    HM.ex.away();
    [at, held, leaving] = [0, ~0, false];
    await Promise.all(pages.map((p) => p.done));
    opening = false;
    const pic = (p, i, big) => el('img', { src: p.url, alt: p.kind === 'story' && p.name ? p.name : label(p), draggable: false, decoding: 'async', loading: big && i > 2 ? 'lazy' : 'eager' });
    box = el('div', { id: 'comic', role: 'dialog', tabIndex: -1, ariaLabel: `Issue ${issue}` },
      el('header', {}, el('strong', {}, `Issue ${issue}`), el('span', { className: 'c-what', role: 'status' }), el('span', { className: 'c-say', role: 'status' }),
        el('button', { type: 'button', className: 'c-save', hidden: true, onclick: () => save(false) }, 'Save page'), el('button', { type: 'button', className: 'c-save go', hidden: true, onclick: () => save(true) }, 'Save comic'), el('button', { type: 'button', onclick: () => close() }, 'Close')),
      el('div', { className: 'c-view' }, el('div', { className: 'c-run', onscroll: () => { cancelAnimationFrame(hang.f); hang.f = requestAnimationFrame(hang); } }, ...pages.map((p, i) => el('figure', {}, pic(p, i, true))))),
      el('footer', {}, el('button', { type: 'button', className: 'c-back', ariaLabel: 'Previous page', onclick: () => go(at - 1) }, '‹'), el('div', { className: 'c-strip' }, ...pages.map((p, i) => el('button', { type: 'button', ariaLabel: `Page ${i + 1}, ${label(p)}`, onclick: () => go(i) }, pic(p, i, false)))), el('button', { type: 'button', className: 'c-next', ariaLabel: 'Next page', onclick: () => go(at + 1) }, '›'), el('span', { className: 'c-count' })));
    $('#stage').append(box); HM.comic.open = true;
    for (const b of box.querySelectorAll('[ariaLabel]')) b.removeAttribute('ariaLabel');
    box.focus({ preventScroll: true }); hang(); cancelAnimationFrame(raf); pad();
    const mine = box; saver = saver || await way();
    if (saver && box === mine) box.querySelectorAll('.c-save').forEach((b) => { b.hidden = false; });
  };
  const close = () => { if (!box) return; box.remove(); box = null; HM.comic.open = false; cancelAnimationFrame(raf); $('#game').focus({ preventScroll: true }); };
  addEventListener('keydown', keys, true);
  addEventListener('resize', () => { if (box) go(at, false); });
  $('#read').addEventListener('click', () => { open(); });
  HM.comic = { keep, show: open, close, pdf, open: false, get pages() { return pages; } };
})();
