#!/usr/bin/env bash
# What this script is for: one measurement arm of the round that measures whether a `cargo-dylint` built from upstream's
# merged fix runs the linter's `rust/avoidable-closure` rule on the nightly `toolchain.lock.json` names.
#
# What it does is what the root task `lint:monochromatic-lint` does, in the same order and with the same environment
# (`package/monorepo-task/core-exec/src/lint-monochromatic-lint.ts`), and each of the two steps gets a cgroup of its own:
#
# 1. read the channel the library's `rust-toolchain.toml` names, and export it as `RUSTUP_TOOLCHAIN`;
# 2. put the arm's own tool directory first in `PATH`, with the rustup proxies (`/usr/bin`) next, so `cargo` and `rustc`
#    are still the proxies and `cargo-dylint` and `dylint-link` are the arm's;
# 3. run the linter's own warm command with `CARGO_NET_OFFLINE` unset, in a scope of its own;
# 4. run the linter over the package, in a scope of its own, and count what it reported.
#
# Usage, from the root of the worktree:
#
#   run-arm.sh <arm-name> <library-directory> <config-file> <tool-directory> <driver-cache>
#
# It prints one summary line and the facts a reader of the log needs: the channel, the driver after the warm, the crates
# the warm fetched, what it left in `TMPDIR`, both wall times and statuses, and the records the linter reported.

set -o nounset -o pipefail

arm="$1"
library="$2"
config="$3"
tool_directory="$4"
driver_cache="$5"

SCRATCH="${SCRATCH:-/home/user/temp/agent/monochromatic-lint-measured-whether-dylint-built-from-upstreams-merged-fix-runs-the-closure-rule-on-the-locks-nightly-scratch}"
scripts="$SCRATCH/scripts"
package="package/wg/cli-quicker-exempt"
manifest="$package/Cargo.toml"
toolchain_file="$library/rust-toolchain.toml"

channel="$(sed --quiet 's/^channel = "\(.*\)"$/\1/p' "$toolchain_file")"
if [[ -z "$channel" ]]
then
  printf 'no channel line in %s\n' "$toolchain_file" >&2
  exit 1
fi

export RUSTUP_TOOLCHAIN="$channel"
export PATH="$tool_directory:/usr/bin:/usr/local/bin:/bin"
# So the arm's log names the clone the driver's build script makes of `rust-clippy`, which `git clone --quiet` would
# otherwise print nothing about.
export GIT_TRACE=1
export DYLINT_DRIVER_PATH="$driver_cache"
export CARGO_HOME="${ARM_CARGO_HOME:-$SCRATCH/cargo-home}"
export RUSTUP_AUTO_INSTALL=0
mkdir --parents "$driver_cache" "$SCRATCH/tmp-arms"
export TMPDIR="$(mktemp --directory --tmpdir="$SCRATCH/tmp-arms")"
start_epoch="$(date +%s)"

printf 'arm: %s\n' "$arm"
printf 'started: %s\n' "$(date --iso-8601=seconds)"
printf 'working directory: %s\n' "$(pwd)"
printf 'library: %s\n' "$library"
printf 'config: %s\n' "$config"
printf 'tool directory: %s\n' "$tool_directory"
printf 'driver cache: %s\n' "$driver_cache"
printf 'channel from the library file: %s\n' "$channel"
printf 'PATH: %s\n' "$PATH"
printf 'cargo dylint --version: %s\n' "$(cargo dylint --version 2>&1)"
printf 'cargo: %s\n' "$(cargo --version 2>&1)"
printf 'rustc: %s\n' "$(rustc --version 2>&1)"
printf 'the toolchain active in the library directory, as rustup answers it:\n'
( cd -- "$library" && rustup show active-toolchain 2>&1 )
printf 'the library file:\n'
cat "$toolchain_file"
printf 'the library Cargo.toml dependencies and patch table:\n'
sed --quiet '/^\[dependencies\]/,/^\[package.metadata/p;/^\[patch/,/^\[/p' "$library/Cargo.toml"

printf '=== warm, in its own scope ===\n'
if [[ "${ARM_ISOLATE_NETWORK:-0}" == "1" ]]
then
  # A private network namespace holding only loopback, so a connection attempt fails at once: this is what a route arm
  # does without the network, the shape the evidence folder measured its offline arms in.
  warm_command=(unshare --user --map-root-user --net -- bash "$scripts/warm-driver.sh" "$library" "$manifest")
else
  warm_command=(bash "$scripts/warm-driver.sh" "$library" "$manifest")
fi
systemd-run --user --scope --slice=agent-work.slice \
  --property=MemoryMax=10G \
  --property=CPUQuota=800% \
  --property=TasksMax=1024 \
  --property=IOWeight=1 \
  --property=RuntimeMaxSec=3600 \
  --expand-environment=no \
  -- "${warm_command[@]}" \
  >"$TMPDIR/warm.log" 2>&1
warm_scope_status=$?
cat "$TMPDIR/warm.log"
warm_status="$(cat "$TMPDIR/warm.status" 2>/dev/null || printf 'unknown')"
warm_ms="$(cat "$TMPDIR/warm.milliseconds" 2>/dev/null || printf 'unknown')"

printf '=== crates the warm put in the cargo registry cache (none means the cache already held them) ===\n'
find "$CARGO_HOME/registry/cache" -type f -name '*.crate' -newermt "@$start_epoch" -printf '%f\n' | sort
printf '=== what the warm left in TMPDIR, where the driver build clones rust-clippy ===\n'
du --summarize --human-readable "$TMPDIR"
ls --almost-all "$TMPDIR"
printf '=== the driver directory after the warm ===\n'
find "$driver_cache" -maxdepth 3 -printf '%y %s %p\n' | sort --key=3

driver="$(find "$driver_cache" -type f -name dylint-driver -print | head --lines=1)"
driver_version="absent"
if [[ -n "$driver" ]]
then
  driver_version="$("$driver" -V 2>&1 | tr '\n' ' ')"
fi

printf '=== lint, in its own scope ===\n'
if [[ "${ARM_ISOLATE_NETWORK:-0}" == "1" ]]
then
  lint_command=(unshare --user --map-root-user --net -- bash "$scripts/lint-package.sh" "$config" "$package")
else
  lint_command=(bash "$scripts/lint-package.sh" "$config" "$package")
fi
systemd-run --user --scope --slice=agent-work.slice \
  --property=MemoryMax=4G \
  --property=CPUQuota=400% \
  --property=TasksMax=1024 \
  --property=IOWeight=1 \
  --property=RuntimeMaxSec=1800 \
  --expand-environment=no \
  -- "${lint_command[@]}" \
  >"$TMPDIR/lint.log" 2>&1
lint_scope_status=$?
cat "$TMPDIR/lint.log"
lint_status="$(cat "$TMPDIR/lint.status" 2>/dev/null || printf 'unknown')"
lint_ms="$(cat "$TMPDIR/lint.milliseconds" 2>/dev/null || printf 'unknown')"

records="$(wc --lines <"$TMPDIR/lint.jsonl")"
closure="$(grep --count '"code":"rust/avoidable-closure"' "$TMPDIR/lint.jsonl" || true)"
skips="$(grep --count 'skipped' "$TMPDIR/lint.jsonl" || true)"
failures="$(grep --count '"code":"core/processing-failure"' "$TMPDIR/lint.jsonl" || true)"

printf '=== the linter'"'"'s records ===\n'
cat "$TMPDIR/lint.jsonl"
printf '=== the linter'"'"'s standard error ===\n'
cat "$TMPDIR/lint.err"

printf 'summary: arm=%s channel=%s warm_ms=%s warm_status=%s warm_scope_status=%s driver="%s" lint_ms=%s lint_status=%s lint_scope_status=%s records=%s closure_records=%s skip_lines=%s processing_failures=%s\n' \
  "$arm" "$channel" "$warm_ms" "$warm_status" "$warm_scope_status" "$driver_version" \
  "$lint_ms" "$lint_status" "$lint_scope_status" "$records" "$closure" "$skips" "$failures"

printf '=== sizes this arm left in the scratch folder ===\n'
du --summarize --human-readable "$TMPDIR" "$driver_cache" "$library/target" 2>&1
printf '=== every process this arm started, whose command line names its own TMPDIR ===\n'
ps --no-headers --format=pid,etime,args --ppid 1 2>/dev/null | grep --fixed-strings "$TMPDIR" || true
printf 'finished: %s\n' "$(date --iso-8601=seconds)"
