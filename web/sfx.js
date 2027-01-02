// The game's sound effects, in the manner of the cute bomb arcades: bubbles that
// bloop, splashy bangs, toy marimba and bells. Every sound is made here by code when
// the page opens (well under a second, nothing to download) and none is a recording
// or a copy of another game's. Tunes and chimes all keep to C major pentatonic, so
// whatever plays together fits together.
//
// The game says what to play and when (crates/client/src/sounds.rs); sfx.html is a
// board of buttons to listen to them one by one.

const RATE = 44100;
const TAU = Math.PI * 2;

/** Pitch of a note such as 'C5' or 'F#4'. */
const note = (s) => {
  const k = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 }[s[0]] + (s[1] === '#' ? 1 : 0);
  return 440 * 2 ** ((k - 9) / 12 + +s.at(-1) - 4);
};

const WAVES = {
  sine: (p) => Math.sin(p),
  tri: (p) => (2 / Math.PI) * Math.asin(Math.sin(p)),
  // a square with its corners off: reedy like a toy, without the buzz
  soft: (p) => Math.tanh(2.6 * Math.sin(p)) * 0.8,
};

/** One sound being made: layers are added to it, then `done` sets how loud it is. */
export class Clip {
  constructor(seconds, seed = 1) {
    this.b = new Float32Array(Math.ceil(seconds * RATE));
    this.seed = seed * 7919;
  }

  /** The same numbers each time, so a sound never changes between visits. */
  rand() {
    // mulberry32: whole 32-bit steps, or the noise falls into a loop and hums
    this.seed = (this.seed + 0x6d2b79f5) | 0;
    let t = Math.imul(this.seed ^ (this.seed >>> 15), 1 | this.seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  }

  /** Adds `sample(t, u)`, t seconds and u 0..1 into the layer: `a` seconds to rise,
   *  then dying away (`d`: seconds to a third), and never cut off with a click. */
  layer(at, dur, vol, a, d, sample) {
    const from = Math.floor(at * RATE);
    const n = Math.min(Math.floor(dur * RATE), this.b.length - from);
    for (let i = 0; i < n; i++) {
      const t = i / RATE;
      const env = Math.min(1, t / a) * Math.exp(-Math.max(0, t - a) / d) * Math.min(1, (n - i) / (0.006 * RATE));
      this.b[from + i] += sample(t, i / n) * env * vol;
    }
    return this;
  }

  /** A tone gliding from f0 to f1; `bend` under 1 does most of it early. */
  tone({ at = 0, dur, f0, f1 = f0, bend = 1, wave = 'sine', vol = 1, a = 0.004, d = dur / 3, vib = 0, rate = 0 }) {
    let p = 0;
    const w = WAVES[wave];
    return this.layer(at, dur, vol, a, d, (t, u) => {
      const f = f0 * (f1 / f0) ** (u ** bend) * (1 + vib * Math.sin(TAU * rate * t));
      p += (TAU * f) / RATE;
      return w(p);
    });
  }

  /** Noise through a filter gliding from f0 to f1: `kind` low, band or high. */
  noise({ at = 0, dur, f0, f1 = f0, bend = 1, q = 0.8, kind = 'band', vol = 1, a = 0.003, d = dur / 3 }) {
    let low = 0;
    let band = 0;
    return this.layer(at, dur, vol, a, d, (t, u) => {
      const g = Math.tan((Math.PI * Math.min(f0 * (f1 / f0) ** (u ** bend), 18000)) / RATE);
      const v0 = this.rand() * 2 - 1;
      // a state-variable filter, trapezoidal: steady however fast it glides
      const v1 = (band + g * (v0 - low)) / (1 + g * (g + 1 / q));
      const v2 = low + g * v1;
      band = 2 * v1 - band;
      low = 2 * v2 - low;
      return kind === 'low' ? v2 : kind === 'band' ? v1 / q : v0 - v1 / q - v2;
    });
  }

  /** A bubble: a round note that swoops up as it closes. */
  bubble(at, f0, f1, dur, vol = 1) {
    return this.tone({ at, dur, f0, f1, bend: 1.4, vol, a: 0.005, d: dur * 0.45 })
      .tone({ at, dur: dur * 0.6, f0: f0 * 2, f1: f1 * 2, bend: 1.4, vol: vol * 0.18, d: dur * 0.2 });
  }

  /** Drops falling back after a splash. */
  drops(at, span, n, lo, hi, vol) {
    for (let k = 0; k < n; k++) {
      const f = lo * (hi / lo) ** this.rand();
      this.bubble(at + span * ((k + this.rand() * 0.8) / n), f, f * (1.5 + this.rand() * 0.6), 0.05 + this.rand() * 0.04, vol * (1 - (0.6 * k) / n));
    }
    return this;
  }

  /** A toy marimba bar. */
  bar(at, f, vol = 1, d = 0.13) {
    return this.tone({ at, dur: d * 5, f0: f, vol, a: 0.002, d })
      .tone({ at, dur: d * 1.4, f0: f * 3.93, vol: vol * 0.3, a: 0.001, d: d * 0.28 })
      .noise({ at, dur: 0.012, f0: 2400, vol: vol * 0.35, a: 0.001, d: 0.004 });
  }

  /** A small bell. */
  bell(at, f, vol = 1, d = 0.22) {
    return this.tone({ at, dur: d * 4.5, f0: f, vol, a: 0.002, d })
      .tone({ at, dur: d * 3, f0: f * 2.003, vol: vol * 0.35, a: 0.002, d: d * 0.6 })
      .tone({ at, dur: d * 1.6, f0: f * 4.2, vol: vol * 0.16, a: 0.001, d: d * 0.25 });
  }

  /** A reedy toy trumpet, for tunes. */
  horn(at, f, dur, vol = 1) {
    return this.tone({ at, dur, f0: f * 0.97, f1: f, bend: 0.12, wave: 'soft', vol: vol * 0.5, a: 0.012, d: dur * 1.2, vib: 0.006, rate: 6 })
      .tone({ at, dur, f0: f * 2, wave: 'sine', vol: vol * 0.16, a: 0.012, d: dur });
  }

  /** A few fading repeats, for a little room round the sound. */
  echo(gap, back, times = 3) {
    const dry = this.b.slice();
    for (let k = 1; k <= times; k++) {
      const off = Math.floor(k * gap * RATE);
      for (let i = off; i < this.b.length; i++) this.b[i] += dry[i - off] * back ** k;
    }
    return this;
  }

  /** Pushes all so far against a soft ceiling, `k` times as hard as its peak: the body
   *  swells up to the attack, and small speakers get overtones of a low note to play. */
  drive(k) {
    const top = this.b.reduce((m, v) => Math.max(m, Math.abs(v)), 0) || 1;
    for (let i = 0; i < this.b.length; i++) this.b[i] = Math.tanh((this.b[i] / top) * k);
    return this;
  }

  /** Makes the loudest 50 ms `level` loud (rumble below 150 Hz, which small speakers
   *  hardly play, counts for little), rounding off what would go over the top. `after`
   *  turns down the finished sound, its peaks too. */
  done(level, after = 1) {
    const b = this.b;
    const size = Math.floor(0.05 * RATE);
    const c = Math.exp((-TAU * 150) / RATE);
    let y = 0;
    let x0 = 0;
    let sum = 0;
    let top = 0;
    const sq = new Float32Array(b.length);
    for (let i = 0; i < b.length; i++) {
      y = c * (y + b[i] - x0);
      x0 = b[i];
      sq[i] = y * y;
      sum += sq[i] - (i >= size ? sq[i - size] : 0);
      top = Math.max(top, sum);
    }
    const gain = level / Math.sqrt(top / size || 1);
    for (let i = 0; i < b.length; i++) {
      const v = b[i] * gain;
      const m = Math.abs(v);
      b[i] = after * (m < 0.6 ? v : Math.sign(v) * (0.6 + 0.36 * Math.tanh((m - 0.6) / 0.36)));
    }
    return b;
  }
}

const clip = (seconds, seed) => new Clip(seconds, seed);
/** Notes one after the other: `tune(c, 'bar', 'C5 E5 G5', 0.08)`. */
const tune = (c, how, notes, gap, vol = 1, ...more) => {
  notes.split(' ').forEach((n, k) => n !== '-' && c[how](k * gap, note(n), ...(how === 'horn' ? [more[0] ?? gap * 1.1, vol] : [vol, ...more])));
  return c;
};

/** Every sound by name: those of the enum `Sound` in sounds.rs, then the page's own. */
export const SOUNDS = {
  // ---- bombs
  // a water balloon set down: bloop
  place: () => clip(0.2, 1).bubble(0, 210, 560, 0.13).noise({ dur: 0.03, f0: 900, f1: 400, vol: 0.4, d: 0.01 }).bubble(0.075, 480, 900, 0.07, 0.3).done(0.2),
  // the bang: a thump deeper than most speakers go, over in an eighth of a second, its
  // overtones to be heard by, a short wide smack on top, and a little air and rumble after
  blast: () => clip(0.62, 120)
    .tone({ dur: 0.32, f0: 48, f1: 88, bend: 0.8, vol: 1.4, a: 0.004, d: 0.035 })
    .tone({ dur: 0.2, f0: 210, f1: 120, bend: 0.6, vol: 0.5, a: 0.002, d: 0.035 })
    .drive(2)
    .noise({ dur: 0.12, f0: 1000, f1: 700, q: 0.6, vol: 4.2, a: 0.002, d: 0.024 })
    .noise({ dur: 0.1, f0: 3200, f1: 2000, q: 0.8, vol: 2.2, a: 0.002, d: 0.022 })
    .noise({ at: 0.02, dur: 0.6, f0: 1500, f1: 420, bend: 0.7, q: 0.5, vol: 0.75, a: 0.02, d: 0.14 })
    .tone({ at: 0.04, dur: 0.5, f0: 118, f1: 74, vol: 0.22, a: 0.03, d: 0.13 }).done(0.4, 0.62),
  // a foot meets a rubber ball
  kick: () => clip(0.3, 3).noise({ dur: 0.03, f0: 1500, f1: 500, vol: 0.8, d: 0.01 })
    .tone({ dur: 0.26, f0: 190, f1: 430, bend: 0.6, wave: 'tri', vol: 1, d: 0.1, vib: 0.09, rate: 24 }).done(0.2),
  throw: () => clip(0.36, 4).tone({ dur: 0.32, f0: 380, f1: 1150, bend: 0.8, vol: 0.8, a: 0.02, d: 0.16 })
    .noise({ dur: 0.3, f0: 700, f1: 2600, q: 1.4, vol: 0.45, a: 0.05, d: 0.12 }).done(0.15),
  land: () => clip(0.3, 5).bubble(0, 170, 420, 0.12).bubble(0.13, 230, 520, 0.09, 0.45).bubble(0.22, 290, 600, 0.06, 0.2).done(0.16),
  // something falling from the sky
  whistle: () => clip(0.5, 6).tone({ dur: 0.48, f0: 1500, f1: 420, bend: 1.3, vol: 1, a: 0.03, d: 0.6, vib: 0.012, rate: 18 }).done(0.09),
  // a wooden box: two knocks and splinters
  crate: () => clip(0.3, 7).bar(0, 300, 0.8, 0.035).bar(0.035, 225, 0.7, 0.04)
    .noise({ dur: 0.05, f0: 1500, f1: 700, q: 1.2, vol: 1, a: 0.001, d: 0.016 }).noise({ at: 0.05, dur: 0.16, f0: 3000, f1: 1500, q: 2, vol: 0.35, d: 0.04 }).done(0.15),

  // ---- players
  // three quick steps up on a glockenspiel
  item: () => tune(clip(0.7, 10), 'bell', 'G5 C6 E6', 0.055, 0.8, 0.12).done(0.17),
  // the rare ones: a run up to a held sparkle
  power: () => tune(clip(1.25, 11), 'bell', 'C5 E5 G5 C6 E6 G6', 0.055, 0.7, 0.14).bell(0.33, note('C7'), 0.6, 0.2)
    .horn(0.33, note('C5'), 0.3, 0.4).horn(0.33, note('G5'), 0.3, 0.3).echo(0.09, 0.3, 2).done(0.2),
  // shut in a bubble: it swells round you, wobbling
  trap: () => clip(0.75, 12).bubble(0, 160, 520, 0.16).tone({ at: 0.1, dur: 0.6, f0: 340, f1: 620, bend: 0.7, vol: 0.8, a: 0.05, d: 0.28, vib: 0.1, rate: 11 })
    .tone({ at: 0.1, dur: 0.5, f0: 680, f1: 1240, bend: 0.7, vol: 0.14, a: 0.05, d: 0.2, vib: 0.1, rate: 11 }).done(0.23),
  // the needle: a prick, the pop, and off you go
  free: () => tune(clip(0.8, 13).noise({ dur: 0.03, f0: 5200, f1: 2500, vol: 0.8, a: 0.001, d: 0.008 }).tone({ dur: 0.06, f0: 1300, f1: 300, bend: 0.5, vol: 0.9, a: 0.001, d: 0.02 }).drops(0.04, 0.16, 4, 700, 1600, 0.3),
    'bell', '- - E6 G6 C7', 0.05, 0.6, 0.12).done(0.2),
  // the bubble bursts with its hero in it: a pop, then down the stairs
  out: () => tune(clip(1, 14).tone({ dur: 0.09, f0: 1000, f1: 160, bend: 0.5, vol: 1.2, a: 0.001, d: 0.03 }).noise({ dur: 0.16, f0: 2800, f1: 700, vol: 0.8, a: 0.001, d: 0.04 }),
    'bar', '- E5 D5 C5 A4', 0.1, 0.6, 0.09).tone({ at: 0.5, dur: 0.4, f0: 440, f1: 175, bend: 0.8, wave: 'tri', vol: 0.5, a: 0.01, d: 0.2, vib: 0.03, rate: 9 }).done(0.23),
  shield: () => clip(0.7, 15).bell(0, note('G6'), 0.8, 0.12).bell(0.02, note('E6') * 1.01, 0.5, 0.16).noise({ dur: 0.2, f0: 6000, f1: 3000, q: 1.5, vol: 0.5, d: 0.05 })
    .tone({ dur: 0.18, f0: 500, f1: 240, vol: 0.5, d: 0.06 }).done(0.19),
  // ice closing up: thin glass, higher and higher
  freeze: () => tune(clip(0.7, 16).noise({ dur: 0.3, f0: 3500, f1: 7500, q: 3, vol: 0.5, a: 0.02, d: 0.09 }), 'bell', 'E6 G6 A6 D7 E7', 0.035, 0.5, 0.07).done(0.16),
  // tied up in silk: a sticky twang, and the threads creak tight
  tied: () => clip(0.7, 57).tone({ dur: 0.3, f0: 620, f1: 150, bend: 0.4, wave: 'tri', vol: 0.9, a: 0.002, d: 0.12, vib: 0.09, rate: 34 }).noise({ dur: 0.14, f0: 2600, f1: 700, q: 2, vol: 0.7, a: 0.002, d: 0.05 })
    .tone({ at: 0.2, dur: 0.16, f0: 240, f1: 330, wave: 'soft', vol: 0.35, a: 0.03, d: 0.07, vib: 0.14, rate: 47 }).tone({ at: 0.4, dur: 0.18, f0: 270, f1: 390, wave: 'soft', vol: 0.3, a: 0.03, d: 0.08, vib: 0.14, rate: 53 }).done(0.19),
  // gone here, there again: a swish up that ends in a bright pop
  blink: () => clip(0.5, 18).noise({ dur: 0.16, f0: 900, f1: 5200, q: 2.2, vol: 0.7, a: 0.03, d: 0.07 }).tone({ dur: 0.15, f0: 320, f1: 1500, bend: 0.6, vol: 0.5, a: 0.02, d: 0.09 })
    .bubble(0.15, 700, 1500, 0.05, 0.8).bell(0.16, note('E7'), 0.45, 0.1).done(0.18),
  // the skull: two low wooden notes sinking, with a wobble
  curse: () => tune(clip(0.8, 19), 'bar', 'D#4 A3', 0.13, 0.8, 0.11).tone({ at: 0.24, dur: 0.45, f0: 311, f1: 147, bend: 0.8, wave: 'tri', vol: 0.6, a: 0.01, d: 0.22, vib: 0.06, rate: 8 }).done(0.2),
  back: () => tune(clip(0.85, 17).bubble(0, 240, 620, 0.12, 0.8), 'bar', '- C5 G5 C6', 0.075, 0.8, 0.12).done(0.18),

  // ---- the round
  count: () => clip(0.45, 20).bar(0, note('G4'), 1, 0.085).bar(0, note('G5'), 0.35, 0.05).done(0.22),
  go: () => clip(0.95, 21).bar(0, note('C5'), 0.7).bar(0, note('E5'), 0.6).bar(0, note('G5'), 0.6).horn(0, note('C5'), 0.42, 0.6).horn(0, note('G5'), 0.42, 0.5)
    .bell(0.04, note('C6'), 0.5, 0.2).echo(0.1, 0.25, 2).done(0.25),
  // the last ten seconds
  tick: () => clip(0.14, 22).bar(0, note('E6'), 1, 0.025).done(0.13),
  win: () => tune(tune(clip(2.6, 23), 'horn', 'G4 C5 E5 G5 - E5 G5', 0.115, 0.7), 'bar', 'G5 C6 E6 G6 - E6 G6', 0.115, 0.5)
    .horn(0.86, note('C6'), 0.75, 0.8).horn(0.86, note('E5'), 0.75, 0.5).horn(0.86, note('G5'), 0.75, 0.5).bell(0.86, note('C7'), 0.5, 0.35)
    .bar(0.86, note('C4'), 0.9, 0.3).drops(1.0, 0.9, 12, 900, 2600, 0.12).echo(0.13, 0.25, 3).done(0.24),
  lose: () => tune(clip(2, 24), 'horn', 'E5 - D5 - C5 -', 0.13, 0.7, 0.24)
    .tone({ at: 0.8, dur: 0.95, f0: note('A4'), f1: note('E4'), bend: 1.6, wave: 'soft', vol: 0.4, a: 0.02, d: 0.6, vib: 0.03, rate: 6 })
    .bar(0, note('C4'), 0.5, 0.2).bar(0.8, note('A3'), 0.7, 0.25).done(0.2),
  draw: () => tune(clip(1.4, 25), 'bar', 'G5 E5 G5 E5 D5', 0.14, 0.8, 0.16).horn(0.56, note('D5'), 0.4, 0.4).done(0.2),

  // ---- the air raid
  siren: () => clip(1.25, 30).tone({ dur: 1.2, f0: 620, f1: 620, wave: 'soft', vol: 0.8, a: 0.03, d: 2, vib: 0.22, rate: 2.5 })
    .tone({ dur: 1.2, f0: 930, f1: 930, vol: 0.2, a: 0.03, d: 2, vib: 0.22, rate: 2.5 }).done(0.12),
  // a toy propeller going by, falling as it leaves
  plane: () => clip(1.7, 31).layer(0, 1.65, 1, 0.5, 0.6, (() => {
    let p = 0;
    return (t, u) => {
      p += (TAU * (150 - 45 * u)) / RATE;
      return Math.tanh(2 * Math.sin(p)) * (0.6 + 0.4 * Math.sin(TAU * 26 * t)) * 0.6 + Math.sin(3 * p) * 0.25;
    };
  })()).noise({ dur: 1.6, f0: 900, f1: 500, vol: 0.35, a: 0.5, d: 0.5 }).done(0.13),

  // ---- the gift plane
  // look up, presents: a post horn's call and little bells answering
  gifts: () => tune(tune(clip(1.7, 32), 'horn', 'G4 C5 E5 G5 - E5 G5', 0.105, 0.62), 'bell', '- - - - - - - - G6 E6 G6 C7', 0.1, 0.55, 0.16)
    .horn(0.63, note('C5'), 0.34, 0.4).bar(0, note('C4'), 0.5, 0.12).bar(0.42, note('G4'), 0.4, 0.12).echo(0.12, 0.25, 2).done(0.17),
  // a stout old plane with two engines, put-put-putting by and falling as it leaves
  cargo: () => clip(3.4, 33).layer(0, 3.35, 1, 1.5, 0.85, (() => {
    let p = 0;
    let q = 0;
    return (t, u) => {
      const by = 1 / (1 + Math.exp((u - 0.5) * 9)); // 1 as it comes, 0 as it goes
      p += (TAU * (102 + 26 * by)) / RATE;
      q += (TAU * (13 + 3 * by)) / RATE;
      const put = Math.max(0, Math.sin(q)) ** 2 + 0.55 * Math.max(0, Math.sin(q * 1.03 + 2)) ** 2;
      return Math.tanh(1.7 * Math.sin(p) + 0.5 * Math.sin(2.01 * p)) * (0.25 + 0.75 * put) + (0.34 * Math.sin(4.02 * p) + 0.24 * Math.sin(6.03 * p)) * put;
    };
  })()).noise({ dur: 3.3, f0: 800, f1: 450, vol: 0.25, a: 1.5, d: 0.8 }).done(0.12),
  // a parachute: silk rushing out, then pomf, full of air
  chute: () => clip(0.45, 34).noise({ dur: 0.13, f0: 900, f1: 2900, q: 1.1, vol: 0.8, a: 0.04, d: 0.06 })
    .noise({ at: 0.11, dur: 0.26, f0: 620, f1: 260, q: 0.7, vol: 1.6, a: 0.008, d: 0.07 }).tone({ at: 0.11, dur: 0.2, f0: 235, f1: 150, bend: 0.7, vol: 0.55, a: 0.006, d: 0.06 }).done(0.11),
  // a gift sets down: a soft thump and two small bells
  parcel: () => clip(0.6, 35).tone({ dur: 0.16, f0: 260, f1: 120, bend: 0.6, vol: 1, a: 0.003, d: 0.045 }).noise({ dur: 0.07, f0: 700, f1: 350, vol: 0.5, a: 0.002, d: 0.02 })
    .bell(0.06, note('E6'), 0.45, 0.09).bell(0.12, note('A6'), 0.45, 0.11).done(0.14),

  // ---- monsters and bosses
  squish: () => clip(0.42, 40).tone({ dur: 0.14, f0: 720, f1: 190, bend: 0.7, vol: 1, d: 0.06, vib: 0.08, rate: 30 }).noise({ dur: 0.07, f0: 1300, f1: 500, vol: 0.6, d: 0.02 })
    .drops(0.1, 0.22, 4, 500, 1200, 0.45).done(0.18),
  hit: () => clip(0.32, 41).tone({ dur: 0.2, f0: 420, f1: 130, bend: 0.5, wave: 'tri', vol: 1, a: 0.001, d: 0.07 }).noise({ dur: 0.05, f0: 2200, f1: 900, vol: 0.7, a: 0.001, d: 0.014 }).done(0.22),
  bossdown: () => tune(clip(2.4, 42).tone({ dur: 1.1, f0: 420, f1: 60, bend: 0.9, wave: 'soft', vol: 0.7, a: 0.01, d: 0.7, vib: 0.08, rate: 13 })
    .noise({ dur: 1, f0: 1800, f1: 200, vol: 0.5, a: 0.02, d: 0.35 }).drops(0.3, 0.9, 10, 300, 1300, 0.4), 'bell', '- - - - - - - - - C5 E5 G5 C6 E6', 0.12, 0.6, 0.2).done(0.24),
  // the boss is on its way
  alarm: () => tune(clip(1.6, 43), 'horn', 'A4 - D#5 - A4 - D#5 -', 0.17, 0.9, 0.24).tone({ dur: 1.4, f0: 70, f1: 110, wave: 'tri', vol: 0.5, a: 0.2, d: 1.4 }).done(0.17),
  // gathering for an attack
  charge: () => clip(0.75, 44).tone({ dur: 0.7, f0: 130, f1: 520, bend: 1.5, wave: 'tri', vol: 0.9, a: 0.12, d: 1.2, vib: 0.05, rate: 19 }).done(0.14),
  // something heavy comes down
  slam: () => clip(0.75, 45).tone({ dur: 0.5, f0: 210, f1: 42, bend: 0.45, vol: 1.2, a: 0.002, d: 0.17 }).tone({ dur: 0.14, f0: 420, f1: 120, bend: 0.5, wave: 'tri', vol: 0.7, a: 0.001, d: 0.045 })
    .noise({ dur: 0.45, f0: 900, f1: 160, kind: 'low', vol: 0.9, a: 0.003, d: 0.12 }).done(0.28),
  rumble: () => clip(1.05, 46).noise({ dur: 1, f0: 240, f1: 420, kind: 'low', q: 1.5, vol: 1.6, a: 0.15, d: 0.6 }).drops(0.1, 0.85, 9, 130, 300, 0.8).done(0.18),
  ice: () => tune(clip(0.95, 47).noise({ dur: 0.7, f0: 5200, f1: 1900, q: 1.4, vol: 0.7, a: 0.004, d: 0.18 }), 'bell', 'E7 D7 A6 G6 E6 D6', 0.06, 0.6, 0.08).done(0.18),
  leap: () => clip(0.45, 48).tone({ dur: 0.36, f0: 200, f1: 760, bend: 0.7, wave: 'tri', vol: 1, a: 0.01, d: 0.18 }).noise({ dur: 0.38, f0: 500, f1: 1900, vol: 0.5, a: 0.05, d: 0.14 }).done(0.17),
  dig: () => {
    const c = clip(0.75, 49);
    for (let k = 0; k < 5; k++) c.noise({ at: k * 0.12, dur: 0.1, f0: 1100 - k * 90, f1: 380, q: 1.1, vol: 1, a: 0.008, d: 0.03 }).tone({ at: k * 0.12, dur: 0.08, f0: 190, f1: 95, vol: 0.7, d: 0.03 });
    return c.done(0.18);
  },
  zap: () => clip(0.6, 50).layer(0, 0.5, 0.9, 0.001, 0.13, (() => {
    let p = 0;
    return (t, u) => {
      p += (TAU * (1500 * (0.16 ** u)) * (1 + 0.35 * Math.sin(TAU * 71 * t))) / RATE;
      return Math.tanh(3 * Math.sin(p)) * 0.7;
    };
  })()).noise({ dur: 0.4, f0: 5000, f1: 1500, vol: 0.8, a: 0.001, d: 0.07 }).done(0.2),
  spray: () => clip(0.95, 51).noise({ dur: 0.9, f0: 900, f1: 2100, bend: 0.5, q: 0.8, vol: 1, a: 0.04, d: 0.5 }).drops(0.05, 0.8, 14, 380, 1100, 0.35).done(0.18),
  wind: () => clip(1.2, 52).noise({ dur: 1.15, f0: 420, f1: 1300, q: 4, vol: 1, a: 0.3, d: 0.5 }).noise({ dur: 1.15, f0: 1700, f1: 700, q: 4, vol: 0.5, a: 0.4, d: 0.4 }).done(0.15),
  spin: () => clip(0.85, 53).layer(0, 0.8, 1, 0.08, 1, (() => {
    let p = 0;
    let q = 0;
    return (t, u) => {
      p += (TAU * (240 + 420 * u)) / RATE;
      q += (TAU * (7 + 22 * u)) / RATE;
      return WAVES.tri(p) * (0.5 + 0.5 * Math.sin(q));
    };
  })()).done(0.15),
  roar: () => clip(1.05, 54).layer(0, 1, 1, 0.07, 0.6, (() => {
    let p = 0;
    return (t, u) => {
      p += (TAU * (150 + 95 * Math.sin(Math.PI * u ** 0.7)) * (1 + 0.05 * Math.sin(TAU * 27 * t))) / RATE;
      return Math.tanh(2.4 * (Math.sin(p) + 0.5 * Math.sin(2 * p + 0.4) + 0.3 * Math.sin(3 * p))) * 0.7;
    };
  })()).noise({ dur: 0.95, f0: 500, f1: 900, vol: 0.35, a: 0.08, d: 0.4 }).done(0.2),
  // stars round its head
  dizzy: () => clip(1.15, 55).tone({ dur: 1.1, f0: 900, f1: 620, vol: 0.7, a: 0.03, d: 0.6, vib: 0.16, rate: 6.5 }).bell(0.1, note('E6'), 0.3, 0.1).bell(0.42, note('G6'), 0.3, 0.1).bell(0.74, note('E6'), 0.25, 0.1).done(0.1),
  // a tusk of steel snaps: a dry crack, and it rings
  crack: () => clip(0.7, 56).noise({ dur: 0.05, f0: 4200, f1: 1300, q: 1, vol: 1.2, a: 0.001, d: 0.014 }).tone({ dur: 0.12, f0: 880, f1: 150, bend: 0.5, wave: 'tri', vol: 1, a: 0.001, d: 0.04 })
    .noise({ at: 0.045, dur: 0.06, f0: 2600, f1: 1000, q: 1.4, vol: 0.7, a: 0.001, d: 0.016 }).bell(0.012, 2310, 0.45, 0.16).bell(0.02, 3170, 0.25, 0.12).done(0.24),

  // webs on their way: the pod whips down, and the threads sing out after it
  web: () => clip(0.75, 58).noise({ dur: 0.3, f0: 800, f1: 4600, bend: 0.6, q: 2.4, vol: 0.9, a: 0.03, d: 0.11 }).tone({ dur: 0.34, f0: 1900, f1: 420, bend: 0.5, wave: 'tri', vol: 0.45, a: 0.004, d: 0.13, vib: 0.05, rate: 41 })
    .tone({ at: 0.5, dur: 0.12, f0: 520, f1: 190, bend: 0.5, wave: 'tri', vol: 0.5, a: 0.002, d: 0.04 }).done(0.17),

  // ---- the page's own
  // two round pops, the second a mere touch
  click: () => clip(0.16, 60).tone({ dur: 0.08, f0: 330, f1: 720, bend: 1.1, wave: 'sine', a: 0.004, d: 0.09 })
    .tone({ at: 0.086, dur: 0.05, f0: 780, f1: 900, vol: 0.6, a: 0.004, d: 0.02 }).done(0.11),
  // a warm swoop, bells climbing out of it and a glitter left in the air
  start: () => tune(clip(1.7, 61), 'bell', '- - G5 C6 E6 G6 C7', 0.075, 0.5, 0.2)
    .tone({ dur: 0.42, f0: note('C4'), f1: note('G5'), bend: 2.2, wave: 'soft', vol: 0.75, a: 0.01, d: 0.4 })
    .tone({ dur: 0.42, f0: note('C5'), f1: note('G6'), bend: 2.2, vol: 0.3, a: 0.01, d: 0.4 })
    .bar(0.45, note('C5'), 0.6, 0.12).bar(0.45, note('G5'), 0.5, 0.12)
    .bell(0.53, note('E7'), 0.2, 0.2).bell(0.6, note('G7'), 0.17, 0.2).bell(0.68, note('C7') * 2, 0.12, 0.2)
    .echo(0.11, 0.3, 3).done(0.18),
};

/** Those that come over and over: each time a shade higher or lower. */
const VARIED = { place: 0.07, blast: 0.09, crate: 0.1, squish: 0.08, land: 0.06, kick: 0.05, hit: 0.05, chute: 0.07, parcel: 0.05 };
/** Of one sound at once, no more than this: a chain of ten bombs is still one bang. */
const MOST = 5;
/** Nor two within so many seconds, unless the second is the louder. */
const APART = 0.04;
/** How long after a click the browser may take to let the first sound out, in ms. */
const WAKING = 400;

/** The gain for the slider at 0..1; squared, so that its middle sounds half as loud. */
export const loudness = (volume) => volume ** 2 * 1.5;

/** What all sounds go through on their way out: many at once are pressed together, then
 *  comes the volume, and what is still over the top is rounded off, never cut. */
export function mixer(ctx) {
  const press = ctx.createDynamicsCompressor();
  press.threshold.value = -8;
  press.ratio.value = 5;
  press.attack.value = 0.003;
  press.release.value = 0.16;
  const volume = ctx.createGain();
  // a shaper takes -1..1 only: scaled down going in, its curve scales back up
  const room = 4;
  const down = ctx.createGain();
  down.gain.value = 1 / room;
  const round = ctx.createWaveShaper();
  round.curve = Float32Array.from({ length: 4097 }, (_, i) => {
    const v = (i / 2048 - 1) * room;
    const m = Math.abs(v);
    return m < 0.7 ? v : Math.sign(v) * (0.7 + 0.27 * Math.tanh((m - 0.7) / 0.27));
  });
  press.connect(volume).connect(down).connect(round).connect(ctx.destination);
  return { into: press, volume };
}

/** Plays the sounds. Browsers keep a page silent until it is clicked or typed on:
 *  what is asked for before that is dropped, not kept for later. */
export class Sfx {
  constructor() {
    this.volume = 0.7;
    this.muted = false;
    this.ctx = null;
    this.clips = {};
    this.on = {};
    this.last = {};
    this.woken = -Infinity;
    /** What was asked for lately, heard or not, for tests and the console:
     *  [name, gain, pan]. */
    this.log = [];
    const wake = () => this.wake();
    // a touch only counts once the finger is up
    for (const e of ['pointerdown', 'pointerup', 'keydown']) addEventListener(e, wake, { capture: true });
  }

  wake() {
    this.woken = performance.now();
    if (!this.ctx) {
      if (!window.AudioContext) return;
      this.ctx = new AudioContext({ latencyHint: 'interactive' });
      ({ into: this.into, volume: this.out } = mixer(this.ctx));
      this.level();
      this.make();
    }
    if (this.ctx.state !== 'running') this.ctx.resume().catch(() => {});
  }

  /** Makes the sounds a few at a time, so that no frame waits for all of them. */
  make() {
    const left = Object.keys(SOUNDS).filter((n) => !this.clips[n]);
    const some = () => {
      const until = performance.now() + 5;
      while (left.length && performance.now() < until) this.clip(left.shift());
      if (left.length) setTimeout(some, 0);
    };
    some();
  }

  clip(name) {
    if (!this.clips[name]) {
      const data = SOUNDS[name]();
      const buf = this.ctx.createBuffer(1, data.length, RATE);
      buf.copyToChannel(data, 0);
      this.clips[name] = buf;
    }
    return this.clips[name];
  }

  /** Sets how loud all of it is, 0..1, and whether it is off. */
  level(volume = this.volume, muted = this.muted) {
    this.volume = volume;
    this.muted = muted;
    if (this.ctx) this.out.gain.setTargetAtTime(muted ? 0 : loudness(volume), this.ctx.currentTime, 0.015);
  }

  /** Plays `name`, `gain` 0..1 loud, from the left (-1) to the right (1). */
  play(name, gain = 1, pan = 0) {
    if (!SOUNDS[name]) return console.warn(`no sound called ${name}`);
    if (this.log.push([name, gain, pan]) > 300) this.log.shift();
    if (!this.ctx || this.muted || !this.volume) return;
    if (this.ctx.state !== 'running' && performance.now() - this.woken > WAKING) return;
    const now = this.ctx.currentTime;
    const last = this.last[name];
    if ((this.on[name] ?? 0) >= MOST || (last && now - last.at < APART && gain <= last.gain)) return;
    this.last[name] = { at: now, gain };
    const src = this.ctx.createBufferSource();
    src.buffer = this.clip(name);
    src.playbackRate.value = 1 + (Math.random() * 2 - 1) * (VARIED[name] ?? 0);
    const amp = this.ctx.createGain();
    amp.gain.value = gain;
    const side = this.ctx.createStereoPanner();
    side.pan.value = pan;
    src.connect(amp).connect(side).connect(this.into);
    this.on[name] = (this.on[name] ?? 0) + 1;
    src.onended = () => {
      this.on[name] -= 1;
      side.disconnect();
    };
    src.start();
  }
}
