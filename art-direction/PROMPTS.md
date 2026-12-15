# Bộ prompt Gemini (Nano Banana): asset pixel 64 px

Cài đặt Gemini (Nano Banana 3): bật nền trong suốt, cỡ 2K, Thinking = High cho bảng sprite. Ảnh đính kèm luôn gọi là "image 1". Không phóng to pixel art bằng nút 4K/8K của Gemini; dùng pixelfix.py.

Ghép prompt: thay `{STYLE}` bằng khối phong cách đã chọn (A–D), `{REF}`/`{HEROREF}`/`{SHEET}`/`{COMMON}` bằng các khối chung bên dưới, `{HERO}` bằng mô tả nhân vật, các trường chủ đề bằng bảng chủ đề. Trang `index.html` ghép sẵn và có nút Copy.

## Phong cách

### A. Cổ điển 16-bit

Khối pixel to, viền đậm, ít màu. Gợi máy chơi game băng cối thời 90. Ưu: Dễ vẽ đồng bộ nhất, nhìn rõ trên điện thoại, file nhẹ. Nhược: Ít chi tiết, trang phục và thú cưng khó phân biệt.

Nền dự phòng khi không bật được trong suốt: magenta `#FF00FF` · pixelfix: `--colors 24`

```text
Art style: retro 16-bit console pixel art. Designed on a coarse grid where one art pixel is a 2x2 block on a 64x64 tile, so shapes are chunky and simple. Limited palette of about 24-32 colours, a bold dark-navy (#1a1c2c) one-pixel outline around every sprite, flat cel shading with 2-3 tones per colour, bright saturated primaries, no gradients, almost no dithering. Crisp hard-edged square pixels with flat colour inside each pixel, no glow.
```

### B. Chi tiết 64 px

Pixel nhỏ, đổ bóng mềm, ánh nắng ấm. Kiểu game indie pixel hiện đại. Ưu: Đẹp và giàu chi tiết nhất, hợp với nhiều chủ đề bản đồ. Nhược: Gemini khó giữ đồng bộ giữa các frame, tốn nhiều lượt sửa nhất.

Nền dự phòng khi không bật được trong suốt: magenta `#FF00FF` · pixelfix: `--colors 64`

```text
Art style: modern high-detail ("hi-bit") pixel art drawn natively on a 64x64 pixel grid per tile. Palette of about 48-64 colours with hue-shifted ramps (shadows lean blue-purple, highlights lean warm yellow). Selective outlines that are darker tints of the neighbouring fill, never pure black. Soft 4-5 step shading with sparse ordered dithering, warm sunlight from the top-left, small contact shadows under every object. Crisp square pixels with hard edges.
```

### C. Pastel kẹo ngọt

Màu pastel, nhân vật mũm mĩm, viền nâu, lấp lánh. Dễ thương, vui nhộn. Ưu: Thân thiện, hợp chơi cả team, có cá tính riêng. Nhược: Pastel dễ làm bom và lửa kém nổi trên nền, phải giữ lửa thật đậm.

Nền dự phòng khi không bật được trong suốt: magenta `#FF00FF` · pixelfix: `--colors 32`

```text
Art style: cute pastel pixel art on a 64x64 pixel grid per tile. Soft pastel palette (mint #a8e6cf, peach #ffd3b6, lavender #c3b1e1, butter yellow #fff1a8, sky blue #a8d8ff, cream #fff8e7) plus a warm cocoa-brown (#5b3a32) one-pixel outline. Rounded chubby shapes, chibi proportions with the head as large as the body, glossy 1-2 pixel white highlights, tiny sparkle accents. Explosions and danger stay strongly saturated so they read instantly. Crisp square pixels with hard edges.
```

### D. Neon đêm

Nền tối, viền và hào quang neon, độ tương phản cao. Không khí phòng game đêm. Ưu: Nổi bật nhất, lửa và bom cực rõ, ấn tượng khi chiếu màn lớn. Nhược: Tối, chơi lâu dễ mỏi mắt, các chủ đề bản đồ khó khác nhau.

Nền dự phòng khi không bật được trong suốt: pure green `#00FF00` · pixelfix: `--colors 32`

```text
Art style: night-time neon arcade pixel art on a 64x64 pixel grid per tile. Dark base of deep indigo (#14102b) and dark teal (#0d2b33); glowing accents in hot pink (#ff3cac), electric cyan (#2de2e6) and lime (#b8ff3c). Glow is drawn as 2-3 stepped rings of solid pixels, never soft blur. Characters get a bright one-pixel rim light so they stay readable on the dark floor. Green characters use teal-green, never pure #00FF00. High contrast, crisp square pixels with hard edges.
```

## Khối chung

**{REF}**

```text
Image 1 is the style reference: match its pixel size, palette, outline style, lighting and camera angle exactly. Use it for style only and compose new content.
```

**{HEROREF}**

```text
Image 1 is the character sheet of this hero: keep the head size, proportions, colours, outfit, outline and pixel size identical in every frame; change only the pose.
```

**{SHEET}**

```text
Layout: an exact grid of {COLS} columns by {ROWS} rows of equal cells with even gaps; every sprite sits centred in its own cell at the same scale, on the same baseline, fully inside its cell. Pixel rendering: each art pixel is a clearly visible square block, all blocks the same size and aligned to one grid, flat colour inside each block, hard pixel edges.
```

**{COMMON}**

```text
Camera: orthographic top-down 3/4 view, looking down at about 60 degrees so front faces show, as in classic grid-based arena games. Isolated on a transparent background with no cast shadow and a generous empty margin around every sprite; gaps inside shapes (between arms and body, inside handles) stay transparent. Original design, not based on any existing game, brand or franchise. No text, no watermark.
```

**Nền dự phòng (thay câu nền trong suốt trong {COMMON})**

```text
Flat solid {KEYNAME} ({KEY}) background filling the whole image, a colour used nowhere in the art, with no cast shadow.
```

## Nhân vật

| id | Tên | {HERONAME} | {HERO} |
|---|---|---|---|
| frog | Ộp | Op | a chubby green frog wearing a bright yellow raincoat with the hood down, round glossy eyes and small rubber boots |
| fox | Lửa | Lua | an orange fox with a white chest, a long knitted red scarf whose ends trail behind, and a bushy tail with a white tip |
| penguin | Bông | Bong | a round penguin with oversized teal headphones, a small orange beak and orange feet |
| robot | Bíp | Bip | a small boxy white-and-grey robot with a screen face showing two pixel eyes, an antenna with a red bulb and stubby legs |
| cat | Sao | Sao | a lavender cat wearing a round glass astronaut helmet and a white space suit with a star patch |
| mole | Đào | Dao | a brown mole with a pink nose, big digging claws and a yellow hard hat with a headlamp |
| bunny | Mochi | Mochi | a white bunny whose long ears poke out of a mint-green hoodie |
| capy | Cam | Cam | a calm tan capybara with half-closed eyes and a small orange fruit balanced on its head |

## Chủ đề bản đồ

| id | Tên | {FLOOR} | {BLOCK} | {CRATE} | {EXTRA1} | {EXTRA2} | {BUSH} | {BIG} |
|---|---|---|---|---|---|---|---|---|
| meadow | Đồng cỏ nắng (Sunny Meadow) | clover grass with tiny white flowers | a mossy stone pillar | a wooden crate bound with rope (variant: a hay bale) | a tall grass tuft the heroes walk through | a stepping-stone path tile | a round flowering hedge | a giant mushroom cluster, a hollow tree stump with a tiny door, an old stone well |
| frost | Đỉnh băng (Frost Peak) | packed snow | a clear blue ice block | a snow-capped wooden crate (variant: a frozen gift box) | a slippery ice floor tile | a snow drift edge tile | a frosted pine shrub | a frozen fountain, a snow fort, a pile of snowballs with a sled |
| workshop | Xưởng đồ chơi (Toy Workshop) | warm wooden floorboards | a riveted metal block | a cardboard toy box (variant: a painted wooden toy crate) | a conveyor belt tile with an arrow pointing right, 2 animation frames | a metal floor grate | a heap of plush toys | a giant wind-up toy statue, a tower of building blocks, a huge spinning top |
| cove | Vịnh cát (Sandy Cove) | warm sand with small shells | a dark sea rock | a wooden barrel (variant: a driftwood crate) | a shallow water tile, 2 animation frames | a boardwalk plank tile | a clump of beach grass | a sandcastle, a leaning palm tree, a beached rowboat |
| candy | Công viên kẹo (Candy Park) | square biscuit tiles | a chocolate block | a candy box tied with a ribbon | a wobbly jelly floor tile | a sprinkles path tile | a cotton-candy bush | a layered cake, a giant lollipop, a gumball machine |

## Prompt theo bước

### Bước 0 · Ảnh chốt phong cách: Ảnh màn chơi mẫu

Tỉ lệ ảnh 15:14 (tỉ lệ tuỳ chỉnh) hoặc 1:1 · đính kèm: ảnh mồi anh-moi_man-choi.png

Tạo 4–6 ảnh rồi chọn 1 ảnh ưng nhất. Từ đây mọi prompt đều đính kèm ảnh này để Gemini giữ đúng phong cách.

```text
{REF}
{STYLE}
Create a gameplay screenshot of an original grid-based party arena game. Four chubby animal heroes are mid-match ({HERO_SHORT}), dodging round firework bombs with sparkling fuses; one cross-shaped blast reaches three tiles in each direction, and one hero floats trapped inside a soap bubble. Location: a sunny meadow arena of 15 columns by 13 rows of square tiles with a clover grass floor, mossy stone pillars on every other tile, wooden crates bound with rope between them, a few flowering bushes and round power-up badges on the floor. Composition: the whole arena fills the frame, seen from an orthographic top-down 3/4 view, with a slim empty strip along the top for the score bar. Original design, not based on any existing game. No text, no watermark.
```

### Bước 1 · Nhân vật: Bảng 4 hướng của một nhân vật

Tỉ lệ ảnh 1:1 · đính kèm: ảnh chốt · lưới 4x1, frame 64x80

Làm cho từng nhân vật (chọn ở trên). Giữ lại ảnh ưng nhất: nó là ảnh tham chiếu cho các bước đi và hành động.

```text
{REF}
{STYLE}
Character turnaround sheet for one hero named "{HERONAME}": {HERO}. Four views in one row: facing down toward the camera, facing up (back view), facing left, facing right. Chibi proportions; the whole body fits a 64x80 art-pixel sprite (64 wide, 80 tall) with the feet near the bottom. Same scale in all four views.
{SHEET}
{COMMON}
```

Hậu xử lý: `cvpy pixelfix.py turn.png -o out --grid 4x1 --cell 64x80 --anchor bottom --palette palette.png`

### Bước 1 · Nhân vật: Chu kỳ bước đi 4 hướng

Tỉ lệ ảnh 1:1 · đính kèm: bảng 4 hướng · lưới 4x4, frame 64x80

Hàng: đi xuống, lên, trái, phải. Mỗi hàng 4 frame.

```text
{HEROREF}
{STYLE}
Walk-cycle sprite sheet for {HERONAME}, {HERO}. Rows from top: walking down, walking up, walking left, walking right. Columns: four frames of one step (left foot forward, passing, right foot forward, passing); the body bobs by one art pixel and arms, ears or scarf swing. Every frame is 64x80 art pixels with the feet on the same baseline.
{SHEET}
{COMMON}
```

Hậu xử lý: `cvpy pixelfix.py walk.png -o out --grid 4x4 --cell 64x80 --anchor bottom --palette palette.png`

### Bước 1 · Nhân vật: Hành động: đứng, thắng, đặt bom, bị nhốt, thua

Tỉ lệ ảnh 1:1 · đính kèm: bảng 4 hướng · lưới 4x3, frame 64x80

Tư thế bị nhốt vẽ không kèm bong bóng: game tự chồng bong bóng lên.

```text
{HEROREF}
{STYLE}
Action sprite sheet for {HERONAME}, {HERO}, every frame 64x80 art pixels. Row 1: idle breathing (2 frames), victory cheer jumping with arms up (2 frames). Row 2: placing a bomb with a crouch and reach (2 frames), curled up and worried as if trapped (2 frames, draw no bubble; the bubble is a separate sprite). Row 3: dizzy spin (2 frames), flat on the ground (1 frame), a small ghost puff floating up (1 frame).
{SHEET}
{COMMON}
```

Hậu xử lý: `cvpy pixelfix.py act.png -o out --grid 4x3 --cell 64x80 --anchor bottom --palette palette.png`

### Bước 1 · Nhân vật: Ảnh đại diện cho phòng chờ, bảng điểm

Tỉ lệ ảnh 1:1 · đính kèm: bảng 4 hướng · lưới 4x1, frame 64x64

```text
{HEROREF}
{STYLE}
Head-and-shoulders portrait icons of {HERONAME}, {HERO}, 64x64 art pixels each, four in one row: neutral, happy, determined, crying.
{SHEET}
{COMMON}
```

Hậu xử lý: `cvpy pixelfix.py face.png -o out --grid 4x1 --cell 64x64 --anchor center --palette palette.png`

### Bước 2 · Bản đồ: Bộ ô gạch của một chủ đề

Tỉ lệ ảnh 1:1 · đính kèm: ảnh chốt · lưới 4x4, frame 64x80

Chọn chủ đề ở trên. Ô nền 64×64; khối và thùng 64×80 vì mặt trên nhô lên 16 px.

```text
{REF}
{STYLE}
Tileset sheet for the "{THEME_TITLE}" arena. Floor tiles are 64x64 art pixels; blocks and crates are 64 wide by 80 tall because their top face rises 16 pixels above the tile.
Row 1, floor: {FLOOR}; four tiles that tile seamlessly with each other (plain, two detail variants, one worn path tile).
Row 2: indestructible block, {BLOCK} (2 variants); breakable crate, {CRATE} (2 variants).
Row 3: the breakable crate shattering in 4 frames: cracks, splitting apart, flying debris, a dust puff.
Row 4: {EXTRA1}; {EXTRA2}; a hiding bush, {BUSH}; an arena border wall piece.
{SHEET}
{COMMON}
```

Hậu xử lý: `cvpy pixelfix.py tiles.png -o out --grid 4x4 --cell 64x80 --anchor bottom --palette palette.png`

### Bước 2 · Bản đồ: Vật trang trí lớn 2×2 ô

Tỉ lệ ảnh 16:9 · đính kèm: ảnh chốt · lưới 3x1, frame 128x160

```text
{REF}
{STYLE}
Three large decorations for the "{THEME_TITLE}" arena, each covering a 2x2 block of tiles (128x128 art-pixel footprint, up to 160 tall): {BIG}. One row, three items.
{SHEET}
{COMMON}
```

Hậu xử lý: `cvpy pixelfix.py big.png -o out --grid 3x1 --cell 128x160 --anchor bottom --palette palette.png`

### Bước 3 · Bom và vụ nổ: Bom pháo hoa và vụ nổ hình chữ thập

Tỉ lệ ảnh 4:5 · đính kèm: ảnh chốt · lưới 4x5, frame 64x64

Làm bom sọc đỏ trước, sau đó nhờ Gemini đổi màu sọc cho từng đội. Game tự xoay mảnh đầu tia cho 3 hướng còn lại.

```text
{REF}
{STYLE}
Effects sprite sheet, every cell 64x64 art pixels.
Row 1: a round firework bomb, a paper shell with bold red stripes and a short fuse with a bright spark; 4 frames of idle pulsing (slight squash and stretch, spark flicker).
Row 2: blast centre piece, 4 frames (white flash, peak, curling flames with confetti, fading puff).
Row 3: horizontal blast segment, 4 frames matching row 2.
Row 4: vertical blast segment, 4 frames.
Row 5: blast end cap pointing right, 4 frames.
The blast is a bright cross of fire and confetti sparks: white-hot core, yellow, orange rim and a few colourful confetti pixels. Segments join seamlessly edge to edge with the centre piece.
{SHEET}
{COMMON}
```

Hậu xử lý: `cvpy pixelfix.py fx.png -o out --grid 4x5 --cell 64x64 --anchor center --palette palette.png`

### Bước 3 · Bom và vụ nổ: Bong bóng nhốt người

Tỉ lệ ảnh 2:1 · đính kèm: ảnh chốt · lưới 4x2, frame 80x80

```text
{REF}
{STYLE}
Trap bubble sprite sheet, each cell 80x80 art pixels. Row 1: a big round soap bubble with a rim, a rainbow sheen and two white highlight spots, wobbling in 4 frames; the inside is a very pale flat tint (the game makes it see-through). Row 2: the bubble popping in 4 frames: stretch, crack, burst into droplets, sparkle.
{SHEET}
{COMMON}
```

Hậu xử lý: `cvpy pixelfix.py bubble.png -o out --grid 4x2 --cell 80x80 --anchor center --palette palette.png`

### Bước 4 · Vật phẩm: 12 vật phẩm

Tỉ lệ ảnh 4:3 · đính kèm: ảnh chốt · lưới 4x3, frame 64x64

```text
{REF}
{STYLE}
Power-up icon sheet. Each power-up is a round glossy badge 48 art pixels wide inside a 64x64 cell, with a bold silhouette readable at small size and its own badge colour, in this order: extra bomb (a mini bomb with a plus sparkle, red badge); bigger blast (a flame, orange); speed (a winged sneaker, sky blue); max blast (a golden flame with a crown, gold); kick (a sturdy boot, brown); escape pin (a safety pin, silver); shield (a bubble shield, cyan); throw (a padded glove, purple); jump (a coiled spring, lime); dart (a dart, teal); trap mine (a flat mine, dark grey); extra life (a heart, pink).
{SHEET}
{COMMON}
```

Hậu xử lý: `cvpy pixelfix.py items.png -o out --grid 4x3 --cell 64x64 --anchor center --palette palette.png`

### Bước 5 · Giao diện: Logo game

Tỉ lệ ảnh 3:1 · đính kèm: ảnh chốt

Thay {GAME} bằng tên game. Riêng prompt này cho phép có chữ.

```text
{REF}
{STYLE}
Game logo reading "{GAME}": chunky rounded pixel letters with a thick dark outline and a light top edge, the letter O replaced by a firework bomb with a lit fuse, a few sparks and confetti around. Wide composition, readable at 400 pixels wide. Isolated on a transparent background with no cast shadow. Quote the text exactly as written. Original design, not based on any existing game logo.
```

### Bước 5 · Giao diện: Bộ nút, khung, chữ số, băng rôn

Tỉ lệ ảnh 1:1 · đính kèm: ảnh chốt

```text
{REF}
{STYLE}
UI kit sheet for a cheerful party game, items spaced apart: wide buttons in yellow, blue and red, each in normal, hover and pressed states; a rounded panel window with a header strip and a plain centre that can be 9-sliced; square icon buttons for pause, settings, sound on, sound off, back, chat and host crown; an empty and a filled player slot card; a round timer badge; digits 0-9 and a colon in a chunky pixel font; banners reading "READY", "GO!", "WIN", "LOSE" and "DRAW". Isolated on a transparent background with no cast shadow. Original design.
```

### Bước 5 · Giao diện: Nền màn hình chính

Tỉ lệ ảnh 16:9 · đính kèm: ảnh chốt + bảng nhân vật

```text
{REF}
{STYLE}
Title screen background, 16:9: the meadow arena seen from slightly above at golden hour, firework bursts in the sky, the eight animal heroes ({HERO_LIST}) running and cheering in the lower half, and a calm empty area in the upper centre for the logo. Original design. No text.
```

## Sửa lỗi thường gặp (gửi tiếp trong cùng cuộc chat, đính kèm ảnh lỗi)

**Bị mờ, viền nhoè**

```text
Redraw this as clean pixel art: every art pixel a crisp square of one flat colour, one-pixel outlines everywhere, hard edges. Keep the sprites, poses, colours and layout exactly the same.
```

**Lệch lưới, dính nhau**

```text
Rearrange these exact sprites into a {COLS} by {ROWS} grid of equal cells with even gaps, same scale, each fully inside its own cell. Keep every sprite exactly as drawn.
```

**Đổi màu cho đội**

```text
Same sprite sheet, change only the red stripes to blue (#3b82f6). Keep every other pixel exactly as it is.
```

**Nhân vật bị đổi dáng**

```text
Image 1 is the character sheet. Redraw this frame so the head size, colours and outfit match image 1 exactly; keep the pose and everything else the same.
```

**Nền chưa trong suốt**

```text
Make the background fully transparent with no cast shadow. Keep every sprite exactly the same.
```

**Không bật được nền trong suốt**

```text
Replace the background with one flat solid {KEYNAME} ({KEY}) colour, a colour used nowhere in the art, with no shadow or gradient. Keep every sprite exactly the same.
```

