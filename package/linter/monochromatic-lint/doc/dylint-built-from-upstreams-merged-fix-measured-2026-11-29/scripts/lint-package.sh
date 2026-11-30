#!/usr/bin/env bash
# What this script is for: the linter run of one arm, alone in its own cgroup.
#
# It runs the repository's installed linter over the package the evidence folder's arms used, narrowed to the closure
# rule by the configuration the arm names, and writes the records and the error stream beside the arm's other files.
#
# The environment comes from the arm script that starts this one (`run-arm.sh`): `RUSTUP_TOOLCHAIN`, the arm's `PATH`,
# `DYLINT_DRIVER_PATH`, `CARGO_HOME`, `RUSTUP_AUTO_INSTALL=0` and `TMPDIR`.
#
# Usage: lint-package.sh <config-file> <package-directory>

set -o nounset -o pipefail

config="$1"
package="$2"

printf 'lint starts: %s\n' "$(date --iso-8601=seconds)"
printf 'working directory: %s\n' "$(pwd)"
printf 'config: %s\n' "$config"
printf 'package: %s\n' "$package"

start="$(date +%s%N)"
status=0
monochromatic-lint --config "$config" "$package" >"$TMPDIR/lint.jsonl" 2>"$TMPDIR/lint.err" || status=$?
end="$(date +%s%N)"

printf '%d\n' "$status" >"$TMPDIR/lint.status"
printf '%d\n' "$(( (end - start) / 1000000 ))" >"$TMPDIR/lint.milliseconds"
printf 'lint ends: %s, status %d\n' "$(date --iso-8601=seconds)" "$status"
