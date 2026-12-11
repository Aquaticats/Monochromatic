# Owner answers of 2026-12-11 on the Git wrapper and shadow packages

Recorded `2026-12-11T11:24:16-05:00` during the owner review of post-split Git wrapper and shadow package questions.

## ZFS sweep guest arm item 5 (`binary_zfs_sweep_guest_tests.rs`, Round 858)

The owner noted verbatim:
"This isn't actually a design decision because it doesn't impact the general experience of end users.
Make this decision on your own and note that."

Decision taken by the session:
adopt Option B,
keeping the configured plain checkout mounted at `/root/sweep-checkout` so plan step 19's private-propagation check passes,
and putting the unloaded-key encrypted dataset in the clone lineage so the guest arm preserves both shipped propagation enforcement and real `step=key-unavailable` coverage.
Reference record:
`package/git-policy/cli/doc/the-zfs-holder-scan-sweep-and-unmount-guest-children-take-spawn-owned-2026-12-10.md`.

## Crates.io publishing of the five lifted crates and alpha releases

The owner reaffirmed the standing release policy (`doc/planning/crates-io-footprint.md`,
answers of `2026-11-07T02:03:01-05:00`):
only `rc` and stable releases publish to crates.io,
and `-alpha.N` releases never publish to crates.io.
The Git wrapper has not been declared stable,
and there is no reason to declare it stable now,
so all five lifted crates (`disposable-test-folders`,
`dependent-version-bump-check`,
`fix-packages-after-copying-a-folder`,
`parallel-work-within-a-budget`,
`starting-and-watching-programs`) keep `publish = false`,
and no crates.io release is dispatched for alpha wrapper or shadow packages.

## Delivered orphaned owed index records (issue 6657)

The owner chose (`2026-12-11T11:24:16-05:00`) and confirmed the mechanism (`2026-12-11T11:27:44-05:00`):
settle automatically inside commit-service recovery and sweep (keeping `doctor` strictly read-only),
renaming to the settled name when `landed_commit` is an ancestor of the branch ref and the named index file is absent,
with repository config opt-out `keepOrphanedOwedIndexRecords: true` in `monochromatic-git-policy-cli.config.jsonc`.
Context:
when a checkout moves or a worktree disappears after its landing is already an ancestor of the branch ref and the named index file is absent,
leaving the owed index record forever produces permanent `doctor` noise;
settling inside the commit service preserves `SPEC.md`'s single-settler rule and `doctor`'s read-only invariant,
while the JSONC config opt-out keeps the behavior within the 2026-11-12 safety rule.

## `pnpm-shadow` shebang-less executable handling (issue 6759)

The owner chose (`2026-12-11T11:27:44-05:00`):
refuse with exit 126 (`Exec format error` / `ENOEXEC`) on both start paths,
and document it in `package/pnpm-shadow/cli/README.md`.
Both ordinary verbs (`exec` path,
avoiding implicit `/bin/sh` fallback) and lone `--version` or `--help` (`status` path) refuse an executable `pnpm` file lacking a `#!` header with status `126`.

## `pnpm-shadow` manifest-editing verbs (issue 6758 follow-up)

The owner chose (`2026-12-11T11:27:44-05:00`):
check catalog specifiers and warn on `pkg`,
`set-script`,
and `patch-commit`.
`pipeline` remains in `INSTALL_CLASS_VERBS` as merged in `44cb90bb7f`.

## `mpm-shadow` asset-less latest GitHub releases (issue 6935)

The owner chose (`2026-12-11T11:27:44-05:00`):
fall back to the newest older non-prerelease GitHub release that carries assets for the requested platforms,
printing a warning naming the skipped asset-less release.
When `releases/latest` carries no assets (such as `watchexec v2.9.0` after its cancelled macOS job,
`doc/troubleshooting/watchexec-2.9.0-release-carries-no-assets.md`),
`mpm-shadow` scans recent non-draft non-prerelease releases until one provides matching platform assets,
and warns naming the skipped empty release.

## `mpm-shadow` Node.js `linux-x64-musl` publisher host (issue 6919)

The owner chose (`2026-12-11T11:27:44-05:00`):
use `nodejs.org/dist` exclusively for `linux-x64-musl`,
and `unofficial-builds.nodejs.org` for `linux-arm64-musl`.
Each platform resolves both its archive URL and its `SHASUMS256.txt` digest strictly from its designated publisher (`doc/troubleshooting/node-checksum-files-list-different-bytes-per-host.md`).
