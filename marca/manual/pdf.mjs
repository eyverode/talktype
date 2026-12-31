// Prints manual.html to PDF. Run: node pdf.mjs <path to playwright/index.mjs> (needs Chrome)
import http from 'node:http'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
const here = path.dirname(fileURLToPath(import.meta.url)), root = path.resolve(here, '../..')
const { chromium } = await import(process.argv[2] ? pathToFileURL(process.argv[2]) : 'playwright')
const types = { '.html': 'text/html', '.svg': 'image/svg+xml', '.woff2': 'font/woff2' }
const server = http.createServer((q, r) => {
  const f = path.join(root, new URL(q.url, 'http://x').pathname)
  if (!f.startsWith(root) || !fs.existsSync(f)) return r.writeHead(404).end()
  r.writeHead(200, { 'content-type': types[path.extname(f)] || 'application/octet-stream' })
  fs.createReadStream(f).pipe(r)
}).listen(0, '127.0.0.1')
await new Promise(ok => server.once('listening', ok))
const browser = await chromium.launch({ channel: 'chrome' })
try {
  for (const [query, file] of [['', 'talktype-guidelines.pdf'], ['?es', 'talktype-manual.pdf']]) {
    const page = await browser.newPage({ viewport: { width: 1600, height: 900 } })
    page.on('pageerror', e => { throw e })
    await page.goto(`http://127.0.0.1:${server.address().port}/marca/manual/manual.html${query}`)
    await page.waitForSelector('[data-listo]', { state: 'attached', timeout: 15000 })
    await page.pdf({ path: path.join(here, file), preferCSSPageSize: true, printBackground: true })
    if (process.argv[3]) await page.screenshot({ path: path.join(process.argv[3], file.replace('.pdf', '.png')), fullPage: true })
  }
} finally { await browser.close(); server.close() }
