#!/usr/bin/env bash
# What this script is for: build `cargo-dylint` and `dylint-link` from upstream trailofbits/dylint at the commit that
# merged pull request 2203 ("Infer early diagnostic output type across nightlies"), into an install root of this round's
# own, and record what each build printed and how long it took.
#
# It copies nothing from the account's toolchain bin: the two programs land in `$SCRATCH/install-root/bin`, and no part of
# `~/.cargo/bin` or of the repository's toolchain folders is written.
#
# The cargo home is a copy of this account's registry and git caches (`$SCRATCH/cargo-home`, 2.4 GB), so the build of the
# two programs needs no network, which is what this machine's application firewall would otherwise have to allow.
#
# The caller runs it as `systemd-run --user --scope --slice=agent-work.slice ... -- bash <this file>`, in a cgroup with a
# CPU, memory, task and IO limit sized to it.

set -o nounset -o errexit -o pipefail

SCRATCH="${SCRATCH:-/home/user/temp/agent/monochromatic-lint-measured-whether-dylint-built-from-upstreams-merged-fix-runs-the-closure-rule-on-the-locks-nightly-scratch}"
CLONE="${CLONE:-$SCRATCH/dylint-upstream-clone}"
INSTALL_ROOT="${INSTALL_ROOT:-$SCRATCH/install-root}"
CARGO_HOME_DIR="${CARGO_HOME_DIR:-$SCRATCH/cargo-home}"
TARGET_BASE="${TARGET_BASE:-$SCRATCH/target-upstream-tools}"
TOOLCHAIN="nightly-2026-11-29"

mkdir --parents "$INSTALL_ROOT" "$TARGET_BASE"

export CARGO_HOME="$CARGO_HOME_DIR"
export RUSTUP_TOOLCHAIN="$TOOLCHAIN"
export RUSTUP_AUTO_INSTALL=0
export TMPDIR="$SCRATCH/tmp-tools"
mkdir --parents "$TMPDIR"

cd -- "$CLONE"

printf 'clone: %s\n' "$CLONE"
printf 'commit: %s\n' "$(git rev-parse HEAD)"
printf 'subject: %s\n' "$(git log -1 --format=%s)"
printf 'committed: %s\n' "$(git log -1 --format=%cI)"
printf 'compiler: %s\n' "$(rustup run "$TOOLCHAIN" rustc --version)"
printf 'cargo: %s\n' "$(cargo --version)"
printf 'cargo home: %s\n' "$CARGO_HOME"
printf 'install root: %s\n' "$INSTALL_ROOT"
printf 'started: %s\n' "$(date --iso-8601=seconds)"

for package in cargo-dylint dylint-link
do
  printf '=== cargo install --path %s ===\n' "$package"
  started="$(date +%s%N)"
  cargo install \
    --locked \
    --path "$package" \
    --root "$INSTALL_ROOT" \
    --target-dir "$TARGET_BASE/$package"
  finished="$(date +%s%N)"
  printf '=== %s installed in %d ms ===\n' "$package" "$(( (finished - started) / 1000000 ))"
done

printf 'finished: %s\n' "$(date --iso-8601=seconds)"
printf '=== %s/bin ===\n' "$INSTALL_ROOT"
ls --format=long "$INSTALL_ROOT/bin"
