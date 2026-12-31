# Jetpack: bay xuyên trong map — thiết kế

> Đã bỏ khỏi game ngày 31/12/2026: thừa, vì đã có máy bay. Luật bay ở đây vẫn là luật của máy bay.

## Ý định

Một item hiếm cho pha thoát hiểm và đánh úp kiểu mới: nhặt được thì bay xuyên tường, thùng, bom trong một lúc, vẫn đặt bom được. Bay không làm người chơi miễn nhiễm: trúng lửa hay chạm quái thì mất jetpack, như khiên (chủ repo chốt: "chỉ mất cánh như khiên").

## Mục tiêu

- Item `Jetpack` rơi từ thùng và quái, ở cả đối kháng và đánh boss, hiếm như dịch chuyển (3/100).
- Nhặt là bay ngay, xăng 10 giây (600 tick); nhặt thêm thì đổ đầy lại.
- Khi bay:
  - đi xuyên tường, thùng, bom, chỗ trống của tầng 2; không ra ngoài sân;
  - không đá bom, không đổi tầng qua cầu thang hay hố;
  - vẫn nhặt item, vẫn trúng lửa, quái, lửa máy bay như người đi bộ;
  - đặt bom được khi ở trên ô sàn thường (luật cũ của `place_bomb`).
- Trúng lửa, chạm quái, trúng gai băng khi bay: mất jetpack, được 1,5 giây không bị gì (`INVULN_TICKS`), khiên còn nguyên.
- Hết xăng hay mất jetpack: rơi xuống chỗ đang ở nếu đứng được, không thì ô gần nhất của tầng mình đứng được (ưu tiên ô không cháy).
- Bot nhặt jetpack, bay tắt qua tường tới đích, không để hết xăng giữa tường, vẫn né lửa.
- Vẽ: icon jetpack cùng lối icon cũ; nhân vật bay nâng 16 px, bóng dưới đất, jetpack sau lưng có lửa phụt; HUD có icon jetpack kèm vạch xăng, 3 giây cuối nhấp nháy. Tiếng: nhặt như món hiếm, mất jetpack như vỡ khiên, hết xăng như bom đáp.

## Không làm

- Không lên tầng trời; trời vẫn để dành cho máy bay.
- Không bật/tắt bằng phím riêng.
- Không đổi luật của các món khác.

## Ràng buộc

- Sim tất định, chỉ số nguyên. Ván mẫu: phần cơ chế không đổi dòng nào khi chưa có jetpack rơi; khi thêm vào bảng rơi đồ thì mọi map đổi, ghi lại một lần có lý do.
- `PROTOCOL` lên 19 (Player có trường mới). Snapshot lớn nhất dưới 1100 byte.
- Ảnh mẫu của mọi map không đổi (jetpack chỉ vẽ khi đang bay).
- Không thêm cảnh báo clippy; không chạy `cargo fmt`.

## Cách làm (đã chốt)

- `Item::Jetpack` thêm cuối enum (giữ số của item cũ). `Player.wings: u16`: tick bay còn lại.
- Bay = `solid_for` chỉ chặn ngoài sân; di chuyển vẫn theo làn như cũ.
- Trúng đòn khi bay: `wings` về 1, hạ cánh ở tick sau (`land`); nhờ vậy `Player::hit` không cần biết bàn chơi.
- Dấu vân tay ván mẫu thêm `wings` nhưng bỏ qua khi bằng 0, nên ván mẫu cũ khớp tới khi item được rơi.

## Để lại cho người làm

Hình jetpack và lửa, màu icon, cách bot tính xăng; thứ tự vẽ người đang bay trên tường.
