#!/usr/bin/env bash
# What this script is for: make one scratch copy of the Dylint library crate `package/linter/monochromatic-lint-closure`,
# with the file that names its compiler as the repository has it or as one arm needs it, and with the smallest library
# patch a route arm needs beside it.
#
# It writes nothing in the worktree: the copy lives under the round's scratch folder, and the worktree's crate is read
# only.
#
# Usage:
#
#   prepare-library-copy.sh <target-directory> <channel> <patch> <upstream-clone-directory>
#
# `<patch>` is `none`, or `dylint-linting` for the smallest patch that lets the library build against upstream's merged
# fix: a `[patch.crates-io]` table naming upstream's own `utils/linting` directory, whose `dylint_linting` is version
# 6.4.0, the version the crate's catalog asks for, and which holds the two-line change of pull request 2203.

set -o nounset -o errexit -o pipefail

source_directory="/home/user/Monochromatic/.claude/worktrees/pi-monochromatic-lint-measured-whether-dylint-built-from-upstreams-merged-fix-runs-the-closure-rule-on-the-locks-nightly/package/linter/monochromatic-lint-closure"
target_directory="$1"
channel="$2"
patch="$3"
clone="$4"

mkdir --parents "$target_directory"
cp --archive \
  "$source_directory/Cargo.toml" \
  "$source_directory/Cargo.lock" \
  "$source_directory/rust-toolchain.toml" \
  "$source_directory/README.md" \
  "$source_directory/mise.toml" \
  "$target_directory/"
cp --archive --recursive \
  "$source_directory/src" \
  "$source_directory/tests" \
  "$source_directory/.cargo" \
  "$source_directory/LICENSES" \
  "$target_directory/"

# The file as it stands, with only the channel line rewritten: the two comments above it stay.
channel_before="$(sed --quiet 's/^channel = "\(.*\)"$/\1/p' "$target_directory/rust-toolchain.toml")"
sed --in-place "s/^channel = .*/channel = \"$channel\"/" "$target_directory/rust-toolchain.toml"

if [[ "$patch" == "dylint-linting" ]]
then
  printf '\n# Added by the measurement round of 2026-11-29, in a scratch copy of this crate only:\n# the library depends on `dylint_linting` from crates.io, whose 6.4.0 does not compile on the compiler\n# `toolchain.lock.json` names (`error[E0603]`, a private `ErrorOutputType`). This names upstream'"'"'s own\n# `utils/linting` at the commit that merged pull request 2203 instead.\n[patch.crates-io]\ndylint_linting = { path = "%s" }\n' \
    "$clone/utils/linting" >>"$target_directory/Cargo.toml"
fi

printf 'library copy: %s\n' "$target_directory"
printf 'channel line: %s -> %s\n' "$channel_before" "$channel"
printf 'patch: %s\n' "$patch"
printf '=== diff against the worktree'"'"'s crate (Cargo.toml and rust-toolchain.toml) ===\n'
diff --unified "$source_directory/Cargo.toml" "$target_directory/Cargo.toml" || true
diff --unified "$source_directory/rust-toolchain.toml" "$target_directory/rust-toolchain.toml" || true
