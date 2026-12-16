#!/usr/bin/env bash
# What this script is for: check every quotation this record makes against the file it is copied from.
#
# It normalises runs of whitespace in both the quotation and the source, because the repository's prose breaks lines at
# semantic boundaries, and it fails when a quotation is not in its named source. It prints one line per quotation:
# `ok` with the file, or `MISSING` and the quotation.
#
# Usage, from this folder: scripts/check-quotations.sh
#
# Every path is relative to this folder, except the proposal, which is taken from the commit this folder is committed in.

set -o nounset -o pipefail

proposal="../../../../../doc/planning/monochromatic-lint-who-provides-the-dylint-driver-and-what-a-skipped-rule-returns.md"
commit_body="measurements/upstream-merge-commit-a7c307ff.txt"
arm_lock_nightly="measurements/arm-released-2026-11-29.log"
arm_unpatched="measurements/arm-upstream-2026-11-29.log"
arm_patched="measurements/arm-upstream-2026-11-29-with-linting-patch.log"
arm_cold_offline="measurements/arm-upstream-2026-11-29-with-linting-patch-cold-cache-no-network.log"
arm_1128="measurements/arm-driver-build-offline-2026-11-28.log"
driver_alone_offline="measurements/18-driver-crate-alone-offline.log"
clippy_clone="measurements/11-clippy-clone-probe.log"

failures=0

check() {
  local quotation="$1"
  local source="$2"
  if [[ ! -f "$source" ]]
  then
    printf 'SOURCE MISSING %s\n' "$source"
    failures=$((failures + 1))
    return
  fi
  if python3 - "$quotation" "$source" <<'PYTHON'
import re
import sys

quotation, source = sys.argv[1], sys.argv[2]
normalise = lambda text: re.sub(r'\s+', ' ', text).strip()
with open(source, encoding='utf-8') as handle:
    text = normalise(handle.read())
sys.exit(0 if normalise(quotation) in text else 1)
PYTHON
  then
    printf 'ok       %s\n' "$source"
  else
    printf 'MISSING  %s\n         %s\n' "$source" "$quotation"
    failures=$((failures + 1))
  fi
}

printf '=== the proposal this record answers ===\n'
check 'So, in the measured state' "$proposal"
check 'but the driver is built by `cargo-dylint` from `dylint_driver = "=<its own version>"` on crates.io, which the library cannot patch' "$proposal"
check 'Its driver spec pins `dylint_driver` at its own version,' "$proposal"
check 'which crates.io need not hold,' "$proposal"
check 'and it moves a repository tool outside the lock.' "$proposal"
check 'from `dylint_driver = "=<its own version>"` on crates.io, which the library cannot patch' "$proposal"
check 'the paragraph after "in the measured state" says the driver is built' "$proposal"

printf '=== the commit this record built from ===\n'
check 'Use the argument type of EarlyDiagCtxt::new to select the default error output type. This keeps the driver and linting utility compatible with nightly toolchains that moved ErrorOutputType out of rustc_session::config.' "$commit_body"
check 'let handler = rustc_session::EarlyDiagCtxt::new(Default::default());' "$commit_body"
check 'rustc_session::EarlyDiagCtxt::new(rustc_session::config::ErrorOutputType::default())' "$commit_body"

printf '=== the runs ===\n'
check 'Building workspace metadata entry `monochromatic-lint-closure`' "$arm_lock_nightly"
check 'error[E0603]: enum `ErrorOutputType` is private' "$arm_lock_nightly"
check 'error[E0603]: enum `ErrorOutputType` is private' "$arm_unpatched"
check 'Compiling dylint_driver v6.4.0' "$arm_patched"
check 'error: failed to download from `https://static.crates.io/crates/libc/0.2.191/download`' "$arm_cold_offline"
check 'error: failed to get `anyhow` as a dependency of package' "$arm_1128"
check 'error: failed to download from `https://static.crates.io/crates/libc/0.2.191/download`' "$arm_cold_offline"
check 'unable to update registry `crates-io`' "$arm_1128"
check "fatal: unable to access 'https://github.com/rust-lang/rust-clippy/'" "$driver_alone_offline"
check 'git clone https://github.com/rust-lang/rust-clippy' "$driver_alone_offline"
check 'wall time: 31222 ms' "$clippy_clone"

if [[ "$failures" -ne 0 ]]
then
  printf '\n%d quotation(s) did not check out\n' "$failures"
  exit 1
fi
printf '\nevery quotation checked out\n'
