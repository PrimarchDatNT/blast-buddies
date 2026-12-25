# Việc đang dở

Cập nhật 25/12/2026. Xong mục nào thì xoá mục đó; hết việc thì xoá file này.

## Nền ngoài sân cho từng map: còn 5/9 ảnh

Code đã xong và nằm trên `main`: trang tự tải `web/assets/bg/<tên file map>.webp` của map đang chọn, chưa có ảnh thì giữ nền giấy kem. Thêm ảnh **không phải sửa code**.

| Map | File ảnh | Tình trạng |
|---|---|---|
| 01 Đồng Cỏ Nắng | `01-dong-co-nang.webp` | xong |
| 02 Hồ Băng | `02-ho-bang.webp` | **chưa có** |
| 03 Xưởng Bánh Răng | `03-xuong-banh-rang.webp` | **chưa có** |
| 04 Hang Núi Lửa | `04-hang-nui-lua.webp` | **chưa có** |
| 05 Cảng Băng Trôi | `05-cang-bang-troi.webp` | **chưa có** |
| 06 Rừng Rậm | `06-rung-ram.webp` | **chưa có** |
| 07 Đền Rừng Cổ | `07-den-rung-co.webp` | xong |
| 08 Hồ Hoa Súng | `08-ho-hoa-sung.webp` | xong |
| 09 Sa Mạc Xương Rồng | `09-sa-mac-xuong-rong.webp` | xong |

Cách làm mỗi ảnh:

1. Lấy khung prompt và cảnh của map trong `art-direction/PROMPTS-BACKDROPS.md`, gửi Gemini kèm `art-direction/backdrops/09-sa-mac-xuong-rong.webp` làm Image 1 (ảnh mẫu phong cách).
2. Lưu ảnh gốc dạng webp, tối đa 600 KB, vào `art-direction/backdrops/` với đúng tên file ở bảng trên.
3. Chạy `python3 art-direction/cutout/gemini_atlas.py backdrops` (cần Pillow). Script cắt về 1920×1080, hạ độ rực nếu quá tay và nén dưới 250 KB vào `web/assets/bg/`.
4. Mở game, chọn map đó và xem ở màn 16:9, 4:3, 21:9 và màn dọc.

Ảnh đạt khi:

- Chi tiết nằm ở bốn phía và góc, giữa trống; không có chữ, nhân vật, bom hay vật giống item.
- Dịu hơn sân đấu. Riêng 04: dung nham chỉ ở sát rìa và tối, vệt nổ và ô cảnh báo đỏ trong sân phải là thứ sáng nhất màn hình.
- 02 khác hẳn 05 (hồ đóng băng, rừng thông so với biển, tảng băng trôi, cầu cảng); 06 khác hẳn 07 (tán rừng so với phế tích đá).

## Kiểm lại khi đủ ảnh

- [ ] Đo fps có nền và không có nền, lúc máy rảnh, ở cỡ màn lớn. Chưa đo phần nền ngoài.
- [ ] Đo lại fps Hồ Hoa Súng và Sa Mạc Xương Rồng lúc máy rảnh: lần đo 25/12 máy đang bận, được 42–60.
- [ ] Người thật chơi thử hai map mới, và hai chiêu boss mới (cua băng, báo hoa mai): tới giờ mới thử bằng bot.
