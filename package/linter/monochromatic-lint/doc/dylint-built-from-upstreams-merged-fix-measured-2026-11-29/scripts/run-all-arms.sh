#!/usr/bin/env bash
# What this script is for: run the round's arms in order, each in its own cgroup, and keep one log per arm.
#
# The arms, in the order they run:
#
# - `released-2026-11-16`, the positive control that the harness can report findings at all: the released
#   `cargo-dylint` and `dylint-link` 6.4.0, the library's file naming `nightly-2026-11-16`, six findings expected.
# - `released-2026-11-29`, the positive control that the harness can report the lock's nightly failing: the same released
#   tools, the library's file as the worktree holds it, the failure the evidence folder measured expected.
# - `upstream-2026-11-29`, the route: `cargo-dylint` and `dylint-link` built from upstream's merge of pull request 2203,
#   the library's file as the worktree holds it, no library patch.
# - `upstream-2026-11-29-with-linting-patch`, the same tools, and the smallest library patch beside them.
#
# Every arm gets its own driver cache and its own table of directories under the scratch folder, so no arm reads a driver
# another built.
#
# The caller runs this script itself inside `systemd-run --user --scope --slice=agent-work.slice`, and it gives each arm a
# scope of its own.

set -o nounset -o pipefail

SCRATCH="${SCRATCH:-/home/user/temp/agent/monochromatic-lint-measured-whether-dylint-built-from-upstreams-merged-fix-runs-the-closure-rule-on-the-locks-nightly-scratch}"
worktree="/home/user/Monochromatic/.claude/worktrees/pi-monochromatic-lint-measured-whether-dylint-built-from-upstreams-merged-fix-runs-the-closure-rule-on-the-locks-nightly"
clone="$SCRATCH/dylint-upstream-clone"
scripts="$SCRATCH/scripts"
logs="$SCRATCH/logs"
tools_released="$SCRATCH/tools-released/bin"
tools_upstream="$SCRATCH/tools-upstream/bin"
tools_upstream_head="$SCRATCH/tools-upstream-head/bin"
libraries="$SCRATCH/libraries"
configs="$SCRATCH/configs"
package_directory="$worktree/package/wg/cli-quicker-exempt"

mkdir --parents "$logs" "$libraries" "$configs" "$tools_released" "$tools_upstream" "$tools_upstream_head"

# The released tools, as the repository's toolchain bin installs them: 6.4.0, of 2026-11-10.
ln --symbolic --force /home/user/Monochromatic/.cache/toolchain-bin/cargo-dylint "$tools_released/cargo-dylint"
ln --symbolic --force /home/user/Monochromatic/.cache/toolchain-bin/dylint-link "$tools_released/dylint-link"
ln --symbolic --force /home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint "$tools_released/monochromatic-lint"
ln --symbolic --force /usr/bin/git "$tools_released/git"

# The tools this round built from upstream's merge, and the linter the repository installs, which is the same program in
# both arms; `git` is the system's own, so the driver build's clone of `rust-clippy` is not this repository's guarded
# wrapper.
ln --symbolic --force "$SCRATCH/install-root/bin/cargo-dylint" "$tools_upstream/cargo-dylint"
ln --symbolic --force "$SCRATCH/install-root/bin/dylint-link" "$tools_upstream/dylint-link"
ln --symbolic --force /home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint "$tools_upstream/monochromatic-lint"
ln --symbolic --force /usr/bin/git "$tools_upstream/git"

# The two programs built from the head of upstream's master on this day, which holds the same fix, beside the same linter
# and the system's own `git`.
ln --symbolic --force "$SCRATCH/install-root-head/bin/cargo-dylint" "$tools_upstream_head/cargo-dylint"
ln --symbolic --force "$SCRATCH/install-root-head/bin/dylint-link" "$tools_upstream_head/dylint-link"
ln --symbolic --force /home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint "$tools_upstream_head/monochromatic-lint"
ln --symbolic --force /usr/bin/git "$tools_upstream_head/git"

printf '=== the tool directories ===\n'
ls --format=long "$tools_released" "$tools_upstream" "$tools_upstream_head"

# The libraries: the worktree's own crate is used as it stands for the lock's nightly; the two states that need a changed
# file are copies under the round's scratch folder.
"$scripts/prepare-library-copy.sh" "$libraries/library-at-2026-11-16" nightly-2026-11-16 none "$clone"
"$scripts/prepare-library-copy.sh" "$libraries/library-at-lock-nightly-with-linting-patch" nightly-2026-11-29 dylint-linting "$clone"
"$scripts/prepare-library-copy.sh" "$libraries/library-at-2026-11-28-with-linting-patch" nightly-2026-11-28 dylint-linting "$clone"
"$scripts/prepare-library-copy.sh" "$libraries/library-at-lock-nightly-with-head-linting-patch" nightly-2026-11-29 dylint-linting "$SCRATCH/dylint-upstream-clone-head"

# One narrowed configuration per arm, in the shape the evidence folder's arms used: the repository's rust block with the
# closure rule alone, so an arm's records are that rule's and nothing else's.
write_config() {
  local path="$1"
  local library="$2"
  printf '[\n  {\n    "name": "rust",\n    "files": ["**/*.rs"],\n    "rules": {\n      "rust/avoidable-closure": {\n        "severity": "warn",\n        "library": "%s"\n      }\n    }\n  }\n]\n' \
    "$library" >"$path"
  printf '=== %s ===\n' "$path"
  cat "$path"
}

write_config "$configs/config-worktree-library.jsonc" "$worktree/package/linter/monochromatic-lint-closure"
write_config "$configs/config-library-at-2026-11-16.jsonc" "$libraries/library-at-2026-11-16"
write_config "$configs/config-library-with-linting-patch.jsonc" "$libraries/library-at-lock-nightly-with-linting-patch"
write_config "$configs/config-library-at-2026-11-28-with-linting-patch.jsonc" "$libraries/library-at-2026-11-28-with-linting-patch"
write_config "$configs/config-library-with-head-linting-patch.jsonc" "$libraries/library-at-lock-nightly-with-head-linting-patch"

run_arm() {
  local arm="$1"
  local library="$2"
  local config="$3"
  local tools="$4"
  local cache="${5:-$SCRATCH/driver-cache-$arm}"
  local log="$logs/arm-$arm.log"
  printf '=== arm %s starts %s ===\n' "$arm" "$(date --iso-8601=seconds)"
  cd -- "$worktree" || return 1
  systemd-run --user --scope --slice=agent-work.slice \
    --property=MemoryMax=10G \
    --property=CPUQuota=800% \
    --property=TasksMax=1024 \
    --property=IOWeight=1 \
    --property=RuntimeMaxSec=3600 \
    --expand-environment=no \
    -- bash "$scripts/run-arm.sh" "$arm" "$library" "$config" "$tools" "$cache" \
    >"$log" 2>&1
  local status=$?
  printf '=== arm %s ends %s, status %d ===\n' "$arm" "$(date --iso-8601=seconds)" "$status"
  grep --extended-regexp '^\{|^warm: |^lint: |^driver after' "$log" || true
  return 0
}

run_named_arm() {
  case "$1" in
    released-2026-11-16)
      run_arm released-2026-11-16 \
        "$libraries/library-at-2026-11-16" "$configs/config-library-at-2026-11-16.jsonc" "$tools_released"
      ;;
    released-2026-11-29)
      run_arm released-2026-11-29 \
        "$worktree/package/linter/monochromatic-lint-closure" "$configs/config-worktree-library.jsonc" "$tools_released"
      ;;
    upstream-2026-11-29)
      run_arm upstream-2026-11-29 \
        "$worktree/package/linter/monochromatic-lint-closure" "$configs/config-worktree-library.jsonc" "$tools_upstream"
      ;;
    upstream-2026-11-29-with-linting-patch)
      run_arm upstream-2026-11-29-with-linting-patch \
        "$libraries/library-at-lock-nightly-with-linting-patch" "$configs/config-library-with-linting-patch.jsonc" "$tools_upstream"
      ;;
    upstream-2026-11-29-with-linting-patch-cold-cache)
      # The same tools and library as the arm above, with a cargo home that holds only the registry index: the run has to
      # fetch the crates it needs, so this arm is run with the network.
      run_arm upstream-2026-11-29-with-linting-patch-cold-cache \
        "$libraries/library-at-lock-nightly-with-linting-patch" "$configs/config-library-with-linting-patch.jsonc" "$tools_upstream"
      ;;
    upstream-2026-11-29-with-linting-patch-warm-cache)
      # The same arm with the populated cargo home, in a private network namespace, so what it does with the network
      # refused is measured rather than argued.
      run_arm upstream-2026-11-29-with-linting-patch-warm-cache \
        "$libraries/library-at-lock-nightly-with-linting-patch" "$configs/config-library-with-linting-patch.jsonc" "$tools_upstream"
      ;;
    upstream-2026-11-29-with-linting-patch-second-run)
      # The same arm again, in a private network namespace and with the driver and library the arm above built: what a
      # later run on this machine costs, and whether it needs the network at all.
      run_arm upstream-2026-11-29-with-linting-patch-second-run \
        "$libraries/library-at-lock-nightly-with-linting-patch" "$configs/config-library-with-linting-patch.jsonc" "$tools_upstream" \
        "$SCRATCH/driver-cache-upstream-2026-11-29-with-linting-patch-warm-cache"
      ;;
    released-2026-11-29-with-linting-patch)
      # The released tools with the patched library: whether the library patch alone delivers on the lock's nightly, with
      # the driver crate still the released `dylint_driver` 6.4.0 from crates.io.
      run_arm released-2026-11-29-with-linting-patch \
        "$libraries/library-at-lock-nightly-with-linting-patch" "$configs/config-library-with-linting-patch.jsonc" "$tools_released"
      ;;
    upstream-2026-11-29-with-linting-patch-third-run-both-steps-offline)
      # A later run on this machine with both steps in a private network namespace and the driver and library the earlier
      # arms built: whether anything is left that needs the network.
      run_arm upstream-2026-11-29-with-linting-patch-third-run-both-steps-offline \
        "$libraries/library-at-lock-nightly-with-linting-patch" "$configs/config-library-with-linting-patch.jsonc" "$tools_upstream" \
        "$SCRATCH/driver-cache-upstream-2026-11-29-with-linting-patch-warm-cache"
      ;;
    upstream-head-2026-11-29-with-linting-patch)
      # The route with the two programs built from the newest commit of upstream's master that holds the fix, and a library
      # patch naming that same commit's `utils/linting`.
      run_arm upstream-head-2026-11-29-with-linting-patch \
        "$libraries/library-at-lock-nightly-with-head-linting-patch" "$configs/config-library-with-head-linting-patch.jsonc" "$tools_upstream_head"
      ;;
    driver-build-offline-2026-11-28)
      # A dated toolchain this machine has installed, a driver cache that holds nothing, the populated cargo home, and a
      # private network namespace: whether the driver's build needs the network at all.
      run_arm driver-build-offline-2026-11-28 \
        "$libraries/library-at-2026-11-28-with-linting-patch" "$configs/config-library-at-2026-11-28-with-linting-patch.jsonc" "$tools_upstream"
      ;;
    *)
      printf 'unknown arm: %s\n' "$1" >&2
      return 1
      ;;
  esac
}

# `ARMS` names the arms to run, in order; with it unset the script runs all four, which is the round's record.
for arm_name in ${ARMS:-released-2026-11-16 released-2026-11-29 upstream-2026-11-29 upstream-2026-11-29-with-linting-patch}
do
  run_named_arm "$arm_name"
done

printf '=== arms finished %s ===\n' "$(date --iso-8601=seconds)"
