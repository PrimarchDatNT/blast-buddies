// Golden pictures of the client: frames drawn from fixed states at a fixed time
// (every map in every blast style, and the hero, monster and plane sheets), so a
// change that only moves drawing code around can be checked pixel for pixel.
//
//   PLAYWRIGHT=/path/to/playwright-core CHROME=/path/to/chrome \
//     node scripts/render-golden.mjs capture http://127.0.0.1:8099/ DIR
//   ... node scripts/render-golden.mjs compare http://127.0.0.1:8099/ DIR
//
// capture writes DIR/hashes.json and a PNG per picture; compare draws them again
// and lists the pictures whose pixels differ (their new PNG goes next to the old
// one as NAME-now.png), exiting 1 if any does. Run it from the repo root: the
// number of maps is that of maps/*.txt.
import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';

const require = createRequire(import.meta.url);
const { chromium } = require(process.env.PLAYWRIGHT || 'playwright-core');
const [what, url, dir] = process.argv.slice(2);
if (!['capture', 'compare'].includes(what) || !url || !dir) {
  console.error('usage: render-golden.mjs capture|compare URL DIR');
  process.exit(2);
}
const maps = fs.readdirSync('maps').filter((f) => f.endsWith('.txt')).length;
const TIME = 1000;
const STYLES = 4;

const browser = await chromium.launch({ executablePath: process.env.CHROME });
const page = await (await browser.newContext({ viewport: { width: 1400, height: 1000 } })).newPage();
const errors = [];
page.on('pageerror', (e) => errors.push(String(e)));
// the menu does not wait for the pictures, and without them things are drawn as vectors
await page.goto(url, { waitUntil: 'networkidle' });
await page.waitForFunction(() => window.blastBuddies, null, { timeout: 30000 });

// every picture's name, its PNG and an FNV-1a hash of its RGBA pixels
const pictures = await page.evaluate(({ maps, TIME, STYLES }) => {
  const bb = window.blastBuddies;
  const jobs = [];
  for (let m = 0; m < maps; m++) for (let s = 0; s < STYLES; s++) jobs.push([`map${m}-style${s}`, () => bb.blastPreview(m, s, 1, TIME, 8)]);
  jobs.push(['heroes', () => bb.heroSheet(1, TIME)], ['monsters', () => bb.monsterSheet(1, TIME)], ['planes', () => bb.planeSheet(1, TIME)]);
  return jobs.map(([name, draw]) => {
    const c = draw();
    const px = c.getContext('2d').getImageData(0, 0, c.width, c.height).data;
    let h = 0x811c9dc5;
    for (let i = 0; i < px.length; i++) h = Math.imul(h ^ px[i], 0x01000193) >>> 0;
    return { name, hash: `${c.width}x${c.height}:${h.toString(16)}`, png: c.toDataURL('image/png') };
  });
}, { maps, TIME, STYLES });
await browser.close();
if (errors.length) {
  console.error('page errors:', errors);
  process.exit(1);
}

const save = (name, png) => fs.writeFileSync(path.join(dir, `${name}.png`), Buffer.from(png.split(',')[1], 'base64'));
if (what === 'capture') {
  fs.mkdirSync(dir, { recursive: true });
  const hashes = {};
  for (const p of pictures) {
    hashes[p.name] = p.hash;
    save(p.name, p.png);
  }
  fs.writeFileSync(path.join(dir, 'hashes.json'), JSON.stringify(hashes, null, 1));
  console.log(`captured ${pictures.length} pictures in ${dir}`);
} else {
  const was = JSON.parse(fs.readFileSync(path.join(dir, 'hashes.json'), 'utf8'));
  const off = pictures.filter((p) => was[p.name] !== p.hash);
  const missing = Object.keys(was).filter((n) => !pictures.some((p) => p.name === n));
  for (const p of off) save(`${p.name}-now`, p.png);
  if (off.length || missing.length) {
    console.log(`DIFFER: ${off.map((p) => p.name).join(' ')}${missing.length ? ` · missing: ${missing.join(' ')}` : ''}`);
    process.exit(1);
  }
  console.log(`same: all ${pictures.length} pictures match ${dir}`);
}
