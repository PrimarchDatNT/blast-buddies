// Browser smoke test: an offline round, then an online round with two
// players and a bot. Needs a running server and playwright-core:
//   BB_ADDR=127.0.0.1:8090 BB_PASSWORD=test target/release/bb-server &
//   PLAYWRIGHT=/path/to/playwright-core node scripts/e2e.mjs http://127.0.0.1:8090 test [shots-dir]
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const { chromium } = require(process.env.PLAYWRIGHT || 'playwright-core');
const [url = 'http://127.0.0.1:8090', password = '', shots = ''] = process.argv.slice(2);

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const net = (page) => page.evaluate(() => window.blastBuddies.net());
const state = (page) => page.evaluate(() => JSON.parse(window.blastBuddies.app.debug_json()));
const shot = async (page, name) => shots && page.screenshot({ path: `${shots}/${name}.png` });
let failures = 0;
const check = (ok, msg) => {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${msg}`);
  if (!ok) failures++;
};

/// The menu's controls: the kind of game (0 each for themselves, 1 two teams,
/// 2 boss, 3 alone), the map by its place in the deck, how many bots.
const pickMode = (page, i) => page.click(`#off-mode button:nth-child(${i + 1})`);
const pickMap = (page, i) => page.click(`#maps button:nth-child(${i + 1})`);
async function pickBots(page, n) {
  for (let has; (has = +(await page.textContent('#bots'))) !== n; ) await page.click(has < n ? '#bots-more' : '#bots-less');
}

async function hold(page, key, ms) {
  await page.keyboard.down(key);
  await sleep(ms);
  await page.keyboard.up(key);
}

/// Waits out the countdown.
async function waitPlaying(page) {
  for (let i = 0; i < 100; i++) {
    if ((await state(page)).phase === 'Playing') return;
    await sleep(100);
  }
  throw new Error('round never started');
}

const browser = await chromium.launch();
const errors = [];
/// Lets a test cut the data channel without closing it, as a dead network
/// path would: with `window.deaf` set nothing goes in or out.
function cuttable() {
  const proto = window.RTCDataChannel.prototype;
  const { set } = Object.getOwnPropertyDescriptor(proto, 'onmessage');
  Object.defineProperty(proto, 'onmessage', { set(fn) { set.call(this, (e) => window.deaf || fn(e)); } });
  const { send } = proto;
  proto.send = function (bytes) { if (!window.deaf) send.call(this, bytes); };
}
const newPage = async (init = cuttable) => {
  const ctx = await browser.newContext({ viewport: { width: 1000, height: 820 } });
  const page = await ctx.newPage();
  await page.addInitScript(init);
  // Focus in a password field makes Chrome turn on macOS Secure Input, which stops Vietnamese input
  // methods in every app on the machine, even when the browser is headless. Changing its type is not
  // enough, Chrome remembers that it was a password field, so a new text field takes its place.
  await page.addInitScript(() => addEventListener('DOMContentLoaded', () => {
    const old = document.querySelector('#password');
    const { id, value, placeholder } = old;
    old.replaceWith(Object.assign(document.createElement('input'), { id, value, placeholder }));
  }));
  page.on('pageerror', (e) => errors.push(String(e)));
  // a map may have no picture yet: the backdrop check above looks into that
  page.on('console', (m) => m.type() === 'error' && !m.location().url.includes('/assets/bg/') && errors.push(m.text()));
  await page.goto(url);
  await page.waitForFunction(() => window.blastBuddies);
  return page;
};

// ---- a slow line: the menu does not wait for the pictures, a round waits for its own ----
{
  const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
  const page = await ctx.newPage();
  page.on('pageerror', (e) => errors.push(String(e)));
  let arrive;
  const held = new Promise((r) => (arrive = r));
  const asked = {};
  await page.route(/\/assets\/[^/]+\.webp(\?here)?$/, async (route) => {
    const name = route.request().url().split('/').pop();
    asked[name] = (asked[name] ?? 0) + 1;
    if (name === 'items.webp' && asked[name] === 1) return route.abort();
    if (name === 'heroes.webp') await held;
    await route.continue();
  });
  const drawn = () => page.waitForFunction(() => !document.querySelector('#maps canvas:not(.done)'), null, { timeout: 8000 }).then(() => true, () => false);
  await page.goto(url);
  await page.waitForFunction(() => window.blastBuddies);
  check(await drawn(), 'slow line: the menu stands, with its maps, before the heroes have come');
  check(!asked['crab.webp'], 'slow line: the bosses come last');
  await page.click('#play-offline');
  await sleep(300);
  const label = await page.textContent('#play-offline');
  check(/^Đang tải ảnh \d+\/\d+$/.test(label) && !(await page.evaluate(() => blastBuddies.app.in_game())), `slow line: a round waits for its pictures and says so (${label})`);
  await page.click('#off-mode button:nth-child(3)');
  check(await drawn(), 'slow line: the bosses come at once when their cards are out');
  await page.click('#off-mode button:nth-child(1)');
  arrive();
  check(await page.waitForFunction(() => blastBuddies.app.in_game(), null, { timeout: 8000 }).then(() => true, () => false), 'slow line: it starts by itself once they are there');
  check(asked['items.webp'] === 1 && asked['items.webp?here'] === 1, `slow line: a picture that failed is asked for again, from the page's own address (${Object.keys(asked).filter((n) => n.startsWith('items'))})`);
  await ctx.close();
}

// ---- the picture behind the frame ----
{
  // stand-ins, so that the checks do not hang on the pictures themselves
  const dot = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==', 'base64');
  /// A menu with `serve` deciding for each picture: { delay, broken }.
  const menu = async (serve = () => ({}), options = {}) => {
    const ctx = await browser.newContext({ viewport: { width: 1000, height: 820 }, ...options });
    const page = await ctx.newPage();
    const asked = [];
    await page.route('**/assets/bg/*', async (route) => {
      const file = route.request().url().split('/').pop();
      asked.push(file);
      const { delay = 0, broken = false } = serve(file);
      await sleep(delay);
      await (broken ? route.fulfill({ status: 404 }) : route.fulfill({ contentType: 'image/png', body: dot }));
    });
    page.on('pageerror', (e) => errors.push(String(e)));
    // every frame: how much of the paper is covered, and whether a picture
    // that could be seen was swapped for another
    await page.addInitScript(() => {
      window.seen = { least: 1, swaps: 0 };
      const last = new Map();
      const look = () => {
        let paper = 1;
        for (const d of document.querySelectorAll('.backdrop')) {
          const opacity = +getComputedStyle(d).opacity;
          const image = d.style.backgroundImage;
          const [was, at] = last.get(d) ?? [image, 0];
          if (was !== image && at > 0.05) window.seen.swaps++;
          last.set(d, [image, opacity]);
          if (image) paper *= 1 - opacity;
        }
        window.seen.least = Math.min(window.seen.least, 1 - paper);
        requestAnimationFrame(look);
      };
      requestAnimationFrame(look);
    });
    await page.goto(url);
    await page.waitForFunction(() => window.blastBuddies);
    const pick = (index) => pickMap(page, index);
    /// The pictures in view, by file name, once all fading is over.
    const behind = async () => {
      await sleep(600);
      return page.$$eval('.backdrop', (all) => all.filter((d) => +getComputedStyle(d).opacity > 0).map((d) => d.style.backgroundImage.split('/').pop().slice(0, 2)));
    };
    const watch = () => page.evaluate(() => (window.seen = { least: 1, swaps: 0 }));
    const seen = () => page.evaluate(() => window.seen);
    return { page, asked, pick, behind, watch, seen, close: () => ctx.close() };
  };

  let m = await menu();
  check(String(await m.behind()) === '01' && m.asked.length === 1, `backdrop: only the picked map's picture is fetched (${m.asked})`);
  await m.pick(1);
  check(String(await m.behind()) === '02' && m.asked.length === 2, `backdrop: it follows the map (${m.asked})`);
  await m.close();

  // back to the picture on show while the next one is still on its way
  m = await menu((file) => ({ delay: file.startsWith('02') ? 700 : 0 }));
  await m.behind();
  await m.watch();
  await m.pick(1);
  await sleep(100);
  await m.pick(0);
  await sleep(900);
  const back = { ...(await m.seen()), view: String(await m.behind()), loads: m.asked.filter((f) => f.startsWith('01')).length };
  check(back.view === '01' && back.loads === 1 && back.least > 0.99,
    `backdrop: going back to the shown map neither reloads nor flashes (${JSON.stringify(back)})`);
  await m.close();

  // a picture that failed to load is asked for again the next time round
  let broken = true;
  m = await menu(() => ({ broken }));
  check(String(await m.behind()) === '', 'backdrop: a missing picture leaves the plain page');
  broken = false;
  await m.pick(0);
  check(String(await m.behind()) === '01', 'backdrop: a failed picture is tried again');
  await m.close();

  // one map after another, faster than the fade
  m = await menu();
  await m.behind();
  await m.watch();
  for (const i of [1, 2]) {
    await m.pick(i);
    await sleep(150);
  }
  const quick = { view: String(await m.behind()), ...(await m.seen()) };
  check(quick.view === '03' && quick.swaps === 0 && quick.least > 0.99,
    `backdrop: quick changes never swap a picture in view (${JSON.stringify(quick)})`);
  for (let i = 0; i < 12; i++) await m.pick(i % 4);
  await m.behind();
  check((await m.page.locator('.backdrop').count()) === 1, 'backdrop: old layers are cleared away');
  await m.close();

  m = await menu(() => ({}), { reducedMotion: 'reduce' });
  for (const i of [1, 2, 3]) {
    await m.pick(i);
    await sleep(100);
  }
  check(String(await m.behind()) === '06' && (await m.page.locator('.backdrop').count()) === 1, 'backdrop: without motion too');
  await m.close();
}

// ---- offline ----
{
  const page = await newPage();
  await shot(page, '1-menu');
  await page.fill('#name', 'Tester');
  await page.click('#heroes button:nth-child(4)');
  check(await page.evaluate(() => { const c = document.querySelector('#my-card .tcard'); return c.textContent.startsWith('Bíp') && !c.getAnimations().length; }),
    'menu: the card in hand is the picked hero at once, without turning over');
  await page.hover('#heroes button:nth-child(8)');
  check(await page.waitForFunction(() => { const lit = [...document.querySelectorAll('.tcard > .glass')].filter((g) => +getComputedStyle(g, '::after').opacity > 0.5); return lit.length === 1 && lit[0].parentElement.textContent === 'Cam'; }, null, { timeout: 2000 }).then(() => true, () => false)
    && await page.evaluate(() => [...document.querySelectorAll('.tcard')].every((c) => c.querySelector('.glass'))), 'menu: every card is under glass, which shimmers under the pointer only');
  const still = () => page.$eval('#my-card .tcard', (c) => { const g = c.querySelector('.glass'); return [getComputedStyle(c).transform, getComputedStyle(g, '::before').transform, getComputedStyle(g, '::after').opacity, c.getAttribute('style')].join('|'); });
  await page.waitForFunction(() => !document.querySelector('#my-card').getAnimations({ subtree: true }).length);
  const calm = await still();
  await page.hover('#my-card');
  await page.waitForTimeout(300);
  check(await still() === calm, 'menu: the card in hand keeps still under the pointer');
  await page.click('#any-hero');
  check(await page.evaluate(() => { const h = JSON.parse(localStorage.getItem('blast-buddies')).hero; return h !== 3 && document.querySelector('#heroes').children[h].matches('.on'); }), 'menu: the face-down card picks another hero');
  check(await page.waitForFunction(() => !document.querySelector('#maps canvas:not(.done)') && [...document.images].every((i) => i.complete && i.naturalWidth), null, { timeout: 8000 }).then(() => true, () => false),
    'menu: every card has its picture');
  for (const [width, height] of [[1280, 720], [1100, 700], [1920, 1080]]) {
    await page.setViewportSize({ width, height });
    const out = await page.$$eval('#menu *', (all) => all.filter((e) => {
      const r = e.getBoundingClientRect(), m = e.closest('#menu').getBoundingClientRect();
      return r.width && (r.left < 0 || r.right > innerWidth || r.top < m.top || r.bottom > m.bottom);
    }).map((e) => e.className || e.tagName));
    check(out.length === 0, `menu: all of it fits a ${width}x${height} window (${out.slice(0, 3)})`);
  }
  await page.click('#skins button:nth-child(3)');
  check(await page.evaluate(() => JSON.parse(localStorage.getItem('blast-buddies')).skin === 2), 'menu: the picked bomb is remembered');
  check(await page.evaluate(async () => (await fetch('assets/heroes.webp')).headers.get('cache-control') === 'no-cache'), 'menu: the browser asks for new pictures after an update');
  // Mun, whom the game draws without any picture
  await page.click('#heroes button:nth-child(18)');
  await page.click('#play-offline');
  await waitPlaying(page);
  const before = (await state(page)).players[0];
  // Spawn 1 is the top-left corner: down then right are open lanes.
  await hold(page, 'ArrowDown', 300);
  const after = (await state(page)).players[0];
  check(after.y > before.y, `offline: holding ↓ moves the player (${before.y} → ${after.y})`);
  const seen = await page.evaluate(() => {
    const c = document.querySelector('#game'), me = JSON.parse(window.blastBuddies.app.debug_json()).players[0];
    const cell = (c.width / (60 + 23 * 48)) * 48, [x, y] = [me.x, me.y].map((v) => v / 1024);
    const { data } = c.getContext('2d').getImageData((30 / 48 + x - 0.6) * cell, (102 / 48 + y - 1.1) * cell, 1.2 * cell, 1.2 * cell);
    const like = (r, g, b) => { let n = 0; for (let i = 0; i < data.length; i += 4) n += Math.abs(data[i] - r) + Math.abs(data[i + 1] - g) + Math.abs(data[i + 2] - b) < 24; return n / (data.length / 4); };
    return { coat: like(6, 5, 7), eyes: like(255, 254, 208) };
  });
  check(seen.coat > 0.25 && seen.eyes > 0.005, `offline: Mun stands there, black with two eyes (${(seen.coat * 100).toFixed(0)}% coat, ${(seen.eyes * 100).toFixed(1)}% eyes)`);
  const bombsBefore = (await state(page)).bombs;
  await page.keyboard.press('Space');
  await sleep(50);
  check((await state(page)).bombs > bombsBefore, 'offline: a quick Space tap places a bomb');
  await hold(page, 'ArrowUp', 400);
  await hold(page, 'ArrowRight', 500);
  await sleep(2500);
  await shot(page, '2-offline');
  const s = await state(page);
  check(s.players.filter((p) => p.alive).length >= 2, `offline: bots are alive and playing (tick ${s.tick})`);
  await page.keyboard.press('Escape');
  await sleep(100);
  check(await page.isVisible('#menu'), 'offline: Esc returns to the menu');
  await page.context().close();
}

// ---- saved scenery ----
{
  const page = await newPage(() => {
    window.canvases = [];
    const { createElement } = Document.prototype;
    Document.prototype.createElement = function (...a) {
      const e = createElement.apply(this, a);
      if (e instanceof HTMLCanvasElement) window.canvases.push(e);
      return e;
    };
    window.glows = 0;
    window.slow = new Set();
    const proto = CanvasRenderingContext2D.prototype;
    const { drawImage } = proto;
    proto.drawImage = function (img, ...a) {
      if (this.canvas.id === 'game' && img instanceof HTMLCanvasElement) {
        window.glows += a[2] > img.width;
        if (this.imageSmoothingQuality !== 'low') window.slow.add('a canvas laid down with the slow filter');
      }
      return drawImage.call(this, img, ...a);
    };
    const { get, set } = Object.getOwnPropertyDescriptor(proto, 'shadowBlur');
    Object.defineProperty(proto, 'shadowBlur', { get, set(v) {
      if (this.canvas.id === 'game' && v > 8) window.slow.add('a wide blur at full size');
      set.call(this, v);
    } });
  });
  await pickMap(page, 1);
  await pickBots(page, 7);
  await page.click('#play-offline');
  await waitPlaying(page);
  const { crates } = await state(page);
  for (let i = 0; i < 100 && (await state(page)).crates > crates - 3; i++) await sleep(100);
  const left = (await state(page)).crates;
  check(left < crates, `scenery: bots broke crates (${crates} → ${left})`);
  const { glows, slow } = await page.evaluate(() => ({ glows: window.glows, slow: [...window.slow] }));
  check(glows > 0 && !slow.length, `scenery: blasts glow without slow drawing (${glows} glows${slow.map((x) => ', ' + x).join('')})`);
  // The same moment drawn from the saved rows, then again after a change of
  // size has made the game draw every row anew.
  const r = await page.evaluate(() => {
    const { app } = window.blastBuddies;
    const c = document.querySelector('#game');
    const t = performance.now();
    const pixels = () => {
      app.frame(t);
      return c.getContext('2d').getImageData(0, 0, c.width, c.height).data;
    };
    // strokes and pictures: every map's walls and crates are pictures now
    const proto = CanvasRenderingContext2D.prototype;
    const { stroke, drawImage } = proto;
    let strokes = 0;
    proto.stroke = function (...a) { strokes++; return stroke.apply(this, a); };
    proto.drawImage = function (...a) { strokes++; return drawImage.apply(this, a); };
    app.frame(t);
    const saved = pixels();
    const drawn = strokes / 2;
    const { width } = c;
    c.width = width + 1;
    app.frame(t);
    c.width = width;
    const fresh = pixels();
    proto.stroke = stroke;
    proto.drawImage = drawImage;
    const anew = strokes - 2 * drawn;
    // what a crash of the browser's graphics process does to a canvas
    for (const h of window.canvases) {
      h.width = h.width;
      h.dispatchEvent(new Event('contextrestored'));
    }
    const restored = pixels();
    const off = (a) => a.reduce((n, v, i) => n + (Math.abs(v - fresh[i]) > 16), 0);
    return { off: off(saved), lost: off(restored), drawn, anew };
  });
  check(r.off === 0, `scenery: the saved walls and crates look like freshly drawn ones (${r.off} values off)`);
  check(r.lost === 0, `scenery: it comes back after the browser wiped its canvases (${r.lost} values off)`);
  check(r.drawn < r.anew / 4, `scenery: standing walls and crates are not drawn again (${r.drawn} strokes and pictures, ${r.anew} for two fresh drawings)`);
  await page.context().close();
}

// ---- offline boss round ----
{
  const page = await newPage();
  await pickMode(page, 2);
  await pickMap(page, 1);
  const picked = () => page.$eval('#maps .on', (c) => c.title);
  const bossMap = await picked();
  await pickBots(page, 1);
  await page.click('#play-offline');
  await waitPlaying(page);
  const s = await state(page);
  check(s.boss && s.wave === 1 && s.monsters >= 5 && s.players.length === 2 && s.players.every((p) => p.team === 0),
    `offline boss: map ${bossMap}, 2 teammates against ${s.monsters} monsters`);
  await sleep(1500);
  await shot(page, '2b-boss');
  await page.keyboard.press('Escape');
  await page.reload();
  await page.waitForFunction(() => window.blastBuddies);
  check((await picked()) === bossMap, `menu: ${bossMap} is still picked after a reload`);
  await page.context().close();
}

// ---- alone on the practice ground ----
{
  const page = await newPage();
  await pickMode(page, 3);
  check((await page.locator('#maps button').count()) === 1 && !(await page.isVisible('#bots-row')), 'menu: the practice ground is one map, without bots');
  check(await page.$$eval('#room-map option', (all) => all.length > 20 && all.every((o) => o.textContent !== 'Sân Tập')), 'menu: it is not among the maps of a room');
  await page.click('#play-offline');
  await waitPlaying(page);
  let s = await state(page);
  check(s.players.length === 1 && !s.boss && s.monsters === 0 && s.crates > 40, `practice: alone with ${s.crates} crates`);
  await hold(page, 'ArrowDown', 200);
  await page.evaluate(() => window.blastBuddies.app.give(13));
  await sleep(150);
  const had = (await state(page)).players[0].digs;
  await shot(page, '2c-practice');
  // the bottom row, far from the hero
  const floor = () => page.evaluate(() => { const c = document.querySelector('#game'); return [...c.getContext('2d').getImageData(c.width * 0.5, c.height * 0.93, 1, 1).data].join(); });
  const lit = await floor();
  await page.keyboard.press('KeyF');
  await sleep(400);
  const under = (await state(page)).players[0].layer;
  check(under === 'Under' && (await floor()) === lit, `practice: a digger goes on seeing the map as it was (${under}, ${lit})`);
  await shot(page, '2d-dig');
  await page.keyboard.press('Enter');
  await sleep(100);
  s = await state(page);
  check(had === 1 && s.phase.startsWith('Countdown') && s.players[0].digs === 0, `practice: Enter starts it over with nothing in hand (${had} dig, then ${s.players[0].digs})`);
  await page.keyboard.press('Escape');
  await page.context().close();
}

// ---- online ----
{
  const a = await newPage();
  const b = await newPage();
  let wsSent = 0;
  a.on('websocket', (s) => s.on('framesent', () => wsSent++));
  for (const [page, name] of [[a, 'An'], [b, 'Bình']]) {
    await page.fill('#name', name);
    await page.fill('#password', password);
    await page.click('#connect');
    await page.waitForSelector('#rooms:not([hidden])', { timeout: 5000 });
  }
  check(true, 'online: both players reached the room list');
  await a.fill('#room-name', 'Phòng test');
  await a.click('#create-room');
  await a.waitForSelector('#lobby:not([hidden])');
  await b.waitForSelector('#room-list li.clickable');
  await b.click('#room-list li.clickable');
  await b.waitForSelector('#lobby:not([hidden])');
  await a.click('#add-bot');
  await sleep(200);
  check((await a.locator('#slots li').count()) === 3, 'online: lobby shows 2 players + 1 bot');
  await b.selectOption('#my-skin', '3');
  check(await b.evaluate(() => document.querySelector('#skins .on').textContent === 'Bom C4'), 'online: the menu follows the bomb picked in the lobby');
  // Bình drops out of the room and comes back: a new slot on the server
  await b.evaluate(() => document.querySelector('#disconnect').click());
  await b.waitForSelector('#menu:not([hidden])');
  await b.click('#connect');
  await b.waitForSelector('#room-list li.clickable');
  await b.click('#room-list li.clickable');
  await b.waitForSelector('#lobby:not([hidden])');
  await sleep(200);
  await shot(a, '3-lobby');
  await a.click('#start');
  await waitPlaying(a);
  await waitPlaying(b);

  check((await net(a)) === 'rtc' && (await net(b)) === 'rtc', 'online: both play over the data channel');
  const quiet = wsSent;
  const meA = (await state(a)).me;
  const meB = (await state(b)).me;
  check((await state(a)).players[meB].skin === 3, 'online: An sees the bombs Bình picked, after a reconnect too');
  const start = (await state(a)).players[meA];
  await hold(a, 'ArrowDown', 400);
  await sleep(400);
  const predicted = (await state(a)).players[meA];
  const seenByB = (await state(b)).players[meA];
  check(predicted.y > start.y, `online: An moves on its own screen (${start.y} → ${predicted.y})`);
  check(Math.abs(seenByB.y - predicted.y) < 64 && seenByB.x === predicted.x,
    `online: Bình sees An where An predicted (${seenByB.y} vs ${predicted.y})`);
  const bombsBefore = (await state(a)).bombs;
  await b.keyboard.press('Space');
  await sleep(300);
  check((await state(a)).bombs > bombsBefore, "online: Bình's quick tap places a bomb An can see");
  await sleep(2200);
  const sa = await state(a);
  check(sa.ping !== null && sa.ping < 50, `online: ping on localhost ${sa.ping?.toFixed(1)} ms`);
  check(wsSent > quiet, 'online: the WebSocket is kept awake while the game uses the channel');
  check(sa.pending < 20, `online: unacknowledged inputs stay low (${sa.pending})`);
  await shot(a, '4-online-a');
  await shot(b, '5-online-b');
}

// ---- the data channel dies, or was never there ----
{
  const d = await newPage();
  const e = await newPage(() => delete window.RTCPeerConnection);
  for (const [page, name] of [[d, 'Dũng'], [e, 'Én']]) {
    await page.fill('#name', name);
    await page.fill('#password', password);
    await page.click('#connect');
    await page.waitForSelector('#rooms:not([hidden])', { timeout: 5000 });
  }
  await d.fill('#room-name', 'Mất kênh');
  await d.click('#create-room');
  await d.waitForSelector('#lobby:not([hidden])');
  await e.locator('#room-list li.clickable', { hasText: 'Mất kênh' }).click();
  await e.waitForSelector('#lobby:not([hidden])');
  await d.click('#start');
  await waitPlaying(d);
  await waitPlaying(e);
  check((await net(d)) === 'rtc' && (await net(e)) === 'ws', 'fallback: a page without RTCPeerConnection plays over the WebSocket');

  const cut = Date.now();
  await d.evaluate(() => (window.deaf = true));
  await d.waitForFunction(() => window.blastBuddies.net() === 'ws', null, { timeout: 5000 });
  const took = Date.now() - cut;
  check(took < 2000, `fallback: a dead channel is dropped mid-round after ${took} ms`);
  const me = (await state(d)).me;
  const from = (await state(e)).players[me];
  await hold(d, 'ArrowDown', 400);
  await sleep(400);
  const mine = (await state(d)).players[me];
  const seen = (await state(e)).players[me];
  check(seen.y > from.y && seen.x === mine.x && Math.abs(seen.y - mine.y) < 64,
    `fallback: Én still sees Dũng move (${from.y} → ${seen.y}, Dũng has ${mine.y})`);

  // Dũng stands on a bomb of his own, which ends the round
  await d.evaluate(() => (window.deaf = false));
  await d.keyboard.press('Space');
  await d.waitForSelector('#lobby:not([hidden])', { timeout: 30000 });
  await d.click('#start');
  await waitPlaying(d);
  check((await net(d)) === 'rtc', 'fallback: the channel is opened again at the next round');
  await d.context().close();
  await e.context().close();
}

// ---- online boss round, alone ----
{
  const c = await newPage();
  await c.fill('#name', 'Cường');
  await c.fill('#password', password);
  await c.click('#connect');
  await c.waitForSelector('#rooms:not([hidden])', { timeout: 5000 });
  await c.fill('#room-name', 'Đánh boss');
  await c.click('#create-room');
  await c.waitForSelector('#lobby:not([hidden])');
  const boss = await c.$eval('#room-map optgroup:last-child option', (o) => o.value);
  await c.selectOption('#room-map', boss);
  await c.waitForSelector('#boss-note:not([hidden])');
  check(await c.isHidden('#team-pick'), 'online boss: a boss map hides the team choice');
  await c.click('#start');
  await waitPlaying(c);
  await sleep(1000);
  const s = await state(c);
  check(s.boss && s.monsters >= 5 && s.players.length === 1, `online boss: one player starts against ${s.monsters} monsters`);
  await shot(c, '6-online-boss');
  await c.keyboard.press('Space');
  await sleep(500);
  const heard = await c.evaluate(() => window.blastBuddies.sfx.log.map((p) => p[0]));
  check(heard.filter((n) => n === 'go').length === 1 && heard.includes('place'), `sound: the start and a bomb are heard (${heard.join(' ')})`);
}

check(errors.length === 0, `no page errors${errors.length ? ': ' + errors.join(' | ') : ''}`);
await browser.close();
process.exit(failures ? 1 : 0);
