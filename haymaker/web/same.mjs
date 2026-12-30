// Does the page fight the same fight as the bench? Bots play every stage natively, and
// the WebAssembly plays the same buttons again. Any bit that differs is found.
//   node web/same.mjs [web/dist/haymaker.wasm] [target/quick/haymaker]
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { tmpdir } from 'node:os';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const [wasm = join(root, 'web/dist/haymaker.wasm'), bench = join(root, 'target/quick/haymaker')] = process.argv.slice(2);
const game = process.env.HAYMAKER_GAME || process.env.GAME || 'tidebreakers', env = { ...process.env, HAYMAKER_GAME: game };
const names = (d) => readdirSync(join(root, 'games', game, d)).map((f) => f.replace(/\.jsonc$/, ''));
const heroes = names('fighters').filter((f) => /"hero"\s*:\s*true/.test(readFileSync(join(root, 'games', game, 'fighters', f + '.jsonc'), 'utf8')));
const none = new Proxy({}, { get: () => () => 0 });
const mod = await WebAssembly.compile(readFileSync(wasm));
const dir = mkdtempSync(join(tmpdir(), 'same-'));
let bad = 0;
names('stages').forEach((stage, n) => {
  const who = [heroes[n % heroes.length], ...(n % 2 ? [heroes[(n + 1) % heroes.length]] : [])].join('+'), file = join(dir, stage + '.json');
  execFileSync(bench, ['record', file, stage, who, String(n + 7)], { env, cwd: root });
  // A fresh one each time: nothing of the last fight may help this one.
  const ex = new WebAssembly.Instance(mod, { env: none, gl: none }).exports, b = readFileSync(file), p = ex.alloc(b.length);
  new Uint8Array(ex.memory.buffer, p, b.length).set(b);
  const r = ex.replay(p, b.length);
  console.log(`${stage.padEnd(12)} ${who.padEnd(16)} ${r === 0 ? `the same for ${JSON.parse(b).ticks} ticks` : r < 0 ? 'cannot be read' : `NOT THE SAME by tick ${r}`}`);
  bad += r !== 0;
});
rmSync(dir, { recursive: true });
process.exit(bad ? 1 : 0);
