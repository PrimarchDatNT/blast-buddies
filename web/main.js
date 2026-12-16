// Menus, lobby and the WebSocket. The game itself runs in Rust (pkg/).
import init, { App, portrait as drawPortrait, hero_sheet as heroSheet, monster_sheet as monsterSheet, set_hero_art as setHeroArt, set_item_art as setItemArt } from './pkg/bb_client.js';

await init();
// The generated hero art, before any portrait is drawn. Without it the game
// draws its own vector heroes.
const heroArt = new Image();
heroArt.src = 'assets/heroes.webp';
await heroArt.decode().then(() => setHeroArt(heroArt), () => console.warn('hero art missing: vector heroes'));
const itemArt = new Image();
itemArt.src = 'assets/items.webp';
await itemArt.decode().then(() => setItemArt(itemArt), () => console.warn('item art missing: vector icons'));
// Canvas text needs the font loaded before the first frame.
await document.fonts.load('800 16px "JetBrains Mono"').catch(() => {});
const app = new App('game');
const cat = JSON.parse(App.catalog());
// for tests and the console: heroSheet() and monsterSheet() return a canvas
// with every hero or monster in every pose
const sheet = (draw) => (scale = 2, time = performance.now()) => {
  const c = document.createElement('canvas');
  draw(c, scale, time);
  return c;
};
window.blastBuddies = { app, heroSheet: sheet(heroSheet), monsterSheet: sheet(monsterSheet) };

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

/** A hero's head, drawn by the game, for the menus. */
function portrait(hero, size = 38) {
  const c = document.createElement('canvas');
  const dpr = window.devicePixelRatio || 1;
  c.width = c.height = Math.round(size * dpr);
  c.className = 'portrait';
  c.style.width = c.style.height = `${size}px`;
  drawPortrait(c, hero, dpr);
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

const saved = JSON.parse(localStorage.getItem('blast-buddies') || '{}');
const prefs = { name: '', password: '', hero: 0, bots: 3, map: 0, mode: 'ffa', bossMap: bossMaps[0][1], bossBots: 1, ...saved };
const save = () => localStorage.setItem('blast-buddies', JSON.stringify(prefs));

function show(id) {
  for (const s of document.querySelectorAll('.screen')) s.hidden = s.id !== id;
}

let toastTimer = 0;
function toast(msg) {
  const t = $('#toast');
  t.textContent = msg;
  t.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (t.hidden = true), 3500);
}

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
  $('#off-map').value = list.some(([, i]) => i === map) ? map : list[0][1];
  const counts = boss ? [0, 1, 2, 3, 4, 5, 6, 7] : [1, 2, 3, 4, 5, 6, 7];
  const bots = boss ? prefs.bossBots : prefs.bots;
  $('#bots').replaceChildren(...counts.map((n) => el('option', { value: n, textContent: n === 0 ? '0 (một mình)' : n })));
  $('#bots').value = Math.min(Math.max(bots, counts[0]), 7);
  $('#bots-label').textContent = boss ? 'Bot đồng đội' : 'Số bot';
}
$('#off-mode').value = prefs.mode;
$('#off-mode').onchange = refreshOffline;
refreshOffline();
$('#room-map').replaceChildren(
  el('optgroup', { label: 'Đối kháng' }, ...mapOptions(battleMaps)),
  el('optgroup', { label: 'Đánh boss (cùng phe)' }, ...mapOptions(bossMaps)),
);
options($('#my-hero'), cat.heroes, prefs.hero);
options($('#my-team'), cat.teams.map((t) => `Đội ${t}`), 0);

function renderHeroes() {
  $('#heroes').replaceChildren(...cat.heroes.map((name, i) => {
    const b = el('button', { className: 'hero' + (i === prefs.hero ? ' on' : '') },
      portrait(i), name);
    b.onclick = () => { prefs.hero = i; save(); renderHeroes(); };
    return b;
  }));
}
renderHeroes();

const readName = () => { prefs.name = $('#name').value.trim(); save(); return prefs.name; };

$('#play-offline').onclick = () => {
  const bots = +$('#bots').value;
  const map = +$('#off-map').value;
  prefs.mode = $('#off-mode').value;
  if (prefs.mode === 'boss') {
    prefs.bossBots = bots;
    prefs.bossMap = map;
  } else {
    prefs.bots = bots;
    prefs.map = map;
  }
  save();
  app.start_offline(readName(), prefs.hero, bots, map, prefs.mode === 'teams');
  show(null);
  $('#game').focus();
};

// ---------- online ----------
let ws = null;
let myId = 0;
let room = null;
let welcomed = false;
let pingTimer = 0;
let heroSynced = false;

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
  if (ws) ws.close();
  const proto = location.protocol === 'https:' ? 'wss' : 'ws';
  const sock = new WebSocket(`${proto}://${location.host}/ws`);
  sock.binaryType = 'arraybuffer';
  ws = sock;
  welcomed = false;
  sock.onopen = () => sock.send(App.hello(prefs.name, prefs.password));
  sock.onmessage = (e) => {
    const out = app.handle_server(new Uint8Array(e.data));
    if (out) onServer(JSON.parse(out));
  };
  sock.onerror = () => {};
  sock.onclose = () => {
    if (ws !== sock) return;
    ws = null;
    clearInterval(pingTimer);
    if (welcomed) toast('Mất kết nối server.');
    else if (!document.querySelector('#toast:not([hidden])')) toast('Không kết nối được server.');
    welcomed = false;
    app.stop();
    show('menu');
  };
  clearInterval(pingTimer);
  pingTimer = setInterval(() => ws && ws.readyState === WebSocket.OPEN && ws.send(app.ping_packet()), 2000);
}

function onServer(m) {
  if (m === 'LeftRoom') {
    room = null;
    heroSynced = false;
    show('rooms');
  } else if (m.Welcome) {
    welcomed = true;
    myId = m.Welcome.id;
    show('rooms');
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
  } else if (m.GameStart) {
    show(null);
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
$('#my-hero').onchange = (e) => { prefs.hero = +e.target.value; save(); send({ SetHero: { hero: prefs.hero } }); };
$('#my-team').onchange = (e) => send({ SetTeam: { team: +e.target.value } });

function renderLobby() {
  const host = room.host === myId;
  $('#lobby-title').textContent = room.name;
  $('#host-tools').hidden = !host;
  $('#wait-note').hidden = host;
  $('#room-map').value = room.map;
  const boss = !!cat.bossMaps[room.map];
  $('#team-pick').hidden = boss;
  $('#boss-note').hidden = !boss;
  const mine = room.slots.find((s) => s.client === myId);
  if (mine) {
    // Bring the saved hero into a newly joined room once.
    if (!heroSynced && mine.hero !== prefs.hero) send({ SetHero: { hero: prefs.hero } });
    heroSynced = true;
    $('#my-hero').value = mine.hero;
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
}

const typing = () => ['INPUT', 'SELECT', 'TEXTAREA'].includes(document.activeElement?.tagName);
addEventListener('keydown', (e) => {
  if (!app.in_game() || typing()) return;
  if (app.key(e.code, true)) e.preventDefault();
});
addEventListener('keyup', (e) => {
  if (app.key(e.code, false) && app.in_game()) e.preventDefault();
});
addEventListener('blur', () => app.clear_keys());

function loop(t) {
  app.frame(t);
  const packet = app.take_input_packet();
  if (packet && ws && ws.readyState === WebSocket.OPEN) ws.send(packet);
  for (let e = app.take_event(); e; e = app.take_event()) onEvent(JSON.parse(e));
  requestAnimationFrame(loop);
}
requestAnimationFrame(loop);
