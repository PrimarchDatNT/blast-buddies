# Blast Buddies

Game đặt bom theo lưới, chơi nội bộ team: chơi offline với bot ngay trên trình duyệt, hoặc chơi online qua server. Có hai chế độ: đối kháng, và đánh boss cùng phe. Toàn bộ viết bằng Rust: luật chơi dùng chung cho server (native) và client (WebAssembly).

Tên game, nhân vật (Ộp, Lửa, Bông, Bíp, Sao, Đào, Mochi, Cam, Hổ, Báo, Bò, Gấu, Chuột, Rồng, Moóc, Vịt, Chồn), quái vật, boss, bản đồ và hình ảnh đều là bản gốc. Nhân vật dùng ảnh 3D hoạt hình (`web/assets/heroes.webp`: tám nhân vật chính vẽ bằng Gemini, chín bot và mọi khung chuyển động tạo bằng FLUX.2 klein), icon vật phẩm là ảnh 3D cùng kiểu tạo trên máy (`web/assets/items.webp`), máy bay dội bom là ảnh vẽ bằng Gemini và dựng 3D bằng code (`web/assets/planes.webp`), boss, bom, gạch map rừng, hồ và sa mạc cùng chín nhân vật bot của các bản đồ là ảnh vẽ bằng Gemini rồi vẽ lại cho cùng tông bằng FLUX.2 klein (`boss.webp`, `crab.webp`, `leopard.webp`, `bombs.webp`, `jungle.webp`, `lake.webp`, `desert.webp`, `beasts.webp`); mọi thứ khác được vẽ bằng code (vector phẳng có viền mực, xem mục Đồ hoạ).

## Chạy

Cần Rust (có target `wasm32-unknown-unknown`) và `wasm-bindgen` CLI bản 0.2.130, khớp với crate `wasm-bindgen` trong `crates/client/Cargo.toml`.

```sh
BB_PASSWORD=matkhau scripts/dev.sh     # build client + chạy server trên LAN, cổng 8080
```

Mở `http://<máy-chạy-server>:8080`. Biến môi trường của server:

| Biến | Mặc định | Ý nghĩa |
| --- | --- | --- |
| `BB_ADDR` | `127.0.0.1:8080` (`dev.sh` đặt `0.0.0.0:8080`) | Địa chỉ lắng nghe: TCP cho trang web, UDP cùng số cổng cho ván chơi |
| `BB_PASSWORD` | trống | Mật khẩu team. Để trống thì ai vào được cổng cũng chơi được |
| `BB_WEB_DIR` | `web` | Thư mục chứa `index.html` và `pkg/` |

Nếu máy chạy server có tường lửa thì mở cả UDP trên cổng đó. Bị chặn thì game vẫn chơi được qua WebSocket, chỉ là mạng chập chờn sẽ giật hơn.

Chỉ build client: `scripts/build-web.sh` (thêm `debug` để build nhanh hơn, file lớn hơn).

## Điều khiển

Di chuyển: mũi tên hoặc WASD. Đặt bom: Space hoặc J (có găng thì bấm lần nữa để ném). Dùng kim thoát bong bóng, hoặc kích nổ bom khi có bom kích nổ: Shift hoặc K. Offline: Enter để chơi lại, Esc để về menu.

## Luật chơi

- Bàn 23×15, chạy 60 tick/giây. Bom nổ sau 2,5 giây, tia lửa chặn bởi tường và dừng ở thùng; bom trúng lửa nổ theo dây chuyền. Thùng vỡ hứng trọn tia lửa: ô của nó không cháy, nên bước vào ngay chỗ thùng vừa vỡ (nhặt item) không bị trúng lửa; thùng vỡ trong cùng tick vẫn chặn tia của quả bom khác trong dây chuyền.
- Trúng lửa thì bị nhốt trong bong bóng 5,5 giây: đồng đội chạm vào để cứu, đối thủ chạm vào là thua, có kim thì tự thoát. Hết giờ bong bóng vỡ.
- Thùng vỡ có 45% rơi item: thêm bom, tăng tầm lửa, tăng tốc, kim, tầm lửa tối đa, giày đá bom, khiên, găng ném bom, bom kích nổ.
- Có giày thì đi thẳng vào quả bom là đá nó lăn đi (khoảng 8 ô/giây). Bom lăn tới khi gặp tường, thùng, bom khác, người chơi hay quái thì dừng ở ô trước đó; lăn vào lửa thì nổ ngay. Không đá được quả bom mình đang đứng lên.
- Khiên: đỡ một lần trúng lửa hoặc chạm quái thay cho bong bóng, rồi được 1,5 giây không bị gì để chạy ra; nhân vật có khiên có vòng sáng xanh quanh người.
- Găng: bấm đặt bom lần nữa khi đứng trên quả bom thì ném nó đi theo hướng đang nhìn, bay qua tường, thùng, người, rơi xuống ô trống đầu tiên cách từ 3 ô trở đi; hết bom để đặt thì ném quả ngay trước mặt. Bom trên không không chặn ai và ngòi tạm dừng.
- Bom kích nổ: bom đặt sau khi nhặt có ăng-ten đèn đỏ, bấm Shift/K (khi không bị nhốt) là nổ hết cùng lúc; không bấm thì tự nổ sau 10 giây. Bot cũng biết kích nổ, nhưng như người: chỉ khi vụ nổ không trúng mình hay đồng đội, bom đã nằm ít nhất 40 tick (0,7 giây) và có kẻ địch trong tầm (không có ai thì đợi 100 tick để phá thùng), rồi còn trễ thêm một khoảng phản xạ ngẫu nhiên 14–37 tick (0,23–0,62 giây) mới bấm, lúc đó kẻ địch đã chạy ra thì vẫn nổ trượt. Trước đây bot bấm ngay khi vừa ra khỏi tầm nổ, nên bom kích nổ của bot nổ gần như tức thì và trúng chuẩn như hack.
- Trên HUD, các món giày, khiên, găng, bom kích nổ đang có hiện thành icon nhỏ cạnh tên.
- Máy bay dội bom: ván bắt đầu được 40 giây thì có đợt đầu, sau đó cứ 30–45 giây một đợt (cả hai chế độ). Máy bay nhắm vào hàng hoặc cột của một người chơi bất kỳ: các ô sắp trúng bom hiện đỏ kèm dòng "Máy bay dội bom!" trong 2,5 giây, rồi máy bay bay ngang qua (mỗi ô 4 tick), thả bom dọc đường bay. Cả hàng hoặc cột cháy, cứ cách một ô lại cháy thêm hai ô hai bên. Lửa này xuyên tường (tường không vỡ), phá thùng và làm nổ bom nằm trên đường; quái cũng bị trúng. Bot biết tránh các ô sắp cháy. Mỗi đợt là một trong 15 máy bay, chọn ngẫu nhiên, ai trong phòng cũng thấy cùng một chiếc; chúng chỉ khác hình.

Mỗi người chọn một kiểu bom ở menu hoặc trong sảnh: cổ điển, cầu năng lượng, cầu sét, bom C4. Cả phòng thấy đúng kiểu bom của từng người; các kiểu chỉ khác hình, ngòi và tầm lửa như nhau. Bot dùng kiểu ngẫu nhiên.

Mỗi bot lấy ngẫu nhiên một trong 17 nhân vật, khác nhân vật của mọi người đã có trong phòng chừng nào còn nhân vật trống, tên theo nhân vật ("Bot Hổ"; trùng thì "Bot Hổ 2"), ván đối kháng thêm vòng màu; đổi bản đồ trong sảnh thì bot giữ nhân vật. Người chơi chọn nhân vật nào ở bản đồ nào cũng được. Bot không đặt bom ở chỗ vụ nổ trúng đồng đội (đánh boss thì mọi người là đồng đội), kể cả khi có kẻ địch trong tầm; trước đây bot chỉ tính thùng và kẻ địch nên hay đặt bom sát người chơi khi cùng đánh boss.

| Bản đồ | Bot |
|---|---|
| Đồng Cỏ Nắng | Bò |
| Hồ Băng | Gấu (gấu trắng) |
| Xưởng Bánh Răng | Chuột (thợ máy) |
| Hang Núi Lửa | Rồng (rồng con) |
| Cảng Băng Trôi | Moóc (hải mã thuyền trưởng) |
| Rừng Rậm | Hổ |
| Đền Rừng Cổ | Báo |
| Hồ Hoa Súng | Vịt (vịt trời) |
| Sa Mạc Xương Rồng | Chồn (chồn đất) |
| Đồi Chuột Chũi | Bò |
| Xưởng Lên Dây Cót | Chuột |
| Đầm Hà Mã | Vịt |
| Thung Lũng Bọ Cạp | Chồn |

Đối kháng (Đồng Cỏ Nắng, Hồ Băng, Xưởng Bánh Răng, Rừng Rậm, Hồ Hoa Súng, Sa Mạc Xương Rồng): mỗi người một phe hoặc chia đội. Còn một đội thì đội đó thắng; hết 4 phút là hoà.

Đánh boss (Hang Núi Lửa, Cảng Băng Trôi, Đền Rừng Cổ, Đồi Chuột Chũi, Xưởng Lên Dây Cót, Đầm Hà Mã, Thung Lũng Bọ Cạp): mỗi theme có một boss riêng; mọi người cùng phe, mỗi người 3 mạng, mất mạng thì 3 giây sau hồi sinh ở chỗ xuất phát. Chơi một mình cũng được. Ván dài 5 phút. Chơi với bot có ô "Vào thẳng boss": bỏ đợt quái đầu, boss rơi xuống ngay khi ván bắt đầu, để thử boss và chiêu của nó.

- Đợt 1 là quái: Thạch (lang thang), Nấm Gắt (đuổi theo người, biết né bom), Ong (nhanh, đổi hướng lung tung), Bọ Giáp (đỡ được 1 phát, đuổi theo người). Quái chặn đường bởi thùng và bom; đặt bom trước mặt thì nó quay đầu.
- Dọn hết quái thì boss rơi xuống vòng đỏ: Rùa Hoả Sơn ở Hang Núi Lửa, Cua Băng Sơn ở Cảng Băng Trôi, Báo Hoa Mai ở Đền Rừng Cổ, Chuột Chũi Đào Hầm ở Đồi Chuột Chũi, Bọ Hung Cót Thép ở Xưởng Lên Dây Cót, Hà Mã Hoa Súng ở Đầm Hà Mã, Bọ Cạp Cát ở Thung Lũng Bọ Cạp. Boss to 2×2 ô, húc vỡ thùng, đi qua được bom, máu 10 + 3 × số người. Mỗi vụ nổ trúng boss trừ 1 máu. Con nào cũng biết:
  - dậm đất: ô sắp cháy được tô đỏ;
  - gầm gọi thêm quái khi còn 2/3 và 1/3 máu.

  Rùa và cua còn rụt vào mai rồi lướt thẳng tới khi đụng tường, sau đó choáng một lúc. Mỗi con một chiêu riêng, có hình động riêng:
  - Rùa Hoả Sơn: phun bom dung nham rơi quanh người chơi;
  - Cua Băng Sơn, sóng gai băng: cua gồng 0,8 giây (ô sắp trúng tô màu băng), rồi gai chạy ra mỗi ô 0,1 giây theo 4 hướng (2 làn) và 4 đường chéo (1 làn), xa 6 ô. Tường chặn gai; thùng bị phá và gai đi tiếp. Trúng gai thì đóng băng 1,5 giây (không đi, không đặt, ném hay kích bom, không dùng kim), sau đó 1 giây không bị đóng băng lại; có khiên thì chỉ mất khiên. Đang đóng băng mà dính lửa hay chạm boss vẫn bị nhốt. Bong bóng và lúc đang nhấp nháy không sao;
  - Báo Hoa Mai, vồ mồi: rình 2/3 giây (vòng ngắm chỗ sẽ đáp, thường trùm lên người gần nhất), nhảy qua tường và thùng trong nửa giây, lúc đó không chạm được ai và không dính bom. Vồ 2 cú liên tiếp rồi choáng: lúc phản đòn;
  - Chuột Chũi Đào Hầm, đào hầm: chúi đầu xuống đất 0,6 giây, rồi thành một ụ đất bò thẳng về phía người gần nhất, xuyên tường và thùng, chậm hơn người chạy, tối đa 4 giây. Dưới đất thì không chạm ai và không dính bom. Tới nơi (hoặc hết giờ) nó trồi lên ở chỗ 2×2 không có tường gần nhất (vòng đỏ báo trước 2/3 giây), phá thùng ở đó, ai đứng đó bị nhốt; sau đó choáng như báo;
  - Bọ Hung Cót Thép, gọi sét: gồng sừng 1 giây, hàng và cột của từng người chơi (lúc bắt đầu gồng) tô vàng, rồi sét đánh dọc các làn đó tới tường. Thùng không chặn sét mà bị phá; bom trên làn nổ luôn. Bước ra khỏi cả hàng lẫn cột là thoát;
  - Hà Mã Hoa Súng, vòi nước: phồng má 0,8 giây, hai làn trước mặt (về phía người đang đứng thẳng hàng, không thì người gần nhất) tô xanh, rồi phun nước 0,75 giây tới tường: phá thùng, nhốt ai đứng trong làn và cuốn trôi bom nằm trên đó (bom bay trên không thì không sao);
  - Bọ Cạp Cát, lốc cát: quẫy đuôi gần 1 giây rồi thả 2 lốc cát (3 khi dưới 1/3 máu) quanh mình. Lốc chạy nhanh, nửa đuổi người nửa lang thang, lửa không làm gì được, chạm ai là nhốt người đó, tự tan sau 7 giây.

  Còn dưới 1/3 máu thì boss đi nhanh hơn, ra chiêu dày hơn, dậm và sóng băng xa thêm 1 ô, báo vồ 3 cú.
- Chạm quái hay boss là bị nhốt bong bóng; quái còn chạm bong bóng sau hơn 1 giây thì bong bóng vỡ. Lửa của boss không làm hại quái. Quái chết có 30% rơi item.
- Hạ boss là thắng. Hết mạng cả đội hoặc hết giờ là thua.

## Cấu trúc

```
maps/          mỗi bản đồ một file
crates/sim     luật chơi: tất định, chỉ dùng số nguyên; đọc bản đồ (build.rs, maps.rs); quái và boss (monsters.rs); bot AI
crates/proto   gói tin client ↔ server (postcard nén các đoạn byte 0, nhị phân)
crates/server  axum: phục vụ web/, /ws, phòng chơi, bot, 60 tick/giây; data channel WebRTC (rtc.rs, crate str0m)
crates/client  WASM: vòng lặp game, vẽ Canvas, dự đoán phía client
web/           index.html, main.js (menu, sảnh, WebSocket, data channel), style.css
vendor/        sctp-proto 0.10.9 (MIT/Apache-2.0), chỉ đổi ba hằng số RTO trong src/config.rs
web/assets/    font JetBrains Mono (SIL OFL)
art-direction/ PROMPTS-3D.md: prompt Gemini cho nhân vật, quái, boss kiểu 3D; PROMPTS-PLANES.md, PROMPTS-BOSS.md, planes/, boss/, bombs/, jungle/, lake/, desert/, beasts/: prompt và ảnh gốc của máy bay, boss, bom, gạch rừng, hồ và sa mạc, chín nhân vật bot (ảnh Gemini của bot là gốc để vẽ lại); cutout/: tạo trạng thái và khung chuyển động bằng mô hình và cắt ảnh nhân vật thành sprite; heroes/: ảnh trạng thái và khung chuyển động đã chọn (PNG của gen_states.py, WebP của klein_heroes.py); PROMPTS.md, ref/, build_atlas.py: bộ pixel cũ, game không còn dùng
```

## Bản đồ

Mỗi bản đồ là một file `maps/NN-ten.txt`, xếp trong menu theo tên file. Muốn thêm bản đồ thì thêm file, không phải sửa code:

```
name: Rừng Rậm
mode: battle
theme: jungle
crates: 72

|1 ....#... 5 ...#.... 2|
| #.##.#.#.   .#.#.##.# |
… (đủ 15 hàng, mỗi hàng 23 ô giữa hai dấu |)
```

- `mode`: `battle` (đối kháng) hoặc `boss`. `theme`: `meadow`, `frost`, `workshop`, `lava`, `jungle`, `lake`, `desert`. `crates`: phần trăm ô `.` thành thùng.
- `#` tường, `X` thùng, `.` thùng hoặc sàn (ngẫu nhiên mỗi ván), dấu cách là sàn, `1`–`8` chỗ xuất phát (đủ cả tám).
- Bản đồ boss có thêm `m` là chỗ quái đợt đầu đứng (ít nhất 6) và một `B` là ô trên trái của chỗ 2×2 boss rơi xuống.

Nền của trang quanh khung game là ảnh `web/assets/bg/<tên file map>.webp` (1920×1080), đổi theo map đang chọn hay map của phòng và chỉ tải ảnh đó; chưa có ảnh thì trang giữ nền giấy kem. Khung game giãn theo cửa sổ (giữ tỉ lệ, chừa dòng hướng dẫn phím bên dưới); canvas vẽ theo độ phân giải thật nên phóng to vẫn nét. Game không có khung riêng: sân (có bóng mờ bên dưới), thẻ người chơi và đồng hồ đặt thẳng lên ảnh nền. Mười một ảnh cùng một kiểu: diorama 3D hoạt hình mềm như nhân vật, vài thứ lớn dọc hai bên trái phải và ở góc, giữa trống và êm, nắng ấm, vẽ bằng FLUX.2 klein trên laptop MSI (cách làm lại ở `art-direction/PROMPTS-BACKDROPS.md`). Riêng Hồ Hoa Súng và Đầm Hà Mã (cùng theme hồ) là tranh nền kiểu phim anime lúc chạng vạng, không nắng (`LAGOON`, `SWAMP`: đầm hoang có lau sậy và đá rêu; xem phần hồ ở dưới).

Viết sai thì build dừng và chỉ ra file, dòng. `cargo test -p bb-sim` kiểm thêm chỗ xuất phát nào cũng né được quả bom đầu, thùng vỡ hết thì không ô nào bị tường bịt kín, và cho bot chơi thử từng bản đồ. File được nhúng vào cả server lẫn client lúc build, nên sửa xong phải build lại cả hai.

## Đồ hoạ

Mọi thứ được vẽ bằng path trên Canvas 2D từ Rust, theo kiểu minh hoạ phẳng: màu phẳng, viền mực đậm, bóng cứng, nền giấy kem có lưới ô. Góc nhìn từ trên xuống hơi nghiêng như các game đặt bom cổ điển: sân là lưới ô vuông, khối, bom và nhân vật đứng lên khỏi sàn và lộ mặt trên lẫn mặt trước. Vì là vector nên nét luôn mịn ở mọi độ phân giải. Code nằm trong `crates/client/src/`:

- `style.rs`: bảng màu, font và các mảnh UI (thẻ, viên thuốc, chấm màu, ngôi sao).
- `heroes.rs`: 17 nhân vật chibi (chín con từ Hổ tới Chồn chỉ có ảnh, thiếu ảnh thì vẽ như Sao), mỗi con có dáng nhìn trước, nhìn nghiêng thật (lật ngang cho hướng phải) và nhìn sau. Tay chân tách rời và vung theo bước, người co giãn mỗi bước chân, đầu, đuôi, tai, khăn đung đưa trễ nhịp, mắt to có đốm sáng, mỗi bộ phận có mảng tối tạo khối. Vài con có dáng đi riêng: cánh cụt lạch bạch, robot đi cứng, thỏ nảy, chuột lang thong thả và mắt lim dim. Các trạng thái: đứng thở, đi bộ, đặt bom, bị nhốt (mắt tròn, giơ tay, giọt mồ hôi), ăn mừng, choáng, bẹp, hồn ma. Trong console, `document.body.append(blastBuddies.heroSheet())` hiện một bảng mọi nhân vật ở mọi tư thế, tiện soát hình.
- Ảnh nhân vật: khi trang nạp được `web/assets/heroes.webp`, cả 17 nhân vật được vẽ từ ảnh thay cho bản vector (bản vector vẫn là dự phòng). Mỗi con có 19 ảnh: nhìn trước, đứng nghiêng khép chân (quay trái, lật ngang khi quay phải) cùng ba ảnh cắt từ nó (thân không chân, chân, chân trong bóng), quay lưng, bị nhốt, ăn mừng, choáng, và các khung chuyển động: hai bước chân khi đi xuống, hai khi đi lên, cúi đặt bom, chớp mắt, đá bom (nhìn ngang; đá lên hay xuống thì nhấc chân), ném bom bằng găng, run trong khối băng, cúi đầu buồn khi phe mình thua (hoà thì không). Đi lên xuống là 4 khung mỗi chu kỳ hai bước (bước, đứng, bước chân kia, đứng). Đi ngang thì không dùng khung ảnh mà chân vung thật: `hero_atlas.py` cắt ảnh đứng nghiêng khép chân thành thân và chân (phần dưới đường hông `LEG_CUT` của từng con, nối liền với bàn chân, trong dải cột quanh bàn chân nên đuôi vẫn theo thân; thân mờ dần ở đoạn chồng lên chân nên không lộ vết cắt), game vẽ chân hai lần xoay quanh hông, lệch nhịp nhau: chân xa nằm sau và tối hơn, mỗi chân vung tới 37° ra trước và ra sau, chân đang vung lên trước thì nhấc bàn chân, hông hạ xuống khi hai chân mở để bàn chân đang đứng luôn chạm đất (`leg_swing` trong `heroes.rs`). Trước đó đi ngang là các ảnh sải chân klein vẽ, mà klein sửa từ ảnh nghiêng đang sải chân thì giữ nguyên dáng, nên khung nào chân cũng như nhau và trông như chân không động; thêm khung chân khép rồi vẫn vậy vì lúc nào cũng cùng một chân đi trước. Đứng yên quay ngang thì đứng khép chân; đứng yên thì vài giây chớp mắt một lần; vừa đặt bom thì cúi xuống; vừa đá hay ném bom thì hiện dáng đá, dáng ném một thoáng (trang nhận ra người đá hay ném là người đứng sau quả bom, quay mặt theo hướng bom đi). Các khung bước được chỉnh cao bằng ảnh gốc của hướng đó để nhân vật không phình co khi đi. Vị trí từng ảnh trong sheet nằm ở `hero_art.rs`, do script sinh ra. Ảnh nhìn trước lấy từ ảnh 4×2 vẽ bằng Gemini (bước 0 của `art-direction/PROMPTS-3D.md`, thứ tự Ộp, Lửa, Bông, Bíp / Sao, Đào, Mochi, Cam); 5 trạng thái còn lại tạo ngay trên máy bằng FLUX.2 Klein 4B (bản 8-bit ở `~/models/flux2-klein-4b-q8`), sửa từ ảnh nhìn trước, khoảng 1 phút một ảnh; ảnh đã chọn nằm ở `art-direction/heroes/`. Làm lại: `cvpy art-direction/cutout/hero_atlas.py refs ẢNH.png` (ảnh tham khảo), `~/.local/share/uv/tools/mflux/bin/python art-direction/cutout/gen_states.py` (tạo ảnh vào `art-direction/build/gen/out/`), chép ảnh ưng ý thành `art-direction/heroes/<số>_<trạng thái>.png`, rồi `cvpy art-direction/cutout/hero_atlas.py build ẢNH.png` và `scripts/build-web.sh`. Script dùng Vision của macOS để tách nhân vật và tự xoá nền caro mà Gemini vẽ thay cho nền trong suốt.
- Icon vật phẩm: khi trang nạp được `web/assets/items.webp`, huy hiệu vật phẩm trên sân và các chỉ số trên HUD dùng ảnh này thay cho icon vector (bom có dấu cộng, cầu vồng, tia sét, kim chỉ, cầu vồng có sao, giày, khiên bong bóng, găng, nút kích nổ). Ảnh tạo bằng FLUX.2 Klein 4B từ chữ: `~/.local/share/uv/tools/mflux/bin/python art-direction/cutout/gen_items.py` (3 ảnh mỗi loại vào `art-direction/build/gen/items/`), chép ảnh ưng ý thành `art-direction/items/<bomb|range|speed|needle|max|kick|shield|glove|remote>.png`, rồi `cvpy art-direction/cutout/item_atlas.py` (ghi `items.webp` và `item_art.rs`) và `scripts/build-web.sh`.
- Máy bay dội bom: khi trang nạp được `web/assets/planes.webp`, mỗi đợt dội bom dùng một trong 15 ảnh máy bay nhìn từ trên xuống, xoay theo hướng bay; cánh quạt quay, lửa phụt và nhịp vỗ cánh do `planes.rs` vẽ thêm (bản vector vẫn là dự phòng). 12 chiếc vẽ bằng Gemini (`art-direction/PROMPTS-PLANES.md`); Cà Rốt, Bọ Rùa, Dưa Hấu dựng 3D bằng code trong `art-direction/cutout/render_planes.py`. Làm lại: `python3 art-direction/cutout/render_planes.py` (chỉ khi sửa ba chiếc đó), `python3 art-direction/cutout/gemini_atlas.py planes` (ghi `planes.webp` và `plane_art.rs`; cần numpy, Pillow, chạy được trên mọi máy), rồi `scripts/build-web.sh`. Bỏ một chiếc: xoá dòng của nó trong `PLANES` ở `gemini_atlas.py planes`. Trong console, `document.body.append(blastBuddies.planeSheet())` hiện bảng mọi máy bay.
- `monsters.rs`: quái và boss cùng phong cách với nhân vật, có dáng đi, nhìn nghiêng, nhìn sau, nháy trắng khi trúng đòn và tan thành khói khi chết. Boss là rùa cõng núi lửa, cua cõng tảng băng (cả hai có miệng bốc khói trên lưng), báo hoa mai, chuột chũi đội mũ thợ mỏ, bọ hung cót đồng, hà mã đội vương miện hoa súng và bọ cạp cát (bản vector chỉ có con rùa núi lửa), theo theme của bản đồ (`boss_of`), có tư thế riêng cho từng chiêu: gồng dậm, núi lửa phun, rụt mai xoay, gầm, choáng, rơi xuống, cua gồng phóng băng, báo rình và vồ theo vòng cung, chuột chũi chúi xuống đất và trồi lên (giữa chừng là ụ đất có đất văng), bọ hung giơ sừng tích điện rồi giáng sừng, hà mã phồng má rồi phun, bọ cạp quẫy đuôi rồi tung lốc. Lốc cát là quái vẽ bằng vector. Gai băng, khối băng quanh người bị đóng băng, tia sét, vòi nước và vạch báo trước trên sàn do `render.rs` vẽ. `document.body.append(blastBuddies.monsterSheet())` hiện bảng mọi quái ở mọi tư thế.
- Chín nhân vật bot (Hổ tới Chồn) và mọi khung chuyển động: `art-direction/cutout/klein_heroes.py` trên ComfyUI của laptop MSI (FLUX.2 klein 4B), mỗi ảnh sửa từ một ảnh đã chọn của chính nhân vật đó nên giữ đúng nhân vật. Ảnh nhìn trước của bot lấy từ ảnh Gemini, vẽ lại theo kiểu 3D bóng của tám nhân vật chính (ảnh mẫu kiểu là một trong tám con; seed nào lây khăn, tai hay màu của ảnh mẫu thì bỏ). Bản trước (đồ chơi vinyl, nhìn như nhựa) đã bỏ. Làm lại: `klein_heroes.py fronts`, chọn seed vào `PICKS`, `klein_heroes.py pick`, `klein_heroes.py states [SỐ...] [--states ...]` (nghiêng và sau phải chọn trước các bước của chúng), xem `klein_heroes.py sheet TRẠNG_THÁI`, rồi `cvpy art-direction/cutout/hero_atlas.py build ~/Desktop/boomchar.png` (đặt `BB_HERO_SHEET=đường/dẫn.webp` để ghi thử ra chỗ khác mà không đổi ảnh server đang phục vụ) và `scripts/build-web.sh`.
- Boss, bom, gạch rừng, hồ và sa mạc: ảnh vẽ bằng Gemini (`art-direction/PROMPTS-BOSS.md`), cắt bằng `python3 art-direction/cutout/gemini_atlas.py boss bombs jungle lake desert`. Ảnh Gemini lệch tông với phần còn lại của game, nên mọi sheet Gemini (cả 12 máy bay) được vẽ lại từng ô bằng FLUX.2 klein 4B trên ComfyUI của laptop MSI, giữ nguyên dáng và bố cục: boss thành đồ chơi 3D, bom và máy bay thành icon 3D bóng như icon vật phẩm, gạch thành vector phẳng viền mực dày như các map đầu. Bản vẽ lại nằm cạnh bản Gemini, tên `klein-…webp`; `gemini_atlas.py` tự dùng bản này khi có. Làm lại: mở đường hầm `ssh -f -N -L 8188:127.0.0.1:8188 admin@100.99.253.79` (ComfyUI ở `D:\AI\ComfyUI`), `cvpy art-direction/cutout/restyle_klein.py render [SHEET...]` (mỗi ô 10–55 giây tuỳ chế độ nguồn của laptop), xem ảnh ở `art-direction/build/klein/out/`, ô nào hỏng thì thêm ghi chú vào `NOTES`, vẽ lại với `--cells N --seed 8` và ghi seed vào `PICKS`, rồi `cvpy art-direction/cutout/restyle_klein.py pack` và `gemini_atlas.py` như trên. `sprites.rs` giữ các sheet, trang nạp chúng theo danh sách `sheets` trong catalog; thiếu sheet nào thì phần đó vẽ bằng vector như cũ. Mỗi boss một sheet, 17 hình kiểu pixel art 2.5D có viền đậm: 9 tư thế (trước, nghiêng, sau, gầm, dậm, choáng, hai ô cho chiêu riêng, gục; với rùa và cua hai ô đó là hai góc mai đóng) và 8 khung chuyển động (hai bước mỗi hướng đi, cú dậm chạm đất, giật mình khi trúng bom). Bản 3D trước đó trông như nhựa: `cvpy art-direction/cutout/klein_boss_pixel.py render` vẽ lại 9 tư thế 3D thành pixel art rồi vẽ 8 khung còn lại bằng cách sửa từ chúng, `klein_boss_pixel.py pack` ghi `art-direction/boss/pixel-<tên>.webp` (lưới 6×3), rồi `gemini_atlas.py boss`. Sheet cũ 9 ô vẫn chạy được: khung thiếu thì dùng tư thế gần nhất. Bốn boss mới (chuột chũi, bọ hung, hà mã, bọ cạp) chưa từng có bản Gemini: `cvpy art-direction/cutout/klein_boss.py render [TÊN...]` vẽ ảnh nhìn trước từ chữ, chọn seed vào `PICKS`, rồi vẽ 8 tư thế còn lại bằng cách sửa từ ảnh nhìn trước để giữ đúng nhân vật; `klein_boss.py pack` ghi `art-direction/boss/klein-<tên>.webp`, rồi `gemini_atlas.py boss` như các boss khác. khói, thứ bắn ra từ miệng trên lưng, sao choáng và nhịp đi do `monsters.rs` vẽ thêm. Tia lửa, quầng sáng, tia sét và đèn nháy của bom do `bombs.rs` vẽ thêm.
- `render.rs`: sân 23×15 ô (mỗi ô 48 px) đặt trên bệ. Có 7 theme:
  - đồng cỏ: bụi cây cắt vuông có hoa và tảng đá phủ cỏ làm tường, thùng gỗ có nắp và kiện rơm, hoa cúc, cỏ, nấm, sỏi trên sàn (sheet vẽ từ chữ bằng klein, kiểu 2.5D có tô bóng: `MEADOW` trong `restyle_klein.py`; trước đó khối vẽ bằng code, nhìn phẳng);
  - băng: khối băng trong, khối tuyết, băng xanh nứt làm tường, hộp quà và thùng gỗ phủ tuyết, bông tuyết và quả thông trên sàn;
  - xưởng: sàn bê tông xám, trụ sắt đen sọc vàng đen và tủ điện xám có biển tia sét làm tường, thùng gỗ vàng đậm in bánh răng và thùng nhựa cam làm thùng phá được (tường đen xám, thùng vàng cam: không nhầm được), nắp cống, đai ốc, vết nứt, ốc vít trên sàn;
  - núi lửa: đá bazan nứt dung nham, đá có vũng dung nham, đá mọc tinh thể đỏ làm tường, thùng quặng sáng và thùng sắt, tro và sỏi trên sàn;
  - rừng: gạch đền phủ rêu, thùng tre, dương xỉ, hoa và nấm trên sàn;
  - hồ: sàn bè tre ghép (các cây tre nằm ngang, hai cây một hàng, xanh lục sẫm như đầm rừng về đêm, vẽ bằng code), vài mảng rêu mọc giữa các cây tre, hay gặp ở mép lỗ nước hơn ngoài bè (`draw_moss`); tường là lỗ thủng trên bè nhìn xuống mặt nước ngọc lục bảo chuyển sắc (cả sân chung một mặt hồ, sáng ở góc trên trái, sâu dần xuống góc dưới phải), lỗ liền nhau thành một vũng, có hoa súng hồng, trắng và cụm lá súng (`draw_holes` vẽ cùng sàn, không phải khối; ba ô tường của sheet là ảnh hoa súng đứng riêng, vẽ trên nền xanh navy và cắt bằng mặt nạ Vision); thùng phá được chia ba: hai loại đèn lồng giấy trắng (khung gỗ sẫm, một loại có nan chia ô, một loại vẽ hoa sen; mặt trước không bị làm tối vì đèn tự sáng: `LIT` trong `faces.py`) và thùng gỗ xám có rêu (nằm ở ô thứ ba của đồ trên sàn, ô phao đỏ trắng không dùng: `EXTRA` trong `faces.py`, `LAKE_CRATES` trong `render.rs`); mỗi đèn hắt một vũng sáng vàng ấm đứng yên xuống bè và mặt nước, thùng gỗ thì không (`ambient::floor_light`, vẽ cùng lớp sàn, chỉ vẽ lại khi có thùng vỡ; từng cho chập chờn như ánh nến mỗi khung nhưng làm game giật); lá súng, cuộn dây, chuồn chuồn trên sàn; ô nước sát mép bè để lá súng nhỏ ở nửa dưới, chừa nửa trên làm mặt gương, ô ngay dưới đèn lồng không có lá; ảnh nền là giữa một hồ hoa súng rộng, không có bờ, vẽ kiểu tranh nền phim anime lúc chạng vạng: nước ngọc lục bảo sẫm trong như gương, lá súng hoa súng quanh rìa, đom đóm, không có nắng (`LAGOON` trong `restyle_klein.py`, theo hai ảnh concept người dùng gửi, chỉ tả lại bằng chữ); bè tre màu tối, nước trong lỗ sáng trong và soi như gương: thấy sỏi đá dưới đáy, hai dải trời sáng nằm chéo trên mặt nước, cạnh cây tre cuối hiện ngược dưới nước (thùng thì không: soi ngược trông như thùng chìm), ánh đèn lồng đứng ngay trên lỗ nước in xuống thành quầng vàng ấm và mấy vệt sáng đứt đoạn ngắn dần xuống dưới (vẽ cùng sàn); ánh sáng chỉ để nhìn (`ambient.rs`): cá nhỏ sẫm màu và cá koi cam bơi vòng trong lỗ dưới lá súng, bóng cá in xuống đáy; mặt nước có vệt sáng trôi chéo qua; nhân vật đứng ngay trên lỗ nước in bóng ngược xuống nước, mờ, dưới lá súng (`mirror_players`, chỉ clip vào vài ô dưới chân từng người); các đốm sáng loé rồi tắt trên mặt nước đã bỏ vì trông như nhấp nháy; 30 con đom đóm xanh bạc hà và vàng ấm bay lượn; viền sân tối dần như chạng vạng (vẽ cùng sàn). Mỗi khung chỉ vẽ hình nhỏ, một gradient, không clip: bản có đèn chập chờn, lớp chạng vạng phủ cả sân mỗi khung, đom đóm bằng gradient soi bóng dưới nước có clip làm map này tụt từ 60 xuống khoảng 24 khung/giây (Chrome headless, 2x), giờ lại 60;
  - sa mạc: sàn cát gợn sóng, đá sa thạch và xương rồng làm tường; giữ sheet klein vẽ lại từ Gemini (`klein-desert.webp`), không ghép từ mặt phẳng như xưởng: bản ghép đã thử và bị bỏ vì bản cũ đẹp hơn.

  Cả 7 theme dùng chung một kiểu sheet gạch (`tile_sheet`: ba tường, hai thùng, bốn vật trên sàn); thiếu sheet thì vẽ hình vector của đồng cỏ bằng màu của theme. Sheet của đồng cỏ, băng và núi lửa vẽ từ chữ bằng klein (`MEADOW`, `FROST`, `LAVA` trong `restyle_klein.py`, kiểu 2.5D có tô bóng); trước đó khối của chúng vẽ bằng code, nhìn phẳng. Khối của xưởng và hồ thì ghép bằng code từ từng mặt phẳng (`art-direction/cutout/faces.py`): klein vẽ riêng mặt trên nhìn thẳng từ trên xuống và mặt trước nhìn thẳng, code ghép hai mặt theo đúng tỉ lệ sân vẽ (mặt trên vuông, mặt trước cao 19/46 ở tường, 15/38 ở thùng), nên khối vuông vức, thẳng lưới. Khối klein vẽ nguyên khối có phối cảnh riêng (mặt trên nhỏ, mặt trước cao), kéo vào khung của sân thì méo và thô. Sọc vàng đen của trụ vẽ bằng code vì klein vẽ sọc lệch. Làm lại: `cvpy art-direction/cutout/faces.py render workshop` (cần đường hầm tới ComfyUI như trên), `faces.py pack workshop` (ghi `art-direction/workshop/faces-workshop.webp`), rồi `gemini_atlas.py workshop`, hồ cũng vậy với `lake` (đồ trên sàn của hồ lấy từ sheet klein cũ); `gemini_atlas.py` dùng `faces-…webp` trước `klein-…webp`.

  Ngoài ra còn bom, vụ nổ là tia laser nằm trên sàn, ánh sáng mềm không viền: quầng sáng loang, thân tia sáng dần vào trong (vẽ nhỏ ở lớp glow rồi phóng lên nên tự mờ cạnh), lõi trắng mảnh nhấp nhẹ, chớp trắng ở tâm vụ nổ, và sét rẽ nhánh từ tâm toả theo từng nhánh lửa tới hết tầm (đường gấp khúc chia đôi lặp nhiều lần, mỗi tia vài nhánh rẽ và nhánh con, vài tia lửa điện lẻ trên sàn quanh tâm; nét mảnh và sắc: lõi trắng, viền màu, góc nhọn, quầng sáng hẹp ở lớp glow; đổi hình mỗi 70 ms, yếu dần khi vụ nổ tắt; mọi tia, nhánh và tia lửa lẻ đều nằm trong quầng sáng của tia laser, ra ngoài tối đa 10%: `in_band` ép từng tia theo bề ngang, giữ nguyên dáng). Không có ngọn lửa. Bốn kiểu: xanh điện (tia laser có sét như trên), vết chém đỏ, mũi khoan xanh và nổ xung kích. Vết chém đỏ: thay cho tia laser có sét là lưỡi chém hình lưỡi liềm mảnh (thân đỏ mỏng, mép cong trắng nóng, hai đầu nhọn kéo dài, quầng đỏ dọc mép ở lớp glow): lúc nổ một nhát chém bổ từ trên xuống ngay tâm, hai lưỡi quay lưng vào nhau, chạm sàn thì xẻ một vệt sáng trên sàn và toé tia lửa; rồi trên mỗi nhánh lửa một lưỡi chạy từ tâm ra tới cuối nhánh trong 14 tick, hai bóng mờ đuổi theo, tia lửa toé ra sau chân như mài xuống sàn, rồi mờ dần ở đó. Nhánh ngang: lưỡi đứng trên tia, cong về phía nó chạy, ngọn đổ tới trước 25°. Nhánh lên xuống: lưỡi đứng mà chạy thẳng về phía camera thì góc nhìn 3/4 chỉ thấy cạnh, một nét mảnh, nên ở đó lưỡi nằm ngang cắt qua tia, cong về phía nó chạy, dẹt như nhìn từ trên cao (chọn trong 5 dáng nhánh ngang và 3 cách cho nhánh dọc, `BLADE_*` trong `render.rs`). Lưỡi vẽ sau mọi thứ đứng trên sân vì chém từ trên cao xuống, quầng sáng của chúng nằm chung lớp glow với tia (vẽ riêng một lớp glow nữa làm kiểu này chậm hơn kiểu xanh chừng 20%); các ô đang cháy vẫn có một vệt sẹo đỏ mảnh phát sáng để biết chỗ nguy hiểm (`BLAST_STYLES`, `slashes`). Mũi khoan xanh: cũng chỉ để vệt sẹo xanh mảnh trên các ô đang cháy; trên mỗi nhánh lửa một mũi khoan năng lượng chạy từ tâm ra tới cuối nhánh trong 16 tick: hai sợi sáng xoắn quanh đoạn đã khoan (sợi sau mờ hơn), mỗi vòng xoắn dài 0,9 ô, xoay một vòng mỗi 150 ms, chụm lại thành một mũi nhọn trắng sáng ở đầu, tia lửa xanh văng ngược ra sau khi còn đang khoan, rồi mờ dần ở cuối nhánh; cũng vẽ sau mọi thứ đứng trên sân, quầng sáng nằm chung lớp glow (`drills`, chọn trong 5 phương án: mũi khoan kim loại có ren, xoắn năng lượng, khoan có vòng xung kích, khoan kim cương, khoan khoét rãnh). Nổ xung kích: không có tia laser, mỗi ô đang cháy là một vụ nổ nhỏ, nổ lần lượt từ quả bom ra cuối nhánh, mỗi ô sau ô trước 0,7 tick (cả nhánh 6 ô chừng 70 ms; lửa không có bom của nó, như của máy bay ném bom, nổ cùng lúc): chớp trắng, lõi lửa cam nhỏ phồng lên rồi teo hết sau 15 tick, vòng sóng trắng chạy trên sàn ra hơn một ô, vòng bụi nâu chậm hơn, mảnh vụn bắn lên rồi rơi nằm trên sàn và teo đi, khói xám mờ bốc lên rồi tan; ô bom nổ to hơn. Dưới đó sàn cháy sẫm, có tàn lửa lập lòe và một quầng sáng nhỏ riêng từng ô ở lớp glow (hai ô cạnh nhau cộng lại vẫn hẹp hơn một ô nên không nhòe thành tia), giữ tới khi lửa tắt để biết ô còn nguy hiểm; lõi, khói và mảnh vụn vẽ sau mọi thứ đứng trên sân (`bursts.rs`, chọn trong 5 phương án: bùm hoạt hình viền mực, cầu lửa mềm, xung kích, sao nổ truyện tranh, lửa bùng). Mỗi người chọn kiểu ở mục "Tia nổ" trong menu, chỉ đổi trên màn hình của mình, lưu trong trình duyệt. Trước đây là 6 sọc cầu vồng có cạnh. Trong console, `blastBuddies.blastPreview(map, kiểu)` vẽ một khung có hai vụ nổ để so các kiểu, nền huy hiệu item màu đậm, bong bóng và HUD. Chế độ đánh boss có thêm thanh máu boss, số quái còn lại, tim mạng sống, đồng hồ hồi sinh, ô cảnh báo chiêu boss và bom dung nham rơi từ trên xuống.

Mỗi khung hình vẽ các vật đứng theo từng hàng, từ hàng trên cùng xuống. Phần không đổi trong ván (nền, bệ, hoa văn sàn) chỉ vẽ một lần ra canvas phụ. Tường và thùng cũng được vẽ sẵn, mỗi hàng một canvas phụ, và chỉ vẽ lại hàng nào vừa có thùng vỡ. Bóng của chúng nằm sẵn trong nền. Quầng sáng của vụ nổ được làm nhoè ở canvas nhỏ bằng 1/4 rồi phóng lên. Trình duyệt tô một hình trải cả sân rất chậm, nên vụ nổ và bóng dưới chân được tô thành nhiều hình nhỏ.

Giao diện (menu, HUD, nhãn tên) theo kiểu giấy và mực, font JetBrains Mono (giấy phép SIL OFL, kèm trong `web/assets/fonts/`).

Mạng: server giữ trạng thái chuẩn và gửi toàn bộ trạng thái 30 lần/giây kèm `ack` (số thứ tự input cuối đã áp dụng). Client chạy trước server bằng chính bản mô phỏng đó: áp input của mình ngay, khi có snapshot thì lấy trạng thái server làm gốc và chạy lại các input chưa được `ack`. Người chơi khác được đoán bằng input cuối cùng của họ. Sai lệch nhỏ được làm mượt khi vẽ.

Snapshot, input và ping đi qua một data channel WebRTC không giữ thứ tự, không gửi lại (UDP), nên mất một gói không làm cả ván đứng hình chờ gói đó. Thư viện SCTP gốc chờ ít nhất 1 giây sau khi mất gói mới gửi tiếp; bản trong `vendor/` chờ 200–400 ms. Mỗi gói input lặp lại mọi input chưa được `ack` (tối đa 32), và snapshot được nén để vừa một datagram. Đăng nhập, sảnh, bắt tay WebRTC và snapshot cuối ván đi qua WebSocket. Không mở được kênh (trình duyệt không có WebRTC, UDP bị chặn) thì cả ván đi qua WebSocket; kênh đang chơi mà im 1 giây thì client bỏ kênh, chơi tiếp qua WebSocket và thử lại ở ván sau. Server chỉ đưa ra một địa chỉ là địa chỉ mà WebSocket của client đã nối tới (không có STUN/TURN), nên đứng sau reverse proxy thì luôn chơi qua WebSocket.

## Kiểm thử

```sh
cargo test --workspace --exclude bb-client
# Thử trên trình duyệt (cần server đang chạy và playwright-core):
BB_ADDR=127.0.0.1:8090 BB_PASSWORD=test target/release/bb-server &
PLAYWRIGHT=/đường/dẫn/playwright-core node scripts/e2e.mjs http://127.0.0.1:8090 test
```
