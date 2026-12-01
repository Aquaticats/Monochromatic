#!/bin/sh
# What a start folder candidate that another account owns makes the shadow do.
#
# Run as root inside one container, with a second account (1001) that owns candidate folders.
# The searcher is root, which may write in another account's 0700 folder, so `mkdir` answers EEXIST
# and the code goes on to its check instead of falling through on a permission error.
#
# Three arms, each in a folder of its own so nothing is ever deleted:
#   foreign-0700  the candidate is owned by 1001 and mode 0700   (the defect)
#   foreign-0777  the candidate is owned by 1001 and mode 0777   (the control: refused before the change too)
#   own-0700      the candidate is owned by root and mode 0700   (the control: used before the change too)
#
# Each arm starts a shadowed `grep` that blocks on a FIFO, so the start folder is still there to be
# counted while the tool runs. A start that replaces the shadow's process cannot remove its folder,
# which is why the folder is the evidence.
#
# Usage, from the folder that holds the binary and this script, on a host with podman:
#   podman run --rm --pull=never --network=none --cpus=1 --memory=512m --pids-limit=256 \
#     --blkio-weight=10 -v <this folder>:/probe-script:ro \
#     -v <this folder>/search-shadow:/opt/probe/search-shadow:ro \
#     localhost/monochromatic/search-shadow-test:latest sh /probe-script/what-a-foreign-owned-start-folder-does.sh
set -eu
BIN=/opt/probe/search-shadow
WORK=/probe
mkdir --parents "$WORK/bin"
ln --symbolic "$BIN" "$WORK/bin/rg"
ln --symbolic "$BIN" "$WORK/bin/grep"

# What: one arm. $1 is the arm's folder, $2 the owner of the candidate, $3 its mode.
arm() {
  folder=$1
  owner=$2
  mode=$3
  home="$folder/home"
  tmp="$folder/tmp"
  mkdir --parents "$home" "$tmp"
  chown 0:0 "$home"
  # What: the next candidate the code tries is `$HOME/.cache`, which it makes the folder in but does
  # not make itself, so it exists here.
  mkdir --parents "$home/.cache"
  chown 0:0 "$home/.cache"
  chmod 0700 "$home/.cache"
  chown 0:0 "$tmp"
  chmod 0700 "$tmp"
  candidate="$tmp/monochromatic-shadow-start-names-0"
  mkdir --parents "$candidate"
  chown "$owner:$owner" "$candidate"
  chmod "$mode" "$candidate"
  mkfifo "$folder/in"
  printf '%s\n' "--- $folder"
  stat --format='candidate owner=%u mode=%a' "$candidate"
  setpriv --reuid=0 --regid=0 --clear-groups -- env \
    --unset=XDG_RUNTIME_DIR --unset=DBUS_SESSION_BUS_ADDRESS \
    HOME="$home" PATH="$WORK/bin:/usr/bin:/bin" TMPDIR="$tmp" \
    sh -c "exec 3<>$folder/in; exec grep needle <&3" &
  searched=$!
  sleep 1
  printf 'start folders inside the candidate: %s\n' "$(find "$candidate" -mindepth 1 -maxdepth 1 -name 'start-*' 2>/dev/null | wc --lines)"
  printf 'what the candidate holds: %s\n' "$(find "$candidate" -mindepth 1 -maxdepth 2 2>/dev/null | tr '\n' ' ')"
  printf 'start folders under the account cache: %s\n' "$(find "$home/.cache" -mindepth 1 -maxdepth 2 -name 'start-*' 2>/dev/null | wc --lines)"
  printf 'what the account cache holds: %s\n' "$(find "$home/.cache" -mindepth 1 -maxdepth 3 2>/dev/null | tr '\n' ' ')"
  kill "$searched" 2>/dev/null || true
  wait "$searched" 2>/dev/null || true
}

arm "$WORK/foreign-0700" 1001 0700
arm "$WORK/foreign-0777" 1001 0777
arm "$WORK/own-0700" 0 0700

printf 'kernel: '
uname --release
printf 'shadow: '
"$BIN" --version
