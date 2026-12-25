#!/usr/bin/env bash
# The bus, the sound server and a headless compositor, in one container of their own.
renderer="${1:-pixman}"
export XDG_RUNTIME_DIR=/run/mp DBUS_SESSION_BUS_ADDRESS=unix:path=/run/mp/bus
mkdir -p /run/mp
dbus-daemon --session --address=unix:path=/run/mp/bus --nofork &
sleep 1
pipewire >/out/pipewire.log 2>&1 &
sleep 1
wireplumber >/out/wireplumber.log 2>&1 &
weston --backend=headless --renderer="$renderer" --socket=wayland-1 --idle-time=0 >/out/weston.log 2>&1 &
wait
