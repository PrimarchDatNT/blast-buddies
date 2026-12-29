# Mô hình 4 tầng (thiết kế)

Ngày 29/12/2026. Chủ repo duyệt bằng "ok làm đi".

## Vì sao

Chủ repo muốn engine có mô hình thế giới nhiều tầng, như 3D nhưng vẫn giữ
góc nhìn hiện tại (từ trên xuống, chếch 3/4). Đây là nền cho các mode sau:
cưỡi máy bay, chui hầm, cầu và sàn tầng 2.

Lần này chỉ dựng khung. Cách chơi riêng của từng tầng làm sau.

## Bốn tầng

Theo thứ tự từ dưới lên:

1. **Dưới lòng đất:** đường hầm trong đá.
2. **Mặt đất:** sân như mọi map hiện nay.
3. **Tầng 2:** sàn nổi, có tường và thùng của riêng nó; chỗ không có sàn là khoảng trống.
4. **Trên trời:** thoáng, chỉ có mây trôi trang trí. Chưa có vật nào lên được; để dành cho máy bay.

## Mục tiêu

- **Mỗi vật biết mình ở tầng nào:** nhân vật, bom, item, lửa. Quái, đợt dội bom và thả quà vẫn chỉ ở mặt đất.
- **Map khai thêm tầng khi cần.**
  - File map có thể thêm lưới `[under]` và `[upper]`.
  - Map không khai thì chơi y như hiện nay, từng tick; ván mẫu phải chứng minh.
- **Luật mặc định theo tầng:**
  - đi và va chạm chỉ trong tầng của mình;
  - bom đặt ở tầng của người đặt;
  - lửa lan trong tầng đó và chỉ trúng vật cùng tầng;
  - item nằm và được nhặt trong tầng của nó;
  - khoảng trống ở tầng 2 chặn bước đi như tường, và chặn lửa.
- **Chuyển tầng:**
  - ô cầu thang nối mặt đất với tầng 2;
  - ô hố nối mặt đất với hầm;
  - bước vào ô đó thì sang tầng bên kia, đứng yên thì không đổi tầng.
- **Bot:** biết né lửa theo tầng, biết tìm đường qua cầu thang và hố để tới người hoặc thùng ở tầng khác.
- **Cách vẽ:**
  - giữ góc nhìn hiện tại;
  - tầng 2 vẽ nổi cao, có bóng đổ, mờ đi chỗ có nhân vật mặt đất đứng dưới;
  - hầm chỉ hiện khi nhân vật của người chơi đang ở dưới: mặt đất tối đi, hầm hiện rõ;
  - trên trời có mây trôi, đổ bóng xuống đất;
  - vật ở tầng nào vẽ ở độ cao của tầng đó.
- **Map thử:** thêm một map đối kháng có đủ hầm, mặt đất và tầng 2, chơi offline với bot được.
- **Mạng:** gói snapshot của mọi map, kể cả map thử, vẫn vừa một gói UDP (dưới 1100 byte). Tăng số phiên bản giao thức.

## Không làm (lần này)

- Chưa có nước.
- Chưa có cách lên trời; máy bay để mode sau.
- Quái và boss chưa đi tầng khác mặt đất.
- Chưa làm gửi phần thay đổi (delta snapshot), trừ khi gói vượt giới hạn.

## Phản mục tiêu

Coi là hỏng, dù code chạy, nếu:
- map cũ chơi khác đi hoặc trông khác đi;
- bot đứng đơ hay tự sát ở map nhiều tầng;
- khung hình rớt;
- gói snapshot vượt một gói UDP.

## Ràng buộc

- Sim tất định, chạy chung trên server và client.
- Không chạy `cargo fmt`, vì repo không theo rustfmt.
- Đổi sim thì phải khởi động lại 8081; báo trước.
- DuongVH sửa cùng repo. Làm trên nhánh riêng, kéo `main` trước khi gộp.
- Commit cục bộ trên nhánh được phép. Push và gộp `main` chờ chủ repo bảo.

## Các cách đã cân nhắc

1. **Mảng theo ô xếp chồng theo tầng, mặt đất ở chỗ đầu tiên** (đã chọn).
   - `tiles`, `items` và ba mảng lửa dài `4 × CELLS`; mặt đất chiếm `0..CELLS` như hiện nay.
   - Mọi code cũ đọc ô mặt đất vẫn đúng. Code mới đọc tầng khác qua `lidx(layer, x, y)`.
   - Phần tầng không dùng toàn số 0, và giao thức vốn nén các dải số 0, nên gói tin gần như không lớn thêm.
2. **Mỗi tầng một `Board` riêng.** Gọn trên giấy, nhưng phải sửa hết khoảng 270 chỗ đang đọc mảng ô. Rủi ro lớn và đụng việc của DuongVH.
3. **Tầng chỉ là độ cao để vẽ, luật vẫn một mặt phẳng.** Không đáp ứng "va chạm và lửa theo tầng".

## Cách làm đã chốt

**Kiểu tầng:**
- `enum Layer { Ground, Under, Upper, Sky }`. Thứ tự lưu: mặt đất ở chỗ 0. Thứ tự vẽ là Under, Ground, Upper, Sky.
- `LAYERS = 4`, và `lidx(layer, tx, ty) = slot(layer) * CELLS + idx(tx, ty)`.

**Ô:**
- `Tile` thêm `Void`, `Stairs` và `Hole`, đặt sau các biến thể cũ để `Floor` vẫn là 0.
- `State` thêm `levels`: bitmask các tầng map dùng.
- Map không khai tầng thì phần tầng khác toàn `Floor` và không ai vào được.

**Vật:** `Player`, `Bomb` thêm `layer`. Item và lửa theo chỉ số ô có tầng.

**File map:**
- Sau 15 dòng mặt đất, có thể có `[under]` rồi 15 dòng, `[upper]` rồi 15 dòng.
- Ký tự:
  - mặt đất: thêm `H` cầu thang, `O` hố;
  - hầm: `#` đá, `_` đường hầm, `O` hố, `X` thùng;
  - tầng 2: khoảng trắng là trống, `=` sàn, `#` tường, `X` thùng, `.` sàn có thể có thùng, `H` cầu thang.
- `build.rs` kiểm tra:
  - mỗi `H` có ở cả mặt đất và tầng 2, mỗi `O` có ở cả mặt đất và hầm;
  - mỗi `H` và `O` có lối đi ra ở cả hai bên.

**Ván mẫu:**
- Dấu vân tay chuyển sang hàm chiếu, liệt kê từng trường đang có của `Player`, `Bomb` và `Monster`, và chỉ phần mặt đất của các mảng ô.
- Phần tầng chỉ được thêm vào khi khác mặt đất, nên map cũ giữ nguyên dấu vân tay qua mọi task.
- Ghi lại file mẫu một lần ở task đầu, khi code chưa đổi.

**Vẽ:**
- Mỗi tầng khác mặt đất vẽ bằng một bản sao của trạng thái, trong đó mảng của tầng đó đặt vào chỗ mặt đất. Cách này giống cách vừa dùng để vẽ lửa dội bom thành vụ nổ.
- Vẽ dời theo độ cao của tầng, nên dùng lại được toàn bộ code vẽ sàn, khối, bom, lửa, item.

## Để người làm tự quyết

- Độ cao vẽ của mỗi tầng; độ mờ và độ tối.
- Tên, theme và bố cục của map thử.
- Cách chia việc tìm đường của bot.
- Cách nén nếu gói tin to ra.
