// The music: one tune for each theme of the maps and one for the lobby, written for this game and played by
// instruments made in code (the `Clip` of sfx.js). Bright, quick and bouncy like the old
// bomb arcades: 120 to 140 beats a minute (the lobby takes it easy), a fat bass, busy little drums off the beat.
//
// A tune is text. In `lead`, bars stand between |, each of 8 eighths: a digit is a degree
// of the scale (' an octave up, a comma an octave down, # sharp), 3/4 two sixteenths,
// - holds the last note and . is silence. `chords` has one a bar (4/5 two halves, M major
// whatever the scale says). `bass` is eighths of 1, 3, 5 or 8 of the chord, `comp`
// sixteenths: x the whole chord, 0 1 2 3 one note of it. Drums are sixteenths: x and o,
// softer. sfx.html plays them all.

import { Clip } from './sfx.js';

const RATE = 44100;
/** How loud a tune is on average (rms), well under a blast. */
const LOUD = 0.085;
const MAJOR = [0, 2, 4, 5, 7, 9, 11];
const MINOR = [0, 2, 3, 5, 7, 8, 10];
const DESERT = [0, 1, 4, 5, 7, 8, 10];

const hz = (midi) => 440 * 2 ** ((midi - 69) / 12);
const clip = (s, seed) => new Clip(s, seed);
/** Overtones `amps` of f, each dying a little sooner than the one below it. */
const stack = (c, f, amps, o) => {
  amps.forEach((v, k) => f * (k + 1) < 12000 && c.tone({ ...o, f0: f * (k + 1), vol: v, d: o.d / (1 + k * (o.fade ?? 0)) }));
  return c;
};

/** Instruments: a note at f Hz. Those in HELD sound until let go, the others ring out. */
const VOICES = {
  whistle: (f) => stack(clip(1.8, 1), f, [0.8, 0.16, 0.07], { dur: 1.8, a: 0.025, d: 4, vib: 0.006, rate: 5.6 })
    .noise({ dur: 0.09, f0: f * 2, q: 2, vol: 0.3, a: 0.01, d: 0.03 }),
  clarinet: (f) => stack(clip(1.6, 2), f, [0.75, 0.05, 0.4, 0.04, 0.2, 0.02, 0.08], { dur: 1.6, a: 0.014, d: 3, vib: 0.004, rate: 5 }),
  brass: (f) => stack(clip(1.6, 3), f, [0.6, 0.5, 0.38, 0.24, 0.15, 0.09], { dur: 1.6, a: 0.022, d: 1.6, fade: 0.35, vib: 0.005, rate: 5.4 }),
  reed: (f) => stack(clip(1.6, 4), f, [0.35, 0.6, 0.55, 0.34, 0.22, 0.12, 0.07], { dur: 1.6, a: 0.012, d: 3, vib: 0.011, rate: 6 }),
  pad: (f) => clip(2.4, 5).tone({ dur: 2.4, f0: f * 0.997, wave: 'tri', vol: 0.5, a: 0.12, d: 4 }).tone({ dur: 2.4, f0: f * 1.003, wave: 'tri', vol: 0.5, a: 0.12, d: 4 }),
  glock: (f) => clip(1.2, 6).bell(0, f, 0.8, 0.26),
  marimba: (f) => clip(0.8, 7).bar(0, f, 1, 0.15),
  vibes: (f) => clip(2, 8).tone({ dur: 2, f0: f, vol: 0.8, a: 0.004, d: 0.55, vib: 0.003, rate: 5 }).tone({ dur: 0.6, f0: f * 4, vol: 0.14, a: 0.002, d: 0.12 }),
  pluck: (f) => stack(clip(0.7, 9), f, [0.8, 0.42, 0.28, 0.14, 0.09], { dur: 0.7, a: 0.002, d: 0.17, fade: 0.6 }).noise({ dur: 0.01, f0: 2600, vol: 0.3, a: 0.001, d: 0.004 }),
  pizz: (f) => stack(clip(0.4, 10), f, [0.9, 0.35, 0.12], { dur: 0.4, a: 0.003, d: 0.085, fade: 0.5 }).noise({ dur: 0.012, f0: 1500, vol: 0.3, a: 0.001, d: 0.005 }),
  bass: (f) => stack(clip(0.9, 11), f, [1, 0.42, 0.2, 0.09], { dur: 0.9, a: 0.004, d: 0.3, fade: 0.6 }),
  tuba: (f) => stack(clip(0.9, 12), f, [0.9, 0.5, 0.26, 0.1], { dur: 0.9, a: 0.016, d: 0.34, fade: 0.3 }),
};
const HELD = new Set(['whistle', 'clarinet', 'brass', 'reed', 'pad', 'bass', 'tuba']);

const DRUMS = {
  kick: () => clip(0.3, 20).tone({ dur: 0.28, f0: 150, f1: 48, bend: 0.4, vol: 1, a: 0.002, d: 0.09 }).noise({ dur: 0.012, f0: 1800, vol: 0.4, a: 0.001, d: 0.004 }),
  snare: () => clip(0.25, 21).tone({ dur: 0.1, f0: 230, f1: 170, wave: 'tri', vol: 0.5, a: 0.001, d: 0.035 }).noise({ dur: 0.22, f0: 2700, q: 0.6, vol: 1.98, a: 0.001, d: 0.05 }),
  clap: () => clip(0.22, 22).noise({ dur: 0.02, f0: 1500, q: 1.4, vol: 2.08, a: 0.001, d: 0.006 }).noise({ at: 0.014, dur: 0.18, f0: 1700, q: 1.2, vol: 2.6, a: 0.001, d: 0.045 }),
  hat: () => clip(0.08, 23).noise({ dur: 0.07, f0: 8500, kind: 'high', vol: 2, a: 0.001, d: 0.016 }),
  open: () => clip(0.3, 24).noise({ dur: 0.28, f0: 7500, kind: 'high', vol: 1.35, a: 0.001, d: 0.08 }),
  shaker: () => clip(0.12, 25).noise({ dur: 0.11, f0: 6200, q: 1, vol: 1.92, a: 0.022, d: 0.025 }),
  block: () => clip(0.12, 26).tone({ dur: 0.1, f0: 920, vol: 1.2, a: 0.001, d: 0.018 }).tone({ dur: 0.06, f0: 1480, vol: 0.52, a: 0.001, d: 0.01 }),
  conga: () => clip(0.3, 27).tone({ dur: 0.25, f0: 330, f1: 285, bend: 0.4, vol: 0.9, a: 0.002, d: 0.06 }).noise({ dur: 0.015, f0: 1200, vol: 0.64, a: 0.001, d: 0.005 }),
  tumba: () => clip(0.35, 28).tone({ dur: 0.3, f0: 215, f1: 178, bend: 0.4, vol: 1, a: 0.002, d: 0.085 }).noise({ dur: 0.015, f0: 900, vol: 0.64, a: 0.001, d: 0.005 }),
  tom: () => clip(0.45, 29).tone({ dur: 0.4, f0: 165, f1: 92, bend: 0.5, vol: 1, a: 0.002, d: 0.13 }).noise({ dur: 0.05, f0: 700, vol: 0.75, a: 0.001, d: 0.015 }),
  clank: () => clip(0.35, 30).tone({ dur: 0.3, f0: 1130, vol: 0.64, a: 0.001, d: 0.05 }).tone({ dur: 0.3, f0: 1757, vol: 0.56, a: 0.001, d: 0.06 }).tone({ dur: 0.2, f0: 2893, vol: 0.4, a: 0.001, d: 0.035 }).noise({ dur: 0.02, f0: 4000, vol: 0.64, a: 0.001, d: 0.006 }),
  sleigh: () => clip(0.2, 31).noise({ dur: 0.16, f0: 9000, q: 3, vol: 1.68, a: 0.002, d: 0.035 }).tone({ dur: 0.18, f0: 5230, vol: 0.29, a: 0.002, d: 0.05 }).tone({ dur: 0.18, f0: 6890, vol: 0.29, a: 0.002, d: 0.04 }),
  drip: () => clip(0.14, 32).bubble(0, 620, 1300, 0.09, 0.8),
  dum: () => clip(0.4, 33).tone({ dur: 0.35, f0: 128, f1: 84, bend: 0.4, vol: 1, a: 0.002, d: 0.12 }).noise({ dur: 0.02, f0: 600, vol: 0.6, a: 0.001, d: 0.008 }),
  tek: () => clip(0.12, 34).noise({ dur: 0.1, f0: 3300, q: 1.6, vol: 2.2, a: 0.001, d: 0.016 }).tone({ dur: 0.08, f0: 640, vol: 0.35, a: 0.001, d: 0.015 }),
  crash: () => clip(1.4, 35).noise({ dur: 1.35, f0: 5200, kind: 'high', vol: 1.2, a: 0.002, d: 0.35 }),
};

/** The tunes, by the name of the theme (crates/sim/build.rs), and `lobby`. Each is A A B B: the
 *  second time through, `second` joins in a third below. */
export const SONGS = {
  // waiting for the others, in no hurry: clarinet, a strummed guitar, brushes
  lobby: {
    title: 'Chờ bạn vào phòng', bpm: 101, key: 57, scale: MAJOR, lead: ['clarinet', 0.4], second: ['marimba', 0.36], other: ['whistle', 0.44],
    A: { chords: '1 6 2 5 1 6 4/5 1',
      lead: "5 . 1'/2' 3' - 2' 1' . | 6 . 1' 3' - 1' 6 . | 4' . 4'/3' 2' - 6 2' . | 7 . 2' 5' - - . . | 5 . 1'/2' 3' - 2' 1' . | 3' . 1' 6 - 1' 3' . | 4' 3' 1' 6 7 . 2' . | 1' - - . 5 5/6 5 ." },
    B: { chords: '4 5 3 6 2 5 1 5',
      lead: "6 - 1' 4' - 3' 1' . | 2' - 7 5 - - . . | 5 - 7 3' - 2' 7 . | 1' - 6 3 - - . . | 2' . 2'/3' 4' . 3' 2' . | 5' . 4' 2' - 7 . . | 3' . 2' 1' . 5 1' . | 2' - - . 5 6 7 ." },
    bass: ['bass', 0.88, '1 . . 5 8 . 5 .'], comp: ['pluck', 0.22, '..x..xx...x..xx.'], pad: 0.04,
    drums: { kick: ['x.....x...x.....', 0.6], snare: ['....x..o....x...', 0.2], shaker: ['x.o.x.o.x.o.x.oo', 0.24], block: ['...o..o....o..o.', 0.13] },
  },
  // a stroll in the sun: whistle and ukulele
  meadow: {
    title: 'Dạo đồng cỏ', bpm: 125, key: 67, scale: MAJOR, lead: ['whistle', 0.5], second: ['pluck', 0.3], other: ['marimba', 0.5],
    A: { chords: '1 6 4 5 1 6 4/5 1',
      lead: "5 . 3/4 5 1' - 5 . | 6 . 5/6 3 1 - - . | 4 . 4/5 6 1' - 6 . | 5 6 5 3 2 - - . | 5 . 3/4 5 1' - 2' . | 1' . 6/7 1' 6 - 5 . | 4 6 5 4 3 2 . 7, | 1 . 1/1 1 . . 5, ." },
    B: { chords: '4 5 3 6 4 5 1 5',
      lead: "6 - 4 6 1' - 6 . | 7 - 5 7 2' - 7 . | 1'/7 5 3 5 7 - 5 . | 6 . 3 . 6 - - . | 4 . 4/5 6 . 6/7 1' . | 2' . 1' 7 . 5 . . | 1' . 5 3 5 . 1' . | 7 6 5 4 2 - - ." },
    bass: ['bass', 0.62, '1 . 5 . 1 . 5 3'], comp: ['pluck', 0.2, '..x...x...x..xx.'],
    drums: { kick: ['x.....x.x.......', 0.6], clap: ['....x.......x...', 0.3], shaker: ['x.oox.oox.oox.oo', 0.24], block: ['......o...o..o..', 0.2] },
  },
  // skating: glockenspiel over plucked strings
  frost: {
    title: 'Trượt băng', bpm: 120, key: 62, scale: MAJOR, lead: ['glock', 0.42], second: ['vibes', 0.3], other: ['whistle', 0.4],
    A: { chords: '1 5 6 3 4 1 2 5',
      lead: "3' . 5' . 2'/3' 2' 1' . | 2' . 7 . 5 - - . | 1' . 3' . 1'/2' 1' 6 . | 7 . 5 . 3 - - . | 6 . 1' . 4'/3' 2' 1' . | 5 . 1' . 3' - - . | 2' . 4' 3' 2' . 1' . | 7 . 2' . 5 - - ." },
    B: { chords: '4 5 1 6 4 5 1 5',
      lead: "4'/3' 4' . 1' 6 . 1' . | 5'/4' 5' . 2' 7 . 2' . | 3' . 5' 3' 1' . 5 . | 6 . 1' 6 3' - - . | 4' . 3' . 2' . 1' . | 2' . 1' . 7 . 5 . | 3' . 2' . 1' . 5 . | 2' - 7 - 5 - - ." },
    bass: ['bass', 0.6, '1 . . 5 8 . 5 .'], comp: ['pizz', 0.26, '0.1.2.1.3.2.1.2.'], pad: 0.05,
    drums: { kick: ['x.........x.....', 0.55], snare: ['....o.......o...', 0.26], hat: ['..o.x.o...o.x.oo', 0.2], drip: ['.......o......o.', 0.14] },
  },
  // cogs and hammers: a cheeky clarinet march
  workshop: {
    title: 'Xưởng bánh răng', bpm: 124, key: 64, scale: MINOR, lead: ['clarinet', 0.42], second: ['pizz', 0.4], other: ['brass', 0.36],
    A: { chords: '1 1 4 1 6 7 5M 1',
      lead: "1 . 1/1 3 5 . 3 . | 4 3 2 1 5 . . . | 4 . 4/4 6 1' . 6 . | 5 4 3 2 1 . . . | 6 . 6/6 1' 3' . 1' . | 7 . 7/7 2' 4' . 2' . | 2' . #7 . 5 . 4 . | 5 . 3 . 1 . . ." },
    B: { chords: '6 7 1 1 6 7 5M 5M',
      lead: "3' - - 1' 6 . 1' . | 4' - - 2' 7 . 2' . | 5' . 4' 3' . 1' . . | 5/5 5 3 5 1' . . . | 3' . 2' 1' . 6 . . | 2' . 1' 7 . 4 . . | 5 #7 2' 4' . 2' #7 . | 5' . 5 . 5 . . ." },
    bass: ['tuba', 0.6, '1 . 5 . 1 . 5 .'], comp: ['pizz', 0.3, '..x...x...x.x.x.'],
    drums: { kick: ['x.......x.......', 0.6], snare: ['....x..o....x.oo', 0.24], clank: ['..o...x...o...x.', 0.15], hat: ['x.x.x.x.x.x.x.x.', 0.14], block: ['.o.....o.o......', 0.16] },
  },
  // running from the lava: brass and toms
  lava: {
    title: 'Núi lửa thức giấc', bpm: 136, key: 62, scale: MINOR, lead: ['brass', 0.4], second: ['clarinet', 0.26], other: ['reed', 0.34],
    A: { chords: '1 1 6 7 1 1 6/7 1',
      lead: "1 - 1 5 - 4 3 . | 4 3 1 . 5, . 1 . | 6 - 6 1' - 7 6 . | 7 6 5 . 4 . 2 . | 1 - 1 5 - 4 5 . | 1' - 7 . 5 . 3 . | 6 . 1' . 7 . 2' . | 1' . 1'/1' 1' . . . ." },
    B: { chords: '4 1 5M 1 4 6 5M 5M',
      lead: "4' - - 1' 4' - 3' . | 3' - - 1' 5 - - . | 2' - #7 5 2' - 4' . | 3' . 2' . 1' - - . | 4' - 3' 4' 6' - 4' . | 3' - 1' . 6 - - . | 5 . #7 . 2' . 4' . | 5' - - - #7 . . ." },
    bass: ['bass', 0.56, '1 1 8 1 1 8 1 5'], comp: ['pluck', 0.2, 'x..x..x.x..x..x.'],
    drums: { kick: ['x..x..x.x..x....', 0.6], snare: ['....x.......x..o', 0.3], tom: ['......o...o...xx', 0.36], hat: ['x.o.x.o.x.o.x.o.', 0.18] },
  },
  // hide and seek among the ferns: marimba and hand drums
  jungle: {
    title: 'Rừng rậm rộn ràng', bpm: 127, key: 65, scale: MAJOR, lead: ['marimba', 0.62], second: ['whistle', 0.2], other: ['whistle', 0.44],
    A: { chords: '1 1 4 4 1 6 4/5 1',
      lead: "5 . 5 . 1'/6 5 3 . | 5 . 3 . 1 . 2 3 | 4 . 6 . 1'/6 4 . . | 6 . 5/6 5 4 . 2 . | 5 . 5 . 1'/6 5 3 . | 6 . 1' . 3' . 1' . | 2'/1' 6 4 6 7 . 2' . | 1' . 5/5 5 1' . . ." },
    B: { chords: '6 3 4 1 6 3 4 5',
      lead: "1' . 1'/7 6 . 3 6 . | 7 . 7/6 5 . 3 5 . | 6 . 6/5 4 . 1 4 . | 3 . 5 . 1' . . . | 1' . 1'/7 6 . 3' 1' . | 7 . 7/1' 2' . 7 5 . | 6 1' 4' 1' 6 . 4 . | 5 7 2' 7 5 . . ." },
    bass: ['bass', 0.62, '1 . . 1 . . 5 .'], comp: ['pluck', 0.17, 'x..x..x...x.x...'],
    drums: { kick: ['x.....x.....x...', 0.5], conga: ['..o.x..o..o.x.oo', 0.34], tumba: ['x......x..x.....', 0.36], shaker: ['x.oxx.oxx.oxx.ox', 0.22], block: ['x..x..x...x.x...', 0.18] },
  },
  // drifting between the lilies: vibraphone over a light bossa
  lake: {
    title: 'Hồ hoa súng', bpm: 126, key: 63, scale: MAJOR, lead: ['vibes', 0.62], second: ['whistle', 0.16], other: ['whistle', 0.38], seventh: true,
    A: { chords: '1 6 2 5 3 6 2/5 1',
      lead: "3 - - 5 - - 7 . | 1' - 7 6 - 3 . . | 4 - - 6 - - 1' . | 7 - 6 5 - - . . | 7 - - 5 - - 3 . | 6 - 1' 3' - 1' . . | 2' . 1' 6 7 . 5 . | 1' - - - . 5 6 ." },
    B: { chords: '4 5 3 6 4 5 1 5',
      lead: "6 . 1' . 3' - 1' . | 2' - 7 5 - - . . | 5 . 7 . 2' - 7 . | 1' - 6 3 - - . . | 4' - 3' 1' - 6 . . | 2' . 7 . 5 . 4 . | 3 - 5 1' - - . . | 7 - 6 5 4 - 2 ." },
    bass: ['bass', 0.6, '1 - . 5 5 - . 1'], comp: ['pluck', 0.17, '..x..x....x..x..'], pad: 0.06,
    drums: { kick: ['x......xx.......', 0.42], block: ['x..x..x...x..x..', 0.16], shaker: ['x.o.x.o.x.o.x.o.', 0.2], drip: ['...o......o....o', 0.2] },
  },
  // a caravan in a hurry: a reed pipe and goblet drums
  desert: {
    title: 'Đoàn lạc đà', bpm: 140, key: 62, scale: DESERT, lead: ['reed', 0.36], second: ['pluck', 0.3], other: ['whistle', 0.4],
    A: { chords: '1 1 2 1 4 4 2 1',
      lead: "1 . 1/2 3 . 2/3 4 3 | 2/3 2 1 . 5, . 1 . | 2 . 2/3 4 . 6 4 . | 5 4/3 4 3 2/3 2 1 . | 4 . 4/5 6 . 5/6 1' . | 7/1' 7 6 5 4 . . . | 6 . 5/4 4 2 . 4 . | 3/2 3 1 . 1 . . ." },
    B: { chords: '1 2 1 2 4 1 2 1',
      lead: "1' - - 7/1' 2' 1' 7 . | 6 - - 5/6 7 6 5 . | 5/6 5 4 3 . 5 1' . | 2' . 1' . 6 - - . | 4' - 3' 2' 1' . 6 . | 5 . 1' . 3' - - . | 2'/3' 2' 1' 7 6 . 4 . | 3 2 1 . 1 . . ." },
    bass: ['bass', 0.6, '1 . 1 5 . 1 5 .'], comp: ['pluck', 0.2, 'x.0.1.0.x.0.2.0.'],
    drums: { dum: ['x.....x.x.......', 0.6], tek: ['..xo..x...xo..xo', 0.26], shaker: ['x.o.x.o.x.o.x.o.', 0.18], clap: ['....x.......x...', 0.2] },
  },
  // a sleigh through the town: bells and a tuba
  christmas: {
    title: 'Đêm Giáng Sinh', bpm: 120, key: 65, scale: MAJOR, lead: ['glock', 0.42], second: ['clarinet', 0.2], other: ['brass', 0.32],
    A: { chords: '1 4 5 1 6 2 5 1',
      lead: "3' . 5' . 5'/6' 5' 3' . | 4' . 6 . 1' - 6 . | 5 . 7 . 7/1' 2' 7 . | 1' . 5 . 3 - - . | 6 . 1' . 1'/2' 1' 6 . | 4 . 6 . 2' - 1' . | 7 . 5/6 7 2' . 7 . | 1' . 1'/1' 1' . . . ." },
    B: { chords: '4 1 5 1 4 1 2 5',
      lead: "1'/1' 1' 6 1' 4' . 3' . | 3' . 1' . 5 - - . | 2'/2' 2' 7 2' 5' . 4' . | 3' . 5' . 1' - - . | 4' . 3' 2' 1' . 6 . | 5 . 1' . 3' - - . | 2' . 4' . 3' 2' 1' 6 | 7 . 2' . 5' - - ." },
    bass: ['tuba', 0.6, '1 . 5 . 1 . 5 .'], comp: ['pizz', 0.3, '..x...x...x...x.'], pad: 0.04,
    drums: { kick: ['x.......x.......', 0.5], snare: ['....o.......o.oo', 0.2], sleigh: ['x.o.x.o.x.o.x.oo', 0.3], block: ['x..o..o.x..o..o.', 0.13] },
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
export function melody(text) {
  const out = [];
  text.split('|').forEach((bar, b) => {
    const eighths = bar.trim().split(/\s+/);
    if (eighths.length !== 8) throw new Error(`bar ${b + 1} has ${eighths.length} eighths: ${bar}`);
    eighths.forEach((e, k) => {
      const at = b * 16 + k * 2;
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
  const add = (at, len, voice, midi, gain, pan) => notes.push([at * six, len * six, voice, midi, gain, pan]);
  ['A', 'A', 'B', 'B'].forEach((name, k) => {
    const part = song[name];
    const from = k * 128;
    const again = k % 2 === 1;
    // the tune; the first B hands it to another player, the second has both
    const players = name === 'A' || again ? [song.lead] : [song.other];
    if (name === 'B' && again) players.push([song.other[0], song.other[1] * 0.55]);
    for (const [at, len, text] of melody(part.lead)) {
      const midi = degree(song, text);
      if (midi === null) throw new Error(`no note ${text}`);
      const accent = at % 8 === 0 ? 1 : at % 4 === 0 ? 0.92 : 0.82;
      for (const [voice, gain] of players) add(from + at, len * 0.92, voice, midi, gain * accent, 0.06);
      if (again && len >= 2 && !text.startsWith('#')) {
        const m = /(\d)(.*)/.exec(text);
        const under = m[1] > 2 ? `${m[1] - 2}${m[2]}` : `${+m[1] + 5}${m[2].endsWith("'") ? m[2].slice(0, -1) : `${m[2]},`}`;
        add(from + at, len * 0.85, song.second[0], degree(song, under), song.second[1] * accent, 0.35);
      }
    }
    const chords = part.chords.split(' ').flatMap((c) => (c.includes('/') ? c.split('/') : [c, c])).map((c) => chord(song, c));
    const now = (at) => chords[Math.floor(at / 8)];
    // chords near the middle of the keyboard, whichever way up is closest
    const near = (tones, mid) => tones.map((t) => t + 12 * Math.round((mid - t) / 12)).sort((a, b) => a - b);
    const [low, lowGain, line] = song.bass;
    const steps = line.split(' ');
    const [hand, handGain, comp] = song.comp;
    for (let at = 0; at < 128; at++) {
      const tones = now(at);
      const s = at % 16;
      const last = at >= 124;
      if (at % 2 === 0) {
        const b = steps[s / 2];
        if (b !== '.' && b !== '-') {
          const root = near([tones[0]], 41)[0];
          const midi = { 1: root, 3: root + tones[1] - tones[0], 5: root + 7 - (root > 42 ? 12 : 0), 8: root + 12 }[b];
          let len = 2;
          while (steps[s / 2 + len / 2] === '-') len += 2;
          add(from + at, len * 0.85, low, midi, lowGain * (s === 0 ? 1 : 0.85), 0);
        }
      }
      const c = comp[s];
      const keys = near(tones, 64);
      if (c === 'x') keys.forEach((t, i) => add(from + at + i * 0.06, 1.4, hand, t, handGain, -0.28));
      else if (c !== '.') add(from + at, 1.6, hand, c === '3' ? keys[0] + 12 : keys[c], handGain * 1.25, -0.28);
      if (song.pad && at % 8 === 0) keys.forEach((t) => add(from + at, 7.8, 'pad', t, song.pad, 0.2));
      for (const [drum, [beat, gain]] of Object.entries(song.drums)) {
        // the first time through is lighter, and the last beat of a part is a fill
        if ((k === 0 && at < 64 && (drum === 'snare' || drum === 'clap')) || (last && drum !== 'kick')) continue;
        if (beat[s] !== '.') add(from + at, 1, drum, null, gain * (beat[s] === 'x' ? 1 : 0.55), { hat: 0.3, shaker: 0.35, block: -0.4, conga: 0.25, tumba: -0.2, clank: 0.4, drip: -0.45, tek: 0.25, sleigh: 0.2 }[drum] ?? 0);
      }
      if (last) add(from + at, 1, song.drums.tom || song.drums.tumba || song.drums.dum ? Object.keys(song.drums).find((d) => ['tom', 'tumba', 'dum'].includes(d)) : 'snare', null, 0.2 + 0.06 * (at - 124), 0);
    }
    if (k > 0) add(from, 1, 'crash', null, 0.16, 0.15);
  });
  return { length: 512 * six, notes };
}

const samples = {};
/** The recording a note is played from, and how fast: one is made for every 4 half tones. */
function sample(voice, midi) {
  const base = midi === null ? 0 : Math.round(midi / 4) * 4;
  const data = (samples[`${voice}${base}`] ??= midi === null ? DRUMS[voice]().b : VOICES[voice](hz(base)).b);
  return [data, midi === null ? 1 : 2 ** ((midi - base) / 12)];
}

/** Lifts what is above 2 kHz by 5 dB: a little more air, as on a finished record. */
function air(x) {
  const A = 10 ** (5 / 40);
  const w = (2 * Math.PI * 2000) / RATE;
  const cos = Math.cos(w);
  const k = Math.sin(w) * Math.SQRT1_2 * 2 * Math.sqrt(A);
  const a0 = A + 1 - (A - 1) * cos + k;
  const [b0, b1, b2, a1, a2] = [
    A * (A + 1 + (A - 1) * cos + k), -2 * A * (A - 1 + (A + 1) * cos), A * (A + 1 + (A - 1) * cos - k),
    2 * (A - 1 - (A + 1) * cos), A + 1 - (A - 1) * cos - k,
  ].map((v) => v / a0);
  let [x1, x2, y1, y2] = [0, 0, 0, 0];
  const step = (v) => {
    const y = b0 * v + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2;
    [x2, x1, y2, y1] = [x1, v, y1, y];
    return y;
  };
  // it goes round: the start follows on the end
  for (let i = x.length - 2000; i < x.length; i++) step(x[i]);
  for (let i = 0; i < x.length; i++) x[i] = step(x[i]);
}

/** Plays a song into two channels, left and right, to be repeated without a gap: what
 *  rings on past the end is heard over the start. */
export function mix(song) {
  const { length, notes } = arrange(song);
  const n = Math.round(length * RATE);
  const sides = [new Float32Array(n), new Float32Array(n)];
  const [left, right] = sides;
  const go = 0.05 * RATE; // how long a note takes to stop once let go
  for (const [at, len, voice, midi, gain, pan] of notes) {
    const [data, speed] = sample(voice, midi);
    const off = HELD.has(voice) ? Math.floor(len * RATE) : Infinity;
    const l = Math.cos(((pan + 1) * Math.PI) / 4) * gain;
    const r = Math.sin(((pan + 1) * Math.PI) / 4) * gain;
    const steps = Math.min(Math.floor((data.length - 1) / speed), off + go);
    let i = Math.round(at * RATE) % n;
    for (let k = 0; k < steps; k++) {
      const x = k * speed;
      const j = Math.floor(x);
      let v = data[j] + (data[j + 1] - data[j]) * (x - j);
      if (k > off) v *= 1 - (k - off) / go;
      left[i] += v * l;
      right[i] += v * r;
      if (++i === n) i = 0;
    }
  }
  sides.forEach(air);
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

  async make(name) {
    const worker = new Worker(new URL('./tune.js', import.meta.url), { type: 'module' });
    try {
      const sides = await new Promise((done, fail) => {
        worker.onmessage = (e) => done(e.data);
        worker.onerror = (e) => fail(new Error(e.message || 'tune.js did not load'));
        worker.postMessage(name);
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
