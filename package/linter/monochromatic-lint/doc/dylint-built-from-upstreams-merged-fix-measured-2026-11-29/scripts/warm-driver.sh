#!/usr/bin/env bash
# What this script is for: the warm step of one arm, alone in its own cgroup.
#
# It runs the linter's own warm command with `CARGO_NET_OFFLINE` unset, which is the step that may fetch and that builds
# the Dylint driver for the toolchain the library's file names:
#
#   env --unset=CARGO_NET_OFFLINE cargo dylint --path <library> --manifest-path <manifest> -- --locked
#
# The environment comes from the arm script that starts this one (`run-arm.sh`): `RUSTUP_TOOLCHAIN`, the arm's `PATH`,
# `DYLINT_DRIVER_PATH`, `CARGO_HOME`, `RUSTUP_AUTO_INSTALL=0` and `TMPDIR`.
#
# Usage: warm-driver.sh <library-directory> <package-manifest>

set -o nounset -o pipefail

library="$1"
manifest="$2"

printf 'warm starts: %s\n' "$(date --iso-8601=seconds)"
printf 'working directory: %s\n' "$(pwd)"
printf 'RUSTUP_TOOLCHAIN: %s\n' "$RUSTUP_TOOLCHAIN"
printf 'DYLINT_DRIVER_PATH: %s\n' "$DYLINT_DRIVER_PATH"
printf 'CARGO_HOME: %s\n' "$CARGO_HOME"
printf 'TMPDIR: %s\n' "$TMPDIR"
printf 'PATH: %s\n' "$PATH"

start="$(date +%s%N)"
status=0
env --unset=CARGO_NET_OFFLINE cargo dylint \
  --path "$library" \
  --manifest-path "$manifest" \
  -- --locked || status=$?
end="$(date +%s%N)"

printf '%d\n' "$status" >"$TMPDIR/warm.status"
printf '%d\n' "$(( (end - start) / 1000000 ))" >"$TMPDIR/warm.milliseconds"
printf 'warm ends: %s, status %d\n' "$(date --iso-8601=seconds)" "$status"
