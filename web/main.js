// Menus, lobby and the connection: a WebSocket, and a WebRTC data channel
// for the game. The game itself runs in Rust (pkg/).
import init, { App, portrait as drawPortrait, hero_sheet as heroSheet, monster_sheet as monsterSheet, plane_sheet as planeSheet, bomb_portrait as drawBomb, set_hero_art as setHeroArt, set_item_art as setItemArt, set_sheet as setSheet, set_blast_style as setBlast, blast_preview as blastPreview } from './pkg/bb_client.js';
import { Sfx, SOUNDS } from './sfx.js';
import { Music, SONGS } from './music.js';

await init();
// The generated hero art, before any portrait is drawn. Without it the game
// draws its own vector heroes.
const heroArt = new Image();
heroArt.src = 'assets/heroes.webp';
await heroArt.decode().then(() => setHeroArt(heroArt), () => console.warn('hero art missing: vector heroes'));
const itemArt = new Image();
itemArt.src = 'assets/items.webp';
await itemArt.decode().then(() => setItemArt(itemArt), () => console.warn('item art missing: vector icons'));
const cat = JSON.parse(App.catalog());
await Promise.all(cat.sheets.map((name) => {
  const img = new Image();
  img.src = `assets/${name}.webp`;
  return img.decode().then(() => setSheet(name, img), () => console.warn(`${name} art missing: vector shapes`));
}));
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
const battleMaps = allMaps.filter(([, i]) => !cat.bossMaps[i]);
const bossMaps = allMaps.filter(([, i]) => cat.bossMaps[i]);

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
// picked in the menu. Only that one is fetched; until it has arrived the old
// one stays, and without it the page keeps its paper.
let wanted = ''; // the picture to show
let shown = ''; // the one laid down last
function backdrop() {
  const map = welcomed && room ? room.map : +$('#off-map').value;
  const url = `assets/bg/${cat.mapSlugs[map]}.webp`;
  if (url === wanted) return;
  wanted = url;
  if (url === shown) return;
  const img = new Image();
  img.src = url;
  img.decode().then(() => {
    // another map since, or an earlier load of the same one got here first
    if (wanted !== url || shown === url) return;
    shown = url;
    layBackdrop(url);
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
  layer.style.backgroundImage = `url("${url}")`;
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
const mapOptions = (list) => list.map(([name, i]) => el('option', { value: i, textContent: name }));
/** The offline card's map and bot choices for the chosen mode. */
function refreshOffline() {
  const boss = $('#off-mode').value === 'boss';
  const list = boss ? bossMaps : battleMaps;
  const map = boss ? prefs.bossMap : prefs.map;
  $('#off-map').replaceChildren(...mapOptions(list));
  $('#off-map').value = (list.find(([name]) => name === map) ?? list[0])[1];
  const counts = boss ? [0, 1, 2, 3, 4, 5, 6, 7] : [1, 2, 3, 4, 5, 6, 7];
  const bots = boss ? prefs.bossBots : prefs.bots;
  $('#bots').replaceChildren(...counts.map((n) => el('option', { value: n, textContent: n === 0 ? '0 (một mình)' : n })));
  $('#bots').value = Math.min(Math.max(bots, counts[0]), 7);
  $('#bots-label').textContent = boss ? 'Bot đồng đội' : 'Số bot';
  $('#straight-row').hidden = !boss;
  $('#straight').checked = !!prefs.straight;
  backdrop();
}
$('#off-map').onchange = () => backdrop();
$('#off-mode').value = prefs.mode;
$('#off-mode').onchange = refreshOffline;
refreshOffline();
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

/** Buttons to pick `prefs[key]` from `names`, each with its picture. */
function renderPicker(box, names, key, draw) {
  $(box).replaceChildren(...names.map((name, i) => {
    const b = el('button', { className: 'hero' + (i === prefs[key] ? ' on' : '') }, portrait(i, 38, draw), name);
    b.onclick = () => { prefs[key] = i; save(); renderPicker(box, names, key, draw); };
    return b;
  }));
}
function renderLooks() {
  renderPicker('#heroes', cat.heroes, 'hero', drawPortrait);
  renderPicker('#skins', cat.skins, 'skin', drawBomb);
}
renderLooks();

const readName = () => { prefs.name = $('#name').value.trim(); save(); return prefs.name; };

$('#play-offline').onclick = () => {
  const bots = +$('#bots').value;
  const map = +$('#off-map').value;
  prefs.mode = $('#off-mode').value;
  if (prefs.mode === 'boss') {
    prefs.bossBots = bots;
    prefs.bossMap = cat.maps[map];
    prefs.straight = $('#straight').checked;
  } else {
    prefs.bots = bots;
    prefs.map = cat.maps[map];
  }
  save();
  const straight = prefs.mode === 'boss' && $('#straight').checked;
  app.start_offline(readName(), prefs.hero, prefs.skin, bots, map, prefs.mode === 'teams', straight);
  show(null);
  $('#game').focus();
};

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

$('#connect').onclick = () => {
  prefs.password = $('#password').value;
  readName();
  save();
  connect();
};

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
