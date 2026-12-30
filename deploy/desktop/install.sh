#!/usr/bin/env bash
# Sets the desktop up, or brings it up to date after a change in this folder.
# Run it on the desktop, from a copy of this folder; no root needed.
#   install.sh                       everything but a runner not registered yet
#   RUNNER_TOKEN=… install.sh        registers the runner too
# The secrets are put there by hand, see deploy/README.md.
set -euo pipefail
cd "$(dirname "$0")"

repo=https://github.com/PrimarchDatNT/blast-buddies
runner=2.339.1
runner_sha=54f810059f43463d2caf9d57fec2fc04fab8f57fd207c6d77be57ff7f07ba11f
cloudflared=2026.12.2
cloudflared_sha=758796d8fdea3c095a6899865e50a7a80b99d12d63a6e0e881ac14dcb1da51c2

root=$HOME/blast-buddies
conf=$HOME/.config/blast-buddies
units=$HOME/.config/systemd/user

# download URL SHA256 FILE
download() {
  curl -fsSL --retry 3 -o "$3" "$1"
  echo "$2  $3" | sha256sum --quiet -c
}

mkdir -p "$root"/{bin,runner,app/releases} "$conf" "$units"
chmod 700 "$conf"
for f in server.env tunnel-token; do
  [ -s "$conf/$f" ] || { echo "missing: $conf/$f (deploy/README.md)" >&2; exit 1; }
  chmod 600 "$conf/$f"
done

install -m 755 box.sh "$root/bin/box.sh"
install -D -m 644 box-etc/resolv.conf "$root/bin/box-etc/resolv.conf"
if [ "$("$root/bin/cloudflared" --version 2>/dev/null | awk '{print $3}')" != "$cloudflared" ]; then
  download "https://github.com/cloudflare/cloudflared/releases/download/$cloudflared/cloudflared-linux-amd64" "$cloudflared_sha" "$root/bin/cloudflared.new"
  chmod 755 "$root/bin/cloudflared.new"
  mv "$root/bin/cloudflared.new" "$root/bin/cloudflared"
fi

# the runner brings itself up to date from here on
if [ ! -x "$root/runner/run.sh" ]; then
  download "https://github.com/actions/runner/releases/download/v$runner/actions-runner-linux-x64-$runner.tar.gz" "$runner_sha" "$root/runner.tar.gz"
  tar -xzf "$root/runner.tar.gz" -C "$root/runner"
  rm "$root/runner.tar.gz"
fi
services=(blast-buddies.service blast-buddies-tunnel.service blast-buddies-restart.path)
if [ ! -f "$root/runner/.runner" ] && [ -n "${RUNNER_TOKEN:-}" ]; then
  ACTIONS_RUNNER_INPUT_TOKEN=$RUNNER_TOKEN "$root/bin/box.sh" --rw "$root/runner=/srv/runner" --keep ACTIONS_RUNNER_INPUT_TOKEN -- \
    /srv/runner/config.sh --unattended --replace --url "$repo" --name desktop --no-default-labels --labels blast-buddies
fi
if [ -f "$root/runner/.runner" ]; then
  services+=(blast-buddies-runner.service)
else
  echo "the runner is not registered: run again with RUNNER_TOKEN"
fi

install -m 644 ./*.service ./*.path "$units/"
systemctl --user daemon-reload
systemctl --user enable --quiet "${services[@]}"
systemctl --user restart "${services[@]}"
systemctl --user --no-pager --plain list-units --all 'blast-buddies*'
