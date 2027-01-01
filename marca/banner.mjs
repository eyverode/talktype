// README banner: an HTML page drawn frame by frame and saved as an animated WebP (1280×400, loops for ever).
// node marca/banner.mjs marca/banner.html?lang=en .github/banner-en.webp
// Needs Chrome, ffmpeg and Playwright (npm i --no-save playwright). ROOT is the folder that is served; by default, this repository.
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { readFileSync, statSync } from 'node:fs';
import http from 'node:http';
import { resolve, relative } from 'node:path';
import { chromium } from 'playwright';

const [page, out] = process.argv.slice(2), [file, query = ''] = page.split('?'), FPS = 20;
const root = resolve(process.env.ROOT || new URL('..', import.meta.url).pathname.replace(/^\/(\w:)/, '$1'));
const TYPES = { html: 'text/html', js: 'text/javascript', svg: 'image/svg+xml' };
const server = http.createServer((q, r) => {
  const f = resolve(root, '.' + decodeURIComponent(q.url.split('?')[0]));
  try { r.setHeader('content-type', TYPES[f.split('.').pop()] || 'application/octet-stream'); r.end(readFileSync(f)); } catch { r.writeHead(404).end(); }
}).listen(0, '127.0.0.1');
await once(server, 'listening');
const browser = await chromium.launch({ channel: 'chrome' });
try {
  const p = await browser.newPage({ viewport: { width: 1280, height: 400 } });
  await p.goto(`http://127.0.0.1:${server.address().port}/${relative(root, resolve(file)).replaceAll('\\', '/')}?${query}`);
  await p.evaluate(() => listo);
  const frames = await p.evaluate(fps => Math.round(DUR * fps), FPS);
  const ff = spawn('ffmpeg', ['-v', 'error', '-y', '-f', 'image2pipe', '-c:v', 'png', '-framerate', String(FPS), '-i', '-', '-c:v', 'libwebp_anim', '-lossless', '0', '-q:v', '82', '-compression_level', '5', '-loop', '0', '-pix_fmt', 'yuva420p', out], { stdio: ['pipe', 'inherit', 'inherit'] });
  for (let i = 0; i < frames; i++) {
    const png = await p.evaluate(t => { render(t); return document.querySelector('canvas').toDataURL('image/png').split(',')[1]; }, i / FPS);
    if (!ff.stdin.write(Buffer.from(png, 'base64'))) await once(ff.stdin, 'drain');
  }
  ff.stdin.end();
  const [code] = await once(ff, 'close');
  if (code) throw new Error('ffmpeg ' + code);
  console.log(out, statSync(out).size);
} finally { await browser.close(); server.close(); }
