#!/bin/sh
# Temporary runner for the waiting picker server measurement on a rented Ubuntu machine.
set -eu

echo "=== setup: apt packages"
export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get --option Acquire::Retries=2 --yes --no-install-recommends install \
  libwayland-dev libxkbcommon-dev libdrm-dev libglvnd-dev libegl-dev libgles-dev \
  libglib2.0-dev libfontconfig1-dev libfreetype-dev libsqlite3-dev \
  dbus dbus-daemon at-spi2-core fonts-dejavu-core clang libclang-dev pkg-config util-linux procps

echo "=== setup: build nested compositor and browser selector"
(cd package/nested-wayland-session/cli && cargo build --release --locked)
(cd package/browser-selector/desktop-app && cargo build --release --locked)

echo "=== setup: filesystems"
findmnt --noheadings --output FSTYPE,OPTIONS / || true
lsblk --output NAME,SIZE,TYPE,FSTYPE,MOUNTPOINTS || true
cat /proc/swaps

echo "=== setup: swap"
if [ -z "$(swapon --show --noheadings)" ]; then
  rm --force /root/wq-swapfile
  fallocate --length 2G /root/wq-swapfile
  chmod 600 /root/wq-swapfile
  mkswap /root/wq-swapfile
  if ! swapon /root/wq-swapfile; then
    echo "swapfile refused; trying a dd-written file"
    rm --force /root/wq-swapfile
    dd if=/dev/zero of=/root/wq-swapfile bs=1M count=2048 status=none
    chmod 600 /root/wq-swapfile
    mkswap /root/wq-swapfile
    if ! swapon /root/wq-swapfile; then
      echo "swapfile still refused; trying a loop device over it"
      modprobe loop || true
      loop_device=$(losetup --find --show /root/wq-swapfile)
      mkswap "$loop_device"
      swapon "$loop_device"
    fi
  fi
fi
swapon --show
cat /proc/swaps

echo "=== measure"
python3 package/browser-selector/desktop-app/doc/measure_waiting_server.py --repo "$(pwd)"
