# Git wrapper and shadows

## Current workstation at 2026-12-14T23:00:48+00:00

The checkout is on ZFS.
The signed native package manager is live in the main checkout and all 28 linked worktrees.
Keep the original checkout and its separate snapshot for rollback.
The [earlier work log](../audit/cli-git-work-log-2026-11-27.md) preserves the previous rounds and their open questions.

### Local resources and overflow

The owner changed the resource policy on 2026-12-14 at 13:28 UTC.
Use local resources first for every kind of work.
External resources cover only work that cannot run here or the portion that exceeds local capacity.
For external compute use `beam` on spot capacity only.
Do not provision OVH or on-demand instances.
Earlier provider directions are historical.
The worker for the earlier combined checks was released at 12:46 UTC.
The provider and Kubernetes showed no remaining pools,
nodes or volumes.
The cost and cleanup record is in `a209202e35`.
The generic rule `LXO` is in `1884f69a94`.
The [compute decision][compute] records the separate provider choice.
Codex used local tests and cached images for the system package work and the wrapper checks.
No external compute was provisioned after the change.

### One package manager in every checkout

Use `chromapm.plan.jsonc`,
`chromapm.lock.json` and `chromapm.env.json`.
The owner extended the switch to all older worktrees at 13:02 UTC.
Use only `chromapm`,
including for a worktree that predates it.
The public operations include `add`,
`setup`,
`store status`,
`store prune`,
`cache delete` and `prune`.
Only an adjacent launch record selects a tool to start.

The signed `chromapm` `0.3.0-alpha.3` starts in all 29 checkouts and in the account.
The main lock in `c372d12a2f` changes only the manager,
Cargo and search releases.
The other 65 entries and the account lock stayed unchanged.
Each checkout reports all 68 tools in sync with its own lock.
The account reports 59.
The daily timer runs `chromapm:update:daily` on its original schedule.
Use the [workstation record][deployed-git] and its private evidence before undoing any change.

Ten peers first fast-forwarded to `fc8cb2282c`.
Their archive checks now follow the renamed `chromapm-build-binary` job.
Seventeen others received scoped updates.
The last peer was in a merge when this work started.
In `join-of-the-two-cargo-shadow-alpha-18-fix-branches` the changes are in the working directory only.
The original merge parent and every index entry are unchanged.
Leave that merge to its owner.
Keep the existing local edits in both affected READMEs separate from the migration.
The private record has the originals and a check of the owners' individual edits.

Codex checked the 28 linked worktrees again after the instruction and link updates.
Those changes have 27 scoped commits and one working copy in the open merge.
All existing `AGENTS.md` files carry `LXO`,
`LCR` and `RQB`.
The one partial checkout with `AGENTS.md` already deleted still has that deletion.
Keep the 28 linked worktrees on their own pins.
Codex verified 232 launcher binaries across all 29 checkouts after the frozen installs.
All 116 version probes returned the expected versions.
Each older checkout warns about the newer manager,
Cargo and search releases.
Some older locks also predate the lint update in `41687cf9dd`.
Keep the prior locks and their managed copies available for rollback.

The two standalone Rust measurement programs and their guide now use the `chromapm` path and Rust 2024.
Codex compiled both with warnings denied.
The corrected instructions are committed in 26 checkouts.
The existing merge has the edits in its working copy.
Two partial checkouts still lack the files.
All 25 named branches matched GitHub and four checkouts were detached.
The three affected paths in each revision are recorded under `example-paths-20261214/` in the private inventory.

Codex checked the release documentation separately with the test source in each checkout.
The [first release under the new archive name][native-package] remains available.
Older checkouts can consume the published musl archives without changing their own GNU release jobs.
The documentation check passes on the 23 complete working copies.
Four others still have local deletions of the required sibling guides or base image record.
Two lack the test source.
The isolated copies with the missing documentation supplied passed for all 27 copies with a test.
Keep those deletions intact.
The evidence and supplemental copies are under
`~/temp/agent/shadows-after-zfs-20261214T1024Z/system-packages/archive-doc-tests/`.

[native-package]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-chromapm-v0.3.0-alpha.2

The four incomplete checkouts without Oxlint sources can install the locked tools after
[the dispatcher fix][dispatch-fix].
The checkout without a root `mise.toml` used the signed executable directly.
Some partial checkouts lack the usual ignore files and show `.cache/` or
`.config/mise/conf.d/30-toolchain-env.local.toml` as untracked.
Those files are generated locally.
Never stage them.
All 64 available identity comparisons passed.
Three partial checkouts lack the test sources.

The new project and account cleanup path units are enabled.
Both services consumed the first install marker and exited successfully.
The [Cargo cleanup record][cargo-mount-history] explains the retired clone paths.
The last clone removal left the same 29 registrations and no unresolved requests or staging claims.
The Cargo service is running and its last dry run read all pins and kept all eight nightlies.
Check for [two independent holds][cargo-holds] after a later removal.
The Git container tests now leave their logs and disposable folders under the same package directory.
The private inventory and undo instructions are under
`~/.local/state/monochromatic-dev/shadow-migration-20261214T1244Z/`.
The private `before-verified-shadow-releases/` directory holds the old launchers,
the prior binaries and the saved account copy of llama.cpp ROCm `b1405`.
Scheduled pruning kept `b1407` and retired `b1405`.

[dispatch-fix]: ../../mise.toml
[cargo-mount-history]: ../troubleshooting/cargo-cleanup-after-a-zfs-worktree-removal.md
[cargo-holds]:
  ../troubleshooting/cargo-cleanup-after-a-zfs-worktree-removal.md#two-independent-holds-on-2026-12-14

The owner asked to use libraries already in the catalog whenever they reduce owned production lines.
Rule `LCR` landed in `3706f92320`.
Exclude tests and comments and count the integration code.
Cargo now uses Jiff for calendar arithmetic and RustCrypto for Git object names.
The two files and dependency declarations together lost 161 production lines.
The registry timestamp fixes and comparison with Git on PATH are in `1581441d2e`.
All 23 focused tests and Clippy passed.

### System packages selected on this workstation

Codex merged [issue 6316](https://github.com/Aquaticats/Monochromatic/issues/6316) in `d642541d6d`.
The [selection rules][distro-selection] apply on writable Arch,
CachyOS,
Debian,
Ubuntu and Alpine systems.
A full install or inventory checks ownership,
the exact upstream version and every required command.
The managed installer handles unknown systems and incomplete or differing packages.
The verified project archives remain managed.
A partial update retry keeps its own prerequisites.

The signed release selects 11 matching tools in each inventory.
Alpine virtual packages with no files no longer interfere with the ownership check.
The mismatch between the installed system pnpm and the project lock kept pnpm managed.
A private frozen installation used six system commands from five real CachyOS packages with no download.
Both inputs and three competing binaries retained their hashes.
The Ubuntu and Alpine controls read real cached package metadata with stand-in executables.
The installed manager checks current worktree declarations again before removing a command or a package.
An unreadable declaration keeps the affected installation.

[distro-selection]: ../decision/chromapm-adoption.md#distro-package-manager-preference-2026-11-17t163103-0500

### Wrapper checks on the merged sources

Codex fixed the [sidecar dependency comparison][sidecar-check] in `d98335d21b`
and the Rustup test's source path in `80fb134e25`.
The placement readers and mover agreed on all 4,611 Rust files after `8a1d4c3183`.
The 11 migration steps and their markers produced the same 30,250 bytes before and after the TypeScript refactor.
The [fixture directory correction][helper-setup] remains in place.

Codex ran the local container suite on `b6271d9ccb`.
All 14,019 selected tests and Clippy passed.
Nextest reported five slow tests and 65 skips.
The build reused 14 image layers.
Both worktree notice tests passed,
including the merge with a missing creation marker.
The TypeScript suite on `4e064ef8a6` reported 392 passing suites in 168 files.
Type checking and Oxlint passed.
The two runs used the same Git package tree.
Neither the temporary test folder nor any container from the run remained active.

[sidecar-check]: ../troubleshooting/git-wrapper-fuzz-lock-and-test-only-features.md
[helper-setup]: ../troubleshooting/git-wrapper-helpers-on-the-wrong-test-filesystem.md

### Release and verification checkpoint

Codex checked the [manager][manager-live],
[Cargo][cargo-live] and [search][search-live] release archives against their signed source attestations,
tags and SHA-256 digests.
All 12 passed.
The GNU and musl binaries for x86-64 also ran locally.
The ARM64 checks here covered file format and provenance.
The installed Git and pnpm releases are unchanged.

The latest full suites for the manager and the three shadows passed 3,732 selected tests with 40 skipped.
The manager passed 1,515,
Cargo 1,642,
search 352 and pnpm 223.
Release Clippy and formatting passed.
Each Pi writer had one assignment covering a test or a note on mount evidence.
Sonnet reviewed each release separately.
Codex integrated the changes,
ran the tests and verified the installs.
This report cites no owner review of these revisions.

Keep `988f152dac` for the next planned manager release under `RQB`.
It checks a cached download against the locked digest before contacting the network.
A production build from the merged source installed all three releases in a container with networking disabled.
The binaries matched the signed copies on this workstation.
A second frozen install left them unchanged.
With one byte changed in the cached search archive and the length unchanged,
the manager installed the two valid packages and left search inactive.
The frozen install exited 1 and kept the previous archive.
The installed `0.3.0-alpha.3` predates this fix.

The next planned Cargo release should include [grouped pin diagnostics][pin-report].
The installed `0.1.5-alpha.52` can hide a second blocker behind the first.
The new report prints up to eight folder and cause pairs beside the existing detailed error.
Codex verified that both binaries kept the same eight nightlies in the private comparison.
The full Cargo suite passed 1,642 tests including all 27 cleanup integration tests.
The default exclusions skipped 30.
Pi supplied the nine-folder test draft.
Codex adapted it,
checked all nine causes and ran the suites.
No mount history expires automatically.

[pin-report]:
  ../troubleshooting/cargo-cleanup-after-a-zfs-worktree-removal.md#reading-both-holds-in-one-pass

[manager-live]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-chromapm-v0.3.0-alpha.3
[cargo-live]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-cargo-shadow-v0.1.5-alpha.52
[search-live]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-search-shadow-v0.2.3-alpha.14

The Cargo shadow now batches absent lock lookups,
checks file identity before accepting a stamp
and respects the offline and frozen switches.
It hashes the workspace contents before reusing a pass on ZFS.
A recent directory sweep opened one of 201 fixture directories.
Keep launch records tied to each worktree’s own lock.
Use the matching Git event handler for the installed Git release.

[zed-operator]: ../decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md
[snapshot-read]: ../troubleshooting/apparmor-git-cannot-read-the-commit-in-an-hourly-checkout-snapshot.md

### The workstation switched to ZFS on 2026-12-13

The checkout is live at `/home/user/Monochromatic`.
Do not run the migration again.
The [cutover record][checkout-page] covers the original worktree trials,
space measurements and the rollback procedure.
The private record is at `~/.local/state/monochromatic-dev/zfs-cutover-20261213T205526Z/`.
Keep the original checkout in root custody and its separate home snapshot.
The owner authorized removal only of 48 verified nested copies on the new dataset.
The seven top-level peers and 29 registrations stayed.
All prior Git changes survived,
including one unresolved merge.
Leave these edits to their owners.

The [event daemon][zed-operator] and the boot gate are enabled.
The checkout mount is private and the live probe passed.
The live mounts and their unmounts returned matching receipts under [enforcing profiles][guest-policy].
The key helper is running.
The existing Cargo cleanup service is running again.
The Git service answered.
The [guest switch and rollback][kept-tree] remain the recovery reference.
For rollback [withdraw the verified drop-in first][cancel-stop] while the mount is active.

### Installed Git release and parallel worktree checks

After a merge,
a managed ZFS clone can remain because the ordinary creation marker is absent.
Read the [automatic removal conditions][automatic-removal] before using the command in the notice.
Keep both the registration check and the ignored-file check.
The installed Git `0.6.1-alpha.103` can say that nothing recorded the add.
The source at `b6b52fa8cc` identifies the registration check that failed.
Keep it for the next planned Git release.

Codex reproduced that message on two real ZFS clones.
The correction passed 69 threaded library tests on Btrfs and 312 source checks.
The 14 executable tests passed,
including the real merge in `319740d88b`.
The command kept the linked worktree and the merged edit arrived in the main checkout.
Codex verified both temporary clones were removed separately without force.
All 29 original registrations and all 69 prior Cargo mount records remained in place.
The latest dry run read all pins and kept eight nightlies.
This report cites no owner review of these revisions.

[automatic-removal]:
  ../../package/git-policy/cli/README.md#what-a-worktree-snapshot-holds-and-when-the-wrapper-removes-one

The [published client and handler][deployed-git] are at `0.6.1-alpha.103`.
The client in both scopes,
the main commit service and the root handler match the signed x86-64 GNU archive.
The previous root handler is beside it at `.provider-before-0.6.1-alpha.103`.
Its digest and the reversal instructions are in the private migration record above.
Keep the original ZFS cutover record separately.

Use [background status](../../package/git-policy/cli/README.md#checking-status-in-the-background) for callers that poll.
Keep optional locks enabled in interactive shells.
See the [published measurements][startup-cost] for the status results and the unchanged compiler profile.

The installed release passed an add and removal of a managed ZFS clone.
The relink and prewarm finished before the wrapper cleared the trash.
The [earlier measurements][zfs-add-cost] use a different load.
The parent had no children after the trial.
No request or staging claim was outstanding.

[deployed-git]: ../runbook/zfs-checkout-migration-and-boot-setup.md#git-alpha103-and-the-native-package-manager
[startup-cost]: ../../package/git-policy/cli/doc/what-the-git-wrapper-and-launcher-spend-on-a-background-command-2026-12-14.md#the-zfs-release-at-2026-12-14t0214260000
[zfs-add-cost]: ../../package/git-policy/cli/doc/where-a-zfs-worktree-add-spends-its-time-2026-12-14.md#the-installed-release-at-2026-12-14t0217410000

### Remaining build checks

The [push check for the lock update][merge-ci] failed only the full-tree Markdown check.
It found 17,855 semantic line break errors in 1,283 files.
All were outside the four CLI packages.
The [scan of the example path correction][example-check] reported the same count.
A source check of 1,105 Rust and Markdown files across those four packages
and 12 changed wrapper or handover files found no errors.
It excluded manifests to keep the Dylint driver build separate.

[merge-ci]: https://github.com/Aquaticats/Monochromatic/actions/runs/49394249446
[example-check]: https://github.com/Aquaticats/Monochromatic/actions/runs/49412762406

The [Dylint build failure][dylint-blocker] still prevents the separate closure check on the pinned nightly.
At 22:37 UTC on December 14 crates.io still listed `dylint_linting` 6.6.0 as its latest release.
The ordinary invocation also reproduced the [missing toolchain environment][dylint-driver] in the driver build.
The separate library build reached the rejected macro.
Keep the exemption narrow and check the upstream release before retrying.

[dylint-driver]: ../troubleshooting/dylint-driver-build-needs-a-rustup-proxy-cargo.md

### Remaining workstation checks

- The owner chooses whether and when to reboot.
  On that boot verify the current boot ID,
  encryption key,
  mount source,
  private propagation,
  probe,
  gate and ZED.
  A mounted checkout hides the immutable directory underneath.
  A missing slot after a successful removal can have a valid root record.
  Keep the record and use a fresh name for the next clone.
- The `0.6.1-alpha.98` client refused two clean Git LFS images during removal.
  The change in `ae3f65f693` passed on the second clone with the very same index and mount.
  It keeps the refusal when the original index cannot separate the timestamps or a field differs.
  Check `git -C <worktree-path> status` before retrying an inconclusive removal.
  For an interrupted removal,
  wait for the child processes to finish and inspect the files with
  `git monochromatic-git-policy-cli cancel-worktree-removal -- <slot>` from the original checkout.
  Two force flags can end eligible processes.
- The [private mount check][private-loss] can miss confined holders.
  The service and client check independently.
  A report of unreadable namespaces requires attention even after a successful unmount.
- The [staging rules][staging-rules] keep an interrupted removal's claim if the cache device changed.
  In the guest the matching case cleared all four names including the temporary copy.
  The released `cancel-worktree-removal` restored both unmounted clones whose staging evidence had cleared.
  Removal then succeeded without force.
  On the changed device the mount returned but the cancellation reported an identity mismatch.
  The folder and its evidence stayed intact.
  The [guest controls][checkout-checks] verified the printed recovery command.
  The final sweep had no refusals and the guest and temporary service are gone.
  Keep older folders without a trusted claim in place.
  See [claim handling][staging-record],
  [namespace reading][namespace-read] and [request reversal][reverse-request].
- Keep the [checkout mount check first][owner-answers].
  After a device number change keep refusing older records without [trusted dataset evidence][trusted-dataset].
  The [reboot checks][device-refusal] and [guest restore][checkout-checks] describe the tested conditions.
  Retain the [startup checks](../troubleshooting/git-zfs-start-probe-timeout-reports-no-step.md)
  and the [private mount][private-loss] and [snapshot checks][snapshot-loss].
- The commit server handles [lost notifications][lost-retry] with a 30 second retry ceiling.
  The [pass measurements][pass-cost] informed the [sweep allowance][wrapper-checks].
  Allow one second in a minute starting with the first charge.
  A running pass finishes.
  After the allowance is spent a waiting clone without an answer can still get one.
  Other work stays marked for an eligible event after expiry.
  No timer wakes an idle machine for this.
- [Sanoid](../runbook/zfs-sanoid-coverage-and-the-space-guard.md#workstation-coverage-on-2026-12-13)
  covered both new datasets.
  Five snapshots of the checkout remained after the alpha.101 trial.
  The [Kopia policy][checkout-policy] still excludes this checkout.
  The [permanent snapshot reads][snapshot-read] concern the older home snapshots.
  No off-machine backup of current changes is confirmed.
  Use a representative history of snapshots and clone lifetimes before revising retention.

- The [live removal test][wrapper-checks] for issue 6648 is recorded under
  **Remove a merged worktree while the real service is removing it**.
  Keep the service race separate from a fresh request with no matching folder or registration.
  The cause of the original report remains unknown.

### Check the installed shadows

- The main `chromapm.lock.json` pins `chromapm` `0.3.0-alpha.3`,
  Cargo `0.1.5-alpha.52`,
  pnpm `0.1.3-alpha.11` and search `0.2.3-alpha.14`.
  The [archive checks][shadow-archives] cover both Linux architectures and both C libraries.
- Cargo includes the [grouped base reads][grouped-reader],
  [compiler cache check][compiler-cache] and
  [packed commit check](../troubleshooting/cargo-shadow-packed-delta-commit.md).
  It verifies [full commit IDs][explicit-id] locally when the native reader can prove the object is a commit.
  The median wrapper time in that fixture fell from 51.19 ms to 8.82 ms.
  The test used a stand-in for Cargo and measured no compilation.
  Keep the configured compiler and the [failed-check diagnostic][frozen-error].
  The [performance decision][judgment] allows an unused private directory after a killed install.
- An older search writer follows an upgrade of its own managed executable.
  A vanished binary fails before any link changes.
  The new pnpm refusal test covers both launch paths on Linux.
- No release is running.
  Keep planned changes together under [the release timing rule](../../AGENTS.md#when-to-release).
  The manager,
  Cargo and search registry jobs each explained the alpha policy and skipped all seven publication steps.
  Check the pnpm registry job at its next release.
- The [OVH worker][compute] was retired.
  The provider reported no pools or nodes.
  [OpenSnitch denied kubectl at a new path][kubectl-allow].
  The exact allowance restored access to the free control plane.
  Kubernetes confirmed zero workers and zero persistent volume claims.
- For a fresh Btrfs fixture use a new folder under `/mnt/encrypted/temp/agent/cli-git-btrfs-fixtures`.
  The [filter test][filter-test] checks that smudge ran and the caller met its deadline.
  A filter that never started used to count as a pass.

[kubectl-allow]: ../troubleshooting/opensnitch-asks-again-for-kubectl-at-a-new-path.md
[filter-test]: ../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md#the-btrfs-filter-deadline-control-at-2026-12-14t0116450000

[guest-policy]: ../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md
[namespace-read]: ../troubleshooting/apparmor-refuses-the-mount-namespace-of-a-zfs-removal.md
[reverse-request]: ../troubleshooting/a-refused-zfs-removal-unmounts-the-worktree-on-a-later-event.md
[cancel-stop]: ../troubleshooting/why-stopping-zfs-worktree-reconciliation-was-canceled.md
[staging-record]: ../../package/git-policy/cli/doc/release-pass-findings-2026-11-27.md
[staging-rules]: ../decision/cli-git-zfs-staging-under-cache.md
[judgment]: ../decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md
[shadow-archives]: ../decision/static-musl-release-archives-of-the-four-shadow-tools.md
[explicit-id]:
  ../../package/cargo-shadow/cli/doc/an-explicit-commit-id-and-the-cost-of-verifying-it-2026-12-14.md
[grouped-reader]:
  ../../package/cargo-shadow/cli/doc/reading-a-group-of-base-lockfiles-during-cargo-install-and-update-2026-12-13.md
[compiler-cache]:
  ../../package/cargo-shadow/cli/doc/the-cost-of-asking-rustc-for-its-version-in-a-frozen-install-2026-12-13.md
[frozen-error]: ../troubleshooting/cargo-shadow-reports-a-configuration-failure-as-stale-lockfiles.md
[dylint-blocker]: ../troubleshooting/dylint-linting-call-to-declare-lint-misses-the-trailing-comma.md
[lost-retry]: ../decision/cli-git-zfs-lost-event-triggers-hook-nudge-and-cost-cap.md
[private-loss]: ../troubleshooting/git-zfs-removal-deletes-snapshots-while-a-private-copy-is-mounted.md
[snapshot-loss]: ../troubleshooting/git-zfs-removal-reports-snapshot-loss-before-any-delete.md
[trusted-dataset]: ../decision/cli-git-zfs-slot-identity-store-format.md
[device-refusal]: ../troubleshooting/git-zfs-worktree-mount-refused-after-the-device-number-changes.md
[pass-cost]: ../planning/cli-git-zfs-lost-last-event-triggers-design.md
[wrapper-checks]:
  ../../package/git-policy/cli/doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md
[checkout-checks]: ../../package/git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md
[owner-answers]: ../decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md
[checkout-policy]: ../troubleshooting/kopia-skips-the-checkout-and-an-explicit-snapshot-restores-no-files.md
[checkout-page]: ../runbook/zfs-checkout-migration-and-boot-setup.md
[kept-tree]: ../troubleshooting/git-zfs-migration-leaves-the-original-checkout-writable-while-unmounted.md
[split-result]: the-split-of-the-git-wrapper-handed-to-another-model-for-three-days.md
[compute]: ../decision/ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md

## How the work is laid out

The levels are Linear's,
by the owner's word of 2026-11-23.

- An **initiative** is a broad effort with a reason behind it.
  It lives on this page,
  one heading each under "Initiatives".
- A **sub-initiative** is one outcome inside an initiative that takes several runs to reach.
  It lives on this page under its initiative:
  the outcome,
  the state,
  what comes next,
  and where its records are.
- An **issue** is one run or one action with one end that can be checked.
  While it is being worked it is an entry in the coordinating session's task list,
  marked in progress only while a run on it is live.
  A defect,
  or work nobody is on,
  is a GitHub issue (`doc/agent/issue-tracker.md`).

Neither an initiative nor a sub-initiative is ever an entry in the task list.

## Standing directions

Each is the owner's,
and each stays in force until the owner changes it.

- At 2026-12-10T11:49:04-05:00 the owner declared the split finished.
  The [split handover][split-result] records the passing tree check and the decision.
  Questions held in [the owner list](questions-for-the-owner.md) stay there until the owner opens the review.
- Use local resources first.
  For work that needs external compute or exceeds local capacity use `beam` on spot capacity only.
  Use guests only when required and install verified prebuilt archives.
  The [compute and release decisions][compute] distinguish today's policy from previous providers.
- For new managed ZFS worktrees use fresh slot names.
  Follow the [verified workstation procedure][deployed-git].
  Keep the existing worktree registrations and their local changes intact.

- Preserve what `main` does well.
  Use [judgment on a rare regression][judgment] when the measured performance gain warrants it.
  Record the affected case and the consequence.
  The [dirty checkout exception](../decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md)
  concerns the cost of an add above the warning count.
- The merge process remains in force.
  A branch merges into `main` when its round has ended and its report is read,
  and no gate,
  pass,
  review or mutation run holds a merge;
  one whole container gate runs on `main` per batch of merges;
  a design branch merges as a proposal and stays one until accepted;
  Sonnet passes run only at a release,
  over everything merged since the last one
  (`doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md`).
- Authorization to dispatch an alpha still follows [the release timing rule](../../AGENTS.md#when-to-release).
  The [dispatch decision][judgment] permits alpha releases without a new request.
  Ask before other releases.
- This session covers the wrapper,
  the Pi driver,
  `chromapm` and Cargo.

- Every run is kept moving:
  when one ends,
  its result is read,
  recorded with the work it describes,
  and its next step started in the same turn.
- No limit on runs is in force for memory
  (`doc/handover/agents-at-once-on-this-machine.md`,
  "The freeze of 2026-11-22 set no limit on runs").
- Who writes and who reviews:
  the skill `pi-as-subagent`,
  section "Who writes and who reviews".
- The owner,
  2026-11-23:
  "Do whatever you need to do,
  but don't abandon any work."
- Independent work runs at once.
  The owner,
  2026-11-27,
  between 20:10 and 20:12 -05:00,
  to a session that had five rounds live and ran its own steps one after another:
  "Update handover,
  tasks list,
  and parallelize better."
  Every ready item gets its round in the same turn,
  independent commands go out together,
  and a step waits only for an input it names or for a failure on record
  ("How work is run side by side").
