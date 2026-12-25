# Prompt Gemini (Nano Banana): boss, bom, gạch rừng, nhân vật bot

Mười bảng trên nền hồng cánh sen `#FF00FF`. Ảnh gốc: `boss/gemini-boss.webp`, `bombs/gemini-bombs.webp`, `jungle/gemini-jungle.webp`, `beasts/gemini-<tiger|leopard|cow|bear|mouse|dragon|walrus>.webp`.

Đính kèm:

- **Image 1** (boss, bom, gạch rừng): ảnh mẫu phong cách, gồm vài nhân vật trong `web/assets/heroes.webp` và dải icon `web/assets/items.webp` đặt trên nền kem.
- **Image 2** (boss): bảng boss vẽ bằng code, chụp từ `blastBuddies.monsterSheet()` khi chưa có `boss.webp`.
- **Image 2** (gạch rừng): ảnh phóng to vài ô của Đồng Cỏ Nắng, để Gemini vẽ đúng góc nhìn và tỉ lệ khối.

Mỗi prompt là phần riêng của bảng, rồi tới phần chung.

## Boss: Rùa Hoả Sơn (3×3)

```
Create an image: the pose sheet of the BOSS of a cheerful bomb-dropping party game. Image 1 is the style reference (the heroes and icons of the same game: copy the rendering, not the characters). Image 2 shows the boss's current flat design: keep this character, but redesign it as a much more impressive, richly modelled 3D cartoon boss.

THE BOSS: a huge, stocky, grumpy volcano turtle. Lime-green skin with a paler belly and jaw, thick stubby elephant-like legs with cream toenails, a big round head with a golden beak, fierce golden eyes and heavy brows, two small rock horns. A big domed copper-brown shell of raised hexagonal plates with thin glowing orange lava cracks between them, edged by a chunky golden rim. On top of the shell a small dark basalt volcano with a wide open crater full of glowing orange-yellow lava that drips down its sides. No smoke, no sparks, no flying rocks, no stars, no motion lines: the game animates those.

LAYOUT: one square image, a strict grid of 3 columns x 3 rows, one pose centred in each cell, the boss at exactly the same scale and standing on the same baseline in every cell, about 75% of the cell wide, wide empty margins, nothing touching or crossing a cell border.
Row 1: (1) standing, facing the camera, menacing grin. (2) full side view walking to the LEFT, head on the left, one front leg lifted. (3) back view, facing away from us, the shell, the volcano and a short pointed tail.
Row 2: (4) roaring at the camera, mouth wide open with two fangs, head raised. (5) rearing up toward the camera on its hind legs, both front legs raised high, about to stomp the ground. (6) dazed: sitting facing the camera, dizzy spiral eyes, tongue-less open mouth, head tilted.
Row 3: (7) hiding: only the closed shell with its volcano, lying flat on the ground, head, legs and tail completely pulled in, dark empty openings under the golden rim, seen from the front. (8) the same closed shell turned a third of the way round, so the plates and lava cracks sit differently. (9) defeated: facing the camera, lying flat on its belly, legs spread out, eyes closed as X shapes, the volcano's lava gone dark and cold.

CAMERA: orthographic, looking slightly down from about 30 degrees above eye level in every cell. Not isometric.
```

## Bom (3×2)

```
Create an image: a sheet of 6 different BOMBS for a cheerful bomb-dropping party game, the bomb skins players can choose from. Image 1 is the style reference (the heroes and icons of the same game: copy the rendering, not the characters).

LAYOUT: one image, landscape 3:2, a strict grid of 3 columns x 2 rows, one object centred in each cell, all about the same size, about 65% of the cell, wide empty margins, nothing touching or crossing a cell border. Every object stands upright on the ground, seen from the front, slightly from above.
Row 1: (1) classic bomb: a round glossy black ball with a golden metal cap and a short curved rope fuse, unlit. (2) energy orb: a glossy glass sphere full of swirling bright cyan and turquoise plasma with a white-hot core, held by two sleek white and teal metal rings crossing around it, on a tiny round metal foot. (3) lightning orb: a dark navy-blue glass sphere with bold bright yellow and white lightning bolts crackling inside, branching out from its centre, with a chunky golden metal cap on top and a golden base below.
Row 2: (4) C4 charge: three chunky cream-coloured plastic explosive bricks strapped side by side with black tape, a dark grey timer box on the front with a plain dark blank screen and one round red light, short looping red and blue wires. (5) lava bomb: a round ball of dark cracked volcanic rock with glowing orange lava between the cracks. (6) aerial bomb: a chubby glossy red bomb falling straight DOWN, rounded nose at the bottom, a cream stripe around its middle, four yellow tail fins at the top.

They must read clearly when shrunk to 40 pixels: big simple shapes, strong contrast, few small details.
```

## Gạch rừng (3×3)

```
Create an image: a sheet of JUNGLE TEMPLE scenery blocks for the board of a cheerful bomb-dropping party game. Image 1 is the style reference (the heroes and icons of the same game: copy the rendering, not the characters). Image 2 is a screenshot of another board of this game: it shows exactly from which angle blocks are seen and their proportions.

BLOCK SHAPE (cells 1 to 5, most important): a square block seen from straight in front and high above, exactly like the blocks in Image 2: we see ONLY its square top face and, below it, its shorter front face. No left side, no right side, no corner view, no perspective, all vertical edges perfectly vertical. The whole block is a clean upright rectangle, width to height 5 to 7: the top face takes the upper 70%, the front face the lower 30%, darker than the top. Slightly rounded corners. Plants stay inside the rectangle.

LAYOUT: one square image, a strict grid of 3 columns x 3 rows, one object centred in each cell, all blocks the same size, about 65% of the cell wide, wide empty margins, nothing touching or crossing a cell border.
Row 1: (1) a block of old grey-green temple stone, a carved spiral on the top face, patches of bright moss on the edges. (2) the same stone block covered with leafy green vines and two small white flowers. (3) the same stone block with a cute carved tiki mask face on its front face, a mossy top.
Row 2: (4) a crate of golden-yellow bamboo poles tied with rope, a rope cross on the lid. (5) a wooden jungle crate of warm orange planks with a big green banana leaf tied on the lid. (6) a round lush fern seen from above, flat on the floor.
Row 3: (7) one big orange-red tropical hibiscus flower with a yellow centre and two leaves, seen from above. (8) a little group of three red mushrooms with white dots. (9) one big glossy monstera leaf lying flat, seen from above.
```

## Hổ (3×2)

Image 1 của bảy nhân vật bot: hai hàng Lửa và Sao cắt từ `web/assets/heroes.webp`, đặt trên nền kem, để Gemini theo đúng kiểu vẽ, tỉ lệ và sáu tư thế.

```
Create an image: the pose sheet of the TIGER, a new hero of a cheerful bomb-dropping party game. Image 1 shows two heroes of the same game, each in the six poses wanted here: match their rendering, chibi proportions, head size, eye style, camera and poses exactly, but do not copy the characters.

THE HERO: a cocky little tiger, the tough guy of the jungle. Bright orange fur with bold, thick black stripes on the forehead, cheeks, arms, legs and tail, white muzzle, cheeks and belly, round ears with cream insides, a black nose, a long striped tail with a black tip. He wears a short open sleeveless vest of dark navy leather with two gold studs and a gold ring necklace. Chibi proportions: a big round head about half of the total height, a small soft body, short limbs, small rounded paws. Huge glossy dark-brown eyes with big white catchlights, strong slanted brows. The same face, markings and outfit in every pose.

LAYOUT: one landscape image, aspect ratio 3:2, a strict grid of 3 columns x 2 rows, one pose centred in each cell, the hero at exactly the same scale and standing on the same baseline in every cell, about 75% of the cell high, wide empty margins, nothing touching or crossing a cell border.
Row 1: (1) standing, facing the camera, hands on the hips, a confident cheeky grin with one small fang. (2) full side view walking to the LEFT, head on the left, tail on the right, mid-stride. (3) back view, standing, facing away from us, the tail hanging down the middle.
Row 2: (4) trapped: facing the camera, both paws raised beside the head, worried open mouth, wide eyes. (5) victory: facing the camera, both arms thrown up high, eyes squeezed shut in a huge open laugh. (6) dizzy: sitting flat on the floor facing the camera, legs forward, spiral eyes, wobbly open mouth.

CAMERA: orthographic, looking slightly down from about 30 degrees above eye level in every cell. Not isometric. Mouths and tongues are orange-red, never pink. No motion lines, no stars, no sweat drops: the game draws those.
```

## Báo (3×2)

Như hổ, thay TIGER bằng LEOPARD và đoạn THE HERO:

```
THE HERO: a sly, fast little leopard, the tiger's partner. Golden-yellow fur with big dark-brown rosette spots on the forehead, arms, back, legs and tail, cream muzzle and belly, round ears with cream insides, a dark-brown nose, dark tear lines beside the nose, a long spotted tail. He wears a bright red bandana tied around the forehead like a headband, its two short ends hanging at the back, and a dark-green sleeveless shirt. Chibi proportions: a big round head about half of the total height, a small soft body, short limbs, small rounded paws. Huge glossy dark-brown eyes with big white catchlights, strong slanted brows. The same face, markings and outfit in every pose.
```

## Bò (3×2)

Như hổ, thay TIGER bằng COW, đoạn THE HERO và hai dòng Row:

```
THE HERO: a cheerful, stubborn little dairy cow from a sunny meadow. Clean white fur with a few big, simple black patches (one over the left eye and ear, others on the back, one arm and one leg), a wide cream-peach muzzle with two nostrils, two short cream horns, ears sticking out sideways with cream insides, a tuft of black hair between the horns, a thin tail with a black tuft. It wears a bright red kerchief around the neck with one big round golden cowbell, and a white daisy with a yellow centre tucked beside one ear. No udder. Chibi proportions: a big round head about half of the total height, a small soft body, short limbs, small rounded dark-brown hooves. Huge glossy dark-brown eyes with big white catchlights. The same face, markings and outfit in every pose.

Row 1: (1) standing, facing the camera, hooves on the hips, a big friendly grin. (2) full side view walking to the LEFT, head on the left, a thin tail on the right, mid-stride. (3) back view, standing, facing away from us, no face visible, the thin tail hanging down the middle.
Row 2: (4) trapped: facing the camera, both hooves raised beside the head, worried open mouth, wide eyes. (5) victory: facing the camera, both arms thrown up high, eyes squeezed shut in a huge open laugh. (6) dizzy: sitting flat on the floor facing the camera, legs forward, spiral eyes, wobbly open mouth.
```

## Gấu trắng (3×2)

Như hổ, thay TIGER bằng POLAR BEAR, đoạn THE HERO và hai dòng Row:

```
THE HERO: a big-hearted, chubby little polar bear from a frozen lake. Snow-white fur with soft pale-blue shading, small round ears, a cream-white muzzle, a big black nose, a tiny round tail. It wears a bright orange knitted beanie with a white pom-pom on top, its ears poking out at the sides, and a puffy, sleeveless royal-blue winter vest with one yellow zip. Chibi proportions: a big round head about half of the total height, a small soft body, short limbs, small rounded paws. Huge glossy dark-brown eyes with big white catchlights. The same face, markings and outfit in every pose.

Row 1: (1) standing, facing the camera, paws on the hips, a wide, confident grin. (2) full side view walking to the LEFT, head on the left, the tiny tail on the right, mid-stride. (3) back view, standing, facing away from us, no face visible, the tiny round tail in the middle.
Row 2: (4) trapped: facing the camera, both paws raised beside the head, worried open mouth, wide eyes. (5) victory: facing the camera, both arms thrown up high, eyes squeezed shut in a huge open laugh. (6) dizzy: sitting flat on the floor facing the camera, legs forward, spiral eyes, wobbly open mouth.
```

## Chuột thợ máy (3×2)

Như hổ, thay TIGER bằng MOUSE, đoạn THE HERO và hai dòng Row:

```
THE HERO: a clever little mechanic mouse from a clockwork factory. Light-grey fur, very big round ears with peach-cream insides, a cream muzzle and belly, a small dark-brown nose, two little front teeth, a few whiskers, a long thin peach-coloured tail. It wears round brass goggles with teal glass pushed up on the forehead, a dark-green short-sleeved mechanic's shirt, and a wide brown leather tool belt with a brass gear for a buckle and one small wrench in it. No helmet, no overalls. Chibi proportions: a big round head about half of the total height, a small soft body, short limbs, small rounded paws. Huge glossy dark-brown eyes with big white catchlights. The same face, markings and outfit in every pose.

Row 1: (1) standing, facing the camera, paws on the hips, a cheeky grin showing the two front teeth. (2) full side view walking to the LEFT, head on the left, a long thin tail on the right, mid-stride. (3) back view, standing, facing away from us, no face visible, the long thin tail hanging down the middle.
Row 2: (4) trapped: facing the camera, both paws raised beside the head, worried open mouth, wide eyes. (5) victory: facing the camera, both arms thrown up high, eyes squeezed shut in a huge open laugh. (6) dizzy: sitting flat on the floor facing the camera, legs forward, spiral eyes, wobbly open mouth.
```

## Rồng con (3×2)

Như hổ, thay TIGER bằng BABY DRAGON, đoạn THE HERO và hai dòng Row:

```
THE HERO: a hot-headed baby dragon from inside a volcano. Smooth warm scarlet-red skin (towards orange, never crimson), a big round head with a short rounded snout, two short curved golden horns, small ear fins, a row of soft golden-yellow triangle spikes from the top of the head down the back and tail, a ribbed golden-cream belly, two tiny orange bat wings on the back, a short thick tail with a golden spade tip. It wears one black leather wristband with gold studs on each wrist and nothing else. Chibi proportions: a big round head about half of the total height, a small soft body, short limbs, small rounded feet with three cream claws. Huge glossy dark-brown eyes with big white catchlights. The same face, markings and outfit in every pose.

Row 1: (1) standing, facing the camera, claws on the hips, a cocky grin with two small fangs, strong slanted brows. (2) full side view walking to the LEFT, head on the left, the thick tail on the right, mid-stride. (3) back view, standing, facing away from us, no face visible, the two tiny wings open, the thick tail hanging down the middle.
Row 2: (4) trapped: facing the camera, both claws raised beside the head, worried open mouth, wide eyes. (5) victory: facing the camera, both arms thrown up high, eyes squeezed shut in a huge open laugh. (6) dizzy: sitting flat on the floor facing the camera, legs forward, spiral eyes, wobbly open mouth.
```

## Hải mã thuyền trưởng (3×2)

Như hổ, thay TIGER bằng WALRUS CAPTAIN, đoạn THE HERO và hai dòng Row:

```
THE HERO: a proud, jolly little walrus, captain of an icebreaker ship. Smooth slate blue-grey skin, a huge puffy cream moustache muzzle with a few whisker dots, two thick white tusks pointing down, a wide dark nose, no ears. It wears a white ship captain's cap with a dark-navy band, a black peak and a small gold anchor, and a bright red double-breasted captain's coat with gold buttons and gold cuffs. It stands upright on two short stubby legs with wide flipper feet, and its arms end in rounded mitten flippers. Chibi proportions: a big round head about half of the total height, a small soft body, short limbs, small rounded flippers. Huge glossy dark-brown eyes with big white catchlights. The same face, markings and outfit in every pose.

Row 1: (1) standing, facing the camera, flippers on the hips, a proud, jolly smile between the tusks. (2) full side view walking to the LEFT, head on the left, mid-stride on its short legs, the short tail on the right. (3) back view, standing, facing away from us, no face visible, the back of the cap and of the red coat.
Row 2: (4) trapped: facing the camera, both flippers raised beside the head, worried open mouth, wide eyes. (5) victory: facing the camera, both arms thrown up high, eyes squeezed shut in a huge open laugh. (6) dizzy: sitting flat on the floor facing the camera, legs forward, spiral eyes, wobbly open mouth.
```

## Phần chung

```
LOOK: polished glossy 3D cartoon in the look of a premium casual mobile game, exactly like Image 1: soft rounded vinyl-toy shapes, smooth clay-like materials, soft gradient shading, a bright key light from the upper left, small glossy highlights, very saturated clean candy colours, a crisp continuous dark-brown outline around every silhouette.

BACKGROUND: perfectly flat solid magenta #FF00FF everywhere, no gradient, no texture, no checkerboard, no ground, no cast shadow, no glow or halo outside the objects. No magenta, pink or purple anywhere on the objects.

No grid lines, no frames, no text, no letters, no numbers, no logos, no watermark. Original design, not based on any existing game, film or brand. Generate the image now, in the highest resolution you can.
```

## Cắt ảnh

`python3 art-direction/cutout/gemini_atlas.py boss bombs jungle beasts`, rồi `scripts/build-web.sh`.
