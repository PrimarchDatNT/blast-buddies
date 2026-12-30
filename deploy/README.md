# Deploy lên desktop

Push lên nhánh `datnt_store` là game trên desktop tự cập nhật:

```sh
git switch datnt_store && git merge main && git push
```

1. Máy của GitHub chạy test và build server + client (`.github/workflows/deploy.yml`). Hỏng ở bước này thì desktop không bị đụng tới.
2. Runner trên desktop tải gói đã build về, giải nén vào `~/blast-buddies/app/releases/`, đổi `current` sang bản mới rồi chờ server trả đúng tên bản ở `/version.txt`. Sau 30 giây không lên thì quay về bản trước và báo đỏ (`deploy.sh`). Giữ 3 bản gần nhất.

Người đang chơi bị ngắt lúc server khởi động lại, nên đừng deploy giữa ván.

Đường đi của người chơi: `*.workers.dev` → Worker `play` (`worker/`) → Workers VPC → Cloudflare Tunnel `blast-buddies` → `127.0.0.1:18200` trên desktop. Không mở cổng nào trên router. File của trang (ảnh, wasm, nhạc) thì Worker giữ bản sao trên Cloudflare (KV, khoá là mã băm nội dung) nên chỉ đi qua tunnel một lần. Đường từ người chơi tới `*.workers.dev` có thể rất chậm (đo được 0,1–0,7 MB/s ở nơi `*.pages.dev` được 4–7), nên ảnh, nhạc và font còn nằm trên Cloudflare Pages (`worker/art.sh`), Worker chuyển hướng người chơi sang đó; file Pages chưa có, hoặc trình duyệt không tải được ở đó (`?here`), thì lấy từ KV. Danh sách file và mã băm là `files.json`, CI tạo lúc đóng gói; bản cũ không có danh sách thì mọi thứ đi thẳng tới desktop. Header `x-from` cho biết file đến từ `kv` hay `desktop`. UDP (WebRTC) không đi qua tunnel được, nên ván online chạy bằng WebSocket.

## Trên desktop

Mọi thứ là service của user, không cần root, tự chạy khi máy bật:

| Service | Việc |
| --- | --- |
| `blast-buddies` | server game |
| `blast-buddies-tunnel` | `cloudflared` |
| `blast-buddies-runner` | GitHub Actions runner, nhãn `blast-buddies` |
| `blast-buddies-restart.path` | khởi động lại server khi có bản mới |

```sh
systemctl --user status 'blast-buddies*'
journalctl --user -u blast-buddies -f
```

- Mật khẩu vào chơi: `BB_PASSWORD=` trong `~/.config/blast-buddies/server.env`, sửa xong `systemctl --user restart blast-buddies`.
- Quay về một bản cũ: `cd ~/blast-buddies/app && ln -sfn releases/TÊN next && mv -T next current && touch restart`.
- Push rồi mà bản mới không lên, job `deploy` cứ `queued`: runner đang offline. Xem `gh api repos/PrimarchDatNT/blast-buddies/actions/runners`, rồi trên desktop `journalctl --user -u blast-buddies-runner -n 30`. Runner lên lại là tự cài bản đang chờ (GitHub giữ 24 giờ).
- Sửa gì trong `desktop/` thì chép thư mục đó sang desktop rồi chạy lại `install.sh`. CI cố ý không làm việc này.
- Sửa `worker/` thì chạy `npx wrangler@4 deploy` trong thư mục đó.
- Đổi ảnh, nhạc, font thì chạy `deploy/worker/art.sh TÊN_PROJECT_PAGES` trước khi deploy. Quên thì file mới vẫn chạy, chỉ tải chậm. Địa chỉ của project Pages là secret `ART` của Worker (`npx wrangler@4 secret put ART`, dạng `https://….pages.dev`, không có `/` ở cuối). Project tạo một lần, trong một thư mục trống: `npx wrangler@4 pages project create TÊN --production-branch main --force`; thiếu `--force` mà lệnh do agent chạy thì wrangler tạo một Worker ở `*.workers.dev`, đúng chỗ chậm.

## Vì sao khoá chặt

Repo này public mà runner là máy cá nhân, nên có hai lớp chặn. **Gỡ lớp nào cũng phải nghĩ kỹ.**

- Luật Actions của repo (Settings → Actions → Policies): chỉ `PrimarchDatNT`, chỉ bằng `push`. PR của ai cũng không chạy được gì. Muốn thêm CI cho PR hay cho người khác tự deploy thì phải sửa luật này; job cho PR phải chạy trên máy GitHub.
- `desktop/box.sh`: runner và server chạy trong hộp, không thấy thư mục home, không thấy tiến trình khác, không vào được localhost, LAN hay Tailscale của desktop.

## Cài lại từ đầu

1. Tạo tunnel, lưu token vào `~/.config/blast-buddies/tunnel-token`; viết `~/.config/blast-buddies/server.env`.
2. `npx wrangler@4 vpc service create blast-buddies --type http --tunnel-id ID --ipv4 127.0.0.1 --http-port 18200`, ghi id vào `worker/wrangler.jsonc`, rồi `npx wrangler@4 deploy`.
3. Lấy token runner: `gh api -X POST repos/PrimarchDatNT/blast-buddies/actions/runners/registration-token --jq .token`.
4. Trên desktop: `RUNNER_TOKEN=… desktop/install.sh`.
