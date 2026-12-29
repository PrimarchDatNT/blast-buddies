#!/usr/bin/env bash
# Runs a command shut in. It sees the system's programs and the folders it is
# given, and nothing else of the disk; no process but its own; and of the
# network only the internet: not this machine's localhost, the LAN or the
# tailnet, where being this machine is enough to be let in. Needs no root.
#   box.sh [--ro DIR=AT] [--rw DIR=AT] [--keep VAR] [--serve PORT] [--reach PORT] -- COMMAND...
#   --keep   an environment variable the command gets to see
#   --serve  a port the command listens on, reachable on this machine's localhost
#   --reach  a port of this machine's localhost the command may connect to
set -euo pipefail

mounts=() keep=" LANG TZ " serve=none reach=none
while [ "$1" != -- ]; do
  case $1 in
    --ro) mounts+=(--ro-bind "${2%%=*}" "${2#*=}") ;;
    --rw) mounts+=(--bind "${2%%=*}" "${2#*=}") ;;
    --keep) keep+="$2 " ;;
    --serve) serve=127.0.0.1/$2 ;;
    --reach) reach=$2 ;;
    *) echo "box.sh: unknown option $1" >&2; exit 2 ;;
  esac
  shift 2
done
shift

for v in $(compgen -e); do
  [[ $keep == *" $v "* ]] || unset "$v"
done
export PATH=/usr/bin HOME=/tmp/home

# Its own addresses, so that the LAN is not next door; then no way to any
# private range. The command has no rights over these routes.
# shellcheck disable=SC2016
exec pasta --quiet --ipv4-only --config-net --no-map-gw --host-lo-to-ns-lo \
  --address 10.0.2.15 --netmask 24 --gateway 10.0.2.2 \
  -t "$serve" -u none -T "$reach" -U none -- \
  bash -euc '
    for net in 10.0.0.0/8 100.64.0.0/10 169.254.0.0/16 172.16.0.0/12 192.168.0.0/16; do
      ip route add unreachable "$net"
    done
    exec bwrap "$@" 3< <(echo "nameserver 1.1.1.1"; echo "nameserver 8.8.8.8")
  ' box \
  --unshare-user --uid 1000 --gid 1000 --unshare-pid --unshare-ipc --unshare-uts --die-with-parent --new-session \
  --ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/bin /sbin --symlink usr/lib /lib --symlink usr/lib /lib64 \
  --ro-bind /etc /etc --ro-bind-data 3 /etc/resolv.conf \
  --proc /proc --dev /dev --tmpfs /tmp --dir /tmp/home --tmpfs /run \
  "${mounts[@]}" -- "$@"
