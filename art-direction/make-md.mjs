// node make-md.mjs > PROMPTS.md : the same prompt pack as index.html, as one Markdown file
import './prompts.js';
const P = globalThis.PACK;
const out = [];
const w = s => out.push(s);
w('# Bộ prompt Gemini (Nano Banana): asset pixel 64 px\n');
w('Cài đặt Gemini (Nano Banana 3): bật nền trong suốt, cỡ 2K, Thinking = High cho bảng sprite. Ảnh đính kèm luôn gọi là "image 1". Không phóng to pixel art bằng nút 4K/8K của Gemini; dùng pixelfix.py.\n');
w('Ghép prompt: thay `{STYLE}` bằng khối phong cách đã chọn (A–D), `{REF}`/`{HEROREF}`/`{SHEET}`/`{COMMON}` bằng các khối chung bên dưới, `{HERO}` bằng mô tả nhân vật, các trường chủ đề bằng bảng chủ đề. Trang `index.html` ghép sẵn và có nút Copy.\n');
w('## Phong cách\n');
for (const [k, s] of Object.entries(P.STYLES)) {
  w(`### ${s.short}. ${s.name}\n`);
  w(`${s.mood} Ưu: ${s.pros} Nhược: ${s.cons}\n`);
  w(`Nền dự phòng khi không bật được trong suốt: ${s.keyName} \`${s.key}\` · pixelfix: \`--colors ${s.colors}\`\n`);
  w('```text\n' + s.block + '\n```\n');
}
w('## Khối chung\n');
for (const [n, t] of [['{REF}', P.REF], ['{HEROREF}', P.HEROREF], ['{SHEET}', P.SHEET], ['{COMMON}', P.COMMON], ['Nền dự phòng (thay câu nền trong suốt trong {COMMON})', P.BG_KEY]]) w(`**${n}**\n\n\`\`\`text\n${t}\n\`\`\`\n`);
w('## Nhân vật\n\n| id | Tên | {HERONAME} | {HERO} |\n|---|---|---|---|');
for (const h of P.HEROES) w(`| ${h.id} | ${h.name} | ${h.tag} | ${h.desc} |`);
w('\n## Chủ đề bản đồ\n\n| id | Tên | {FLOOR} | {BLOCK} | {CRATE} | {EXTRA1} | {EXTRA2} | {BUSH} | {BIG} |\n|---|---|---|---|---|---|---|---|---|');
for (const t of P.THEMES) w(`| ${t.id} | ${t.name} (${t.title}) | ${t.floor} | ${t.block} | ${t.crate} | ${t.extra1} | ${t.extra2} | ${t.bush} | ${t.big} |`);
w('\n## Prompt theo bước\n');
for (const s of P.STEPS) {
  w(`### ${s.group}: ${s.title}\n`);
  w(`Tỉ lệ ảnh ${s.ratio} · đính kèm: ${s.ref}${s.grid !== '-' ? ` · lưới ${s.grid}, frame ${s.cell}` : ''}${s.note ? `\n\n${s.note}` : ''}\n`);
  w('```text\n' + s.text.replace('{COLS}', s.cols).replace('{ROWS}', s.rows) + '\n```\n');
  if (s.grid !== '-') w(`Hậu xử lý: \`cvpy pixelfix.py ${s.id}.png -o out --grid ${s.grid} --cell ${s.cell} --anchor ${s.anchor} --palette palette.png\`\n`);
}
w('## Sửa lỗi thường gặp (gửi tiếp trong cùng cuộc chat, đính kèm ảnh lỗi)\n');
for (const [t, p] of P.FIXES) w(`**${t}**\n\n\`\`\`text\n${p}\n\`\`\`\n`);
console.log(out.join('\n'));
