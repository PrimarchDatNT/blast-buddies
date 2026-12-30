# Prompt Gemini (Nano Banana): ảnh trên thẻ nhân vật

Menu chính bày nhân vật thành thẻ bài. Ảnh trên thẻ là `web/assets/cards/<số>.webp` (600×750), số theo thứ tự `HEROES`. Đang dùng bản ghép từ ảnh gốc trong `heroes/` (`hero_cards.py own`); bản Gemini thay từng con một, chưa có thì giữ bản cũ.

1. Mỗi lượt: đính kèm **một** ảnh mẫu `cards/ref-<số>.webp`, dán prompt cùng số, tỉ lệ 5:4, cỡ lớn nhất, Thinking = High.
2. Lưu ảnh ưng nhất thành `cards/gemini-<số>.png` (hoặc webp, jpg).
3. `cvpy art-direction/cutout/hero_cards.py gemini` cắt ra từng thẻ, rồi mở lại trang là thấy.

Con nào lệch thiết kế thì nhắn tiếp trong cùng cuộc chat: `Keep everything, but redraw the <con vật> exactly as in Image 1.`

Ảnh mẫu dựng lại bằng `cvpy art-direction/cutout/hero_cards.py refs`.

## Bảng 1: Ộp, Lửa, Bông, Bíp, Sao, Đào

Đính kèm: `cards/ref-1.webp`

```
Create one image: a sheet of 6 portrait illustrations for the collectible hero cards of a cheerful party game where friends drop cartoon bombs.

Image 1 shows the 6 heroes, in the same grid positions as in your sheet. They are finished characters: keep every one of them exactly as designed, with the same face, eyes, proportions, colours, markings, clothes and accessories, and the same glossy toy-like 3D rendering. Change only the pose, the expression and the scene round them.

LAYOUT: aspect ratio 5:4, a strict grid of 3 columns x 2 rows of equal upright cards. Between the cards and round the outside runs a straight, even, pure white gap, about 2% of the image wide. Square corners. Every card is a full-bleed picture up to that gap: no frame, no border, no name plate.

THE CARDS:
Top left: a chubby lime-green frog in a sunny-yellow raincoat, leaping out of a rain puddle with a huge laugh, arms flung wide, water splashing round its feet, soft rain and lily pads behind. Main colour of the scene: sunny yellow #F6C433.
Top middle: an orange fox with a long knitted red scarf, sprinting straight at us with a daring grin, the scarf streaming behind, sparks and autumn leaves whirling in its wake. Main colour of the scene: warm orange #EC7726.
Top right: a round navy-blue penguin with oversized teal headphones, dancing on an ice floe with one flipper up and eyes half closed in bliss, rings of teal sound waves and an aurora behind. Main colour of the scene: deep indigo #3A4670.
Bottom left: a small pale-blue robot with a dark screen face, two glowing cyan eyes and a springy green antenna, jumping with both fists up, blue electric arcs crackling round it, big soft brass gears behind. Main colour of the scene: steel blue #5F8FD6.
Bottom middle: a lavender cat in a white T-shirt with a big golden star, floating in the night sky, reaching out with a wink to catch a glowing golden star, small stars swirling round it. Main colour of the scene: lavender #B89CF0.
Bottom right: a brown mole in blue denim overalls and a yellow hard hat with a headlamp, bursting up out of the ground with a proud smile, clods of earth flying, the headlamp throwing a bright beam, crystals behind. Main colour of the scene: sky blue #6C9FE8.

COMPOSITION OF EVERY CARD: one hero only, whole and large, filling about 80% of the card's height, its head in the upper half, looking at us. Hands, ears, tail and props stay inside the card with a small margin on every side. It must still read at the size of a thumbnail: a simple, softly blurred scene in one main colour, brightest right behind the hero, clearly lighter or darker than the hero so the outline stands out.

LOOK: polished glossy 3D cartoon of a premium casual mobile game, exactly like Image 1: soft rounded vinyl-toy shapes, smooth clay-like materials, big glossy eyes with white catchlights, rosy cheeks, a bright key light from the upper left, a warm rim light, very saturated clean candy colours. The same style, light and level of detail on all cards, as one set.

No text, no letters, no numbers, no logos, no watermark. Original characters, not based on any existing game, film or brand. Generate the image now, in the highest resolution you can.
```

## Bảng 2: Mochi, Cam, Hổ, Báo, Bò, Gấu

Đính kèm: `cards/ref-2.webp`

```
Create one image: a sheet of 6 portrait illustrations for the collectible hero cards of a cheerful party game where friends drop cartoon bombs.

Image 1 shows the 6 heroes, in the same grid positions as in your sheet. They are finished characters: keep every one of them exactly as designed, with the same face, eyes, proportions, colours, markings, clothes and accessories, and the same glossy toy-like 3D rendering. Change only the pose, the expression and the scene round them.

LAYOUT: aspect ratio 5:4, a strict grid of 3 columns x 2 rows of equal upright cards. Between the cards and round the outside runs a straight, even, pure white gap, about 2% of the image wide. Square corners. Every card is a full-bleed picture up to that gap: no frame, no border, no name plate.

THE CARDS:
Top left: a white bunny whose long ears poke out of a mint-green hoodie, in mid-hop over soft mint-coloured hills, hugging a round black cartoon bomb with a lit fuse as if it were a balloon, giggling. Main colour of the scene: mint green #7FD0AA.
Top middle: a calm tan capybara with a small orange on its head, sitting blissfully in a steaming hot spring with oranges floating round it, half-closed eyes, the calmest smile. Main colour of the scene: warm tan #BF8A4C.
Top right: a tiger in a blue sleeveless denim jacket with a gold chain, in a confident fighter's stance, one fist forward, a one-sided smile, a swirl of orange fire behind. Main colour of the scene: amber orange #FF9D2E.
Bottom left: a leopard in a red headband and a green tank top, launching into a sprint low to the ground with fierce happy eyes, speed lines and jungle leaves flying past. Main colour of the scene: golden yellow #E6B32E.
Bottom middle: a black-and-white cow with a daisy behind her ear, a red neckerchief and a golden bell, kicking a round black cartoon bomb like a football with one leg high, daisies and grass flying. Main colour of the scene: cherry red #E0473A.
Bottom right: a white bear cub in an orange knitted hat and a blue puffer vest, winding up to throw a big snowball, cheeks puffed, snowy pines and falling snow behind. Main colour of the scene: winter blue #3F7FC9.

COMPOSITION OF EVERY CARD: one hero only, whole and large, filling about 80% of the card's height, its head in the upper half, looking at us. Hands, ears, tail and props stay inside the card with a small margin on every side. It must still read at the size of a thumbnail: a simple, softly blurred scene in one main colour, brightest right behind the hero, clearly lighter or darker than the hero so the outline stands out.

LOOK: polished glossy 3D cartoon of a premium casual mobile game, exactly like Image 1: soft rounded vinyl-toy shapes, smooth clay-like materials, big glossy eyes with white catchlights, rosy cheeks, a bright key light from the upper left, a warm rim light, very saturated clean candy colours. The same style, light and level of detail on all cards, as one set.

No text, no letters, no numbers, no logos, no watermark. Original characters, not based on any existing game, film or brand. Generate the image now, in the highest resolution you can.
```

## Bảng 3: Chuột, Rồng, Moóc, Vịt, Chồn

Đính kèm: `cards/ref-3.webp`

```
Create one image: a sheet of 5 portrait illustrations for the collectible hero cards of a cheerful party game where friends drop cartoon bombs.

Image 1 shows the 5 heroes, in the same grid positions as in your sheet. They are finished characters: keep every one of them exactly as designed, with the same face, eyes, proportions, colours, markings, clothes and accessories, and the same glossy toy-like 3D rendering. Change only the pose, the expression and the scene round them.

LAYOUT: aspect ratio 5:4, a strict grid of 3 columns x 2 rows of equal upright cards. Between the cards and round the outside runs a straight, even, pure white gap, about 2% of the image wide. Square corners. Every card is a full-bleed picture up to that gap: no frame, no border, no name plate.

THE CARDS:
Top left: a grey mouse with big pink ears, brass goggles on her forehead, a green work jacket and a tool belt, holding up a wrench in triumph beside a ticking clockwork bomb, bright sparks and brass gears behind. Main colour of the scene: workshop green #4B8A5A.
Top middle: a small orange-red dragon with golden horns and a cream belly, wings spread wide, blowing a playful curl of fire, cheeky fangs showing, a glowing volcano behind. Main colour of the scene: ember red #E84A26.
Top right: a blue walrus in a red double-breasted captain's coat and a white captain's cap, gripping a wooden ship's wheel with a hearty laugh, a big wave curling and foam flying behind. Main colour of the scene: sea grey-blue #7D8EA3.
Bottom left: a green-headed mallard duck with a wicker basket on a strap, taking off over a lotus pond with wings spread and beak open in joy, drops of water and pink lotus petals flying. Main colour of the scene: emerald green #0B9E6A.
Bottom middle: a yellow meerkat in a brown cowboy hat and a red patterned neckerchief, tipping the hat with one paw and twirling a rope lasso with the other, a sly wink, red desert rocks and a low sun behind. Main colour of the scene: saddle brown #8F5630.
Bottom right: leave this cell completely empty, plain pure white.

COMPOSITION OF EVERY CARD: one hero only, whole and large, filling about 80% of the card's height, its head in the upper half, looking at us. Hands, ears, tail and props stay inside the card with a small margin on every side. It must still read at the size of a thumbnail: a simple, softly blurred scene in one main colour, brightest right behind the hero, clearly lighter or darker than the hero so the outline stands out.

LOOK: polished glossy 3D cartoon of a premium casual mobile game, exactly like Image 1: soft rounded vinyl-toy shapes, smooth clay-like materials, big glossy eyes with white catchlights, rosy cheeks, a bright key light from the upper left, a warm rim light, very saturated clean candy colours. The same style, light and level of detail on all cards, as one set.

No text, no letters, no numbers, no logos, no watermark. Original characters, not based on any existing game, film or brand. Generate the image now, in the highest resolution you can.
```
