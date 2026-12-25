// A second copy of the engine, for jobs that would drop frames: rendering
// songs and sound effects, and sculpting bodies.
'use strict';
let ex, reply = null, tracks = {};
const td = new TextDecoder(), te = new TextEncoder();
const S = (p, n) => td.decode(new Uint8Array(ex.memory.buffer, p, n));
const none = new Proxy({}, { get: () => () => 0 });
const env = {
  env_log: (p, n) => postMessage({ log: S(p, n) }),
  env_reply: (p, n) => { const b = new Uint8Array(ex.memory.buffer, p, n).slice(); if (b[0] === 72) postMessage({ id: cur, body: b }, [b.buffer]); else reply = td.decode(b); },
  env_save() {}, snd_play() {}, mus_want() {}, mus_soon() {}, mus_level() {}, mus_duck() {}, pad_rumble() {}, keys_ask() {}, page_keep() {}, snd_mix() {},
  snd_put: (id, l, r, n) => { const f = (p) => new Float32Array(ex.memory.buffer, p, n).slice(); tracks[id] = [f(l), f(r)]; },
};
let cur = 0;
onmessage = async (e) => {
  const m = e.data;
  if (m.wasm) { ex = (await WebAssembly.instantiate(m.wasm, { env, gl: none })).exports; postMessage({ up: true }); return; }
  cur = m.id; reply = null; tracks = {};
  try {
    const b = te.encode(JSON.stringify(m.job)), p = ex.alloc(b.length);
    new Uint8Array(ex.memory.buffer, p, b.length).set(b);
    ex.cmd(p, b.length);
    const r = JSON.parse(reply);
    if (m.job.do === 'sfx') {
      const all = Object.keys(tracks).sort((a, b) => a - b).map((k) => tracks[k]);
      postMessage({ id: m.id, r, tracks: all }, all.flat().map((a) => a.buffer));
      return;
    }
    const quiet = tracks[1] && !tracks[1][0].some((v) => v !== 0);
    const list = [tracks[0], quiet ? null : tracks[1]];
    postMessage({ id: m.id, r, tracks: list }, list.filter(Boolean).flat().map((a) => a.buffer));
  } catch (err) { postMessage({ id: m.id, r: { err: String(err) } }); }
};
