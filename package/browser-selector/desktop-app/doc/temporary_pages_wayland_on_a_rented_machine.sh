#!/bin/sh
# Temporary diagnostic runner for the page wayland test on a rented machine.
set -eu
if [ -z "$(swapon --show --noheadings)" ]; then
  rm --force /root/pages-swapfile
  fallocate --length 2G /root/pages-swapfile || dd if=/dev/zero of=/root/pages-swapfile bs=1M count=2048 status=none
  chmod 600 /root/pages-swapfile
  mkswap /root/pages-swapfile
  if ! swapon /root/pages-swapfile; then
    modprobe loop || true
    loop_device=$(losetup --find --show /root/pages-swapfile)
    mkswap "$loop_device"
    swapon "$loop_device"
  fi
fi
if [ ! -f /sys/fs/cgroup/cgroup.controllers ]; then
  mount --types cgroup2 cgroup2 /sys/fs/cgroup
fi
(cd package/nested-wayland-session/cli && cargo build --release)
(cd package/browser-selector/desktop-app && cargo build --release)
(cd package/browser-selector/desktop-app && cargo nextest run --release --test picker_in_a_nested_wayland_session --run-ignored ignored-only server_pages_in_memory --no-capture)
