# Prompt Gemini (Nano Banana): nền ngoài sân đấu

Ảnh 01, 07, 08, 09 vẽ bằng Gemini theo các prompt dưới đây. Ảnh 02–06 tạo bằng FLUX.2 klein trên laptop MSI, cùng cảnh và phần giữa ở mục của từng map, ảnh 09 làm mẫu phong cách: `cvpy art-direction/cutout/restyle_klein.py backdrops [02 03 …] [--seed N]`, chọn seed trong `PICKS`, rồi `cvpy art-direction/cutout/restyle_klein.py pack-backdrops`. Klein vẽ lại bốn ảnh Gemini thì bạc màu, nên bốn ảnh đó giữ nguyên.

Mỗi bản đồ một ảnh phủ trang phía sau khung game: `web/assets/bg/<tên file bản đồ>.webp`, 1920×1080, tối đa 250 KB. Ảnh gốc ở `backdrops/`, nén webp tối đa 600 KB. Làm lại: `python3 art-direction/cutout/gemini_atlas.py backdrops`.

Khung game che phần giữa nên chi tiết nằm ở bốn phía và góc, giữa để trống; ảnh phải chịu được `background-size: cover` ở màn 4:3, 21:9 và dọc.

Vẽ Sa Mạc Xương Rồng trước, Image 1 là ảnh mẫu phong cách của `PROMPTS-BOSS.md`. Các ảnh sau dùng ảnh Sa Mạc làm Image 1, và câu cuối của đoạn đầu đổi thành:

```
Image 1 is the finished backdrop of another map of the same game: it is the style reference. Match its rendering, its camera, its softness, its calm low contrast and the way details sit along the edges around an empty middle, but paint a completely different place, with nothing copied from it.
```

## Khung prompt

```
Create an image: the <TÊN> BACKDROP, a wide landscape picture, aspect ratio 16:9, for a cheerful bomb-dropping party game. It fills the page BEHIND the game: a big rectangular game board covers the middle of it, 60 to 75 percent of the picture, so that only the four sides and the corners are seen. Image 1 is the style reference: heroes and icons of the same game. Copy only its rendering (rounded, glossy 3D cartoon), not the characters and not the objects.

SCENE: <CẢNH>.

COMPOSITION, most important: a natural frame around an empty middle. All details sit along the four edges and in the corners, also in the middle of the top edge and in the middle of the bottom edge, spread evenly, each side about as busy as the others. The middle two thirds are empty and simple: only <PHẦN GIỮA>, with no objects at all. Details fade out softly towards the middle, with no visible line where it starts. There is no main object: any part of the picture may be cut off on narrow, very wide or tall screens and the rest must still look complete.

CAMERA: from high above, tilted a little, about 60 degrees down, the same for the whole picture, orthographic. The ground fills the whole image up to all four edges: no horizon, no sky.

TONE, important: a quiet background that stays behind. Soft, slightly hazy light, low contrast, gently muted colours, no strong highlights, no deep black, no thick dark outlines, thin soft edges only. The board in front is bright and colourful and must stand out from it.

LOOK: polished 3D cartoon scenery of a premium casual mobile game: soft rounded shapes, smooth clay-like materials, soft gradient shading, light from the upper left.

Not in the picture: people, heroes, animals, monsters, faces, bombs, explosions, coins, gems, hearts, balls or anything that looks like an item to pick up, tiles or a board grid, a painted border, frames, windows, buttons, text, letters, numbers, logos, watermark. Original design, not based on any existing game, film or brand. Generate the image now, in the highest resolution you can.
```

## Từng bản đồ

### 01 Đồng Cỏ Nắng

- TÊN: `SUNNY MEADOW`
- CẢNH: `soft green grassy hills with gentle mown stripes, a winding low wooden fence, rounded hedges and small leafy trees seen from above, patches of tiny white and yellow flowers, a narrow dirt path, a few flat stones`
- PHẦN GIỮA: `plain soft green grass`

### 02 Hồ Băng

- TÊN: `FROZEN LAKE`
- CẢNH: `the snowy shore of a frozen mountain lake: snow banks, clusters of snow-covered fir trees, two small canvas tents with a wooden sled, a few snowy rocks, thin cracks in the pale ice near the shore`
- PHẦN GIỮA: `smooth pale blue ice with a light dusting of snow`

### 03 Xưởng Bánh Răng

- TÊN: `GEAR WORKSHOP`
- CẢNH: `the floor of an old toy workshop: big flat brass gears lying half under the floor edge, copper pipes with bends and valves along the walls, wooden workbenches with a tool box, wrenches and planks, rivets, coils of cable`
- PHẦN GIỮA: `plain warm grey-beige floor plates with faint seams`

### 04 Hang Núi Lửa

- TÊN: `VOLCANO CAVE`
- CẢNH: `the inside of a volcanic cave: dark basalt rock walls and ledges, slow narrow rivers of dim orange lava only along the outermost edges, cooled lava crust, a few pointed rocks, faint warm light on the stone`
- PHẦN GIỮA: `plain dark grey-brown basalt with a few hairline cracks`

### 05 Cảng Băng Trôi

- TÊN: `ICEBERG HARBOUR`
- CẢNH: `an arctic sea harbour: open cold deep-blue water with drifting flat ice floes and small icebergs, wooden piers and jetties reaching in from the edges, two small moored fishing boats, mooring posts, coiled ropes, fish crates. Open water and a harbour, not a frozen lake: no fir trees, no tents`
- PHẦN GIỮA: `calm open steel-blue water with soft ripples`

### 06 Rừng Rậm

- TÊN: `DEEP JUNGLE`
- CẢNH: `a dense green rainforest seen from above: overlapping tree crowns, big ferns and broad leaves, hanging vines, a narrow clear stream with stepping stones, roots, a few small orange flowers. Living forest only: no ruins, no statues, no carved stone`
- PHẦN GIỮA: `a plain clearing of soft dark-green moss and grass`

### 07 Đền Rừng Cổ

- TÊN: `ANCIENT TEMPLE RUINS`
- CẢNH: `the courtyard of a ruined jungle temple: broken walls and steps of grey-beige stone, fallen columns, weathered stone statues without faces, carved slabs, moss and a few vines, thin veils of morning mist. Mostly stone and mist, not a forest`
- PHẦN GIỮA: `plain worn stone paving with moss in the joints, half hidden in light mist`

### 08 Hồ Hoa Súng

- TÊN: `WATER LILY LAKE`
- CẢNH: `a wide quiet lake: groups of lily pads with creamy white and coral-red water lilies, reed beds and cattails along the shore, narrow wooden footbridges and a small jetty at the edges, a strip of grassy bank in the corners`
- PHẦN GIỮA: `calm turquoise-teal water with soft ripples`

### 09 Sa Mạc Xương Rồng

- TÊN: `BONES AND CACTI DESERT`
- CẢNH: `a pale sandy desert whose main things are sun-bleached WHITE BONES and CACTI. Bones: the giant curved white ribs of a long-gone beast rising out of the sand in rows, partly buried, a few cute rounded cartoon cow skulls with short horns, some loose white bones lying in the sand. Cacti, mixed in between them: many tall green saguaro cacti with upturned arms, and low round barrel cactus bushes with a few yellow flowers. Low dunes and layered orange mesa rocks only faintly behind them at the outer edges. Friendly and cute, a sunny adventure, not creepy: no human skulls, no blood, no dead bodies`
- PHẦN GIỮA: `plain pale sand with soft wind ripples`
