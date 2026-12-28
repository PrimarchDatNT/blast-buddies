"""Makes web/assets/band.mp3 and web/band.js: the recorded instruments of the map tunes.

    python3 art-direction/sound/band.py MuseScore_General.sf3

The recordings come from the MuseScore_General SoundFont (MIT, see web/assets/band-license.txt), found at
https://ftp.osuosl.org/pub/musescore/soundfont/MuseScore_General/ and not kept here. web/music.js is asked
which notes its tunes play; each is played once as a synthesizer would, and all go one after the other into
one mp3 behind a click, by which the game finds the start whatever a decoder puts before it. Run it again
after a tune gets a new instrument or note. Needs numpy, node and ffmpeg.
"""
import json
import struct
import subprocess
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
RATE = 44100
# name in music.js: (bank, preset) of the SoundFont
VOICES = {
    'clarinet': (0, 71), 'ocarina': (0, 79), 'recorder': (0, 74), 'panflute': (0, 75), 'flute': (0, 73),
    'shenai': (0, 111), 'bassoon': (0, 70), 'brass': (0, 61), 'trumpet': (0, 56), 'trombone': (0, 57),
    'tuba': (0, 58), 'strings': (0, 49), 'violins': (0, 48), 'aahs': (0, 52), 'oohs': (0, 53), 'pizz': (0, 45),
    'harp': (0, 46), 'ukulele': (8, 24), 'nylon': (0, 24), 'distorted': (0, 30), 'sitar': (0, 104),
    'clav': (0, 7), 'celesta': (0, 8), 'glock': (0, 9), 'musicbox': (0, 10), 'chimes': (0, 14), 'vibes': (0, 11),
    'marimba': (0, 12), 'xylophone': (0, 13), 'kalimba': (0, 108), 'bass': (0, 33), 'acoustic': (0, 32),
    'fretless': (0, 35), 'picked': (0, 34),
}
# name in music.js: (bank, preset, key, seconds); bank 128 has the drum kits
DRUMS = {
    'snare': (128, 0, 38, 0.3), 'brush': (128, 40, 38, 0.35), 'sweep': (128, 40, 40, 0.4), 'march': (128, 56, 60, 0.3),
    'kick': (128, 32, 36, 0.35), 'rim': (128, 0, 37, 0.12), 'clap': (128, 0, 39, 0.25), 'hat': (128, 0, 42, 0.12),
    'pedal': (128, 0, 44, 0.12), 'ride': (128, 32, 51, 0.6), 'crash': (128, 0, 49, 1.8), 'tom': (128, 16, 45, 0.55),
    'floor': (128, 16, 41, 0.6), 'taiko': (0, 116, 48, 0.8), 'tamb': (128, 0, 54, 0.25), 'cowbell': (128, 0, 56, 0.2),
    'bongo': (128, 0, 60, 0.15), 'tek': (128, 0, 61, 0.15), 'slap': (128, 0, 62, 0.12), 'conga': (128, 0, 63, 0.3),
    'tumba': (128, 0, 64, 0.3), 'agogo': (128, 0, 68, 0.4), 'cabasa': (128, 0, 69, 0.12), 'shaker': (128, 0, 70, 0.1),
    'guiro': (128, 0, 74, 0.45), 'wood': (128, 0, 76, 0.1), 'block': (128, 0, 77, 0.1), 'triangle': (128, 0, 81, 0.6),
    'sleigh': (128, 0, 83, 0.45), 'bird': (0, 123, 72, 1.0),
}
# numbers of the SoundFont's settings, those used here
SETTINGS = {
    8: 'cutoff', 34: 'attack', 35: 'hold', 36: 'decay', 37: 'sustain', 41: 'instrument', 43: 'keys', 44: 'speeds',
    48: 'quieter', 51: 'semitones', 52: 'cents', 53: 'sample', 54: 'loops', 56: 'scale', 58: 'root',
}


class SoundFont:
    """A SoundFont file: each preset is a list of (preset settings, instrument settings), one for each sample."""

    def __init__(self, path):
        self.data = Path(path).read_bytes()
        assert self.data[:4] == b'RIFF' and self.data[8:12] == b'sfbk', 'not a SoundFont'
        self.chunks = {}
        at = 12
        while at < len(self.data):
            size, inner = struct.unpack('<I', self.data[at + 4:at + 8])[0], at + 12
            end = at + 8 + size
            while inner < end:
                length = struct.unpack('<I', self.data[inner + 4:inner + 8])[0]
                self.chunks[self.data[inner:inner + 4].decode()] = (inner + 8, length)
                inner += 8 + length + (length & 1)
            at = end + (size & 1)
        presets, instruments = self.table('phdr', '<20sHHHIII'), self.table('inst', '<20sH')
        bags = {'p': self.table('pbag', '<HH'), 'i': self.table('ibag', '<HH')}
        gens = {'p': self.table('pgen', '<HH'), 'i': self.table('igen', '<HH')}
        # (start, end) are bytes of an Ogg stream, the loop is in samples from its beginning
        self.samples = [dict(start=s[1], end=s[2], loop=(s[3], s[4]), rate=s[5], root=s[6], cents=s[7])
                        for s in self.table('shdr', '<20sIIIIIBbHH')]
        self.decoded = {}
        self.presets = {}
        for one, after in zip(presets, presets[1:]):
            zones = self.presets[(one[2], one[1])] = []
            for outer in self.zones(bags['p'], gens['p'], one[3], after[3], 'instrument'):
                i = outer['instrument']
                for inner in self.zones(bags['i'], gens['i'], instruments[i][1], instruments[i + 1][1], 'sample'):
                    zones.append((outer, inner))

    def table(self, name, layout):
        at, length = self.chunks[name]
        return list(struct.iter_unpack(layout, self.data[at:at + length - length % struct.calcsize(layout)]))

    @staticmethod
    def zones(bags, gens, first, last, target):
        common, zones = {}, []
        for z in range(first, last):
            own = {}
            for number, value in gens[bags[z][0]:bags[z + 1][0]]:
                name = SETTINGS.get(number)
                if name in ('keys', 'speeds'):
                    own[name] = (value & 255, value >> 8)
                elif name:
                    own[name] = value - 65536 if value > 32767 and name not in ('instrument', 'sample') else value
            if target in own:
                zones.append({**common, **own})
            elif z == first:
                common = own
        return zones

    def pcm(self, i):
        if i not in self.decoded:
            s, base = self.samples[i], self.chunks['smpl'][0]
            stream = self.data[base + s['start']:base + s['end']]

            def decode(*options):
                out = subprocess.run(['ffmpeg', '-v', 'error', *options, '-i', 'pipe:0', '-f', 'f32le', '-ac', '1', 'pipe:1'],
                                     input=stream, capture_output=True, check=True)
                return np.frombuffer(out.stdout, np.float32).astype(np.float64)

            # ffmpeg drops the end of a short stream, and a loop that is cut short is out of tune: take all it
            # has, skip the run-in it would have skipped, and end where the stream's last page says
            cut, whole = decode(), decode('-flags2', '+skip_manual')
            n = min(len(cut), 1500)
            start = next(k for k in (128, 256, 512, 1024, 0) if np.allclose(cut[:n], whole[k:k + n], atol=1e-5))
            last = stream.rindex(b'OggS')
            length = struct.unpack('<q', stream[last + 6:last + 14])[0]
            self.decoded[i] = whole[start:start + length]
            assert len(self.decoded[i]) == length, f'sample {i}: {len(self.decoded[i])} of {length}'
        return self.decoded[i]

    def note(self, bank, preset, key, seconds, speed=100, retune=0):
        n = int(seconds * RATE)
        out, t = np.zeros(n), np.arange(n) / RATE
        for outer, inner in self.presets[(bank, preset)]:
            if not all(z.get(k, (0, 127))[0] <= v <= z.get(k, (0, 127))[1]
                       for z in (outer, inner) for k, v in (('keys', key), ('speeds', speed))):
                continue

            def setting(name, default):
                return inner.get(name, default) + outer.get(name, 0)

            s, x = self.samples[inner['sample']], self.pcm(inner['sample'])
            root = inner.get('root', -1)
            root = root if 0 <= root <= 127 else s['root']
            cents = (key - root) * inner.get('scale', 100) + setting('semitones', 0) * 100 + setting('cents', 0) + s['cents'] + retune
            at = np.arange(n) * 2 ** (cents / 1200) * s['rate'] / RATE
            first, last = s['loop'][0], min(s['loop'][1], len(x) - 1)
            if inner.get('loops', 0) & 1 and last > first + 8:
                at = np.where(at >= last, first + (at - first) % (last - first), at)
            j = np.minimum(at.astype(int), len(x) - 2)
            v = (x[j] + (x[j + 1] - x[j]) * (at - j)) * (at < len(x) - 2)
            cutoff = 440 * 2 ** ((min(13500, setting('cutoff', 13500)) - 6900) / 1200)
            if cutoff < 16000:
                v = np.fft.irfft(np.fft.rfft(v, 2 * n) / (1 + 1j * np.fft.rfftfreq(2 * n, 1 / RATE) / cutoff) ** 2)[:n]
            attack, hold, decay = (2 ** (max(-12000, min(8000, setting(k, -12000))) / 1200) for k in ('attack', 'hold', 'decay'))
            down = np.clip((t - attack - hold) / decay * 100, 0, min(100, max(0, setting('sustain', 0) / 10)))
            # a file's `quieter` counts for 0.4 of what it says, as in every synthesizer since the first
            level = 10 ** (-0.4 * max(0, setting('quieter', 0)) / 200)
            out += v * np.minimum(1, t / attack) * 10 ** (-down / 20) * level
        assert np.abs(out).max() > 0, f'nothing to hear in {bank}:{preset} at {key}'
        return out


def loudness(x):
    """Rms of a note's first 0.3 seconds, less what is too low to be heard well."""
    x = x[:int(0.3 * RATE)]
    f = np.fft.rfftfreq(len(x), 1 / RATE)
    return np.sqrt((np.fft.irfft(np.fft.rfft(x) * f / np.hypot(f, 150)) ** 2).mean())


def off_pitch(x, key):
    """By how many cents a note is higher than `key` says."""
    x = x[int(0.05 * RATE):int(0.6 * RATE)]
    size = 1 << 18
    level, freq = np.abs(np.fft.rfft(x * np.hanning(len(x)), size)), np.fft.rfftfreq(size, 1 / RATE)
    found = []
    for over in (1, 2):
        want = 440 * 2 ** ((key - 69) / 12) * over
        near = (freq > want * 0.92) & (freq < want * 1.08)
        # the middle of the peak, not its tip: a section of strings has many
        peak = np.where(near & (level > 0.3 * level[near].max()), level ** 2, 0)
        found.append((level[near].max(), 1200 * np.log2((peak * freq).sum() / peak.sum() / want)))
    return max(found)[1]


def speaks(x):
    """How many samples a note takes to be heard: half as loud as it gets in its first quarter of a second."""
    level = np.convolve(np.abs(x[:RATE // 4]), np.ones(221) / 221, 'same')
    return min(int(np.argmax(level > 0.5 * level.max())), int(0.07 * RATE))


def main(path):
    font = SoundFont(path)
    asked = json.loads(subprocess.run(
        ['node', '--input-type=module', '-e', f"import {{ asked }} from '{ROOT}/web/music.js'; console.log(JSON.stringify(asked()))"],
        capture_output=True, text=True, check=True).stdout)
    track, index, size = [np.zeros(4410), np.array([1.0, -1.0]), np.zeros(4410)], {}, 4410 * 2 + 2
    origin = 4410
    for voice, keys in sorted(asked.items()):
        notes = {}
        for key, seconds in keys.items():
            if voice in DRUMS:
                bank, preset, drum, seconds = DRUMS[voice]
                notes[key] = font.note(bank, preset, drum, seconds)
            else:
                x = font.note(*VOICES[voice], int(key), seconds)
                off = off_pitch(x, int(key))
                assert abs(off) < 45, f'{voice} at {key} is off by {off:.0f} cents'
                notes[key] = font.note(*VOICES[voice], int(key), seconds, retune=-off) if abs(off) > 3 else x
        # every instrument as loud as the others; between its own notes the recording decides
        scale = 0.2 / np.median([loudness(x) for x in notes.values()]) if voice in VOICES else 0.9 / np.abs(notes['0']).max()
        index[voice] = {}
        for key, x in notes.items():
            end = min(len(x), 441 + int(np.nonzero(np.abs(x) > np.abs(x).max() * 0.004)[0][-1]))
            x = x[:end] * np.minimum(1, np.arange(end)[::-1] / 441)
            top = np.abs(x).max()
            index[voice][key] = [size - origin, end, round(float(scale * top / 0.9), 4), speaks(x) if voice in VOICES else 0]
            track += [x * 0.9 / top, np.zeros(1323)]
            size += end + 1323
    pcm = np.concatenate(track).astype(np.float32)
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(RATE), '-ac', '1', '-i', 'pipe:0', '-map_metadata', '-1',
                    '-c:a', 'libmp3lame', '-b:a', '128k', str(ROOT / 'web/assets/band.mp3')], input=pcm.tobytes(), check=True)
    lines = ''.join(f"  {v}: {json.dumps(k)},\n" for v, k in index.items())
    (ROOT / 'web/band.js').write_text(
        '// Made by art-direction/sound/band.py: where each note is in assets/band.mp3, as\n'
        '// instrument: { MIDI key: [first sample after the click, samples, how loud,\n'
        '// samples until it is heard] }.\n'
        f'export const BAND = {{\n{lines}}};\n')
    print(f'{sum(map(len, index.values()))} notes of {len(index)} instruments, {len(pcm) / RATE:.0f} s')


if __name__ == '__main__':
    main(sys.argv[1])
