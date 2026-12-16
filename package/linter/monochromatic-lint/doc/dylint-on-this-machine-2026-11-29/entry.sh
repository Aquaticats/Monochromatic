#!/usr/bin/env bash

# One measurement arm, run inside the image of this folder's `Containerfile`.
#
# What it does is what the root task `lint:monochromatic-lint` does on this machine, in the same order and
# with the same environment (`package/monorepo-task/core-exec/src/lint-monochromatic-lint.ts`):
#
# 1. read the channel the library's `rust-toolchain.toml` names, which the generated file takes from
#    `toolchain.lock.json`'s `tools.rust.version`, and export it as `RUSTUP_TOOLCHAIN`;
# 2. put the rustup proxies first in `PATH` (`/usr/bin` in this image);
# 3. run the linter's own warm command, `cargo dylint --path <library> --manifest-path <package> -- --locked`,
#    with the network setting it needs: this step fills the caches its children read offline;
# 4. run the linter over the package and count what it reported.
#
# `ARM_STATE`:
# - `working` (default): the image's file names `nightly-2026-11-16`, a compiler Dylint 6.4.0 builds on.
# - `shipped`: the file is set to the worktree's own state, `nightly-2026-11-29`, the nightly the lock names
#   and the compiler `dylint_linting` 6.4.0 does not compile on.
#
# `ARM_DRIVER`:
# - `present` (default): the baked driver, the state of a machine after its first warm.
# - `absent`: an empty driver directory, the state of a machine that has never warmed.
#
# It prints one JSON line: the arm, the warm's wall time in milliseconds and status, the lint run's wall
# time and status, and the records the run reported, by code.

set -o nounset -o pipefail

library="package/linter/monochromatic-lint-closure"
manifest="package/wg/cli-quicker-exempt/Cargo.toml"
package="package/wg/cli-quicker-exempt"
toolchain_file="$library/rust-toolchain.toml"

if [[ "${ARM_STATE:-working}" == "shipped" ]]; then
  sed --in-place 's/nightly-2026-11-16/nightly-2026-11-29/' "$toolchain_file"
fi

channel="$(sed --quiet 's/^channel = "\(.*\)"$/\1/p' "$toolchain_file")"
export RUSTUP_TOOLCHAIN="$channel"
export PATH="/usr/bin:/usr/local/bin:/bin"
# The driver's build script clones `rust-clippy` into `TMPDIR`, and a clone into a directory that already
# holds anything refuses, so every arm gets a fresh one.
export TMPDIR="$(mktemp --directory)"

if [[ "${ARM_DRIVER:-present}" == "absent" ]]; then
  export DYLINT_DRIVER_PATH="/empty-drivers"
else
  export DYLINT_DRIVER_PATH="/opt/drivers"
fi

warm_start="$(date +%s%N)"
warm_status=0
env --unset=CARGO_NET_OFFLINE cargo dylint --path "$library" --manifest-path "$manifest" -- --locked \
  >/tmp/warm.out 2>/tmp/warm.err || warm_status=$?
warm_end="$(date +%s%N)"

lint_start="$(date +%s%N)"
lint_status=0
monochromatic-lint "$package" >/tmp/lint.jsonl 2>/tmp/lint.err || lint_status=$?
lint_end="$(date +%s%N)"

printf '{"state":"%s","driver":"%s","channel":"%s","warm_ms":%d,"warm_status":%d,"lint_ms":%d,"lint_status":%d,"records":%d,"closure_records":%d,"closure_skips":%d,"processing_failures":%d}\n' \
  "${ARM_STATE:-working}" \
  "${ARM_DRIVER:-present}" \
  "$channel" \
  "$(( (warm_end - warm_start) / 1000000 ))" \
  "$warm_status" \
  "$(( (lint_end - lint_start) / 1000000 ))" \
  "$lint_status" \
  "$(wc --lines < /tmp/lint.jsonl)" \
  "$(grep --count '"code":"rust/avoidable-closure"' /tmp/lint.jsonl || true)" \
  "$(grep --count 'rust/avoidable-closure skipped' /tmp/lint.jsonl || true)" \
  "$(grep --count 'core/processing-failure' /tmp/lint.jsonl || true)"

# The arm's own evidence, on standard error so the JSON line stays parseable.
echo '--- warm, stderr tail ---' >&2
tail --lines=8 /tmp/warm.err >&2
echo '--- lint, stderr tail ---' >&2
tail --lines=4 /tmp/lint.err >&2
echo '--- lint, records ---' >&2
cat /tmp/lint.jsonl >&2
