# Prompt Gemini (Nano Banana): máy bay dội bom

Hai bảng, mỗi bảng 6 máy bay (3 cột × 2 hàng) nhìn từ trên xuống, mũi quay sang phải, nền hồng cánh sen `#FF00FF`. Ảnh gốc: `planes/gemini-1.webp`, `planes/gemini-2.webp` (2496×1664, webp không mất dữ liệu).

Đính kèm **Image 1**: ảnh mẫu phong cách, gồm vài nhân vật trong `web/assets/heroes.webp` và dải icon `web/assets/items.webp` đặt trên nền kem.

Mỗi prompt là phần riêng của bảng, rồi tới phần chung.

## Bảng 1

```
Create an image: a sprite sheet of 6 different cartoon bomber planes for a cheerful bomb-dropping party game. Image 1 is the style reference: use its look only, do not draw its characters.

THE 6 AIRCRAFT, left to right, top row then bottom row:
1. A stubby classic propeller plane: glossy red body, sunny-yellow wings and tail with one cream stripe near each wing tip, a big round sky-blue glass cockpit, dark hub on the nose.
2. A bumblebee propeller plane: fat round body in golden yellow and dark-brown stripes, rounded pale sky-blue wings like bee wings, two big glossy cartoon eyes on the nose, a small stinger at the tail.
3. A shark jet: ocean-blue body shaped like a shark seen from above, swept-back fin wings with lighter tips, dorsal fin along the back, two cheeky cartoon eyes near the nose, shark tail, one round exhaust nozzle at the back.
4. A twin-propeller cargo plane: teal body and wings, an orange engine pod with a round hub on each wing, a cream band around the body, a wide friendly windshield.
5. A volcano bomber jet: charcoal-black rocky delta wing with glowing orange lava cracks, a golden cockpit glass, two round exhaust nozzles at the back.
6. An ice seaplane: snow-white body, mint wings with a simple pale-blue snowflake on each, two pontoons showing beside the body, icy-blue cockpit glass, round hub on the nose.
```

## Bảng 2

```
Create an image: a sprite sheet of 6 different funny cartoon bomber planes for a cheerful bomb-dropping party game. Image 1 is the style reference: use its look only, do not draw its characters.

THE 6 AIRCRAFT, left to right, top row then bottom row:
1. A rubber-duck plane: a bright yellow duck body with a round duck head as the nose, an orange beak pointing right, big glossy eyes, chubby feathered wings stretched out, a tiny brown leather pilot cap with goggles.
2. A paper plane: thick folded cream paper with crisp folds, a red stripe along each wing edge and a hand-drawn blue star on each wing, chunky and toy-like.
3. A steampunk brass bomber: polished brass and copper body with big round rivets, dark-green wings, a round porthole cockpit, an engine with a round hub on each wing.
4. A toy rocket plane: glossy white body with a red nose cone, bright-blue rounded wings and tail fins, a big round porthole window, one round exhaust nozzle at the back.
5. A baby dragon plane: lime-green dragon body seen from above with a cute head as the nose, two small cream horns, big bat-like orange wing membranes, a row of small cream spikes along the back, a pointed tail.
6. An orange biplane: two stacked wings, the lower one a little longer and darker so both can be seen from above, cream star on each wing, an open cockpit with a small brown leather seat, dark hub on the nose.
```

## Phần chung

```
LOOK (copy it from Image 1, the game's own characters and icons): glossy 3D cartoon, soft rounded vinyl-toy shapes, chubby toy proportions, smooth clay-like materials, deep rich saturated candy colours, small glossy highlights, a crisp dark-brown outline around the whole silhouette, premium casual mobile game quality.

CAMERA (most important, the game rotates these sprites): strict top-down bird's-eye orthographic view, looking straight down on the TOP of each aircraft. No perspective, no three-quarter angle, no side view. Every aircraft points its NOSE to the RIGHT, its tail to the left, its wings up and down, and is mirror-symmetric about its horizontal centre line. Soft even light from directly above, so it still looks right when rotated. No cast shadow, no glow around the aircraft.

LAYOUT: one single image, landscape 3:2, a strict grid of 3 columns x 2 rows, one aircraft centred in each cell, all the same size, each about 70% of its cell, wide empty margins, nothing touching or crossing a cell border. No grid lines, no frames, no text, no letters, no numbers, no logos.

BACKGROUND: perfectly flat solid magenta #FF00FF everywhere, no gradient, no texture, no checkerboard. No magenta, pink or purple anywhere on the aircraft.

PROPELLERS: do NOT draw propeller blades or spinning discs; the game animates them. Draw only the round nose hub. JETS: do NOT draw flames or smoke; draw only the exhaust nozzle.

It must read clearly when shrunk to 100 pixels: big simple shapes, strong contrast, few small details. Generate the image now, in the highest resolution you can.
```

## Cắt ảnh

`python3 art-direction/cutout/gemini_atlas.py planes` xoá nền hồng, bỏ dấu lấp lánh Gemini in ở góc, xếp máy bay vào `web/assets/planes.webp` và ghi `crates/client/src/plane_art.rs`. Thêm một máy bay: thêm một dòng vào `PLANES` trong script (tên, ảnh, ô trong bảng, vị trí cánh quạt hay ống xả).
