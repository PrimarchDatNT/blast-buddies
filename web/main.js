// Menus, lobby and the connection: a WebSocket, and a WebRTC data channel
// for the game. The game itself runs in Rust (pkg/).
import init, { App, portrait as drawPortrait, hero_sheet as heroSheet, monster_sheet as monsterSheet, plane_sheet as planeSheet, bomb_portrait as drawBomb, set_hero_art as setHeroArt, set_item_art as setItemArt, set_sheet as setSheet, set_model as setModel, set_blast_style as setBlast, blast_preview as blastPreview, map_picture as mapPicture } from './pkg/bb_client.js';
import { Sfx, SOUNDS } from './sfx.js';
import { Music, SONGS } from './music.js';

await init();
const cat = JSON.parse(App.catalog());

// ---------- pictures ----------
// Ten megabytes in all, so the menu does not wait for them: they come in the order
// they are needed, and what hangs on them is drawn as they arrive. Without one the
// game draws vectors; a round waits for its own (`enter`).
const BOMB_ART = ['bombs', 'eye', 'storm', 'energy', 'emerald'];
const PLAY_ART = ['heroes', 'items', 'fin', 'airdrop', 'planes'];
const MODELS = ['sandfin', 'spider', 'fortress']; // bosses that are solid
const BOSS_ART = ['crab', 'leopard', 'mole', 'hippo', ...MODELS];
const ART = {
  bombs: BOMB_ART,
  maps: cat.sheets.filter((n) => ![...BOMB_ART, ...PLAY_ART, ...BOSS_ART].includes(n)),
  play: PLAY_ART,
  boss: BOSS_ART,
};
const TAKES = { heroes: setHeroArt, items: setItemArt };
const settled = new Set(); // pictures that are there, or given up on
const wantedArt = {};
let onArt = () => {}; // set by the menu once it stands
// The public page's files lie at a second address, which its server sends browsers on to;
// with this they come from the page's own.
const HERE = '?here';
/** Unpacks and hands over a solid boss. */
async function model(name, from) {
  const r = await fetch(`assets/bosses/${name}.mesh${from}`, { priority: 'low' });
  const file = await new Response(r.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer();
  if (!setModel(name, new Uint8Array(file))) throw new Error(`${name} is no model`);
}
async function picture(name) {
  // a line that drops is no reason to play without a picture
  for (const [from, pause] of [['', 500], [HERE, 2000], [HERE, null]]) {
    if (MODELS.includes(name)) {
      if (await model(name, from).then(() => true, () => false)) break;
      if (pause === null) console.warn(`${name} model missing: flat parts`);
      else await new Promise((r) => setTimeout(r, pause));
      continue;
    }
    const img = new Image();
    img.fetchPriority = 'low'; // after the cards, which are looked at already
    img.src = `assets/${name}.webp${from}`;
    if (await img.decode().then(() => true, () => false)) { (TAKES[name] ?? ((art) => setSheet(name, art)))(img); break; }
    if (pause === null) console.warn(`${name} art missing: vector shapes`);
    else await new Promise((r) => setTimeout(r, pause));
  }
  settled.add(name);
  onArt();
}
/** Fetches a group of ART, once. */
const wantArt = (group) => (wantedArt[group] ??= Promise.all(ART[group].map(picture)));
const hasArt = (...groups) => groups.every((g) => ART[g].every((n) => settled.has(n)));

let bombsDrawn = false; // on the menu, as they look in the game

let entering = null; // the button that leads into a game, pressed before its pictures were there
const roundArt = () => ['maps', 'bombs', 'play', ...(entering?.id === 'play-offline' && vsBoss() ? ['boss'] : [])];
function loadingText() {
  const names = roundArt().flatMap((g) => ART[g]);
  return `Đang tải ảnh ${names.filter((n) => settled.has(n)).length}/${names.length}`;
}
/** Goes into a game by `button`, as soon as the pictures it needs are there. */
async function enter(button, go) {
  if (entering) return;
  entering = button;
  const label = button.textContent;
  // another kind of game may be picked meanwhile, which needs more of them
  while (!hasArt(...roundArt())) {
    button.textContent = loadingText();
    await Promise.all(roundArt().map(wantArt));
  }
  entering = null;
  button.textContent = label;
  refreshBots();
  go();
}

// Canvas text needs the font loaded before the first frame.
await document.fonts.load('800 16px "JetBrains Mono"').catch(() => {});
const app = new App('game');
// for tests and the console: heroSheet(), monsterSheet() and planeSheet()
// return a canvas with every hero or monster in every pose, or every plane
const sheet = (draw) => (scale = 2, time = performance.now()) => {
  const c = document.createElement('canvas');
  draw(c, scale, time);
  return c;
};
const sfx = new Sfx();
for (const name of cat.sounds) if (!SOUNDS[name]) console.error(`sfx.js has no sound ${name}`);
for (const name of [...cat.themes, 'lobby']) if (!SONGS[name]) console.error(`music.js has no tune for ${name}`);
window.blastBuddies = { app, sfx, heroSheet: sheet(heroSheet), monsterSheet: sheet(monsterSheet), planeSheet: sheet(planeSheet), setBlast, blastPreview: (map, style, scale = 2, time = performance.now(), age = 8) => {
  const c = document.createElement('canvas');
  blastPreview(c, map, style, scale, time, age);
  return c;
},  net: () => (rtcOpen() ? 'rtc' : 'ws') };

const $ = (s) => document.querySelector(s);

// The canvas draws at its real on-screen resolution; the game scales to it.
const canvas = $('#game');
const [gameW, gameH] = cat.size;
$('#stage').style.setProperty('--game-w', gameW);
$('#stage').style.setProperty('--game-h', gameH);
function fitCanvas() {
  const r = canvas.getBoundingClientRect();
  const dpr = window.devicePixelRatio || 1;
  const w = Math.max(gameW, Math.round(r.width * dpr));
  const h = Math.round((w * gameH) / gameW);
  if (canvas.width !== w || canvas.height !== h) {
    canvas.width = w;
    canvas.height = h;
  }
}
new ResizeObserver(fitCanvas).observe(canvas);
fitCanvas();

/** A hero's head or a bomb, drawn by the game, for the menus. */
function portrait(index, size = 38, draw = drawPortrait) {
  const c = document.createElement('canvas');
  const dpr = window.devicePixelRatio || 1;
  c.width = c.height = Math.round(size * dpr);
  c.className = 'portrait';
  c.style.width = c.style.height = `${size}px`;
  draw(c, index, dpr);
  return c;
}
const el = (tag, props = {}, ...kids) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...kids);
  return e;
};

// maps as [name, index], split by mode
const allMaps = cat.maps.map((name, i) => [name, i]);
const battleMaps = allMaps.filter(([, i]) => !cat.bossMaps[i] && !cat.soloMaps[i]);
const bossMaps = allMaps.filter(([, i]) => cat.bossMaps[i]);
const soloMaps = allMaps.filter(([, i]) => cat.soloMaps[i]);

// maps are saved by name: their numbers change when one is added
const saved = JSON.parse(localStorage.getItem('blast-buddies') || '{}');
const prefs = { name: '', password: '', hero: 0, skin: 0, blast: 0, bots: 3, map: '', mode: 'ffa', bossMap: '', bossBots: 1, volume: 70, muted: false, music: true, ...saved };
const save = () => localStorage.setItem('blast-buddies', JSON.stringify(prefs));

// the room we are in, once the server has welcomed us
let room = null;
let welcomed = false;

function show(id) {
  for (const s of document.querySelectorAll('.screen')) s.hidden = s.id !== id;
  backdrop();
}

// The picture behind the frame: of the room's map online, else of the map
// picked in the menu, whose own colours lie over it. Only that one is fetched; until it has arrived the old
// one stays, and without it the page keeps its paper.
let wanted = ''; // the picture to show
let shown = ''; // the one laid down last
function backdrop() {
  const map = welcomed && room ? room.map : pickedMap();
  const url = `assets/bg/${cat.mapSlugs[map]}.webp`;
  if (url === wanted) return;
  wanted = url;
  if (url === shown) return;
  if (cat.soloMaps[map]) {
    // it has no picture: the board lies on the menu's table
    shown = url;
    layBackdrop('');
    return;
  }
  const load = (src) => {
    const img = new Image();
    img.src = src;
    return img.decode().then(() => src);
  };
  load(url).catch(() => load(url + HERE)).then((src) => {
    // another map since, or an earlier load of the same one got here first
    if (wanted !== url || shown === url) return;
    shown = url;
    layBackdrop(src);
  }, () => {
    if (wanted !== url) return;
    // forgotten, so that the next call tries again
    wanted = shown = '';
    for (const old of document.querySelectorAll('.backdrop')) fade(old, [1, 0]).then(() => old.remove());
  });
}

/** Fades `layer` from the first opacity to the second, at once for those who
 *  ask for less motion. */
function fade(layer, [from, to]) {
  const duration = matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : 300;
  return layer.animate([{ opacity: from }, { opacity: to }], { duration, fill: 'forwards' }).finished;
}

/** A new layer over the older ones, which stay opaque under it while it fades
 *  in, so the paper never shows through, and go once it has. */
function layBackdrop(url) {
  const layer = el('div', { className: 'backdrop' });
  if (url) layer.style.backgroundImage = `url("${url}")`;
  else layer.classList.add('table');
  $('#stage').before(layer);
  fade(layer, [0, 1]).then(() => {
    while (layer.previousElementSibling?.matches('.backdrop')) layer.previousElementSibling.remove();
  });
}

let toastTimer = 0;
function toast(msg) {
  const t = $('#toast');
  t.textContent = msg;
  t.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (t.hidden = true), 3500);
}

// ---------- sound ----------
function refreshSound() {
  sfx.level(prefs.volume / 100, prefs.muted);
  $('#volume').value = prefs.volume;
  $('#mute').setAttribute('aria-pressed', prefs.muted);
  $('#mute').title = prefs.muted ? 'Bật tiếng (M)' : 'Tắt tiếng (M)';
  $('#mute').ariaLabel = 'Tắt tiếng';
  $('#music').setAttribute('aria-pressed', !prefs.music);
  $('#music').title = prefs.music ? 'Tắt nhạc nền (N)' : 'Bật nhạc nền (N)';
  $('#music').ariaLabel = 'Tắt nhạc nền';
}
function toggleMute() {
  prefs.muted = !prefs.muted;
  save();
  refreshSound();
  if (!prefs.muted) sfx.play('place');
}
function toggleMusic() {
  prefs.music = !prefs.music;
  save();
  refreshSound();
}
// The tune of the round's map, from its countdown until it is decided, and the
// lobby's in the menu, the list of rooms and the room. Asked for on every
// frame: it plays on if nothing has changed.
let music = null;
function playMusic() {
  if (!sfx.ctx) return;
  if (!music) window.blastBuddies.music = music = new Music(sfx.ctx, sfx.out);
  const theme = app.music();
  const name = theme !== undefined ? cat.themes[theme] : !app.in_game() && 'lobby';
  if (name && prefs.music && !prefs.muted) music.play(name);
  else if (music.now) music.stop();
}
document.addEventListener('visibilitychange', () => music?.hush(document.hidden));
$('#music').onclick = (e) => { toggleMusic(); e.currentTarget.blur(); };
// neither keeps the focus, or the game would not get its keys
$('#mute').onclick = (e) => { toggleMute(); e.currentTarget.blur(); };
$('#volume').oninput = (e) => {
  prefs.volume = +e.target.value;
  prefs.muted = false;
  save();
  refreshSound();
};
$('#volume').onchange = (e) => { sfx.play('place'); if (app.in_game()) e.target.blur(); };
$('#volume').onpointerup = (e) => e.target.blur();
refreshSound();

// Buttons, pictures and lists all answer to a click the same way, but those
// that lead into a game.
const START = '#play-offline, #connect, #create-room, #start';
document.addEventListener('click', (e) => {
  const b = e.target.closest('button, li.clickable, input[type=checkbox]');
  if (b && b.id !== 'mute' && b.id !== 'music') sfx.play(b.matches(START) ? 'start' : 'click');
}, { capture: true });
document.addEventListener('change', (e) => { if (e.target.matches('select')) sfx.play('click'); });

// ---------- menu ----------
$('#name').value = prefs.name;
$('#password').value = prefs.password;
const options = (select, labels, value) => {
  select.replaceChildren(...labels.map((l, i) => el('option', { value: i, textContent: l })));
  select.value = value;
};
const MODES = [['ffa', 'Mỗi người một phe'], ['teams', '2 đội'], ['boss', 'Đánh boss'], ['solo', 'Sân tập']];
const vsBoss = () => prefs.mode === 'boss';
// alone, with every power-up at hand and nobody to beat
const solo = () => prefs.mode === 'solo';
const deckMaps = () => (solo() ? soloMaps : vsBoss() ? bossMaps : battleMaps);
/** Where the map picked for the chosen kind of game is kept. */
const mapPref = () => (solo() ? 'soloMap' : vsBoss() ? 'bossMap' : 'map');
/** The map picked for the chosen kind of game. */
function pickedMap() {
  return (deckMaps().find(([n]) => n === prefs[mapPref()]) ?? deckMaps()[0])[1];
}
/** Bots to play with, within what the kind of game takes. */
const pickedBots = () => solo() ? 0 : Math.min(Math.max(vsBoss() ? prefs.bossBots : prefs.bots, vsBoss() ? 0 : 1), 7);

function refreshBots() {
  const n = pickedBots();
  $('#bots-row').hidden = solo();
  $('#bots-label').textContent = vsBoss() ? 'Bot đồng đội' : 'Số bot';
  $('#bots').textContent = n;
  $('#bots-less').disabled = n === (vsBoss() ? 0 : 1);
  $('#bots-more').disabled = n === 7;
  $('#play-offline').textContent = entering?.id === 'play-offline' ? loadingText() : solo() ? 'Vào sân tập' : n === 0 ? 'Chơi một mình' : vsBoss() ? 'Đánh boss' : 'Chơi với bot';
}
const moreBots = (by) => () => { prefs[vsBoss() ? 'bossBots' : 'bots'] = pickedBots() + by; save(); refreshBots(); };
$('#bots-less').onclick = moreBots(-1);
$('#bots-more').onclick = moreBots(1);

/** A card: its colour, its picture, its name on paper, glass over it all. */
function tcard(tag, color, art, ...name) {
  const c = el(tag, { className: 'tcard' }, art, el('span', { className: 'name' }, ...name), el('span', { className: 'glass' }));
  c.style.setProperty('--c', color);
  return c;
}
/** Marks the card at `i` of a row of buttons as the picked one. */
const mark = (box, i) => [...$(box).children].forEach((b, k) => { b.classList.toggle('on', k === i); b.ariaPressed = k === i; });

// ---- maps ----
// The pictures on the map cards are drawn by the game once it has the art, one a
// frame so that the menu stays smooth, and kept: the middle of the board, or the boss in its lair,
// or all of the board on the one big card of the practice ground.
const pictures = new Map();
const scratch = document.createElement('canvas');
let drawing = 0;
function drawMaps() {
  cancelAnimationFrame(drawing);
  const next = [...document.querySelectorAll('#maps canvas:not(.done)')].find((c) => hasArt('maps', ...(cat.bossMaps[c.dataset.map] ? ['boss'] : [])));
  if (!next) return;
  drawing = requestAnimationFrame(() => {
    const boss = !!cat.bossMaps[next.dataset.map];
    const [bx, by, bw, bh, fx, fy] = mapPicture(scratch, +next.dataset.map, 1);
    // seven rows of the board, as wide as the card is; a boss stands low in them
    const h = cat.soloMaps[next.dataset.map] ? bh : (bh * 7) / 15;
    const w = (h * next.width) / next.height;
    const x = Math.min(Math.max(fx - w / 2, bx), bx + bw - w);
    const y = Math.min(Math.max(fy - h * (boss ? 0.62 : 0.5), by), by + bh - h);
    next.getContext('2d').drawImage(scratch, x, y, w, h, 0, 0, next.width, next.height);
    next.classList.add('done');
    drawMaps();
  });
}
function mapArt(map) {
  if (!pictures.has(map)) {
    const [width, height] = cat.bossMaps[map] ? [260, 416] : cat.soloMaps[map] ? [736, 480] : [368, 240];
    const c = el('canvas', { width, height });
    c.dataset.map = map;
    pictures.set(map, c);
  }
  return pictures.get(map);
}
function dealMaps() {
  const maps = deckMaps();
  $('#maps').replaceChildren(...maps.map(([full, map], k) => {
    // "Hồ Băng · Đồ Chơi": the same map in another look
    const [name, set] = full.split(' · ');
    // round the colour wheel once, from the first card to the last
    const c = tcard('button', `hsl(${Math.round((k * 360) / maps.length)} 80% 60%)`, el('span', { className: 'art' }, mapArt(map)), name);
    if (set) c.append(el('span', { className: 'set', textContent: set }));
    c.title = full;
    c.onclick = () => {
      prefs[mapPref()] = full;
      save();
      mark('#maps', maps.findIndex(([, m]) => m === map));
      backdrop();
    };
    return c;
  }));
  $('#maps').classList.toggle('bosses', vsBoss());
  // battle maps lie in two rows, bosses stand in one; one map to practise on is as high as either
  $('#maps').style.setProperty('--cols', solo() ? 3 : vsBoss() ? maps.length : Math.ceil(maps.length / 2));
  $('#maps').style.setProperty('--art', vsBoss() ? '5 / 8' : '23 / 15');
  mark('#maps', maps.findIndex(([, m]) => m === pickedMap()));
  drawMaps();
}
/** Everything that hangs on the kind of game. */
function refreshOffline() {
  mark('#off-mode', MODES.findIndex(([m]) => m === prefs.mode));
  $('#straight-row').hidden = !vsBoss();
  refreshBots();
  dealMaps();
  backdrop();
  if (vsBoss()) wantArt('boss'); // ahead of its turn
}
$('#off-mode').replaceChildren(...MODES.map(([mode, textContent]) => el('button', { textContent, onclick: () => { prefs.mode = mode; save(); refreshOffline(); } })));
if (!MODES.some(([m]) => m === prefs.mode)) prefs.mode = 'ffa';
$('#straight').checked = !!prefs.straight;
$('#straight').onchange = (e) => { prefs.straight = e.target.checked; save(); };
refreshOffline();
const mapOptions = (list) => list.map(([name, i]) => el('option', { value: i, textContent: name }));
$('#room-map').replaceChildren(
  el('optgroup', { label: 'Đối kháng' }, ...mapOptions(battleMaps)),
  el('optgroup', { label: 'Đánh boss (cùng phe)' }, ...mapOptions(bossMaps)),
);
options($('#my-hero'), cat.heroes, prefs.hero);
options($('#my-skin'), cat.skins, prefs.skin);
// how blasts look on this screen only: nobody else sees the choice
options($('#blast'), cat.blasts, prefs.blast % cat.blasts.length);
setBlast(prefs.blast);
$('#blast').onchange = (e) => { prefs.blast = +e.target.value; save(); setBlast(prefs.blast); };
options($('#my-team'), cat.teams.map((t) => `Đội ${t}`), 0);

// ---- heroes and bombs ----
const heroArtOf = (hero) => {
  const src = `assets/cards/${hero}.webp`;
  return el('img', { className: 'art', src, alt: '', draggable: false, onerror: (e) => { e.target.onerror = null; e.target.src = src + HERE; } });
};
$('#heroes').replaceChildren(
  ...cat.heroes.map((name, i) => Object.assign(tcard('button', cat.heroColors[i], heroArtOf(i), name), { onclick: () => pickHero(i) })),
  Object.assign(tcard('button', '#35507e', el('span', { className: 'art back', textContent: '?' }), 'Ngẫu nhiên'), {
    id: 'any-hero',
    // never the one already picked
    onclick: () => pickHero((prefs.hero + 1 + Math.floor(Math.random() * (cat.heroes.length - 1))) % cat.heroes.length),
  }),
);
const dealSkins = () => $('#skins').replaceChildren(...cat.skins.map((name, i) => el('button', { onclick: () => { prefs.skin = i; save(); renderLooks(); } }, portrait(i, 32, drawBomb), name)));
dealSkins();
function pickHero(i) {
  prefs.hero = i;
  save();
  renderLooks();
}

let inHand = -1; // the hero on the big card
function renderLooks() {
  mark('#heroes', prefs.hero);
  mark('#skins', prefs.skin);
  const hero = prefs.hero;
  const card = tcard('div', cat.heroColors[hero], heroArtOf(hero), cat.heroes[hero], el('small', { textContent: cat.heroLines[hero] }));
  const bomb = portrait(prefs.skin, 76, drawBomb);
  bomb.classList.add('bomb');
  card.append(bomb);
  // another hero: light runs over the glass
  card.classList.toggle('fresh', inHand !== hero);
  $('#my-card').replaceChildren(card);
  inHand = hero;
}
renderLooks();
// where the glass of the card under the pointer shimmers
$('#menu').addEventListener('pointermove', (e) => {
  const card = e.target.closest('.deck .tcard');
  if (!card) return;
  const r = card.getBoundingClientRect();
  card.style.setProperty('--mx', `${((e.clientX - r.left) / r.width) * 100}%`);
  card.style.setProperty('--my', `${((e.clientY - r.top) / r.height) * 100}%`);
});

onArt = () => {
  if (entering) entering.textContent = loadingText();
  drawMaps();
  if (bombsDrawn || !hasArt('bombs')) return;
  bombsDrawn = true;
  dealSkins();
  renderLooks();
};
wantArt('maps');
wantArt('bombs').then(() => wantArt('maps')).then(() => wantArt('play')).then(() => wantArt('boss'));

const readName = () => { prefs.name = $('#name').value.trim(); save(); return prefs.name; };

$('#play-offline').onclick = () => enter($('#play-offline'), () => {
  app.start_offline(readName(), prefs.hero, prefs.skin, pickedBots(), pickedMap(), prefs.mode === 'teams', vsBoss() && !!prefs.straight);
  show(null);
  $('#game').focus();
});

// ---------- online ----------
let ws = null;
let myId = 0;
let pingTimer = 0;
let looksSynced = false;

// ---------- data channel ----------
// Unordered and never retransmitted: a lost packet does not hold back the
// next. Inputs, pings and snapshots use it while it works.
let rtc = null;
// when the channel last brought something
let heard = 0;
const rtcOpen = () => rtc?.dc.readyState === 'open';

function closeRtc() {
  rtc?.pc.close();
  rtc = null;
}

async function openRtc() {
  closeRtc();
  if (!window.RTCPeerConnection) return;
  const pc = new RTCPeerConnection();
  const dc = pc.createDataChannel('game', { ordered: false, maxRetransmits: 0 });
  dc.binaryType = 'arraybuffer';
  dc.onopen = () => (heard = performance.now());
  dc.onmessage = (e) => {
    heard = performance.now();
    receive(new Uint8Array(e.data));
  };
  rtc = { pc, dc };
  // no candidates to wait for: the server learns our address from the checks
  await pc.setLocalDescription();
  if (rtc?.pc === pc) send({ Offer: { sdp: pc.localDescription.sdp } });
}

/** Sends a game frame by the channel if it is open. */
function sendGame(bytes) {
  if (rtcOpen()) rtc.dc.send(bytes);
  else if (ws && ws.readyState === WebSocket.OPEN) ws.send(bytes);
}

function receive(bytes) {
  const out = app.handle_server(bytes);
  if (out) onServer(JSON.parse(out));
}

function send(msg) {
  if (ws && ws.readyState === WebSocket.OPEN) ws.send(App.encode(JSON.stringify(msg)));
}

$('#connect').onclick = () => enter($('#connect'), () => {
  prefs.password = $('#password').value;
  readName();
  save();
  connect();
});

function connect() {
  closeRtc();
  if (ws) ws.close();
  const proto = location.protocol === 'https:' ? 'wss' : 'ws';
  const sock = new WebSocket(`${proto}://${location.host}/ws`);
  sock.binaryType = 'arraybuffer';
  ws = sock;
  welcomed = false;
  room = null;
  looksSynced = false;
  sock.onopen = () => sock.send(App.hello(prefs.name, prefs.password));
  sock.onmessage = (e) => receive(new Uint8Array(e.data));
  sock.onerror = () => {};
  sock.onclose = () => {
    if (ws !== sock) return;
    ws = null;
    closeRtc();
    clearInterval(pingTimer);
    if (welcomed) toast('Mất kết nối server.');
    else if (!document.querySelector('#toast:not([hidden])')) toast('Không kết nối được server.');
    welcomed = false;
    app.stop();
    show('menu');
  };
  clearInterval(pingTimer);
  pingTimer = setInterval(() => {
    sendGame(app.ping_packet());
    // or a router forgets the idle WebSocket while the game uses the channel
    if (rtcOpen()) send({ Ping: { t: 0 } });
  }, 2000);
}

function onServer(m) {
  if (m === 'LeftRoom') {
    room = null;
    looksSynced = false;
    show('rooms');
  } else if (m.Welcome) {
    welcomed = true;
    myId = m.Welcome.id;
    show('rooms');
    openRtc();
  } else if (m.Error) {
    toast(m.Error.msg);
    if (!welcomed) ws?.close();
  } else if (m.Rooms) {
    renderRooms(m.Rooms.rooms);
  } else if (m.Room) {
    room = m.Room.room;
    if (!room.in_game) {
      renderLobby();
      show('lobby');
    }
  } else if (m.Answer) {
    // an answer that cannot be used leaves the game on the WebSocket
    rtc?.pc.setRemoteDescription({ type: 'answer', sdp: m.Answer.sdp }).catch((e) => console.warn(e));
  } else if (m.GameStart) {
    show(null);
    heard = performance.now();
    // an answer still on its way must meet its own offer, not a newer one
    if (!rtcOpen() && rtc?.pc.signalingState !== 'have-local-offer') openRtc();
  }
}

function renderRooms(rooms) {
  const list = $('#room-list');
  if (!rooms.length) {
    list.replaceChildren(el('li', { className: 'muted', textContent: 'Chưa có phòng nào. Tạo một phòng đi!' }));
    return;
  }
  list.replaceChildren(...rooms.map((r) => {
    const li = el('li', { className: r.in_game ? '' : 'clickable' },
      el('span', { className: 'grow', textContent: r.name }),
      el('span', { className: 'badge', textContent: `${r.players}/8` }),
      el('span', { className: 'badge', textContent: r.in_game ? 'đang chơi' : 'đang chờ' }));
    if (!r.in_game) li.onclick = () => send({ JoinRoom: { room: r.id } });
    return li;
  }));
}

$('#create-room').onclick = () => send({ CreateRoom: { name: $('#room-name').value } });
$('#disconnect').onclick = () => { welcomed = false; ws?.close(); };
$('#leave').onclick = () => send('LeaveRoom');
$('#add-bot').onclick = () => send('AddBot');
$('#start').onclick = () => send('Start');
$('#room-map').onchange = (e) => send({ SetMap: { map: +e.target.value } });
$('#my-hero').onchange = (e) => { prefs.hero = +e.target.value; save(); renderLooks(); send({ SetHero: { hero: prefs.hero } }); };
$('#my-skin').onchange = (e) => { prefs.skin = +e.target.value; save(); renderLooks(); send({ SetSkin: { skin: prefs.skin } }); };
$('#my-team').onchange = (e) => send({ SetTeam: { team: +e.target.value } });

function renderLobby() {
  const host = room.host === myId;
  $('#lobby-title').textContent = room.name;
  $('#host-tools').hidden = !host;
  $('#wait-note').hidden = host;
  $('#room-map').value = room.map;
  backdrop();
  const boss = !!cat.bossMaps[room.map];
  $('#team-pick').hidden = boss;
  $('#boss-note').hidden = !boss;
  const mine = room.slots.find((s) => s.client === myId);
  if (mine) {
    // Bring the saved hero and bombs into a newly joined room once.
    if (!looksSynced && mine.hero !== prefs.hero) send({ SetHero: { hero: prefs.hero } });
    if (!looksSynced && mine.skin !== prefs.skin) send({ SetSkin: { skin: prefs.skin } });
    looksSynced = true;
    $('#my-hero').value = mine.hero;
    $('#my-skin').value = mine.skin;
    $('#my-team').value = mine.team;
  }
  $('#slots').replaceChildren(...room.slots.map((s, i) => {
    const tags = [];
    if (s.client === 0) tags.push(el('span', { className: 'badge', textContent: 'bot' }));
    if (s.client === room.host) tags.push(el('span', { className: 'badge', textContent: 'chủ phòng' }));
    if (s.client === myId) tags.push(el('span', { className: 'badge', textContent: 'bạn' }));
    const li = el('li', {},
      el('span', { className: 'chip', style: `background:${boss ? cat.teamColors[0] : cat.teamColors[s.team]}`, title: boss ? 'Cùng phe' : `Đội ${cat.teams[s.team]}` }),
      el('span', { className: 'grow', textContent: `${s.name} · ${cat.heroes[s.hero]}` }),
      ...tags);
    if (host && s.client !== myId) {
      const x = el('button', { className: 'ghost', textContent: '✕', title: 'Bỏ khỏi phòng' });
      x.onclick = () => send({ RemoveSlot: { slot: i } });
      li.append(x);
    }
    return li;
  }));
}

// ---------- events and loop ----------
function onEvent(e) {
  if ('Menu' in e) show('menu');
  else if ('Sounds' in e) for (const [name, gain, pan] of e.Sounds) sfx.play(name, gain, pan);
}

const typing = () => ['INPUT', 'SELECT', 'TEXTAREA'].includes(document.activeElement?.tagName);
addEventListener('keydown', (e) => {
  if (e.code === 'KeyM' && !e.repeat && !e.metaKey && !e.ctrlKey && !e.altKey && !typing()) toggleMute();
  if (e.code === 'KeyN' && !e.repeat && !e.metaKey && !e.ctrlKey && !e.altKey && !typing()) toggleMusic();
  if (!app.in_game() || typing()) return;
  if (app.key(e.code, true)) e.preventDefault();
});
addEventListener('keyup', (e) => {
  if (app.key(e.code, false) && app.in_game()) e.preventDefault();
});
addEventListener('blur', () => app.clear_keys());

let lastFrame = 0;
function loop(t) {
  // A round's snapshots come 30 times a second: a second of nothing means the
  // channel is dead. A tab that was not drawing has not been listening.
  if (t - lastFrame > 500) heard = t;
  lastFrame = t;
  if (rtcOpen() && app.in_game() && t - heard > 1000) closeRtc();
  app.frame(t);
  const packet = app.take_input_packet();
  if (packet) sendGame(packet);
  for (let e = app.take_event(); e; e = app.take_event()) onEvent(JSON.parse(e));
  playMusic();
  requestAnimationFrame(loop);
}
requestAnimationFrame(loop);
