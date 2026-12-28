# Nền ngoài sân đấu

Mỗi bản đồ một ảnh phủ trang phía sau khung game: `web/assets/bg/<tên file bản đồ>.webp`, 1920×1080, tối đa 250 KB. Ảnh gốc ở `backdrops/`, webp tối đa 600 KB.

`14-dem-giang-sinh` vẽ bằng code, không qua mô hình: `python3 art-direction/cutout/christmas_backdrop.py`. 13 ảnh còn lại vẽ bằng FLUX.2 klein 4B trên ComfyUI của laptop MSI, chỉ từ chữ, cùng một prompt: diorama 3D hoạt hình mềm (khối tròn, bóng đổ nhẹ, nắng ấm từ góc trên trái) cho hợp với nhân vật 3D, vài thứ lớn dọc hai bên trái phải và ở góc (sân che phần giữa), giữa trống và êm. Game không có khung riêng nên sân và thẻ người chơi đặt thẳng lên ảnh này. Prompt (`BACKDROP`) và cảnh của từng map (`SCENES`: thứ nằm quanh viền, thứ phủ phần giữa) nằm trong `cutout/restyle_klein.py`. Bản Gemini (vẽ tay, nhiều chi tiết, mỗi ảnh một kiểu) và bản vector phẳng sau đó (trông đơn điệu cạnh nhân vật 3D) đều được thay ngày 26/12/2026; vẫn còn trong lịch sử git.

Khung game che phần giữa nên chi tiết nằm ở bốn phía và góc; ảnh phải chịu được `background-size: cover` ở màn 4:3, 21:9 và dọc.

## Làm lại

```sh
ssh -f -N -L 8188:127.0.0.1:8188 admin@100.99.253.79      # ComfyUI ở D:\AI\ComfyUI
cvpy art-direction/cutout/restyle_klein.py backdrops [01 08 …] --seed 7   # → art-direction/build/klein/backdrops/
# xem ảnh; seed khác cho map nào chưa ưng thì ghi vào PICKS["backdrops"] (mặc định lấy seed nhỏ nhất)
cvpy art-direction/cutout/restyle_klein.py pack-backdrops            # → art-direction/backdrops/
python3 art-direction/cutout/gemini_atlas.py backdrops               # → web/assets/bg/
```

Map mới: thêm một dòng vào `SCENES` theo tên file trong `maps/`. Mỗi ảnh khoảng 20–55 giây tuỳ chế độ nguồn của laptop.
