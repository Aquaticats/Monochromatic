#!/usr/bin/env bash
# The bus, the sound server and a headless compositor, in one container of their own.
export XDG_RUNTIME_DIR=/run/mp DBUS_SESSION_BUS_ADDRESS=unix:path=/run/mp/bus
mkdir -p /run/mp
dbus-daemon --session --address=unix:path=/run/mp/bus --nofork &
sleep 1
pipewire >/out/pipewire.log 2>&1 &
sleep 1
wireplumber >/out/wireplumber.log 2>&1 &
(WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman sway --unsupported-gpu >/out/sway.log 2>&1; echo "sway ended with $?" >>/out/sway.log) &
wait
