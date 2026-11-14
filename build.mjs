// Stitches the sources into one self-contained page.
//   node build.mjs            -> index.html (open it in any browser)
//   node build.mjs <path>     -> also writes a body-only fragment to <path>
import { readFileSync, writeFileSync } from 'node:fs';
const src = f => readFileSync(new URL('./src/' + f, import.meta.url), 'utf8');
const js = ['stitch', 'art', 'scenery', 'props', 'level', 'audio', 'game', 'render', 'main'].map(f => src(f + '.js')).join('\n');
const page = src('page.html');
const head = page.slice(0, page.indexOf('<div id="stage">'));
const body = page.slice(page.indexOf('<div id="stage">'));
const script = '<script>\n(function(){\n' + js + '\n})();\n</script>\n';
writeFileSync(new URL('./index.html', import.meta.url),
  '<!doctype html>\n<html lang="en">\n<head>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover, user-scalable=no">\n' +
  head + '</head>\n<body>\n' + body + script + '</body>\n</html>\n');
if (process.argv[2]) writeFileSync(process.argv[2], page + script);
console.log('built', (js.length / 1024).toFixed(1) + ' kB of script');
