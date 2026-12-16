# Blast Buddies

Game đặt bom theo lưới, chơi nội bộ team: chơi offline với bot ngay trên trình duyệt, hoặc chơi online qua server. Có hai chế độ: đối kháng, và đánh boss cùng phe. Toàn bộ viết bằng Rust: luật chơi dùng chung cho server (native) và client (WebAssembly).

Tên game, nhân vật (Ộp, Lửa, Bông, Bíp, Sao, Đào, Mochi, Cam), quái vật, boss, bản đồ và hình ảnh đều là bản gốc. Nhân vật dùng ảnh vẽ bằng Gemini theo kiểu 3D hoạt hình (`web/assets/heroes.webp`), icon vật phẩm là ảnh 3D cùng kiểu tạo trên máy (`web/assets/items.webp`); mọi thứ khác được vẽ bằng code (vector phẳng có viền mực, xem mục Đồ hoạ).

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

Di chuyển: mũi tên hoặc WASD. Đặt bom: Space hoặc J (có găng thì bấm lần nữa để ném). Dùng kim thoát bong bóng, hoặc kích nổ bom khi có bom kích nổ: Shift hoặc K. Offline: Enter để chơi lại, Esc để về menu.

## Luật chơi

- Bàn 23×15, chạy 60 tick/giây. Bom nổ sau 2,5 giây, tia lửa chặn bởi tường và dừng ở thùng; bom trúng lửa nổ theo dây chuyền.
- Trúng lửa thì bị nhốt trong bong bóng 5,5 giây: đồng đội chạm vào để cứu, đối thủ chạm vào là thua, có kim thì tự thoát. Hết giờ bong bóng vỡ.
- Thùng vỡ có 45% rơi item: thêm bom, tăng tầm lửa, tăng tốc, kim, tầm lửa tối đa, giày đá bom, khiên, găng ném bom, bom kích nổ.
- Có giày thì đi thẳng vào quả bom là đá nó lăn đi (khoảng 8 ô/giây). Bom lăn tới khi gặp tường, thùng, bom khác, người chơi hay quái thì dừng ở ô trước đó; lăn vào lửa thì nổ ngay. Không đá được quả bom mình đang đứng lên.
- Khiên: đỡ một lần trúng lửa hoặc chạm quái thay cho bong bóng, rồi được 1,5 giây không bị gì để chạy ra; nhân vật có khiên có vòng sáng xanh quanh người.
- Găng: bấm đặt bom lần nữa khi đứng trên quả bom thì ném nó đi theo hướng đang nhìn, bay qua tường, thùng, người, rơi xuống ô trống đầu tiên cách từ 3 ô trở đi; hết bom để đặt thì ném quả ngay trước mặt. Bom trên không không chặn ai và ngòi tạm dừng.
- Bom kích nổ: bom đặt sau khi nhặt có ăng-ten đèn đỏ, bấm Shift/K (khi không bị nhốt) là nổ hết cùng lúc; không bấm thì tự nổ sau 10 giây. Bot cũng biết kích nổ khi vụ nổ không trúng mình hay đồng đội.
- Trên HUD, các món giày, khiên, găng, bom kích nổ đang có hiện thành icon nhỏ cạnh tên.
- Máy bay dội bom: ván bắt đầu được 40 giây thì có đợt đầu, sau đó cứ 30–45 giây một đợt (cả hai chế độ). Máy bay nhắm vào hàng hoặc cột của một người chơi bất kỳ: các ô sắp trúng bom hiện đỏ kèm dòng "Máy bay dội bom!" trong 2,5 giây, rồi máy bay bay ngang qua (mỗi ô 4 tick), thả bom dọc đường bay. Cả hàng hoặc cột cháy, cứ cách một ô lại cháy thêm hai ô hai bên. Lửa này xuyên tường (tường không vỡ), phá thùng và làm nổ bom nằm trên đường; quái cũng bị trúng. Bot biết tránh các ô sắp cháy.

Đối kháng (Đồng Cỏ Nắng, Hồ Băng, Xưởng Bánh Răng): mỗi người một phe hoặc chia đội. Còn một đội thì đội đó thắng; hết 4 phút là hoà.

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
art-direction/ PROMPTS-3D.md: prompt Gemini cho nhân vật, quái, boss kiểu 3D; cutout/: tạo trạng thái bằng mô hình trên máy và cắt ảnh nhân vật thành sprite; heroes/: ảnh trạng thái đã chọn; PROMPTS.md, ref/, build_atlas.py: bộ pixel cũ, game không còn dùng
```

## Đồ hoạ

Mọi thứ được vẽ bằng path trên Canvas 2D từ Rust, theo kiểu minh hoạ phẳng: màu phẳng, viền mực đậm, bóng cứng, nền giấy kem có lưới ô. Góc nhìn từ trên xuống hơi nghiêng như các game đặt bom cổ điển: sân là lưới ô vuông, khối, bom và nhân vật đứng lên khỏi sàn và lộ mặt trên lẫn mặt trước. Vì là vector nên nét luôn mịn ở mọi độ phân giải. Code nằm trong `crates/client/src/`:

- `style.rs`: bảng màu, font và các mảnh UI (thẻ, viên thuốc, chấm màu, ngôi sao).
- `heroes.rs`: 8 nhân vật chibi, mỗi con có dáng nhìn trước, nhìn nghiêng thật (lật ngang cho hướng phải) và nhìn sau. Tay chân tách rời và vung theo bước, người co giãn mỗi bước chân, đầu, đuôi, tai, khăn đung đưa trễ nhịp, mắt to có đốm sáng, mỗi bộ phận có mảng tối tạo khối. Vài con có dáng đi riêng: cánh cụt lạch bạch, robot đi cứng, thỏ nảy, chuột lang thong thả và mắt lim dim. Các trạng thái: đứng thở, đi bộ, đặt bom, bị nhốt (mắt tròn, giơ tay, giọt mồ hôi), ăn mừng, choáng, bẹp, hồn ma. Trong console, `document.body.append(blastBuddies.heroSheet())` hiện một bảng mọi nhân vật ở mọi tư thế, tiện soát hình.
- Ảnh nhân vật: khi trang nạp được `web/assets/heroes.webp`, nhân vật được vẽ từ ảnh thay cho bản vector (bản vector vẫn là dự phòng). Mỗi con có 6 ảnh: nhìn trước, nghiêng (quay trái, lật ngang khi đi sang phải), quay lưng, bị nhốt, ăn mừng, choáng; đi bộ được diễn bằng nhún, co giãn và lắc lư. Vị trí từng ảnh trong sheet nằm ở `hero_art.rs`, do script sinh ra. Ảnh nhìn trước lấy từ ảnh 4×2 vẽ bằng Gemini (bước 0 của `art-direction/PROMPTS-3D.md`, thứ tự Ộp, Lửa, Bông, Bíp / Sao, Đào, Mochi, Cam); 5 trạng thái còn lại tạo ngay trên máy bằng FLUX.2 Klein 4B (bản 8-bit ở `~/models/flux2-klein-4b-q8`), sửa từ ảnh nhìn trước, khoảng 1 phút một ảnh; ảnh đã chọn nằm ở `art-direction/heroes/`. Làm lại: `cvpy art-direction/cutout/hero_atlas.py refs ẢNH.png` (ảnh tham khảo), `~/.local/share/uv/tools/mflux/bin/python art-direction/cutout/gen_states.py` (tạo ảnh vào `art-direction/build/gen/out/`), chép ảnh ưng ý thành `art-direction/heroes/<số>_<trạng thái>.png`, rồi `cvpy art-direction/cutout/hero_atlas.py build ẢNH.png` và `scripts/build-web.sh`. Script dùng Vision của macOS để tách nhân vật và tự xoá nền caro mà Gemini vẽ thay cho nền trong suốt.
- Icon vật phẩm: khi trang nạp được `web/assets/items.webp`, huy hiệu vật phẩm trên sân và các chỉ số trên HUD dùng ảnh này thay cho icon vector (bom có dấu cộng, cầu vồng, tia sét, kim chỉ, cầu vồng có sao, giày, khiên bong bóng, găng, nút kích nổ). Ảnh tạo bằng FLUX.2 Klein 4B từ chữ: `~/.local/share/uv/tools/mflux/bin/python art-direction/cutout/gen_items.py` (3 ảnh mỗi loại vào `art-direction/build/gen/items/`), chép ảnh ưng ý thành `art-direction/items/<bomb|range|speed|needle|max|kick|shield|glove|remote>.png`, rồi `cvpy art-direction/cutout/item_atlas.py` (ghi `items.webp` và `item_art.rs`) và `scripts/build-web.sh`.
- `monsters.rs`: quái và boss cùng phong cách với nhân vật, có dáng đi, nhìn nghiêng, nhìn sau, nháy trắng khi trúng đòn và tan thành khói khi chết. Boss là con rùa cõng núi lửa đang bốc khói, có tư thế riêng cho từng chiêu: gồng dậm, núi lửa phun, rụt mai xoay, gầm, choáng, rơi xuống. `document.body.append(blastBuddies.monsterSheet())` hiện bảng mọi quái ở mọi tư thế.
- `render.rs`: sân 23×15 ô (mỗi ô 48 px) đặt trên bệ. Có 4 theme:
  - đồng cỏ: bụi cây và thùng gỗ;
  - băng: khối băng và hộp quà;
  - xưởng: tủ máy và thùng các-tông;
  - núi lửa: đá bazan có vết nứt dung nham và thùng quặng.

  Ngoài ra còn bom, vụ nổ là tia laser cầu vồng nằm trên sàn (quầng sáng đổi màu, 6 dải màu, lõi trắng nhấp nháy; không có ngọn lửa), nền huy hiệu item màu đậm, bong bóng và HUD. Chế độ đánh boss có thêm thanh máu boss, số quái còn lại, tim mạng sống, đồng hồ hồi sinh, ô cảnh báo chiêu boss và bom dung nham rơi từ trên xuống.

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
