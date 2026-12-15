# Blast Buddies

Game đặt bom theo lưới, chơi nội bộ team: chơi offline với bot ngay trên trình duyệt, hoặc chơi online qua server. Có hai chế độ: đối kháng, và đánh boss cùng phe. Toàn bộ viết bằng Rust: luật chơi dùng chung cho server (native) và client (WebAssembly).

Tên game, nhân vật (Ộp, Lửa, Bông, Bíp, Sao, Đào, Mochi, Cam), quái vật, boss, bản đồ và hình ảnh đều là bản gốc. Toàn bộ hình được vẽ bằng code (vector phẳng có viền mực, xem mục Đồ hoạ), không dùng file ảnh.

## Chạy

Cần Rust (có target `wasm32-unknown-unknown`) và `wasm-bindgen` CLI bản 0.2.130, khớp với crate `wasm-bindgen` trong `crates/client/Cargo.toml`.

```sh
BB_PASSWORD=matkhau scripts/dev.sh     # build client + chạy server trên LAN, cổng 8080
```

Mở `http://<máy-chạy-server>:8080`. Biến môi trường của server:

| Biến | Mặc định | Ý nghĩa |
| --- | --- | --- |
| `BB_ADDR` | `127.0.0.1:8080` (`dev.sh` đặt `0.0.0.0:8080`) | Địa chỉ lắng nghe |
| `BB_PASSWORD` | trống | Mật khẩu team. Để trống thì ai vào được cổng cũng chơi được |
| `BB_WEB_DIR` | `web` | Thư mục chứa `index.html` và `pkg/` |

Chỉ build client: `scripts/build-web.sh` (thêm `debug` để build nhanh hơn, file lớn hơn).

## Điều khiển

Di chuyển: mũi tên hoặc WASD. Đặt bom: Space hoặc J. Dùng kim thoát bong bóng: Shift hoặc K. Offline: Enter để chơi lại, Esc để về menu.

## Luật chơi

- Bàn 19×13, chạy 60 tick/giây. Bom nổ sau 2,5 giây, tia lửa chặn bởi tường và dừng ở thùng; bom trúng lửa nổ theo dây chuyền.
- Trúng lửa thì bị nhốt trong bong bóng 5,5 giây: đồng đội chạm vào để cứu, đối thủ chạm vào là thua, có kim thì tự thoát. Hết giờ bong bóng vỡ.
- Thùng vỡ có 45% rơi item: thêm bom, tăng tầm lửa, tăng tốc, kim, tầm lửa tối đa.

Đối kháng (Đồng Cỏ Nắng, Hồ Băng, Xưởng Bánh Răng): mỗi người một phe hoặc chia đội. Còn một đội thì đội đó thắng; hết 3 phút 30 là hoà.

Đánh boss (Hang Núi Lửa, Cảng Băng Trôi): mọi người cùng phe, mỗi người 3 mạng, mất mạng thì 3 giây sau hồi sinh ở chỗ xuất phát. Chơi một mình cũng được. Ván dài 5 phút.

- Đợt 1 là quái: Thạch (lang thang), Nấm Gắt (đuổi theo người, biết né bom), Ong (nhanh, đổi hướng lung tung), Bọ Giáp (đỡ được 1 phát, đuổi theo người). Quái chặn đường bởi thùng và bom; đặt bom trước mặt thì nó quay đầu.
- Dọn hết quái thì boss Rùa Hoả Sơn rơi xuống vòng đỏ. Boss to 2×2 ô, húc vỡ thùng, đi qua được bom, máu 10 + 3 × số người. Mỗi vụ nổ trúng boss trừ 1 máu. Chiêu của boss:
  - dậm đất: ô sắp cháy được tô đỏ;
  - phun bom dung nham rơi quanh người chơi;
  - rụt vào mai rồi lướt thẳng tới khi đụng tường, sau đó choáng một lúc;
  - gầm gọi thêm quái khi còn 2/3 và 1/3 máu.

  Còn dưới 1/3 máu thì boss đi nhanh hơn và ra chiêu dày hơn.
- Chạm quái hay boss là bị nhốt bong bóng; quái còn chạm bong bóng sau hơn 1 giây thì bong bóng vỡ. Lửa của boss không làm hại quái. Quái chết có 30% rơi item.
- Hạ boss là thắng. Hết mạng cả đội hoặc hết giờ là thua.

## Cấu trúc

```
crates/sim     luật chơi: tất định, chỉ dùng số nguyên; bản đồ; quái và boss (monsters.rs); bot AI
crates/proto   gói tin client ↔ server (postcard, WebSocket nhị phân)
crates/server  axum: phục vụ web/, /ws, phòng chơi, bot, 60 tick/giây
crates/client  WASM: vòng lặp game, vẽ Canvas, dự đoán phía client
web/           index.html, main.js (menu, sảnh, WebSocket), style.css
web/assets/    font JetBrains Mono (SIL OFL)
art-direction/ prompt và sheet Gemini cũ (ref/), build_atlas.py: bộ sprite pixel trước đây, game không còn dùng
```

## Đồ hoạ

Mọi thứ được vẽ bằng path trên Canvas 2D từ Rust, theo kiểu minh hoạ phẳng: màu phẳng, viền mực đậm, bóng cứng, nền giấy kem có lưới ô. Góc nhìn từ trên xuống hơi nghiêng như các game đặt bom cổ điển: sân là lưới ô vuông, khối, bom và nhân vật đứng lên khỏi sàn và lộ mặt trên lẫn mặt trước. Vì là vector nên nét luôn mịn ở mọi độ phân giải. Code nằm trong `crates/client/src/`:

- `style.rs`: bảng màu, font và các mảnh UI (thẻ, viên thuốc, chấm màu, ngôi sao).
- `heroes.rs`: 8 nhân vật chibi, mỗi con có dáng nhìn trước, nhìn nghiêng thật (lật ngang cho hướng phải) và nhìn sau. Tay chân tách rời và vung theo bước, người co giãn mỗi bước chân, đầu, đuôi, tai, khăn đung đưa trễ nhịp, mắt to có đốm sáng, mỗi bộ phận có mảng tối tạo khối. Vài con có dáng đi riêng: cánh cụt lạch bạch, robot đi cứng, thỏ nảy, chuột lang thong thả và mắt lim dim. Các trạng thái: đứng thở, đi bộ, đặt bom, bị nhốt (mắt tròn, giơ tay, giọt mồ hôi), ăn mừng, choáng, bẹp, hồn ma. Trong console, `document.body.append(blastBuddies.heroSheet())` hiện một bảng mọi nhân vật ở mọi tư thế, tiện soát hình.
- `monsters.rs`: quái và boss cùng phong cách với nhân vật, có dáng đi, nhìn nghiêng, nhìn sau, nháy trắng khi trúng đòn và tan thành khói khi chết. Boss là con rùa cõng núi lửa đang bốc khói, có tư thế riêng cho từng chiêu: gồng dậm, núi lửa phun, rụt mai xoay, gầm, choáng, rơi xuống. `document.body.append(blastBuddies.monsterSheet())` hiện bảng mọi quái ở mọi tư thế.
- `render.rs`: sân 19×13 ô (mỗi ô 48 px) đặt trên bệ. Có 4 theme:
  - đồng cỏ: bụi cây và thùng gỗ;
  - băng: khối băng và hộp quà;
  - xưởng: tủ máy và thùng các-tông;
  - núi lửa: đá bazan có vết nứt dung nham và thùng quặng.

  Ngoài ra còn bom, lửa (vệt trên sàn + ngọn lửa đứng), item, bong bóng và HUD. Chế độ đánh boss có thêm thanh máu boss, số quái còn lại, tim mạng sống, đồng hồ hồi sinh, ô cảnh báo chiêu boss và bom dung nham rơi từ trên xuống.

Mỗi khung hình vẽ các vật đứng theo từng hàng, từ hàng trên cùng xuống. Phần không đổi trong ván (nền, bệ, hoa văn sàn) chỉ vẽ một lần ra canvas phụ.

Giao diện (menu, HUD, nhãn tên) theo kiểu giấy và mực, font JetBrains Mono (giấy phép SIL OFL, kèm trong `web/assets/fonts/`).

Mạng: server giữ trạng thái chuẩn và gửi toàn bộ trạng thái 30 lần/giây kèm `ack` (số thứ tự input cuối đã áp dụng). Client chạy trước server bằng chính bản mô phỏng đó: áp input của mình ngay, khi có snapshot thì lấy trạng thái server làm gốc và chạy lại các input chưa được `ack`. Người chơi khác được đoán bằng input cuối cùng của họ. Sai lệch nhỏ được làm mượt khi vẽ.

## Kiểm thử

```sh
cargo test --workspace --exclude bb-client
# Thử trên trình duyệt (cần server đang chạy và playwright-core):
BB_ADDR=127.0.0.1:8090 BB_PASSWORD=test target/release/bb-server &
PLAYWRIGHT=/đường/dẫn/playwright-core node scripts/e2e.mjs http://127.0.0.1:8090 test
```
