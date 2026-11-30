#!/usr/bin/env bash
# What this script is for: measure the fetch the Dylint driver's build makes for one dated toolchain, on its own.
#
# `driver/build/extra_symbols.rs` calls `dylint_internal::clippy_utils::clippy_repository`, which runs
# `git clone https://github.com/rust-lang/rust-clippy <tempdir>` with no `--depth` and then checks out the Clippy commit
# whose channel is the toolchain's (`internal/src/clippy_utils/repository.rs` and `revs_no_preinstall.rs`). The clone
# lives in a `TempDir` that the build script drops when it ends, so a finished arm leaves none of it behind; this script
# makes the same clone once, in the round's scratch folder, so its size and its wall time are on record.
#
# Usage: measure-clippy-clone.sh <directory-to-clone-into>

set -o nounset -o pipefail

target="$1"
url="https://github.com/rust-lang/rust-clippy"

printf 'clone starts: %s\n' "$(date --iso-8601=seconds)"
printf 'the command the driver build makes: git clone %s <tempdir>\n' "$url"

start="$(date +%s%N)"
/usr/bin/git clone --quiet "$url" "$target"
status=$?
end="$(date +%s%N)"

printf 'clone ends: %s, status %d\n' "$(date --iso-8601=seconds)" "$status"
printf 'wall time: %d ms\n' "$(( (end - start) / 1000000 ))"
printf '=== du --summarize --human-readable ===\n'
du --summarize --human-readable "$target"
printf '=== the checkout the clone leaves ===\n'
/usr/bin/git -C "$target" log -1 --format='HEAD %H %cI %s'
printf '=== the toolchain file at HEAD ===\n'
cat "$target/rust-toolchain.toml"
