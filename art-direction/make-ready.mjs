// node make-ready.mjs : write prompts-ready/<A-D>_*.txt, every prompt fully assembled for one style (no placeholders left)
import { mkdirSync, writeFileSync, copyFileSync, rmSync, existsSync } from 'node:fs';
import './prompts.js';
const P = globalThis.PACK;
const hero = P.HEROES[0], theme = P.THEMES[0];
const fill = (t, st, s) => {
  let prev;
  do {
    prev = t;
    t = t.replaceAll('{STYLE}', st.block).replaceAll('{REF}', P.REF).replaceAll('{HEROREF}', P.HEROREF)
      .replaceAll('{SHEET}', P.SHEET).replaceAll('{COMMON}', P.COMMON)
      .replaceAll('{COLS}', s.cols ?? '').replaceAll('{ROWS}', s.rows ?? '')
      .replaceAll('{KEYNAME}', st.keyName).replaceAll('{KEY}', st.key)
      .replaceAll('{HERONAME}', hero.tag).replaceAll('{HERO}', hero.desc).replaceAll('{HERO_SHORT}', P.HEROES.slice(0, 4).map(h => h.short).join(', '))
      .replaceAll('{HERO_LIST}', P.HEROES.map(h => h.short).join(', '))
      .replaceAll('{THEME_TITLE}', theme.title).replaceAll('{FLOOR}', theme.floor).replaceAll('{BLOCK}', theme.block)
      .replaceAll('{CRATE}', theme.crate).replaceAll('{EXTRA1}', theme.extra1).replaceAll('{EXTRA2}', theme.extra2)
      .replaceAll('{BUSH}', theme.bush).replaceAll('{BIG}', theme.big).replaceAll('{GAME}', 'BLAST BUDDIES');
  } while (t !== prev);
  return t;
};
mkdirSync('prompts-ready', { recursive: true });
for (const st of Object.values(P.STYLES)) {
  const parts = [`PHONG CÁCH ${st.short}: ${st.name}. Nhân vật mẫu: ${hero.name} (ếch). Chủ đề mẫu: ${theme.name}. Tên game tạm: BLAST BUDDIES.`,
    `Cài đặt Gemini (Nano Banana 3): bật nền trong suốt (transparency), cỡ 2K, Thinking = High cho các bảng sprite, Medium cho ảnh màn chơi. Không dùng nút phóng to 4K/8K cho pixel art: phóng to bằng pixelfix.py để giữ cạnh pixel.`,
    `Ảnh đính kèm luôn là "image 1". Bước 00: đính kèm anh-moi_man-choi.png (cùng thư mục). Từ 01 trở đi: đính kèm ảnh 00 bạn chọn; muốn bỏ qua bước 00 thì đính kèm anh-moi_asset.png. Bước đi, hành động, ảnh đại diện: đính kèm bảng 4 hướng của nhân vật đó.`,
    `Nếu không bật được nền trong suốt: thay câu "Isolated on a transparent background..." bằng: ${P.BG_KEY.replace('{KEYNAME}', st.keyName).replace('{KEY}', st.key)}`, ''];
  P.STEPS.forEach((s, i) => {
    parts.push(`===== ${String(i).padStart(2, '0')} · ${s.group}: ${s.title} · tỉ lệ ${s.ratio} · đính kèm: ${s.ref} =====`);
    parts.push(fill(s.text, st, s), '');
  });
  const name = { a: 'A_co-dien-16bit', b: 'B_chi-tiet-64px', c: 'C_pastel', d: 'D_neon-dem' }[st.short.toLowerCase()];
  const dir = `prompts-ready/${name}`;
  if (existsSync(`${dir}.txt`)) rmSync(`${dir}.txt`);
  mkdirSync(dir, { recursive: true });
  writeFileSync(`${dir}/prompts.txt`, parts.join('\n'));
  copyFileSync(`samples/${name}_man-choi.png`, `${dir}/anh-moi_man-choi.png`);
  copyFileSync(`samples/${name}_asset.png`, `${dir}/anh-moi_asset.png`);
}
console.log('ok');
