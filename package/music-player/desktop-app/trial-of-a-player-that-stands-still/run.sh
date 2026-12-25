#!/usr/bin/env bash
# Temporary harness: the real player, a sound server and a bus, each held to few processors, several beside each other.
# Usage, on a rented machine as root or with sudo: run.sh <minutes> [compositor renderer: gl or pixman]
set -uo pipefail
minutes="${1:-20}"
renderer="${2:-pixman}"
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
app="$(dirname -- "$here")"
as_root() { if [ "$(id -u)" = 0 ]; then "$@"; else sudo "$@"; fi; }
as_root env DEBIAN_FRONTEND=noninteractive apt-get update -qq
as_root env DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
  build-essential cmake ninja-build clang libclang-dev pkg-config libpipewire-0.3-dev libasound2-dev \
  libwayland-dev libxkbcommon-dev libfontconfig1-dev libfreetype-dev libegl1-mesa-dev libgl1-mesa-dev podman >/dev/null
cd -- "$app" || exit 1
export SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types
cargo build --locked 2>&1 | tail -3
binary="$(cargo build --locked --message-format=json 2>/dev/null | grep '"reason":"compiler-artifact"' | grep -o '"executable":"[^"]*/music-player"' | head -1 | cut -d'"' -f4)"
echo "BINARY $binary"
[ -x "$binary" ] || exit 1
. /etc/os-release
work="$(mktemp -d)"
mkdir -p "$work/out"
cp "$binary" "$work/player"
cp "$here/trial.py" "$here/server.sh" "$work/"
# The image is made by running its base and committing it: this machine refuses the overlay that podman build mounts over its context.
as_root podman rm -f stall-base >/dev/null 2>&1
as_root podman run --name stall-base -v "$here/null-sink.conf:/null-sink.conf:ro" "docker.io/library/$ID:$VERSION_ID" sh -c \
  'apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends dbus pipewire pipewire-bin wireplumber weston gdb libglib2.0-bin ffmpeg python3 xdg-user-dirs util-linux libpipewire-0.3-0 libfontconfig1 libfreetype6 libwayland-client0 libwayland-egl1 libwayland-cursor0 libxkbcommon0 libegl1 libgl1 libegl-mesa0 libgl1-mesa-dri fonts-dejavu-core && mkdir -p /etc/pipewire/pipewire.conf.d && cp /null-sink.conf /etc/pipewire/pipewire.conf.d/50-null-sink.conf' \
  >"$work/image.log" 2>&1 || { tail -30 "$work/image.log"; exit 1; }
as_root podman commit -q stall-base stall-trial >/dev/null || exit 1
as_root podman run --rm stall-trial sh -c 'pipewire --version; wireplumber --version; weston --version' 2>&1 | head -8
deadline=$((SECONDS + minutes * 60))
# One lane per line: processors of the player, processors of the server and bus.
lane() {
  local lane="$1" player_cpus="$2" server_cpus="$3" round=0
  while [ "$SECONDS" -lt "$deadline" ]; do
    round=$((round + 1))
    local run="l$lane-r$round-p$player_cpus-s$server_cpus"
    local out="$work/out/$run"
    mkdir -p "$out" "$work/mp-$run"
    as_root podman run -d --name "srv-$run" --cpus "$server_cpus" --memory 2g --pids-limit 512 \
      -v "$work/mp-$run:/run/mp" -v "$out:/out" -v "$work/server.sh:/server.sh:ro" stall-trial bash /server.sh "$renderer" >/dev/null
    for _ in $(seq 200); do [ -S "$work/mp-$run/wayland-1" ] && [ -S "$work/mp-$run/pipewire-0" ] && break; sleep 0.1; done
    sleep 2
    local root=""
    [ "$(id -u)" = 0 ] || root=sudo
    timeout 400 $root podman run --rm --name "ply-$run" --cpus "$player_cpus" --memory 3g --pids-limit 1024 --cap-add SYS_PTRACE \
      -v "$work/mp-$run:/run/mp" -v "$work/out:/out" -v "$work/player:/player:ro" -v "$work/trial.py:/trial.py:ro" \
      stall-trial python3 /trial.py "$run" >"$out/trial.log" 2>&1
    local code=$?
    as_root podman logs "srv-$run" >"$out/server-container.log" 2>&1
    as_root podman inspect -f 'server still running: {{.State.Running}} exit={{.State.ExitCode}} oom={{.State.OOMKilled}}' "srv-$run" >>"$out/server-container.log" 2>&1
    as_root podman rm -f "ply-$run" "srv-$run" >/dev/null 2>&1
    grep -E '^(OK|STALL|DIED)' "$out/trial.log" || { echo "OTHER run=$run exit=$code"; tail -5 "$out/trial.log"; tail -5 "$out/player.log"; tail -5 "$out/weston.log"; }
    if [ "$code" != 0 ]; then
      grep '^step' "$out/trial.log" | tail -4
      if mkdir "$work/shown-$lane-$((round % 2))" 2>/dev/null; then
        for file in stacks.txt proc.txt; do echo "=== $run $file"; grep -v '^\[New\|^Downloading' "$out/$file" | head -700; done
        echo "=== $run player.log"; tail -100 "$out/player.log" | cut -c1-260
        echo "=== $run server.txt"; grep -E '"state"|"node.name"|"error"|trial-sink|music-player|^S |^[RSIC] ' "$out/server.txt" | tail -40
        tail -n 20 "$out/pipewire.log" "$out/wireplumber.log" "$out/weston.log"
        tail -n 15 "$out/server-container.log"
      fi
    fi
  done
  echo "LANE $lane ran $round rounds"
}
lane 1 0.5 0.5 &
lane 2 1 1 &
lane 3 2 1 &
lane 4 0.5 2 &
lane 5 1 0.5 &
wait
echo "TOTAL ok=$(cat "$work"/out/*/trial.log | grep -c '^OK') stall=$(cat "$work"/out/*/trial.log | grep -c '^STALL') died=$(cat "$work"/out/*/trial.log | grep -c '^DIED') runs=$(ls "$work"/out | wc -l)"
echo "STAGES"; cat "$work"/out/*/trial.log | grep -E '^(STALL|DIED)' | sed 's/run=[^ ]*//' | sed 's/position-[0-9]*/position-N/' | sort | uniq -c
echo ALL_DONE
