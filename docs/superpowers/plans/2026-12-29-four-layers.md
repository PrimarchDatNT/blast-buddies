# Mô hình 4 tầng — kế hoạch làm

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Engine có bốn tầng (hầm, mặt đất, tầng 2, trời), với luật, bot, cách vẽ và map theo tầng, mà các map hiện có chơi và trông y như cũ.

**Architecture:**
- **Mảng theo ô:** các mảng của `State` dài `LAYERS * CELLS`, mặt đất ở chỗ 0, nên code cũ đọc mặt đất vẫn đúng.
- **Vật:** `Player` và `Bomb` có `layer`.
- **Chuyển tầng:** qua ô `Stairs` và `Hole`.
- **Bot:** tìm đường trên đồ thị ô có tầng.
- **Client:** vẽ mỗi tầng khác mặt đất bằng một "view" của trạng thái, dời theo độ cao của tầng.

**Tech Stack:** Rust 2024 (bb-sim, bb-proto, bb-server, bb-client → wasm, Canvas 2D), serde + postcard, Node + playwright-core.

**Spec:** `docs/superpowers/specs/2026-12-29-four-layers-design.md`

## Global Constraints

- **Map cũ không đổi:** sau Task 1, các dòng ván mẫu của 21 map cũ không đổi qua mọi task (không bless lại). Map mới chỉ được *thêm* dòng.
- **Hình không đổi:** sau Task 1, ảnh mẫu của 21 map cũ giống từng điểm ảnh qua mọi task.
- **Sim tất định:** không HashMap duyệt, không float trong luật, không đổi thứ tự `st.rand()` ở map cũ.
- **Không chạy `cargo fmt`.** `ck --workspace` và wasm clippy không thêm cảnh báo; ba cảnh báo có sẵn trên `main` được giữ nguyên.
- **Gói mạng:** snapshot lớn nhất của mọi map (test `a_busy_snapshot_fits_one_datagram`) dưới 1100 byte.
- **Giao thức:** `PROTOCOL` lên 18 một lần cho cả nhánh. Hash trong `the_state_on_the_wire_belongs_to_this_protocol` cập nhật ở task nào đổi định dạng.
- **Làm việc:** trên nhánh `layers` trong worktree `~/Documents/boom-game-worktrees/layers`.
  - Commit cục bộ bằng `gpush --local`.
  - Không push, không gộp `main`, không khởi động lại 8081 khi chủ repo chưa bảo.

## Review Focus

1. **Đứng yên trên ô cầu thang hay hố thì không đổi tầng qua lại;** chỉ bước *vào* ô mới đổi. Test `standing_on_the_stairs_keeps_the_layer` (Task 4).
2. **Lửa không leo cầu thang hay xuống hố:** lửa ở tầng nào chỉ trúng tầng đó. Test `fire_does_not_climb_the_stairs` (Task 4).
3. **Người chết ở tầng 2:** đồ rơi ra nằm ở tầng 2; hồi sinh (đánh boss) thì về mặt đất. Test `a_hero_upstairs_drops_items_upstairs_and_comes_back_on_the_ground` (Task 3).
4. **Bom đá hay ném ở tầng 2 không rơi qua khoảng trống:** đá thì dừng ở mép sàn; ném thì không đáp vào chỗ trống. Test `a_kicked_bomb_stops_at_the_edge_of_the_upper_floor` (Task 3).
5. **Lửa dội bom và quái chỉ ở mặt đất:** người ở tầng 2 hay dưới hầm không trúng. Test `raid_fire_spares_heroes_upstairs` (Task 3).

---

### Task 1: Ván mẫu theo hàm chiếu, ảnh mẫu mốc

**Files:**
- Modify: `crates/sim/tests/golden.rs`, `crates/sim/tests/golden/replays.txt`

**Interfaces:**
- Produces: `fn fingerprint(st: &State) -> u64`, hash qua struct `Seen`. Trong đó:
  - `players`: `Vec<PlayerSeen>`, liệt kê **từng trường hiện có của `Player`** theo thứ tự khai;
  - `bombs`: `Vec<BombSeen>`, từng trường của `Bomb`;
  - `monsters`: `Vec<MonsterSeen>`, từng trường của `Monster`;
  - các mảng ô: chỉ phần `[..CELLS]`;
  - thêm trường `layered: Vec<u8>`, rỗng ở task này. Task 2 đổ vào: tầng của vật nào khác mặt đất, các ô tầng khác.

- [ ] **Step 1:** Tạo worktree `layers` từ `origin/main` mới nhất. Chép thiết kế và kế hoạch vào, commit cục bộ.
- [ ] **Step 2:** Viết test `adding_a_field_to_a_hero_leaves_the_fingerprint`.
  - Kiểm `fingerprint` chỉ đọc các trường đã liệt kê, bằng cách so hai `State` chỉ khác ở `levels`.
  - `levels` chưa có ở task này, nên dùng `airdrop_in`: hai trạng thái khác `airdrop_in` phải khác hash (vẫn được đếm), còn khác `theme` phải cùng hash.
- [ ] **Step 3:** Đổi `Seen` sang hàm chiếu.
  - Chạy `cargo test -p bb-sim --release --test golden`. Mong đợi: FAIL ở `replays_match_the_golden_file`, vì hash đổi do đổi cách chiếu.
  - Bless (`GOLDEN_BLESS=1`) trên code chưa đổi, rồi chạy lại. Mong đợi: PASS 4/4.
- [ ] **Step 4:** Build web của nhánh vào workspace và phục vụ ở cổng 8096. Chụp ảnh mốc: `node scripts/render-golden.mjs capture http://127.0.0.1:8096/ $WS/golden-a`.
- [ ] **Step 5: Mốc.** `ck --workspace` sạch. Commit cục bộ.

### Task 2: Kiểu tầng và mảng theo ô xếp chồng (chưa đổi cách chơi)

**Files:**
- Create: `crates/sim/src/layers.rs`
- Modify:
  - `crates/sim/src/lib.rs`: `Tile`, `Player`, `Bomb`, `State`, `new_game`, vòng đếm lửa trong `step`, `State::bomb_at`;
  - các chỗ gọi `bomb_at` trong `ai.rs`, `monsters.rs` và client;
  - `crates/proto/src/lib.rs`: `PROTOCOL` 18 và hash.
- Test: `crates/sim/src/tests.rs`

**Interfaces:**
- Produces (`layers.rs`, re-export ở `lib.rs`):

```rust
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layer { #[default] Ground, Under, Upper, Sky }
pub const LAYERS: usize = 4;
impl Layer {
    pub const ALL: [Layer; 4];             // in drawing order: Under, Ground, Upper, Sky
    pub fn slot(self) -> usize;            // storage: Ground 0, Under 1, Upper 2, Sky 3
    pub fn bit(self) -> u8;                // 1 << slot
    pub fn of(c: usize) -> Layer;          // the layer of a layered cell index
}
pub fn lidx(layer: Layer, tx: i32, ty: i32) -> usize;   // slot * CELLS + idx(tx, ty)
```

- Thêm vào các kiểu có sẵn:
  - `Tile` thêm `Void`, `Stairs` và `Hole`, đặt **sau** `Crate`;
  - `Player.layer: Layer` và `Bomb.layer: Layer`;
  - `State.levels: u8`, map cũ là `Layer::Ground.bit()`;
  - `tiles`, `items`, `flames`, `flame_shape`, `flame_foe` dài `LAYERS * CELLS`.
- Thêm hàm:
  - `State::tile_at(&self, layer: Layer, tx: i32, ty: i32) -> Tile`: ngoài sân là `Wall`;
  - `State::bomb_at(&self, layer: Layer, tx: i32, ty: i32) -> Option<usize>`, thay hàm cũ.
- `Seen` của ván mẫu đổ vào `layered`:
  - với mỗi vật có `layer != Ground`: `(chỉ số vật, slot)`;
  - với các mảng tầng khác: mọi ô khác giá trị mặc định.

- [ ] **Step 1:** Viết test hỏng `a_new_game_has_four_layers_and_uses_only_the_ground`.
  - Với một map cũ: `tiles.len() == LAYERS * CELLS`.
  - Mọi người `layer == Ground`.
  - `levels == Layer::Ground.bit()`.
  - Ô tầng khác toàn `Floor`, không có lửa hay item.
- [ ] **Step 2:** `ck -p bb-sim`. Mong đợi: FAIL, vì `LAYERS` chưa có.
- [ ] **Step 3:** Viết `layers.rs` và đổi các kiểu.
  - Vòng đếm lửa chạy trên `LAYERS * CELLS`.
  - `PROTOCOL` lên 18; hash mới theo thông báo của test.
- [ ] **Step 4:** Kiểm tra:
  - `ck --workspace`: PASS;
  - `cargo test -p bb-sim --release --test golden`: PASS, không bless;
  - so ảnh mẫu: khớp `golden-a`;
  - `cargo test -p bb-proto --release a_busy_snapshot -- --nocapture`: in dưới 1100 byte. Ghi con số vào sổ.
- [ ] **Step 5: Mốc.** Commit cục bộ.

### Task 3: Luật theo tầng

**Files:**
- Modify: `crates/sim/src/lib.rs`, `crates/sim/src/monsters.rs`, `crates/sim/src/raid.rs`, `crates/sim/src/airdrop.rs`
- Test: `crates/sim/src/tests.rs`

**Interfaces:**
- Consumes: `Layer`, `lidx`, `tile_at`, `bomb_at` (Task 2).
- Produces: hành vi theo tầng.
  - **Đi lại:** `solid_for` đọc `tile_at(players[pid].layer, …)`, và chỉ bom cùng tầng mới chặn. Ô đi được là `Floor`, `Stairs`, `Hole`.
  - **Bom:** `place_bomb` gán `layer` của người đặt. Đá, lăn, ném dùng `bomb.layer`. Ô đích phải đi được ở tầng đó, nên `Void` chặn như tường.
  - **Lửa:** `explode_bombs` và `ignite` dùng chỉ số có tầng. `Wall` và `Void` chặn lửa. Thùng vỡ ra item ở cùng tầng; bom cùng tầng cùng ô thì nổ dây chuyền.
  - **Người:** `resolve_players` xét lửa ở `lidx(p.layer, …)`. `update_player` nhặt item ở tầng của mình. `scatter` rải đồ ở tầng của người chết. `revive` đặt `layer = Ground`.
  - **Quái, dội bom, thả quà:** quái chỉ chạm và chỉ nhắm người ở mặt đất. Lửa dội bom và quà chỉ ở mặt đất (giữ `idx`).

- [ ] **Step 1: Viết test hỏng.** Dùng helper `layered_board(players: &[(i32, i32, u8, Layer)]) -> State`: sân mở, `levels` gồm cả bốn tầng, tầng 2 toàn `Floor`.
  - `heroes_on_other_layers_pass_through_each_other`: hai người cùng ô, khác tầng, đi xuyên nhau được.
  - `a_blast_hurts_only_its_own_layer`: bom ở mặt đất nổ, người đứng cùng ô ở tầng 2 vẫn sống.
  - `a_bomb_blocks_only_its_own_layer`.
  - `items_lie_on_their_layer`: item ở tầng 2, người mặt đất đứng cùng ô không nhặt được, người tầng 2 thì nhặt được.
  - `void_stops_feet_and_fire`: tầng 2 có ô `Void`, người không bước vào được, lửa dừng ở đó.
  - `a_kicked_bomb_stops_at_the_edge_of_the_upper_floor` (Review Focus 4).
  - `a_hero_upstairs_drops_items_upstairs_and_comes_back_on_the_ground` (Review Focus 3): map boss, người ở tầng 2 có `bombs = 3`, trúng lửa và hết lượt hồi; đồ rơi nằm ở tầng 2, hồi sinh có `layer == Ground`.
  - `raid_fire_spares_heroes_upstairs` (Review Focus 5).
  - `monsters_hunt_only_on_the_ground`: quái không chạm người ở tầng 2 đứng cùng ô.
- [ ] **Step 2:** `ck -p bb-sim`. Mong đợi: các test trên FAIL.
- [ ] **Step 3:** Đổi luật như phần Produces.
- [ ] **Step 4:** `ck --workspace` PASS. Ván mẫu và ảnh mẫu khớp.
- [ ] **Step 5: Mốc.** Commit cục bộ.

### Task 4: Chuyển tầng, file map nhiều tầng, map thử

**Files:**
- Modify: `crates/sim/build.rs` (tên tầng trong header, các mục `[under]`/`[upper]`, ký tự mới, kiểm tra)
- Modify: `crates/sim/src/maps.rs` (`MapDef` thêm `levels: u8`, `under: Option<[&str; H]>`, `upper: Option<[&str; H]>`; `Built` thêm `under`, `upper`; `build` điền ô)
- Modify: `crates/sim/src/lib.rs` (`new_game` chép các tầng; `update_player` chuyển tầng)
- Create: `maps/22-thap-bon-tang.txt`, battle, theme `meadow`, `layers: under upper sky`
- Create: `web/assets/bg/22-thap-bon-tang.webp`, chép từ ảnh nền của `01-dong-co-nang`
- Test: `crates/sim/src/tests.rs`, `crates/sim/src/maps.rs`

**Interfaces:**
- **Ký tự map** như thiết kế:
  - mặt đất thêm `H` (Stairs) và `O` (Hole);
  - hầm: `#` Wall, `_` Floor, `O` Hole, `X` Crate;
  - tầng 2: khoảng trắng Void, `=` Floor, `#` Wall, `X` Crate, `.` Floor có thể thành thùng theo `crates`, `H` Stairs.
- **Header** có thể có dòng `layers: under upper sky`; thiếu thì chỉ có mặt đất.
- **Kiểm tra của `build.rs`:** mỗi `H` của mặt đất có `H` ở tầng 2 cùng ô và ngược lại; tương tự `O` giữa mặt đất và hầm. Mỗi ô `H`/`O` có ít nhất một ô kề đi được ở mỗi bên.
- **Chuyển tầng:** trong `update_player`, khi ô của người đổi trong tick này và ô mới ở tầng hiện tại là `Stairs` hoặc `Hole`, thì `layer` chuyển sang tầng bên kia:
  - `Stairs`: Ground ↔ Upper;
  - `Hole`: Ground ↔ Under.

- [ ] **Step 1: Viết test hỏng.**
  - `walking_onto_the_stairs_goes_up_and_back_down`: lên, đi tiếp trên tầng 2, quay lại ô cầu thang thì xuống.
  - `walking_into_a_hole_goes_under`.
  - `standing_on_the_stairs_keeps_the_layer` (Review Focus 1): đứng yên 120 tick thì `layer` không đổi.
  - `fire_does_not_climb_the_stairs` (Review Focus 2): bom nổ cạnh ô cầu thang ở mặt đất, người tầng 2 đứng trên ô cầu thang không trúng.
  - Trong `maps.rs`: `layered_maps_have_their_floors` (map thử có `levels` gồm Under, Upper, Sky; có ít nhất 2 `H` và 2 `O`) và `every_stair_and_hole_leads_somewhere`.
- [ ] **Step 2:** `ck -p bb-sim`. Mong đợi: FAIL.
- [ ] **Step 3:** Viết parser, kiểm tra, chuyển tầng và map thử. Map thử 4 chỗ xuất phát ở mặt đất, cân đối hai bên.
- [ ] **Step 4:** `ck --workspace` PASS.
  - Chạy ván mẫu: `replays_match` FAIL chỉ vì có thêm map (số dòng khác).
  - Bless, rồi `git diff --stat` file mẫu. Mong đợi: chỉ dòng thêm của map 21; mọi dòng cũ giữ nguyên. Kiểm bằng `git diff -U0 | grep '^-[0-9]'`, mong đợi rỗng.
- [ ] **Step 5: Mốc.** Commit cục bộ.

### Task 5: Bot qua các tầng

**Files:**
- Modify: `crates/sim/src/ai.rs`
- Test: `crates/sim/src/tests.rs`

**Interfaces:**
- **Chỉ số ô của bot thành chỉ số có tầng:**
  - `pub fn danger_map(st: &State, extra: Option<(Layer, i32, i32, u8)>) -> Vec<u16>`, dài `LAYERS * CELLS`;
  - `pub fn blast_cells(st: &State, layer: Layer, bx: i32, by: i32, range: u8, bomb_cells: &[bool]) -> Vec<usize>`.
- **`search`:** duyệt các nút `(tầng, ô)`. Bước từ một ô theo hướng `d` đi tới ô kề ở cùng tầng; nếu ô đó là `Stairs`/`Hole` thì nút đích là ô ấy ở tầng bên kia. Hướng trả về vẫn là `Dir` của bước đầu.
- **Đích và mối nguy:** kẻ thù, thùng, item ở mọi tầng đều là đích. Quái và mối nguy của quái chỉ tính ở mặt đất.

- [ ] **Step 1: Viết test hỏng.**
  - `a_bot_climbs_to_its_enemy_upstairs`: trên map thử, bot ở mặt đất và kẻ thù đứng yên ở tầng 2; trong 900 tick bot phải từng ở tầng 2.
  - `a_bot_runs_from_a_blast_on_its_layer`: bot ở tầng 2 đứng cạnh bom sắp nổ ở tầng 2 thì thoát được; bom ở mặt đất bên dưới thì bot không cần chạy.
  - `bots_fight_on_the_four_layer_map`: 4 bot chơi map thử tới hết ván.
    - Ván kết thúc trước 15000 tick hoặc hết giờ có người thắng.
    - Không bot nào đứng yên quá 600 tick liền khi còn sống.
- [ ] **Step 2:** `ck -p bb-sim`. Mong đợi: FAIL.
- [ ] **Step 3:** Đổi `ai.rs` như phần Interfaces.
- [ ] **Step 4:** `ck --workspace` PASS.
  - Ván mẫu: 21 map cũ khớp. Dòng của map thử đổi do bot đổi: bless, và kiểm không dòng cũ nào đổi như ở Task 4.
- [ ] **Step 5: Mốc.** Commit cục bộ.

### Task 6: Vẽ các tầng

**Files:**
- Create: `crates/client/src/render/layers.rs`
- Modify:
  - `crates/client/src/render/mod.rs` (`draw` gọi vẽ tầng; vật ở mặt đất lọc theo tầng);
  - `crates/client/src/render/blasts.rs`, `bursts.rs`, `players.rs`, nếu cần dời độ cao;
  - `crates/client/src/lib.rs` (`blast_preview` cho map thử: thêm một vụ nổ ở tầng 2).

**Interfaces:**
- Consumes: `Layer`, `LAYERS`, `State::levels`.
- Produces trong `render/layers.rs`:
  - `pub(super) fn layer_view(st: &State, layer: Layer) -> State`: chép mảng của `layer` vào chỗ mặt đất; người và bom khác tầng thì không hiện; quái chỉ có ở view mặt đất.
  - `pub(super) const UPPER_Z: f64 = 34.0`: độ nâng của tầng 2, tính bằng px.
  - `pub(super) fn draw_upper(ctx, layers, v, fx, zoom)`: vẽ mặt sàn tầng 2 ở các ô khác `Void`, cùng bóng đổ xuống đất. Tường, thùng, vật, lửa và item của tầng 2 vẽ qua `layer_view`, dời lên `UPPER_Z`. Chỗ có nhân vật mặt đất đứng dưới thì vẽ mờ (alpha 0.45).
  - `pub(super) fn draw_under(ctx, layers, v, fx, zoom)`: chỉ khi nhân vật của người xem đang ở `Under`. Phủ tối mặt đất (`rgba(10,8,20,0.6)`), rồi vẽ đường hầm, đá, vật và lửa của tầng hầm qua `layer_view`.
  - `pub(super) fn draw_sky(ctx, v)`: khi map có `Sky`, vẽ 5–7 đám mây trôi theo thời gian, có bóng mờ trên mặt đất. Vẽ rẻ: vài hình elip, không dùng blur.

- [ ] **Step 1:** Ảnh mốc `golden-a` (từ Task 1) vẫn khớp bản build đầu task.
- [ ] **Step 2:** Viết vẽ tầng. `render-golden.mjs` tự có thêm ảnh của map 21: chụp vào `golden-b`, rồi xem bằng mắt cả 4 kiểu tia nổ.
- [ ] **Step 3:** Kiểm tra:
  - so ảnh mẫu với `golden-a`: chỉ khác `map21-*` (ảnh mới), 87 ảnh cũ khớp;
  - chụp trong game map thử: mặt đất, tầng 2, nhân vật ở cả hai tầng; thêm một ảnh khi nhân vật của người xem ở dưới hầm;
  - đo khung hình trên map thử, phải ngang với map thường (±3 fps).
- [ ] **Step 4:** `ck --workspace` và wasm clippy sạch. e2e trên server tạm 8090 qua.
- [ ] **Step 5: Mốc.** Commit cục bộ.

### Task 7: Mạng, tài liệu, chốt nhánh

**Files:**
- Modify: `crates/proto/src/lib.rs` (hash nếu đổi), `README.md` (mục bản đồ và file map: tầng, ký tự, map Tháp Bốn Tầng)

- [ ] **Step 1:** `cargo test -p bb-proto --release a_busy_snapshot -- --nocapture`. Mong đợi: dưới 1100 byte, gồm cả map thử. Nếu vượt: ruling trong sổ, nén mảng tầng không dùng trước khi tiếp tục.
- [ ] **Step 2:** Cập nhật README. Chạy `ck --workspace`, ván mẫu, ảnh mẫu và e2e lần cuối.
- [ ] **Step 3: Mốc.** Commit cục bộ. Báo chủ repo; chờ lệnh gộp, push và khởi động lại 8081.
