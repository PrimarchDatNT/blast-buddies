# Prompt Gemini (Nano Banana): boss, bom, gạch rừng, nhân vật bot

Mười sáu bảng trên nền hồng cánh sen `#FF00FF`. Ảnh gốc: `boss/gemini-<crab|leopard>.webp` (bảng Rùa Hoả Sơn đã xoá khi boss này thành mô hình 3D, xem `blender/fortress.py`; prompt giữ lại vì hai bảng sau vẽ theo bố cục của nó), `bombs/gemini-bombs.webp`, `jungle/gemini-jungle.webp`, `lake/gemini-lake.webp`, `desert/gemini-desert.webp`, `beasts/gemini-<tiger|leopard|cow|bear|mouse|dragon|walrus|duck|meerkat>.webp`.

Đính kèm:

- **Image 1** (boss, bom, gạch rừng, hồ, sa mạc): ảnh mẫu phong cách, gồm vài nhân vật trong `web/assets/heroes.webp` và dải icon `web/assets/items.webp` đặt trên nền kem.
- **Image 2** (Rùa Hoả Sơn): bảng boss vẽ bằng code, chụp từ `blastBuddies.monsterSheet()` khi chưa có `boss.webp`.
- **Image 2** (hai boss sau): ảnh gốc của Rùa Hoả Sơn, thu còn 1254 px, chỉ để theo bố cục, cỡ và chín tư thế.
- **Image 2** (gạch rừng): ảnh phóng to vài ô của Đồng Cỏ Nắng, để Gemini vẽ đúng góc nhìn và tỉ lệ khối.
- **Image 2** (hồ, sa mạc): ảnh gốc của gạch rừng, thu còn 1254 px, làm khuôn cho góc nhìn, tỉ lệ khối và bố cục.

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

## Boss: Cua Băng Sơn (3×3)

Vẽ ba bước. Ảnh trong repo là kết quả bước 3; bảng của bước 1 và 2 không giữ. Bước 2 và 3 gửi đúng như dưới, không thêm phần chung.

Bước 1, dáng và vỏ băng (con cua lúc này màu cam):

```
Create an image: the pose sheet of the HERMIT CRAB BOSS of a cheerful bomb-dropping party game. Image 1 is the style reference (the heroes and icons of the same game: copy the rendering, not the characters). Image 2 is the finished pose sheet of another boss of the same game: use it only as the template for the layout. Match its grid, the size of the boss in each cell, the baseline, the camera, the nine poses in the same order and the level of finish, but do NOT copy the turtle: no turtle, no green skin, no hexagonal plates, no volcano, no lava. The new boss is a completely different creature.

THE BOSS: a huge, stocky, grumpy hermit crab that carries an iceberg as its shell. The crab: a warm tangerine-orange body with a cream belly, a wide flat face with a big mouth, two fierce golden eyes on short thick stalks under heavy brows, two enormous chunky front claws with cream tips, and four thick stubby legs. The shell: a big dome of smooth faceted glacier ice, deep teal at the bottom turning to bright cyan at the top, with thick rounded white snow draped over its shoulders, a few chunky ice spikes, and a chunky pale ice rim around its lower edge. On top of the shell a small open ice crater, like a frozen geyser, with a wide round mouth glowing bright icy white-cyan inside. It is wide and heavy, about as wide as it is tall, with the glowing opening always the highest point of the closed shell. No smoke, no mist, no steam, no snowflakes, no flying ice, no stars, no motion lines: the game animates those. No violet or purple in the ice or its shadows, only teal, cyan and white. The same face, colours and shell in every pose.

LAYOUT: one square image, a strict grid of 3 columns x 3 rows, one pose centred in each cell, the boss at exactly the same scale and standing on the same baseline in every cell, about 75% of the cell wide, wide empty margins, nothing touching or crossing a cell border.
Row 1: (1) standing on its legs, facing the camera, both claws resting on the ground in front, menacing grin. (2) full side view walking to the LEFT, face and claws on the left, the ice shell behind it on the right, one front leg lifted. (3) back view, facing away from us, no face visible: the ice shell, its crater and the tips of the legs.
Row 2: (4) roaring at the camera, mouth wide open with two fangs, both claws opened. (5) rearing up toward the camera on its back legs, showing the cream belly, both giant claws raised high, about to slam the ground. (6) dazed: sitting facing the camera, claws hanging limp on the ground, dizzy spiral eyes, open mouth, eye stalks drooping.
Row 3: (7) hiding: only the closed ice shell with its crater, lying flat on the ground, the crab completely pulled inside, no eyes, no claws and no legs visible, a dark empty opening under the pale ice rim, seen from the front. (8) the same closed ice shell turned a third of the way round, so the facets, snow and spikes sit differently, again no eyes, claws or legs visible. (9) defeated: facing the camera, lying flat on its belly, legs and claws spread out, eyes closed as X shapes, the ice shell turned dull dark grey-blue, the crater dark and empty, no glow.

CAMERA: orthographic, looking slightly down from about 30 degrees above eye level in every cell. Not isometric.
```

Bước 2, chỉ đính kèm bảng của bước 1 làm Image 1; đổi da sang cyan, thêm gai băng:

```
Edit Image 1: RECOLOUR the CRAB in this finished 3x3 boss pose sheet of a cheerful bomb-dropping party game, and grow ice spikes on it. Image 1 is the master. Give back the same sheet with only the crab's own body changed.

KEEP EXACTLY AS IN IMAGE 1: the strict grid of 3 columns x 3 rows, the order of the nine poses, every pose, the position and size of the boss in every cell, the baseline, the camera, the faces and expressions, the golden yellow eyes with their fierce look, the fangs, the ice shell with its crater, snow and facets, the flat magenta #FF00FF background, the glossy 3D cartoon rendering, the wide empty margins.

CHANGE THE CRAB (cells 1, 2, 3, 4, 5, 6 and 9):
- Skin: every orange or red part (face, brows, eye stalks, claws, arms, legs, back of the body) becomes frosty CYAN: a deep, strongly saturated cyan-teal, about #0FA3C4 in the light and #0A6F94 in the shade. Not a single orange, red or brown patch may remain on the crab anywhere.
- Belly, chin and the tips of the claws and legs: much paler, icy bluish white, about #DDF6FB. The inside of the open mouth: dark navy with an icy blue tongue.
- Ice spikes: sharp, clear, faceted crystal spikes that look like real ice, pale and glassy with white glints, growing out of the outer edge of both big claws, the shoulders and the joints of the legs. A few big chunky ones, not many thin ones. They stay close to the body, so that nothing comes nearer to a cell border than in Image 1.

THE CRAB MUST STAND OUT FROM ITS SHELL even when the picture is only 150 px tall: the skin is clearly darker and more saturated than the shell; the shell stays pale, light icy blue-white, with thick white snow on its shoulders and along its lower rim; a thick, dark blue-black outline (#0B2233) goes around the crab, around the shell and between the two.

CELLS 7 AND 8: only the closed ice shell, as in Image 1, no crab visible at all, the same pale ice, snow and blue-black outline as the shell in the other cells.
CELL 9: defeated, eyes closed as X shapes: the shell stays dull dark grey-blue with its crater dark and empty, the crab's skin is the same cyan as in the other cells, spikes included.

BACKGROUND: perfectly flat solid magenta #FF00FF everywhere, no gradient, no ground, no cast shadow, no glow or halo outside the boss. No magenta, pink or purple anywhere on the boss.

No smoke, no mist, no snowflakes, no stars, no sparkles, no motion lines, no grid lines, no frames, no text, no letters, no numbers, no logos, no watermark. Generate the image now, in the highest resolution you can.
```

Bước 3, chỉ đính kèm bảng của bước 2 làm Image 1; đổi da sang xanh ngọc lục bảo pha cyan (gai xin to gấp đôi nhưng Gemini giữ cỡ cũ):

```
Edit Image 1: PAINT THE CRAB GREEN in this finished 3x3 pose sheet of the ice crab boss of a cheerful bomb-dropping party game. Image 1 is the master. Give back the same sheet; only the crab's skin colour, its ice spikes and the paleness of its shell change.

1. CRAB SKIN (cells 1 to 6 and 9): fresh cool EMERALD GREEN is the main colour, on 70 to 80 percent of the skin: the whole head and face, brows, eye stalks, arms, the body of both big claws, the upper legs. About #1FC46B in the light and #0B8A4E in the shade, vivid and saturated. A cold jewel green, not lime, not yellow-green, not olive. Towards the ends the green flows softly into a little CYAN (about #35D3EE): the front third of the big claws, the lowest part of the legs, the very top of the eye stalks. It is one long smooth airbrushed gradient, green to turquoise to cyan, with no edge, no stripe, no patch and no two-colour split. No blue or teal skin anywhere else.
2. ICE SPIKES ON THE CRAB (cells 1 to 6 and 9): clearly bigger and bolder than in Image 1, about twice the size: chunky, sharp, faceted crystals of clear glassy pale-blue ice with white glints, along the outer edge of both big claws, on the shoulders and on the leg joints. Few and large, easy to see at a small size. They may not reach closer to the cell borders than the drawing does now: make the claws a touch smaller if needed.
3. SHELL (cells 1 to 8): the ice a little paler, icy blue-white with light cyan facets, also low down near the rim, so that the green crab stands out in front of it. Its shape, the thick white snow, the crater and its own spikes stay as they are.

KEEP EXACTLY AS IN IMAGE 1: the strict grid of 3 columns x 3 rows, the order of the nine poses, every pose, the position and size of the boss in every cell, the baseline, the camera, the faces and expressions, the icy white belly and chin, the pale claw tips, the golden yellow eyes, the fangs, the dark blue open mouths, the dizzy spiral eyes of cell 6, the glossy 3D cartoon rendering, the wide empty margins, the thick dark blue-black outline around the crab, around the shell and between the two. Cells 7 and 8: only the closed shell, no crab and nothing green at all. Cell 9: the shell stays dull dark grey with a dark empty crater, eyes closed as X shapes, the skin in the same green flowing into cyan.

BACKGROUND: perfectly flat solid magenta #FF00FF everywhere, no gradient, no ground, no cast shadow, no glow or halo outside the boss. No magenta, pink or purple anywhere on the boss. Nothing orange or red.

No smoke, no mist, no snowflakes, no stars, no sparkles, no motion lines, no grid lines, no frames, no text, no letters, no numbers, no logos, no watermark. Generate the image now, in the highest resolution you can.
```

## Boss: Báo Hoa Mai (3×3)

Thứ tự ô khác hai con kia ở hàng cuối: ô 7 rình mồi, ô 8 đang vồ, ô 9 gục. Câu cuối của BACKGROUND trong phần chung thêm: `the nose is dark brown, the tongue and the inside of the mouth are dark red-brown.`

```
Create an image: the pose sheet of the JUNGLE LEOPARD BOSS of a cheerful bomb-dropping party game. Image 1 is the style reference (the heroes and icons of the same game: copy the rendering, not the characters). Image 2 is the finished pose sheet of another boss of the same game: use it only as the template for the layout: its grid, the size of the boss in each cell, the baseline, the camera and the level of finish. Do NOT copy the turtle: no turtle, no shell, no green skin, no volcano, no lava, nothing carried on the back.

THE BOSS: a giant, heavy, muscular, fierce LEOPARD, a real big cat on FOUR legs, never standing on two legs like a person, no clothes, no headband. Broad deep chest, massive shoulders, thick strong forelegs with huge paws and big cream claws, a large broad head with a strong jaw, long white fangs, small rounded ears, heavy angry brows, a long thick spotted tail. Fur: rich golden yellow with bold, clear, dark brown rosettes (rings with a darker golden middle) on the back, sides, legs and tail, small solid spots on the face, a cream muzzle, chest and belly. Bright jade-green eyes with small pupils, vivid as if lit from inside, but with no glow or halo outside the eyes. It wears the ancient stone armour of a ruined jungle temple: a chunky collar of carved grey stone blocks with one big round jade gem in front, and one thick rounded grey stone plate on each shoulder with a small jade inlay, with cracks and bright green moss on the edges. Its back is bare fur, with no saddle, no temple, no opening, nothing on it.

LAYOUT: one square image, a strict grid of 3 columns x 3 rows, one pose centred in each cell, the boss at exactly the same scale in every cell and standing on the same baseline, about 75% of the cell wide, wide empty margins, nothing touching or crossing a cell border, not even the tail, which stays curled close to the body.
Row 1: (1) standing on all four legs, facing the camera, head low between the shoulders, menacing grin. (2) full side view walking to the LEFT, head on the left, tail on the right curved up and forward over its back, one front leg lifted. (3) back view on all fours, facing away from us, no face visible: the back of the head and ears, the spotted back and the thick tail hanging in an S shape.
Row 2: (4) roaring at the camera on all fours, mouth wide open with long fangs, brows down. (5) rearing up toward the camera on its hind legs like an attacking big cat, both front paws raised high with the claws spread, showing the cream belly, mouth open, about to slam the ground. (6) dazed: sitting on its haunches facing the camera, dizzy spiral eyes, mouth open and drooping, ears sagging, front paws limp.
Row 3: (7) stalking its prey: pressed flat to the ground, facing the camera, chin almost on the ground, both shoulder blades raised high behind the low head, front paws forward, eyes narrowed, about to spring: this pose is only half as tall as pose 1. (8) in the middle of a great pouncing leap, full side view to the LEFT, head on the left: the whole body stretched out long and level in the air, both front legs reaching forward with the claws spread, hind legs stretched out behind, mouth open, none of its paws touches the ground; the same body size as in pose 2, still completely inside its cell. (9) defeated: facing the camera, lying flat on its belly, legs spread out, chin on the ground, eyes closed as X shapes, the jade gems dull and dark grey.

CAMERA: orthographic, looking slightly down from about 30 degrees above eye level in every cell. Not isometric.
```

Bước 2, chỉ đính kèm bảng của bước 1 làm Image 1, không thêm phần chung; vẽ lại ô nhìn sau lưng (bước 1 vẽ nó đứng hai chân). Ảnh trong repo là kết quả bước này:

```
Edit Image 1: REDRAW THE BACK VIEW of the leopard boss in this finished 3x3 pose sheet of a cheerful bomb-dropping party game. Image 1 is the master and right everywhere except in ONE cell: row 1, column 3 (top right). Give back the same sheet with only that cell redrawn.

THE NEW TOP RIGHT CELL: the same leopard walking away from us on ALL FOUR LEGS, seen straight from behind, camera slightly above. What is nearest to us and biggest is its wide round spotted rump, in the lower middle of the cell; two thick hind legs stand side by side under it, both hind paws flat on the ground on the baseline, seen from behind, no paw pads. Behind the rump the back rises towards the stone collar and the back of the head with its two small rounded ears at the top; no face. The two grey stone shoulder plates with jade show on the left and right of the back. The two front legs stand on the ground further away, mostly hidden: only their outer sides show left and right beyond the hind legs. The thick spotted tail grows from the top of the rump and hangs down in an S shape, its dark tip curling to the right. All four paws carry its weight on the ground: it is a real cat on all fours, not standing upright, no arms, no raised paws. The same height, width and baseline as the front view in the top left cell.

KEEP EXACTLY AS IN IMAGE 1: the other eight cells, unchanged in every detail, position and size; the strict grid of 3 columns x 3 rows; the fur, rosettes, collar, shoulder plates, moss and jade; the glossy 3D cartoon rendering, the outlines, the light.

BACKGROUND: perfectly flat solid magenta #FF00FF everywhere, no gradient, no ground, no cast shadow, no glow or halo outside the boss. No magenta, pink or purple anywhere on the boss.

No smoke, no stars, no sparkles, no motion lines, no grid lines, no frames, no text, no letters, no numbers, no logos, no watermark. Generate the image now, in the highest resolution you can.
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

## Hồ hoa súng (3×3)

```
Create an image: a sheet of WATER LILY LAKE scenery blocks for the board of a cheerful bomb-dropping party game. Image 1 is the style reference (the heroes and icons of the same game: copy the rendering, not the characters). Image 2 is the finished sheet of another board of this game: use it only as the template: it shows exactly from which angle the blocks are seen, their proportions, their size in the cells and the level of finish. Do not copy its things: no temple stone, no moss, no tiki mask, no bamboo, no banana leaf, no fern, no hibiscus, no mushrooms, no monstera.

THEME: wooden rafts floating on a sunny lake full of water lilies. The players walk on the raft's planks; cells 1 to 3 are the holes in the raft where the lake shows: they must read at first glance as deep open water that nobody can walk on, nothing like a wooden floor. Flowers are creamy white with a golden yellow centre, or coral red; never pink, never purple.

BLOCK SHAPE (cells 1 to 5, most important): a square block seen from straight in front and high above, exactly like the blocks in Image 2: we see ONLY its square top face and, below it, its shorter front face. No left side, no right side, no corner view, no perspective, all vertical edges perfectly vertical. The whole block is a clean upright rectangle, width to height 5 to 7: the top face takes the upper 70%, the front face the lower 30%, darker than the top. Slightly rounded corners. Everything that grows or lies on a block stays inside the rectangle.

LAYOUT: one square image, a strict grid of 3 columns x 3 rows, one object centred in each cell, all blocks the same size, about 65% of the cell wide, wide empty margins, nothing touching or crossing a cell border.
Row 1: (1) a basin of the lake: the top face is glossy deep turquoise-blue water with light ripples and highlights, framed all round by a thin rim of round brown logs, three round bright green lily pads with a notch floating on it and one big open creamy white water lily with a golden centre; the front face is the side of the logs with dark water below. (2) the same basin with the water nearly covered by six lily pads of different sizes and two closed coral-red lily buds. (3) the same basin with a cute round grey stone frog statue sitting in the middle on one big lily pad, water around it, a few green cattail leaves in a corner.
Row 2: (4) a square woven wicker fish crate of honey-yellow cane with a flat lid, tied crosswise with a thick cream rope. (5) a square crate of teal-green painted planks, a cream fishing net with a few small round cork floats spread over the lid and hanging over the front. (6) a small thing lying flat, seen from above: two little round lily pads side by side, one with a tiny creamy white flower.
Row 3: (7) a neat flat coil of thick beige rope, seen from above. (8) a round red and white fishing float lying on its side, with a short bit of line. (9) a teal-blue dragonfly resting with its four pale clear wings spread, seen from above.
```

## Sa mạc xương rồng (3×3)

```
Create an image: a sheet of DESERT CANYON scenery blocks for the board of a cheerful bomb-dropping party game. Image 1 is the style reference (the heroes and icons of the same game: copy the rendering, not the characters). Image 2 is the finished sheet of another board of this game: use it only as the template: it shows exactly from which angle the blocks are seen, their proportions, their size in the cells and the level of finish. Do not copy its things: no temple stone, no moss, no tiki mask, no bamboo, no banana leaf, no fern, no hibiscus, no mushrooms, no monstera.

THEME: a sunny desert canyon with sandstone rocks and cacti. Flowers are bright yellow; never pink, never purple.

BLOCK SHAPE (cells 1 to 5, most important): a square block seen from straight in front and high above, exactly like the blocks in Image 2: we see ONLY its square top face and, below it, its shorter front face. No left side, no right side, no corner view, no perspective, all vertical edges perfectly vertical. The whole block is a clean upright rectangle, width to height 5 to 7: the top face takes the upper 70%, the front face the lower 30%, darker than the top. Slightly rounded corners. Everything that grows or lies on a block stays inside the rectangle.

LAYOUT: one square image, a strict grid of 3 columns x 3 rows, one object centred in each cell, all blocks the same size, about 65% of the cell wide, wide empty margins, nothing touching or crossing a cell border.
Row 1: (1) a block of warm orange-brown sandstone with wavy darker and lighter layers running across the front face and soft worn rings on the top face, a few chips and cracks. (2) the same sandstone block with a big round ribbed green barrel cactus growing on the middle of its top face, with pale spines and a crown of bright yellow flowers. (3) the same sandstone block with a green saguaro cactus with two upturned arms standing on it, seen in front of the top face, its tip still inside the upper edge of the block.
Row 2: (4) a square crate of sun-bleached grey-beige planks with dark iron straps and rivets around the edges and a crossed iron band on the lid. (5) a square terracotta clay chest with a flat lid, still a clean square block, painted with bold zigzag bands in cream, dark brown and turquoise. (6) a small thing seen from above: one little round baby cactus with short pale spines and one yellow flower.
Row 3: (7) a cute cartoon cow skull with two short curved horns, friendly round eye holes, cream bone, lying flat, seen from above. (8) a little group of five smooth pebbles, orange, beige and grey-brown. (9) a round tumbleweed: a loose light ball of dry straw-brown twigs.
```

## Hổ (3×2)

Image 1 của chín nhân vật bot: hai hàng Lửa và Sao cắt từ `web/assets/heroes.webp`, đặt trên nền kem, để Gemini theo đúng kiểu vẽ, tỉ lệ và sáu tư thế.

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

## Vịt trời (3×2)

Gemini vẽ con này không có viền sẫm như các con khác; `gemini_atlas.py` thêm viền khi cắt (`inked`). Trong ảnh gốc, phần dấu mờ của Gemini nằm trên nền ở góc dưới phải đã được tô lại màu nền.

```
Create an image: the pose sheet of the WILD MALLARD DRAKE, a new hero of a cheerful bomb-dropping party game. Image 1 shows two heroes of the same game, each in the six poses wanted here: match their rendering, chibi proportions, head size, eye style, camera and poses exactly, but do not copy the characters.

THE HERO: a clever, quick-witted, slightly cool wild duck from a lake full of water lilies: a male MALLARD, a grown-up bird and not a fluffy yellow duckling. Head and neck: glossy emerald green with bright jade highlights, clearly lighter and fresher than leaf green. A bright sunny yellow short wide beak. A clear, clean WHITE RING all around the neck. Chest: warm chestnut brown. Belly and sides: pale silver grey. Wings: grey-brown, with one bright cobalt-blue patch edged in white. A short white tail with a little tuft of black feathers curling up. Short orange legs with big flat webbed orange feet. Its two wings work as arms, with rounded feather tips as hands. Big round eyes with large clean WHITES and glossy dark-brown pupils, so that they stand out on the green head, and sharp confident dark brows. Bare head: NO hat. Bare neck: NO scarf, NO collar, nothing that hides the white ring. The only thing it wears is a thin brown leather strap across the chest with one small round wicker fishing basket at the hip. Chibi proportions: a big round head about half of the total height, a small soft body, short limbs. A clear dark outline around the whole bird and around the head. The same face, markings, strap and basket in every pose.

LAYOUT: one landscape image, aspect ratio 3:2, a strict grid of 3 columns x 2 rows, one pose centred in each cell, the hero at exactly the same scale and standing on the same baseline in every cell, about 75% of the cell high, wide empty margins, nothing touching or crossing a cell border.
Row 1: (1) standing, facing the camera, wing tips on the hips, a cool, cheeky one-sided grin. (2) full side view walking to the LEFT, beak on the left, the short tail with its black curl on the right, mid-stride. (3) back view, standing, facing away from us, no face visible: the green back of the head, the white ring, the grey-brown wings, the short tail with its black curl in the middle.
Row 2: (4) trapped: facing the camera, both wings raised beside the head, worried open beak, wide eyes. (5) victory: facing the camera, both wings thrown up high, eyes squeezed shut in a huge open laugh. (6) dizzy: sitting flat on the floor facing the camera, legs forward with the webbed soles towards us, spiral eyes on white, wobbly open beak.

CAMERA: orthographic, looking slightly down from about 30 degrees above eye level in every cell. Not isometric. Mouths and tongues are orange-red, never pink. No motion lines, no stars, no sweat drops: the game draws those.
```

## Chồn đất (3×2)

```
Create an image: the pose sheet of the MEERKAT, a new hero of a cheerful bomb-dropping party game. Image 1 shows two heroes of the same game, each in the six poses wanted here: match their rendering, chibi proportions, head size, eye style, camera and poses exactly, but do not copy the characters.

THE HERO: a cheerful, watchful little meerkat from a sandy desert canyon. Short sand-gold fur, a cream face, belly and muzzle, clear dark-brown patches around the eyes, small round dark ears low on the sides of the head, a small dark-brown nose on a short pointed snout, a thin sandy tail with a dark-brown tip. It wears a brown leather cowboy hat with a curled brim and a cream band, and a short brick-red poncho with a simple zigzag pattern in cream and turquoise along its edge, open enough to show the arms. Chibi proportions: a big round head about half of the total height, a small soft body, short limbs, small rounded paws. Huge glossy dark-brown eyes with big white catchlights. The hat is no wider than one and a half times the head. The same face, hat and poncho in every pose.

LAYOUT: one landscape image, aspect ratio 3:2, a strict grid of 3 columns x 2 rows, one pose centred in each cell, the hero at exactly the same scale and standing on the same baseline in every cell, about 75% of the cell high, wide empty margins, nothing touching or crossing a cell border.
Row 1: (1) standing, facing the camera, paws on the hips, a big friendly grin. (2) full side view walking to the LEFT, head on the left, the thin tail on the right, mid-stride. (3) back view, standing, facing away from us, no face visible, the thin tail hanging down the middle.
Row 2: (4) trapped: facing the camera, both paws raised beside the head, worried open mouth, wide eyes. (5) victory: facing the camera, both arms thrown up high, eyes squeezed shut in a huge open laugh. (6) dizzy: sitting flat on the floor facing the camera, legs forward, spiral eyes, wobbly open mouth, the hat a little askew.

CAMERA: orthographic, looking slightly down from about 30 degrees above eye level in every cell. Not isometric. Mouths and tongues are orange-red, never pink. No motion lines, no stars, no sweat drops: the game draws those.
```

## Phần chung

```
LOOK: polished glossy 3D cartoon in the look of a premium casual mobile game, exactly like Image 1: soft rounded vinyl-toy shapes, smooth clay-like materials, soft gradient shading, a bright key light from the upper left, small glossy highlights, very saturated clean candy colours, a crisp continuous dark-brown outline around every silhouette.

BACKGROUND: perfectly flat solid magenta #FF00FF everywhere, no gradient, no texture, no checkerboard, no ground, no cast shadow, no glow or halo outside the objects. No magenta, pink or purple anywhere on the objects.

No grid lines, no frames, no text, no letters, no numbers, no logos, no watermark. Original design, not based on any existing game, film or brand. Generate the image now, in the highest resolution you can.
```

## Cắt ảnh

`python3 art-direction/cutout/gemini_atlas.py boss bombs jungle lake desert`, rồi `scripts/build-web.sh`. Chín nhân vật bot không cắt từ đây nữa: ảnh Gemini của chúng chỉ là gốc cho `cutout/klein_heroes.py`, và chúng nằm chung `web/assets/heroes.webp` với tám nhân vật chính.
