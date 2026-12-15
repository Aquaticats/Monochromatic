# Git wrapper and shadows

## Current workstation at 2026-12-15T13:59:02+00:00

The checkout is on ZFS.
The signed native package manager was verified across all 32 checkouts.
Keep the original checkout and its separate snapshot for rollback.
The first workstation reboot passed.
Two more worktrees mounted and retired after the previous seven removals.
The [release verification](#release-verification) covers the Git wrapper,
chromapm and all three shadows.
Keep this session focused on their maintenance.
The [earlier work log](../audit/cli-git-work-log-2026-11-27.md) preserves the previous rounds and their open questions.

### Local resources and overflow

The owner changed the resource policy on 2026-12-14 at 13:28 UTC.
Use local resources first for every kind of work.
On 2026-12-15 the owner added that work is preferably offloaded once any local resource is at 75% or more,
and that `beam` falls back to on-demand capacity when spot is unavailable.
For external compute use `beam`,
spot first.
Do not provision OVH.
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

The main checkout reports 68 tools in sync.
The account reports 59.
All 160 launcher checks across 32 checkouts resolved to the signed binaries and their own lockfiles.
The main checkout uses the [published pins][milestone-pins].

- [Git wrapper][git-live] `0.6.1-alpha.107`,
  published 2026-12-15T22:13:34Z,
  in the main checkout and the account.
  The root handler stays on `0.6.1-alpha.106`.
  Older checkouts pin `0.6.1-alpha.103`.
- [Chromapm][manager-live] `0.3.0-alpha.5`.
  Older checkouts pin `0.3.0-alpha.2`.
- [Cargo shadow][cargo-live] `0.1.5-alpha.54`.
  Older checkouts pin `0.1.5-alpha.51`.
- [pnpm shadow][pnpm-live] `0.1.3-alpha.12`.
  Older checkouts pin `0.1.3-alpha.11`.
- [Search shadow][search-live] `0.2.3-alpha.15`.
  Older checkouts pin `0.2.3-alpha.13`.

The generated lock in `93ea3a3a96` changed only Git after the five releases in `d074d9a132`.
The account kept its other 58 entries too.
Use the [workstation record][deployed-git] for deployment evidence and reversal.

The 28 older worktrees are gone since 2026-12-15T17:54:44-05:00,
so what this page says of older checkouts and their pins is history.
Every commit only they named has a local branch `chore/kept-from-worktree-<name>-<number>`,
and the few edits they held uncommitted are committed to their own branches.
How a half-deleted one is settled:
put back the tracked files that are gone,
which brings its ignore rules back,
then remove it with the plain command when it is clean.

In the 28 older worktrees `chromapm list` reported six differences and exited with status 1.
The three new reports concern system packages.

- The older pnpm links still name the managed `12.29.0` instead of the matching system command.
- The older dprint pin is `0.66.3` and the system command is `0.67.1`.
- The cached uv `0.13.14` matches the old pin.
  The command link still names the system executable,
  now `0.13.15`.

The following three reports predate the reboot.
The [daily update][daily-release-pins] advanced `watchexec` from `2.8.0` to `2.9.1`,
`cargo-binstall` from `1.29.0` to `1.30.0` and `npm:agent-browser` from `0.45.0` to `0.45.1`.
The archived manager and the installed one had already reported these three differences.
A frozen install can replace shared tools.
Naming two tools in a private checkout still asked for an unrelated language server.
The [install command][install-contract] processes the whole lock.
Leave other sessions' shared tools alone.
Keep the other checkouts' pins and edits intact.
The timer still runs `chromapm:update:daily`.

[milestone-pins]: https://github.com/Aquaticats/Monochromatic/commit/93ea3a3a96132d1cbcf27c6e5d883e5ed197edfd
[install-contract]: ../../package/chromapm/cli/README.md#adding-a-tool-with-install
[daily-release-pins]: https://github.com/Aquaticats/Monochromatic/commit/74d42b4b36ded8af72c7940593b3db925e87f3da
[git-live]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.107
[manager-live]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-chromapm-v0.3.0-alpha.5
[cargo-live]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-cargo-shadow-v0.1.5-alpha.54
[pnpm-live]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-pnpm-shadow-v0.1.3-alpha.12
[search-live]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-search-shadow-v0.2.3-alpha.15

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
The older checkouts can warn about a shared executable that is newer than their own pin.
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
The latest removal left no unresolved requests or staging claims.
Check the [two independent holds][cargo-holds] when a pin stays unreadable after a mount record retires.
The Git container tests now leave their logs and disposable folders under the same package directory.
The private inventory and undo instructions are under
`~/.local/state/monochromatic-dev/shadow-migration-20261214T1244Z/`.
The earlier `before-verified-shadow-releases/` directory holds the old launchers,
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

The frozen installs after the reboot selected 12 system packages in the project and 13 in the account.
Alpine virtual packages with no files no longer interfere with the ownership check.
The system upgrades brought pnpm `12.29.0`,
uv `0.13.15` and dprint `0.67.1` into line with the project pins.
The project refreshed seven command links and the account refreshed six.
The pnpm shadow still comes first on PATH and delegates to the matching system program.
A private frozen installation used six system commands from five real CachyOS packages with no download.
Both inputs and three competing binaries retained their hashes.
The Ubuntu and Alpine controls read real cached package metadata with stand-in executables.
The installed manager checks current worktree declarations again before removing a command or a package.
An unreadable declaration keeps the affected installation.

[distro-selection]: ../decision/chromapm-adoption.md#distro-package-manager-preference-2026-11-17t163103-0500

### Release verification

GitHub published the five alphas and skipped crates.io for each.
The [rollout record][five-published] covers the 18 archives and the offline install.
The active manager checked the public releases again and reproduced the committed lock.
The private evidence is in `~/.local/state/monochromatic-dev/shadow-milestone-20261215T104321Z/`.
See `verification/milestone.json` for each tag,
source revision,
digest and test count.

- Git distinguishes a managed ZFS snapshot from ordinary file cloning.
  The doctor retains the individual missing folders and gives recovery advice once.
  Keep the [sidecar checks][sidecar-check] and the [fixture directory rule][helper-setup].
- Chromapm requests gzip on [GitHub release lists][release-network].
  It limits both the compressed and decoded response to 32 MiB.
  An interrupted read can retry once within the existing deadline.
  A named update or install reuses a failed lookup when that failure already prevents writing the lock.
  A fresh command can try again.
- Cargo previews a verified retirement on a dry run.
  Use the [mount history procedure][cargo-mount-history] and [grouped pin diagnostics][pin-report].
- All three shadows reuse the resolved executable when checking launcher records.
  When the real `pnpm` is missing,
  keep the active launcher first and put the real program behind it on `PATH`.
  The message distinguishes the running program from a separate copy with the same version.

### Git after the first reboot

On December 15 the [workstation boot][first-boot] passed all 23 probe steps.
The checkout device number changed from 150 to 66.
Its dataset GUID and the worktree parent's inode stayed the same.
The gate accepted the trusted record.
There were no live clones at startup.
The two new lowercase worktrees created after boot mounted through ZED and were removed after merge.
The scheduled Cargo service retired each matching mount observation after Git confirmed destruction.
After a separate session's later removal the original 67 mount entries and both comments matched byte for byte.
A fresh preview read every pin and kept all eight dated nightlies.

Git alpha.105 could register a clone the handler would never mount.
The [name check][bad-name] now happens before a fresh registration.
For managed clones use lowercase ASCII letters,
digits and interior hyphens.
The full dataset name must fit in 249 bytes to leave room for `@ready`.
A fresh unsupported path can use ordinary Git.
An existing binding or an occupied destination still needs inspection.
On a ready boot the results directory can be absent if a complete check finds no clone.
Use [the live journal check][hidden-journal] if the usual event query is empty.
After a lost mount event,
run ordinary `git status --short` in the original checkout.
The global `--no-optional-locks` flag can skip the retry.
The child-only setting `GIT_OPTIONAL_LOCKS=0` allowed it in the signed guest test.

The release check on `aabd615fee` passed all 14,047 selected native tests,
Clippy and all three TypeScript checks.
The run skipped 65 tests.
The first run had caught a stale expectation in the unmounted clone report.
The corrected test checks the observed state and both diagnostic commands.
Pi contributed the focused doctor change.
Sonnet reviewed the cumulative production change.
The [installed release record][deployed-git] covers the signed guest runs and exchange.
The [Cargo fixture repair][fixture-cleanup] is test code only.
No Cargo release was needed.

[first-boot]: ../runbook/zfs-checkout-migration-and-boot-setup.md#first-workstation-reboot-on-december-15
[hidden-journal]: ../runbook/zfs-checkout-migration-and-boot-setup.md#when-the-active-journal-is-hidden-by-the-zfs-mount
[bad-name]: ../troubleshooting/git-zfs-worktree-name-accepted-by-the-client-and-refused-at-mount.md
[fixture-cleanup]: ../troubleshooting/cargo-shadow-removal-tests-left-read-only-folders-after-a-nextest-archive-replay.md

### Checks for the preceding five releases

On the release source `06e1a74edd`,
the [combined local check][batch-control] passed 14,029 native tests and Clippy.
Nextest skipped 65 tests.
The TypeScript run passed 392 suites in 168 files,
type checking and Oxlint.
The four latest package runs passed 1,526 chromapm tests,
1,645 Cargo tests,
224 pnpm tests and 354 search tests.
They skipped 8,
30,
1 and 1 respectively.
Cargo,
pnpm and search share byte-for-byte identical code for the shadow identity check.
Change them together.

Codex integrated the changes and checked the local builds,
guest,
workstation and GitHub results.
Pi supplied narrowly scoped drafts.
Sonnet reviewed the five releases separately.
The owner approved the [removal rules][retirement-decision].
This report cites no owner review of the implementation.

[batch-control]: ../../package/git-policy/cli/mise.toml
[sidecar-check]: ../troubleshooting/git-wrapper-fuzz-lock-and-test-only-features.md
[helper-setup]: ../troubleshooting/git-wrapper-helpers-on-the-wrong-test-filesystem.md
[release-network]: ../troubleshooting/opensnitch-1-8-auto-reject-blocks-toolchain-updates.md#chromapm-release-checks-at-2026-12-15t0323320000
[pin-report]: ../troubleshooting/cargo-cleanup-after-a-zfs-worktree-removal.md#reading-both-holds-in-one-pass
[retirement-decision]: ../decision/managed-zfs-removal-after-merge-and-cargo-mount-retirement.md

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

### Installed Git release and automatic cleanup

The [root handler][deployed-git] matches the signed x86-64 GNU build of `0.6.1-alpha.106`,
and so did the Git clients until `0.6.1-alpha.107` replaced them on 2026-12-15
([what that release fixed](../troubleshooting/openzfs-snapshot-request-succeeds-and-still-lists-the-eagain-of-its-first-run.md)).
The executable is 35,437,928 bytes.
The preceding root handler is beside it at `.provider-before-0.6.1-alpha.106`.
ZED kept its process and enforcing profile.
The Cargo cleanup service runs the signed `0.1.5-alpha.54`.

After a merge the [automatic removal checks][automatic-removal] apply only to newly proven clones.
Require a matching creation record,
the exact managed lock,
the live dataset and all ordinary checks,
including ignored files and running processes.
An eligible removal can destroy the clone and its own snapshots.
An ignored directory goes with the worktree,
including a repository nested inside that directory.
Keep older or ambiguous clones for manual handling.

The alpha.104 service removed seven new eligible worktrees after merges.
All seven branch tips survived on GitHub.
The original 29 registrations remain.
Three of the seven clones had snapshots of their own.
Each Git completion receipt matched the exact live mount observation.
After the last scheduled retirement the mount history matched all 67 original rows and both comments byte for byte.
The following dry run read all pins across the 29 checkouts and kept all eight installed nightlies.
For pin checks Cargo uses the history it read at the start of the pass.
Check the following pass before treating a blocked pin as unresolved.
Missing or stale evidence,
a reused path or an offline filesystem must keep protection.

Use [background status](../../package/git-policy/cli/README.md#checking-status-in-the-background) for callers that poll.
Keep optional locks enabled in interactive shells.
The [startup measurements][startup-cost] and [earlier ZFS add trials][zfs-add-cost] predate this installed build.

[automatic-removal]:
  ../../package/git-policy/cli/README.md#what-a-worktree-snapshot-holds-and-when-the-wrapper-removes-one
[five-published]: ../runbook/zfs-checkout-migration-and-boot-setup.md#git-alpha105-and-the-shadow-releases-at-2026-12-15t1113450000
[deployed-git]: ../runbook/zfs-checkout-migration-and-boot-setup.md#git-alpha106-after-the-reboot
[startup-cost]: ../../package/git-policy/cli/doc/what-the-git-wrapper-and-launcher-spend-on-a-background-command-2026-12-14.md#the-zfs-release-at-2026-12-14t0214260000
[zfs-add-cost]: ../../package/git-policy/cli/doc/where-a-zfs-worktree-add-spends-its-time-2026-12-14.md#the-installed-release-at-2026-12-14t0217410000

### Remaining build checks

The [GitHub run on the merged doctor changes][merge-ci] passed the quick and heavy Linux jobs.
The aggregate failed the full-tree lint step.
Codex counted 17,748 Markdown line break errors in 1,265 files.
The list and counts match the [earlier release-list run][example-check] exactly.
None was in the five CLI packages.
The log contained no Rust errors.
Keep unrelated Markdown repairs separate.
The [December 15 Linux checks][fixture-push] also passed with the same 17,748 errors in the aggregate.
Newer pushes superseded the merge and corrected test runs.

[fixture-push]: https://github.com/Aquaticats/Monochromatic/actions/runs/49542289738

[merge-ci]: https://github.com/Aquaticats/Monochromatic/actions/runs/49465885748
[example-check]: https://github.com/Aquaticats/Monochromatic/actions/runs/49458929214

The [Dylint build failure][dylint-blocker] still prevents the separate closure check on the pinned nightly.
At 04:51 UTC on December 15 crates.io still listed `dylint_linting` 6.6.0 as its latest release.
The ordinary invocation also reproduced the [missing toolchain environment][dylint-driver] in the driver build.
The separate library build reached the rejected macro.
Keep the exemption narrow and check the upstream release before retrying.

[dylint-driver]: ../troubleshooting/dylint-driver-build-needs-a-rustup-proxy-cargo.md

### Remaining workstation checks

- The owner chooses subsequent reboots.
  Follow [the boot checks](../runbook/zfs-checkout-migration-and-boot-setup.md#after-the-boot) each time.
  A mounted checkout hides the immutable directory underneath.
  The installed doctor listed 29 missing recorded folders at the last exchange.
  A completed removal can leave a valid root record.
  Keep the records and use fresh names.
  An absent folder alone cannot prove destruction.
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
  The [Kopia policy][checkout-policy] still excludes this checkout.
  The [permanent snapshot reads][snapshot-read] concern the older home snapshots.
  No off-machine backup of current changes is confirmed.
  Use a representative history of snapshots and clone lifetimes before revising retention.

- The [live removal test][wrapper-checks] for issue 6648 is recorded under
  **Remove a merged worktree while the real service is removing it**.
  Keep the service race separate from a fresh request with no matching folder or registration.
  The cause of the original report remains unknown.

### Check the installed shadows

- The [static archive decision][shadow-archives] covers both Linux architectures for chromapm and the three shadows.
  The Git wrapper still publishes GNU builds.
- Cargo includes the [grouped base reads][grouped-reader],
  [compiler cache check][compiler-cache] and
  [packed commit check](../troubleshooting/cargo-shadow-packed-delta-commit.md).
  It verifies [full commit IDs][explicit-id] locally when the native reader can prove the object is a commit.
  The median wrapper time in that fixture fell from 51.19 ms to 8.82 ms.
  The test used a stand-in for Cargo and measured no compilation.
  Keep the configured compiler and the [failed-check diagnostic][frozen-error].
  The [performance decision][judgment] allows an unused private directory after a killed install.
- The search shadow bounds each redirected stream at 8 MiB and keeps a terminal attached.
  Preserve the direct terminal when only one stream is redirected.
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
  Once any local resource is at 75% or more,
  and for work that cannot run here,
  use `beam`,
  on spot capacity and on on-demand capacity when spot is unavailable.
  Use guests only when required and install verified prebuilt archives.
  The [compute and release decisions][compute] distinguish today's policy from previous providers.
- For new managed ZFS worktrees use fresh slot names.
  Follow the [verified workstation procedure][deployed-git].
  Remove a worktree when its work has ended,
  with the plain `git worktree remove`,
  never with force.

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
- This session covers the Git wrapper,
  `chromapm`,
  Cargo,
  pnpm and search.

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
