// The worker that makes a tune: told a theme's name, it answers with the two channels.
import { SONGS, mix } from './music.js';

onmessage = (e) => {
  const sides = mix(SONGS[e.data]);
  postMessage(sides, sides.map((x) => x.buffer));
};
