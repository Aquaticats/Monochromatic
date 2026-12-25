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

echo "=== setup: swap"
if [ -z "$(swapon --show --noheadings)" ]; then
  fallocate --length 2G /root/wq-swapfile
  chmod 600 /root/wq-swapfile
  mkswap /root/wq-swapfile
  swapon /root/wq-swapfile
fi
swapon --show

echo "=== measure"
python3 package/browser-selector/desktop-app/doc/measure_waiting_server.py --repo "$(pwd)"
