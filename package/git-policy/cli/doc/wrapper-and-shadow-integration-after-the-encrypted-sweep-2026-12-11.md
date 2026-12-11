# Git wrapper and shadow integration on 2026-12-11T16:05:28-05:00

Codex's verification record is unapproved.
It records integration and checks in a disposable environment.
The owner decides on release qualification and the time to move the checkout.
[The decisions](../../../../doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md)
give the intended behavior.

## What landed together

The integration started at `14a0092aee` with a Cargo shim merge in progress.
The shim now uses the existing catalog root constant.
The merge at `e2da8b2fdb` brought that install check onto `main`.
The first GitHub release fallback landed at `7dea963593`.
The additional ordering control and fix landed at `20a278396e`.

For worktree adds, `2fe03edd36` protects the clone fill against an extra copy of ignored files.
The [sweep guest record](zfs-sweep-item-5-encrypted-clone-lineage-2026-12-11.md)
covers the mount-first check in `4a3d3c3dd6` and the standard guest runner at `6edc4da9ce`.
At `97410dad7d` the wrapper applies Git conversions and checks restored files.
The checks against that branch found index reads that followed a symbolic link.
The failing control at `ef65e49685` and the fix at `bd15aff706`
cover the source and worktree indexes with the same bounded plain-file reader.
The focused run passed 391 tests.

The commit helper at `a0a6e7ba99` can settle a delivered owed-index record only after proving
that the landing belongs to the named branch and the recorded index is absent.
It respects `keepOrphanedOwedIndexRecords` in the linked worktree's own configuration.
The report in `doctor` remains read-only.
At `c0a72cbf5b` the focused run reproduced 6 failures in 20 tests.
They covered absolute and relative registrations,
a failed rename,
a mismatched batch,
a revision expression and a dangling index symlink.
The fix at `127da6f643` and additional proof controls at `5c77b32d51` passed the 409-test selection.
An ancestor check on the workstation succeeded for the existing record,
but the named index was still present.
It did not qualify for this settlement.
No live record was removed.

## The whole wrapper check

Codex ran the package's `native:rented:gate` at `a0a6e7ba99` from a clean detached checkout.
The rented machine's four process namespace controls passed outside the container.
The build, suite and Clippy stages all exited zero.
Nextest reported 13742 passed and 65 skipped.
The output included the linked-worktree configuration,
failed rename,
mismatched batch and unreadable index-link controls.
The package's `test:unit`, `lint:types` and `lint:oxlint` checks also exited zero.
The driver reported `GATE-END=0`.
The machine was destroyed and the follow-up listing found none under its prefix.

A native test with an unset guest variable can return successfully without running its ZFS operations.
The suite count cannot prove a real mount.
The [current kernel checks](zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md)
name the separate experiments and their limits.
The wrapper's Rust sources stayed unchanged from the gate through `20a278396e`.

## The shadow checks

Codex ran each package's release tests and checked the built programs in disposable homes.
The final suite counts include the new release ordering controls only once.

- `cargo-shadow` passed 1550 tests with 30 skipped.
  A catalog-root crate survived the shim's install step and a frozen check verified the lock.
- `mpm-shadow` passed 1612 with 9 skipped.
  The new controls reproduced the selection of a higher version between requests.
  The [release fallback record](../../../../doc/troubleshooting/watchexec-2.9.0-release-carries-no-assets.md)
  includes the built program's lookup of `watchexec`.
- `pnpm-shadow` passed 216 with 1 skipped.
  The fixture refused a file without an interpreter for `--help`, `--version` and `install` with exit 126.
  The warning checks covered `pkg`, `set-script`, `ss`, `patch-commit` and `pipeline`.
  The `root` control ran without that warning.
- `search-shadow` passed 345 with 1 skipped.
  The consumer reached the real search tool past another shadow copy.
  With only the shadow left the command exited 127.

The four suites reported 3723 passes and 41 skips in total.
The package formatting and Clippy checks passed.
The repository's additional Rust lint coverage is incomplete.
The [locked nightly problem](../../../../doc/troubleshooting/dylint-linting-does-not-build-against-the-locked-nightly.md)
kept `rust/avoidable-closure` from running.
The separate `rust/file-order-in-folder` diagnostic at `src/lib.rs`
concerns the existing crate alias.
These checks did not publish a release or install a new workstation wrapper.
