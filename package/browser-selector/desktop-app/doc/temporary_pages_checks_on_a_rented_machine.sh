#!/bin/sh
# Temporary runner for the waiting picker server page checks on a rented machine.
set -eu

echo "=== setup: apt packages"
export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get --option Acquire::Retries=2 --yes --no-install-recommends install \
  libwayland-dev libxkbcommon-dev libdrm-dev libglvnd-dev libegl-dev libgles-dev \
  libglib2.0-dev libfontconfig1-dev libfreetype-dev libsqlite3-dev \
  dbus dbus-daemon at-spi2-core fonts-dejavu-core clang libclang-dev pkg-config util-linux procps \
  desktop-file-utils

echo "=== setup: swap"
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
swapon --show
cat /proc/swaps
ulimit -l || true
if [ ! -f /sys/fs/cgroup/cgroup.controllers ]; then
  mount --types cgroup2 cgroup2 /sys/fs/cgroup
fi
cat /proc/sys/fs/cgroup/cgroup.controllers || true

echo "=== lint"
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:lint

echo "=== test"
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:test

echo "=== test.wayland"
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:test.wayland
