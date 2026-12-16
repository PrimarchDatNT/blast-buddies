# Bộ prompt Gemini (Nano Banana): nhân vật kiểu 3D hoạt hình bóng bẩy

Phong cách lấy theo ảnh mẫu `~/Desktop/cat-sudoku-icon/com.ew.cat.sudoku_play_512.png`. Ảnh này là icon của app khác, nên chỉ lấy cách vẽ (khối tròn, chất nhựa mềm, mắt to bóng, màu kẹo rực, viền đậm), không lấy con mèo xanh. Thiết kế 8 nhân vật, quái và boss lấy theo bản vector hiện có trong `crates/client/src/heroes.rs` và `monsters.rs`.

Cài đặt Gemini (Nano Banana): cỡ 2K, Thinking = High cho các ảnh nhiều ô.

**Nền:** Gemini không xuất được nền trong suốt thật. Nếu prompt xin nền trong suốt, nó vẽ luôn ô caro xám trắng vào ảnh, ô caro lem vào viền và không xoá sạch được (đã gặp ở `~/Desktop/boomchar.png`: ảnh RGB, không có kênh alpha). Vì vậy các bước 1–4, quái và boss dùng nền một màu đặc `{KEY}` không có trên nhân vật; lúc cắt sprite sẽ xoá màu đó và khử ám màu ở viền.

Đính kèm luôn theo thứ tự:

- **Image 1**: ảnh mẫu phong cách.
- **Image 2**: ảnh đã chốt ở bước trước (bảng 8 nhân vật, hoặc bảng 4 hướng của nhân vật đang làm).

Mỗi prompt dưới đây đã ghép đủ. Chỉ cần thay `{HERONAME}` và `{HERO}` bằng một dòng trong bảng Nhân vật.

## Nhân vật

| Tên | {HERONAME} | {HERO} | {KEY} |
|---|---|---|---|
| Ộp | Op | a chubby lime-green frog (#6fc248) with a pale mint jaw and belly, rosy cheeks and big round eyes sitting high on top of its head, wearing a sunny-yellow raincoat (#f6c433) with darker stitched seams and the hood down | magenta #FF00FF |
| Lửa | Lua | an orange fox (#ec7726) with a cream muzzle and chest, dark-brown paws and ear tips, a big bushy tail with a cream tip and a long knitted red scarf (#de4b35) whose ends trail behind | green #00FF00 |
| Bông | Bong | a round navy-blue penguin (#3a4670) with a cream-white face and belly, a small orange beak, orange feet and oversized teal headphones (#3fb5ae) | magenta #FF00FF |
| Bíp | Bip | a small friendly robot with a rounded pale steel-blue head (#b8c6da) whose face is a dark screen (#252a33) showing two glowing cyan pill-shaped eyes (#8ff0e8) instead of real eyes, a blue body suit (#5f8fd6), jointed grey-blue arms and legs, and a springy antenna topped with a green light (#7ccf5a) | magenta #FF00FF |
| Sao | Sao | a lavender cat (#b89cf0) with pink inner ears and nose, a white T-shirt with a big golden star on the front, and a golden star clip on one ear | green #00FF00 |
| Đào | Dao | a brown mole (#8a5636) with a pink nose, pink digging paws and rosy cheeks, wearing blue denim overalls (#6c9fe8) with straps and a yellow hard hat (#f6c433) with a small glowing headlamp | green #00FF00 |
| Mochi | Mochi | a white bunny with pink inner ears and nose whose long ears poke out of a mint-green hoodie (#7fd0aa) with a front pocket | blue #0000FF |
| Cam | Cam | a calm tan capybara (#bf8a4c) with a lighter belly, a big darker snout, small round ears, half-closed sleepy eyes and a small orange fruit with a green leaf balanced on its head | blue #0000FF |

Thay `{KEY}` theo cột cuối của bảng, viết nguyên cả tên lẫn mã màu, ví dụ `magenta #FF00FF`.

## Bước 0 · Ảnh chốt phong cách: cả 8 nhân vật

Tỉ lệ 16:9 · đính kèm: Image 1 (ảnh mẫu)

Tạo 4–6 ảnh, chọn 1 ảnh mà cả 8 con cùng một kiểu vẽ. Con nào lệch thì không sao, vì bước 1 làm lại từng con. Ảnh chọn được là Image 2 của bước 1.

```text
Image 1 is a style reference only: match its rendering, materials, lighting, eye style, colour saturation and outline. Do not copy its character, its pose, its tiles or its layout.
Character lineup of eight original chibi heroes for a cheerful party arena game where friends drop bombs on a tiled board. Grid of 4 columns by 2 rows of equal cells with no lines between cells; each hero is centred in its own cell, all at the same scale with the feet on one baseline, standing and facing the camera with a happy, confident expression. Top row, left to right: 1) a chubby lime-green frog with a pale mint jaw and belly, rosy cheeks and big round eyes high on top of its head, in a sunny-yellow raincoat with the hood down; 2) an orange fox with a cream muzzle and chest, dark-brown paws and ear tips, a bushy cream-tipped tail and a long knitted red scarf; 3) a round navy-blue penguin with a cream-white face and belly, an orange beak, orange feet and oversized teal headphones; 4) a small friendly robot with a pale steel-blue head whose face is a dark screen showing two glowing cyan pill-shaped eyes, a blue body suit and a springy antenna topped with a green light. Bottom row, left to right: 5) a lavender cat with pink inner ears and nose, a white T-shirt with a golden star and a golden star clip on one ear; 6) a brown mole with a pink nose and pink digging paws, blue denim overalls and a yellow hard hat with a headlamp; 7) a white bunny whose long ears poke out of a mint-green hoodie; 8) a calm tan capybara with half-closed sleepy eyes and a small orange with a leaf balanced on its head.
Art style: polished 3D cartoon render in the look of a premium casual mobile game: soft rounded vinyl-toy shapes, smooth clay-like materials with a gentle subsurface glow, soft gradient shading, a bright key light from the upper left so the lower right of each form falls into soft shade, a faint warm rim light and small glossy highlights. Chibi proportions: a big round head about half of the total height, a small soft body, short limbs and small rounded hands. Unless a hero is described otherwise, huge expressive eyes: large glossy dark-brown irises with a black pupil and big white catchlights, white sclera, thin dark lash lines and soft brows painted in a darker shade of the fur; a small glossy nose and a small mouth that shows the emotion clearly. Very saturated, clean candy colours, no muddy or greyed tones. Every character has a crisp continuous outline in a darker shade of its own colour, bold enough to stay readable when the sprite is shrunk to 64 pixels tall. Fur is shown with smooth surfaces and a few soft painted strokes, never realistic hair.
Camera: orthographic, looking slightly down at the characters from about 30 degrees above eye level, as in top-down grid arena games; not isometric, no wide-angle distortion. Plain flat white background with no checkerboard pattern, no ground, no cast shadow and no scenery. Original character designs, not based on any existing game, film, brand or mascot. No text, no numbers, no logo, no watermark.
```

## Bước 1 · Bảng 4 hướng của một nhân vật

Tỉ lệ 4:5 · đính kèm: Image 1 (ảnh mẫu), Image 2 (ảnh chốt bước 0) · lưới 2×2

Làm cho từng nhân vật. Ảnh ưng nhất là Image 2 cho bước 2–4 của nhân vật đó.

```text
Image 1 is a style reference only: match its rendering, materials, lighting, eye style, colour saturation and outline. Do not copy its character, its pose, its tiles or its layout. Image 2 is the approved cast lineup: draw the hero below exactly as it appears there, with the same proportions, colours, outfit and rendering.
Character turnaround sheet of one hero named "{HERONAME}": {HERO}. Grid of 2 columns by 2 rows of equal cells with no lines between cells; the hero is centred in each cell at the same scale, feet on the same baseline near the bottom, fully inside the cell with a clear margin. Top left: facing the camera. Top right: back view, facing away from the camera. Bottom left: full side view, walking toward the left. Bottom right: full side view, walking toward the right. Relaxed standing pose with a friendly face.
Art style: polished 3D cartoon render in the look of a premium casual mobile game: soft rounded vinyl-toy shapes, smooth clay-like materials with a gentle subsurface glow, soft gradient shading, a bright key light from the upper left so the lower right of each form falls into soft shade, a faint warm rim light and small glossy highlights. Chibi proportions: a big round head about half of the total height, a small soft body, short limbs and small rounded hands. Unless the hero is described otherwise, huge expressive eyes: large glossy dark-brown irises with a black pupil and big white catchlights, white sclera, thin dark lash lines and soft brows painted in a darker shade of the fur; a small glossy nose and a small mouth that shows the emotion clearly. Very saturated, clean candy colours, no muddy or greyed tones. A crisp continuous outline in a darker shade of each colour, bold enough to stay readable when the sprite is shrunk to 64 pixels tall. Fur is shown with smooth surfaces and a few soft painted strokes, never realistic hair.
Camera: orthographic, looking slightly down at the character from about 30 degrees above eye level, as in top-down grid arena games; not isometric, no wide-angle distortion. Isolated on a flat solid {KEY} background filling the whole image, a colour used nowhere on the character, with no gradient, no checkerboard pattern, no ground, no cast shadow and no scenery; gaps between the arms and the body show the same background colour. Original character design, not based on any existing game, film, brand or mascot. No text, no numbers, no logo, no watermark.
```

## Bước 2 · Chu kỳ bước đi 4 hướng

Tỉ lệ 4:5 · đính kèm: Image 1 (ảnh mẫu), Image 2 (bảng 4 hướng của nhân vật này) · lưới 4×4

Mỗi hàng là một hướng, gồm 4 frame. Code game vẫn tự nhún và nghiêng thêm khi đi, nên frame chỉ cần đúng tư thế chân tay.

```text
Image 1 is a style reference for rendering only. Image 2 is this hero's approved character sheet: keep the head size, proportions, colours, outfit, markings, eye style and outline identical in every frame; change only the pose.
Walk cycle sheet of the hero "{HERONAME}": {HERO}. Grid of 4 columns by 4 rows of equal cells with no lines between cells; the hero is centred in each cell at the same scale, feet on the same baseline near the bottom, fully inside the cell with a clear margin. Row 1: walking toward the camera. Row 2: walking away from the camera, back view. Row 3: walking left, full side view. Row 4: walking right, full side view. In every row, four frames of a bouncy chibi walk in this order: left foot forward; feet passing with the body raised; right foot forward; feet passing with the body raised. Arms swing opposite to the legs; ears and any tail, scarf ends or hood trail slightly behind the movement. Same happy face in every frame.
Art style: polished 3D cartoon render in the look of a premium casual mobile game: soft rounded vinyl-toy shapes, smooth clay-like materials with a gentle subsurface glow, soft gradient shading, a bright key light from the upper left so the lower right of each form falls into soft shade, a faint warm rim light and small glossy highlights. Very saturated, clean candy colours. A crisp continuous outline in a darker shade of each colour, bold enough to stay readable when the sprite is shrunk to 64 pixels tall.
Camera: orthographic, looking slightly down at the character from about 30 degrees above eye level, as in top-down grid arena games; not isometric, no wide-angle distortion. Isolated on a flat solid {KEY} background filling the whole image, a colour used nowhere on the character, with no gradient, no checkerboard pattern, no ground, no cast shadow and no scenery; gaps between the arms, the legs and the body show the same background colour. Original character design. No text, no numbers, no logo, no watermark.
```

## Bước 3 · Hành động

Tỉ lệ 5:4 · đính kèm: Image 1, Image 2 (bảng 4 hướng của nhân vật này) · lưới 3×2

Game vẫn tự vẽ bong bóng nhốt người và quả bom, nên ảnh không vẽ hai thứ đó.

```text
Image 1 is a style reference for rendering only. Image 2 is this hero's approved character sheet: keep the head size, proportions, colours, outfit, markings, eye style and outline identical in every frame; change only the pose and the expression.
Action sheet of the hero "{HERONAME}": {HERO}. Grid of 3 columns by 2 rows of equal cells with no lines between cells; the hero is centred in each cell at the same scale, fully inside the cell with a clear margin, all facing the camera. Top row, left to right: 1) idle: standing with a content little smile, weight on one foot; 2) setting something down: crouching and reaching to the floor with both hands, hands empty, focused face; 3) victory: jumping with both arms thrown up, eyes squeezed shut in a huge grin. Bottom row, left to right: 4) trapped: curled up and floating, both palms pressed outward against an invisible round wall, worried face with one sweat drop; do not draw any bubble; 5) defeated: sitting flat on the floor, dizzy with spiral eyes and a wobbly mouth; 6) startled: a small hop with wide eyes and both hands raised in surprise.
Art style: polished 3D cartoon render in the look of a premium casual mobile game: soft rounded vinyl-toy shapes, smooth clay-like materials with a gentle subsurface glow, soft gradient shading, a bright key light from the upper left so the lower right of each form falls into soft shade, a faint warm rim light and small glossy highlights. Big, readable, exaggerated expressions. Very saturated, clean candy colours. A crisp continuous outline in a darker shade of each colour, bold enough to stay readable when the sprite is shrunk to 64 pixels tall.
Camera: orthographic, looking slightly down at the character from about 30 degrees above eye level; not isometric, no wide-angle distortion. Isolated on a flat solid {KEY} background filling the whole image, a colour used nowhere on the character, with no gradient, no checkerboard pattern, no ground, no cast shadow and no scenery, no bubble and no bomb. Original character design. No text, no numbers, no logo, no watermark.
```

## Bước 4 · Ảnh đại diện kiểu sticker (phòng chờ, bảng điểm, HUD)

Tỉ lệ 1:1 · đính kèm: Image 1, Image 2 (bảng 4 hướng của nhân vật này) · lưới 2×2

Viền trắng dày quanh hình giống con mèo nhỏ trên ô vàng của ảnh mẫu.

```text
Image 1 is a style reference only: match its rendering, eye style, colour saturation and the thick white sticker border of its small tile icon. Do not copy its character. Image 2 is this hero's approved character sheet: keep the face, colours, outfit and markings identical.
Portrait sticker set of the hero "{HERONAME}": {HERO}. Grid of 2 columns by 2 rows of equal cells with no lines between cells. Each cell holds the same head-and-shoulders bust facing the camera, framed and scaled identically, wrapped in a thick, even white die-cut sticker border around the whole silhouette. Expressions: top left, a big happy open-mouth grin; top right, surprised with a small round open mouth and raised brows; bottom left, a determined smirk with one brow raised; bottom right, a teary sad pout.
Art style: polished 3D cartoon render in the look of a premium casual mobile game: soft rounded vinyl-toy shapes, smooth clay-like materials, soft gradient shading, a bright key light from the upper left, small glossy highlights, big glossy expressive eyes, very saturated clean candy colours and a crisp darker outline inside the white sticker border.
Isolated on a flat solid {KEY} background filling the whole image, a colour used nowhere on the character, with no gradient, no checkerboard pattern, no cast shadow and no scenery; the white sticker border sits on that colour. Original character design. No text, no numbers, no logo, no watermark.
```

## Quái (chế độ đánh boss)

Quái nhỏ trông tinh nghịch, dễ thương chứ không đáng sợ, đứng thấp hơn nhân vật một chút. Đính kèm Image 1 (ảnh mẫu) và Image 2 (ảnh chốt bước 0) để cùng một thế giới.

| Tên | {MONSTER} | {KEY} |
|---|---|---|
| Slime | a squat glossy lime-green jelly slime (#86d86a) shaped like a dome, with angry slanted brows, one tiny fang and a wet shine on top | magenta #FF00FF |
| Shroom | a walking mushroom with a big red cap covered in white spots and a cream stem body with a grumpy little face and tiny feet | green #00FF00 |
| Bee | a round fuzzy bee with yellow and black stripes, pale, nearly opaque wings, an angry little face and a small stinger | green #00FF00 |
| Beetle | a sturdy beetle with a glossy blue shell, a yellow horn on its forehead, a big head with frowning eyes and six short legs | magenta #FF00FF |

Tỉ lệ 5:4 · lưới 3×2

```text
Image 1 is a style reference only: match its rendering, materials, lighting, eye style, colour saturation and outline. Do not copy its character. Image 2 shows the heroes of the same game: render the monster in exactly the same style and at a matching scale, slightly shorter than a hero.
Monster sheet of a mischievous, cute but grumpy enemy for a cheerful party arena game: {MONSTER}. Grid of 3 columns by 2 rows of equal cells with no lines between cells; the monster is centred in each cell at the same scale, fully inside the cell with a clear margin. Top row, left to right: 1) facing the camera; 2) back view, facing away; 3) full side view, moving left. Bottom row, left to right: 4) angry, lunging forward toward the camera; 5) hurt: flinching with eyes squeezed shut; 6) defeated: squashed flat with spiral eyes.
Art style: polished 3D cartoon render in the look of a premium casual mobile game: soft rounded vinyl-toy shapes, smooth clay-like materials with a gentle subsurface glow, soft gradient shading, a bright key light from the upper left, small glossy highlights, very saturated clean candy colours and a crisp continuous outline in a darker shade of each colour, bold enough to stay readable at 56 pixels tall.
Camera: orthographic, looking slightly down from about 30 degrees above eye level, as in top-down grid arena games; not isometric. Isolated on a flat solid {KEY} background filling the whole image, a colour used nowhere on the monster, with no gradient, no checkerboard pattern, no ground, no cast shadow and no scenery. Original design, not based on any existing game, film or brand. No text, no numbers, no logo, no watermark.
```

### Boss: Rùa Hoả Sơn

Boss chiếm 2×2 ô trong game. Tỉ lệ 5:4 · lưới 3×2 · đính kèm: Image 1 (ảnh mẫu), Image 2 (ảnh chốt bước 0) · `{KEY}` = `blue #0000FF`

```text
Image 1 is a style reference only: match its rendering, materials, lighting, eye style, colour saturation and outline. Do not copy its character. Image 2 shows the heroes of the same game: render the boss in exactly the same style, about twice as wide as a hero.
Boss sheet of a huge, grumpy volcano turtle for a cheerful party arena game: a stocky lime-green turtle (#7cc95a) with stubby elephant-like legs, a big round head with fierce eyes and heavy brows, and a domed copper-brown shell (#b06c3b) made of darker hexagonal plates edged by a golden rim (#efbd62); a small dark rock volcano (#6d4c40) rises from the top of the shell, its crater glowing with orange lava (#ff6b2a) that drips down the sides, with puffs of grey smoke. Grid of 3 columns by 2 rows of equal cells with no lines between cells; the boss is centred in each cell at the same scale, fully inside the cell with a clear margin. Top row, left to right: 1) facing the camera, menacing grin; 2) full side view, stomping left; 3) back view, showing the shell and the volcano. Bottom row, left to right: 4) roaring with its head thrown back and the volcano erupting sparks; 5) spinning: head and legs pulled inside the shell, the shell tilted and blurred with speed lines; 6) dazed: sitting back with crossed-out eyes and little stars circling its head, the volcano sputtering smoke.
Art style: polished 3D cartoon render in the look of a premium casual mobile game: soft rounded vinyl-toy shapes, smooth clay-like materials with a gentle subsurface glow, soft gradient shading, a bright key light from the upper left, small glossy highlights, a warm glow from the lava, very saturated clean colours and a crisp continuous outline in a darker shade of each colour.
Camera: orthographic, looking slightly down from about 30 degrees above eye level, as in top-down grid arena games; not isometric. Isolated on a flat solid {KEY} background filling the whole image, a colour used nowhere on the monster, with no gradient, no checkerboard pattern, no ground, no cast shadow and no scenery. Original design, not based on any existing game, film or brand. No text, no numbers, no logo, no watermark.
```

## Sửa lỗi thường gặp

Gửi tiếp trong cùng cuộc chat. Mỗi lần chỉ sửa một lỗi.

- **Viền mảnh, thu nhỏ bị nhoè:** `Keep everything else exactly the same. Make the outline of every character bolder and darker, a continuous line in a deeper shade of each colour.`
- **Nhân vật giống con mèo trong ảnh mẫu:** `This hero must not resemble the cat in image 1 at all; keep only the rendering style and follow the hero description for the species, colours and outfit.`
- **Lệch so với bảng 4 hướng:** `Match image 2 exactly: same head size, proportions, colours, outfit and markings in every cell. Change only the pose.`
- **Ô lệch, hình dính nhau hoặc tràn ô:** `Redo the layout: an exact grid of equal cells, one pose per cell, centred, same scale, same baseline, with empty space between neighbours.`
- **Có ô caro, bóng đổ hoặc mặt đất:** `Remove the checkerboard, the floor, the shadow and anything behind the character; put the character on a flat solid {KEY} background filling the whole image, with no gradient.`
- **Có chữ hoặc số:** `Remove all text, labels and numbers.`
- **Màu bị xám, nhạt:** `Keep everything else the same; make the colours more saturated and candy-bright, matching image 1.`

## Sau khi có ảnh

Bản vector trong code đang tự vẽ nhân vật. Muốn game dùng ảnh mới thì client phải nạp sprite (cắt lưới, ghép atlas, thay `draw_hero`).

`build_atlas.py` và `pixelfix.py` chỉ dành cho pixel art: chúng ép bảng màu và làm vỡ ảnh 3D. Ảnh 3D cần cắt lưới, xoá màu nền `{KEY}`, khử ám màu nền ở viền, rồi thu nhỏ bằng Lanczos về khung 2× khoảng 128 px chiều cao cho màn retina. Ô trong game rộng 48 px và nhân vật cao khoảng 52 px.
