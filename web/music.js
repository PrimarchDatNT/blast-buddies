// The music: one tune for each theme of the maps and one for the lobby, written for this game. The maps' are
// as bright and quick as those of the old bomb arcades, each with a beat of its own (a waltz, a march, rock,
// a bossa nova), and played by recorded instruments (assets/band.mp3, made by art-direction/sound/band.py).
// The lobby's swings at 162 and is played by instruments made in code.
//
// A tune is text. In `lead`, bars stand between |, each of 8 eighths: a digit is a degree of the scale (' an
// octave up, a comma an octave down, # sharp), 3/4 two sixteenths, - holds the last note and . is silence.
// `chords` has one a bar (4/5 two halves, M major whatever the scale says). `bass` is eighths of 1, 3, 5 or 8
// of the chord, `comp` sixteenths: x the whole chord, 0 1 2 3 one note of it, p its root and fifth below;
// `also` is another such player and `mid` the key their chords lie around. Drums are sixteenths: x and o,
// softer. A bass of more eighths than a bar has takes two bars. `beats` in a bar are 4 if not given. A player
// is [instrument, how loud, half tones up or down]. `lead` plays A, `other` the first B, `along` goes with
// both of them and `second` a note of the chord below, the second time only or, in a `duet`, always. `swing`
// is where in the beat its second eighth falls: 0.5, or not given, is straight, 0.67 a shuffle. With `stop`
// the band breaks off in every so many bars and leaves the last one to the tune. `live` is how much of the
// room's echo there is, `fill` the drum that leads into the next part and `crash` how loud a cymbal starts
// it; nothing is quite on the beat nor twice as loud. `glide` slides the tune from note to note. sfx.html
// plays them all.

import { BAND } from './band.js';
import { Clip } from './sfx.js';

const RATE = 44100;
/** How loud a tune is on average (rms), well under a blast. */
const LOUD = 0.085;
const MAJOR = [0, 2, 4, 5, 7, 9, 11];
const MINOR = [0, 2, 3, 5, 7, 8, 10];
const DESERT = [0, 1, 4, 5, 7, 8, 10];

const hz = (midi) => 440 * 2 ** ((midi - 69) / 12);
const clip = (s, seed) => new Clip(s, seed);
/** Even noise, -1 to 1, the same every time. */
const hiss = (seed) => () => {
  seed = (Math.imul(seed, 1664525) + 1013904223) | 0;
  return seed / 2147483648;
};
/** A plucked string at f Hz: a burst of noise that goes round and round in it and loses its
 *  edge. `soft` is how dull it starts (0 to 1), `ring` how long it sounds, `body` the
 *  tones of the box, as [Hz, how much]. */
function string(f, { seconds, soft, ring, body }) {
  const n = Math.floor(seconds * RATE);
  const out = new Float32Array(n);
  const noise = hiss(Math.round(f * 100));
  const loop = RATE / f - 0.5; // the averaging below delays by half a sample
  const size = Math.floor(loop);
  const part = loop - size;
  const line = new Float32Array(size + 2);
  let low = 0;
  for (let i = 0; i < line.length; i++) line[i] = low += (noise() - low) * (1 - soft);
  // plucked a fifth of the way along: that overtone is missing
  const pluck = line.map((v, i) => v - line[(i + Math.round(line.length / 5)) % line.length]);
  const keep = 10 ** (-3 / (f * ring));
  let was = 0;
  for (let i = 0, w = 0; i < n; i++, w = (w + 1) % pluck.length) {
    const a = pluck[(w + 1) % pluck.length] * part + pluck[(w + 2) % pluck.length] * (1 - part);
    out[i] = pluck[w];
    pluck[w] = ((a + was) / 2) * keep;
    was = a;
  }
  const dry = out.slice();
  for (const [hz_, amount] of body) {
    const r = Math.exp((-Math.PI * hz_ * 0.12) / RATE);
    const c = 2 * r * Math.cos((2 * Math.PI * hz_) / RATE);
    for (let i = 0, y1 = 0, y2 = 0; i < n; i++) {
      const y = dry[i] * (1 - r) + c * y1 - r * r * y2;
      [y2, y1] = [y1, y];
      out[i] += y * amount;
    }
  }
  let top = 0;
  for (const v of out) top = Math.max(top, Math.abs(v));
  for (let i = 0; i < n; i++) out[i] *= (0.8 / top) * Math.min(1, i / 40, (n - i) / 2000);
  return { b: out };
}
/** Instruments made in code: a note at f Hz. */
const VOICES = {
  guitar: (f) => string(f, { seconds: 1.5, soft: 0.55, ring: 1.1, body: [[108, 3], [205, 4], [390, 2]] }),
  upright: (f) => {
    const s = string(f, { seconds: 1.3, soft: 0.86, ring: 1.4, body: [[70, 2], [128, 4], [210, 3]] });
    const thumb = hiss(7);
    for (let i = 0, low = 0; i < s.b.length; i++) {
      const t = i / RATE;
      low += (thumb() - low) * 0.06;
      s.b[i] = s.b[i] * 0.95 + Math.sin(2 * Math.PI * f * t) * 0.6 * Math.min(1, t / 0.012) * Math.exp(-t / 0.42) + low * 0.8 * Math.exp(-t / 0.012);
    }
    return s;
  },
};
/** These sound until let go, the others ring out. */
const HELD = new Set([
  'upright', 'clarinet', 'ocarina', 'recorder', 'panflute', 'flute', 'shenai', 'bassoon', 'brass', 'trumpet', 'trombone',
  'tuba', 'strings', 'violins', 'aahs', 'oohs', 'distorted', 'bass', 'acoustic', 'fretless', 'picked',
]);

/** A drum of skin or metal: its tones as [Hz, loudness, seconds], and the rattle around them. */
const struck = (s, seed, tones, rattle) => {
  const c = clip(s, seed);
  for (const [f, vol, d] of tones) c.tone({ dur: s * 0.95, f0: f * 1.06, f1: f, bend: 0.2, vol, a: 0.001, d });
  for (const r of rattle) c.noise({ a: 0.001, dur: s * 0.95, ...r });
  return c;
};
const DRUMS = {
  // the deep drum under a dance tune: it falls from 320 Hz to 45 in a fifth of a second
  thump: () => {
    const b = new Float32Array(0.34 * RATE);
    const skin = hiss(3);
    for (let i = 0, turn = 0; i < b.length; i++) {
      const t = i / RATE;
      turn += (2 * Math.PI * (45 + 275 * Math.exp(-t / 0.028))) / RATE;
      b[i] = Math.tanh(1.5 * Math.sin(turn)) * Math.min(1, t / 0.001) * Math.exp(-((t / 0.2) ** 2)) + skin() * 0.35 * Math.exp(-t / 0.004);
    }
    return { b };
  },
  boom: () => struck(0.4, 40, [[62, 1, 0.09], [96, 0.35, 0.05], [178, 0.34, 0.035]], [{ f0: 900, vol: 0.5, d: 0.006 }, { f0: 220, q: 0.7, vol: 0.5, d: 0.03 }]),
  crack: () => struck(0.4, 41, [[186, 0.4, 0.05], [293, 0.45, 0.035], [447, 0.16, 0.022], [703, 0.08, 0.012]], [{ f0: 2300, q: 0.4, vol: 2.4, d: 0.05 }, { f0: 6000, kind: 'high', vol: 0.5, d: 0.07 }]),
  snap: () => struck(0.2, 42, [[1180, 0.1, 0.008]], [{ f0: 1650, q: 2.2, vol: 2.4, d: 0.011 }, { at: 0.011, f0: 2300, q: 1.6, vol: 1.8, d: 0.016 }]),
  tick: () => struck(0.14, 43, [[5410, 0.1, 0.02], [7230, 0.1, 0.016], [8870, 0.08, 0.014]], [{ f0: 7800, kind: 'high', vol: 1.5, d: 0.022 }, { f0: 3400, q: 0.8, vol: 0.35, d: 0.012 }]),
};

/** The tunes, by the name of the theme (crates/sim/build.rs), and `lobby`. Each is A A B B: the
 *  second time through, `second` joins in a third below. */
export const SONGS = {
  // waiting for the others: two friends whistling, a guitar, a double bass, snapping fingers
  lobby: {
    title: 'Chờ bạn vào phòng', bpm: 162, swing: 0.66, stop: 4, live: 0.2, key: 72, scale: MAJOR, lead: ['lips', 0.2], second: ['lips', 0.11], other: ['lips', 0.2],
    A: { chords: '1 6 4 5 1 6 4/5 1',
      lead: "5 - 5 6 5 - 3 - | 1' - - - 6 - . . | 6 - 6 1' 6 - 4 - | 5 - - - . . . . | 5 - 5 6 5 - 3 - | 1' - - 2' 3' - . . | 2' - 1' 6 7 - 5 - | 1' - - - . . . ." },
    B: { chords: '4 1 4 5 4 3/6 2/5 1',
      lead: "4' - 3' 2' 1' - 6 - | 3' - - 1' 5 - . . | 6 - 1' 2' 1' - 6 - | 7 - 2' - 5 - . . | 4' - 3' 2' 1' - 6 - | 7 - 5 - 1' - 3' - | 2' - 1' 2' 6 - 7 - | 1' - - - . . . ." },
    bass: ['upright', 0.9, '1 - 1 . . . 5 .'], comp: ['guitar', 0.46, '....x.......x.x.'],
    drums: { boom: ['x.............o.', 0.8], crack: ['........x.......', 0.55], snap: ['........x.......', 0.42], tick: ['o...x.o.o...x.o.', 0.18] },
  },
  // a stroll in the sun: clarinets, a ukulele and clapping hands
  meadow: {
    title: 'Dạo đồng cỏ', bpm: 125, key: 67, scale: MAJOR, lead: ['clarinet', 0.36], second: ['clarinet', 0.2], other: ['ocarina', 0.36], duet: true, stop: 8, live: 0.1, fill: 'clap', crash: 0.1,
    A: { chords: '1 6 4 5 1 6 4/5 1',
      lead: "5 . 3/4 5 1' - 5 . | 6 . 5/6 3 1 - - . | 4 . 4/5 6 1' - 6 . | 5 6 5 3 2 - - . | 5 . 3/4 5 1' - 2' . | 1' . 6/7 1' 6 - 5 . | 4 6 5 4 3 2 . 7, | 1 . 1/1 1 . . 5, ." },
    B: { chords: '4 5 3 6 4 5 1 5',
      lead: "6 - 4 6 1' - 6 . | 7 - 5 7 2' - 7 . | 1'/7 5 3 5 7 - 5 . | 6 . 3 . 6 - - . | 4 . 4/5 6 . 6/7 1' . | 2' . 1' 7 . 5 . . | 1' . 5 3 5 . 1' . | 7 6 5 4 2 - - ." },
    bass: ['bass', 0.3, '1 . 5 . 1 . 5 .'], comp: ['ukulele', 0.096, '..x...x...x..xx.'],
    drums: { thump: ['x...x...x...x...', 0.5], clap: ['....x.......x...', 0.29], snare: ['....o.......o..o', 0.2], shaker: ['x.o.x.o.x.o.x.o.', 0.12], tamb: ['..o...o...o...o.', 0.08] },
  },
  // skating: a waltz for a music box, a harp and strings
  frost: {
    title: 'Trượt băng', bpm: 172, beats: 3, key: 62, scale: MAJOR, lead: ['musicbox', 0.34], along: ['celesta', 0.2], second: ['glock', 0.08], other: ['recorder', 0.34], live: 0.24,
    A: { chords: '1 1 5 5 5 5 1 1 1 1 4 4 2 5 1 1',
      lead: "3' - - - 2' 1' | 5 - - - - . | 7 - - - 1' 2' | 5 - - - - . | 2' - - - 1' 7 | 4' - 2' - 7 - | 3' - - - 1' - | 5 - - - - . | 3' - - - 2' 1' | 5 - 1' - 3' - | 6 - - - 1' 4' | 6' - - - 4' - | 4' - - - 2' - | 7 - 2' - 5' - | 3' - - - 2' - | 1' - - - . ." },
    B: { chords: '6 6 3 3 4 4 1 1 2 2 5 5 4 5 1 1',
      lead: "1' - 6 - 1' - | 3' - - - - . | 7 - 5 - 7 - | 3' - - - - . | 6 - 4 - 6 - | 1' - - - 2' 1' | 5 - 1' - 3' - | 5' - - - - . | 4' - 2' - 6 - | 4' - - - 3' 4' | 5' - 4' - 2' - | 7 - - - 5 - | 6 - 1' - 4' - | 2' - 7 - 2' - | 1' - - - - - | 1' - - - . ." },
    bass: ['acoustic', 0.48, '1 - . . . . 5 - . . . .'], comp: ['pizz', 0.096, '....x...x...'], also: ['harp', 0.088, '0.1.2.3.2.1.'], pad: ['strings', 0.032],
    drums: { kick: ['x...........', 0.41], sweep: ['....o...o...', 0.08], triangle: ['....o...x...', 0.05], sleigh: ['x...........', 0.05] },
  },
  // cogs and hammers: a bassoon tiptoes between a ticking clock and a marching drum
  workshop: {
    title: 'Xưởng bánh răng', bpm: 132, key: 64, scale: MINOR, lead: ['bassoon', 0.4, -12], along: ['xylophone', 0.2], second: ['pizz', 0.2], other: ['clav', 0.34], stop: 4, live: 0.06, fill: 'march',
    A: { chords: '1 1 4 1 6 7 5M 1',
      lead: "1 . 1/1 3 5 . 3 . | 4 3 2 1 5 . . . | 4 . 4/4 6 1' . 6 . | 5 4 3 2 1 . . . | 6 . 6/6 1' 3' . 1' . | 7 . 7/7 2' 4' . 2' . | 2' . #7 . 5 . 4 . | 5 . 3 . 1 . . ." },
    B: { chords: '6 7 1 1 6 7 5M 5M',
      lead: "3' - - 1' 6 . 1' . | 4' - - 2' 7 . 2' . | 5' . 4' 3' . 1' . . | 5/5 5 3 5 1' . . . | 3' . 2' 1' . 6 . . | 2' . 1' 7 . 4 . . | 5 #7 2' 4' . 2' #7 . | 5' . 5 . 5 . . ." },
    bass: ['tuba', 0.3, '1 . 5 . 1 . 5 3'], comp: ['pizz', 0.082, '..x...x...x.x.x.'],
    drums: { thump: ['x.......x.......', 0.42], march: ['x..ox.o.x..oxooo', 0.22], wood: ['x.......x.......', 0.43], block: ['....x.......x...', 0.43], cowbell: ['..........o...x.', 0.25], guiro: ['............o...', 0.18] },
  },
  // running from the lava: a rock band with brass and war drums
  lava: {
    title: 'Núi lửa thức giấc', bpm: 152, key: 62, scale: MINOR, lead: ['brass', 0.4], along: ['trombone', 0.24, -12], second: ['trumpet', 0.14], other: ['trumpet', 0.4], live: 0.1, fill: 'floor', crash: 0.22,
    A: { chords: '1 1 6 7 1 1 6/7 1',
      lead: "1 - 1 5 - 4 3 . | 4 3 1 . 5, . 1 . | 6 - 6 1' - 7 6 . | 7 6 5 . 4 . 2 . | 1 - 1 5 - 4 5 . | 1' - 7 . 5 . 3 . | 6 . 1' . 7 . 2' . | 1' . 1'/1' 1' . . . ." },
    B: { chords: '4 1 5M 1 4 6 5M 5M',
      lead: "4' - - 1' 4' - 3' . | 3' - - 1' 5 - - . | 2' - #7 5 2' - 4' . | 3' . 2' . 1' - - . | 4' - 3' 4' 6' - 4' . | 3' - 1' . 6 - - . | 5 . #7 . 2' . 4' . | 5' - - - #7 . . ." },
    bass: ['picked', 0.38, '1 1 1 1 1 1 1 1'], comp: ['distorted', 0.15, 'p.pp..p.p.pp..p.'],
    drums: { thump: ['x..x..x.x..x..x.', 0.42], snare: ['....x.......x...', 0.45], taiko: ['x.....x...x.....', 0.4], tom: ['......o.......oo', 0.38], hat: ['x.o.x.o.x.o.x.o.', 0.16] },
  },
  // hide and seek among the ferns: marimba, pan pipes and drums under the hand, no snare
  jungle: {
    title: 'Rừng rậm rộn ràng', bpm: 116, key: 65, scale: MAJOR, lead: ['marimba', 0.4], along: ['kalimba', 0.16], second: ['marimba', 0.2], other: ['panflute', 0.38], duet: true, stop: 4, live: 0.14, fill: 'tumba',
    A: { chords: '1 1 4 4 1 6 4/5 1',
      lead: "5 . 5 . 1'/6 5 3 . | 5 . 3 . 1 . 2 3 | 4 . 6 . 1'/6 4 . . | 6 . 5/6 5 4 . 2 . | 5 . 5 . 1'/6 5 3 . | 6 . 1' . 3' . 1' . | 2'/1' 6 4 6 7 . 2' . | 1' . 5/5 5 1' . . ." },
    B: { chords: '6 3 4 1 6 3 4 5',
      lead: "1' . 1'/7 6 . 3 6 . | 7 . 7/6 5 . 3 5 . | 6 . 6/5 4 . 1 4 . | 3 . 5 . 1' . . . | 1' . 1'/7 6 . 3' 1' . | 7 . 7/1' 2' . 7 5 . | 6 1' 4' 1' 6 . 4 . | 5 7 2' 7 5 . . ." },
    bass: ['acoustic', 0.36, '1 . . 1 . 8 5 .'], comp: ['kalimba', 0.071, '0.2.1.2.0.2.1.2.'],
    drums: { taiko: ['x.........x.....', 0.57], conga: ['..o.x..o..o.x.oo', 0.32], tumba: ['x......x..x.....', 0.34], slap: ['....x.......x...', 0.4], bongo: ['.o....o..o....o.', 0.2], shaker: ['x.oxx.oxx.oxx.ox', 0.14], agogo: ['......x.......o.', 0.11], bird: ['..............o.', 0.04] },
  },
  // drifting between the lilies: a slow bossa nova
  lake: {
    title: 'Hồ hoa súng', bpm: 102, key: 63, scale: MAJOR, lead: ['flute', 0.34], second: ['vibes', 0.16], other: ['vibes', 0.4], seventh: true, live: 0.2,
    A: { chords: '1 6 2 5 3 6 2/5 1',
      lead: "3 - - 5 - - 7 . | 1' - 7 6 - 3 . . | 4 - - 6 - - 1' . | 7 - 6 5 - - . . | 7 - - 5 - - 3 . | 6 - 1' 3' - 1' . . | 2' . 1' 6 7 . 5 . | 1' - - - . 5 6 ." },
    B: { chords: '4 5 3 6 4 5 1 5',
      lead: "6 . 1' . 3' - 1' . | 2' - 7 5 - - . . | 5 . 7 . 2' - 7 . | 1' - 6 3 - - . . | 4' - 3' 1' - 6 . . | 2' . 7 . 5 . 4 . | 3 - 5 1' - - . . | 7 - 6 5 4 - 2 ." },
    bass: ['fretless', 0.43, '1 - . 5 5 - . 1'], comp: ['nylon', 0.1, 'x..x..x...x..x..'], mid: 56, pad: ['oohs', 0.06],
    drums: { kick: ['x......xx......x', 0.53], rim: ['x..x..x...x..x..', 0.14], sweep: ['....x.......x...', 0.12], cabasa: ['x.o.x.o.x.o.x.o.', 0.09], triangle: ['..............o.', 0.05] },
  },
  // a caravan in the heat: flute and fiddles slide in unison over a drone and goblet drums
  desert: {
    title: 'Đoàn lạc đà', bpm: 118, key: 62, scale: DESERT, lead: ['flute', 0.3], along: ['violins', 0.2, -12], second: ['sitar', 0.16], other: ['shenai', 0.24], glide: true, live: 0.16, fill: 'tek',
    A: { chords: '1 1 2 1 4 4 2 1',
      lead: "1 . 1/2 3 . 2/3 4 3 | 2/3 2 1 . 5, . 1 . | 2 . 2/3 4 . 6 4 . | 5 4/3 4 3 2/3 2 1 . | 4 . 4/5 6 . 5/6 1' . | 7/1' 7 6 5 4 . . . | 6 . 5/4 4 2 . 4 . | 3/2 3 1 . 1 . . ." },
    B: { chords: '1 2 1 2 4 1 2 1',
      lead: "1' - - 7/1' 2' 1' 7 . | 6 - - 5/6 7 6 5 . | 5/6 5 4 3 . 5 1' . | 2' . 1' . 6 - - . | 4' - 3' 2' 1' . 6 . | 5 . 1' . 3' - - . | 2'/3' 2' 1' 7 6 . 4 . | 3 2 1 . 1 . . ." },
    bass: ['acoustic', 0.34, '1 . . 1 5 . 1 .'], comp: ['sitar', 0.11, 'p...p.p.p...p.p.'],
    drums: { tumba: ['x.......x.......', 0.39], taiko: ['x.......x.......', 0.38], tek: ['..x..ox...oox.oo', 0.18], slap: ['..x...x.....x...', 0.22], tamb: ['..o...x...o...x.', 0.11], clap: ['............x...', 0.28] },
  },
  // a sleigh through the town: bells and a choir over a shuffle
  christmas: {
    title: 'Đêm Giáng Sinh', bpm: 144, swing: 0.66, key: 65, scale: MAJOR, lead: ['glock', 0.22], along: ['celesta', 0.2, -12], second: ['chimes', 0.1], other: ['trumpet', 0.26, -12], live: 0.22, fill: 'brush', crash: 0.1,
    A: { chords: '1 4 5 1 6 2 5 1',
      lead: "3' . 5' . 5'/6' 5' 3' . | 4' . 6 . 1' - 6 . | 5 . 7 . 7/1' 2' 7 . | 1' . 5 . 3 - - . | 6 . 1' . 1'/2' 1' 6 . | 4 . 6 . 2' - 1' . | 7 . 5/6 7 2' . 7 . | 1' . 1'/1' 1' . . . ." },
    B: { chords: '4 1 5 1 4 1 2 5',
      lead: "1'/1' 1' 6 1' 4' . 3' . | 3' . 1' . 5 - - . | 2'/2' 2' 7 2' 5' . 4' . | 3' . 5' . 1' - - . | 4' . 3' 2' 1' . 6 . | 5 . 1' . 3' - - . | 2' . 4' . 3' 2' 1' 6 | 7 . 2' . 5' - - ." },
    bass: ['acoustic', 0.4, '1 . 3 . 5 . 3 .'], comp: ['pizz', 0.076, '....x.......x.x.'], pad: ['aahs', 0.045],
    drums: { kick: ['x.......x.......', 0.64], brush: ['....x.......x.o.', 0.24], sleigh: ['x...x.o.x...x.o.', 0.13], ride: ['x...x.o.x...x.o.', 0.05] },
  },
};

/** The midi note of a degree such as "4", "#7", "2'" or "5,", or null if there is none. */
function degree(song, s) {
  const m = /^(#?)(\d)('*)(,*)$/.exec(s);
  if (!m) return null;
  return song.key + song.scale[m[2] - 1] + (m[1] ? 1 : 0) + 12 * (m[3].length - m[4].length);
}

/** A chord's notes above the root, as midi notes in the song's octave. */
function chord(song, s) {
  const root = parseInt(s, 10) - 1;
  const at = (k) => song.scale[(root + k) % 7] + 12 * Math.floor((root + k) / 7);
  const tones = [at(0), at(2), at(4)];
  if (s.endsWith('M')) tones[1] = tones[0] + 4;
  if (song.seventh) tones.push(at(6));
  return tones.map((t) => song.key + t);
}

/** What `lead` says, as [start, length] in sixteenths and the text of each note. */
export function melody(text, beats = 4) {
  const out = [];
  text.split('|').forEach((bar, b) => {
    const eighths = bar.trim().split(/\s+/);
    if (eighths.length !== beats * 2) throw new Error(`bar ${b + 1} has ${eighths.length} eighths: ${bar}`);
    eighths.forEach((e, k) => {
      const at = b * beats * 4 + k * 2;
      if (e === '-') out.at(-1)[1] += 2;
      else if (e !== '.') e.split('/').forEach((n, i, all) => out.push([at + i * (2 / all.length), 2 / all.length, n]));
    });
  });
  return out;
}

/** Everything to play in a song: { length, notes: [at, seconds, voice or drum, midi or null, gain, pan] }. */
export function arrange(song) {
  const six = 60 / song.bpm / 4;
  const notes = [];
  const bar = (song.beats ?? 4) * 4;
  let start = 0; // of the part, in sixteenths
  // a swung beat gives its first eighth more than half of its time
  const long = 4 * (song.swing ?? 0.5);
  const when = (at) => {
    const past = at % 4;
    return at - past + (past < 2 ? (past * long) / 2 : long + ((past - 2) * (4 - long)) / 2);
  };
  const chance = hiss(song.bpm);
  // a whistler goes over from note to note; the others play each by itself
  const add = (at, len, voice, midi, gain, pan, from) => {
    if (voice === 'lips') notes.push([when(at) * six, (when(at + len) - when(at)) * six, voice, midi, gain, pan]);
    else notes.push([Math.max(0, when(at) * six + chance() * 0.007), len * six, voice, midi, gain * (1 + chance() * 0.14), pan, from]);
  };
  ['A', 'A', 'B', 'B'].forEach((name, k) => {
    const part = song[name];
    const from = start;
    const size = part.chords.split(' ').length * bar;
    start += size;
    const chords = part.chords.split(' ').flatMap((c) => (c.includes('/') ? c.split('/') : [c, c])).map((c) => chord(song, c));
    const now = (at) => chords[Math.floor(at / (bar / 2))];
    const again = k % 2 === 1;
    // the tune; the first B hands it to another player, the second has both
    const players = name === 'A' || again ? [song.lead] : [song.other];
    if (song.along) players.push(song.along);
    let was = null; // the note before, when it goes on right up to this one
    for (const [at, len, text] of melody(part.lead, song.beats)) {
      const midi = degree(song, text);
      if (midi === null) throw new Error(`no note ${text}`);
      const accent = at % 8 === 0 ? 1 : at % 4 === 0 ? 0.92 : 0.82;
      for (const [voice, gain, up = 0] of players) add(from + at, voice === 'lips' || song.glide ? len : len * 0.92, voice, midi + up, gain * accent, 0.06, song.glide && was?.[0] === at ? was[1] + up : undefined);
      was = [at + len, midi];
      if (song.second[0] === 'lips' ? again && len >= 2 : (again || song.duet) && !text.startsWith('#')) {
        const m = /(\d)(.*)/.exec(text);
        const under = m[1] > 2 ? `${m[1] - 2}${m[2]}` : `${+m[1] + 5}${m[2].endsWith("'") ? m[2].slice(0, -1) : `${m[2]},`}`;
        // the whistlers keep a third apart; elsewhere it is the first note of the chord a third or more below
        const deep = now(at).map((t) => midi - 3 - ((((midi - 3 - t) % 12) + 12) % 12));
        add(from + at, len * (song.second[0] === 'lips' ? 1 : 0.85), song.second[0], song.second[0] === 'lips' ? degree(song, under) : Math.max(...deep), song.second[1] * accent, 0.35);
      }
    }
    // chords near the middle of the keyboard, whichever way up is closest
    const near = (tones, mid) => tones.map((t) => t + 12 * Math.round((mid - t) / 12)).sort((a, b) => a - b);
    const [low, lowGain, line] = song.bass;
    const steps = line.split(' ');
    for (let at = 0; at < size; at++) {
      const tones = now(at);
      const s = at % bar;
      const last = song.fill && at >= size - 4;
      if (song.stop && Math.floor(at / bar) % song.stop === song.stop - 1 && s > 0) {
        // two strokes to call the band back in
        if (s === 12 || s === 14) add(from + at, 1, song.drums.crack ? 'crack' : song.fill, null, s === 12 ? 0.12 : 0.2, 0.1);
        continue;
      }
      if (at % 2 === 0) {
        const e = (at / 2) % steps.length;
        const b = steps[e];
        if (b !== '.' && b !== '-') {
          const root = near([tones[0]], 41)[0];
          const midi = { 1: root, 3: root + tones[1] - tones[0], 5: root + 7 - (root > 42 ? 12 : 0), 8: root + 12 }[b];
          let len = 2;
          while (steps[e + len / 2] === '-') len += 2;
          add(from + at, len * 0.85, low, midi, lowGain * (s === 0 ? 1 : 0.85), 0);
        }
      }
      const keys = near(song.seventh ? tones.slice(1) : tones, song.mid ?? 64); // the bass has the root of a seventh
      for (const [hand, gain, line] of song.also ? [song.comp, song.also] : [song.comp]) {
        const c = line[s];
        if (c === 'x') keys.forEach((t, i) => add(from + at + i * 0.11, 1.4, hand, t, gain, -0.28));
        else if (c === 'p') {
          const low = near([tones[0]], 45)[0];
          [low, low + 7].forEach((t) => add(from + at, 1.6, hand, t, gain, -0.28));
        } else if (c !== '.') add(from + at, 1.6, hand, c === '3' ? keys[0] + 12 : keys[c], gain * 1.25, -0.28);
      }
      const held = bar === 16 ? 8 : bar;
      if (song.pad && at % held === 0) keys.forEach((t) => add(from + at, held - 0.2, song.pad[0], t, song.pad[1], 0.2));
      for (const [drum, [beat, gain]] of Object.entries(song.drums)) {
        // the first time through is lighter, and the last beat of a part is a fill
        if ((k === 0 && at < size / 2 && (drum === 'snare' || drum === 'clap')) || (last && drum !== 'thump')) continue;
        if (beat[s] !== '.') add(from + at, 1, drum, null, gain * (beat[s] === 'x' ? 1 : 0.55), { hat: 0.3, ride: 0.35, shaker: 0.35, cabasa: 0.35, tamb: 0.35, wood: -0.45, block: 0.45, rim: -0.35, cowbell: 0.4, guiro: -0.3, agogo: 0.45, triangle: -0.45, bird: -0.6, conga: 0.25, tumba: -0.2, slap: 0.15, bongo: -0.35, tom: -0.25, march: 0.15, tek: 0.25, sleigh: 0.2, tick: 0.35, snap: -0.35, crack: 0.1 }[drum] ?? 0);
      }
      if (last) add(from + at, 1, song.fill, null, 0.16 + 0.05 * (at - size + 4), 0);
    }
    if (k > 0 && song.crash) add(from, 1, 'crash', null, song.crash, 0.15);
  });
  return { length: start * six, notes };
}

/** The keys each recorded instrument has to play for the tunes and the longest it holds each, in seconds: what
 *  art-direction/sound/band.py packs. */
export function asked() {
  const all = {};
  for (const song of Object.values(SONGS)) {
    for (const [, len, voice, midi] of arrange(song).notes) {
      if (voice === 'lips' || VOICES[voice] || DRUMS[voice]) continue;
      const key = midi === null ? 0 : Math.round(midi / 4) * 4;
      const keys = (all[voice] ??= {});
      keys[key] = Math.max(keys[key] ?? 0, HELD.has(voice) ? len * 1.13 + 0.2 : 1.1);
    }
  }
  return all;
}

const samples = {};
/** The recording a note is played from, how fast, how loud and how long before it is heard: there is one for every 4 half tones. `band` is the
 *  sound of assets/band.mp3. */
function sample(voice, midi, band) {
  const keys = BAND[voice];
  if (keys) {
    const base = midi === null ? 0 : +Object.keys(keys).reduce((a, b) => (Math.abs(b - midi) < Math.abs(a - midi) ? b : a));
    const [at, n, loud, slow] = keys[base];
    return [band.subarray(at, at + n), midi === null ? 1 : 2 ** ((midi - base) / 12), loud, slow];
  }
  const base = midi === null ? 0 : Math.round(midi / 4) * 4;
  const data = (samples[`${voice}${base}`] ??= midi === null ? DRUMS[voice]().b : VOICES[voice](hz(base)).b);
  return [data, midi === null ? 1 : 2 ** ((midi - base) / 12), 1, 0];
}

/** What of assets/band.mp3, decoded, comes after the click at its start. */
export function afterClick(sound) {
  let click = 0; // it is a tenth of a second in, plus what the decoder adds, and as long before the first note
  for (let i = 0; i < 0.19 * RATE; i++) if (sound[i] > sound[click]) click = i;
  return sound.subarray(click);
}

/** Lifts what is above 3 kHz by 3 dB: a little more air, as on a finished record. */
function crisp(x) {
  const near = 1 - Math.exp((-2 * Math.PI * 3000) / RATE);
  let low = x.at(-1);
  for (let i = 0; i < x.length; i++) {
    low += (x[i] - low) * near;
    x[i] += 0.4 * (x[i] - low);
  }
}

/** Someone whistles `line`, notes as in `arrange`, into both channels: nearly a pure tone,
 *  with breath around it, that slides from note to note and trembles on the long ones. */
function whistled(line, sides, seed) {
  const noise = hiss(seed);
  const n = sides[0].length;
  const near = (seconds) => 1 - Math.exp(-1 / (seconds * RATE));
  const [slide, rise, fall, wander] = [near(0.007), near(0.014), near(0.03), near(0.12)];
  const late = 0.004 + (seed % 3) * 0.006; // no two of them breathe as one
  const own = ((seed % 5) - 2) * 0.03; // nor are quite in tune
  let [k, pitch, amp, turn, drift, b1, b2] = [-1, line[0][3], 0, 0, 0, 0, 0];
  const end = Math.floor((line.at(-1)[0] + line.at(-1)[1] + 0.3) * RATE);
  for (let i = Math.floor(line[0][0] * RATE); i < end; i++) {
    const t = i / RATE - late;
    if (k + 1 < line.length && t >= line[k + 1][0]) {
      k++;
      if (k === 0 || line[k][0] - line[k - 1][0] - line[k - 1][1] > 0.02) pitch = line[k][3] - 0.8; // out of a rest it comes from below
    }
    if (k < 0) continue;
    const [at, len, , midi, gain, pan] = line[k];
    const into = t - at;
    pitch += (midi - pitch) * slide;
    drift += (noise() * 12 - drift) * wander * 0.02;
    const shake = Math.min(1, Math.max(0, (into - 0.2) / 0.3)) * 0.16 * Math.sin(2 * Math.PI * 5.2 * t + seed);
    const f = hz(pitch + own + shake + drift * 0.4);
    const want = into < len - 0.02 || (line[k + 1] && line[k + 1][0] - at - len < 0.02) ? gain * (1 - 0.4 * Math.exp(-into / 0.022)) * (1 - 0.18 * Math.min(1, into / 0.7)) : 0;
    amp += (want - amp) * (want > amp ? rise : fall);
    turn += (2 * Math.PI * f) / RATE;
    // breath: noise through a filter that follows the note
    const w = 2 * Math.sin((Math.PI * f) / RATE);
    b2 += w * b1;
    b1 += w * (noise() - b2 - 0.22 * b1);
    const v = amp * (Math.sin(turn) + 0.07 * Math.sin(2 * turn) + 0.045 * Math.sin(3 * turn) + 0.2 * b1 + 0.012 * noise());
    sides[0][i % n] += v * Math.cos(((pan + 1) * Math.PI) / 4);
    sides[1][i % n] += v * Math.sin(((pan + 1) * Math.PI) / 4);
  }
}

/** The room a live tune is played in: early echoes off its walls and a short tail. */
function room(sides, wet) {
  const n = sides[0].length;
  const dry = sides.map((x) => x.slice());
  [[1557, 1277, 1801, 1103], [1621, 1351, 1723, 1187]].forEach((sizes, side) => {
    const x = dry[side];
    const y = dry[1 - side];
    const sent = new Float32Array(n);
    // the low end stays out of it
    for (let i = 0, low = 0; i < n; i++) {
      const v = 0.7 * x[(i - 420 + n) % n] + 0.4 * y[(i - 690 + n) % n] + 0.3 * x[(i - 1130 + n) % n];
      low += (v - low) * 0.04;
      sent[i] = v - low;
    }
    const tail = new Float32Array(n);
    for (const size of sizes) {
      const line = new Float32Array(size);
      // it goes round: begin a second early, to have the end's echo at the start
      for (let i = -RATE, p = 0, low = 0; i < n; i++, p = (p + 1) % size) {
        const v = line[p];
        low += (v - low) * 0.45;
        line[p] = sent[(i + n) % n] + low * 0.74;
        if (i >= 0) tail[i] += v;
      }
    }
    for (const size of [225, 556]) {
      const line = new Float32Array(size);
      for (let i = 0, p = 0; i < n; i++, p = (p + 1) % size) {
        const v = line[p] - 0.5 * tail[i];
        line[p] = tail[i] + 0.5 * v;
        tail[i] = v;
      }
    }
    for (let i = 0; i < n; i++) sides[side][i] += tail[i] * wet;
  });
}

/** Plays a song into two channels, left and right, to be repeated without a gap: what
 *  rings on past the end is heard over the start. `band` is what `afterClick` gives. */
export function mix(song, band) {
  const { length, notes } = arrange(song);
  const n = Math.round(length * RATE);
  const sides = [new Float32Array(n), new Float32Array(n)];
  const [left, right] = sides;
  const go = 0.05 * RATE; // how long a note takes to stop once let go
  for (const [at, len, voice, midi, volume, pan, from] of notes) {
    if (voice === 'lips') continue;
    const [data, speed, loud, slow] = sample(voice, midi, band);
    const gain = volume * loud;
    const off = HELD.has(voice) ? Math.floor(len * RATE + slow / speed) : Infinity;
    const l = Math.cos(((pan + 1) * Math.PI) / 4) * gain;
    const r = Math.sin(((pan + 1) * Math.PI) / 4) * gain;
    const steps = Math.min(Math.floor((data.length - 1) / speed), off + go);
    let i = (Math.round(at * RATE - slow / speed) + n) % n; // what is slow to speak starts early
    // out of the note before, a twentieth of a second long
    const slide = from === undefined || from === midi ? 0 : 2 ** ((from - midi) / 12) - 1;
    for (let k = 0, x = 0; k < steps; k++, x = slide ? x + speed * (1 + slide * Math.exp(-k / 1100)) : k * speed) {
      const j = Math.floor(x);
      if (j + 1 >= data.length) break;
      let v = data[j] + (data[j + 1] - data[j]) * (x - j);
      if (k > off) v *= 1 - (k - off) / go;
      left[i] += v * l;
      right[i] += v * r;
      if (++i === n) i = 0;
    }
  }
  const lips = notes.filter((x) => x[2] === 'lips');
  [...new Set(lips.map((x) => x[5]))].forEach((pan, i) => whistled(lips.filter((x) => x[5] === pan), sides, 11 + i));
  if (song.lead[0] !== 'lips') sides.forEach(crisp);
  room(sides, song.live);
  // every song as loud as the others
  let sum = 0;
  for (const x of sides) for (const v of x) sum += v * v;
  const level = LOUD / Math.sqrt(sum / (2 * n));
  for (const x of sides) for (let i = 0; i < n; i++) x[i] *= level;
  return sides;
}

/** Plays the tune of a theme, round and round. It is made in a worker (tune.js), away
 *  from the game's frames, and the last two are kept: the lobby's and a map's. */
export class Music {
  /** Plays into `out`, a node of the audio context `ctx`. */
  constructor(ctx, out) {
    this.ctx = ctx;
    this.out = ctx.createGain();
    this.out.connect(out);
    this.made = {};
    this.now = null;
  }

  /** A theme's tune as an audio buffer. */
  ready(name) {
    const tune = this.made[name] ?? this.make(name);
    const before = Object.keys(this.made).find((n) => n !== name);
    this.made = { [name]: tune, ...(before && { [before]: this.made[before] }) };
    return tune;
  }

  /** The recorded instruments, all in one long sound. It is kept packed: unpacked it takes 20 MB. */
  async band() {
    const load = async (from) => {
      const r = await fetch(new URL(`./assets/band.mp3${from}`, import.meta.url));
      if (!r.ok) throw new Error(`assets/band.mp3: ${r.status}`);
      return r.arrayBuffer();
    };
    // ?here: from the page's own address, see HERE in main.js
    this.packed ??= load('').catch(() => load('?here'));
    try {
      const sound = await new OfflineAudioContext(1, 1, RATE).decodeAudioData((await this.packed).slice(0));
      return sound.getChannelData(0).slice();
    } catch (e) {
      this.packed = undefined;
      throw e;
    }
  }

  async make(name) {
    const recorded = arrange(SONGS[name]).notes.some(([, , voice]) => BAND[voice]);
    const band = recorded ? await this.band() : null;
    const worker = new Worker(new URL('./tune.js', import.meta.url), { type: 'module' });
    try {
      const sides = await new Promise((done, fail) => {
        worker.onmessage = (e) => done(e.data);
        worker.onerror = (e) => fail(new Error(e.message || 'tune.js did not load'));
        worker.postMessage({ name, band }, band ? [band.buffer] : []);
      });
      const buffer = this.ctx.createBuffer(2, sides[0].length, RATE);
      sides.forEach((x, k) => buffer.copyToChannel(x, k));
      return buffer;
    } finally {
      worker.terminate();
    }
  }

  /** Starts a theme's tune from the top, or goes on with it if it is playing. */
  async play(name) {
    if (this.now?.name === name) return;
    this.stop(0.2);
    const mine = (this.now = { name });
    let buffer;
    try {
      buffer = await this.ready(name);
    } catch (e) {
      delete this.made[name];
      console.warn(`no music for ${name}`, e);
      return;
    }
    // stopped or changed meanwhile
    if (this.now !== mine) return;
    const src = this.ctx.createBufferSource();
    src.buffer = buffer;
    src.loop = true;
    const amp = this.ctx.createGain();
    src.connect(amp).connect(this.out);
    src.start();
    Object.assign(mine, { src, amp });
  }

  /** Silent while the page cannot be seen, where the game stands still too. */
  hush(on) {
    this.out.gain.setTargetAtTime(on ? 0 : 1, this.ctx.currentTime, 0.1);
  }

  /** Fades out over `seconds`. */
  stop(seconds = 0.8) {
    const was = this.now;
    this.now = null;
    if (!was?.src) return;
    const t = this.ctx.currentTime;
    was.amp.gain.setValueAtTime(1, t);
    was.amp.gain.linearRampToValueAtTime(0, t + seconds);
    was.src.stop(t + seconds + 0.05);
  }
}
