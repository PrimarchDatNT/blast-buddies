#!/usr/bin/env bash
# Puts a packed release in place on the desktop and waits until the server
# runs it; if it does not come up, goes back to the one before.
# Runs in the runner's box (deploy/desktop/box.sh), which cannot restart
# anything itself: touching `restart` makes systemd do it.
#   deploy.sh release.tar.gz
set -euo pipefail
pack=$(readlink -f "$1")
cd "${BB_APP:-/srv/app}"
url=http://127.0.0.1:${BB_PORT:-18200}/version.txt
name=${GITHUB_SHA:?}-${GITHUB_RUN_ID:?}.${GITHUB_RUN_ATTEMPT:?}

# Makes release $1 the current one and waits for the server to say it runs it.
switch() {
  ln -sfn "releases/$1" next
  mv -T next current
  touch restart
  for _ in {1..30}; do
    sleep 1
    [ "$(curl -fsS -m 2 "$url" 2>/dev/null)" = "$1" ] && return 0
  done
  return 1
}

old=$(basename "$(readlink current || true)")
mkdir -p "releases/$name"
tar -xzf "$pack" -C "releases/$name"
echo "$name" > "releases/$name/web/version.txt"

if switch "$name"; then
  echo "running $name"
else
  echo "::error::$name did not come up"
  if [ -n "$old" ] && switch "$old"; then
    echo "back on $old"
  else
    echo "::error::nothing is running"
  fi
  rm -r "releases/${name:?}"
  exit 1
fi

# keep this one and the two before it
find releases -mindepth 1 -maxdepth 1 -type d ! -name "$name" -printf '%T@ %f\n' | sort -rn | tail -n +3 | while read -r _ gone; do
  rm -r "releases/${gone:?}"
done
