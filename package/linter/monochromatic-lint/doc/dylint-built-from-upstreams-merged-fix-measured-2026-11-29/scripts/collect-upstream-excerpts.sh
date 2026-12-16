#!/usr/bin/env bash
# What this script is for: keep the upstream lines this record rests on, after the clone they come from is deleted.
#
# It prints, for each file and line range below, the path, the range and the lines with their numbers, taken at the commit
# the round built from, and beside that the commit object and the change it applies. Nothing here is copied by hand: every
# line is what `git show` answers.
#
# Usage: collect-upstream-excerpts.sh <clone> <excerpts-file> <commit-and-diff-file> <commit>

set -o nounset -o errexit -o pipefail

clone="$1"
excerpts="$2"
commit_file="$3"
commit="$4"

: >"$excerpts"
: >"$commit_file"

printf 'commit %s\n' "$commit" >>"$commit_file"
/usr/bin/git -C "$clone" log -1 \
  --format='commit %H%ntree %T%nparents %P%nauthor %an <%ae> %aI%ncommitter %cn <%ce> %cI%n%nsubject: %s%n%nbody:%n%b' \
  "$commit" >>"$commit_file"
printf '=== the change this commit applies to its parent ===\n' >>"$commit_file"
printf 'stat:\n' >>"$commit_file"
/usr/bin/git -C "$clone" diff --stat "$commit^1" "$commit" >>"$commit_file"
printf '\nthe diff:\n' >>"$commit_file"
/usr/bin/git -C "$clone" diff "$commit^1" "$commit" >>"$commit_file"
printf '=== the versions the crates at this commit carry ===\n' >>"$commit_file"
for manifest in cargo-dylint/Cargo.toml dylint/Cargo.toml dylint-link/Cargo.toml driver/Cargo.toml utils/linting/Cargo.toml
do
  printf '%s: ' "$manifest" >>"$commit_file"
  /usr/bin/git -C "$clone" show "$commit:$manifest" | sed --quiet 's/^version = \(.*\)$/\1/p' | head --lines=1 >>"$commit_file"
done

excerpt() {
  local path="$1"
  local from="$2"
  local to="$3"
  printf '=== %s:%s-%s at %s ===\n' "$path" "$from" "$to" "$commit" >>"$excerpts"
  /usr/bin/git -C "$clone" show "$commit:$path" \
    | awk --assign from="$from" --assign to="$to" 'NR >= from && NR <= to { printf "%d: %s\n", NR, $0 }' >>"$excerpts"
  printf '\n' >>"$excerpts"
}

# The fix itself: the arm the compiler now needs.
excerpt driver/src/lib.rs 175 188
excerpt utils/linting/src/lib.rs 782 795

# The driver the tool builds, the cache it builds into, and the crate it writes.
excerpt dylint/src/driver_builder/mod.rs 44 66
excerpt dylint/src/driver_builder/mod.rs 70 113
excerpt dylint/src/driver_builder/mod.rs 115 133
excerpt dylint/src/driver_builder/mod.rs 140 160
excerpt dylint/src/driver_builder/mod.rs 212 241
excerpt dylint/src/driver_builder/mod.rs 243 266

# Where the driver crate comes from: the clone's `driver` folder, or crates.io.
excerpt dylint/build.rs 13 46

# What the driver's build fetches besides crates: a clone of `rust-clippy`.
excerpt driver/build/extra_symbols.rs 20 56
excerpt internal/src/clippy_utils/repository.rs 1 70
excerpt internal/src/git.rs 16 42
excerpt internal/src/rustup.rs 15 31

# The version a driver prints, which is what both the tool and the linter compare against.
excerpt driver/src/lib.rs 385 396
