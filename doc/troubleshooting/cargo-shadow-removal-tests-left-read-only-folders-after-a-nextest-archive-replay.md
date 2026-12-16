# Two Cargo shadow alpha.54 tests left read-only directories after Nextest succeeded

## Symptom on December 15

The user instance of `systemd-tmpfiles-clean.service` exited with `status=73/CANTCREAT` after a reboot.
Two `Failed to remove` lines ended in `ignoring: Permission denied`.
Both came from a Nextest archive of `monochromatic-cargo-shadow` version `0.1.5-alpha.54`.
Look for these suffixes below its `build/monochromatic-cargo-shadow/test-scratch` directory.

- `outside/kept` held the 15 bytes `a person's file`.
- `trash/<claim>/theirs/file` held the single byte `x`.

They identify the fixtures to investigate.
A matching filename by itself tells you nothing about who owns a real file.
The same cleanup pass also reported a separate root-owned build tree.
Treat any such report independently.

## Why two passing tests left files

The first test removed a link to a directory outside the claimed tree.
The second simulated a different owner's directory inside the tree.
Each required the protected directory to keep mode `0500`.
Both assertions were correct.

At `762a650220` the tests then left the directory read-only.
Even the owner needs write access to the directory to unlink a file in it.
Dropping the temporary directory guard hid that error.
The files survived the archive's automatic cleanup too.

The [test change][repair] keeps a handle to each directory before the test changes its mode.
After every protection assertion the test restores the mode through the handle.
This still works when the claim has moved the tree.
The test explicitly closes its temporary directory and fails if cleanup fails.
The production remover is unchanged.

[repair]: https://github.com/Aquaticats/Monochromatic/commit/d6bec15b17cbe8c3afa4840907131770950fda61

## Check the original and the fix

Use a disposable checkout as an ordinary user.
Start at its root on Linux with the locked dependencies cached.
The replay used `cargo-nextest 0.9.154` and `nightly-2026-12-15`.
Use the local agent scratch directory on this workstation.

```bash
set -euo pipefail
cd package/cargo-shadow/cli
work="$(mktemp --directory "$HOME/temp/agent/cargo-test-replay.XXXXXXXX")"
mkdir --mode=0700 "$work/temp" "$work/unpacked"
export TMPDIR="$work/temp"
archive="$work/lean-tests.tar.zst"
mise exec -- cargo nextest archive --locked --offline --lib --archive-file "$archive" --zstd-level 1
mise exec -- cargo-nextest nextest run --archive-file "$archive" --workspace-remap . \
  --extract-to "$work/unpacked" a_symbolic_link_inside_a_claimed_tree a_closed_directory_of_another_user
root="$work/unpacked/target/debug/build/monochromatic-cargo-shadow/test-scratch"
test -d "$root"
find "$root" -mindepth 1 -printf '%m %p\n'
mise exec -- cargo-nextest nextest run --archive-file "$archive" --workspace-remap . \
  lean_removal::lean_removal_tests
find "$work/temp" -mindepth 1 -printf '%m %p\n'
```

Before the fix both tests passed locally and reproduced the archived files byte for byte.
After the fix both passed from the debug archive and left the explicit scratch directory empty.
The second run passed all 20 removal tests.
Nextest removed its entire automatic extraction directory.
Both `find` commands should be silent on the fixed version.
The archive and explicit extraction stay in the new private folder for inspection.

## Existing leftovers

First identify the exact test directory,
its ownership and contents.
Check that no process or mount still uses it.
On this host Codex matched both files in the old archive to a fresh reproduction.
The private record includes the verified files.
See `~/.local/state/monochromatic-dev/shadow-reboot-20261215T120125Z/retired-fixture-data/`.
The fix required no changes to AppArmor or user cleanup policy.

## Upstream filing decision

Both tests set the mode and both own their teardown.
The repair belongs in the tests.
There is no evidence of a defect in Nextest or systemd.
