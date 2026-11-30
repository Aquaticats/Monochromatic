#!/usr/bin/env bash
# What this script is for: build the throwaway crate `cargo-dylint` writes when it builds a driver, by hand, so that what
# the driver's build does is visible: which crates it compiles, whether its build script runs `git`, and what it needs the
# network for.
#
# Every string of the crate is copied from `dylint/src/driver_builder/mod.rs` of the clone at the merge of pull request
# 2203: `MAIN_RS` (lines 33 to 44), `cargo_toml` (lines 243 to 257) and `rust_toolchain` (lines 259 to 266), with
# `dylint_driver`'s version and path as `initialize` (lines 215 to 221) composes them.
#
# Usage: build-driver-crate-alone.sh <directory> <toolchain> <clone>
#
# `GIT_TRACE=1` is set, so a `git` the build starts is in the log even when it prints nothing itself.

set -o nounset -o errexit -o pipefail

package="$1"
toolchain="$2"
clone="$3"
shift 3

mkdir --parents "$package/src"

printf '[package]\nname = "dylint_driver-%s"\nversion = "0.1.0"\nedition = "2018"\n\n[dependencies]\nanyhow = "1.0"\nenv_logger = "0.11"\ndylint_driver = { version = "=6.4.0", path = "%s" }\n' \
  "$toolchain" "$clone/driver" >"$package/Cargo.toml"

printf '\n[toolchain]\nchannel = "%s"\ncomponents = ["llvm-tools-preview", "rustc-dev"]\n' \
  "$toolchain" >"$package/rust-toolchain.toml"

cat >"$package/src/main.rs" <<'MAIN_RS'
#![feature(rustc_private)]

use anyhow::Result;
use std::env;

pub fn main() -> Result<()> {
    env_logger::init();

    let args: Vec<_> = env::args_os().collect();

    dylint_driver::dylint_driver(&args)
}
MAIN_RS

printf '=== the crate the driver build writes ===\n'
cat "$package/Cargo.toml"
cat "$package/rust-toolchain.toml"
printf '=== the build ===\n'
printf 'started: %s\n' "$(date --iso-8601=seconds)"
cd -- "$package"
export GIT_TRACE=1
export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"
export RUSTUP_AUTO_INSTALL=0
start="$(date +%s%N)"
status=0
cargo build "$@" || status=$?
end="$(date +%s%N)"
printf 'finished: %s, status %d, %d ms\n' "$(date --iso-8601=seconds)" "$status" "$(( (end - start) / 1000000 ))"
printf '=== what the crate left in TMPDIR ===\n'
du --summarize --human-readable "$TMPDIR"
ls --almost-all "$TMPDIR"
