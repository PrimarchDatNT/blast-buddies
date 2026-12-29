# Engine: mỗi mode một khối luật — kế hoạch làm

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Gom luật của mỗi mode (đối kháng, đánh boss) vào một khối riêng, để thêm mode mới chỉ cần thêm một khối, mà cách chơi, hình và tiếng không đổi.

**Architecture:**
- Sim có trait `Rules`, mỗi mode một impl. `Mode::rules()` trả về impl đó.
- `step`, `new_game`, bot, client và server hỏi `Rules` thay vì so `Mode::Boss`.
- Trạng thái riêng của đánh boss (`wave`, `wave_in`, `lair`) gom vào một struct của mode.
- `render.rs` chia thành module `render/` theo từng phần.
- Lưới an toàn: ván mẫu của sim so từng tick, và ảnh mẫu của client so từng điểm ảnh.

**Tech Stack:** Rust 2024 (crates `bb-sim`, `bb-proto`, `bb-server`, `bb-client` → wasm), serde + postcard, Node + playwright-core cho ảnh mẫu.

**Spec:** `docs/superpowers/specs/2026-12-29-engine-modes-refactor-design.md`

## Global Constraints

- **Cách chơi không đổi:** cùng map, seed, người chơi và input thì từng tick ra y hệt. Ván mẫu (Task 1) phải qua không cần bless lại, ở mọi task.
- **Hình không đổi:** ảnh mẫu (Task 1) phải giống từng điểm ảnh sau mỗi task có đụng client.
- **Sim tất định:** không HashMap/HashSet duyệt theo thứ tự, không thêm float vào luật, không đổi thứ tự gọi `st.rand()`.
- **Kiểm tra bằng tool:** dùng `ck` (build + test + clippy); `ck --workspace` phải sạch, kể cả clippy cho wasm: `cargo clippy -p bb-client --target wasm32-unknown-unknown`.
- **Commit:**
  - Chỉ commit/push khi chủ repo bảo, bằng `gpush -m MSG PATH...`.
  - Mỗi task kết thúc bằng một **mốc**: chạy đủ kiểm tra, báo kết quả, chờ lệnh commit.
- **Gộp `main`:**
  - Làm trên nhánh `refactor/modes` trong worktree riêng.
  - Trước mỗi lần gộp, `git pull --rebase origin main`, chạy lại mọi kiểm tra.
  - Nhắc chủ repo báo DuongVH, vì họ sửa cùng các file này gần như mỗi ngày.
- **Không đụng game thật khi chưa gộp:** server 8081 phục vụ `web/` của thư mục chính. Đổi sim thì phải khởi động lại 8081, đá người đang chơi ra, nên báo trước.

## Review Focus

1. **Bắt đầu thẳng boss** (offline, ô "Vào thẳng boss": dọn quái đầu, boss rơi ngay) vẫn y như cũ. Task 1 có kịch bản `straight`.
2. **Hết ván ở đánh boss khi mọi người hết mạng:** ván phải kết thúc, không ai thắng; nhân vật hiện mặt buồn. Task 2 có test `boss_round_is_lost_when_nobody_is_left`.
3. **Chia đội ở đối kháng:** còn một đội là đội đó thắng, kể cả đội có bot. Task 1 có kịch bản đội.
4. **Chơi online sau khi đổi trạng thái** (Task 3): snapshot vẫn vừa một gói UDP, client đoán trước vẫn khớp server. Kiểm bằng test datagram của `bb-proto` và e2e.
5. **Trang cũ còn mở khi server đã lên bản mới:** định dạng snapshot đổi ở Task 3, trang cũ phải tải lại.
   - Không có test, chỉ là việc vận hành.
   - Ở mốc Task 3 phải báo chủ repo: mọi người tải lại trang.

---

### Task 1: Ván mẫu của sim và ảnh mẫu của client

**Files:**
- Create: `crates/sim/tests/golden.rs`
- Create: `crates/sim/tests/golden/replays.txt` (sinh ra bằng bless)
- Create: `scripts/render-golden.mjs`

**Interfaces:**
- Consumes: `bb_sim::{new_game, step, ai::{think, Brain}, maps::MAPS, PlayerSpec, State}`.
- Produces:
  - `cargo test -p bb-sim --release --test golden`: qua khi mọi ván khớp file mẫu.
  - `GOLDEN_BLESS=1` ghi lại file mẫu. Chỉ dùng ở task này, trên code chưa đổi.
  - `node scripts/render-golden.mjs capture|compare URL DIR`: chụp hoặc so ảnh mẫu.

**Kịch bản ván mẫu:**
- Mọi map trong `maps::MAPS`, mỗi map ba kịch bản:
  - seed 1, 4 người mỗi người một phe;
  - seed 2, 4 người chia 2 đội (`team = i % 2`);
  - seed 3, 4 người, và với map boss thì `st.monsters.clear()` ngay sau `new_game`, như ô "Vào thẳng boss".
- Mọi người là bot `ai::think` với `Brain::new(seed ^ ((i as u64) << 20))`.
- Chạy 4800 tick. Cứ 240 tick ghi một dòng `map scenario tick fingerprint`, và một dòng ở tick cuối.

**Fingerprint:**
- FNV-1a 64 trên bytes postcard của struct `Seen` khai trong test.
- `Seen` mượn các trường sau của `State`: `tick, rng, phase, time_left, tiles, items, flames, flame_shape, flame_foe, bombs, next_bomb, players, monsters, next_monster, raid, raid_in, airdrop, airdrop_in`.
- **Không** gồm `mode, theme, wave, wave_in, lair`. Task 3 sẽ dời ba trường cuối, còn tác dụng của chúng đã hiện qua `monsters`.

- [ ] **Step 1:** Tạo worktree `refactor/modes` từ `origin/main` mới nhất (superpowers:using-git-worktrees).
- [ ] **Step 2:** Viết `golden.rs`:
  - test `replays_match_the_golden_file`: chạy mọi kịch bản; khi có `GOLDEN_BLESS` thì ghi file, không thì so từng dòng và báo dòng lệch đầu tiên (map, kịch bản, tick);
  - test `fingerprint_sees_a_change`: đổi `players[0].x += 1` trên một `State` thì fingerprint phải khác.
- [ ] **Step 3:** Bless: `GOLDEN_BLESS=1 cargo test -p bb-sim --release --test golden`. Rồi chạy lại không có bless, phải PASS trong dưới 60 giây.
- [ ] **Step 4:** Kiểm test có bắt lỗi không.
  - Lệnh: `mutcheck crates/sim/src/raid.rs 'pub const RAID_FIRST: u32 = 40 * TICK_HZ;' 'pub const RAID_FIRST: u32 = 41 * TICK_HZ;' crates/sim/src/lib.rs 'pub const RESPAWN_TICKS: u16 = 180;' 'pub const RESPAWN_TICKS: u16 = 181;' -- cargo test -p bb-sim --release --test golden`
  - Mong đợi: 2/2 caught.
- [ ] **Step 5:** Viết `render-golden.mjs`.
  - Mở trang ở URL, chờ ảnh tải xong.
  - Với mỗi map và mỗi kiểu tia nổ 0–3: `blastBuddies.blastPreview(map, style, 1, 1000, 8)`.
  - Thêm ba bảng `heroSheet`, `monsterSheet` và `planeSheet`, mỗi bảng gọi `(1, 1000)`.
  - Lấy `toDataURL('image/png')` của mỗi canvas.
  - `capture` ghi PNG vào DIR. `compare` giải mã PNG, so từng điểm ảnh với DIR và in tên ảnh lệch; lệch thì exit 1.
- [ ] **Step 6:** Kiểm công cụ ảnh mẫu.
  - Chụp hai lần liên tiếp trên cùng bản build (web copy ở scratchpad, `python3 -m http.server`), so phải khớp.
  - Đổi tạm một màu sàn trong `THEMES` rồi build lại, so phải lệch. Trả màu về.
- [ ] **Step 7: Mốc.** `ck --workspace` sạch. Báo chủ repo; commit `crates/sim/tests scripts/render-golden.mjs` khi được bảo.

### Task 2: Trait `Rules`, mode đối kháng và đánh boss trong sim

**Files:**
- Create: `crates/sim/src/modes/mod.rs`, `crates/sim/src/modes/battle.rs`, `crates/sim/src/modes/boss.rs`
- Modify: `crates/sim/src/lib.rs` (`new_game`, `roll_item_with`, `check_round_end`, `step`)
- Modify: `crates/sim/src/monsters.rs` (`act`)
- Modify: `crates/sim/src/ai.rs` (hai chỗ `st.mode == Mode::Boss`)
- Test: `crates/sim/src/tests.rs`

**Interfaces:**
- Produces, trong `crates/sim/src/modes/mod.rs`:

```rust
pub trait Rules: Sync {
    /// Everyone on one team, against the monsters (no two sides needed).
    fn co_op(&self) -> bool;
    /// Lives each player starts with.
    fn lives(&self) -> u8;
    /// Ticks a round lasts.
    fn round_ticks(&self) -> u32;
    /// Odds of each item from a broken crate.
    fn item_odds(&self) -> &'static [(Item, u32)];
    /// After the board is built and the players placed: the boss mode's first wave.
    fn setup(&self, st: &mut State, built: &maps::Built);
    /// Once a tick, just before the monsters move: waves, the boss landing.
    fn tick(&self, st: &mut State);
    /// The round's end once decided: Some(winning team), or Some(None) for nobody.
    fn outcome(&self, st: &State) -> Option<Option<u8>>;
    /// The offline "straight to the boss" start: no first wave.
    fn straight(&self, _st: &mut State) {}
    /// Whether air raids and gift drops come.
    fn raids(&self) -> bool { true }
    fn airdrops(&self) -> bool { true }
}
impl Mode { pub fn rules(self) -> &'static dyn Rules }
```

**Ánh xạ, phải giữ y hệt hành vi cũ:**
- `co_op`: đánh boss true, đối kháng false.
- `lives`: `BOSS_LIVES` / 1.
- `round_ticks`: `BOSS_ROUND_TICKS` / `ROUND_TICKS`.
- `item_odds`: `&BOSS_ODDS` / `&BATTLE_ODDS`.
- `setup` của boss: `monsters::first_wave`.
- `tick` của boss: bốn dòng đầu của `monsters::act` (sang đợt 2, đếm `wave_in`, thả boss). `monsters::act` bỏ kiểm tra mode, chỉ còn phần di chuyển quái, giữ dòng `if st.monsters.is_empty() { return; }`.
- `outcome`: nhánh boss và nhánh đối kháng của `check_round_end`.
- `straight` của boss: `st.monsters.clear()`.
- `new_game` đặt `team` theo `co_op()`.
- `step` gọi `rules.tick(st)` ngay trước `monsters::act(st)`. `raid::update` và `airdrop::update` chạy khi `raids()` / `airdrops()`.
- `ai`: `boss` thành `co_op()`.

- [ ] **Step 1: Viết test hỏng trong `tests.rs`.**
  - `each_mode_has_its_rules`: các giá trị đúng như ánh xạ trên cho cả hai mode.
  - `boss_round_is_lost_when_nobody_is_left`:
    - map boss đầu tiên, chơi tới `Playing`;
    - mọi người `alive = false, respawn = 0, lives = 0`, rồi `step`;
    - mong đợi `phase == Phase::Over { winner: None, .. }`.
  - `battle_round_goes_to_the_last_team`: hai người khác đội, một người `alive = false, lives = 0`, rồi `step`; mong đợi `winner == Some(team của người còn lại)`.
- [ ] **Step 2:** `ck -p bb-sim`. Mong đợi: FAIL, `rules` chưa có.
- [ ] **Step 3:** Viết `modes/` và chuyển các chỗ ở trên sang hỏi `Rules`. Không đổi thứ tự gọi `st.rand()`.
- [ ] **Step 4:** `ck -p bb-sim`, rồi `cargo test -p bb-sim --release --test golden`. Mong đợi: PASS cả hai, golden không bless lại.
- [ ] **Step 5:** `rg -n 'Mode::(Boss|Battle)' crates/sim/src --glob '!modes/**' --glob '!tests.rs' --glob '!maps.rs'`. Mong đợi: không dòng nào.
- [ ] **Step 6: Mốc.**
  - `ck --workspace` và e2e trên server tạm 8090 (`scripts/e2e.mjs`) đều sạch.
  - Báo và chờ lệnh commit/gộp. Gộp thì kéo `main` trước và khởi động lại 8081.

### Task 3: Trạng thái riêng của đánh boss

**Files:**
- Modify: `crates/sim/src/lib.rs` (`State`), `crates/sim/src/modes/boss.rs`, `crates/sim/src/monsters.rs`
- Modify: `crates/client/src/render.rs` (dòng đọc `st.wave`, `st.wave_in`, `st.lair`: quanh 3166, 3395–3397, 3880)
- Modify: `crates/client/src/sounds.rs` (quanh 192), `crates/client/src/lib.rs` (quanh 500)

**Interfaces:**
- Produces:
  - `pub struct Waves { pub wave: u8, pub wave_in: u16, pub lair: (u8, u8) }`, derive như `State`.
  - Trong `State`, ba trường cũ thay bằng `pub waves: Option<Waves>`: `Some` ở map boss, `None` ở đối kháng.
  - `impl State { pub fn waves(&self) -> Option<&Waves> }`.
- Client đọc qua `st.waves()`. Ví dụ: `st.waves().map_or(0, |w| w.wave_in)`, và JSON debug `"wave"` là `st.waves().map_or(0, |w| w.wave)`.

- [ ] **Step 1:** Viết test hỏng `waves_live_in_boss_rounds_only` trong `tests.rs`: map đối kháng đầu tiên thì `waves()` là `None`; map boss đầu tiên thì `Some` với `wave == 1`.
- [ ] **Step 2:** `ck -p bb-sim`. Mong đợi: FAIL.
- [ ] **Step 3:** Đổi `State`, `new_game` (qua `setup` của boss), `monsters`, client, sounds.
- [ ] **Step 4:** Kiểm hành vi và giao thức.
  - `cargo test -p bb-sim --release --test golden` phải PASS, không bless.
  - `ck --workspace` phải PASS, gồm `bb-proto::a_busy_snapshot_fits_one_datagram`.
- [ ] **Step 5:** Kiểm hình.
  - Chụp ảnh mẫu bằng bản build **trước** task này (nhánh lúc đầu task).
  - Build lại và so: `node scripts/render-golden.mjs compare http://127.0.0.1:PORT/ DIR`. Mong đợi: không ảnh lệch.
- [ ] **Step 6: Mốc.** e2e sạch. Báo chủ repo:
  - định dạng snapshot đã đổi, gộp xong phải khởi động lại 8081 và mọi người tải lại trang;
  - chờ lệnh commit.

### Task 4: Client và server hỏi `Rules`

**Files:**
- Create: `crates/client/src/modes.rs`, chứa chữ hiển thị riêng của mode.
- Modify: `crates/client/src/render.rs`:
  - `draw_raid_warning`/`banner` (quanh 1031) và `draw_boss_status` (3356);
  - `round_ticks` (3404) và ô thua ở `player_pose` (3438);
  - tim mạng trong `draw_hud` (3765);
  - `draw_overlay` (3871, 3890).
- Modify: `crates/client/src/sounds.rs` (182), `crates/client/src/lib.rs` (178, 256, 271, 499)
- Modify: `crates/server/src/hub.rs` (376), `crates/proto/src/lib.rs` (155, test)

**Interfaces:**
- Consumes: `Mode::rules()`, `State::waves()`.
- Produces: `pub struct ModeCopy { pub intro: &'static str, pub win: &'static str }` và `pub fn copy(mode: Mode) -> &'static ModeCopy` trong `modes.rs`.
  - Chữ chép nguyên từ `draw_overlay`: intro "Cùng nhau dọn quái, rồi hạ boss!" / "Sẵn sàng!", và tiêu đề thắng của mỗi mode.
  - Thêm trường nếu `draw_overlay` có chữ khác phụ thuộc mode.

**Thay các chỗ so mode:**
- dời banner, thua khi không ai thắng, âm thanh thắng/thua, cờ `"boss"` trong catalog, giới hạn bot ở `start_offline`, kiểm tra Start ở hub, test proto: thay bằng `co_op()`;
- trạng thái boss, vạch boss đáp: `waves().is_some()`;
- độ dài ván: `rules().round_ticks()`;
- vẽ tim: `rules().lives() > 1`;
- `if boss && straight { st.monsters.clear() }`: thay bằng `if straight { st.mode.rules().straight(&mut st) }`.

- [ ] **Step 1:** Chụp ảnh mẫu bằng bản build trước task.
- [ ] **Step 2:** Viết test hỏng `each_mode_has_its_copy` trong `modes.rs`: chữ của hai mode khác nhau và không rỗng.
- [ ] **Step 3:** Đổi các chỗ trên.
- [ ] **Step 4:** `rg -n 'Mode::(Boss|Battle)' crates/client/src crates/server/src crates/proto/src`. Mong đợi: chỉ còn dòng trong test dùng `maps::first(Mode::…)`.
- [ ] **Step 5:** Kiểm tra đủ:
  - `ck --workspace`, wasm clippy;
  - golden sim;
  - so ảnh mẫu;
  - e2e (gồm "online boss: a boss map hides the team choice").
- [ ] **Step 6: Mốc.** Báo, chờ lệnh commit.

### Task 5: Chia `render.rs` thành `render/`

**Files:**
- Thay `crates/client/src/render.rs` bằng các file:

| File | Chứa |
|---|---|
| `render/mod.rs` | `View`, `Layer`, `Layers`, `begin`, `Obj`, `draw`, `pos`/`pos3`/`feet`/`cell_center`, tests chung |
| `render/fx.rs` | `Death`, `Fx` |
| `render/themes.rs` | `Theme`, `THEMES`, bộ đồ chơi, `base`/`theme`/`theme_kind`/`tile_sheet`/`art`/`floor_things`/`vector_kind` |
| `render/board.rs` | sàn, bóng khối, hàng khối, `draw_board`, sàn đồ chơi, seams, raft, moss, holes, sand, decor, tường, thùng, vỡ thùng |
| `render/items.rs` | ảnh và icon item, badge |
| `render/raid.rs` | cảnh báo, banner, mũi tên, `draw_raid`, `recent_raid`, `split_raid_fire`, `raid_shake` cùng test của chúng |
| `render/blasts.rs` | beams, `BlastStyle`, `Over`, `draw_flame_floor`, slashes, drills, bolts, flashes cùng test của chúng |
| `render/boss.rs` | `draw_warnings`, `draw_boss_moves`, spikes, băng, `land_mark`, `draw_boss_status` |
| `render/players.rs` | dáng, gương, blink, curse, `draw_player`, chết, bóng ma, nhãn tên |
| `render/hud.rs` | `draw_hud`, `draw_overlay`, tim, `round_ticks` |
| `render/sheets.rs` | `draw_idle`, các bảng hero, monster, plane, chân dung |

**Interfaces:**
- Đường dẫn công khai giữ nguyên, vì `lib.rs` gọi `render::draw`, `render::raid_shake`, `render::GAME_W`, …: `mod.rs` re-export bằng `pub use`.
- Trong `render/`, các hàm dùng chéo đổi thành `pub(super)`.

- [ ] **Step 1:** Kéo `main` mới nhất. Nhờ chủ repo báo DuongVH tạm không sửa `render.rs` trong lúc chia.
- [ ] **Step 2:** Chụp ảnh mẫu bằng bản build trước khi chia.
- [ ] **Step 3:** Chia file, chỉ dời code, không sửa thân hàm.
- [ ] **Step 4:** Kiểm tra:
  - `ck --workspace` và wasm clippy: sạch, số test bằng trước;
  - so ảnh mẫu: không ảnh lệch;
  - không file nào trong `render/` dài quá 1200 dòng (`wc -l`).
- [ ] **Step 5: Mốc.**
  - e2e sạch.
  - Gộp càng sớm càng tốt sau khi kéo `main`; DuongVH đang sửa render nên để lâu sẽ đụng nhau.
  - Báo và chờ lệnh commit.

### Sau cùng

- Mỗi mốc được gộp thì:
  - build lại web (`sh scripts/build-web.sh`) và server;
  - báo trước rồi khởi động lại 8081 (`BB_ADDR=0.0.0.0:8081 BB_PASSWORD=choi BB_WEB_DIR=web target/release/bb-server`);
  - chạy smoke trên 8081 (mở trang, chơi offline vài giây, không lỗi trang).
- Hero survival và cưỡi máy bay có thiết kế riêng. Hỏi chủ repo cách chơi trước (superpowers:brainstorming).
