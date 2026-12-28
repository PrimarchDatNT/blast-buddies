// The worker that makes a tune: told a theme's name and given the recorded instruments, it answers with the two channels.
import { SONGS, afterClick, mix } from './music.js';

onmessage = ({ data: { name, band } }) => {
  const sides = mix(SONGS[name], band && afterClick(band));
  postMessage(sides, sides.map((x) => x.buffer));
};
