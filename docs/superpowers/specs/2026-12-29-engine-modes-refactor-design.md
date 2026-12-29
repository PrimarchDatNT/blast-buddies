# Engine: mỗi mode một khối luật (thiết kế ngắn)

Ngày 29/12/2026. Người duyệt: chủ repo ("ok làm đi").

## Vì sao

Chủ repo muốn thêm mode mới nhanh (hero survival, nhân vật cưỡi máy bay, …)
mà không làm hỏng hai mode đang có (đối kháng, đánh boss).

Hiện luật riêng của mỗi mode nằm rải rác khoảng 60 chỗ:
- trong sim: hết ván, tỉ lệ item, đợt quái, bot nhắm ai;
- trong client: HUD, menu, âm thanh;
- trong server: phòng chơi.

Mọi mode dùng chung một `State`, các hệ chạy theo một thứ tự cố định trong
`step`. Thêm mode thứ ba nghĩa là sửa tất cả những chỗ đó.

## Mục tiêu

- Mỗi mode là một khối luật riêng: bắt đầu ván, việc mỗi nhịp (thả quái, sự
  kiện), tỉ lệ item, điều kiện thắng thua, mục tiêu của bot, thông tin cho HUD.
  Mode mới = thêm một khối, không sửa luật của mode khác.
- Tách trạng thái ván:
  - phần chung: sân, bom, nhân vật, lửa;
  - phần riêng của mode: đợt quái, boss, …;
  - sự kiện như dội bom, thả quà: do mode chọn bật.
- Chia nhỏ phần vẽ của client (`render.rs`, 4400 dòng) theo từng thứ (sân, lửa,
  HUD, máy bay, …). HUD riêng của mode nằm cạnh luật của mode đó.
- Sau khi xong mới làm mode hero survival, rồi nhân vật cưỡi máy bay. Hai việc
  này có thiết kế riêng, hỏi chủ repo cách chơi trước khi làm.

## Không làm (trong đợt refactor)

- Không đổi cách chơi. Mỗi bước, cùng seed và cùng input phải ra đúng từng
  tick như trước.
- Không đổi hình ảnh, âm thanh hay giao thức mạng, trừ khi bắt buộc. Nếu phải
  đổi, ghi rõ.
- Chưa thêm mode mới.

## Phản mục tiêu

Coi là hỏng, dù code chạy, nếu:
- ván đấu cũ chạy lại ra khác;
- bot chơi khác;
- khung hình rớt;
- gộp vào `main` làm hỏng việc DuongVH đang làm.

## Ràng buộc

- Sim chạy trên cả server lẫn client (client đoán trước). Luật phải tất định:
  không HashMap duyệt theo thứ tự ngẫu nhiên, không float khác máy.
- Đổi sim thì phải khởi động lại server 8081; đá người đang chơi ra, nên báo
  trước.
- DuongVH sửa cùng các file lõi gần như mỗi ngày.
  - Mỗi bước làm trên nhánh riêng, nhỏ, gộp sớm.
  - Trước khi gộp phải kéo `main` mới nhất, chạy lại toàn bộ test và ván mẫu.
  - Báo DuongVH trước khi gộp.
- Commit và push chỉ khi chủ repo bảo.

## Các cách đã cân nhắc

1. **Refactor từng bước, giữ hành vi y nguyên, có ván mẫu để so** (đã chọn).
   Chậm hơn một chút, nhưng mỗi bước kiểm chứng được và gộp được ngay, ít đụng
   việc của DuongVH.
2. **Viết lại engine mới bên cạnh rồi chuyển hẳn.** Sạch hơn trên giấy, nhưng
   lâu mới gộp được, lệch xa với `main` đang thay đổi mỗi ngày, rủi ro chơi
   khác đi.
3. **Thêm mode mới ngay bằng các nhánh if như hiện nay.** Nhanh nhất cho mode
   thứ ba, nhưng đi ngược mục tiêu: mỗi mode sau càng khó.

## Cách làm đã chốt

1. **Ván mẫu (golden replay).**
   - Ghi một loạt ván: đủ mọi map và cả hai mode, có bot, nhiều seed. Lưu
     input và mã băm (hash) của `State` theo từng tick.
   - Test chạy lại phải ra đúng hash.
   - Đây là lưới an toàn cho mọi bước sau.
2. **Khối luật cho mode.**
   - Đưa luật đang rải rác của đối kháng và đánh boss vào hai module riêng,
     sau một giao diện chung.
   - Sim, bot, client và server hỏi mode qua giao diện đó, thay vì so
     `Mode::Battle` / `Mode::Boss`.
3. **Tách trạng thái.**
   - Phần riêng của mode thành dữ liệu của mode.
   - Dội bom và thả quà thành sự kiện mode bật hoặc tắt.
4. **Chia `render.rs`** theo từng phần, không đổi một điểm ảnh nào. Kiểm bằng
   chụp màn hình so trước và sau.

## Để người làm tự quyết

- Dạng của giao diện mode (trait hay enum dispatch), tên module, thứ tự chia
  file vẽ.
- Cách băm `State` cho ván mẫu.
- Bước nào gộp chung một nhánh.
