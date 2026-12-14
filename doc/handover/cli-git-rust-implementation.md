# cli-git implementation handover

This page holds only the open work of the Git wrapper effort (`package/git-policy/cli`) and its current
state.
Nothing on it is approved or final:
it is an agent's account,
and only the owner declares work complete.
It was rewritten on 2026-11-26T18:55-05:00 to the state the coordinating session read then,
when the owner asked for the handover to be updated,
holding the current state and nothing that has landed.

What landed left this page for the record that owns it:
a root cause or a workaround went to `doc/troubleshooting/`,
a decision to `doc/decision/`,
a measured number to the page that measures it,
and unfinished work nobody is on to a GitHub issue.
`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` held the run logs from
2026-11-09 on until they were sorted the same way and the file was deleted (`f0f870e305`).

## Start here for the wrapper and shadows at 2026-12-14T11:36:00+00:00

The ZFS checkout is live.
The shadow work is still in progress.
Passing GitHub checks do not settle the remaining work.
The owner asked to keep working and to use judgment about which choices warrant a question.

### Move away from Meta Package Manager

On 2026-12-14T10:36:24+00:00 the owner directed the migration away from calling Meta Package Manager under the hood and a rename of the binary.
The owner rejected `toolchain` as too generic.
The owner approved `chromapm` at 2026-12-14T10:37:33+00:00 and asked to change `toolchain.*` to `chromapm.*`.
Use `chromapm.plan.jsonc` and `chromapm.lock.json` for the plan and the lock.
Existing repository and global files still have their old names at this checkpoint.
The installed program is still `mpm-shadow` alpha.49.

The standalone program landed in `c5ffd8dbac`.
Only an adjacent launcher record directs it to start another program.
Through a link named `mpm` it still parses its own commands.
An executable stand-in confirmed that a refused option never reached Meta Package Manager.
The public commands include `add`,
`setup`,
`store status`,
`store prune`,
`cache delete` and `prune`.
The Cargo package and release tags keep the original series so a new executable can be distributed through the same release workflow.
Do not release a partial rename.

The file migration reached Cargo in `1919b317c7`,
Git and the package repair library in `cd2f86b958` and the bootstrap in `abfe48276e`.
The fixes in `dc1270e5e8` verify declared launchers with stale records and both local lock names through an alias.
The worker passed 127 Git tests and all 27 repair library tests.
The bootstrap build,
15 command suites and type checks passed.
Restrict program selection to the layout the executable understands before the live switch.
Still migrate the package manager's own plan and lock,
the install routes,
task entry points,
CI and the account configuration.
Keep the working prebuilt bootstrap usable throughout.
Record any service action and preserve both existing lock records and rollback binaries.

The owner asked to use libraries already in the catalog whenever they reduce owned production lines.
Rule `LCR` landed in `3706f92320`.
Exclude tests and comments and count the integration code.
Cargo now uses Jiff for calendar arithmetic and RustCrypto for Git object names.
The two files and dependency declarations together lost 161 production lines.
The registry timestamp fixes and comparison with Git on PATH are in `1581441d2e`.
All 23 focused tests and Clippy passed.

A temporary OVH worker runs the combined checks in namespace `shadows-coverage-1214` on pool `shadows-core-1214`.
Its ownership evidence is in `~/temp/agent/shadows-after-zfs-20261214T1024Z/cloud`.
While active,
verify both UIDs,
finish the pod and remove the namespace before deleting only that pool.
The workload deadline stops the pod but leaves the node billable.
Update the cost record after confirming the cluster has no remaining pool from this run.

The [distro preference](../decision/mpm-toolchain-adoption.md#distro-package-manager-preference-2026-11-17t163103-0500) in [issue 6316](https://github.com/Aquaticats/Monochromatic/issues/6316) is unfinished.
The proposed rule is to prefer a verified installed distro copy at the locked upstream version on a non-atomic system and fall back to the managed copy otherwise.
On CachyOS,
`rg` matched 16.0.0 while system pnpm 12.28.0 differed from the 12.29.0 pin.
Exercise both cases and the paths a manager links itself.

### What to verify next on the other shadows

Pi on DeepSeek read all four packages.
These leads need reproduction before changing the code.

- Check the duplicate program name in pnpm's refusal for a link to a shadow.
  Keep the identity code in Cargo,
  pnpm and search identical.
  The standalone package manager no longer carries it.
- Measure how many fresh startup folders the shared sweep opens.
  Preserve the checks immediately before clearing an old one.
- Verify Cargo's fallback for missing lockfiles in grouped reads and whether freshness checks can miss an edit.
  Keep confirmed absence distinct from an unreadable base.
- Check whether cleanup can use an outdated plan after another install has declared a link.
  Reproduce this in disposable roots.

### Checkout and checks

The owner requested the pending files committed.
`e003c0248d` pins rumdl 0.4.2,
`899011e7de` records IntelliJ settings,
`5d8fe509f1` preserves the triage records and `3f0d99c882` saves the workflow skill.
`7e160b5752` formats the two Markdown files.
The main checkout was clean after those commits.
The [push checks](https://github.com/Aquaticats/Monochromatic/actions/runs/49265418435) are separate from the [passing checks for the previous handover](https://github.com/Aquaticats/Monochromatic/actions/runs/49203183592).
The OVH control plane answered with no pools or nodes when work resumed.
Use a shared Kubernetes build for the shadows and reuse its build outputs.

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
The key helper and Cargo cleanup are running again.
The Git service answered.
The [guest switch and rollback][kept-tree] remain the recovery reference.
For rollback [withdraw the verified drop-in first][cancel-stop] while the mount is active.

### Installed Git release and parallel worktree checks

The [published client and handler][deployed-git] are at `0.6.1-alpha.101`.
The client in both scopes,
the running commit service and the root handler matched the attested x86-64 GNU download.
The saved sibling for this release holds alpha.100.
Use the checks in `~/.local/state/monochromatic-dev/git-client-0.6.1-alpha.101-20261214T0201Z/` before any reversal.
Its `evidence/` folder holds the timing records,
receipts and release checks with a checksum manifest.
Keep the original cutover record separately.

`28dd8abb01` pins Git after `957b310c0a` updated Git and mpm.
Only the checkout has an mpm-shadow pin.
The global shadow command uses that store.
The committed rumdl 0.4.2 pin now agrees with the main checkout's installation.
Older worktrees can still carry different pins in the shared store.

Use [background status](../../package/git-policy/cli/README.md#checking-status-in-the-background) for callers that poll.
Keep optional locks enabled in interactive shells.
See the [published measurements][startup-cost] for the status results and the unchanged compiler profile.

The released client records managed ZFS adds and checks copied worktrees in bounded groups.
The [live measurement][zfs-add-cost] separates the directory checks from the background jobs.
The worktree came out on the first attempt without force.
The pool was online.
The parent had no children and the root records for eight completed trials remained by design.
No request or staging claim was outstanding.

[deployed-git]: ../runbook/zfs-checkout-migration-and-boot-setup.md#git-alpha101-on-the-workstation-at-2026-12-14t0220030000
[startup-cost]: ../../package/git-policy/cli/doc/what-the-git-wrapper-and-launcher-spend-on-a-background-command-2026-12-14.md#the-zfs-release-at-2026-12-14t0214260000
[zfs-add-cost]: ../../package/git-policy/cli/doc/where-a-zfs-worktree-add-spends-its-time-2026-12-14.md#the-installed-release-at-2026-12-14t0217410000

### Work on main after alpha.101

`5e76e7d7a9` lets the ZFS and ordinary snapshot routes [give package repair a turn before cleanup][repair-order].
The client records cleanup first so an interruption leaves a pending job.
It asks for repair before waking the service for cleanup.
A new service skips that one record while the client holds it.
Another worktree's jobs can still run.
The hold is advisory.
A cleanup already claimed can still run first.

The source checks passed 648 selected tests and a separate Btrfs run passed 32.
The runs overlap.
Both Clippy configurations and the formatter passed.
The [Dylint build failure][dylint-blocker] still prevents the separate closure check on the pinned nightly.
The latest released `dylint_linting` was still 6.6.0 at 2026-12-14T02:47:50+00:00.

Keep this change with the next planned Git release.
The installed client and service still use alpha.101.
When both have been upgraded,
check that a new worktree's relink and prewarm finish before its cleanup.
Record the time each job finished separately from the foreground add.
The alpha.101 measurements do not establish a time saving from the change on main.

[repair-order]: ../../package/git-policy/cli/doc/where-a-zfs-worktree-add-spends-its-time-2026-12-14.md#giving-package-repair-a-turn-before-cleanup-at-2026-12-14t0252520000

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

- `toolchain.lock.json` pins Cargo `0.1.5-alpha.49`,
  mpm `0.2.7-alpha.49`,
  pnpm `0.1.3-alpha.10` and search `0.2.3-alpha.12`.
  All four installed shadows reported the expected versions after the checkout switch.
  The [published launcher checks][launcher-verified] cover mpm in both scopes.
  The repository launchers and global Git launcher still matched mpm alpha.49 after the alpha.101 trial.
  Keep the [archive checks][shadow-archives] on both Linux architectures and both C libraries.
- Cargo includes the [grouped base reads][grouped-reader],
  [compiler cache check][compiler-cache] and
  [packed commit check](../troubleshooting/cargo-shadow-packed-delta-commit.md).
  The optimized suite passed 1,593 selected checks with 30 default exclusions.
  Keep the configured compiler and the [failed-check diagnostic][frozen-error].
  The [performance decision][judgment] allows an unused private directory after a killed install.
- No release is running.
  Keep planned changes together under [the release timing rule](../../AGENTS.md#when-to-release).
  The [Git registry job](https://github.com/Aquaticats/Monochromatic/actions/runs/49195699900) emitted its notice and skipped twelve steps.
  Both archive jobs and attestations succeeded.
  Check the equivalent registry step the next time each shadow has a release to make.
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
[launcher-verified]: ../../package/mpm-shadow/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md#published-launcher-verification-at-2026-12-14t0048520000

[guest-policy]: ../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md
[namespace-read]: ../troubleshooting/apparmor-refuses-the-mount-namespace-of-a-zfs-removal.md
[reverse-request]: ../troubleshooting/a-refused-zfs-removal-unmounts-the-worktree-on-a-later-event.md
[cancel-stop]: ../troubleshooting/why-stopping-zfs-worktree-reconciliation-was-canceled.md
[staging-record]: ../../package/git-policy/cli/doc/release-pass-findings-2026-11-27.md
[staging-rules]: ../decision/cli-git-zfs-staging-under-cache.md
[judgment]: ../decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md
[shadow-archives]: ../decision/static-musl-release-archives-of-the-four-shadow-tools.md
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
- Follow the [compute and release decisions][compute] for the wrapper and shadows.
  Use OVHcloud Kubernetes for work it can run,
  save guest machines for tests that require them,
  and use the published archives for installs.
- The ZFS route comes first among the remaining work.
  Heavy use of worktrees waits for it,
  by the owner's word of 2026-11-18:
  "We shouldn't use worktrees heavily before we implement the zfs parts for the git wrapper."
  For the ZFS route's own work the width is the owner's of 2026-11-23:
  "Up to 64 rounds at once.",
  and later steps' pieces are built ahead of the plan's order,
  unwired:
  "Build them ahead,
  unwired (Recommended)"
  (`doc/decision/zfs-route-later-pieces-built-ahead-unwired-and-up-to-64-rounds-at-once.md`).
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
- This session answers for the wrapper,
  the Pi driver,
  mpm and the way Cargo is run here.
  The owner,
  2026-11-13:
  "You're responsible for the driver,
  the wrapper,
  mpm,
  cargo.
  If you find a issue you or a subagent fix it."
- Every run is kept moving:
  when one ends,
  its result is read,
  recorded here,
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

## The state at 2026-11-27T23:23:34-05:00

`main` was `00740b0320`.
What landed before this time is in its own records and closed issues,
and the merges are in `git log --merges`.
Sixteen rounds merged on the evening of 2026-11-26,
and `git log --first-parent --merges --since='2026-11-27 00:00'` counts 325 more by this time.

### What changed between 2026-11-27T23:27-05:00 and 2026-11-28T02:33-05:00

Written at 2026-11-28T02:33-05:00 by the coordinating session,
unapproved and non-final.
The sections of this file that follow it still describe 2026-11-27T23:23:34-05:00,
and this section is folded into them at the next cut of the file.

#### The owner's answers

`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md` holds them verbatim.
In short:
the rounds of that night ride;
a later batch is bounded by guests alive;
GitHub's hosted runners come before any paid provider;
the crate split's round 4 waits for its signatures to be read;
a 128 GiB swap partition is cut from the old NVMe;
the 860 drive's unit is carried over and the old NVMe's data moves to it;
a use that wires a built ZFS piece into its command merges with its layout finding unrecorded
(`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`);
the removal's round merges and alphas go out as usual;
and `mvm` gains an OVHcloud backend whose billed tests are authorised
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`).

#### Releases

- The wrapper's `0.6.1-alpha.52`:
  the container gate on `229d5310eb` ran no test,
  because the machine killed its compiler;
  the gate on `af9c816379` ended 0
  (2026-11-28T00:57:04-05:00 to 01:22:28);
  the install proof over alpha.51 passed
  (01:34:38 to 01:42:54);
  dispatched 01:44:05,
  published by 01:52:15,
  release commit `bf46e60f6d`.
  Its lock row stays at `0.6.1-alpha.44` and the session's link is untouched.
  Two same-vendor second passes started after 02:01:51:
  one on the merges that change what a person meets,
  one on the merges that claim no change.
  Their reviews land in
  `~/temp/agent/git-policy-cli-alpha-52-release-review-behaviour-2026-11-28/keep/review.md` and
  `~/temp/agent/git-policy-cli-alpha-52-release-review-no-change-merges-2026-11-28/keep/review.md`.
- `cargo-shadow` `0.1.5-alpha.18`:
  the two rounds on the alpha.17 read were joined in one tree,
  whose package task failed once on `control_group_stop::report_tests::a_member_in_a_group_below_the_scope_is_named_where_it_stands_and_as_one_that_may_still_write`
  at 20.177 s and passed whole on the second run;
  merged as `9f088e122a` at 01:57:38,
  dispatched 02:07:22,
  published by 02:11:00,
  release commit `baa801f43a`.
  Its lock branch,
  its install and its second pass are owed.

#### Seven rounds joined and merged

`main` took seven ended rounds as one branch,
`feat/git-policy-cli-seven-ended-rounds-joined-in-one-tree`
(merge `17cb8febaf`,
2026-11-28T02:29:05-05:00),
each as its own merge inside it:
issue 6615's guest driver cure,
issue 6642's wrapper half,
`doctor`'s checks for plan steps 19 and 20,
the lost-event triggers' handler side and wrapper side,
the management grammar that admits `cancel-worktree-removal` and `settle-worktree-clone-record`,
and last the round that switches the removal's command path on.

The joined tree failed six controls,
all from the removal round's own change:
it had changed the words of `NO_REMOVAL_WORDS` and run neither the modules that spell them,
nor the whole `source_guard` module after its guest arm was added.
The fixes are one commit,
merged as `6697c0c204` at 02:29:58:
four controls read the constant;
the marked origin's ways forward no longer name the cancel command in the form where nothing is pending;
the removal arm's sweeper child has its line in the ledger of test children;
the sentence a self-cancelled removal prints no longer offers `--force` or a command "once it is added";
and three passages of `SPEC.md` and `README.md` say what is so with both rounds in.

**`main` held the six failing controls for 53 seconds**,
from `17cb8febaf` to `6697c0c204`:
the session's first commit of the fixes named no path,
the wrapper refused it,
and the script went on to push and merge the join without it.
A round that merged `main` in that minute meets those failures;
they are not its own.

Checked on the fixed tree:
`cargo fmt --check`,
the Clippy task with the test-only switches,
and six modules
(`source_guard`,
`health::doctor_zfs_route`,
`worktree_clone_slot_state`,
`worktree_removal_deferred_origin_check`,
`worktree_clone_removal_cancel` and `worktree_clone_mount_protocol`:
829 passed,
none failed).
Checked on the tree before the fixes only:
the other two Clippy tasks,
the binary's management tests,
the package's type check,
and the rest of the modules the seven rounds changed.
The fix commit's message and an earlier text of this section said all of those ran on the fixed tree;
they did not,
and a comment on commit `daa5132fc3` says so.
A whole gate on `main` waits behind a memory test and runs after it.

What the rounds left,
by their own reports:

- The removal's guest arm is written and not green:
  its third run stopped at the mount handler's `user-cache` step,
  because the arm's fixture writes no user-cache pin.
- Almost none of the removal round's new controls was shown able to fail,
  and its plant of the live pass's no-folder guard opened `/dev/zfs` on this host once
  (2026-11-28T01:10-05:00;
  opened only,
  no request sent).
  The owner was told.
- Two guest arms of the slot state still expect the old refusal.
- The grammar round's three guest arms never printed a result:
  the machine ended its three attempts.
- The check before a forwarded command has no call site,
  and its cost is not measured.
- Issue 6615's cure removes the leftover mount,
  and the arm did not end 0 in any of eight runs after it,
  for the arm's own thirty-second wait under load and for what a run that dies inside the arm leaves.
  The issue stays open.
- A test of the wrapper wrote a 17-byte file named `add_route` into the package folder once.

#### The layout findings `main` prints, which no line records

The repository linter on `package/git-policy/cli` prints the `rust/folder-uses-links` findings listed here,
read on `main` at `b9761aef43` at 2026-12-04T19:00:24-05:00.
Each came with the wiring of a built piece into the command that reaches it,
which the project merges with its findings unrecorded
(`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`,
"Wiring uses merge with their findings unrecorded").
Those in `checkout_propagation`,
`health`,
`machine_route_facts`,
`worktree_clone_add_route`,
`worktree_clone_mount_handler` and `worktree_clone_shutdown_unmount_pass` came on 2026-12-04 with four pieces of the ZFS route
(the watches comparison after a clone fill,
`doctor`'s report of the route,
the shutdown unmount pass,
and the sweep's private propagation step);
the others stood before that day.
One is a loop between two folders and not a use inside a loop the allow list tolerates:
the handler's mode dispatch uses the shutdown unmount pass,
whose files use the handler.
A `rust/folder-uses-links` finding outside this list is a new tangle.
The linter's `rust/max-lines` findings are not listed here.

Eight of the entries below are the round
`pi-git-policy-cli-the-root-handlers-unmount-turn-reads-every-holder-namespace-before-its-first-mount-call-and-files-the-scan`'s,
which wired the forced arm's read-only preflight into the mount handler's unmount turn:
they are the eight bullets that carry that round's name and the words "its unmount turn's read".
`main` at `b9761aef43` did not print them,
and the eight come from the one use the handler gains of the forced arm,
which closes a loop through seven uses that stood before it;
the round's report holds the measurement that removing that one use alone leaves `main`'s count.
They merge unrecorded under the section above and add no line to
`package/git-policy/cli/layout-allow-list/folder-rule.txt`.

- `src/native/checkout_propagation/checkout_mount_checks.rs` line 35:
  `checkout_propagation` uses `subvolume`;
- `src/native/checkout_propagation/propagation_calls.rs` line 34:
  `checkout_propagation` uses `foundation`;
- `src/native/checkout_propagation/propagation_record_file.rs` line 38:
  `checkout_propagation` uses `worktree_clone_mount_protocol`;
- `src/native/health/doctor.rs` line 622:
  `health` uses `machine_route_facts`;
- `src/native/invocation/management.rs` line 89:
  `invocation` uses `worktree_clone_cancel_and_settle_commands`;
- `src/native/invocation/management.rs` line 94:
  `invocation` uses `worktree_clone_removal_cancel`;
- `src/native/invocation/management_arguments.rs` line 30:
  `invocation` uses `worktree_clone_record_settling`;
- `src/native/invocation/wrapped_command.rs` line 537:
  `invocation` uses `worktree_clone_mount_protocol`;
- `src/native/machine_route_facts/one_look_at_a_path.rs` line 30:
  `machine_route_facts` uses `health/doctor_zfs_route`;
- `src/native/machine_route_facts/the_boot_identity_read.rs` line 103:
  `machine_route_facts` uses `foundation`;
- `src/native/machine_route_facts/the_clone_requests_read.rs` line 47:
  `machine_route_facts` uses `worktree_clone_mount_protocol`;
- `src/native/machine_route_facts/the_datasets_read.rs` line 45:
  `machine_route_facts` uses `worktree_clone_mount_handler`;
- `src/native/machine_route_facts/the_delegation_read.rs` line 46:
  `machine_route_facts` uses `worktree_clone_add_route`;
- `src/native/machine_route_facts/the_facts_a_later_step_owns.rs` line 63:
  `machine_route_facts` uses `worktree_clone_removal_cancel`;
- `src/native/machine_route_facts/the_machines_route_facts.rs` line 113:
  `machine_route_facts` uses `worktree_clone_mount`;
- `src/native/machine_route_facts/the_machines_route_facts.rs` line 293:
  `machine_route_facts` uses `subvolume`;
- `src/native/machine_route_facts/the_route_layout.rs` line 39:
  `machine_route_facts` uses `zfs_mounted_dataset`;
- `src/native/machine_route_facts/the_route_places.rs` line 53:
  `machine_route_facts` uses `worktree_clone_unmount`;
- `src/native/worktree_clone_add_route/add_route_run_end.rs` line 34:
  `worktree_clone_add_route` uses `worktree_clone_watch_rebinding`;
- `src/native/worktree_clone_cancel_and_settle_commands/a_cancel_command_answered.rs` line 36:
  `worktree_clone_cancel_and_settle_commands` uses `worktree_clone_removal_cancel`;
- `src/native/worktree_clone_cancel_and_settle_commands/a_settling_command_answered.rs` line 37:
  `worktree_clone_cancel_and_settle_commands` uses `worktree_clone_record_settling`;
- `src/native/worktree_clone_cancel_and_settle_commands/a_settling_command_answered.rs` line 43:
  `worktree_clone_cancel_and_settle_commands` uses `zfs_mounted_dataset`;
- `src/native/worktree_clone_cancel_and_settle_commands/the_mount_request_a_cancellation_files.rs` line 25:
  `worktree_clone_cancel_and_settle_commands` uses `worktree_clone_mount_protocol`;
- `src/native/worktree_clone_cancel_and_settle_commands/the_mount_request_a_cancellation_files.rs` line 32:
  `worktree_clone_cancel_and_settle_commands` uses `worktree_clone_removal_proof_and_plan`;
- `src/native/worktree_clone_cancel_and_settle_commands/the_place_the_two_commands_run_in.rs` line 25:
  `worktree_clone_cancel_and_settle_commands` uses `repo_read`;
- `src/native/worktree_clone_cancel_and_settle_commands/the_place_the_two_commands_run_in.rs` line 30:
  `worktree_clone_cancel_and_settle_commands` uses `worktree`;
- `src/native/worktree_clone_cancel_and_settle_commands/the_pool_a_command_reads.rs` line 30:
  `worktree_clone_cancel_and_settle_commands` uses `worktree_clone_mount_handler`;
- `src/native/worktree_clone_forced_removal/blocker_end.rs` line 46:
  `worktree_clone_forced_removal` uses `process`;
  (round
  `pi-git-policy-cli-the-root-handlers-unmount-turn-reads-every-holder-namespace-before-its-first-mount-call-and-files-the-scan`,
  its unmount turn's read);
- `src/native/worktree_clone_forced_removal/caller_property.rs` line 46:
  `worktree_clone_forced_removal` uses `worktree_clone_mount_protocol`;
  (round
  `pi-git-policy-cli-the-root-handlers-unmount-turn-reads-every-holder-namespace-before-its-first-mount-call-and-files-the-scan`,
  its unmount turn's read);
- `src/native/worktree_clone_forced_removal/caller_property.rs` line 67:
  `worktree_clone_forced_removal` uses `worktree_clone_unmount`;
  (round
  `pi-git-policy-cli-the-root-handlers-unmount-turn-reads-every-holder-namespace-before-its-first-mount-call-and-files-the-scan`,
  its unmount turn's read);
- `src/native/worktree_clone_forced_removal/caller_property.rs` line 470:
  `worktree_clone_forced_removal` uses `foundation`;
  (round
  `pi-git-policy-cli-the-root-handlers-unmount-turn-reads-every-holder-namespace-before-its-first-mount-call-and-files-the-scan`,
  its unmount turn's read);
- `src/native/worktree_clone_forced_removal/holder_scan_file.rs` line 33:
  `worktree_clone_forced_removal` uses `clone_holder_scan`;
  (round
  `pi-git-policy-cli-the-root-handlers-unmount-turn-reads-every-holder-namespace-before-its-first-mount-call-and-files-the-scan`,
  its unmount turn's read);
- `src/native/worktree_clone_forced_removal/the_acts_the_child_makes.rs` line 34:
  `worktree_clone_forced_removal` uses `lock`;
- `src/native/worktree_clone_forced_removal/the_acts_the_child_makes.rs` line 36:
  `worktree_clone_forced_removal` uses `lock`,
  the same pair the line 34 entry above reads at `b9761aef43`,
  which the loop this round re-closes makes a finding again;
  (round
  `pi-git-policy-cli-the-root-handlers-unmount-turn-reads-every-holder-namespace-before-its-first-mount-call-and-files-the-scan`,
  its unmount turn's read);
- `src/native/worktree_clone_forced_removal/the_childs_act.rs` line 67:
  `worktree_clone_forced_removal` uses `subvolume`;
  (round
  `pi-git-policy-cli-the-root-handlers-unmount-turn-reads-every-holder-namespace-before-its-first-mount-call-and-files-the-scan`,
  its unmount turn's read);
- `src/native/worktree_clone_mount_handler/handler_mode_dispatch.rs` line 51:
  `worktree_clone_mount_handler` uses `worktree_clone_shutdown_unmount_pass`,
  which uses it back at `src/native/worktree_clone_shutdown_unmount_pass/one_mounts_unmount.rs` line 57
  (a loop between the two folders);
- `src/native/worktree_clone_mount_handler/propagation_step_before_a_sweep.rs` line 28:
  `worktree_clone_mount_handler` uses `checkout_propagation`;
- `src/native/worktree_clone_mount_handler/sweep_unmount_under_the_claim.rs` line 32:
  `worktree_clone_mount_handler` uses `worktree_clone_forced_removal`,
  which is the one use of the eight above that the round adds itself;
  (round
  `pi-git-policy-cli-the-root-handlers-unmount-turn-reads-every-holder-namespace-before-its-first-mount-call-and-files-the-scan`,
  its unmount turn's read);
- `src/native/worktree_clone_shutdown_unmount_pass/one_mounts_checks.rs` line 42:
  `worktree_clone_shutdown_unmount_pass` uses `subvolume`;
- `src/native/worktree_clone_shutdown_unmount_pass/one_mounts_checks.rs` line 43:
  `worktree_clone_shutdown_unmount_pass` uses `worktree_clone_mount`;
- `src/native/worktree_clone_shutdown_unmount_pass/one_mounts_checks.rs` line 45:
  `worktree_clone_shutdown_unmount_pass` uses `worktree_clone_unmount`;
- `src/native/worktree_clone_shutdown_unmount_pass/one_mounts_unmount.rs` line 55:
  `worktree_clone_shutdown_unmount_pass` uses `clone_holder_scan`;
- `src/native/worktree_clone_shutdown_unmount_pass/one_mounts_unmount.rs` line 58:
  `worktree_clone_shutdown_unmount_pass` uses `worktree_clone_mount_protocol`;
- `src/native/worktree_clone_shutdown_unmount_pass/shutdown_unmount_places.rs` line 130:
  `worktree_clone_shutdown_unmount_pass` uses `foundation`;
- `src/native/worktree_clone_shutdown_unmount_pass/shutdown_unmount_request.rs` line 33:
  `worktree_clone_shutdown_unmount_pass` uses `zfs_mounted_dataset`;
- `src/native/worktree_clone_shutdown_unmount_pass/shutdown_unmount_sources.rs` line 40:
  `worktree_clone_shutdown_unmount_pass` uses `mount_namespace_scan`.

#### Rounds started at 2026-11-28T02:31:42-05:00

One batch of five,
on the virtual writer:

- `mvm-cli-ovhcloud-backend-beside-the-hetzner-one`:
  builds the backend and its unit tests,
  and makes no call with the keys;
  the session runs its billed test from the main checkout.
- `zfs-removal-switch-runs-green-in-a-guest-and-its-controls-can-fail`.
- `zfs-removal-switch-sentences-say-what-the-running-removal-does`.
- `zfs-grammar-commands-guest-arms-run-green`.
- `zfs-lost-event-check-before-a-command-wired-with-its-cost-measured`.

Nine rounds of 2026-11-27 were still running at 01:55:
the two that gather `doctor`'s facts,
the private propagation step,
the shutdown unmount body,
the two on the forced arm,
and the guest arms of plan steps 19,
21 and 22.
The Dylint driver proposal's revision round never ran on 2026-11-27:
its start ended without a run at 23:03,
because the secrets file could not be decrypted while the machine was out of memory,
and the session listed it as running until 2026-11-28T02:49.
It was started again at 02:50:06.

Owed after them:
the removal's five-point kill matrix,
its delegated batch,
its rollback arm and its split-batch arm in a guest,
and the removal's own entries in the folder of unanswered requests.

#### Started and done between 02:33 and 02:51

- Four rounds answer two second-pass reads,
  started at 02:43:02:
  two on the linter's alpha.24 read
  (the allow-list reader's cost and sentences;
  the line-break fix's passes,
  its line limit and its README)
  and two on `mpm-shadow`'s alpha.19 read
  (two installs at once and what the removal keeps;
  four sentences and a name too long to link).
  Every finding of both reads is routed to one of them,
  and each brief says what the session made of it.
- Two rounds write proposals for the owner,
  started at 02:45:56:
  the crate split's five changed signatures of round 4,
  and what GitHub's hosted runners should carry.
- `cargo-shadow` `0.1.5-alpha.18` is locked
  (merge `4cf7cc74b8`)
  and installed
  (02:38:02),
  the session's wrapper link was restored after the install,
  and a same-vendor second pass reads the release.
  Issue 6645 is closed with what merged.
- Issues filed:
  6649
  (a 17-byte file named `add_route` appeared in the wrapper's package folder,
  writer not known),
  6650
  (the `cargo-shadow` control that failed once at its 20-second bound),
  and 6651
  (a Pi run ends `pi-not-stopped` when Pi outlives SIGKILL by 5000 ms on a host out of memory).
  Issues 6615 and 6642 have comments with what their rounds measured,
  and both stay open.
- Swap was nearly full again at 02:44:23
  (`SwapFree` 3,280,544 kB),
  so a 64 GiB swap file on the 860 drive bridges until the old NVMe's partition is up
  (`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
  the nineteenth batch).
  It is in no `fstab`,
  and while it is on the 860 drive's unit cannot stop.
- One whole container gate started on `main` at `3d64028ef3` at 02:48:47,
  after free memory plus free swap read 40,000,000 kB on three readings a minute apart.
  Its log is `~/temp/agent/gate/gpc-gate-wrapper-next-alpha-on-3d64028ef3-20261128T024847-0500.log`.
- The OVHcloud round's brief said its worktree holds no secrets file.
  It does,
  because the worktree's creation copies ignored files,
  and a correction reached the round's inbox at 02:49:15:
  no call with the keys,
  and the five names unset in front of every check.

#### Started and done between 02:51 and 03:16

- The wrapper's two second-pass reads of `0.6.1-alpha.52` ended,
  both by a same-vendor reader,
  neither with a High finding.
  The behaviour read found one Medium:
  with `core.worktree` set in a plain main checkout,
  a bare `!git` alias typed in a subdirectory with `-C <a clean worktree>` resets the main checkout,
  and the wrapper judges the clean worktree and lets it run.
  The release before does the same.
  The read of the merges that claim no change of a release build found two Mediums in the guest drivers:
  an interrupted driver leaves its recipe step running,
  and a launcher that was refused is no longer refused at once.
  Four rounds answer the two reads,
  started at 02:55:24 and 03:13:06:
  the reading of a `!` alias,
  the `final-newline` hints,
  the guest drivers' shared steps,
  and the surface control with three source guards.
  Two things stay the owner's:
  whether an alias the wrapper cannot read is refused,
  and the three refusals that issue 6641's closing comment records.
- The round on GitHub's hosted runners ended at 03:06:55 and merged as `6b06c7149c`:
  `doc/planning/github-hosted-runners-for-package-checks-and-a-guest.md`.
  It measured that `advisory-core`'s window counts skipped runs,
  so it admitted none of its last 200,
  and that a standard public runner opens `/dev/kvm` after one `setfacl` and boots a small guest in 44 seconds.
  A gate read by a same-vendor reader runs,
  and the owner is asked the proposal's five questions after it.
- The round that closes the last file loop in `foundation/` started at 03:13:06,
  on the third way the questions file records,
  which is the session's pick with the owner's veto open.
- `mise run //package/toml-edit/core:test:unit` and `mise run //package/logger/core:test:unit` exit 1 on `main`,
  each against a built copy older than its sources
  (issue 6637,
  with a comment that holds the measurement).
  Built first,
  the first passes,
  and the second keeps one failing control on a loaded host
  (issue 6652).

#### Started and done between 03:16 and 03:30

- The whole gate on `main` at `3d64028ef3`,
  which holds the seven joined rounds,
  passed at 03:20:06:
  `12474 tests run: 12474 passed (7 slow), 51 skipped`
  (`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md` lists it with the two gates of `0.6.1-alpha.52`).
  A second gate started at 03:23 on `05cf4c8820`,
  because the merge after the first one changes sentences the binary tests assert.
- How the next alpha goes,
  the session's pick with the owner's veto open:
  wrapper branches keep merging,
  because no gate holds a merge;
  the alpha ships from the tip once a gate is green,
  and its record names the gated commit and each wrapper merge after it with the checks that merge had.
  One thing it waits for is the lock control described under the next point.
- The round that makes every sentence beside a removal say what the running removal does merged as `b0c8bed3e8`.
  It changed words only,
  and it found behaviour that departs from the records:
  - a slot whose removal stopped part way,
    with its destruction plan standing,
    gets no answer from the wrapper,
    so `git worktree remove` there goes to Git,
    where the accepted design has the removal's next run resume the plan
    (issue 6653,
    measured by a host probe);
  - nobody has measured what a removal does at a whole clone whose registration holds a lock a person wrote:
    no file of the removal's entry reads the lock,
    and the only file of its order that names the lock is the Git settle,
    after the destroy;
  - two guest arms still assert the refusal the release gave before the removal was switched on
    (`binary_zfs_slot_state_guest_tests.rs` and `binary_zfs_managed_lock_guest_tests.rs`).
  Two rounds started at 03:27:53.
  The first works on the host
  (`fix/git-policy-cli-zfs-removal-entry-resumes-from-its-standing-plan-and-reads-a-persons-lock-before-it-destroys`):
  its first commit is a control that answers the lock question,
  and then the refusal before the first write if anything is destroyed,
  the resume from a standing plan,
  and the sentences.
  The second restructures the slot-state guest arm in a guest.
  If the lock control shows a destroy under a person's lock,
  the owner is asked before the alpha ships,
  or it ships once the refusal has merged.
  Still owed after them,
  in a guest:
  the lock arm's removal assertions,
  and the removal's kill matrix with a resumed removal.
- The first of `mpm-shadow`'s two rounds on the alpha.19 read merged as `be3a61bcd4`:
  a link another run took is no failure at any of the removal's three calls,
  a temporary link the run cannot judge is kept and named,
  and the program's own link is kept only for an install of this program.
  Eight of its controls were red on the released code.
  One choice of its own to weigh at the next second pass:
  a name an earlier release left is now kept and named on every install,
  where it used to be removed when its process number was free.
- The crate split's round-4 proposal merged as `3e05dae625`:
  `doc/planning/cli-git-crate-split-round-4-the-five-changed-signatures.md`,
  with five questions for the owner.
  Two of its first choices depart from the plan's own signature
  (one answer per process for the system settings path,
  and a value in place of a thread-local for the step record).
  A gate read by a same-vendor reader runs,
  and the owner is asked after it.
- The measurement of the wrapper's development profile is briefed and waits behind a memory test
  (free memory plus free swap at 80,000,000 kB on three readings a minute apart),
  because it builds the crate about a dozen times.

#### Started and done between 03:30 and 05:16

Unapproved and non-final:
every merge named here went in on its round's ended report,
read whole,
and no gate has read `main` since `05cf4c8820`.

- The owner corrected the session:
  an option had said "an encrypted swap partition" and the session then chose how.
  Two rules followed in `AGENTS.md`
  (`OHW`:
  an option says how it works;
  `YSC`:
  a yes covers only what the option's text stated;
  commit `87c10d6f9d`),
  and the answers are in
  `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`
  (commit `352967bddf`).
- The gate on `05cf4c8820` ended red at 03:55:53:
  `12475 tests run: 12471 passed (10 slow), 4 failed, 51 skipped`.
  All four are in `native_binary`,
  and each met a bound while the host was stalled on memory
  (`MemAvailable` 0 kB and `/proc/pressure/memory` `full avg10=49.62` at 03:51:23,
  with the new swap partition on and 131 GB of swap free):
  `fault_trace::storage_that_fails_during_a_commit_leaves_a_recoverable_repository`
  (native Git's own commit ended at the control's 60 s bound),
  `lfs_pre_push::a_failing_upload_blocks_the_reconcile_push_of_an_auto_push`,
  `lfs_server::a_numeric_mirror_uploads_the_objects_of_every_branch_it_publishes`
  and `lfs_pre_push::the_reconcile_push_of_an_auto_push_runs_the_upload_before_the_ref_moves`.
  Owed:
  its line in the gate's troubleshooting record,
  and an issue for the four bounds after a search.
- The lock control answered the question the alpha waited for
  (round `zfs-removal-entry-resumes-from-its-standing-plan-and-reads-a-persons-lock-before-it-destroys`,
  merged as `2d5f167ae9`):
  on `main` a removal of a slot under a person's own lock sent the clone's snapshot request,
  the head destroy and the origin snapshot's request before anything refused.
  The removal now reads the lock before its first write and refuses every spelling,
  naming `git worktree unlock <slot>`;
  and a slot a destruction plan names is the removal's own,
  resumed from the plan
  (issue 6653).
  Three choices of it wait for the owner:
  what two forces do at a person's lock,
  a plan that does not read,
  and a clone mounted at the staging folder.
  Two guest arms assert the behaviour from before it
  (`binary_zfs_managed_lock_guest_tests.rs` and `binary_zfs_slot_state_guest_tests.rs`),
  and the kill matrix and the lock refusal on a real slot are owed in a guest.
- A third gate was started behind a memory test at 05:14,
  on the tip that holds `2d5f167ae9`:
  three readings a minute apart with `MemAvailable` over 6,000,000 kB and `full avg60` under 10,
  then `native:gate:main-tip`.
  Its steps and verdict go to
  `~/temp/agent/wrapper-gate-on-main-after-the-lock-refusal-merge-2026-11-28/keep/`.
  The wrapper's next alpha follows its verdict.
- The four fix rounds on the alpha.52 reads are on `main`:
  the surface control and three guards (`039e39b885`),
  the `final-newline` hints and the guest drivers' shared steps (joined,
  `79c2100e94`),
  and the shell alias judged where Git acts (joined,
  `b742da6ca8`).
  All four appended to `package/git-policy/cli/doc/release-pass-findings-2026-11-27.md`,
  so the two joins wrote that record from the commits themselves.
- The check before a command is wired
  (`fcaea34f36`):
  one call in `run_wrapped_command`,
  measured at 1.40 µs a call,
  0.022% of the cheapest forwarded command.
  It is the twelfth `rust/folder-uses-links` finding `main` prints
  (`src/native/invocation/wrapped_command.rs` line 537),
  unrecorded as the amendment of 2026-11-28 permits.
  The design's sentence that the check is compiled out with the nudge's switch off no longer holds;
  the pick,
  with the veto open,
  is to keep the check and amend that sentence.
- Plan step 19's guest arms merged as `18327d05f6`:
  the unit texts and drop-ins read by a real manager,
  the immutable entry's verdict on a real dataset (six of seven lines;
  `other-owner` is committed and unproven),
  `snapdir=disabled` set and inherited,
  the migration and its rollback run step by step,
  and six corrections of `doc/runbook/zfs-checkout-migration-and-boot-setup.md`.
  The reboot arm's idle-clone half waits for a guest whose boot the route's gate accepts:
  the recipe's guest boots its packaged 2.2.2 module.
- The round `zfs-grammar-commands-guest-arms-run-green` ended at 03:40:28 without a report:
  its agent was killed after a 40-minute wait for a free guest slot,
  at the memory stall.
  Its branch holds four commits and no guest arm ran.
  A fresh round on that branch is owed.
- `mpm-shadow` `0.2.7-alpha.20` is locked (`6b9eb2e041`) and installed,
  and `monochromatic-lint` `0.5.2-alpha.25` was published at 2026-11-28T09:54:50Z,
  locked (`4ca36f9963`) and installed.
  A second pass of each is owed.
  The second pass of `cargo-shadow` `0.1.5-alpha.18` came back with no High,
  two Medium and six Low points
  (`~/temp/agent/cargo-shadow-alpha-18-release-review-2026-11-28/keep/review.md`,
  scratch);
  its fix round is owed.
- `mvm` gained an `ovh` backend
  (`3ab6ae05c9`),
  a fix to its default regions
  (`6ce12fab98`)
  and a fix to its image choice
  (`8200df4622`).
  Two billed runs were made and neither gave a machine that answered;
  no instance is left.
  The owner chose no option for a third run and wrote that `mvm` should take vCPUs and memory and pick the size.
  Everything the owner said and what each run did is in
  `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`;
  the design is `doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md`
  (`ed7bfaad44`),
  whose gate read was started at 05:12.
  The AppArmor rules it needed are the twentieth batch.
- Proposals:
  the Dylint proposal's revision merged as `8bf343a7cf` and its second gate read was started at 04:40;
  the line-break proposal's second revision merged as `8638a53928`,
  and its third gate read answered not ready,
  with three High points and no survey rerun needed;
  the hosted-runners proposal's gate read answered not ready with five High points;
  the crate split's round-4 proposal's gate read answered not ready with five High points.
  A revision round for each of the last three is owed,
  and none of their questions has gone to the owner.
- The push hook did not push merge `8200df4622` within 150 s;
  it was pushed by hand,
  and the merges after it are checked a minute after each and pushed by hand where the hook has not.
- Rounds running at 05:16,
  from the unit list:
  - `foundation-the-words-of-the-stopped-reader-move-below-the-queue-and-the-last-file-loop-closes`
  - `zfs-doctor-gathers-each-managed-clones-facts-from-the-live-system`
  - `zfs-doctor-gathers-the-machines-route-facts-from-the-live-system`
  - `zfs-forced-arm-ends-a-holder-in-a-taskless-mount-namespace`
  - `zfs-forced-arm-stops-a-locked-holders-own-user-unit`
  - `zfs-private-propagation-step-built-ahead-unwired`
  - `zfs-removal-switch-runs-green-in-a-guest-and-its-controls-can-fail`
  - `zfs-shutdown-unmount-body-built-ahead-unwired`
  - `zfs-slot-state-guest-arm-asserts-what-the-switched-removal-does`
  - `zfs-step-21-guest-arms-for-dependency-repair-and-watches`
  - `zfs-step-22-guest-half-gaps-pinned-output-and-a-parent-above-64-clones`

#### Started and done between 05:16 and 05:52

Unapproved and non-final.

- The machine's memory stall after 05:20 was one unit:
  every guest `mvm` starts runs in `mvm-libvirt-session.service`,
  which `mvm` limited to half the machine's memory,
  and eight guests that had touched 58.2 GiB swapped against that limit while the machine had memory free.
  The reading is in `doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`,
  "The guests' unit at its own memory cap,
  2026-11-28".
  The session's bound of nine guests alive had never been set against that limit.
- The owner answered four questions on it
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
  "The guests' memory"):
  three quarters of memory for the unit with six guests alive;
  applied to the running unit at once
  (`MemoryMax=47364M` at 05:45:26,
  a runtime setting that a reboot undoes);
  the shelved guest-memory proposal's question on building the test binaries outside the guest reopened;
  and guests on OVHcloud pursued,
  with no memory bought.
  Within two minutes of the change the unit's and the machine's pressure read 0.
- A guest round creates its guest only when fewer than six are alive,
  and waits for a slot inside one command,
  never as an idle agent.
  No round is given a test on the machine-wide pressure line as a gate for its builds:
  that line read the guests' unit,
  and a measurement round waited 1,323 s behind it.
- Six of the eight guests had been made without free page reporting,
  because the built `mvm` the rounds ran was older than its source
  (issue 6655).
- Four rounds started at 05:50:33 for those answers:
  the unit's limit in `mvm`'s code,
  issue 6655,
  the measurement of test binaries built outside the guest,
  and the revision of the `mvm` sizes proposal against its gate read
  (not ready,
  five High points).
  The third billed OVHcloud run stays unapproved.
- A whole gate has run on `main` at `d4faaf0807` since 05:39:53
  (`gpc-gate-wrapper-next-alpha-on-d4faaf0807-20261128T053953-0500`),
  started behind a test on `MemAvailable`;
  the guests' unit swapped beside it until 05:45:26.
  The wrapper's next alpha follows its verdict.
- Merged:
  the development-profile measurements
  (`888d3646df`;
  incremental compilation lowers the largest compiler's memory by a third on a rebuild and does not raise it on a first build;
  its proposal is under a gate read),
  and the forced arm's stop of a locked holder's own user unit
  (`d4faaf0807`;
  built and measured in a guest,
  unreachable while the stop's wait has no value).
- Second passes started for `monochromatic-lint` `0.5.2-alpha.25` and `mpm-shadow` `0.2.7-alpha.20`.
  `toolchain:update` in a lock worktree had already put both new binaries into the shared toolchain root while rounds ran:
  the update is the step that changes the shared binaries,
  not `toolchain:install`.
- Gate reads came back not ready for the Dylint proposal's revision (four High points)
  and the line-break proposal's second revision (three High points);
  their next revisions,
  and those of the hosted-runners and crate split proposals,
  are owed,
  as is the fix round for the two Medium and six Low points of the `cargo-shadow` `0.1.5-alpha.18` read.
- Three choices the removal's lock and plan round left are in `doc/handover/questions-for-the-owner.md`.
- Rounds running at 05:52,
  from the unit list:
  - `zfs-doctor-gathers-the-machines-route-facts-from-the-live-system`
  - `zfs-forced-arm-ends-a-holder-in-a-taskless-mount-namespace`
  - `zfs-private-propagation-step-built-ahead-unwired`
  - `zfs-removal-switch-runs-green-in-a-guest-and-its-controls-can-fail`
  - `zfs-shutdown-unmount-body-built-ahead-unwired`
  - `zfs-slot-state-guest-arm-asserts-what-the-switched-removal-does`
  - `zfs-step-21-guest-arms-for-dependency-repair-and-watches`
  - `zfs-step-22-guest-half-gaps-pinned-output-and-a-parent-above-64-clones`

#### Started and done between 05:52 and 06:14

Unapproved and non-final.

- On the removal the owner answered what force does:
  "--force overrides anything and delete and destroy no matter what.",
  and on its reach,
  "Two force does everything.
  One force - you pick."
  A destruction plan that cannot be read and a clone at the staging folder refuse without force,
  and the foundation folder's loop stays closed as built
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
  "What force does on a ZFS removal").
  The session's pick for one force is recorded there with the veto open.
  Two mechanisms are recorded as not yet decided:
  how a command that ends its own ancestors still finishes,
  and by what act two forces pass other processes that hold the clone.
- Two rounds started for it at 06:08:
  one builds the part that involves no holder on the host
  (`zfs-removal-reads-force-two-forces-pass-every-refusal-and-two-states-refuse-without-it`,
  steered at 06:12 to settle what one force does at modified or untracked files),
  one designs and measures the two undecided mechanisms in a guest
  (`zfs-two-forces-pass-holders-and-the-2026-11-23-limits-designed-and-measured`).
  The wrapper's next alpha,
  if it ships from the gate now running,
  still refuses two forces at a person's lock,
  with a sentence the owner has since overruled:
  its record says so.
- Merged:
  the foundation folder's last file loop
  (`74f34f6af9`),
  and the gatherer of each managed clone's facts for `doctor`,
  joined with `main` because both sides had added lines at one place in two list files
  (`a2ff2180e9`;
  on the joined tree Clippy twice and 553 tests of the touched modules and the whole source guard passed).
- The limit raised on the guests' unit lives on the running unit alone.
  Every built `mvm` on the machine still starts that unit at half,
  so a later start agrees only once the round that changes `mvm`'s code has merged and the builds are fresh
  (issue 6655).
  A sampler writes the unit's limit each minute into
  `~/temp/agent/wrapper-gate-on-main-after-the-lock-refusal-merge-2026-11-28/keep/guest-unit-each-minute.log`.
- Issues filed:
  6655 (the `mvm` command runs a built copy older than its source),
  6656 (four gate controls at their bounds when the host has no available memory),
  6657 (a merge left unpushed for more than 150 s,
  and an owed push of 2026-11-12 that names a path that is gone).
  Owed still:
  an issue for `mise run //package/mvm/cli:test:unit` hanging in the libvirt test files on this host,
  once the round on the unit's limit reports which file it hangs in.
- The development-profile proposal's gate read answered not ready
  (four High points:
  the memory case rests on rebuilds where the recorded failure was first builds,
  and the arms measured the everywhere option,
  not the one ranked first);
  its revision round is started.
  Revision rounds for the line-break,
  Dylint,
  hosted-runners and crate split proposals start behind the morning's first launcher,
  and the two `cargo-shadow` fix rounds and the second run of the grammar words' guest arms start when the gate's unit ends
  (one waiting command starts both groups).
- The lock procedure,
  corrected:
  `mise run toolchain:update -- <key>` in a lock worktree installs the new binary into the shared toolchain root at once,
  so that step,
  not `toolchain:install`,
  is the one that changes the tools rounds are running.
- Rounds running at 06:14,
  from the unit list:
  - `mvm-cli-the-mvm-command-never-runs-a-build-older-than-its-source`
  - `mvm-guest-test-binaries-built-outside-the-guest-measured-on-the-zfs-recipes-guest`
  - `mvm-sizes-proposal-revised-against-its-gate-read-with-prices-and-every-command`
  - `zfs-doctor-gathers-the-machines-route-facts-from-the-live-system`
  - `zfs-forced-arm-ends-a-holder-in-a-taskless-mount-namespace`
  - `zfs-private-propagation-step-built-ahead-unwired`
  - `zfs-removal-reads-force-two-forces-pass-every-refusal-and-two-states-refuse-without-it`
  - `zfs-removal-switch-runs-green-in-a-guest-and-its-controls-can-fail`
  - `zfs-shutdown-unmount-body-built-ahead-unwired`
  - `zfs-slot-state-guest-arm-asserts-what-the-switched-removal-does`
  - `zfs-step-21-guest-arms-for-dependency-repair-and-watches`
  - `zfs-step-22-guest-half-gaps-pinned-output-and-a-parent-above-64-clones`
  - `zfs-two-forces-pass-holders-and-the-2026-11-23-limits-designed-and-measured`

#### Started and done between 06:14 and 06:58

Unapproved and non-final.

- The owner asked why local guests were still being started three hours after pointing at OVHcloud.
  The session had put a proposal and its reviews in front of the third billed run.
  The owner then gave a standing yes for billed runs by the session and by its rounds,
  inside bounds (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
  "A standing yes for billed runs,
  2026-11-28"),
  and chose a new wording of rule `URF` in `AGENTS.md` (commit `2b222d450b`).
  Before it ends a turn the session lists the project's machines and deletes leftovers named `mvm-*`.
- No name resolved on this machine from 06:21:08 until the owner reconnected IVPN at 06:36:00
  (`doc/troubleshooting/ivpn-3-15-inverse-split-tunnel-overrides-wireguard.md`,
  "Name lookups ride the tunnel for every program").
  Ordinary traffic was outside the tunnel when measured after recovery,
  and neither OpenSnitch nor AppArmor was involved.
- An OVHcloud machine answered:
  a `d2-2` from the image `Ubuntu 26.04` in `BHS5`,
  running 134 s after the create call in one run and 57 s in the next,
  with a command,
  a push and a pull passing in both.
  Merge `dcbb146340` makes `mvm`'s listing leave out an instance the project lists as `DELETED`.
  Still open:
  `destroy` returns while the machine is listed as `DELETING` (read 16 s after the delete call),
  so the billed test's last check fails;
  the round `mvm-cli-ovh-destroy-returns-when-the-instance-is-gone` started at 06:54:55.
  The project listed no machine at 06:56:43.
- Two rounds toward guests on OVHcloud run since 06:24:
  `mvm-cli-create-and-run-take-vcpus-and-memory-and-pick-the-smallest-size-that-fits`
  (the owner's sizing sentence,
  built without waiting for the proposal)
  and `guest-drivers-take-the-mvm-backend-from-one-place-and-one-arm-runs-on-an-ovhcloud-machine`.
  Each has an inbox note that `main` holds `dcbb146340` and `9afd7194ab`.
  The session starts no new round on a local guest once both are merged.
- Merge `9afd7194ab` (issue 6655) makes the `mvm` command run the source beside it,
  and the main checkout was built so that worktrees inherit the launcher.
  Its report leaves for issues:
  `mvm-mcp` and twenty other commands still run a build that can be older than their source,
  and one case of `cli-session-daemon.unit.test.ts` failed in one of three suite runs.
  Its question on what a published `mvm` runs is the owner's and off the stated priority.
- Merge `5a84e361c0` puts the guests' unit at three quarters of memory in `mvm`'s code;
  the main checkout's build computes `47364M`.
- The gate on `d4faaf0807` was green
  (`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`),
  and the wrapper's `0.6.1-alpha.53` was published at 2026-11-28T06:49:18-05:00
  and unpacked under `.cache/wrapper-release-0.6.1-alpha.53/`.
  It does not hold the owner's force answers of 06:01 to 06:05.
  Two second passes by Claude Sonnet started at about 06:57;
  their reviews go to
  `~/temp/agent/git-policy-cli-alpha-53-release-review-behaviour-2026-11-28/keep/review.md` and
  `~/temp/agent/git-policy-cli-alpha-53-release-review-no-change-merges-2026-11-28/keep/review.md`.
- Merge `471d462ccf` holds the development-profile proposal's revision;
  its second gate read started at about 06:57 and writes to
  `~/temp/agent/second-gate-review-of-the-development-profile-proposal-2026-11-28/keep/review.md`.
- Three rounds ended at 06:35:31 with `model-error`:
  their providers could not be reached while names did not resolve,
  and the last one in the writer's list answered that its usage limit was reached.
  They are the line-break revision,
  the measurement of guest test binaries built outside the guest,
  and the design of what two forces do at a holder.
  Each was resumed from its own session at 06:47.
  A resume names the run by its folder's name:
  a whole path in `sessionOf` ends the start with a stack trace,
  which is owed an issue.
  A round that falls through to the provider at its limit ends the same way again.
- The linter's `0.5.2-alpha.25` second pass found no High,
  no Medium and eight Low;
  its fix round is not started.
- At 06:49:21 a round read 106 MiB available on the host with the guests' unit under its raised cap,
  which is the state the move to OVHcloud is for.

#### Started and done between 06:58 and 07:15

Unapproved and non-final.

- The billed OVHcloud test's cleanup ran `destroyAll`,
  which deletes every machine named `mvm-*` in the project,
  and its last check wanted the whole listing empty,
  while three rounds worked against that one project.
  The three were warned through their inboxes at about 07:03.
  Merge `945adbef05` makes the test destroy and look for only the machine it made,
  and the three were told at about 07:09.
  A round never runs `mvm --backend ovh destroy --all`,
  and the session's own look before it ends a turn only lists while a round can hold a machine.
  The Hetzner live test has the same shape and is unchanged.
- The owner chose the cheapest size that fits for `mvm` on OVHcloud
  (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
  "The size taken among those that fit,
  2026-11-28");
  the sizing round has the prices,
  the family rule and that decision in its inbox.
- The owner declined a new rule about waiting on a fault:
  "normal,
  never an excuse" already means working with the condition
  (`doc/philosophy/agents.md`,
  "what "normal here,
  never an excuse" asks for").
- Merged after their reports were read whole:
  the `mvm` sizes proposal's revision (`4217d02664`)
  and the crate split round 4 proposal's revision (`39d9ec0b51`).
  Each has a second gate read by Claude Sonnet running since about 07:13,
  writing to `~/temp/agent/second-gate-review-of-the-mvm-sizes-proposal-2026-11-28/keep/review.md`
  and `~/temp/agent/second-gate-review-of-the-crate-split-round-4-signatures-proposal-2026-11-28/keep/review.md`.
- Issues filed:
  6658 (a batch entry whose `sessionOf` is a path),
  6659 (the `mvm` unit case that depends on order)
  and 6660 (twenty commands and `mvm-mcp` that can run a build older than their source).
  Issue 6655 is closed.

#### Started and done between 07:15 and 07:18

Unapproved and non-final.

- Five more rounds ended and were merged after their reports were read whole:
  the `mpm-shadow` fix on its alpha.20 read
  (a notice a stream refuses no longer ends the command),
  step 22's two guest measurements (`b30ef786e0`),
  and the revisions of the hosted-runners (`60064b0024`),
  Dylint (`e63bf58c19`)
  and line-break (`dc42566e69`) proposals.
- `mpm-shadow` `0.2.7-alpha.21` is releasing (run 46143657292);
  its lock and its second pass follow.
- Eight readers on Claude Sonnet run:
  two second passes of the wrapper's `0.6.1-alpha.53`,
  and gate reads of the development-profile,
  sizes,
  crate split,
  hosted-runners,
  Dylint and line-break proposals.
  Their briefs are under `~/temp/agent/briefs-for-release-reads-written-2026-11-28/`
  and `~/temp/agent/briefs-for-gate-reads-written-2026-11-28/`,
  and each review goes to a scratch folder named for it.
- What waits for the owner from these rounds is in `doc/handover/questions-for-the-owner.md`,
  the section recorded this morning.
- Owed issues:
  the container-limit package's unit task is red on `main`
  because the OVHcloud backend's image file is missing from the container-start-sites ledger;
  and the account companion answered past its 100 ms deadline under load in one guest run,
  so that an add fell back to the ordinary Git route.

#### Started and done between 07:18 and 07:23

Unapproved and non-final.

- `mpm-shadow` `0.2.7-alpha.21` is published,
  locked (`c2f93a25dc`) and installed in the main checkout,
  whose launcher now starts it;
  the session's `git` link was restored after the install.
  Its second pass by Claude Sonnet is running and writes to
  `~/temp/agent/mpm-shadow-alpha-21-release-review-2026-11-28/keep/review.md`.
- Merge `3ce67273e1` puts the OVHcloud backend's image file into the container-start-sites ledger;
  the container-limit package's unit task had been red on `main` since that file named `docker` as an image label.
- Merge `3db7f34154` holds the forced arm's ending for a holder in a mount namespace no task is in:
  on the step 23 template's kernel the walk lists such a namespace,
  enters it and takes the copy out,
  and a kernel without the listing call answers the refusal instead.
  The owner's condition of 2026-11-26 was a measurement on a kernel of 6.19 or newer,
  which this is.
  The step 17 decision record's sentence on that refusal now holds only for a kernel without the listing call
  and needs a dated note in place;
  the measurement is in `doc/planning/cli-git-zfs-taskless-namespace-walk-measured-on-the-step-23-template.md`.
  The forced arm is still reached by no command.
- The sizing round ended in the middle of a sentence with no report;
  it was resumed from its own session with the decided order restated.
- Issue 6661 asks about the account companion answering past its 100 ms deadline under load.
- Nine readers on Claude Sonnet run:
  the eight named in the section before this one and the `mpm-shadow` second pass.
- OVHcloud at 07:22:08 by the clock:
  two machines active,
  both created by rounds that are running.

#### Started and done between 07:23 and 07:29

Unapproved and non-final.

- The development-profile proposal's second gate read came back not ready
  (three High,
  ten Medium,
  nine Low).
  Its first point is that the recommended form was never measured.
  The round `development-profile-proposal-revised-against-its-second-gate-read-with-the-recommended-form-measured`
  started at 07:27:49;
  unlike the first revision it may build the fewest arms that measure that form.
- Merge `871e0be314` holds the shutdown pass
  (`src/native/worktree_clone_shutdown_unmount_pass/`),
  built and proved in a guest and reached by no command:
  the mode `zfs-root shutdown-unmount` still refuses,
  as its brief directed.
  The pass withdraws this boot's readiness record first,
  unmounts only the clone mounts this boot verified,
  leaves a busy mount standing and names its holders,
  and changes no durable intent.
  Its picks the brief did not decide are in `doc/handover/questions-for-the-owner.md`.
  Note added 2026-12-04T19:17:14-05:00:
  that was 2026-11-28's state and not `main`'s;
  merge `efe6496e4f` makes the mode run the pass
  (`worktree_clone_mount_handler/shutdown_unmount_mode.rs:123`).

#### Started and done between 07:29 and 07:45

Unapproved and non-final.

- The owner's word,
  typed at about 07:30:
  all guest work runs on OVHcloud from 08:00,
  no matter what.
  It is quoted in `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
  "All guest work runs on OVHcloud,
  2026-11-28".
  A command that ends at 08:00 and a one-shot schedule are armed.
- Merge `feb999c67a`:
  `mvm --backend ovh destroy` returns when the project's listing has let the machine go.
  The billed test then passed whole on `main` at 07:32:22 and the project listed no machine.
- Merges `832b3e25c2` and `a2c34bc3f0` took the guest drivers' round ahead of its end:
  a driver takes its backend from `MVM_BACKEND`,
  and on a backend that mounts no share the shared steps make a plain `/mnt/shared` in the guest,
  so every arm script runs as it is.
  That round is still running,
  and the shared helpers and the recipe stay its to change.
- Merge `b7f9f7ed2c`:
  `mvm create` and `mvm run` take `--vcpus` and `--memory`,
  and on OVHcloud the cheapest size that fits is taken from a live price read.
  What the owner has not been shown yet is in `doc/handover/questions-for-the-owner.md`.
- Every live round that runs guest arms was told at 07:34 to stop using its local guest,
  and at 07:44 how to run its arms on OVHcloud:
  through its driver's own mise task with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-16` in front,
  a create only when the project lists fewer than six machines
  (that bound was replaced on 2026-11-29 by the provider's quota in each region,
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`),
  its own machine destroyed by name.
  The note as sent is in `~/temp/agent/all-guest-work-moves-to-ovhcloud-2026-11-28/keep/`,
  scratch that expires a day after its last change.
- No arm of a wrapper driver has run on OVHcloud yet;
  the recipe's create,
  prepare and one arm of the binding's own have.
- Issues 6662 (a create with a name already in use makes a second billed machine)
  and 6663 (the Hetzner backend's destroy returns on acceptance) are filed.
- Gate reads back,
  both not ready:
  the sizes proposal (three High,
  twelve Medium,
  five Low) and the development-profile proposal,
  whose second revision is running.
- The second pass on the wrapper's `0.6.1-alpha.53` behaviour found no High,
  two Medium and six Low.
  Its first Medium:
  a removal resumed after its clone is gone publishes its plan and destroys the origin snapshot
  before it reads a person's lock.
  A fix round is owed.
- Ended and not yet read:
  the two fix rounds on the `cargo-shadow` alpha.18 read and the two-forces design.

#### Started and done between 07:45 and 08:02

Unapproved and non-final.

- At the owner's 08:00 mark no guest ran on this machine and the project on OVHcloud listed two machines,
  each made by a round:
  `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
  "What stood at the mark".
  Every local guest had been destroyed by its own round;
  the guest unit's memory sampler was stopped at 07:53:01.
- Merge `9d23b5f6bc` took the guest drivers' round a third time ahead of its end:
  a driver's guest gets the release the recipe prepares,
  where a driver's create named no image and the guest booted the catalogue's default.
  The live guest rounds were told to merge `main` again.
- Merge `b7f9f7ed2c` has a defect a real run showed,
  issue 6664:
  the one-shot `run` on a cloud backend drops `--vcpus` and `--memory`.
  The round `mvm-cli-run-hands-the-asked-vcpus-and-memory-to-its-create-on-every-backend` is fixing it,
  and its one billed run settles whether the catalogue's memory number is GB or GiB.
- Merge `7c4962988d`:
  the ZFS removal reads force.
  Two forces delete a person's lock,
  go past a plan that cannot be read and destroy a clone the wrapper cannot prove;
  one force passes the plan and a clone at the staging folder;
  without force those two states now refuse.
  By that round's reading of the source,
  held by a control on the value layer
  and never run against the released binary or a real pool,
  it also closes a defect the released `0.6.1-alpha.53` carries:
  nothing read the files at a bound slot,
  so a slot whose worktree held modified or untracked files had its clone destroyed with no force.
  Its picks are in `doc/handover/questions-for-the-owner.md`.
- Merge `ce0d52a686`:
  the checkout's private propagation step,
  built and reached by no command,
  proved in a guest before the switch;
  its trigger measurement saw ten of ten replacements once each and no loop.
  Note added 2026-12-04T19:17:14-05:00:
  the step is reached now:
  merge `0902097df3` makes `boot-reconcile` and the default sweep call it at their head
  (`worktree_clone_mount_handler/propagation_step_before_a_sweep.rs`),
  so only the sentence above is that day's state.
- Merge `0d03853329`:
  the two-forces design,
  with a gate read by Claude Sonnet running.
- Merge `b1529e79e1`:
  the `cargo-shadow` round on the alpha.18 read's two Medium findings.
  The round on its six Low findings conflicts with it in four files;
  the round `cargo-shadow-the-two-alpha-18-fix-branches-joined-with-both-rounds-controls-green` joins them.
- One whole gate was started on `main` at `ce0d52a686`;
  the wrapper's next alpha follows its reading.
- Gate reads back since 07:29,
  each not ready:
  the sizes,
  hosted-runners,
  Dylint,
  crate split and line-break proposals.
  A revision round runs for each,
  and for the development-profile proposal.
- The fix round for the alpha.53 behaviour read runs:
  `wrapper-alpha-53-read-a-resumed-removal-reads-a-persons-lock-before-it-writes-and-a-finished-removal-is-cleaned-up-after`.
- Issues filed:
  6664,
  and one for a control that fails only in the threaded run of its module
  (`a_wrapper_whose_git_cannot_start_ends_with_status_two_and_its_words`).

#### Started and done between 08:02 and 08:16

Unapproved and non-final.

- Merge `034df18341` holds the whole of the guest drivers' round,
  which has ended.
  A wrapper driver's arm ran on OVHcloud:
  two of the doctor driver's three guest tests passed there,
  and the third failed on a difference `main` itself carries.
  The times and the two things that do not run there are in
  `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
  "The first arm of a wrapper driver on OVHcloud".
- Merge `5cdc551979` joins the two `cargo-shadow` rounds on the alpha.18 read,
  with no control's assertion changed.
  The release of `0.1.5-alpha.19` is dispatched (run 46148606612) and followed;
  its lock and its second pass follow.
- The second pass on `mpm-shadow` `0.2.7-alpha.21` came back with no High,
  one Medium and eight Low.
  The Medium:
  a report that cannot be written still ends an install between its plan and its sync.
  The round `mpm-shadow-alpha-21-read-a-report-that-cannot-be-written-ends-no-install-between-its-plan-and-its-sync`
  answers it.
- The `mvm` package's unit task and the wrapper package's TypeScript unit task both passed on `main`
  after the three merges taken ahead of the guest drivers' round.
- Every line this morning's OVHcloud merges added was scanned for addresses,
  identifiers,
  machine names made by a run and key values,
  and held none.
- The sizes revision round was told to quote nothing from the session's probe log,
  and the fix round on the alpha.53 read to merge `main` first.

#### Started and done between 08:16 and 08:24

Unapproved and non-final.

- `cargo-shadow` `0.1.5-alpha.19` is published and locked (merge `5391c22a3c`),
  and its second pass by Claude Sonnet runs.
- Merge `95f65ed945` closes issue 6664:
  the one-shot `run` hands the asked numbers to its create on every backend.
  Its billed run read a guest's own memory total,
  recorded in `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
  "What a size's memory number comes to inside the guest".
- Four proposal revisions are merged,
  each report read whole:
  the development profile (`e74da32adf`),
  the hosted runners (`59710d26b0`),
  the line-break proposal (`4715cc382e`) and the sizes proposal (`60dc28feff`).
  A gate read by Claude Sonnet runs on each;
  the line-break one is narrowed to the four High findings of the read before it.
- Issue 6666:
  the built price read on OVHcloud prices the instance row
  and leaves the public IPv4 and local storage out.
- Corrective comments are posted on three pushed commits whose messages their rounds reported as inaccurate
  (`934451eba0`,
  `4484c1e095`,
  `3316dea634`).
- Ended and not yet read:
  the Dylint proposal's third revision and the crate split proposal's second.

#### Started and done between 08:24 and 08:38

Unapproved and non-final.

- The wrapper's `0.6.1-alpha.54` is published (release commit `b35e62237f`),
  after one whole gate on `main` at `ce0d52a686` passed;
  the gate is recorded in `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`.
  It is unpacked under `.cache/wrapper-release-0.6.1-alpha.54/`,
  and neither locked nor installed.
  Two second passes by Claude Sonnet read it:
  one on the removal that reads force and the forced arm,
  one on the merges that claim to change nothing a person can reach.
- The crate split proposal's second revision (`59b7e274be`) and the Dylint proposal's third (`88980bc4bb`) are merged,
  each report read whole.
  The crate split has a third gate read running;
  the Dylint proposal has a read narrowed to the three High findings of the read before it,
  its new measurements and its first screen.
- The two-forces design's gate read came back not ready,
  with six High findings:
  no table of holder classes against one force and two,
  the unit route silent on whose identity the root handler checks,
  what is built misdescribed,
  the waits' values carried over as round numbers,
  refusals that survive two forces not put to the owner,
  and no first screen.
  The round `zfs-two-forces-design-revised-against-its-gate-read-with-one-table-of-holders-and-the-settling-runs-made`
  revises it and may make the settling runs on OVHcloud.
- Issue 6667:
  a lint run whose Dylint driver check cannot be made checks a package,
  gets no report from the compiler,
  prints no record and exits `0`.
  The round `monochromatic-lint-a-package-the-closure-rule-did-not-check-never-ends-as-clean` first finds the cause.
- Two more linter rounds answer the eight Low points of the read of `0.5.2-alpha.25`:
  `monochromatic-lint-alpha-25-read-a-spaced-folder-is-listed-once-and-each-unseen-character-gets-its-own-advice`
  and `monochromatic-lint-alpha-25-read-a-star-that-closes-nothing-declines-no-join-and-the-limit-says-what-it-bounds`.
- The round `zfs-removal-that-reads-force-guest-arms-against-a-real-pool` runs,
  on an OVHcloud guest,
  what the round that built force on a removal could not show without a pool.
- Issue 6665:
  `a_wrapper_whose_git_cannot_start_ends_with_status_two_and_its_words` fails only in a threaded run.
- A reader left a stray file,
  `/tmp/null`,
  holding a list of commit hashes.
  It stays:
  the deletion guard refuses a path with a segment named `null`,
  and a reboot clears that folder.

#### Started and done between 08:38 and 08:54

Unapproved and non-final.

- **No removal of a ZFS worktree clone finishes on a real pool**,
  in `0.6.1-alpha.53`,
  `0.6.1-alpha.54` and on `main`:
  issue 6669.
  It stops before its first destroy,
  so nothing is lost.
  Two causes,
  both read on `main`:
  the removal's command path hands `now_iso()` to the origin cleanup record,
  whose reader takes only whole seconds with an offset;
  and no release code calls `create_the_staging_folder`.
  The slot-state guest arm's round found it in a local guest and an OVHcloud one (merge `5536339cae`).
  The round `zfs-removal-of-a-real-clone-finishes-its-moment-is-accepted-and-its-staging-folder-is-made` fixes both
  and runs that arm green on OVHcloud.
  Six running guest rounds were told through their inboxes.
  The next wrapper release waits for that merge and says so in its note.
- The fix round on the read of `0.6.1-alpha.53` is merged (`559e163abc`):
  a removal resumed from a plan whose clone is gone reads a person's lock before any write.
- A corrective comment stands on the release commit `b35e62237f`:
  its note said two forces pass every refusal,
  and four refusals are not loosened.
- An OVHcloud size listed with 4 holds 4000 MiB,
  measured by a second billed run and recorded in
  `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`.
  A floor typed in GiB and compared number to number is met by a size 2.3 percent smaller,
  which makes the sizes proposal's sixth decision a choice for the owner.
- The round that built the wrapper's test binaries outside the guest is merged (`708f41d524`):
  the lock driver's arm passed from pushed binaries on a rented machine listed with 4.
  A gate read by Claude Sonnet reads its section before its three questions are put.
- Issue 6668:
  a build of `package/mvm/cli` removes the file the `mvm` shim runs before writing it again,
  and `test:unit` there depends on the build.
  Until its round (`mvm-cli-a-build-never-leaves-the-file-the-mvm-shim-runs-absent`) merges,
  neither task runs in the main checkout while a guest round runs.
- The line-break proposal's narrow read and the hosted-runners proposal's third read each came back with two High findings,
  text only.
  Each has a last text revision running,
  after which its questions are put with no further whole read.
- The stop rule for the reads still out,
  taken from the advisor:
  when a read lands,
  the one question is whether a High would change which option the owner picks;
  if not,
  the questions are put with that High stated in the question's own text.
- The two-forces gate review is read whole,
  and its revision round was told three things from it:
  write the six text changes before any run,
  name the stack of every reading,
  and examine a wrapper that detaches itself before it ends its own ancestors.

#### Started and done between 08:54 and 16:26

- The question put at about 09:06 stood open until 15:57:47.
  No round was read or merged in that time,
  and all twenty rounds then running ended idle with a report.
- The owner's two answers,
  recorded in `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`:
  the old NVMe's data moves as "Live files only",
  and a typed memory number on a cloud is "Provider's label,
  printed truly".
- The owner typed at about 16:02:
  "For OVH,
  \"flexible instance\" should always be checked."
  `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
  "Every OVHcloud machine is a flexible instance,
  2026-11-28",
  holds the sentence,
  the project's size list read after it,
  what that list corrects in the earlier text,
  and the owner's three answers of 16:34 on what the sentence left open:
  a size with no flexible twin is taken as it is,
  a size a person names is kept as named,
  and guest rounds name `b3-8-flex`.
  The round `mvm-cli-every-ovhcloud-machine-is-a-flexible-instance-and-a-creates-line-says-what-the-size-holds` builds it,
  with the memory answer.
- Merged,
  each after its report was read whole:
  the fix for issue 6669 (`13a2ea4b95`),
  the forced-removal guest arms (`716581c690`),
  the shared-core timing page (`e2e7f72a42`),
  the `mvm` shim fix for issue 6668 (`d3aafdf586`),
  the whole-hour price for issue 6666 (`e2c95d5529`),
  the family rule on a create without numbers for issue 6670 (`5a8ef429e1`),
  the sizes proposal's last revision (`88f152d8a9`),
  step 21's guest arms (`75ef5f7304`),
  the slot whose folder is gone (`d8975442fe`),
  the grammar commands' guest arms (`22ed9fbee4`),
  the guards and sentences of the alpha.53 reads (`2fb474e414`),
  the two-forces design's revision (`0d8230bed6`),
  the linter's spaced-folder round (`9b775dd36c`),
  the linter's fix for issue 6667 (`b7520ed980`),
  the `mpm-shadow` alpha.21 read's fixes (`255dfc9997`),
  and the last revisions of the line-break (`288f750187`),
  hosted-runners (`774f189ba4`) and development-profile (`e72dea4ac8`) proposals.
  The Dylint proposal's last revision merges before the linter's release is dispatched again.
- Three branches no longer merged cleanly once the fix for issue 6669 was on `main`.
  Two met `main` only in `package/git-policy/cli/doc/release-pass-findings-2026-11-27.md`,
  where each side had added a section,
  and both sections were kept.
  The grammar commands' branch met it in one call that had gained an argument;
  its merge of `main` compiled with both feature sets before it was pushed.
- The removal-switch round's branch carries its own shape of the same three fixes.
  Its session was resumed at 16:15 to merge `main` again,
  keep `main`'s shape,
  and run its arm once more on OVHcloud.
- What the forced-removal arms showed in a guest,
  on a tree where the two causes of issue 6669 stood as plants:
  the refusals,
  a person's lock,
  and a modified or untracked file behave as the records say;
  five things do not,
  filed as issues 6671 to 6675.
  No arm has run on the merged tree.
- `main` compiled with both feature sets and its source guard module passed at `9b775dd36c`.
  One whole gate ran on `288f750187` from 16:23:21 to 16:46:54 and ended red on one test of 12,738:
  `discard::a_finding_carries_its_hint_beside_an_unchanged_message`,
  which asserted the opening words of a hint that the guards-and-sentences round had reworded on purpose.
  Its log is `~/temp/agent/gate/gpc-gate-wrapper-next-alpha-on-288f750187-20261128T162321-0500.log`.
  The control now holds the hint as its own field and the command it names,
  and passed on that tree.
  The wrapper's 0.6.1-alpha.55 was dispatched at 16:59:34 from `main` after that fix (`8315d6d616`)
  and the round that gathers the machine's route facts for `doctor` (`418a5f0dc2`) had merged.
  Only a compile check with both feature sets and four test modules ran on that tree first,
  so one whole gate on the release's commit is owed for the batch since `288f750187`.
  Its note claims what a guest showed,
  an unforced removal of a proved clone finishing on a real pool,
  and says the forced paths still fail.
- The linter's 0.5.2-alpha.26 was dispatched at 16:22:19 and refused its own version commit:
  the line-break proposal's merge had changed two files under the linter's crate folder while the release ran.
  Dispatched again after the Dylint proposal's merge,
  it was published at 16:36.
  `mpm-shadow`'s 0.2.7-alpha.22 was published at 16:44,
  after a first try that this session's own script refused for a note three characters over the limit.
  Neither is locked or installed yet,
  and neither has had its second pass.
- Guest rounds name `b3-8-flex` from now,
  by the owner's answer in the same section of the OVHcloud record.
  The round building the flexible-instance rule was handed the three answers through its inbox at 16:35:28,
  since its brief had told it to change a named size to its twin.

#### Started and done between 16:26 and 17:26

Written 2026-11-28T17:25:41-05:00.
The owner's answers of this hour are in
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
each with its option's text.

- The wrapper's `0.6.1-alpha.55` was published at 17:09:54 (release commit `4c12613fd1`).
  The gate before it was red on one stale control,
  and the release also carries a round no whole gate had run;
  both are in `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`.
  One whole gate on `main` at `3860e76bff` started at 17:10:36
  (`gpc-gate-wrapper-next-alpha-on-3860e76bff-20261128T171036-0500`),
  and its result is not read yet.
- Merged:
  the round that moved nineteen rounds' open picks into the questions file (`a9b733791f`),
  the corrected control (`8315d6d616`),
  and the round that gathers the machine's route facts for `doctor` (`418a5f0dc2`).
- The owner answered three batches.
  Two forces:
  the removal detaches before it ends its own session,
  a system unit's process is ended too,
  three guards stay.
  The cleanup service waits for the fix of issue 6676.
  The hold of 2026-11-04 on the semantic line break findings is lifted.
- The daily toolchain update had been off since the move to the new drive on 2026-11-16,
  and nobody had noticed.
  The owner asked what happened to always latest,
  then chose to turn it on with everything.
  The timer was enabled at 17:18:42 and the first run started then;
  it checks every package before it moves anything,
  and a command of this session waits for its end.
- That update rewrites the link every session runs as `git` to the toolchain's launcher,
  which the AppArmor rules did not name.
  The session had left that out of its question and corrected it with the owner,
  who chose that the rules follow the launcher.
  The lines were added and loaded at 17:24,
  with `gh` shown failing before and working after
  (`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
  "The wrapper link a toolchain install repoints").
  So the update owns the wrapper's lock row and the link from now on:
  this session no longer puts the link back,
  and the passages of this handover that say it does are history.
- A round's commit reached `main` with no merge.
  The round that makes the hosted-runner trial made its trial branch from `origin/main`,
  the branch took `main` as its upstream,
  and the wrapper's push after a commit goes to a branch's upstream.
  The workflow file was removed from `main`,
  the rules every Pi brief carries say how a second branch is made,
  and the wrapper's side is issue 6677.
- Issue 6676:
  the cleanup tool reads a rule head of a dependency file,
  colon included,
  as a source,
  so a tree copied from another always looks abandoned.
  A dry run would have removed 244 trees on that reason.

#### Started and done between 17:26 and 17:40

Written 2026-11-28T17:35:49-05:00.

- The whole gate on `main` at `3860e76bff` passed,
  12,787 of 12,787,
  and is recorded in the gate's troubleshooting file.
  It is the gate that was owed for the wrapper's `0.6.1-alpha.55`.
- The owner said which kinds of line break stay unreported:
  before a parenthesis and before one of 31 listed conjunctions.
  A break before a code span or a link,
  and one after a closing bracket,
  are reported.
- Merged,
  both planning files only:
  the two-forces design with the owner's answers in it (`6261c506ed`)
  and the crate split's round 4 proposal after its last revision (`2a3834a849`).
- Taken without asking,
  each at its document's recommendation and each with the owner's veto open
  (the decision record of 2026-11-28,
  "Picks the session took without asking,
  with the veto open"):
  the seven questions of the crate split's round 4,
  and the five states the two-forces answers left open.
- Merged at 17:41,
  each after its report was read whole and its added lines were scanned:
  the wrapper's development profile in form D (`61a964fc70`),
  the round that ran the removal's arm green on OVHcloud on the merged tree (`64e61470c2`),
  and the fix for issue 6675 (`2d854eda0c`).
  The session had first held them until the daily update's run ended,
  so that its package checks before and after would read one tree.
  That hold named no failure on record and would have lasted hours,
  and at 17:41 the update had not yet run its check of the wrapper's crate,
  so merging then kept that crate's two checks on one tree anyway.
  A later code merge during the run can show as a break the update did not make:
  each issue the run opens is read against what merged while it ran.
  Corrected 2026-11-28T17:42:49-05:00.
- Four rounds are briefed and wait for the same update to be past its install:
  the line-break proposal taking the answers,
  the build of the new class of line-break findings,
  the build of the crate split's round 4,
  and the forced act's three waits.
  A command of this session starts them.
  The wait prevents a failure on record:
  an install started during a worktree copy left two worktrees that could never finish on 2026-11-21 (issue 6339).
- Four Claude Sonnet readers started at about 17:33,
  each a same-vendor second pass:
  two on the wrapper's `0.6.1-alpha.55`,
  one on the linter's `0.5.2-alpha.26`,
  one on `mpm-shadow`'s `0.2.7-alpha.22`.
  Their reviews land under `~/temp/agent/`,
  in folders named for the release and the read.
- Issues filed from rounds' reports before those expire:
  6678 (a finished removal leaves its staging folder),
  6679 (plan step 15's guest arm is red on `main`),
  6680 (the add route declined one add and said nothing),
  6681 (an offline pnpm install of a registry dependency fails in a ZFS clone).
- The daily update's first pass over the tree found about thirty packages whose `lint:types` fails before anything moved,
  most with `TS2305` on a test that reads the package's built output:
  the main checkout's builds are stale.
  A package red before and after is not reported as broken by the update,
  so a break in any of them would not be seen.
  The whole list is read when the run ends,
  and it is not yet an issue.

#### Started and done between 17:40 and 17:50

Written 2026-11-28T17:47:15-05:00.

- `main` at `2d854eda0c`,
  after the three wrapper merges of 17:41,
  compiled with both feature sets,
  and the modules those merges changed passed with the source guard (329 tests).
- The round that counted the line-break queue ended and merged (`358e1eaac5`).
  The rule reports 34,365 findings in 274 files,
  a fifth of the count of 2026-11-07.
  The fixer,
  run on copies,
  leaves one file with findings and changes no rendered text.
  Its record is `doc/planning/repository-linter-stays-at-zero.md`,
  "The count on 2026-11-28,
  and what clears it".
- The batch that waits for the daily update's install now holds twelve rounds:
  the line-break proposal taking the answers,
  the build of the new class,
  seven rounds that clear the queue folder by folder and change form only,
  the crate split's round 4,
  the forced act's three waits,
  and one on the fifteen findings of the two alpha.54 reads,
  which had sat unrouted in scratch.
- The fixer round was told of one more shape:
  in a plain paragraph the fixer keeps the space that followed a break at the start of the next line.
  It renders the same,
  and `AGENTS.md` already holds 1,242 such lines,
  so the clearing rounds do not wait for it.

#### Started and done between 17:50 and 18:30

Written 2026-11-28T18:27:27-05:00.

- Four same-vendor second passes reported and were read whole:
  the wrapper's `0.6.1-alpha.55` twice (what a person meets;
  the merges that claim no change),
  the linter's `0.5.2-alpha.26`,
  and `mpm-shadow`'s `0.2.7-alpha.22`.
  None holds a High.
  Their findings went into three rounds,
  each counting a defect once where two reads saw it:
  `wrapper-alpha-54-and-55-reads-each-finding-is-fixed-shown-fixed-or-handed-to-the-round-that-owns-it`,
  `monochromatic-lint-alpha-26-read-a-rustup-that-failed-is-not-a-toolchain-that-is-missing-and-the-probe-installs-nothing`,
  and `mpm-shadow-alpha-22-read-a-stuck-stream-costs-one-wait-and-a-report-nobody-received-is-said-and-ends-non-zero`.
  The reviews are in scratch and expire;
  each brief tells its round to restate what it relies on.
- One pick was recorded with the veto open:
  an unforced removal of an unmounted clone refuses where no run of the removal read it while it was mounted.
  A comment on the wrapper's release commit `4c12613fd1` corrects what its note overclaimed.
- The daily update's first run failed at 18:02:23,
  after its repository group had landed `80bb7b1403`
  (26 tools installed,
  the Rust nightly moved to the day's).
  The cause,
  what was restored and what the owner answered are in
  `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
  under the machine-wide toolchain plan.
  The run's whole journal is kept in scratch and expires.
  Its checks before the update counted 224 passed,
  41 failed and one timed out,
  of 266.
- The machine-wide plan and lock were restored at 18:12:04.
  AppArmor lines for the machine-wide launcher of the wrapper were added at 18:20:59.
  The update and install run in the user unit `machine-wide-toolchain-first-converge-2026-11-28`,
  whose log is in the scratch folder `machine-wide-toolchain-plan-restored-from-the-old-drive-copy-2026-11-28`.
  Owed after it ends:
  the proof of `gh` and a throwaway repository through `~/.local/bin/git`,
  the kernel log,
  the fish file that appends the tools' folder to the end of `PATH`,
  and the AppArmor record.
- Merged,
  each after its report was read whole:
  `5604683bac` (the daily update says when its timer is off or its lock is stale),
  `bb6c66e5a9` (the line-break findings cleared in `doc/decision`),
  `035f83bbfd` (the `cargo-shadow` alpha.19 read's findings),
  `af6127f1bc` (the record of `systemd-run` expanding its command).
- Landed as one commit and not as a merge,
  `cdcee49472`:
  the last revision of the section on building test binaries outside the guest.
  Three lines of its evidence files held the names of two other rented machines and a service manager invocation
  identifier;
  they are masked,
  and no commit of that branch is an ancestor of `main`.
- Two batches started once the daily update's install was past:
  twelve rounds at 18:02:47 and three at 18:10:53.
- A correction to the list this file held at 17:25:
  the rounds on the `cargo-shadow` alpha.19 read and on `systemd-run` had ended at 17:29 and 17:28,
  and were read only at 18:22.
  The waiter for "the next round to end" looks for a summary newer than its own start,
  so it does not see a round that ended before it was started.
  Listing every summary by its time,
  against the rounds already read,
  does.

Owed from this window,
beside what the tasks hold:

- a round that makes the daily update's sentence also read the service's last result;
- a round that passes `--expand-environment=no` at the ten places that hand `systemd-run` a command and build no dollar
  today (the record's "Where the repository is exposed");
- the questions of the section on building outside the guest,
  for the owner;
- `cargo-shadow`'s next alpha once the round on issue 6676 has merged too;
- the build of `package/claude-code-plugin/session-start-housekeeping` in the main checkout,
  so the installed hook runs the merged bundle.

#### Started and done between 18:30 and 18:55

Written 2026-11-28T18:50:08-05:00.

- The machine-wide toolchain is restored,
  with what was done under each of the owner's answers in
  `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`:
  62 tools in sync after the owner's "Remove `below`.",
  the account's `git` link made and proved,
  the tools' folder last on `PATH` in fish.
  Open from it:
  `copilot` and `yt-dlp` now stand ahead of the system's programs of those names,
  which the owner has not been asked about.
- AppArmor:
  three appends to the `git` and `gh` profiles' local files,
  recorded in `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`.
  The session's two earlier readings for denials used the kernel log and proved nothing;
  the record and `AGENTS.md` rule `AAQ` say where a denial is.
- Issue 6682 was filed and a round started on it:
  a build that failed left a folder a later install and `list` took for an installed tool.
- `cargo-shadow` `0.1.5-alpha.20` is published
  (the alpha.19 read's fixes,
  merged as `035f83bbfd`,
  and the fix for issue 6676,
  merged as `43456971c7`).
  The repository lock was moved to it by name and it was installed,
  ahead of the daily update.
  Owed:
  one dry run of the released program,
  set beside the lean round's figures
  (the released alpha.19 would remove 324 trees,
  the fixed tree 84),
  and then the cleanup service is switched on.
- Merged,
  each after its report was read whole:
  `949bc9d7c9` (issue 6674:
  the release's rule stands,
  the guest fixture and one arm were wrong),
  `72f6fb08b5` (the line-break proposal takes the answers),
  `c7f2eda61b` (the fixer's round),
  `e151e12464` (the forced act's three waits),
  `6ab3fe6976` (the hosted-runner trial's record),
  and the seven line-break clearing merges listed in
  `doc/planning/repository-linter-stays-at-zero.md`,
  "What the rounds of 2026-11-28 cleared".
- Three files of the packages' Markdown round stood modified and uncommitted in the main checkout since 2026-11-10 and
  2026-11-27.
  Each was byte for byte what the round's branch holds,
  so they were committed as they stood (`91f2cc2300`) and the branch merged over them.
  `doc/troubleshooting/bash-c-started-by-node-reads-bashrc.md` still stands modified there;
  an open branch holds that file.
- `main` at `106838562e` compiles with both feature sets and passes its format check;
  the modules the evening's wrapper merges changed were run,
  and their result is in the task list's entry on the forced-removal findings.
- `AGENTS.md` gained two rules,
  `RNX` and `AAQ`,
  both picks with the veto open (`75cdd3e9b9`).
- Three more rounds started at 18:39:49:
  on issue 6682,
  on the daily update's sentence reading the service's last result,
  and on every place that hands `systemd-run` a command.
- A Claude Sonnet gate read of the revised section on building test binaries outside the guest was started;
  the section's questions go to the owner after it is read.

Found and not yet filed or routed:

- `package/git-policy/cli.fuzz` does not compile on `main`:
  two initialisers lack a field the wrapper has since added.
- On a hosted runner one wrapper test ends at the wrapper's own 120-second bound in both runs that ran the suite,
  and another raced Git's maintenance lock once.
- The driver left a finished round's worktree in place because a record of its own could not be written
  (`File exists`).
- `package/linter/monochromatic-lint-closure` does not build under the day's nightly;
  the owner's "Wait for Dylint" covers it,
  and the Dylint proposal's answers are still to be taken.
- The two-forces design says step 22 measured no stop of a unit;
  its record holds one,
  of a transient unit.

#### Started and done between 18:55 and 19:15

Written 2026-11-28T19:14:52-05:00.

- The owner answered three questions at about 19:00,
  recorded in the decision record's "Three answers on what the restore left":
  the account's `git` link stays,
  `below` stays removed,
  and `copilot` and `yt-dlp` left the machine-wide plan.
  All three are carried out;
  the machine-wide toolchain reads 60 tools in sync.
- Merged,
  each after its report was read whole:
  `c1b0dcce71` (issue 6673,
  closed:
  the mount handler finishes an unmount of a clone standing on its staging folder;
  its added lines were scanned first,
  as a round that rented a machine),
  `7109e17dca` (the mpm-shadow alpha.22 read's findings),
  `019122316f` (the linter alpha.26 read's findings).
- The linter's release `0.5.2-alpha.27` was dispatched;
  a background command follows it.
  While it runs,
  nothing that touches the linter's folder merges.
- `cargo-shadow` `0.1.5-alpha.20`,
  dry run over the build trees with a twenty-minute bound:
  reading the recorded workspace of 16,646 trees took 644 s,
  1,382 trees were judged,
  37 would be removed (21.15 GiB),
  every one on a prerequisite that is absent,
  none on a lead that ends in a colon.
  That is the kind of removal the fix promised.
  Two things hold the service off still,
  both started:
  a dry run in the unit's own mode,
  which removes more kinds than trees,
  and a Claude Sonnet second-pass read of the release.
  The recorded failure this precaution is for:
  the release before it would have removed 324 trees on a misread lead,
  and a read found it.
- The gate read of the section on building test binaries outside the guest was read whole:
  three High,
  twelve Medium,
  twelve Low.
  Its first High is that the section counts this machine's memory as a gain where it is the cost,
  now that guests are rented.
  A revision round started at 19:05:42 with two measurements;
  no whole read follows it,
  and the questions go to the owner after it merges.
- Issues filed and rounds started:
  6683 (the wrapper's fuzz sidecar does not compile),
  6684 and 6685 (the hosted runner's two test failures),
  6686 (a finished worktree left in place),
  each with a round since 18:52:35;
  6687 (a tool whose row left the plan stays installed),
  with a round since 19:13:41;
  6688 (a plan row cannot state a build's environment),
  with no round,
  because the owner keeps `below` removed.
- Sixteen branches merged that evening were deleted from origin,
  each after it was shown to be an ancestor of `main`,
  and the branch that had been landed as one commit with three lines masked was deleted too.
- AppArmor,
  recorded in the AppArmor record's batch of 19:08:13:
  `lsb_release` may start the search shadow,
  and the crash handler may read a crashed program under the home;
  both proved.

##### The build-folder cleanup now deletes by age, by the owner's answer

Corrected 2026-11-28T19:16:37-05:00.
An earlier text of this passage told a reader to take a rule back;
the owner has since decided the other way,
so nothing here is to be reverted.

The same batch let `systemd-tmpfiles` lock the folders of `~/.cargo/build`.
That lock was all that kept the 24-hour rule in `~/.config/user-tmpfiles.d/cargo-build.conf` from working,
and on that dataset (`atime=off`) the rule deletes every build file not rewritten in a day,
in use or not.
Asked,
with removing the rule recommended,
the owner chose "Allow the lock" at about 2026-11-28T19:15-05:00.
The rule stands in `/etc/apparmor.d/local/systemd-tmpfiles`,
and the unit that would have restored the file was stopped before it did.
The account's cleanup runs next at 2026-11-29T18:31:45-05:00,
and from then a worktree whose build is older than a day compiles from cold.
Two cleanups will then delete in that tree by different rules,
this one by age and `cargo-shadow lean` by what a tree was built from.
Owed:
the count of what the first run removes
(a dry run was still walking the tree at 19:17),
and a line in every guest or build brief that a cold build after a day is expected and is no defect.

#### Started and done between 19:15 and 19:25

Written 2026-11-28T19:22:56-05:00.

- Merged,
  each after its report was read whole:
  `ebe5ed0e20` (the daily update's status sentence names a failed last run),
  `965a19567f` (a machine with no machine-global lock and a group that throws do not end the daily update),
  `51fb938ef0` (every size mvm picks on OVHcloud is made as its flexible instance;
  its added lines were scanned first),
  `75f2a0e009` (the wrapper's alpha.54 and alpha.55 reads,
  33 defects,
  each fixed,
  shown fixed or handed to the round that owns it).
- The linter's `0.5.2-alpha.27` is published;
  the repository lock was moved to it by name and it is installed (`b0f6956dcd`).
  A Claude Sonnet second-pass read of it runs.
- The session-start hook's bundle was rebuilt in the main checkout,
  and `mise run toolchain:update:daily:status` there prints the failed run of 18:02:22 with its journal command.
  The daily update runs next between 00:00 and 02:00 on 2026-11-29
  (the timer adds a random delay of up to two hours and rolls it again whenever it re-arms,
  so `systemctl --user list-timers toolchain-daily-update.timer` is read and no minute is recorded),
  on the plan-present path again,
  since the machine-wide plan was restored.
- What the reads round handed on was posted:
  comments on issues 6671 and 6672
  (and the round on those two was told),
  and three issues with a round each since 19:21:21:
  6689 (the cleanliness refusal calls every unclean shape modified or untracked),
  6690 (one force waives the bookmark rule;
  the session's pick,
  veto open,
  is that one force refuses and two pass),
  6691 (two forces skip two of the four proof checks the owner kept).
- A proposal a round wrote and nobody has built:
  `doc/planning/toolchain-always-latest.md`,
  "An unfinished run's baseline (proposal,
  not built)".
  The run of 2026-11-28 moved the toolchain and ended before its second pass,
  so tonight's baseline already holds the moved toolchain,
  and what the move broke is red in every later baseline with no issue opened.
- The seven branches merged since 19:03 were deleted from origin,
  each after it was shown to be an ancestor of `main`.
- AppArmor:
  the `git` profile's `ssh` subprofile may send and receive `SIGHUP` among its own kind (19:22:10).

#### Started and done between 19:25 and 19:30, and what is owed at the next wake

Written 2026-11-28T19:28:41-05:00.

- Merged after its report was read whole:
  `7330e36f03` (every place that hands `systemd-run` a command turns its expansion off).
  The Pi driver's launchers carry the switch,
  and the first batch started through them came up.
- A round measures what cargo does with a build folder the 24-hour rule has partly emptied,
  and with one emptied while a build runs
  (`measure-what-cargo-does-with-a-build-folder-a-cleanup-by-age-has-partly-emptied-and-one-emptied-mid-build`,
  since 19:27:54).
  The owner was told the cost is cold builds and not broken trees;
  that was read from how cargo works and not measured.
  If an arm ends in a build that fails,
  the owner is asked again before 2026-11-29T18:31:45-05:00.
- The round on issue 6691 was told the bound from the other side:
  two forces still remove a clone the wrapper cannot prove,
  so its fix refuses an inherited snapshot and an origin-side hit and nothing else;
  if the two readings cannot be made once the proof has failed,
  it builds nothing and returns the question.
- The reader of `cargo-shadow` `0.1.5-alpha.20` was asked how `lean` judges a tree the 24-hour rule has partly
  emptied.

Owed at the next wake,
in this order:

- Read `df` for the home.
  It read 1493 GiB free at this writing and 1,518 GiB at 19:10,
  with rounds building and nothing cleaning yet.
- List every round's `summary.json` by time against the rounds already read,
  and read each ended round's report whole before its merge.
- The section on building test binaries outside the guest has drawn High findings on each of its three reads.
  When its revision round ends:
  merge it,
  then one Claude Sonnet read of that round's diff and of the three High findings only.
  If a High still stands,
  the trade goes to the owner as it is,
  with the measured figures,
  and the section is not revised again.
- The cleanup service:
  the dry run in the unit's own mode must show a verdict for each kind the unit removes;
  a kind with none is run alone.
  Then the release's read,
  then the enable.

A rule the session settled for its scans of a branch's added lines:
a systemd invocation identifier is the random name of one run of one unit on this machine and is not masked;
a machine identifier,
a provider's identifier,
an address and a key are.
One such identifier is in a test fixture on `main` since `ebe5ed0e20`,
and two evidence files of the guest-memory proposal are being masked by a round that was briefed before this rule;
both are harmless.

#### Started and done between 19:30 and 20:00

Written 2026-11-28T20:01:07-05:00.

- Merged,
  each after its report was read whole:
  `bb71439fa6` (issue 6682,
  closed:
  a build from a Git source that failed leaves nothing a later run takes for an installed tool),
  `e3f475541a` (issue 6686,
  closed:
  a kept worktree's notice is not overwritten blindly),
  `09262944ec` (the class of a line break at no semantic boundary),
  `d41573306b` (issue 6684,
  closed:
  the objects question asks for presence first),
  `e4e50ebf86` (issue 6685,
  closed:
  a fixture repository is copied one way).
- Released and installed:
  `mpm-shadow` `0.2.7-alpha.23` and `monochromatic-lint` `0.5.2-alpha.28` (lock commit `cf1c9a062f`).
  The class of a line break at no boundary is on at `warn` (`1ac93e0b0f`);
  `doc/planning/repository-linter-stays-at-zero.md` says what held its configuration back for twenty minutes.
- The cleanup service ran from 20:00:09 to 20:04:50 and is off again,
  stopped before it read any build tree.
  The decision record's last section says what it removed and why switching it on was wrong.
  Owed:
  the owner's answer on when it goes on.
- Second-pass reads read whole:
  `cargo-shadow` `0.1.5-alpha.20` (no High,
  seven Medium,
  thirteen Low) and `monochromatic-lint` `0.5.2-alpha.27` (no High,
  three Medium,
  eight Low).
  A fix round runs on each.
  Reads of `mpm-shadow` `0.2.7-alpha.23` and `monochromatic-lint` `0.5.2-alpha.28` run.
- Issue 6693 was filed and a round started:
  a closure-check control of the linter passes filtered and fails in the whole suite on `main`.
- The eight worktrees the wrapper had left half removed are gone.
  Each was compared file by file with its own commit and with the main checkout first,
  and held nothing the repository lacks.
- Two rounds are moving the open picks of the evening's 37 ended rounds from their expiring reports into
  `doc/handover/questions-for-the-owner.md`.
  Both write at the end of that file,
  so the second to merge meets a conflict that is resolved by keeping both sections whole.

Found and not yet filed or done:

- Fourteen stage folders `.claude/worktrees/.cli-git-worktree-copy-<id>` left by interrupted `git worktree add`s of
  2026-11-26 and 27,
  about 26 GiB,
  which the wrapper names at each worktree command;
  and three worktrees whose ignored-state copy an interrupted add still owes.
- `agent-browser` cannot start inside a Pi run:
  its socket path under the run's own temporary folder is too long.
- Twelve `rust/folder-uses-links` findings stand on `main` in the wrapper's `invocation` folder and its cancel and
  settle commands' folder.
- `cargo fmt --check` is not clean for `package/mpm-shadow/cli` on `main`.
- The hosted runner's twelvefold slowdown of one Git step is unexplained;
  the step itself is cheap now.

#### Three answers of the owner between 20:05 and 20:11, and what stands now

Written 2026-11-28T20:12:15-05:00.
Each is recorded with its text in
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`.

- The cleanup service stays off until `cargo-shadow`'s next alpha,
  which holds the fix for copied trees.
  Then:
  install,
  dry run,
  switch on,
  and set the first real pass's tree removals beside the dry run's.
- The two machine names stay in the history of `66ec1ac03a`;
  the file holds a count.
  Every listing of rented machines masks the name column from now on.
- The 24-hour rule for `~/.cargo/build` is suspended since 20:11:29,
  before it ever ran.
  Any earlier passage of this file that says the build-folder cleanup deletes by age describes a state that is over.
  Owed:
  a proposal for removal of a build unit by age inside `cargo-shadow`'s cleanup,
  a gate read of it,
  and the owner's answer.

Also merged in this stretch,
each after its report was read whole:
`b4bd24d3d3` (the measurement behind the third answer)
and `1225c5fd97` (issue 6693,
closed:
the linter's closure control read a record its stand-in never wrote;
the released linter is not affected).
The second-pass read of `mpm-shadow` `0.2.7-alpha.23` found one High:
a build from a Git source is thrown away when the version's folder holds its marker and lacks a declared program,
and the install reports success.

#### Started and done between 20:11 and 20:24

Written 2026-11-28T20:24:22-05:00.

- Merged,
  each after its report was read whole:
  `59b1e3cc57` (issue 6687,
  closed:
  what `mpm-shadow` installed through a manager for a row leaves with the row),
  the merge that closed issue 6690 (one force refuses at a bookmark nothing explains,
  two pass),
  `70a17ea05e` (issue 6691,
  closed:
  two forces still refuse a snapshot the clone inherited and an object the origin side recorded),
  `266d9157af` and `3089e38a90` (the open picks of the evening's 37 ended rounds,
  in two sections at the end of `doc/handover/questions-for-the-owner.md`).
- Released:
  `mpm-shadow` `0.2.7-alpha.24`.
  It is not installed and the repository lock was not moved to it by hand,
  because reading its code after the release showed a defect (issue 6698):
  once it has recorded a nightly it installed,
  the next move of the `rust` row's channel makes it uninstall the earlier nightly for the whole account,
  and it removes an install a manager shares although another scope's lock still names it.
  Nothing was removed:
  no run of that release has written a record entry.
  The daily update installs the newest release,
  so it will take `0.2.7-alpha.24` at its next run;
  the first uninstall would come on the second daily run after that.
  A fix round and a second-pass read of the release run.
  Owed:
  release the fix before that second run,
  and read tomorrow's daily update journal for what it recorded.
- Filed:
  6695 (version directories of three routes stay when their row leaves),
  6696 (a run's temporary folder path is longer than a unix socket path,
  so no round can start `agent-browser`),
  6697 (six host controls of the wrapper fail since an unforced removal of an unmounted clone refuses first),
  6698.
  A round runs on each of 6696,
  6697 and 6698.
- A proposal round runs for removal of a build unit by age inside `cargo-shadow`'s cleanup,
  by the owner's third answer;
  a gate read and the owner's questions follow it.
- The crash handler's AppArmor profile may read a crashed `agent-browser` Chrome
  (`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
  "Still open").
- Three sentences that the merge closing issue 6690 made stale were corrected in place:
  in the decision record's bookmark section,
  in the two-forces design's list of what the tree does,
  and in the questions file.

#### Started and done between 20:24 and 20:37

Written 2026-11-28T20:37:00-05:00.

- Merged,
  each after its report was read whole:
  `e5e097e4c9` (round 4 of the crate split;
  the wrapper compiles on the merged `main`),
  `874699d5a3` (the fixes for the read of `cargo-shadow` `0.1.5-alpha.20`),
  `d79b498537` (issue 6689,
  closed:
  the cleanliness refusal names the kind that stopped the proof),
  `c29ec2c2a0` (the fixes for the read of `monochromatic-lint` `0.5.2-alpha.27`).
- Released:
  `cargo-shadow` `0.1.5-alpha.21`,
  locked (`56ac7e45e9`) and installed;
  `monochromatic-lint` `0.5.2-alpha.29`,
  whose release was still running at this writing.
- The cleanup service stays off.
  A dry run of `0.1.5-alpha.21` in the service's own mode and a second-pass read of it run;
  the decision record's cleanup section says what follows them.
- The read of `monochromatic-lint` `0.5.2-alpha.28` was read whole.
  Its one High is that the new class counts against a package's `--max-warnings 0` gate;
  measured,
  no run turned from passing to failing,
  and a correction stands as a comment on `1ac93e0b0f`.
  A fix round runs for its findings in the code.
- Five questions for the owner were written at the head of `doc/handover/questions-for-the-owner.md`.
- Filed:
  6699 (stage folders of worktree adds killed two days ago are never reaped;
  a round runs,
  and it deletes nothing real).
- Started:
  the crate split's "run this next" round,
  by the owner's answer of 2026-11-04 in `doc/planning/cli-git-source-layout.md`.

#### Started and done between 20:37 and the writing of this section

Written 2026-11-28T20:45:37-05:00.
The two sections before this one were headed with an end time typed ahead of the clock;
their headings now carry the time each was written.

- Merged after its report was read whole and its added lines and commit messages were scanned:
  `c5e631b502` (issues 6671 and 6672,
  both closed:
  a forced removal goes past the plan it was sent past,
  and reaches its destroy over a reused clone name).
  The merged tree was compile-checked before the merge was committed.
  Its question for the owner is in `doc/handover/questions-for-the-owner.md`.
- The whole gate on `main` started at 20:42:52 on `c5e631b502`
  (unit `gpc-gate-wrapper-next-alpha-on-c5e631b502-20261128T204252-0500`,
  log `~/temp/agent/gate/gpc-gate-wrapper-next-alpha-on-c5e631b502-20261128T204252-0500.log`).
  Known red before it runs:
  the six controls of issue 6697.
  Its batch since the gate of 17:10 on `3860e76bff`:
  issues 6684,
  6685,
  6690,
  6691,
  6689,
  6671 and 6672,
  and round 4 of the crate split.
- Round 2 of the forced act started at 20:44:29,
  now that issues 6671 to 6675 are all closed.
  It wires the caller through which two forces reach the forced arm,
  with host controls over the scripted pool only.
- Two decisions of the `mvm` sizes proposal were taken as the session's picks with the veto open
  (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
  `76c1e1d60d`),
  and a round is building them:
  a list command,
  `mvm sizes`,
  and a refusal that names the nearest sizes with their prices.
  What a create without numbers gets stays the owner's,
  and is asked with that round's real outputs.
- `monochromatic-lint` `0.5.2-alpha.29` was dispatched at about 20:36 and its release was still running.

#### Started and done between 20:46 and the writing of this section

Written 2026-11-28T21:19:45-05:00.

- Three answers of the owner,
  each recorded with its option's text in
  `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md` (`b16e1ce3c5`):
  a destroyed machine's label may stay in evidence;
  the guest recipe refuses to start when no backend is named;
  two forces destroy the origin snapshot of a clone the wrapper could not prove,
  which the owner chose against the session's ranking.
- Merged,
  each after its report was read whole:
  `3a3e868740` (issue 6698,
  closed:
  a channel that moved is no row that left,
  and a shared install stays while a known lock names it);
  `9a70541054` (the revised section on building the wrapper's test binaries outside the guest,
  held for the owner's answer on machine labels,
  its added lines and commit messages scanned);
  `4453b51eb0` (the proposal that `cargo-shadow`'s cleanup removes a build unit whole by age).
- Released:
  `monochromatic-lint` `0.5.2-alpha.29`,
  published at 20:48:09,
  which gave the exit status and the findings of the installed `0.5.2-alpha.28` on six packages of this repository
  (its archive's SHA-256 equals the digest GitHub records for the asset;
  the linter's release carries no checksums file,
  where the two shadow tools' releases do),
  and is left to the daily update to install;
  `mpm-shadow` `0.2.7-alpha.25`,
  published at 21:07:17,
  so that the daily update installs it and `0.2.7-alpha.24` never runs as the installer.
- The whole gate on `main` at `c5e631b502` ended with
  `12858 tests run: 12852 passed (7 slow), 6 failed, 52 skipped`
  and `gate-exit-status=1`.
  The six are issue 6697's and no other test failed,
  so the batch since the gate of 17:10 added no failure of its own.
  No gate container was left.
- The second-pass read of `mpm-shadow` `0.2.7-alpha.24` was read whole:
  two High,
  nine Medium,
  eight Low.
  The merge for issue 6698 closed part of both Highs,
  and a round is fixing what stands.
- The cleanup's dry run with the released `cargo-shadow` `0.1.5-alpha.21`,
  in the service's own mode,
  judged every one of 16,800 trees and would remove 209 (56.46 GiB).
  Every one was idle for seven days or longer;
  105 name a prerequisite file that is gone
  (89 in a worktree of this repository whose folder is gone,
  16 in scratch under `~/temp`),
  and 104 name a workspace in a worktree whose folder is gone.
  None belongs to a worktree that exists.
  The service stays stopped and disabled until that release's second-pass read is read too.
- Filed:
  issue 6700 (the guest recipe takes the local backend when none is named,
  which ran a guest on this machine for about two and a half minutes)
  and issue 6701 (the ZFS fixture recipe's 120 s bound killed a create and left the provider's machine,
  which the round destroyed by name).
- A round's claim that the installed linter reports line breaks its own source documents as passing was not reproduced:
  the seven findings on the evidence folder's `README.md` are breaks in the middle of a clause,
  and both linter releases report the same seven.

#### Started and done between 21:20 and the writing of this section

Written 2026-11-28T21:34:05-05:00.

- Two more answers of the owner,
  each recorded with its option's text:
  the cleanup service stays off until `cargo-shadow` reads every dependency file of a tree
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
  `6741466c9f`);
  a create without the numbers gets 4 vCPUs and 8 GiB on every backend
  (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`,
  `55266bd89e`).
- Merged,
  each after its report was read whole:
  `b07ba78d49` (issue 6697,
  closed:
  six host controls read the removal the records give);
  `1a2583c6d1` (issue 6683,
  closed:
  the fuzz sidecar compiles again,
  and the wrapper's lint fails when a sidecar stops compiling);
  `00b8578686` (issue 6696,
  closed:
  a run's temporary folder is handed out through a short link,
  so a browser can bind its socket);
  `2ba4fa505d` (the fixes for the read of `mpm-shadow` `0.2.7-alpha.23`);
  `0f31ac0d9f` (issue 6699,
  closed:
  a stage whose `git worktree add` is proved gone is reaped);
  `8df5fbc6bd` (the fixes for the read of `monochromatic-lint` `0.5.2-alpha.28`);
  `bb2ee9dd5f` (`mvm sizes`,
  the refusal's nearest sizes and the size line in the MCP answers,
  its added lines scanned).
- After the merges of the wrapper,
  on `main`:
  `native:check` exit 0,
  `lint:sidecar-compiles` exit 0,
  and the modules the stage reaping touched with the two the six-controls fix rewrote,
  `403 tests run: 403 passed, 11123 skipped`.
- The whole gate on `main` started at 21:23:16 on `1a2583c6d1`
  (log `~/temp/agent/gate/gpc-gate-wrapper-next-alpha-on-1a2583c6d1-20261128T212316-0500.log`).
  It does not cover the stage reaping,
  merged after it started.
- The stage reaping deletes,
  so no wrapper release carries it before its deciding code is read:
  a Claude Sonnet second pass of the merge runs
  (`~/temp/agent/second-pass-read-of-the-stage-reaping-before-a-release-carries-it-2026-11-28/`).
  Once a wrapper with it is installed,
  the next `git worktree add` in the main checkout removes the fourteen stage folders under `.claude/worktrees/`
  (26.0 GiB).
- `monochromatic-lint` `0.5.2-alpha.30` was dispatched at about 21:29
  (release commit `ac9a3177e2`).
- Two second-pass reads were read whole.
  Of `monochromatic-lint` `0.5.2-alpha.29`:
  no High,
  four Medium,
  six Low;
  a round is fixing them.
  Of `cargo-shadow` `0.1.5-alpha.21`:
  one High the release did not change and the owner decided on 2026-11-07,
  two Medium,
  twelve Low;
  its first Medium is why the cleanup service stays off.
- The fuzz sidecar round opened issue 6692
  (the daily update bounds a Rust crate's compile as a TypeScript check)
  and issue 6694
  (both fuzz sidecars pin a base image that is gone),
  and a round on each runs.
  The second follows `doc/decision/container-base-distro.md`,
  which decides it.
- The driver's package fails `lint:types` in the main checkout because its tests read the built output,
  and the main checkout's `dist/` predates three merges;
  the launcher runs from source,
  and the first round started after the merge of `00b8578686` got its short link.

#### Started and done between 21:40 and the writing of this section

Written 2026-11-28T21:55:53-05:00.

- Three more answers of the owner,
  each recorded with its words in
  `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md` or
  `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`:
  a create without the numbers gets 4 vCPUs and 8 GiB on every backend (`55266bd89e`);
  two forces destroy an unproved clone's origin snapshot wherever it stands,
  which the owner chose against the session's ranking (`1b34064291`);
  and,
  asked where the wrapper's test binaries are built,
  the owner chose none of the options and gave a rule,
  "Wherever results in fewest total minutes overall to build and release features.",
  with the OVHcloud budget no constraint (`1b34064291`).
  By the measurements at hand that is building outside the guest,
  and a round is measuring the routes that could take fewer minutes still.
  The section's other four questions were not asked and stand as picks with the veto open in the same record.
- Merged,
  each after its report was read whole:
  `bb2ee9dd5f` (`mvm sizes`);
  `0fdded5bda` (crate split round five:
  the two recursions hand the next command to the top level);
  `fdac154e3f` (forced act round two:
  the forced arm's table has its one caller,
  and the layout rule blocks the wiring as the design drew it).
  On `main` after them:
  `native:check` exit 0 twice,
  `lint:sidecar-compiles` exit 0,
  and the modules crate split round five touched,
  `430 tests run: 430 passed, 11097 skipped`.
- Not merged:
  the first round on issue 6700.
  It made every guest task name the local backend in its own command,
  which shadows an exported `MVM_BACKEND`,
  so the form every guest brief gives,
  `MVM_BACKEND=ovh mise run ...`,
  would have driven a local guest.
  A second round takes the word out of the tasks and turns the control round.
- The whole gate on `1a2583c6d1` passed:
  `12858 tests run: 12858 passed (5 slow), 52 skipped`
  (`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`).
  The next started at 21:53:43 on `0fdded5bda`
  (log `~/temp/agent/gate/gpc-gate-wrapper-next-alpha-on-0fdded5bda-20261128T215343-0500.log`)
  and is the first to cover the stage reaping and crate split round five.
- `monochromatic-lint` `0.5.2-alpha.30` was published at about 21:41.
  Run beside the installed release over seven packages and four document folders,
  its exit status is the same in each and it reports no processing failure;
  it reports 97,085 findings of the line-break class where the installed release reports 97,015.
  It is left to the daily update to install.
- Three second-pass reads were read.
  The revised build-outside section:
  no High,
  seven Medium,
  eleven Low.
  The cleanup proposal:
  four High,
  eleven Medium,
  ten Low,
  and a revision round runs.
  `mpm-shadow` `0.2.7-alpha.25`:
  one High by its brief's definition and of low likelihood,
  one Medium,
  five Low;
  no release of `mpm-shadow` is made tonight.
- The forced act's wiring is taken by the way that adds no allow-list line:
  the arm is threaded down from the crate root as a seam,
  the session's pick with the veto open,
  in a round started at 21:55:09.
- Filed:
  issue 6702
  (`mvm`:
  a clone drops `--server-type` silently,
  and a run's refusal names an option `run` does not take).
- Waiting for the owner at the next dialog,
  on the guests' path:
  `mvm` itself,
  and the MCP tools through it,
  still take the local backend when none is named.

#### Corrections and one finding, written 2026-11-28T22:01:47-05:00

- The commit that added the section before this one is titled "the evening to 22:05";
  the clock read 21:56 when it was written.
  The section's own "Written" line is the clock's.
- The Claude Sonnet second pass of the stage reaping (merge `0f31ac0d9f`,
  issue 6699) was read whole.
  One High:
  the first command in a worktree whose add was interrupted finishes the owed copy under the dead add's own claim,
  and another command's reaping then judges that claim by the dead maker and removes the stage being filled.
  The commit before the merge kept such a stage,
  so `main` holds a regression no release carries.
  Four Medium and five Low stand beside it.
  The fourteen stages on this machine are all abandoned and would be removed correctly.
  No wrapper release is made until a round has fixed the High and a whole gate covers the fix.
- The owner's rule on where test binaries are built is a criterion,
  not an acceptance:
  the measured design and the section's four other questions go to the owner before any helper or driver is built.
  The decision record's two sentences that said otherwise are corrected.
- The pre-merge scan for a billed round's labels now carries the prefix `fm` beside `gb`,
  `rf`,
  `ma` and `os`:
  each billed brief names its own prefix,
  and the scan's list is taken from the briefs of the rounds still unmerged.

#### Started and done between 22:00 and the writing of this section

Written 2026-11-28T22:15:13-05:00.
Every time in this section was read from a command's output.

- Merged,
  each after its report was read whole:
  `d3e91c5c63` at 22:08:08
  (`cargo-shadow`:
  the cleanup reads every dependency file of a tree before it removes the tree,
  and eleven findings of the read of `0.1.5-alpha.21` are fixed);
  `10f266ed43` at 22:09:50
  (issue 6701,
  closed by it:
  a create the guest recipe's bound kills removes the machine it asked for,
  and a name that reads as an option is refused);
  `f573442372` at 22:10:07
  (`monochromatic-lint`:
  the findings of the read of `0.5.2-alpha.29`);
  `6e5afdd632`
  (the open picks of twenty-three rounds,
  moved into `doc/handover/questions-for-the-owner.md`).
  That last merge carries its title alone:
  the command that wrote its message file was refused whole by a command guard,
  and the retry did not write the file again.
  Its message stands as a comment on the commit.
- `cargo-shadow` `0.1.5-alpha.22` was published at 2026-11-29T03:11:53Z.
  Its archive agrees with the release's own checksums file,
  the lock was moved to it by name and it is installed (`1d6f2c0a2b`).
  Its dry run,
  the service's own command plus `--dry-run` in the service's own working directory,
  runs in the unit `cargo-shadow-alpha-22-lean-dry-run-in-the-checkout-2026-11-28`
  and writes to this session's scratch;
  a first start outside the repository ended at once,
  because `lean run` finds its checkouts from the directory it is started in.
  A Claude Sonnet second pass of the release runs.
  The cleanup service stays stopped and disabled until the dry run lists neither of the two named trees
  and neither it nor that read names another removal that should not happen.
- Filed:
  issue 6703
  (the stage reaping removes a stage another command is filling,
  and removes without looking at what stands at the name),
  with a fix round started at 22:03:31;
  issue 6704
  (the releases of `monochromatic-lint` carry no checksums file),
  with a round started at 22:07:05 beside a round on issue 6409
  (the Pi driver package's own lint and type checks).
- On `main` after forced act round two,
  the source guard and the forced arm's modules:
  `382 tests run: 382 passed, 11148 skipped`.
- The linter built from `main` is being run beside the released `0.5.2-alpha.30` over seven packages and four document folders
  before `0.5.2-alpha.31` is released,
  because the daily update installs whatever release is newest.
- Comments on commits,
  each a correction:
  on `86a7133013`
  (its title names a time the clock had not reached);
  on `e01bbb5b29`
  ("rds" for "reds" in its message);
  and two on `3e93682149`,
  the first of which was wrong.
  It repeated a round's report,
  which said the message misnames a constant,
  without reading the message,
  which names no such constant;
  the second retracts it.
- A round reported that commands it started late failed with `No such file or directory`
  on paths under its long scratch folder name,
  for files that were there before and after.
  Nothing explains it yet.

#### Started and done between 22:16 and the writing of this section

Written 2026-11-28T22:24:22-05:00.
Every time in this section was read from a command's output.

- The whole gate on `0fdded5bda` ran every test green,
  `12873 tests run: 12873 passed (7 slow), 52 skipped`,
  and failed its Clippy step on eleven errors the crate split's fifth round wrote
  (`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`).
  Issue 6705 is filed and a round fixes it,
  started at 22:21:02.
  The three other rounds that change the wrapper's Rust were told through their inboxes to leave those eleven findings alone,
  and each message was delivered.
- Merged,
  each after its report was read whole:
  `a2d9019e88` at 22:20:20
  (`mvm`:
  a create that writes neither number gets 4 vCPUs and 8 GiB on every backend);
  `af4df12193` at 22:20:27
  (`mpm-shadow`:
  the findings of the read of `0.2.7-alpha.24`;
  on `main` after it `1099 tests run: 1099 passed, 6 skipped`);
  `a4cffe6940` at 22:22:29
  (issue 6700,
  closed by it:
  a guest run that names no backend is refused,
  and no guest task names one;
  the ZFS package's tooling checks and the wrapper's guest-backend unit file exit 0 on `main`).
- The merge of the open picks before these went in with a scan that printed what it found and merged anyway.
  It found one address,
  `192.0.2.10`,
  which is a documentation address in a test.
  The scan now refuses the merge when it finds an address outside the documentation and private ranges,
  an identifier,
  a provider's host name,
  key material,
  or a label the live listing holds.
- `monochromatic-lint` `0.5.2-alpha.31` was dispatched at 22:16:03,
  after the linter built from `main` gave the same exit status and the same findings as the released `0.5.2-alpha.30`
  over seven packages and four document folders.
  Its version commit landed at 22:17:05.
- The second pass of `monochromatic-lint` `0.5.2-alpha.30` was read:
  no High,
  four Medium,
  five Low,
  none of which shows on this repository's files today.
  A round on them started at 22:17:49.
- `mpm-shadow` is not released tonight.
  The merge on `main` widens what a full install reads and removes
  (the record of every worktree),
  and the read of `0.2.7-alpha.25` found that a lock a run cannot read ends an install that succeeded with status 1.
  A round on that read started at 22:23:55,
  and its transcript of a many-worktree fixture is read before the next release is installed.
- Started at 22:23:55 beside it:
  a round on issue 6702,
  and a round that makes `mvm` itself refuse a command that names no backend.
  That last one is the session's pick with the owner's veto open:
  the owner's answer named the guest recipe,
  and the same omission still makes a local guest through `mvm create`.

#### Started and done between 22:25 and the writing of this section

Written 2026-11-28T22:32:11-05:00.
Every time in this section was read from a command's output.

- Merged,
  each after its report was read whole:
  `ecdddd04ae` at 22:28:44
  (issue 6704,
  closed by it:
  three release groups of `cargo-publish.yml` wrote no checksums file,
  the linter's,
  `forbidden-strings`' and the Git wrapper's,
  and each writes one now;
  a unit test fails when a group writes none);
  `9761275e5a` at 22:30:44
  (issue 6692,
  closed by it:
  the daily update takes a check's kind from what its task runs,
  and a check stopped at its bound keeps the error it printed).
- The daily update runs `package/monorepo-task/core-exec/src/daily-update.ts` from the main checkout,
  so tonight's run uses the merged code.
  Its own task listing and check discovery,
  run from `main`'s source over this repository and changing nothing,
  answered 3339 tasks and 266 checks,
  47 of them Rust and 219 TypeScript,
  with `package/git-policy/cli.fuzz`'s `lint:types` a Rust check bounded at 1,800,000 ms.
  The module's tests exit 0 on `main` after the package was built in the main checkout;
  before that build they could not start,
  because they import the package's built output and the main checkout's was dated 2026-11-01.
- `monochromatic-lint` `0.5.2-alpha.31` was published at 2026-11-29T03:27:40Z.
  A Claude Sonnet second pass of it runs.
  It was published a minute before issue 6704's fix merged,
  so it is the last release of the linter without a checksums file.
- Filed:
  issue 6706
  (the wrapper's release smoke step holds three pipes against the workflow ratchet's two,
  and nothing lints a changed workflow).
  No round is started on it:
  the step is a release gate,
  and its rewrite is shown against a real build's archives.
- The round on issue 6692 met two failing tests of the package's full suite that are not its own:
  the Playwright image version and the `BUN_VERSION` a Dockerfile restates,
  each a generated file out of step with its lock on `main`.
  Tonight's update regenerates both,
  and its journal is read for whether they agree afterwards.

#### Started and done between 22:35 and the writing of this section

Written 2026-11-28T22:56:22-05:00.
Every time in this section was read from a command's output.

- Merged,
  each after its report was read whole:
  `86dc0cb62d` at 22:37:37
  (two forces destroy the origin snapshot of a clone the wrapper could not prove,
  on whatever dataset it stands;
  on `main` after it `native:check` exits 0 and the removal's modules ran `588 tests run: 588 passed`);
  `df4efcf731` at 22:38:18
  (the cleanup proposal revised against its gate read,
  now eleven decisions;
  a second gate read of it runs).
- The second pass of `cargo-shadow` `0.1.5-alpha.22` was read whole:
  one High,
  three Medium,
  seven Low.
  The High is a regression:
  a nightly pinned only in the TOML form of an extension-less `rust-toolchain` file is not read as a pin.
  No checkout on this machine has that file.
  The owner's condition for the cleanup service is that neither the dry run nor the read names a removal that should not happen,
  so the service stays stopped and disabled,
  and a fix round started at 22:45:33.
  The dry run of the release is still running;
  it read the recorded workspace of 16,945 trees in 1,494 s and would retire no toolchain.
- The copy of the old NVMe's live files ended at 22:45:19 with status 0,
  and its checksum pass found no entry differing.
  A fact the session had given the owner was wrong and is withdrawn in the decision record:
  the old home's 1.3 TiB was in the live tree and is copied.
  The wrong figure came from a `du` that AppArmor refused the capability to enter a folder,
  and the profile is widened
  (`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`).
  No partition of the old drive is formatted before the owner is asked.

#### The owner asked for a shutdown: what is being let to finish, and what is left for the morning

Written 2026-11-28T23:04:22-05:00.
Every time in this section was read from a command's output.

At about 2026-11-28T22:57-05:00 the owner typed:
"Let everything already in flight finish and shutdown the system whenever it's a good time for you.
I'm going to sleep."
The session's reading,
recorded with those words in
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`:
nothing new is started;
each round that ends is read,
merged and recorded;
no question goes through the question tool,
and what waits for the owner stands at the head of `doc/handover/questions-for-the-owner.md`;
the machine is powered off once nothing runs,
no rented machine is alive and `main` is pushed.
Another session of the owner's runs on this machine and was told of the shutdown;
the machine is not powered off while it has work running.

Merged since the section before this one,
each after its report was read whole:
`8a051bfaaa`
(issue 6702,
closed:
a clone refuses a size named outright,
and a refusal names only the ways its command has);
`a489e04ddc` at 23:02:10
(issue 6694,
closed:
both Rust fuzz sidecars take the CachyOS image the container base record decides,
and both smoke campaigns build and run again);
`2a4c6ace3d` at 23:02:43
(issue 6705,
closed:
the wrapper's Clippy step passes on `main` again;
`native:clippy` on `main` after it exits 0 with no error line).

Read:
the second pass of `monochromatic-lint` `0.5.2-alpha.31`,
no High,
one Medium,
eight Low.
No state an ordinary checkout reaches rises to status 2,
so the release is left to the daily update to install.

Known red on `main`,
with its cause:
`mise run //package/mvm/cli:lint:types` exits 1 in the main checkout,
because that package's unit tests import its built output and the main checkout's is older than the merges;
the round's own worktree ran the same task with exit 0.
It is not rebuilt while rounds that rent machines reach `mvm` through this checkout.

Left unstarted for the morning,
in the order the session would take them:

- `cargo-shadow` `0.1.5-alpha.23`,
  once the round on the read of `0.1.5-alpha.22` is merged:
  release,
  move the lock by name,
  install,
  dry-run from the repository,
  one second-pass read,
  and only then the cleanup service.
- The wrapper:
  a whole gate on `main` once the stage reaping's fix (issue 6703) is merged,
  then `0.6.1-alpha.56`.
  `main` has had no whole gate since `0fdded5bda`.
- `mpm-shadow` `0.2.7-alpha.26`,
  once the round on the read of `0.2.7-alpha.25` is merged,
  with its dry run on this checkout read before any daily update installs it.
- The linter's next alpha,
  after the round on the read of `0.5.2-alpha.30`,
  and a round on the read of `0.5.2-alpha.31`.
- The forced act's third round,
  after the threading round is merged;
  the crate split's next step after that,
  because both rewrite the same files.
- A rebuild of the `mvm` and MCP packages in the main checkout,
  once no round uses `mvm`.
- A round on issue 6706,
  and the move of the night's picks from the reports of the rounds that ended after 22:00 into the questions file.

#### Merged, read and lifted while the work in flight drains

Written 2026-11-28T23:26:28-05:00.
Every time in this section was read from a command's output.

Merged,
each after its report was read whole:

- `1964c038f1` at 23:10:56:
  the forced arm is threaded down from the crate root,
  and a removal carrying two forces hands the holders its scan found to it.
  On `main` after it `native:clippy` exits 0 with no error line,
  and the removal's host modules ran `264 tests run: 264 passed`,
  the eight forced-arm controls among them.
- `96c14c2629` at 23:19:12,
  issue 6409 closed:
  the driver package's lint and type check build the copy they read.
  On `main` after it the package's `lint` reports `Found 0 warnings and 0 errors`.
- `2941fb7831` at 23:21:56:
  the round on the read of `monochromatic-lint` `0.5.2-alpha.30`.
  On `main` after it the crate's library suite ran `1192 tests run: 1192 passed, 2 skipped`.
  The task `test:host` of that package fails on `main`,
  before and after:
  it runs one host-only test that needs the Dylint driver,
  which this machine does not hold.

Read and not merged:
the round that makes `mvm` itself refuse a command naming no backend ended at 2026-11-28T23:23:35-05:00.
Its branch waits on `origin` for the owner's yes.
Its report discloses that its red run reached the real local backend,
rebuilt the local image cache and started a local guest,
which it destroyed;
the facts and what this session read afterwards stand at the head of `doc/handover/questions-for-the-owner.md`.

Lifted out of scratch into the repository,
by a script of this session and in the sources' own words:
the picks of the rounds that ended between 22:06 and 23:24
(the end of `doc/handover/questions-for-the-owner.md`),
the second gate read of the cleanup proposal,
whose verdict is not ready
(`doc/planning/cargo-shadow-cleanup-removes-a-build-unit-whole-by-age.md`),
and the read of `monochromatic-lint` `0.5.2-alpha.31`
(`package/linter/monochromatic-lint/doc/second-pass-reads-of-released-versions.md`).

Still running when this was written,
with the time its batch's own deadline ends it at the latest,
all on 2026-11-29:
the stage reaping's fix (issue 6703),
02:03:31;
the round on the read of `mpm-shadow` `0.2.7-alpha.25`,
02:23:55;
the round on the read of `cargo-shadow` `0.1.5-alpha.22`,
02:45:33;
the guest arms on the merged tree,
which rents machines,
04:47:11;
the round measuring the fastest route,
which rents machines,
05:49:05.
The dry run of `cargo-shadow` `0.1.5-alpha.22` is bounded at 03:44:31.
The daily update's timer fires at 00:06:13.

Read for the shutdown,
changing nothing:

- The boot loader's remembered entry starts kernel `7.3.6-3-cachyos`,
  where the running kernel is `7.3.5-2-cachyos`.
  Its initramfs holds the ZFS module,
  and so does the initramfs of the other entry,
  `6.18.65-1-cachyos-lts`;
  both modules are version `2.4.4-1`,
  the version loaded now.
  The running kernel has no boot entry any more.
  This is read again after the daily update.
- Nothing blocks a shutdown;
  the browser and four system services delay it.
- The other session on this machine has nothing running and has pushed its work.
- The worktree `.claude/worktrees/join-of-the-two-cargo-shadow-alpha-18-fix-branches` holds a merge left in
  conflict since the morning.
  The commit it was merging,
  `242a63b01f`,
  is on `main`,
  so nothing in it is unpushed work;
  it is a superseded attempt to remove.

#### The stage reaping's fix and the guest arms' record are merged

Written 2026-11-28T23:43:33-05:00.
Every time in this section was read from a command's output.

- `6ca683b1f9` at 23:41:12,
  issue 6703 closed:
  the stage reaping never removes a stage a live command is filling,
  and each removal looks at the name first.
  On `main` after it `native:clippy` exits 0 with no error line,
  and the modules it touched ran `1017 tests run: 1017 passed, 10567 skipped`.
  The scan before the merge flagged identifiers in three test files.
  Each is a fixture:
  none equals this machine's machine ID or this boot's ID,
  and one shares its first ten characters with this boot's ID,
  a value that ends with the shutdown and whose beginning `main` already held.
  The wrapper's release stays held:
  a whole gate on `main` and the release are the morning's,
  because the owner asked for a shutdown once the work in flight had ended.
- `deb135bf18` at 23:42:24:
  the record of one rented guest's run of the ZFS removal's arms on the merged tree,
  one section of `package/git-policy/cli/e2e/README.md`.
  The forced removal's eleven arms and the step 21 arms are green.
  Red or not run,
  each with an issue:
  the destruction arm at its fifth scene (issue 6679,
  open before this run),
  the removal's refusal arm (issue 6709),
  the lineage arm that a failing arm hid (issue 6710),
  and the slot-state step whose marker list is stale while its arm is green (issue 6711).
  The round's machine was destroyed by its own name,
  and the scan found no trace of it in the record.

Also filed:
issue 6707,
`package/mvm/cli`'s type check reads a built copy it does not build,
the defect issue 6409 named for the driver;
and issue 6708,
a case of that package's session daemon suite that fails in the whole suite and passes alone.

Still running when this was written:
the rounds on the reads of `mpm-shadow` `0.2.7-alpha.25` and `cargo-shadow` `0.1.5-alpha.22`,
the round measuring the fastest route,
which holds the one rented machine alive,
and the dry run of `cargo-shadow` `0.1.5-alpha.22`.

#### The round on the read of `mpm-shadow` `0.2.7-alpha.25` is merged, and the dry run of `cargo-shadow` ended

Written 2026-11-28T23:51:58-05:00.
Every time in this section was read from a command's output.

- `a6002716c3` at 23:48:50:
  an install that succeeded does not fail on a lock it could not read,
  and every finding of the read is fixed or answered.
  On `main` after it `mise run //package/mpm-shadow/cli:test` ran `1115 tests run: 1115 passed, 6 skipped`
  and `mise run //package/cargo-shadow/cli:test` ran `1048 tests run: 1048 passed, 26 skipped`,
  the controls of the lock and of the list of dates among the names that passed.
  The two copies of that list are identical.
  The release `0.2.7-alpha.26` is the morning's,
  with its second pass and its dry run on this checkout before any daily update installs it.
- Tonight's daily update installs `0.2.7-alpha.25`,
  the release with the defect this round fixed:
  its `toolchain:install` step fails when a worktree's lock cannot be read.
  Whether that happens here is read from the update's journal when it ends.
- The dry run of `cargo-shadow` `0.1.5-alpha.22` ended at 23:46:48 and removed nothing.
  It would remove 155 of 16,945 trees,
  each idle between seven and twenty-one days,
  and neither tree the owner named.
  The cleanup service stays stopped and disabled:
  the release's read names a removal that should not happen,
  and the round fixing it still runs.
  The counts stand in `doc/handover/questions-for-the-owner.md`,
  under the question on a tree's relative prerequisites.

Still running when this was written:
the round on the read of `cargo-shadow` `0.1.5-alpha.22`,
whose batch ends at 02:45:33 at the latest,
and the round measuring the fastest route,
which holds the one rented machine alive and whose batch ends at 05:49:05 at the latest,
both on 2026-11-29.

#### The round on the read of `cargo-shadow` `0.1.5-alpha.22` is merged

Written 2026-11-29T00:03:54-05:00.
Every time in this section was read from a command's output.

`10ee7911bd` at 2026-11-29T00:02:12-05:00:
a pin rustup reads is a pin here,
a folder that could not be listed keeps its tree,
and one tree is read and judged at a time.
On `main` after it `mise run //package/cargo-shadow/cli:test` ran `1070 tests run: 1070 passed, 26 skipped`,
the controls of the pin,
the unlistable folder and the deadline among the names that passed.

The round ended at 00:00:28 with its branch pushed and no report file:
its scratch folder holds evidence only.
Its account is the section it wrote in the package's record,
"The alpha.22 read:
a pin rustup reads,
a folder that could not be listed,
and a deadline spent reading" in
`package/cargo-shadow/cli/doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`,
which was read whole before the merge.
That section names each finding,
its fix,
its controls and its red,
and what the round did not run:
no `lean` against the account's cargo home or build folder.
It holds no list of choices the brief left open,
so nothing of this round stands in the questions file.

The cleanup service stays stopped and disabled.
The release `0.1.5-alpha.23`,
its install,
its dry run from the repository and its second pass are the morning's.

Still running when this was written:
the round measuring the fastest route,
which holds the one rented machine alive and whose batch ends at 05:49:05 at the latest.
The daily update's timer fires at 00:06:13.

#### The daily update of 2026-11-29 ended with a success result

Written 2026-11-29T01:28:40-05:00.
Every figure in this section was read from the unit's journal or from a command's output.

The unit ran from 00:06:13 to 01:26:27 and ended `success`,
where the run before it had ended `failed`.

- It checked 266 package checks before the update,
  47 Rust and 219 TypeScript,
  which is what issue 6692's fix makes it find;
  41 of them failed before it changed anything.
- The repository toolchain group landed as `da86c68ade`:
  Rust moved from `nightly-2026-11-28` to `nightly-2026-11-29`,
  `monochromatic-lint` from `0.5.2-alpha.28` to `0.5.2-alpha.31`,
  and `mpm-shadow` from `0.2.7-alpha.23` to `0.2.7-alpha.25`.
  Its `toolchain:install` step ended `2 installed, 65 unchanged, 0 failed`,
  so the defect of `0.2.7-alpha.25` that fails an install on an unreadable worktree lock did not show here.
- The machine-global toolchain group changed no file.
- The dependency locks group landed as `e1e04c611a`,
  59 files,
  with 107 newly locked crate versions in 39 lockfiles.
- After the update 43 of the 266 checks failed.
  Three failed that had passed before,
  and the update opened an issue for each:
  `package/git-policy/cli` `lint:clippy` and `package/git-policy/cli.fuzz` `lint:types`,
  both on a crate the new lock names and the offline cargo cache does not hold
  (issues 6712 and 6713),
  and `package/pi-plugin/openai-fast` `lint:types` (issue 6714).
  One that had failed before passed after.
- 23 of the failures,
  before and after alike,
  are a type check answering `TS2305` in the main checkout:
  a name the package's built copy does not export.
  That is the defect issue 6707 names for `package/mvm/cli`,
  in 23 packages,
  and the issue carries the list.
- It upgraded no system package,
  and it left the checkout as it found it.

What that leaves for the morning:
the wrapper does not compile on `main`.
This sentence first said that Clippy only needed the new lock's crates fetched;
that was corrected 2026-11-29T03:06:38-05:00,
after the crates were in the cache and the compile check was run:
`mise run //package/git-policy/cli:native:check` at `2164f6ce21` ends
`[//package/git-policy/cli:native:check] ERROR task failed` on three errors,
all from the same lock change,
which moved `jiff` from `0.2.45` to `1.0.3`:
`cannot find Zoned in jiff` at `src/native/worktree_clone_removal_proof_and_plan/started_moment.rs:58`,
and `cannot find type Zoned in crate jiff` and `no method named to_zoned` at
`src/native/conflict/discarded_prune_stamps.rs:107`.
Issue 6712 carries them.
Its fix comes before the whole gate and before anything else on the wrapper.

Read after it for the shutdown,
changing nothing:
the boot entries are as they were read before it,
and what the next start boots stands at the head of `doc/handover/questions-for-the-owner.md`.

#### A mistake of this session at 01:29: the boot image was unpacked into the checkout, and removed

Written 2026-11-29T01:31:36-05:00.

While reading what the default initramfs holds,
this session ran `lsinitcpio --extract` as root without first changing into the scratch folder it had made,
so the image was unpacked into the top of the main checkout at 2026-11-29T01:29:40-05:00:
eleven folders,
eight files and five links,
62 MiB,
all owned by root.

What was checked before anything was removed:
each of the 24 entries was owned by root and created in that one second;
`git ls-files` named no tracked file under any of them;
none was a mount point;
no process had one as its working folder;
no `git worktree add` was running,
so nothing copied them;
`git status` showed no tracked file changed;
and the top of the checkout held no stray `HEAD`,
`objects` or `refs`,
so no stray Git directory stood there.
For the four names among the 24 that `.gitignore` ignores,
`config`,
`hooks`,
`tmp` and `keymap.bin`,
it was not shown that no file of the same name stood there before:
an ignored file is in no listing this session had taken,
and the unpacking would have replaced one.
(Corrected 2026-11-29T03:06:38-05:00;
the sentence first said they were no earlier leftover.)
The unpacked `etc` held the image's own ten entries and no key.

The 24 entries were then removed by their literal paths.
Afterwards the top of the checkout holds nothing owned by root,
`git status` shows only the file another session had changed,
and `main` equals `origin/main`.
Nothing of it was committed,
pushed or read beyond file names.

What prevents it:
a command that unpacks or writes into "here" names its target folder in the same command,
and the listing form of the tool was all the check needed.

#### The state at the shutdown of 2026-11-29

Written 2026-11-29T03:06:38-05:00,
as the last thing before the machine is powered off.
Every time and count in this section was read from a command's output.
Unapproved and non-final:
the owner declares work complete.

At about 2026-11-28T22:57-05:00 the owner asked for everything in flight to finish and for the system to be shut down.
Every round that was in flight ended by itself,
the last at 2026-11-29T02:58-05:00,
and none was cut.

Merged since that request,
each after its report was read whole:
`8a051bfaaa` (issue 6702),
`a489e04ddc` (issue 6694),
`2a4c6ace3d` (issue 6705),
`1964c038f1` (the forced arm threaded down),
`96c14c2629` (issue 6409),
`2941fb7831` (the read of `monochromatic-lint` `0.5.2-alpha.30`),
`6ca683b1f9` (issue 6703),
`deb135bf18` (the guest arms' record),
`a6002716c3` (the read of `mpm-shadow` `0.2.7-alpha.25`),
`10ee7911bd` (the read of `cargo-shadow` `0.1.5-alpha.22`)
and `2164f6ce21` (the measured route for a guest round).
The daily update landed `da86c68ade` and `e1e04c611a` between them.

Held on purpose:
the branch that makes `mvm` itself refuse a command naming no backend stands unmerged on `origin` at `e6eb9f74d1`,
waiting for the owner's yes.

Nothing was released,
installed by hand,
gated or started after the request.

#### What the morning of 2026-11-29 meets first

The machine came up on the entry the boot loader remembered:
`uname -r` read `7.3.6-3-cachyos` at 2026-11-29T05:01:04-05:00,
so the questions file no longer holds "What the next start of this machine boots".
That boot waited 90 s for the zram writeback mapping and came up without zram swap;
fixed live and recorded in `doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`,
"The boots of 2026-11-29 waited 90 s for the mapping and came up without zram0".

The wrapper builds against `jiff` `1.0.3` again since `dec59bb259` (2026-11-29T05:22:28-05:00):
jiff `1.0.0` renamed `Zoned` to `ZonedDateTime` and `to_zoned` to `to_zoned_datetime` (its `CHANGELOG.md`,
#374),
and the two call sites now use the new names.
On that tree `native:check` and `native:clippy` both ended with status 0.
That commit reached `main` without the merge step:
its worktree's branch was made with `git worktree add -b <branch> <path> origin/main`,
which set the branch's upstream to `main`,
so auto-push sent the commit straight to `main` when it was made,
before its checks ran.
A worktree for work meant to merge later is made from `main` or with `--no-track`,
so its branch has no upstream until it is pushed by name.

What follows in this section was written before that fix.

`main` does not build the wrapper since the daily update's dependency commit,
which moved `jiff` from `0.2.45` to `1.0.3` (issues 6712 and 6713).
Until that is fixed there is no Clippy,
no host test,
no gate and no release of the wrapper.

The order this session would take the morning's work in,
which replaces the order given in the section on the owner's shutdown request:

1.  The wrapper's build against `jiff` `1.0.3`,
    after one read of that crate's own notes for its `1.0`.
2.  One whole gate on `main`,
    then the wrapper's `0.6.1-alpha.56` with its second pass.
3.  `cargo-shadow` `0.1.5-alpha.23`:
    release,
    lock,
    install,
    a dry run from the repository,
    a second pass,
    and only then the cleanup service.
4.  `mpm-shadow` `0.2.7-alpha.26`,
    with its second pass and its dry run on this checkout before any daily update installs it.
5.  A round on the read of `monochromatic-lint` `0.5.2-alpha.31`,
    then the linter's next alpha.
6.  The forced act's third round,
    and the crate split's next step after it.
7.  Rounds on issues 6679,
    6706 to 6711 and 6714,
    and a rebuild of the `mvm` and MCP packages in the main checkout.
8.  A revision of the cleanup proposal against its second gate read,
    and a gate read of the measured route,
    each before its questions go to the owner.

What waits for the owner stands at the head of `doc/handover/questions-for-the-owner.md`,
with what the next start of this machine boots as its first entry.

#### What was checked before the power-off of 2026-11-29

- No Pi round and no batch has a unit;
  no agent process runs beside this session;
  no container runs;
  no local guest exists.
- The provider's listing was read with its errors kept:
  it ended with status 0 and held the one line `no VMs found`.
  The last round that rented machines reports the same count of images at the provider as before it,
  so no snapshot is left.
- The cleanup service `cargo-shadow-lean.service` is stopped and disabled,
  and the account's 24-hour rule for the cargo build folder is still suspended:
  its file holds no live line,
  so the cleanup that runs five minutes after a start removes nothing there.
- Nothing blocks a shutdown.
- `main` equals `origin/main`,
  and the head of every worktree is on `origin`.
  Two places hold uncommitted lines.
  One is `doc/troubleshooting/bash-c-started-by-node-reads-bashrc.md` in the main checkout,
  changed by another session before this night:
  it is not this session's to commit,
  it is pushed nowhere,
  and it is not counted on to outlast the power-off.
  The other is the superseded worktree `.claude/worktrees/join-of-the-two-cargo-shadow-alpha-18-fix-branches`,
  whose merge left in conflict brought a commit that is on `main`.
- The home had 1405 GiB free.

#### What is let go at the shutdown of 2026-11-29

Every path under `~/temp/agent` that this handover or a task names is scratch.
It is removed five minutes after a start of this machine once it is a day old,
and this handover's sections name such paths as they stood when written.
What lasted from them is in the repository:
the rounds' picks and the reads' findings in their own words,
the dry run's counts,
the daily update's figures,
and the measured route's evidence.
The scripts this session started rounds with,
under `~/temp/agent/briefs-script-of-2026-11-28/`,
and the two that lifted the reports,
were touched at this writing and so have a day from it.
After that a session writes its briefs afresh from
`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`.

#### What this afternoon taught about running the work

- While a crate's release runs,
  no merge touches that crate's folder,
  its lock folders or its path dependencies.
  The release's version commit is refused when `main` moved in one of them,
  and nothing is published
  (`.github/workflows/crate-release.yml`,
  its opening comment).
  A proposal's branch can hold evidence files inside a crate's `doc/` folder,
  so the file list is read before such a merge.
- `systemd-run` replaces `${...}` in the command it is given before the shell sees it,
  so an inline script under it spells no such expansion:
  it sets `pipefail` and reads `$?`.
  One compile check printed empty exit codes for this reason before it was seen.
- This repository records conflict resolutions and applies them again,
  so a branch `git merge-tree` reports as conflicting can merge without stopping.
  The merged file is read before it is pushed.
- A round's worktree can be gone when the round has ended;
  a merge of `main` into its branch is made in a fresh detached worktree.
- A question to the owner stops every read and merge until it is answered.
  Before one is put,
  every run that can go on alone is started,
  and after one,
  the clock,
  the ended rounds,
  the units,
  the OVHcloud listing and `git log` are read before anything else.

#### The proposals, and what each waits for

Written 2026-11-28T16:57:09-05:00.
The owner's answers of 2026-11-28 are in
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`
and in `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`.
A question that no destructive act and no word of the owner's hangs on is taken at the proposal's recommendation,
as a pick with the veto open,
by the owner's standing word for this session;
the rest go through the question tool,
at most four a call.

- Flexible instances on OVHcloud:
  answered at 16:34.
  The round that builds it runs.
- The wrapper's development profile:
  answered at 16:39.
  Form D follows as a pick,
  and its round runs.
  The cleanup service is switched on once a dry run of its first pass has ended.
- The two-forces design:
  answered at 16:51.
  A round that writes the answers into the design,
  and the rounds that build the forced act,
  follow the four fix rounds on issues 6671 to 6675.
- The hosted-runners proposal:
  nothing asked yet.
  Its question on the container gate waits for one trial run on a hosted runner,
  whose round runs
  (`hosted-runner-trial-of-the-wrappers-container-gate-on-a-branch-of-its-own`).
  Its question on the advisory window waits too:
  every run of that profile ends red until `cargo nextest` and `monochromatic-lint` are installed in the job,
  so a round that installs them comes first and is not started yet.
  Taken at the recommendation,
  veto open:
  no hosted second path for the guest arms,
  no check becomes required,
  and the session names each hosted red at its batch check.
- The line-break proposal:
  its first decision,
  whether the owner's hold still governs,
  and its five yes-or-no kinds of break are for the owner and not yet asked;
  the rest follow at the recommendation once those are answered.
- The Dylint driver proposal:
  its first,
  second and eighth questions are for the owner and not yet asked.
- The sizes proposal:
  three decisions remain,
  weighed again once the flexible-instance round lands,
  because that round changes which machine each option gives.
- The crate split's round 4:
  its third gate read came back not ready,
  and one last revision runs.
- The section on test binaries built outside the guest:
  one last revision runs,
  with two billed measurements.

#### The machine

- The 860 drive:
  `mount-860.service`,
  its key file and its polkit rule are installed,
  with the drive named by its LUKS UUID.
  Its first start failed because AppArmor's `cryptsetup` profile could not read the key folder
  (`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
  the eighteenth batch).
  It has run since 01:50:27,
  and a stop and a start as the account,
  without `sudo`,
  worked at 01:57:08 and 01:57:22.
  The drive's file system holds about 1.84 TB and has between 1.77 and 1.94 TB free.
- The swap partition:
  the old NVMe's file system was shrunk by 128 GiB
  (the root unit ended at 2026-11-28T03:36:53-05:00 with `DONE`),
  and its eighth partition is a 128 GiB swap device under a fresh key at each boot,
  in use at priority 10 beside zram.
  The steps are in `doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`.
- The old NVMe's data:
  the owner answered "Live files only" on 2026-11-28
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`).
  The root unit `old-nvme-live-files-copy-to-the-860-2026-11-28` started at 16:00:31,
  with the old drive mounted read-only inside a private mount namespace,
  and copies the live root,
  `var` and home trees to `/var/mnt/encrypted/old-nvme-live-files-2026-11-28/`.
  Root and `var` ended with rsync status 0 by 16:15:51;
  home and the checksum passes follow,
  and its log ends with `DONE with status` and a number.
  Its log is `~/temp/agent/old-nvme-data-moves-to-the-860-drive-2026-11-28/keep/copy.log`.
  The old home's 1.3 TiB lives only in its snapshots,
  which this copy does not take,
  so no partition of the old NVMe is formatted before the owner is asked again with that fact.

### Rounds running

Written 2026-11-29T18:51:22-05:00,
from command output.
It replaces the chronicle of the morning of 2026-11-29 that stood here:
every round that chronicle named has ended and merged,
and what each left is in its merge,
its package's records and the decision record of that day.

Two rounds run that this session briefed,
and six forks of this session,
started at about 18:53 on the owner's "Can we parallelize better?",
are writing briefs for and starting every other ready item at once:
the wrapper's test and lint follow-ups with the files over the line budget;
the forced act's remaining rounds,
each started unless it needs something unmerged;
the day's unrouted follow-ups;
other packages' items,
the linter's closure rule among them;
the owner's parked questions,
made ready to ask in `~/temp/agent/owner-questions-made-ready-2026-11-29/keep/questions.md`;
and the router-solicitation failure,
on a branch of its own.
Each fork reports the rounds it started;
this session reads each round's report and merges.

- `troubleshooting-ivpn-split-tunnel-rules-built-before-an-ipv6-route-send-ipv6-out-with-the-tunnels-source`:
  the VPN client's troubleshooting record,
  with a prototype and a draft the owner files or not.
  Its evidence is in a scratch folder that expires a day after its last change,
  `~/temp/agent/ivpn-split-tunnel-ipv6-masquerade-rule-names-interface-1-2026-11-29/keep/`.
- `troubleshooting-shelly-rebuilds-no-aur-package-built-against-kernel-headers-when-the-kernel-changes`,
  started at about 18:49:
  the record of the gap the owner named a defect of the AUR helper,
  with the helper's source read,
  a container run,
  the comparable tools,
  the ways the gap could be closed on this machine,
  and a draft.
  It files nothing and installs nothing.
  After its report is read:
  the ways go to the owner through the question tool
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "OpenSnitch's kernel module is rebuilt for the running kernel").
  Its evidence is in `~/temp/agent/opensnitch-ebpf-module-rebuilt-against-kernel-7.3.6-3-2026-11-29/keep/`,
  which expires the same way.

One Claude Sonnet read runs,
a same-vendor second pass,
of `cargo-shadow` `0.1.5-alpha.25`
(brief under `~/temp/agent/briefs-for-release-reads-written-2026-11-29/`,
review at `~/temp/agent/cargo-shadow-alpha-25-release-read-2026-11-29/keep/review.md`).

Seven rounds ended and merged between 18:15 and 18:54,
each with its report read whole:
the `mpm-shadow` read's answers (`a5861d0677`),
OpenSnitch's troubleshooting record (`71e311ef24`),
the gate image's download (`510a50cfbd`),
the hardware watcher's screen rule (`1d933464f2`),
the forced act's pin control (`cdda34f89f`),
the `cargo-shadow` read's answers (`70037b38d1`)
and the IPv6 repair unit (`67b1f002f5`).

A waiter reports the next round to end
(the rounds already read are listed in `~/temp/agent/rounds-read-by-the-coordinator-2026-11-29.txt`).

#### What the forks started, and what they left with its reason

Written 2026-11-29T19:07:12-05:00,
from the forks' reports.
The rounds running at any moment are listed by
`systemctl --user list-units 'pi-*' --state=running`,
and every brief's script is under `~/temp/agent/briefs-script-of-2026-11-29/`.

- The wrapper's follow-ups:
  five rounds
  (the guest step driver's signal control,
  the holder-scan script's load without a named backend,
  the two controls that want a whole `/proc`,
  and the split of `removal_entry.rs`),
  from `wrapper-follow-ups-of-2026-11-29-five-rounds.py`.
  Left,
  each on a decision:
  the twelve `rust/folder-uses-links` findings stand by "Merge red,
  untangle later" (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`,
  "Wiring uses merge with their findings unrecorded"),
  and the crate split untangles them;
  thirteen of the fourteen files over the line budget are in the crate's group folders,
  where a new sibling needs an allow-list line that waits for round 7's move or an owner exception
  (`doc/planning/cli-git-source-layout-target-tree.md`,
  the note of 2026-11-26T20:03:52-05:00).
- Other packages:
  nine briefs from `nine-rounds-outside-the-wrappers-rust-zfs-gate-image-linter-driver-suite-and-built-copies.py`,
  started by the unit `start-nine-rounds-outside-the-wrappers-rust-once-no-worktree-add-is-in-flight-2026-11-29`
  (log:
  `~/temp/agent/pi-runs/start-of-batch-of-2026-11-29-nine-rounds-outside-the-wrappers-rust.log`).
  The linter's closure rule has a measurement round and no fix round:
  no decided route builds it on the lock's nightly,
  upstream's fix is merged and unreleased,
  and the other routes are the owner's Dylint choice.
  The `RUSTUP_TOOLCHAIN` error rounds see is what the linter's README says of running its binary outside `mise run lint:monochromatic-lint`.
  The driver's wait-after-SIGKILL report already exists as issue 6651,
  so nothing was filed.
- The forced act,
  the day's unrouted follow-ups,
  the owner's parked questions and the router-solicitation failure:
  their forks had not reported when this was written.

#### The evening of 2026-11-29 from 19:30: the owner's answers, who merges, Pi first, and what runs

Written 2026-11-29T20:14:49-05:00.
The owner's words and each chosen option's text are in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
from "Four more parked questions" to its end.

What the owner decided,
and what each started:

- A push refused with GH009 keeps trying;
  a skipped closure rule gets an exit status by cause;
  the cleanup's tree rule stays as it ships.
  Rounds on the first two run
  (`git-policy-cli-a-push-github-refuses-with-gh009-is-tried-again-until-it-lands-and-every-other-hook-decline-stays-final`,
  `monochromatic-lint-a-run-that-left-the-closure-rule-out-for-a-missing-dylint-driver-ends-with-a-status-of-its-own`).
- Access times are on for the build folder's dataset since 19:31:16,
  and rounds run on the worktree add ended on silence and on removal by access time
  (`pi-shared-subagent-driver-a-worktree-add-is-ended-on-silence-and-never-while-it-shows-work`,
  `cargo-shadow-lean-removes-a-build-unit-whole-once-nothing-read-it-for-a-day-by-its-access-time`).
- The network stack goes to iwd alone,
  as a direction only:
  a design is written,
  read by a second model and put to the owner before anything on the machine changes.
- libndp with the address family set is installed once its round hands the package over;
  it takes effect at the next boot.
- Rule `DL3` now sends an external tool's diagnosed defects,
  quirks and workarounds to `doc/troubleshooting/` that turn.
- The Pi skill's description now fires before any subagent or fork is started.

Who merges.
A fork of the session reads and merges every round as it ends,
and writes one entry per round to `~/temp/agent/merge-owner-digest-2026-11-29/keep/digest.md`.
It returns after twelve merges or when its context is heavy;
the session then starts its successor.
The session merges no round while it runs.

Pi first.
The owner wrote "Use /pi-as-subagent more."
after the session had started Claude forks
for brief-writing,
routing and one whole investigation.
Such work goes to Pi rounds now,
briefed by a script the session writes;
a Claude fork is kept for merges with their scans,
releases and the owner's words,
and Claude Sonnet for gate reads and audits.
The brief scripts load their shared first part from
`~/temp/agent/briefs-script-of-2026-11-28/guest-memory-answers-four-rounds.py`,
which is scratch and expires a day after its last change:
it was touched at 20:12 on 2026-11-29,
and moving that part into the driver's package is owed.

What the evening's forks reported:

- Twenty-five rounds measure guest builds,
  every driver at once,
  on bigger sizes and with one rented build machine;
  ten were active at 20:06:52,
  the launcher refused two,
  and a unit starts again whatever has no run folder
  (`start-again-the-guest-build-measurement-rounds-the-launcher-refused-and-confirm-every-start.service`).
  A ranking round starts when all have ended.
  Their labels use the prefixes `ya` to `yx` and `yz`,
  which the trace scan's list now matches.
- The second-pass read of `cargo-shadow` `0.1.5-alpha.25` found one High,
  three Medium and six Low,
  at `~/temp/agent/cargo-shadow-alpha-25-release-read-2026-11-29/keep/review.md`.
  Its High:
  an unregistered copy of this repository whose only pin is its lock file at the copy's root
  still has its trees removed and its nightly retired.
  Three fix rounds are briefed and start from the unit
  `start-three-rounds-on-the-cargo-shadow-alpha-25-read-once-no-worktree-add-is-in-flight-2026-11-29.service`.
  The owner's condition for switching the cleanup service on is not met,
  because the read names removals that should not happen;
  the service stays off,
  and the dry run on the real folder was still running at 20:05.
- The wrapper's `0.6.1-alpha.57` read still runs.
- An audit on Claude Sonnet builds the ledger of troubleshooting records the session owes,
  at `~/temp/agent/audit-of-troubleshooting-records-owed-by-the-session-2026-11-29/keep/ledger.md`,
  and a fork starts Pi rounds for the ones already known.

Corrections the evening forced:

- Rented machines are counted by the lines of `mvm list --backend ovh` that hold `vCPUs`.
  The listing prints each name without `mvm-` in front,
  so the session's count of `^mvm-` lines read none while machines stood.
  At 20:10:12 two stood,
  with the prefixes `qr` and `qt`,
  each owned by a running round.
- Worktree adds overlapped again:
  one launcher issued twenty-five adds about twenty seconds apart,
  adds took up to eleven minutes,
  and the launcher's preflight refused two rounds because the wrapper's `--help` did not answer within ten seconds.
  The load average read 177 at 20:10.
  The add ended on silence is in flight;
  a round on the slow `--help` is briefed with this section.
- Several units each wait for no worktree add to be in flight and then start a batch.
  When the adds clear they start together,
  which is the overlap the wait was meant to prevent.
  Nothing serialises them yet.

#### What waits to start, and what stands, written 2026-11-29T20:24:10-05:00

Units that each start a batch once no worktree add is in flight:

- `start-three-rounds-the-libndp-package-the-iwd-alone-design-and-the-slow-wrapper-help-in-their-turn-2026-11-29.service`,
  the session's own,
  for the libndp package,
  the design of the move to iwd alone,
  and the launcher's preflight that refused a slow wrapper.
  It looks twice,
  forty-one seconds apart,
  starts only while at most sixty-one rounds run,
  and ends itself after three hours.
  Brief script:
  `~/temp/agent/briefs-script-of-2026-11-29/two-rounds-the-libndp-package-for-the-owners-install-and-the-design-of-the-move-to-iwd-alone.py`.
- `start-three-troubleshooting-record-rounds-once-no-worktree-add-is-in-flight-2026-11-29.service`,
  for the records on AppArmor's learning profiles,
  Dylint on a nightly,
  and OpenZFS access times.
  The fork that queued them found most of the known findings already recorded;
  its list is `~/temp/agent/audit-of-troubleshooting-records-owed-by-the-session-2026-11-29/keep/rounds-started-for-known-owed-records.md`.
- The unit for the three `cargo-shadow` fix rounds and the two for the guest-build measurements,
  named under "The evening of 2026-11-29 from 19:30".

None of these rounds was confirmed active when this was written.

Rented machines at 20:23:00:
four stood,
with the prefixes `qr`,
`qt`,
`ya` and `yg`,
and the round that owns each was active.

The overdue watch named two rounds,
the IVPN record's and the shelly record's.
Both were alive:
one in a link check through the browser,
one in a container build.
The watch ends at once while such a call is open,
so a command waits for both rounds to end and then starts it again.

The merge owner had merged six rounds by 20:23.
The cleanup service's question is parked in `doc/handover/questions-for-the-owner.md` until the dry run ends.

#### Spectacle, ZFS and the cache datasets, written 2026-11-29T21:00:00-05:00

The owner reported Spectacle slow to open and suspected the old NVMe behind zram.
The cause and the measurements are in
`doc/troubleshooting/openzfs-linkat-of-an-unnamed-temporary-file-waits-for-a-transaction-group-sync-so-qt-programs-stall-when-they-save.md`.
Five datasets that hold only caches have `sync=disabled` since 2026-11-29T20:57:22-05:00,
by the owner's answer recorded in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`.
The home dataset keeps `sync=standard`.

Open:

- Spectacle was removed at 2026-11-29T21:17:33-05:00 by the owner's choice,
  and LumineCapture took its keys,
  so the watcher waiting for the next Spectacle start
  (`~/temp/agent/spectacle-slow-while-zram-writes-back-to-the-old-nvme-2026-11-29/keep/where-spectacle-waits-after-sync-disabled-on-the-cache-datasets.txt`)
  has nothing left to record and ends by itself.
  What was done:
  section "Spectacle removed:
  LumineCapture for screenshots,
  OBS for recordings" of
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`.
- The record's upstream search and filing decision are not made;
  a round follows it.
- The second-pass read of the wrapper's `0.6.1-alpha.57` found one High,
  three Medium and four Low,
  at `~/temp/agent/git-policy-cli-alpha-57-release-read-2026-11-29/keep/review.md`:
  a worktree that once populated a submodule loses the submodule's own repository at the settle step.
  Its findings are not routed yet.
- The audit of troubleshooting records the session owes returned thirty-six entries,
  three owed and twelve partly covered,
  at `~/temp/agent/audit-of-troubleshooting-records-owed-by-the-session-2026-11-29/keep/ledger.md`.
  Rounds for those fifteen are not started yet.
- A second merge owner,
  a fresh agent on Claude Sonnet with its brief at
  `~/temp/agent/merge-owner-digest-2026-11-29/brief-for-the-next-merge-owner.md`,
  reads and merges rounds as they end;
  the first merged seven.

#### mvm's images and the VM builder's output move to the cache folder, written 2026-11-29T21:17:21-05:00

The owner's two answers and the session's narrowing are in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
under "Where mvm's images and the VM builder's output live".
Two rounds build them,
`mvm-cli-what-mvm-downloads-and-bakes-lives-in-the-accounts-cache-folder` and
`vm-builder-cli-build-output-goes-to-the-accounts-cache-folder-from-any-checkout`.

Open:

- Neither round may run a local guest,
  a rootful container build or the virt-manager Flatpak,
  so the libvirt path with the new folder,
  a real builder run and the Flatpak grant stay unexercised until someone runs them.
  Before the mvm round merges,
  read whether the loaded `libvirtd` and `virtiofsd` AppArmor profiles (complain mode on 2026-11-29) would refuse the new folder.
- After the builder round merges,
  the question of destroying `zpcachyos/nosnap/vm-builder-output` and `zpcachyos/nosnap/libvirt-images` goes to the owner;
  it waits in `doc/handover/questions-for-the-owner.md`.
- The image of 2026-03-31 stays in the main checkout's `output/` until then.

The first unit that started the queued batches waited for each batch's launcher unit to end,
and a launcher stays active for as long as its rounds run,
so four batches sat behind the first from 21:03 to 21:14.
The script now waits for each named round's unit or run folder:
`~/temp/agent/briefs-script-of-2026-11-29/start-batches-one-after-another-each-once-the-one-before-has-its-rounds-running.sh.txt`
(scratch;
its place is the driver package).

#### Password dialogs from a round's script, and what Spectacle's fix left, written 2026-11-29T21:36:27-05:00

- A measurement round's own script ran `systemd-run systemd-run --user ...` and tried again on each refusal,
  which put a password dialog on the owner's desktop eleven times on 2026-11-29.
  It is stopped;
  the record is
  `doc/troubleshooting/a-system-manager-request-that-needs-authorization-opens-a-password-dialog-on-the-owners-desktop.md`.
  A round builds a guard in the driver and the guardrail;
  whether polkit itself refuses such a request without asking is the owner's and not yet put to them.
- That round held two rented machines under one prefix.
  It was told to end its frozen arm and destroy that arm's machine;
  read the listing again before the turn ends.
- `sync=disabled` on the cache datasets holds,
  and the pool's syncs are seconds again under round load
  (0.22 to 3.41 s at 21:19:27),
  so a Qt save under the home dataset waits 0.3 to 3.4 s.
  A first sample of thirty seconds from 21:39:09:
  the pool took 3251 MiB of writes,
  89 percent of them to the build folder's dataset and 11 percent to home,
  and gave 16322 MiB of reads,
  76 percent of them from home;
  its syncs took 0.5 to 3.0 s.
  So the drive is busy with reads of home that the cache does not hold,
  and the next step is the cache's hit rate against that read rate;
  the ZFS cache still swings between 1.9 and about 18 GiB.
- The second merge owner stopped at its cap of ten merges;
  a third,
  a fresh agent on Claude Sonnet with the same brief,
  runs since about 21:32.
  Refused and kept off the read list:
  the IVPN record's round (two matches of the privacy count)
  and the model-selection round (a conflict in `doc/troubleshooting/typescript.md`).

#### What was started and what waits, written 2026-11-29T22:10:31-05:00

- libndp `1.9-1.2` with the address family set is installed since 2026-11-29T22:08:09-05:00,
  and NetworkManager was not restarted.
  What waits is the reading at the next boot;
  the record's section "Installed on this machine" says what to read.
- The design `doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md` is merged.
  A gate read on Claude Sonnet runs since about 22:08,
  brief and review under `~/temp/agent/gate-read-of-the-iwd-alone-design-2026-11-29/`.
  After it:
  a round folds its findings into the design,
  then the design's questions go to the owner.
- Two record rounds of the first batch were refused at their start at about 21:40,
  because the wrapper's `--help` took more than ten seconds under load
  (the defect the round `pi-shared-subagent-driver-a-wrapper-that-answers-slowly-under-host-pressure-is-not-refused-as-no-wrapper-at-all` is on).
  They were started again at 22:04:57.
- The round `git-policy-cli-a-failure-in-the-forced-acts-detached-child-is-printed-by-the-next-command-that-reads-the-slot`
  ended on a model error with two files uncommitted;
  it was resumed from its session at 22:05:32 with a note of what stands.
- Three rounds run past the usual length and are working
  (the linter's test-image round and the wrapper's two gate-container control rounds);
  a watch waits for them and then looks for overdue rounds again.
- The third merge owner runs since about 21:32.

#### Rounds that end on a member's size refusal, and typed context windows, written 2026-11-29T22:22:56-05:00

Three rounds ended on `400 "Context limit exceeded"` on 2026-11-29;
the cause is in
`doc/troubleshooting/pi-virtual-writer-run-ends-on-a-members-context-limit-exceeded-refusal-that-is-neither-handed-on-nor-retried.md`
and the owner's words on typed limits in the decision record's last section.
Started for it:
a round on the fallback plugin
(a size refusal goes to the next member and the bound is learned,
never typed),
a round on the driver
(a run goes on after Pi's compaction),
and a planning round that lists every typed window and how each would be read from its owner.
The owner chose the wider rule text:
`OLR` stands in `AGENTS.md` after `LQM` since 2026-11-29T22:33:03-05:00,
with "at build or run time" from their note.
The planning round's list was widened to every limit someone else owns,
the driver's typed pool sizes among them,
and its name changed to say so.

Also since 22:30:
three refused rounds were resumed from their sessions to merge `main` into their own branches
(the model-selection eight-packages round,
the 6319 real-child control round and forced-act round 5);
the compaction-control round is resumed the same way once the 6319 branch is on `main`;
a fourth merge owner on Claude Sonnet runs,
with its notes at the end of `~/temp/agent/merge-owner-digest-2026-11-29/keep/digest.md`.

#### A resume that did not start, and the starter that said it had, written 2026-11-29T22:35:23-05:00

The round resumed after its model error did not start at 22:12:45:
the batch's `sessionOf` held a whole path,
and the launcher wants the finished run's folder name alone.
The starter script reported it as started,
because it took the first run's folder for a start.
Both are mended:
the two resume batches name runs by folder name,
and new starts use
`~/temp/agent/briefs-script-of-2026-11-29/start-batches-in-turn-and-say-which-rounds-did-not-start.sh.txt`,
which counts a round as started only when its unit is active or it gained a run folder,
and prints `FAILED TO START` for a start that left a failure log.
The record queue and the three fix rounds were started by the older script,
which is right for a round's first run.
Read each start unit's log before saying a round runs.

#### The night of 2026-11-29 to 30: what an open question cost, and what was started at 02:00, written 2026-11-30T02:06:18-05:00

Unapproved and non-final;
the session wrote it.

From 23:00:03 on 2026-11-29 to 01:55:43 on 2026-11-30 the session waited in the question tool
for the owner's answer on the cleanup service.
A question there stops the session until it is answered:
in that time nothing was merged,
no ended round was resumed,
and the overdue watch's lines of 23:37:10 were acted on by nobody.
So from here the session starts a merge owner and every restart before it opens a question,
and questions that can wait are kept for when the owner is present.
Whether that becomes a rule is one of the questions that wait.

What the owner answered,
and what was found beside it:

- The cleanup service stays off until a fixed release passes
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section "The cleanup service stays off until a fixed release passes").
  Its third fix round still runs;
  a script of that round's own making looped at full use of one processor thread from 22:06:51 to 01:57:14,
  and the session ended that one process and left the round a note.
- The same section holds a correction to the question:
  the pool's available space fell 287.23 GiB between 18:49:52 and 23:49:53,
  and had risen by about 22 GiB at 01:59:29,
  with the pool 61% full.
  Which dataset grew and what wrote it is not known.
  The session first wrote that the home dataset's hourly snapshots held it;
  that was a reading of dataset figures that count a reflink copy at full size,
  corrected at 2026-11-30T02:11:43-05:00 in the record and by a note to the round.
  `zfs-space-guard` deletes home's oldest hourly snapshots above 85%.
  The round
  `troubleshooting-homes-hourly-snapshots-hold-what-rounds-write-and-delete-so-one-evening-took-287-gib-of-free-space`
  (its name carries the first reading)
  measures which dataset grew,
  and a command waits on the pool reaching 75%.

What was started between 01:57 and 02:05:

- A fifth merge owner on Claude Sonnet,
  with an ordered list at the end of `~/temp/agent/merge-owner-digest-2026-11-29/keep/digest.md`:
  34 ended runs were unread at 01:55,
  the two fixes for a member's refusal for size and their planning page among them.
- Two rounds that ended on `400 "Context limit exceeded"` were resumed from their sessions at 01:59
  (the removal's order asks the act;
  the submodule registration),
  and both ended again at their first request;
  the next section says why and what mended it.
  Five rounds in all have ended that way.
- The gate read of the design that moves the workstation to iwd alone returned seventeen findings,
  two of which block a yes;
  the round `planning-the-move-to-iwd-alone-is-revised-against-its-gate-read-finding-by-finding` answers each in the design.

What is known and not yet routed:

- `watch-overdue-pi-runs` looks for a run folder without the leading `pi-` of the unit's name,
  so a round whose own name begins `pi-` is printed as "no feed yet;
  no run folder named ...",
  and its open call is never timed.
  It is the driver's defect and goes to a round.
- The daily update of 2026-11-30 committed the lock at 01:47:28 (`25d45433e1`);
  its checks were still running at 02:05 and had printed many `lint:types` failures.
  They are read against the day before when the unit ends.

Rented machines:
10 stood at 02:04:49,
each prefix with one running round that owns it.

Questions that wait for the owner's next presence:
the VM builder's two datasets (ready);
the polkit rule the guard round drafted (after its merge);
the planning page's questions on typed limits (after a gate read);
the iwd design's questions (after its revision);
where rounds keep bulk data (after its round);
and the rule on opening a question.

#### A merged Pi plugin change was not what runs loaded, and every plugin was rebuilt, written 2026-11-30T02:25:34-05:00

Unapproved and non-final;
the session wrote it.

Pi loads each plugin from the built file in the main checkout that its `package.json` names under `pi.extensions`,
and a merge does not rebuild it.
The fix for a member's refusal for size merged at 02:10:41 on 2026-11-30 (`d4d72a0c5a`) and changed nothing a run did:
the two rounds resumed at 01:59 and again at 02:14 ended at their first request both times,
on a built file dated 2026-11-27.
The session rebuilt that plugin at 02:16:39,
and the same two rounds,
resumed at 02:18,
stood at 33 and 12 turns with no error at 02:25.

The owner's words at about 02:21:
"Okay.
Please rebuild everything outdated.
In the future we'll have a more automatic solution."
All seventeen plugin packages were rebuilt between 02:22:10 and 02:23:39;
thirteen built files changed,
every build ended with status 0,
every new file loaded,
and one start of Pi afterwards reported no plugin that failed to load.
The decision record of 2026-11-29 has the list,
the checks and the way back
(section "Every outdated Pi plugin is rebuilt in the main checkout").

That round landed as `9e41664fe0` at about 03:10 on 2026-11-30.
By its report the driver now brings every plugin's built file up to date when a run starts,
and `mise run //package/pi-shared/subagent-driver:refresh-pi-plugins` does the same by hand.
What a person's own Pi session loads between a merge and the next run's start is one of its two questions for the owner.
Not yet seen at work:
at the next merge that touches `package/pi-plugin/`,
read after the next run's start that the built file changed,
and until that has been seen once keep the hand command in mind.

The fix in the driver for the same refusal
(a run goes on after Pi's compaction)
had not merged at this writing;
the driver runs from source,
so its merge needs no build.

#### What the fifth merge owner merged, and what was started at 02:30, written 2026-11-30T02:29:10-05:00

Unapproved and non-final;
the session wrote it.
Every check on a merged round is as that round reported it.

The fifth merge owner made ten merges between 02:06 and 02:26 on 2026-11-30:
the eight-packages model-selection round (`3e543ecb7d`),
the 6319 real-child control (`f1dc7a3d0e`),
forced-act round 5 (`dd13bfda0e`),
the detached child's receipt line (`395314a8d1`),
the fallback plugin's fix for a refusal for size (`d4d72a0c5a`),
the planning page on typed limits (`d22aa6d8ee`),
the driver's guard against requests to the system service manager (`4528dc628a`),
the driver round on a wrapper that answers slowly (`b3c83e68cc`),
and two records (`f34de1a1c2`,
`557dd0b969`).
It refused one:
the driver's fix that lets a run go on after Pi's compaction conflicts with `main` in the record of the refusal,
which the plugin's round had rewritten a minute before.
That round was resumed at 02:28 to merge `main` into its branch.

Twenty-one ended runs were unread when it stopped.
A sixth merge owner on Claude Sonnet was started at about 02:30 with its order in the digest,
and with one duty more:
to name at the top of its final message every merge that touches `package/pi-plugin/`,
so the session rebuilds that plugin.

Two pages that end on questions for the owner were merged,
and each has a gate read on Claude Sonnet started at about 02:30,
its review to be written under `~/temp/agent/`:

- `doc/planning/every-typed-limit-someone-else-owns-in-the-pi-packages-and-how-each-would-be-read-from-its-owner.md`,
  five questions
  (`gate-read-of-the-typed-limits-planning-page-2026-11-30/keep/review.md`);
- `doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md`
  (`gate-read-of-the-polkit-rule-proposal-2026-11-30/keep/review.md`).

Neither goes to the owner before its review is read and its findings are folded in by a round.

The session's ruling on numbers the fifth merge owner asked about:
the windows,
output caps and shares typed in the fallback plugin's `verify-*` files describe stand-in members the verifier invents,
so rule `OLR` does not reach them;
they are a finding under rule `MGN`,
to route,
and held no merge.

Rented machines:
9 stood at 02:20:08,
each prefix with a running round that owns it,
by the merge owner's count;
the session's own watch for a prefix without a running round has run since 02:12.

#### What was found and started between 02:50 and 03:00 on 2026-11-30, written 2026-11-30T02:57:14-05:00

Unapproved and non-final;
the session wrote it.

- **Where the free space went.**
  The round on it ended at 02:50:27 and names the wrapper's ignored-state copy:
  101 distinct image files of a 3.97 GB VM image into new worktrees between 19:00 and 23:00,
  95 of them at full size,
  and no share of what the pool lost is computable from those counts.
  Note added 2026-11-30 by the round `planning-the-free-space-page-is-corrected-against-its-third-gate-read-and-its-question-is-withdrawn`,
  from the third gate read of the round's page:
  these lines read "48 copies ... 177.3 GiB,
  61.7 percent of what the pool lost,
  by its report",
  48 being the difference of two directory counts and not a count of copies,
  177.3 GiB that count times the image's apparent size,
  and the pool's net fall holding five prunings of unrecorded size.
  The session moved the image into the VM builder's cache folder at 02:54:48
  (decision record of 2026-11-29,
  "The old VM image is moved out of the checkout",
  the session's pick with the veto open).
  The round's record and proposal are unmerged;
  its three questions for the owner wait for a gate read.
- **The wrapper's copy.**
  The round `git-policy-cli-an-ignored-state-copy-that-cannot-finish-stops-costing-and-never-takes-what-another-file-system-holds` was started at 02:55.
- **A run can power the machine off.**
  The gate read of the polkit proposal found that `reboot`,
  `poweroff`,
  `halt` and `shutdown` are links to `systemctl`,
  that the driver's guard stands in for `systemctl` and `systemd-run` only,
  and that the login manager's policy answers yes with no dialog to a power-off or reboot from the active session.
  The session read the same in the guard's source.
  Nothing shows a run has done it.
  The round `pi-shared-subagent-driver-a-run-cannot-power-the-machine-off-reboot-it-or-put-it-to-sleep` was started at 02:55;
  merge it ahead of other work when it ends.
- **The polkit proposal is not ready for the owner.**
  Its gate read
  (`~/temp/agent/gate-read-of-the-polkit-rule-proposal-2026-11-30/keep/review.md`)
  has sixteen findings,
  five of which block:
  the helper's test would not have matched the requester of the 2026-11-29 incident,
  the helper cannot start under polkitd's AppArmor profile as read,
  and the rehearsal cannot pass as written.
  A round to revise the page is owed.
- **The daily update of 2026-11-30 ended `failed` at 02:49:01.**
  The repository toolchain group landed (`25d45433e1`).
  The dependency locks group committed nothing:
  `pnpm install` stopped on a peer conflict,
  luma.gl 10 against deck.gl 9.4.
  Of 268 package checks,
  26 failed before the update and the same 26 after;
  the day before it was 41 and 43 of 266.
  The round `monorepo-task-the-daily-updates-dependency-group-lands-what-can-move-when-one-family-of-packages-cannot` was started at 02:55.
  The journal is at `~/temp/agent/daily-update-of-2026-11-30-journal.txt`.
- **The sixth merge owner** made ten merges between 02:28 and 02:49,
  the driver's fix for a refusal for size among them (`e0dbf4d325`),
  and named no plugin to rebuild.
  A seventh was started at about 02:52,
  with the cargo-shadow round first because the next alpha waits on it.
  Three rounds whose branches conflict with `main` were resumed at 02:50.
- Rented machines:
  12 stood at 02:45:01,
  each prefix with a running round that owns it.

#### What the seventh merge owner merged, the rulings, and what was started by 03:40, written 2026-11-30T03:28:52-05:00

Unapproved and non-final;
the session wrote it.
Every check on a merged round is as that round reported it.

Ten merges between 02:55 and 03:21 on 2026-11-30:
the cargo-shadow fix for a path on a file system that is not mounted (`9730180a81`),
the two rounds resumed after a refusal for size (`59f463c545`,
`81e4b6ba9f`),
the record and proposal on where the pool's free space went (`b0dcc80a57`),
the plugin built-files round (`9e41664fe0`),
the iwd design as revised against its gate read (`126958ce93`),
the alpha-57 four-lows round (`a5a7852e1a`),
the nested-namespace lock control (`b184ebed83`),
the driver round that ends a worktree add on silence (`2248224eab`),
and one record (`59957f9788`).
No merge touched a plugin's folder.
The session ran the driver's type check over `main` at 03:26,
because two of those merges edit the launcher,
and it ended with status 0.

Rulings the session gave,
written into the merge owners' digest:

- A guest round's branch may carry the labels of machines that round destroyed,
  as the label rule already says;
  a scan finding of that class alone does not refuse a merge when a fresh scan names no machine that is alive.
  A test's own made-up constant does not refuse either.
  Seven guest-build measurement rounds and the removal-resume guest arm,
  refused on such findings,
  go to the next merge owner again.
- The OVHcloud record's merge (`54145189ac`) stands.

Started since:

- An eighth merge owner at about 03:35.
- Forced-act rounds 6 and 8 and the alpha-57 branch-pushed round,
  resumed at 03:27 to merge `main` again;
  each conflicted with merges made after its round ended.
- The release of `cargo-shadow` `0.1.5-alpha.26`,
  which the owner's answer on the cleanup service waits on:
  its dry run on GitHub was dispatched at about 03:30
  (`mise run //package/cargo-shadow/cli:release -- --dry-run 0.1.5-alpha.25 0.1.5-alpha.26 <note>`;
  the note is bounded at 200 characters,
  which the first try exceeded).
  After the dry run:
  the same command without `--dry-run`,
  then `release:wait`,
  then the dry run of `lean run` on the real build folder in its own unit,
  then a second-pass read on Claude Sonnet.
- Gate reads on Claude Sonnet of the revised iwd design
  (`~/temp/agent/second-gate-read-of-the-iwd-alone-design-2026-11-30/keep/review.md`)
  and of the free-space record and proposal
  (`~/temp/agent/gate-read-of-the-free-space-record-and-proposal-2026-11-30/keep/review.md`),
  the second with the question of whether the image copies were real space or shared blocks put first.
- Two rounds revising the typed-limits page and the polkit proposal against their gate reads,
  running since 03:05.

Owed and not started:
a gate read of the plugin round's two questions;
the comparison of the daily update's 26 failing checks with the open issues;
routing the merge owners' ready-to-hand lists.

Rented machines:
11 stood at 03:17:56,
each prefix with a running round that owns it.

#### What came back between 03:40 and 04:05 on 2026-11-30, and what it started, written 2026-11-30T04:04:32-05:00

Unapproved and non-final;
the session wrote it.
Every check on a merged round is as that round reported it.

- **`cargo-shadow` `0.1.5-alpha.26` is released** (published 03:32:57),
  and its dry run on the real build folder runs in the unit `cargo-shadow-alpha-26-lean-dry-run-2026-11-30`
  (log `~/temp/agent/cargo-shadow-alpha-26-lean-dry-run-2026-11-30.log`;
  a command waits on its end and counts the two named trees).
  Its second-pass read names two removals that should not happen,
  in fault states this account does not hold today,
  so the third part of the owner's condition does not hold and the service stays off.
  The question to ask again is written at the top of `doc/handover/questions-for-the-owner.md`.
- **The image copies were real space.**
  The gate read of the free-space record made one copy with the wrapper's call sequence:
  `allocated` rose 3,744,153,600 bytes and `bclonesaved` did not move.
  Its reading of why:
  each encrypted dataset has its own master key,
  so OpenZFS refuses a clone across them.
  The record's headline share (61.7 percent) does not hold as written:
  the snapshots caught 101 distinct image files,
  95 at full size,
  against a net fall that includes five prunings.
  A round revises the record and the proposal against that read
  (`troubleshooting-the-free-space-record-and-its-proposal-are-revised-against-their-gate-read-finding-by-finding`,
  started 04:00).
- **The eighth merge owner** made ten merges between 03:38 and 03:53:
  six guest rounds under the label ruling,
  the two revised planning pages (typed limits `2c0b6b711c`,
  polkit proposal `d340f3fb23`),
  forced-act round 6 and the alpha-57 branch-pushed round.
  It named no plugin to rebuild.
  The round that stops a run from powering the machine off ended at 03:55:07,
  two minutes past that owner's cap;
  a ninth merge owner,
  started at about 04:05,
  merges it first.
- **A ruling of the session's was too strict and is corrected.**
  The note of 03:35 refused a region's name beside a machine's label;
  the rule the project keeps allows a region's public name anywhere,
  and the label of a machine that no longer exists whichever round rented it.
  What refuses is the label of a machine alive at the merge,
  an address,
  a provider's identifier,
  a project or account name,
  or a key.
- **A branch on the public remote names machines that were alive.**
  The forced-act drivers round committed a whole listing of rented machines,
  two of other rounds alive at 03:53,
  and pushed it before any scan.
  It is not merged.
  The scan that would have caught it lives in scratch and runs only at the merge;
  the round `mvm-cli-a-guest-rounds-branch-is-scanned-for-traces-of-rented-machines-by-a-repository-tool-before-it-is-pushed`,
  started 04:04,
  makes it a repository tool a round runs before it pushes.
- **The driver's unit suites are red on `main`**,
  by the power-off round's report,
  since the plugin refresh reached the launcher;
  runs start all the same.
  The round `pi-shared-subagent-driver-the-unit-suites-pass-again-on-main-after-the-plugin-refresh-reached-the-launcher` was started at 04:04.
- **Second gate reads on Claude Sonnet** of the revised typed-limits page and the revised polkit proposal were started at about 04:05,
  beside the one of the iwd design started at 03:38.

Rented machines:
7 stood at 03:53:42,
each prefix with a running round that owns it.

#### What came back between 04:05 and 05:00 on 2026-11-30, and what it started, written 2026-11-30T04:56:52-05:00

Unapproved and non-final;
the session wrote it.
Every check on a merged round is as that round reported it.

- **A run can no longer type the machine off.**
  The guard for `reboot`,
  `poweroff`,
  `halt` and `shutdown` merged as `6afc306da3` at 04:06:52,
  and a round started at 04:08:47 has the six stand-ins in its guard folder.
  A program a run writes that calls the login manager on the bus is not stopped by a stand-in;
  the polkit proposal's revision weighs the stronger means.
- **The ninth merge owner** made ten merges between 04:06 and 04:22 and refused none:
  the guard,
  the seven guest rounds the owner before it had refused,
  forced-act round 8 (`d9960a0ab2`),
  and the wrapper's ignored-state copy round (`059db1f982`).
  The branch that had named two machines alive at 03:53 merged as `c583988880` once a fresh scan named none alive.
  It named no plugin to rebuild.
- **The tenth merge owner**,
  started at about 04:45,
  had merged two rounds by 04:53 by `git log`:
  the driver's unit suites (`f44ddee4c0`) and the revised free-space record and proposal (`e874184f81`).
  Its own account is owed when it ends.
- **Three second gate reads on Claude Sonnet came back,
  and no page is ready for the owner.**
  Each is a same-vendor second pass.
  - The iwd design:
    one finding blocks,
    twelve more to mend before asking.
    The three gravest each end with no network and were run in the reader's container:
    the command list cannot be run again after the way back has fired,
    the hand undo has no reinstall once the packages are gone,
    and the offline reinstall fails after an orphan cleanup.
    Third revision round,
    started 04:07:
    `planning-the-move-to-iwd-alone-is-revised-against-its-second-gate-read-so-no-order-of-its-steps-leaves-the-machine-without-a-network`.
    The reader's stand-in at iwd's path attached this machine's `iwd` AppArmor profile in complain mode inside its container;
    every audit log file from 03:38 on holds no line that names `iwd`.
  - The polkit proposal:
    four findings block.
    The rule the page picks leaves the login manager's `-multiple-sessions` and `-ignore-inhibit` action names unhandled,
    the separate account does not separate because polkit finds the session by control group,
    and a unit closed off from the system bus cannot run `ssh` or `newuidmap`.
    Third revision round,
    started 04:37,
    rehearses each option in a local,
    active session on one rented machine:
    `planning-how-a-run-is-kept-from-asking-the-system-for-anything-is-settled-by-a-rehearsal-in-a-real-active-session`.
  - The typed-limits page:
    three findings block.
    Its second question recommends lowering a provider's run count from a refusal,
    which the owner pushed back on;
    its third calls a decided disagreement drift.
    Third revision round,
    started 04:37:
    `planning-the-typed-limits-page-is-revised-against-its-second-gate-read-and-asks-only-what-no-record-answers`.
  The reviews lie in scratch under `~/temp/agent/second-gate-read-of-*-2026-11-30/keep/review.md`;
  each revision round copies its review into its page's evidence folder.
- **The earlier merge owners' lists are being routed**:
  the round `handover-every-item-the-merge-owners-left-ready-to-hand-on-2026-11-29-and-30-is-shown-done-or-given-an-issue`,
  started 04:24,
  shows each item done,
  matches it to an open issue,
  files one,
  or sets it under a heading for the owner.
- **The hardware watch** ended its eight-hour wait at 04:39 by its own bound with no attested line,
  and waits again.

#### Public branches name two rented machines that stand, measured and rewritten 2026-11-30T05:09:15-05:00

Unapproved and non-final;
the session wrote it.
It corrects what the session told the owner at 04:25,
that every label in the merged guest rounds belongs to a machine that no longer exists,
and it replaces this page's first account of 05:00,
which counted `main` alone and supposed the merge scans had missed a label.

- **Measured from 05:03:18 to 05:07:05 over all 466 branches on the public remote.**
  For each of the eight machines standing,
  the refs and files that hold its name as a whole word were counted
  (`git grep --only-matching --word-regexp --fixed-strings`,
  printing a two-letter prefix and counts;
  script `~/temp/agent/briefs-script-of-2026-11-29/count-standing-machine-names-across-every-remote-ref.sh.txt`).
  The machine of prefix `yq` is named in 15 branches,
  140 files in all:
  6 on `main`,
  104 in its own round's branch,
  the rest in branches that carry `main`'s six files or another round's listing.
  The machine of prefix `yg` is named in 1 branch,
  its own round's,
  in 1 file.
  The other six are named in none.
- **What a line holds.**
  The six files on `main` are whole listings of the project's rented machines that three guest rounds kept as evidence
  (`*-list-before-create.log.txt`,
  `*-list-after-destroy.log.txt`,
  `guest-list-after-destroy.log.txt` under `doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/`).
  A listing line holds a label,
  a state,
  a size and a region,
  and no address.
  The two rounds' own branches were scanned at 05:11 with the scratch scan,
  its per-class counts read and no match printed:
  in each,
  0 addresses of either kind,
  0 identifiers of the provider's two shapes,
  0 provider host names,
  0 lines of key material and 0 key names;
  100 added lines of the `yq` round's branch and 1 of the `yg` round's name a standing machine.
- **Names are used again.**
  The `yq` round's branch logs 12 creates under 3 machine names.
  In `main`'s guest evidence the seven standing prefixes have 7,
  3,
  3,
  3,
  4,
  1 and 2 distinct labels.
  So a label that was gone when a branch merged is alive again at a later arm,
  and every count of 0 here is a reading of one moment.
  Two measurements at 05:10 bear on the merge scans.
  The scratch scan,
  given one of `main`'s six listings as its control lines and the standing name as live,
  ended with status 1 and `lines naming a live machine: 1 of 1 live`,
  so it finds such a label when the name is among the live names it is handed.
  And in the `yq` round's own branch,
  4 destroy logs and 8 create logs hold the standing name,
  all first committed at 03:42:44:
  that name was destroyed at least once before then and stands now,
  so it was created again.
  Whether the name was gone at the minute of each merge cannot be measured any more:
  no listing of those minutes was kept.
- **The larger carrier is a round's own evidence**,
  committed and pushed while its machine stands:
  a commit pushes at once here,
  and a round commits before its next step.
- **What was done by 05:10.**
  The seven running guest rounds each have a note:
  a listing kept as evidence holds only the round's own prefix's lines,
  listings already committed are rewritten by a new commit,
  and no machine name is used twice.
  The `yq` round is also asked to destroy the machine it holds when its current arm has ended.
  The tenth merge owner was told to run the direct count before each guest merge and to refuse on any count above 0.
  The round that makes the scan a repository tool has both notes,
  with two candidates to weigh:
  evidence that never holds a whole label,
  or a create that refuses a name any ref already holds
  (`mvm-cli-a-guest-rounds-branch-is-scanned-for-traces-of-rented-machines-by-a-repository-tool-before-it-is-pushed`).
  Nothing on any branch was rewritten:
  a label stays in the public history whatever a new commit does.
- **A command waits** until `main` names a standing machine of another prefix,
  or no machine of the seven guest prefixes stands
  (`~/temp/agent/briefs-script-of-2026-11-29/wait-until-main-names-another-standing-machine-or-the-guest-rounds-machines-are-gone.sh.txt`,
  bounded at under six hours).
  Owed when the guest rounds' machines are gone:
  the count over every branch once more,
  its result in this page,
  and the owner told.
  Until then the matter is open.

#### The owner's four answers at about 05:22 on 2026-11-30, and what they started, written 2026-11-30T05:26:11-05:00

Unapproved and non-final;
the session wrote it.
The answers are in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Four answers of 2026-11-30 at about 05:22".

- **Questions are asked when they are ready.**
  The owner declined a rule on when a dialog may open:
  "This is actually intentional.
  I trust you enough that you asking me at the risk of stalling the session is good."
  This withdraws the note of 02:06 in this page that held questions until the owner is present.
- **The cleanup service stays off**,
  on the same three parts,
  now for `cargo-shadow` `0.1.5-alpha.27`
  (published after the fix round's merge `ee4e305fcd`).
  Its dry run on the real build folder runs in the unit `cargo-shadow-alpha-27-lean-dry-run-2026-11-30`,
  started 05:25:31,
  log `~/temp/agent/cargo-shadow-alpha-27-lean-dry-run-2026-11-30.log`;
  a command waits on its end.
  Owed:
  a Claude Sonnet read of the release,
  the install,
  then the timer on when all three parts hold,
  or the owner asked again.
- **`zpcachyos/nosnap/vm-builder-output` is destroyed**,
  at 05:24:32,
  after a look that found it empty.
  Owed:
  a round that takes it out of the wrapper's coverage list,
  its tests and the sanoid runbook.
- **`zpcachyos/nosnap/libvirt-images` is kept.**

#### Two evidence files listed the home folder's own folders on the public remote, written 2026-11-30T05:43:09-05:00

Unapproved and non-final;
the session wrote it.

- **What reached the remote.**
  The round that revised the free-space record committed two listings of the whole home folder to depth three,
  `du-whole-home-depth3-at-autosnap_2026-11-30_01-00-30_hourly.tsv` and `..._05:00:07_hourly.tsv`,
  in the folder beside
  `doc/troubleshooting/worktree-adds-copy-a-git-ignored-disk-image-into-the-hourly-snapshotted-home-dataset.md`:
  460 and 482 lines,
  folder names and sizes,
  no file name and no content,
  48 first-level folders that are not this project's and the folders one level below them.
  Its brief said such names stay out of what it writes.
  The branch was pushed at 04:27:37 and merged as `e874184f81` at 04:52:33;
  the tenth merge owner noticed the listings while writing its digest.
- **What was done.**
  Commit `3ffd4a2ca9` at 05:40:14 reduced both files to the rows of `Monochromatic`,
  `temp` and `temp/agent`,
  the home folder's total and the snapshot's root (40 lines each),
  and the evidence README says so;
  the record's recomputed figures are unchanged.
  Every merge owner from the eleventh on counts,
  before each merge,
  added lines that list folders of the home folder outside this project,
  and refuses a listing that holds any.
- **What still holds the whole listings**,
  counted at 05:41:
  89 commits of `main`'s history,
  the tips of 5 merged and 3 open branches on the remote,
  and the tag `monochromatic-cargo-shadow-v0.1.5-alpha.27`.
  The repository is public with 5 forks.
  `main`'s branch protection forbids a forced push,
  and `git-filter-repo` is not installed.
- **The owner's answer,
  at about 05:47:**
  "Leave history"
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "The home folder listings that reached the public history").
  No history is rewritten.
  The merged branches whose tips hold a listing are deleted from the remote,
  and the open ones take the reduction at their next merge of `main`.
- **Another finding of that owner's stretch:**
  the repository's scan command ends with status 2 under the Git wrapper when run through its `mise` task;
  the round `mvm-cli-the-scan-of-a-branch-runs-under-the-repositorys-git-wrapper-and-knows-every-rounds-prefix`
  was started at 05:42,
  and merge owners run the scan by hand from the root meanwhile.

#### "Can we parallelize better?": what was measured and what changed, written 2026-11-30T05:58:41-05:00

Unapproved and non-final;
the session wrote it.
The owner asked at about 05:50 on 2026-11-30.

- **Measured at 05:54,
  with ten Rust compiles running:**
  19 rounds running;
  the share of the last minute in which some task waited was 1.86 percent for CPU,
  0.02 percent for memory and 2.26 percent for I/O;
  18.3 GiB of memory available.
  The machine does not bound the rounds,
  and `doc/handover/agents-at-once-on-this-machine.md` sets no cap on the new drive.
- **Three steps are serial.**
  The session writes every brief itself.
  One merge owner works at a time:
  for 38 rounds that ended since 02:00,
  the wait from a round's end to its merge had a median of 15 minutes and an upper quartile of 36,
  the longest 115;
  `main` took 23,
  17,
  16 and 7 merges in the hours from 02:00 to 05:54 (first parent only).
  And four of the 26 build-measurement rounds still run,
  so the build routes cannot be ranked again yet.
- **The supply of work in the packages the session answers for** (the wrapper,
  the driver,
  `mpm-shadow`,
  `cargo-shadow`,
  and `mvm` for the guests):
  86 open issues that nothing blocks and no round was briefed on,
  counted by title among the 2,000 newest open issues
  (`~/temp/agent/in-scope-open-issues-for-brief-writers-2026-11-30.json`,
  scratch).
  The tracker holds 5,136 open issues,
  677 of them labelled `ready-for-agent`,
  of which about ten name those packages;
  the rest are other packages',
  which the owner has kept this session off.
- **What changed.**
  Eight rounds triage those 86 issues against `main` and write a brief for each one a round can take
  (batch `eight-rounds-that-triage-open-issues-and-write-the-briefs-for-them`,
  started 05:57);
  they write the brief's text under `doc/handover/briefs-written-by-rounds-2026-11-30/`,
  and the session reads each,
  wraps it with its own script and starts it;
  a brief that rents a machine or reaches a destructive path is still the session's own.
  The merge owner's brief has no cap of ten any more,
  and a brief for checkers that read and write a verdict without merging stands at
  `~/temp/agent/merge-owner-digest-2026-11-29/brief-for-a-checker-that-reads-and-does-not-merge.md`,
  for the hours when several rounds end at once:
  several checkers,
  one lander.
  A Claude Sonnet agent sorts `doc/handover/questions-for-the-owner.md` into questions ready to ask
  (`~/temp/agent/questions-for-the-owner-triaged-2026-11-30/keep/ready-to-ask.md`).
  `mpm-shadow` `0.2.7-alpha.29` is being released with the merged fixes of the alpha.28 read
  (log `~/temp/agent/mpm-shadow-alpha-29-release-2026-11-30/keep/log.txt`).
- **Not done,
  and why.**
  Two merge owners in one checkout:
  both would merge in the main checkout's one working tree.
  A second route for pushes to `main`:
  not tried on a public branch.

#### What happened between about 06:00 and 07:30 on 2026-11-30, written 2026-11-30T07:31:15-05:00

Unapproved and non-final;
the session wrote it.
The owner's answers of this stretch are in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
the sections dated 2026-11-30 at about 06:00,
06:25 and 07:25.

##### Three faults on `main` that rounds' merges caused, and what stands against each

- **A package without its lock entry.**
  Merge `2d88ede193` added `package/pi-plugin/refresh-before-load` with no change of `pnpm-lock.yaml`;
  every workflow that installs with `--frozen-lockfile` failed,
  first the release dry runs of `pnpm-shadow` and `search-shadow`.
  Mended as `67603bd2a5` (one importer block).
  Record:
  `doc/troubleshooting/pnpm-frozen-install-validation-drift.md`,
  "A merged package without its importer,
  2026-11-30".
  Against it:
  a paragraph in the rules every Pi brief carries,
  a check in the merge owner's brief,
  and issue 6743 for a check in code,
  whose place (the driver,
  the wrapper or a workflow) is not decided.
- **A lint rule turned off.**
  Merge `cffc465926` carried a block that turned two line-break rules off for brief files.
  Taken out as `eb4fba2016`,
  which also renamed the forty-three brief files from `.brief.md` to `.brief.txt`;
  the cause was the session's own format,
  a field-per-line form in files named as Markdown.
  Against it:
  the merge owner refuses any branch that changes lint configuration,
  and the rounds still writing briefs were told by a note in their inboxes.
  The merge owner notes that a new Rust package's `Cargo.toml` carries a `[lints.clippy]` table,
  so that refusal as written also stops a branch that adds a crate:
  the session reads such a branch itself.
- **The guard changed under running rounds.**
  A run's stand-in links point at `package/pi-shared/subagent-driver/src/system-manager-guard-stand-in.ts` in the main checkout.
  Merge `e5082d47a9` (07:15:33) changed that file,
  and the twenty-four rounds then running logged 1,918 refusals between 07:15:35 and 07:28:10,
  among them `systemctl --user show app.slice`;
  one round reported running its commands without a scope afterwards.
  Reverted as `21b7a11d62`;
  no refusal since 07:28:10.
  The revert's message is Git's default one;
  the reason is this entry.
  Against it:
  the merge owner refuses a branch that touches a file running rounds execute from the main checkout,
  and a round fixes what a run executes at arming and lands the reverted change again
  (`pi-shared-subagent-driver-a-runs-stand-ins-are-fixed-when-it-is-armed-so-a-merge-never-changes-a-running-rounds-guard`,
  started 07:30).
  Until it merges,
  the two `cargo-shadow` tests that fail inside a round stay red there.

##### A provider's server errors ended three rounds

Three writer rounds ended between 06:24 and 06:39 on `500 "Error from inference backend: 500 Internal server error"` after Pi's retry gave up at eight attempts.
Read from their session files (member,
stop reason and counts only):
every error entry is the member `synthetic/hf:deepseek-ai/DeepSeek-V4.1-Flash-1017`,
101 of 170,
144 of 256 and 159 of 362 assistant entries.
The virtual writer moves on before output for a 429,
a 503,
Cloudflare's 520 to 526 and an unreachable member,
and not for a plain 500.
All three were resumed under their own names with their sessions at 06:49;
the `cargo-shadow` one has ended and was the merge reverted above.
A fix round runs
(`pi-plugin-rate-limit-fallback-a-members-server-error-before-output-moves-the-request-on-and-the-member-is-passed-over-for-a-while`).
Until it merges,
any writer round can end the same way,
and is resumed the same way:
a batch entry with `sessionOf` naming the ended run's folder and a short note as its prompt
(`~/temp/agent/briefs-script-of-2026-11-29/three-rounds-resumed-after-a-members-server-errors-ended-them.py`).

##### Releases

- `mpm-shadow` `0.2.7-alpha.29`:
  published 2026-11-30T11:03:51Z,
  release commit `9b72bcc12e`.
  Its second-pass read:
  no High,
  three Medium (the machine-wide lock behind an unreachable folder reads as not there;
  an unreadable `rustup show` falls back to a comparison that removes;
  the package's account says the opposite of what the binary does),
  seven Low;
  none holds on this machine that day.
  Fix round running,
  briefed on the property and not the instances.
- `pnpm-shadow` `0.1.3-alpha.2` and `search-shadow` `0.2.3-alpha.2`:
  published 06:43 and 06:48 by the owner's answer,
  lock rows moved alone (`451a388b97`) and installed at 06:54;
  the wrapper stays at `0.6.1-alpha.57`.
  The read of `search-shadow` found two High,
  both in the code since `0.2.3-alpha.1` of 2026-11-07:
  `egrep` and `fgrep` end with status 2,
  because GNU grep's `egrep` script replaces itself with the `grep` shadow in one process and the shadow reads its own arrival marker;
  and `rg -f - <path>` and `rg --in - <pattern>` are refused as dropping piped lines that ripgrep reads.
  It also found that the install left the links of other worktrees pointing at the removed version's folder
  (296 links in 37 worktrees by its count).
  The crate is outside the packages rounds work,
  so the findings are filed as issues and the scope is the owner's.
  The read of `pnpm-shadow` had not ended when this was written.
- `cargo-shadow` `0.1.5-alpha.27`:
  its dry run on the real build folder ended;
  its fix round merged as `3af4c49b64`;
  the timer stays off by the owner's answer of about 06:00.

##### Gate reads of that morning, and what each left

Each by a reviewer on Claude Sonnet,
a second-pass read,
unapproved;
the reviews are in scratch that expires,
`~/temp/agent/*gate-read-of-*-2026-11-30/keep/review.md`.

- The typed-limits page:
  fourth revision merged (`2028f91a69`);
  its Question 4 was answered;
  a fourth read of the other questions runs.
- The free-space record and proposal:
  twenty-seven findings,
  six blocking;
  third revision round running.
- The page on holders an account cannot see:
  twenty-two findings,
  five blocking;
  a revision round and a fix round for the scan's budget run
  (read from the code and not run:
  the scan spends its 1,024-line budget on refused thread links before it reads any namespace).
- Where the TypeScript checks run:
  asked and answered.
- The removal's cache place:
  not a question for the owner.
- What a landing writes:
  three blocking;
  the 33.5 s figure is from a debug build,
  no run has a native arm,
  and the first option as written can hide a person's bytes from `git status`.
- The leftover scope:
  asked and answered.
- Which program provisions the commit service:
  five blocking;
  two questions in the reviewer's wording are ready to ask.

##### Picks the session took, each open to a veto

- When `rustup show` cannot be read,
  `mpm-shadow` removes nothing that the comparison by the full name would have decided,
  and says so before any removal line.
  From:
  the same defect class as the dangling lock,
  and keeping costs a leftover install where removing costs something a lock names.
- A member's server error before any output is handled by the virtual writer as a 503 is.
  From:
  the owner's "Shouldn't the virtual model deal with it automatically?"
  and the choice of 2026-11-19 that the plugin's README cites for 503.
- A removal's cache place:
  a test hands the removal its own Git setup through an optional argument,
  and the release finds Git as it does today
  (the gate read's option D).
  From:
  it changes nothing the release does,
  and the owner's standing word that the session takes non-destructive likely picks itself.
- `cargo-shadow`'s run asks the manager nothing more at its end ("No extra ask").
  From:
  the owner's answer on the leftover scope holds both the deadline and the sweep.

##### Counts

- Rounds:
  27 running at 06:04,
  23 at 06:29,
  25 at 07:27.
  Over thirty seconds at about 06:35 twenty rounds used 1.3 threads between them and none was held back by its own CPU cap;
  the system's CPU pressure read 58.7 percent over the minute before 06:29 with two compiles running,
  and the account's slice then used 7.8 of 30 threads,
  so what waited then was not measured to be the rounds.
- Rented machines:
  two stood at 06:54 (prefixes `za` and `zb`,
  each with a running round),
  and across 479 remote refs no file named either.
  No machine of the earlier guest rounds' prefixes stood at 06:47.
- Brief files written by rounds on `main`:
  forty-three at 06:52,
  from six of eight issue-triage rounds.
  None has been turned into a round yet.

##### Next

- Start the rounds the owner's answers of about 07:25 unblock:
  the scope's deadline (with a guest proof against a user manager before any release),
  its recovery and its sweep;
  the launcher that starts the TypeScript checks with the gate;
  the reserves derived from the model.
- Start the round on the removal's cache place and the round that measures the landing beside native Git.
- Put to the owner:
  the two provisioning questions;
  whether rounds may fix `search-shadow`'s two High findings;
  the 256-token framing allowance,
  with the typed-limits page's other questions after their fourth read.
- Turn the brief files into rounds after reading each one's task.
- Merge the eight rounds on the wrapper's `0.6.1-alpha.58` reads (one merged,
  `f8b4133855`),
  gate `main`,
  and release `0.6.1-alpha.59` before the daily update of about 01:50 on 2026-12-01 installs the newest release.

#### What happened between about 07:30 and 08:20 on 2026-11-30, written 2026-11-30T08:11:27-05:00

Unapproved and non-final;
the session wrote it.

- **Fourteen more answers of the owner**,
  each recorded with its options in
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`
  (the sections of about 07:25,
  07:40,
  07:50 and 08:00,
  and the one on this workstation's identifiers).
  With them every question of the typed-limits planning page is answered,
  and `pnpm-shadow` and `search-shadow` join the packages rounds work.
- **Rounds for them**:
  seven started at 07:34
  (batch `seven-rounds-the-three-answers-of-0725-the-removals-cache-place-and-the-landings-cost`).
  Nine more were handed out at 08:07
  (batch `nine-rounds-the-typed-limits-answers-the-link-notice-and-the-two-shadow-crates-findings`)
  and none of them ran:
  this entry first said they had started,
  which was wrong
  (the section "No round started from 07:45:44 to 08:38 on 2026-11-30").
  They were handed out again at 08:39.
  One of the seven rents a machine (prefix `zd`).
  The round on the reserves merged at 08:43:25 (`4f90cb0a10`),
  so the answer on the 256-token allowance was briefed as two rounds,
  one for the goal reviewer and one for the advisor,
  and handed out at 08:47
  (batch `two-rounds-neither-plugin-keeps-a-typed-framing-margin-and-a-refusal-for-size-shortens-and-asks-again`).
- **One pick the session took** (open to a veto):
  a flex lane whose `flex_floor` cannot be read at a start takes no new run at that start,
  and a run that names no lane goes to the next pool
  (the owner's answer left the fallback unnamed).
- **This workstation's identifiers were on `main`**
  (host name,
  machine id,
  boot id;
  nine files).
  The session had first counted them over a branch's whole tree and wrongly refused the polkit round's branch for it;
  the merge owner showed that the branch adds none and that `main` holds them.
  The refusal is withdrawn and the branch is to be merged;
  the nine files are redacted (`e4acf1739f`);
  the owner chose "Leave everything" for the history.
  A count across every remote ref was still running when this was written
  (`~/temp/agent/briefs-script-of-2026-11-29/` holds no script for it;
  it was one command).
- **A fourth round ended on the provider's server error** at 08:04
  (the round that removes answered headings from the questions file).
  Its resume of 08:08 did not start,
  though this entry first said it had;
  it was resumed at 08:39 with four more rounds the same error had ended by then,
  each by
  `~/temp/agent/briefs-script-of-2026-11-29/resume-every-round-whose-newest-run-ended-on-a-members-server-error.py`,
  which finds every such round,
  writes its note and its batch,
  and resumes a round at most three times.
- **Rented machines**:
  none stood at 08:05:58.
  A watch runs that ends when a machine stands whose round is not running.
- **The second fault's guard is wider than meant**:
  the merge owner's refusal of any branch that changes lint configuration also stops a branch that adds a crate,
  whose `Cargo.toml` carries a `[lints.clippy]` table;
  such a branch is read by the session.

#### The briefs that rounds wrote, and how they become rounds, written 2026-11-30T08:13:49-05:00

Unapproved and non-final;
the session wrote it.

- Sixty-five brief files stood under `doc/handover/briefs-written-by-rounds-2026-11-30/` at 08:10 on 2026-11-30.
  `~/temp/agent/briefs-script-of-2026-11-29/screen-the-brief-files-rounds-wrote.py` parses each,
  checks every `QUOTE` line against the file it names,
  and screens the body for work that stays the session's own
  (a rented machine,
  privilege,
  a ZFS verb that changes,
  the system manager,
  a release,
  a closing keyword,
  a forced act).
  `briefs-written-by-rounds-become-batches-after-their-screen.py` beside it turns the rest into batches.
- Forty-seven were taken:
  forty-one the screen passed
  (sixteen that build no Rust,
  twenty-five that do,
  in groups of five),
  and six whose screen hit the session read and found to be a word and not the thing.
  The session read the one task of each,
  and each prompt ends with a sentence that says who wrote the brief and that the code and the records decide where they disagree.
  None of them ran when first handed out between 08:15 and 08:23,
  though this entry first said a unit was starting them
  (the section "No round started from 07:45:44 to 08:38 on 2026-11-30").
  The session's own gate on memory and compiles,
  which held the Rust groups back,
  went against the project's record and is dropped:
  `doc/handover/agents-at-once-on-this-machine.md`,
  section "The freeze of 2026-11-22 set no limit on runs",
  has the owner's words and ends
  "So no session starts fewer runs,
  or runs heavy things one at a time,
  on account of memory."
  The starter's bound of rounds at once stays.
  All forty-seven were handed out again from 08:39.
- By 2026-11-30T09:02:39-05:00 fifty-nine of the sixty-four brief files that stand had been handed out as rounds.
  After the forty-seven:
  three `mvm` briefs whose flagged words describe stand-ins and no real machine (issues 4635,
  6662,
  6663);
  three written for a guest on this machine,
  each given a rented machine instead,
  its sentence on the backend replaced and the standing-yes section added
  (issues 6408,
  6661,
  6680;
  name prefixes `ze`,
  `zf`,
  `zg`;
  `three-briefs-rounds-wrote-for-a-guest-on-this-machine-are-given-a-rented-machine.py`);
  and six the screen had held for a quotation it did not find
  (issues 6404,
  6405,
  6411,
  6414,
  6424,
  6436).
  Those six quotations stood in their files all along,
  across the lines of a source comment;
  the check now reads a file with each line's comment marker taken off as well.
- Five are left:
  four in packages outside the seven the owner named (`vmsync`,
  `monorepo-task`,
  the Claude Code plugin),
  and the brief for issue 6339,
  which the triage calls the owner's to decide.
  The brief for issue 6738 waits for the round that fixes a run's stand-ins at arming.
- A brief file is deleted once its round has merged.

#### No round started from 07:45:44 to 08:38 on 2026-11-30, written 2026-11-30T08:40:32-05:00

Unapproved and non-final;
the session wrote it.

- **What failed.**
  The merge `8a5b19f582` made the launcher write the plugin refresh's lines into the run folder,
  as `pi-plugins-refresh.txt`,
  before it starts the driver,
  and the driver's check for an earlier attempt's records refused that folder.
  The refresh had a line on every start because the main checkout's install stood ahead of its lock
  (`doc/troubleshooting/pnpm-frozen-install-validation-drift.md`,
  section "An install ahead of the lock after a failed daily update,
  2026-11-30").
  Thirty-two starts between 08:07 and 08:23 each left a run folder holding the note alone,
  and twenty-five more rounds were never handed out.
- **Why it went unseen for a quarter of an hour.**
  The first refused start left its note at 08:09:05,
  and the session saw the refusals at 08:23:49.
  The session's starter script took a new run folder as a start,
  and the launcher now makes that folder itself,
  so it printed "0 failed to start" for all thirty-two.
  The session told the owner at 08:15 that these rounds were queued or running.
  They were not.
- **What is mended.**
  `ff81032163`:
  the check leaves the launcher's note out,
  with two test cases seen red and green
  (`package/pi-shared/subagent-driver/README.md`,
  the entry for `pi-plugins-refresh.txt`).
  The main checkout was installed from its lock at 08:37,
  and the refresh then rebuilt `package/pi-plugin/rate-limit-fallback` for `ff81032163`,
  so a new start loads the change that moves a request on from a member's server error.
  The starter now looks at the failure log first and counts a start only by a feed or a summary
  (`~/temp/agent/briefs-script-of-2026-11-29/start-batches-in-turn-and-say-which-rounds-did-not-start.sh.txt`;
  the version that misread is kept beside it),
  and the resume script reads a folder holding only the note as no run.
- **What was checked after the fix**,
  added 2026-11-30T08:47:29-05:00.
  The round started again at 08:38 ran,
  but its refresh had nothing to say,
  so its folder held no note and it did not exercise the fix.
  The start that did is the resumed cargo-shadow scope round:
  its refresh rebuilt `package/pi-plugin/advisor` and `package/pi-plugin/goal` for `4f90cb0a10`,
  the launcher wrote the note at 08:43:54,
  and the driver went on to start Pi in that folder
  (a feed of thirty-seven lines a minute later,
  its unit active).
  The driver package's whole `test:unit` ran once at `4f90cb0a10`:
  exit 0,
  no line marked failed,
  the summary's suite among those marked passed.
- **What runs now.**
  One round was started again at 08:38 and ran.
  Sixty rounds in ten batches were handed out from 08:39 by the unit
  `start-every-round-that-never-ran-after-the-driver-fix-2026-11-30`:
  the nine on the owner's answers,
  five resumes,
  and forty-six from the rounds' briefs.
  A wait reports a start that fails or stays open.
- **What is open.**
  Issue 6746:
  no test runs the launcher and the driver on one run folder.
  Issue 6747:
  every start runs the driver from the main checkout's working tree,
  so a merge changes what later starts run;
  until that is settled the session that merges rounds parks any branch that changes a non-test file under
  `package/pi-shared/subagent-driver/src/`,
  and the coordinating session merges it and starts one round right after.
  The thirty-two folders that hold only a note are still under `~/temp/agent/pi-runs/` and expire with it.
  Issue 6748:
  the daily update leaves the install ahead of the lock whenever its pnpm step fails after installing.
  Issue 6749:
  every running round's unit sat in `app.slice` at 08:49,
  though the freeze record says the launcher puts rounds in `agent-work.slice`.
  Two rounds whose branches conflict with `main` in `package/git-policy/cli/doc/release-pass-findings-2026-11-27.md`
  (the alpha.58 round on another file system,
  and the holder scan's budget) were resumed at 08:50 with a note to merge `main` and keep both sides;
  their worktrees had been removed after they ended,
  so each is made again from its branch.
  A rented machine with the prefix `yq` stood at 08:47,
  and the build-measurement round that owns it was running.

#### A run ended with every writer member held at once, written 2026-11-30T09:02:39-05:00

Unapproved and non-final;
the session wrote it.

- **What was seen.**
  At 08:51:47 on 2026-11-30 the fix round on the `mpm-shadow` alpha.29 read ended at its 398th turn,
  because the virtual writer found no member to ask.
  The record,
  with the cause in the code,
  is `doc/troubleshooting/pi-virtual-writer-a-request-that-finds-every-member-held-ends-the-run.md`.
- **The Qwen plan's member is out.**
  The plugin holds it on a retry window its provider reported,
  about eighteen days long when read.
  So every writer round runs on three members,
  and Synthetic's cannot take a request above its 524,288-token window.
  The owner has been told in the session's message;
  nothing in the repository changes for it,
  since the pool passes a held member over by itself.
- **What runs against it.**
  The round was resumed at 08:55.
  A round on the plugin was started at 09:01
  (`pi-plugin-rate-limit-fallback-a-request-that-finds-every-member-held-is-asked-again-and-does-not-end-the-run`).
  Until it merges and a start's refresh has rebuilt the plugin,
  the unit `resume-rounds-the-pool-or-a-member-ended-every-five-minutes-2026-11-30`
  resumes every round that ends this way or on a member's server error,
  at most three times each;
  its script names the day in its note,
  so it is stopped before midnight.
- **What three members cost**,
  measured 2026-11-30T09:24:20-05:00.
  From the run feeds written since 08:40,
  read by kind and by each retry entry's own fields (its try number and its wait) and never by a message's text:
  Pi scheduled a retry 1,349 times in 67 rounds because no member took a request,
  and the waits it scheduled add up to 6,091 seconds,
  about 101 minutes over all rounds together.
  By the refusal that was handed up:
  733 on Synthetic's `429 "Too many concurrent requests"` (2,766 seconds),
  517 on the flex pool's limit of requests at once (2,948 seconds),
  76 on Synthetic's `500` (258 seconds),
  17 on a `429` reading "Rate limit exceeded.
  Please try again later."
  (60 seconds),
  4 on a connection timeout,
  and 2 on another rate-limit wording.
  By try number:
  467 first tries,
  348 second,
  257 third,
  163 fourth,
  78 fifth,
  29 sixth,
  5 seventh,
  and 2 that were the eighth and last Pi allows.
  An earlier version of this entry counted only the 808 entries whose text parsed whole and said no retry was the last;
  the feed cuts a long entry short,
  and the figures here read the try number and the wait from the text as it stands.
  Of the nine runs that ended between 08:38 and 09:19,
  six ended normally,
  two on every member being held (one round,
  twice),
  and one on the flex pool's `429` handed up after Pi's tries ran out;
  the resume loop takes all three kinds.
  The session's pick,
  open to a veto:
  the writer stays on its three members while the Qwen member is held,
  and standard Neuralwatt stays closed as the owner left it on 2026-11-23,
  since the measured cost is waits of this size and three ended runs that were resumed.
- **Rounds at once.**
  Fifty-nine rounds were running at 09:02,
  with 11.9 GiB of memory available,
  11.8 GiB of swap in use,
  and the kernel's figure for all tasks stalled on memory at 2.92 over ten seconds.
  A wait reports if the one-minute figure reaches ten.
  No start is held back for memory
  (`doc/handover/agents-at-once-on-this-machine.md`,
  section "The freeze of 2026-11-22 set no limit on runs").
  A later read,
  at 2026-11-30T09:10:03-05:00:
  69 rounds running,
  12 compiles,
  0 worktree adds in flight,
  load averages 163.25,
  164.06 and 98.45,
  the kernel's figures for all tasks stalled on the drive `avg10=8.06 avg60=14.08`,
  on memory `avg10=1.55 avg60=1.45`,
  and 9.3 GiB of memory available.
  The session's own Git commands took tens of seconds then.
  A ten-second sample ending 2026-11-30T09:10:47-05:00 split it by program,
  from each process's own `/proc/<pid>/io`:
  this account's processes read 2,620 MiB and wrote 373 MiB;
  the Git wrapper's 115 processes read 656 MiB and wrote 180 MiB,
  Pi's 69 read 645 MiB,
  Node's 406 read 520 MiB,
  and `cargo`,
  `cargo-shadow`,
  `rustc` and `clippy-driver` together read 539 MiB and wrote 178 MiB.
  No worktree add was in flight during the sample.
  So the drive's load at a mass start is mostly reads by the wrapper,
  by Pi and by Node as rounds start,
  and the figure for all tasks stalled on the drive was falling by then
  (10.40 over ten seconds against 12.94 over a minute).
  What the wrapper's 115 processes were reading is not split further;
  the open task on the pool's slow syncs under round load is where that belongs.
  At 2026-11-30T10:01:46-05:00 the kernel's figure for all tasks stalled on memory reached 46.10 over ten seconds
  (16.33 over a minute),
  with 62 rounds and 36 compiles running,
  4.5 GiB of memory available and 40.2 GiB of swap in use;
  the figure for the drive stood at 26.13 over a minute.
  A minute later it read 2.49 over ten seconds.
  Where memory was at 10:02:45:
  `rustc` 15.1 GiB resident in 25 processes,
  Node 9.5 GiB in 337,
  Pi 8.6 GiB in 64,
  `mise` 4.1 GiB in 39;
  `agent-work.slice` 23.9 GiB resident and 5.8 GiB swapped,
  `app.slice` 15.4 GiB and 26.2 GiB;
  zram held 33.9 GiB of swapped pages in 2.7 GiB,
  and the swap partition on the old NVMe held none.
  The one-minute figures are at the level the stall of 2026-11-25 was recorded at
  (`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`).
  Nothing was held back for it.
  A sampler writes these figures every thirty seconds to
  `~/temp/agent/pressure-samples-while-sixty-rounds-run-2026-11-30/keep/samples.tsv`
  (unit `sample-pressure-every-thirty-seconds-while-sixty-rounds-run-2026-11-30`,
  six hours),
  to be copied into that record before the scratch folder expires.
- **The eight fix rounds on the wrapper's alpha.58 reads**,
  at 08:53:
  four merged,
  four running
  (two resumed after a member's server error,
  one resumed to resolve a conflict,
  one in its first run on a rented machine).

#### The wrapper's gate and its next release

The gate on `main` at `059db1f982` ended green at 2026-11-30T04:43:17-05:00:
`13073 tests run: 13073 passed (6 slow), 58 skipped`,
`gate-exit-status=0`
(log:
`~/temp/agent/gate/gpc-gate-wrapper-next-alpha-on-059db1f982-20261130T042334-0500.log`).

`0.6.1-alpha.58` was released from that commit:
dry run 46393276383,
release run 46393453523,
publish run 46393651171,
release commit `3d083152cc`,
published 2026-11-30T09:53:47Z.
It carries the ignored-state copy that leaves out entries on another file system and is not made again once it has ended,
the forced act's rounds 5,
6 and 8 with the caller that lets a person's command reach the act,
the removal-resume guest arm,
and the four rounds on the `0.6.1-alpha.57` read
(`0.6.1-alpha.57`:
release commit `f7c23421e9`,
published 2026-11-30T00:16:10Z).

Both Claude Sonnet reads of the release,
same-vendor second passes,
came back by 05:32
(written 2026-11-30T05:33:42-05:00).

- **The forced removal's act**
  (`~/temp/agent/git-policy-cli-alpha-58-release-read-of-the-forced-removals-act-2026-11-30/keep/review.md`):
  two findings it ranks High,
  nine Medium,
  five Low,
  most reasoned from the code and not shown.
  The two High:
  no command reaches the set the design never ends,
  nor the locked-namespace refusal,
  nor the blind-read refusal;
  and the act signals the scan's lowest-numbered readable thread of each holder namespace,
  which need not be a process that uses the clone.
  Measured on this machine at 05:30:
  none of the pool's 13 file systems is a clone,
  and all 25 registered worktrees are plain folders under `/home`;
  by the review the act runs for a bound clone only,
  so no command here reaches it today.
- **The copy and the `0.6.1-alpha.57` fixes**
  (`~/temp/agent/git-policy-cli-alpha-58-release-read-of-the-copy-and-the-alpha-57-fixes-2026-11-30/keep/review.md`):
  no High,
  four Medium,
  five Low.
  Seven of the eight `0.6.1-alpha.57` findings are closed and one is not answered,
  as the record says.
  The four Medium:
  the stop at the ceiling removes the journal and the stage before it writes the record;
  an ended copy is never tried again,
  where `0.6.1-alpha.57` filled the worktree once the cause was gone,
  and the remedy its line offers discards uncommitted work;
  "another file system" is decided by a device number alone;
  and printed commands hold unquoted paths.

Eight rounds were started at 05:33
(batch `eight-rounds-on-the-two-reads-of-the-wrappers-alpha-58`,
script of the same name under `~/temp/agent/briefs-script-of-2026-11-29/`):
on the act,
whom it ends,
the printed lines and records around it,
the detached child's claim and receipt,
the guest arm's phase 11 with a typed run against a held clone on a rented machine (prefix `zb`),
and a planning page on holders the account cannot see;
on the copy,
what stands after a copy ended,
how another file system is decided,
and the quoting of printed commands.

The installed wrapper is `0.6.1-alpha.57`,
and `0.6.1-alpha.58` is not installed by hand:
what it mends no longer occurs here
(the image is moved and its dataset destroyed),
and its second Medium is a step back from the release installed.
The daily update's timer installs whatever release is newest at about 01:50 on 2026-12-01,
and a tool this repository publishes is never pinned.
Owed before that hour:
the rounds merged,
the gate on `main`,
and `0.6.1-alpha.59` released and read.
The gate and the release together took 30 minutes this morning
(04:23:34 to 04:53:47).

#### Releases of 2026-11-29

- The wrapper's `0.6.1-alpha.56`,
  published at 06:22:36.
  Its read found no High.
  What its install left of the fourteen `.cli-git-worktree-copy-*` folders is in
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "The fourteen leftover stage folders:
  read after the install,
  on 2026-11-30".
- `cargo-shadow` `0.1.5-alpha.25` (`84bfee8b13`),
  published at 18:48:08 (-05:00),
  which carries the round on the `0.1.5-alpha.24` read (merge `70037b38d1`):
  over that round's fixtures it removes and retires strictly less than the release before.
  Its dry run on the real build folder runs in the unit `cargo-shadow-alpha-25-lean-dry-run-2026-11-29`,
  started 18:49:52,
  writing `~/temp/agent/cargo-shadow-alpha-25-lean-dry-run-2026-11-29.log`
  (the dry run of the release before took an hour).
  The cleanup service stays stopped and disabled until the owner's condition holds
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`):
  the dry run and the read are both read against it.
- `mpm-shadow` `0.2.7-alpha.28` (`362da2fef1`),
  published at 18:20:10 (-05:00),
  which carries the round on the `0.2.7-alpha.27` read (merge `a5861d0677`,
  its report read whole).
  On this checkout its `list` and its `prune --managers --dry-run` print what the installed `0.2.7-alpha.25` prints,
  status 0 each.
  Its Claude Sonnet read,
  a same-vendor second pass,
  ended at 19:03 with no High,
  one Medium and five Low
  (review:
  `~/temp/agent/mpm-shadow-alpha-28-release-read-2026-11-29/keep/review.md`,
  read whole).
  The Medium:
  a lock file that is a symbolic link whose target is missing is read as naming nothing,
  so what it names is removed;
  the release before does the same,
  and all 21 lock files on this machine are regular files,
  so the night's install of this release does not meet it.
  The round `mpm-shadow-alpha-28-read-a-lock-behind-a-dangling-link-keeps-its-installs-and-the-printed-remedy-works-where-it-is-printed` answers every finding;
  the next alpha follows its merge.
- `mpm-shadow` `0.2.7-alpha.27` (`997efdbf10`) and `cargo-shadow` `0.1.5-alpha.24` (`d78988023e`),
  both published in the afternoon and both superseded the same day.
  The dry run of `0.1.5-alpha.24` on the real build folder ended 0 at 14:20:06 and named neither of the two trees.

#### What this session changed on the machine on 2026-11-29

Each has its record:

- The LFS Worker serves per-machine tokens and the shared secret is removed
  (`doc/troubleshooting/lfs-credential-in-url.md`,
  "The per-machine Worker went live on 2026-11-29").
  No workflow of this repository uploads LFS objects and no Actions secret is an LFS one,
  by a search of `.github` and `gh secret list` at 17:50.
- The repository's hardware watcher is installed and was restarted on its merged fixes at 17:22:59
  (`doc/runbook/hardware-error-watch-on-this-machine.md`).
  It has recorded no line of hard evidence.
- The VPN client's IPv6 masquerade rule was corrected by hand at 17:30:41,
  and the client rebuilt its own rules right at 17:39 and 18:00.
  The same wrong rule returns whenever the client builds its rules before an IPv6 default route exists,
  which on this boot was nine minutes.
- The repair unit for that is installed as a root timer since 18:56:08,
  firing each minute,
  with nothing to do so far because the chains are right
  (the decision record,
  "The repair unit is installed").
  Owed at the next boot:
  read the service's journal for the one line that is not `nothing to do`.
- OpenSnitch's shipped rule "allow localhost connections" is switched on in `/etc/opensnitchd/system-fw.json`,
  with the file as it was kept beside it.
  The VPN connected on a fresh attempt at 18:00:03.
  Not shown yet:
  a connection made at boot.
- OpenSnitch's kernel module was rebuilt against the running kernel's headers at 18:39:48,
  installed,
  and the daemon restarted at 18:40:53,
  on the owner's answer.
  The probe's map holds the tunnel's packets under their real ports since
  (`doc/troubleshooting/opensnitch-drops-a-packet-it-can-name-no-process-for-while-its-ui-is-connected.md`,
  "Rebuild the eBPF module against the running kernel's headers").
  `bc` was installed again as a dependency for the build,
  and the old package file is kept under `~/aur/packages-kept-for-rollback/`.
  Nothing rebuilds the module at the next kernel upgrade:
  that is the round on the AUR helper and the owner's choice after it.
- The hardware watcher was restarted at 18:41:11 on the rule for what takes the screen.

The owner's words and each option's text are in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`.

Two things seen and not looked into:
NetworkManager logs `solicit: failure sending router solicitation: Address family not supported by proto` every five to nine minutes,
which is why the IPv6 route arrived nine minutes after the link;
and after the daemon's restart one more of OpenSnitch's probes is attached than since boot,
`udp_tunnel6_xmit_skb`,
for a reason not established.

#### Questions for the owner

`doc/handover/questions-for-the-owner.md` holds them.
Answered on 2026-11-29 and recorded:
the stage folder rule,
the LFS deploy,
the IPv6 repair unit,
the two IPv6 block rules,
OpenSnitch's shipped rule,
the rebuild of OpenSnitch's kernel module,
and that no commit waits for another writer of `main`.
Carried there with the owner's veto open:
what the hardware watcher shows of a process's fatal signal.
Not ready,
by their second reads,
and narrowed there to the fewest that unblock a build:
the `GH009` refusal,
the route with the fewest minutes,
the hosted runners,
`cargo-shadow`'s bound on its Git calls (rewritten 2026-11-29 from its second read),
the owed copy (its first question answered),
the cleanup's thirteen questions (its questions 5,
6 and 2 first),
and the order of worktree adds (seven questions,
the hold of 2026-11-18 first).
The Dylint choice waits on a whole read of its proposal's decisions 5 to 7.

#### Not started yet, each with its reason

- The work `cargo-shadow`'s bound needs no answer for
  (logging the decline reason,
  reading `config.worktree`,
  the voices):
  its brief has to quote the page's work list.
- The forced act's rounds 5,
  6,
  8,
  9 and 10,
  in the design's order,
  and the two things no listed round does:
  give the act a production caller,
  and replace the ancestor walk.
- A guest arm for the removal resume's force handling
  (the lineage round's open item):
  it needs a live `unmount` intent on the clone.
- The driver suite's load-decided failures:
  the record's newest part has to be read before a brief can name them.
- The linter's own test image naming its base by ID,
  and the linter's next alpha.
- The 21 packages with the stale-copy defect named in `doc/troubleshooting/typescript.md`.
- The journal's larger cap reads only at journald's next start:
  `doc/troubleshooting/journald-50m-cap-of-cachyos-settings-drops-early-boot-lines-within-half-an-hour.md`
  says what the next boot must show.

#### How a round is run, found and steered

Another session of the owner's commits to `main` in this checkout,
so `main` moves between this session's commands:
fetch and fast-forward before each commit and merge.

The daily update's timer fires once a day between 00:00 and 02:00,
because its unit file sets `RandomizedDelaySec=2h`.
Nothing waits for it,
for a release run,
or for another session:
commits,
merges and round starts go ahead while any of them writes to `main`.
This page said until 2026-11-29 that no round is started and no merge is made while the update's unit runs;
no record named a failure that rule prevented,
and the owner's words ended it
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"No commit,
merge or round start waits for another writer of `main`").
A release run's push builds its commit again on a `main` that moved.
A commit or merge that fails because of another writer is a defect to fix or file.

Each Pi round's brief is at `~/temp/agent/pi-runs/<round>-prompt.md`,
its run under `~/temp/agent/pi-runs/<round>-<number>`,
and its report at `~/temp/agent/<round>-scratch/keep/report.md`.
The scripts that wrote the day's briefs are under `~/temp/agent/briefs-script-of-2026-11-29/`.
A round that ended has `summary.json` in its run folder,
whose `endReason` is `idle` when it ended on its own.
A round that ended is found by listing every summary by its time,
not by waiting for the next one:
four rounds ended between two waits at about 21:07 on an earlier day and were found only by such a listing.
A running round is steered by a file in its run folder's `inbox/`,
written under a name that starts with a dot and then renamed;
the feed's `inbox` line says whether it was delivered.

### How work is run side by side

The owner's "parallelize better" of 2026-11-27 ("Standing directions") was earned.
The coordinating session had held `main` still through every release,
run its own commands one after another,
and left the ZFS route's next step unstarted behind a sequencing of its own that had ended.
None of those three holds named a failure on record.
What runs side by side now,
and the few orders that stay,
each with the failure it prevents:

- Every ready item gets its round in the same turn,
  all in one start list.
  One list,
  because three lists side by side overlapped 27 worktree adds and sixteen of thirty starts failed (issue 6563).
  A further list starts once no `git worktree add` is in flight,
  read by command name and never from whole command lines:
  `ps -eo comm=,args= | awk '($1 == "git" || $1 ~ /^monochromatic/) && $0 ~ / worktree add /' | wc --lines`
  answering 0.
  A test that searches whole command lines matches any waiter whose own command holds those words:
  on 2026-11-29 at 19:05 one start waited on itself that way for five minutes,
  bounded at an hour,
  and another start's five-minute wait ran out on the same waiter,
  so a round reported as started was not
  until both were started again at 19:11.
- A release does not hold `main`.
  `crate-release.yml` commits its bump through GitHub's API on whatever `main` is at that moment,
  and when `main` has moved it sends the commit again,
  unless a path the release depends on changed
  (the crate,
  its lock directories,
  and the path dependencies `cargo metadata` reports;
  the workflow's own first comment says so).
  That is read from the workflow's comment and not from its step,
  and `main` did not move during the one release dispatched since,
  `cargo-shadow` `0.1.5-alpha.17`:
  the first release during which `main` moves is its test,
  and that run's log is read before the rule is leaned on again.
  So merges of other packages and commits of records go on while a release runs,
  and only a merge into the released crate's own paths waits for the bump commit.
  Before each commit or merge on `main` the session fetches,
  and takes origin's new commits by fast-forward when it is only behind.
- A release's follow-up runs as one background chain up to the point where `main` must move:
  the dispatch,
  the wait for `PUBLISHED`,
  and the lock on a branch in a worktree of its own.
  The session merges and installs when the chain reports.
- Releases are dispatched one behind another.
  `crate-release.yml` and `cargo-publish.yml` each sit in a `concurrency` group with `cancel-in-progress: false`,
  and the session dispatches the next once the one before has started its publish;
  what GitHub does with a third dispatch while one waits was not read.
- Merges into `main` are made back to back,
  and origin is waited for once,
  after the last.
  Each merge is still checked by itself (`HEAD^2` is the branch's tip),
  because on 2026-11-25 a `git merge` returned 0 and landed nothing;
  and the one wait is for the commit service's push,
  which a `GH009` refusal does not repeat.
- Branches of one package that ended together share one integration worktree and one run of the package's checks,
  because three `mpm-shadow` branches merged without a textual conflict on 2026-11-27 and the merged tree did not compile.
- Reads,
  measurements,
  issue filing,
  briefs and record edits that do not move `main` go out in one message and run at once.
  Two commands that move `main` in the main checkout run one after the other:
  it has one `HEAD` and one index.
- Every branch and worktree the coordinating session makes itself is made detached or with `--no-track`,
  a lock branch and an integration worktree alike,
  and `git rev-parse --abbrev-ref @{upstream}` has to fail there before the first commit.
  A branch that tracks `origin/main` has its commits pushed to `main` by the commit service,
  so an integration worktree made that way would put unchecked merges on `main`.
  The lock branch of `cargo-shadow` `0.1.5-alpha.17` was made with `git worktree add -b <branch> <path> origin/main`,
  which set its upstream to `origin/main`,
  and its commit (`7f21ae4ef9`) was on origin's `main` at 2026-11-27T20:30:27-05:00,
  the second the commit service's push of that branch ended:
  a fast-forward with no merge commit,
  which nobody chose.
  The commit holds only the lock row's version,
  address and checksum lines.

### Rounds that ended, and what each left

Every round runs on Pi's virtual writer,
pinned to no member
(`doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`),
whose members the owner changed on 2026-11-27 at about 16:15 -05:00:
"Change writer's list to match the reviewer's list."
Three picks inside the router the owner chose for the writer's list
wait in `doc/handover/questions-for-the-owner.md` with the veto open.
Three things the round on the driver's watch cases chose
wait for the owner in `doc/handover/questions-for-the-owner.md`.
The rounds run
under the owner's "Up to 64 rounds at once."
(`doc/decision/zfs-route-later-pieces-built-ahead-unwired-and-up-to-64-rounds-at-once.md`).
All were started through the driver package,
with the brief at `~/temp/agent/pi-runs/<round>-prompt.md`,
the run under `~/temp/agent/pi-runs/<round>-<n>`,
the unit `pi-<round>`,
the worktree `.claude/worktrees/pi-<round>`
and the whole report at `~/temp/agent/<round>-scratch/keep/report.md`:

- the guest drivers.
  Four points issue 6639's round left wait in `doc/handover/questions-for-the-owner.md`.
  Issue 6638's is merged (`1471bdf6ad`) and the issue is closed.
  Measured in the recipe's own guest before any edit,
  a second `prepare` alone exits 0;
  what fails is a `prepare` while a dataset is mounted,
  because a mounted dataset is what holds the module
  (`/sys/module/zfs/refcnt` at 1,
  where a pool imported with nothing mounted leaves it at 0 and the removal succeeds).
  One step,
  `e2e/load-the-built-module-step.ts`,
  now stands at the four places that removed and inserted modules:
  it reads which module is loaded against the version the installed file states,
  leaves a guest that already runs the built module alone,
  and refuses in words when a module of another version is held.
  A `prepare` with a pool imported and a dataset mounted exited 0 and left the pool,
  the version and the count as they were,
  and one driver's whole `all` step passed in a fresh guest.
  A host check,
  `test:tooling`,
  runs the step's shell against stand-in trees.
  Left as it was:
  the template's own prepare,
  `prepareFromTemplate`,
  which still loads with `modprobe --quiet zfs 2>/dev/null || true`;
  that was issue 6644.
  Its round merged as `be2557ad76` and the issue is closed:
  that prepare now runs a step of its own,
  which reads what is loaded and what the installed files state before it loads anything,
  and keeps the words and the status of `modprobe`
  (`package/zfs/request-to-openzfs-kernel-device/doc/prepare-in-a-prepared-guest-2026-11-27.md`).
  The round of issue 6615 is live ("Rounds running");
- the linter,
  whose round on what the read of `0.5.2-alpha.22` found,
  `monochromatic-lint-alpha-22-release-pass-a-list-lines-sentence-is-true-for-the-name-it-wrote-and-its-controls-can-fail`,
  ended 2026-11-27T19:09:36-05:00 with its report read whole.
  Its branch is merged (`f7b79c5aa8`),
  after the wrapper's bump commit,
  because the wrapper names the linter by path.
  The release run of `0.5.2-alpha.23` was started at 2026-11-27T19:21:22-05:00
  (<https://github.com/Aquaticats/Monochromatic/actions/runs/46087442769>);
  its release commit is `9fc0e387c3`,
  which changes version rows in eight files,
  the wrapper's and its fuzz crate's among them,
  and `main` is fast-forwarded to it.
  It is published
  (publish run 46087537570;
  the follower's log holds `PUBLISHED monochromatic-lint-v0.5.2-alpha.23`),
  locked (`6d99c6a2da`) and installed here,
  where `.cache/toolchain-bin/monochromatic-lint --version` says `0.5.2-alpha.23`;
  the install named no unresolved bin,
  and the session's `git` link was put back at 2026-11-27T19:39:58-05:00.
  Its Claude Sonnet second pass,
  a same-vendor read,
  returned and was read whole
  ("What the linter's alpha.23 read found").
  It took Lows 5,
  7,
  8,
  9,
  1 and 2,
  the absolute-path half of Low 4 and the dead-line help of Low 6.
  Measured by the round with the read's own generators,
  against the released `0.5.2-alpha.22` and a byte-identical copy of it:
  of 10,081 lists none moved between read and refused,
  and none changed its exit status or its set of findings;
  of the read's 5,600 matrix lines,
  the 600 written for an arrow-named folder whose own arrow a tab,
  a no-break space or two spaces sets off now name that folder,
  where none did,
  and the 200 for a folder whose name begins with a space all name it,
  where 72 did.
  The package's tests ran 1172 and passed 1172,
  and its binary reports the same 19 findings on the wrapper's package as the locked release.
  The choices its brief did not decide wait in `doc/handover/questions-for-the-owner.md`.
  The round for the Claude Sonnet read of `0.5.2-alpha.21` is merged (`83d10dd296`),
  and `0.5.2-alpha.22` is released
  (release commit `f10132d60f`,
  published by the follower's log,
  whose run ended 2026-11-27T17:21:26-05:00),
  locked (`0b90e1d87e`) and installed,
  with the session's `git` link put back at 2026-11-27T17:23:24-05:00.
  Its Claude Sonnet read,
  a same-vendor second pass,
  started 2026-11-27T17:21:51-05:00 and wrote its review at 2026-11-27T18:12:31-05:00:
  `~/temp/agent/monochromatic-lint-alpha-22-release-review-2026-11-27/keep/review.md`.
  A `file-uses` line of six words now names the folder its words name for every spelling of its gaps:
  1,152 of the read's 1,296 lines,
  against 324 in alpha.21,
  and the other 144 name a folder that holds no whitespace and read as an entry.
  A five-word line with another word in the arrow's place is told which word belongs there.
  Every character that prints as nothing is spelled in a message:
  4,266 of 4,266 candidates of Unicode 17.0.0,
  against 7 in alpha.21,
  decided by general category and by ranges of `Default_Ignorable_Code_Point`,
  with a control that fails when the linked tables move to another release.
  A character's place is a column of the line.
  Over 6,293 lists no line moved between read and refused,
  with a byte-identical copy of alpha.21 as the control.
  Its whole suite passed 1,158 of 1,158 after its last merge of `main`,
  and its four picks wait in `doc/handover/questions-for-the-owner.md` with the veto open.
  The round for the `0.5.2-alpha.20` read is merged (`2261d05b14`),
  and `0.5.2-alpha.21` is released
  (release commit `117514dfd7`,
  locked `6e3314812e`,
  installed).
  What that merged round did,
  as its report gave it and before the alpha.21 read qualified the first point:
  A `file-uses` line for a folder named with a tab,
  a no-break space or two spaces names the folder again;
  each of the five behaviours the read named has a test shown red by the edit it guards;
  a byte order mark or a zero-width space is spelled,
  with its place and the edit that takes it out;
  the dead-line help names the one edit;
  each shape of arrow name gets a fix that fits it;
  a mistyped `file-uses` line says what is wrong with it;
  and three README sentences say what the releases did.
  The reader does not take a byte order mark off by itself,
  which the README's known limits record;
  `test:layout` passed 326 of 326;
- rounds for the wrapper's `0.6.1-alpha.50` reads,
  started 2026-11-27T16:01:42-05:00,
  each named `wrapper-alpha-50-release-pass-` and then:
  `a-bare-shell-alias-is-judged-where-its-own-options-point`
  (with issue 6624),
  `a-hunk-a-side-also-wrote-into-keeps-no-line-a-side-removed`,
  `two-unwired-sentences-show-a-name-safely-and-three-records-say-what-holds`,
  `the-surface-control-reads-associated-constants-and-long-headers`,
  and `each-list-guard-says-what-it-matches-and-an-excuse-names-its-use`.
  All change `package/git-policy/cli`,
  each brief names the others' files,
  and the published-surface list is where their merges meet.
  After their merges come the tip checks,
  one whole gate,
  and `0.6.1-alpha.51`.
  The round on the list guards is merged (`eaef6b630c`),
  after two checks of the merged tree in a worktree:
  the linter's release commit landed between the first check and the merge and changed four of the package's files,
  so the tree was checked again with it,
  and format,
  check,
  Clippy,
  the whole `source_guard` module (225 of 225) and the five other modules whose guards changed passed both times.
  All five rounds for the reads are merged,
  the round on a bare shell alias last (`461d441ef7`).
  A guarded command behind a bare `!git` alias is judged for the worktree its own words name,
  whether they say `-C`,
  `--git-dir` or `--work-tree`:
  before,
  a reset of a dirty main checkout typed from a clean linked worktree ran,
  and the reverse was refused.
  One control compares the alias spelling with the direct one for 17 guarded commands,
  in both directions and three spellings of the target.
  The slot refusals read the records of the repository those words name.
  A removal,
  a move or a prune behind a `!` alias whose shell directory Git could not be asked for is refused,
  with words saying what could not be read,
  where it was forwarded with no refusal;
  a prune only when its own words name a repository.
  Every refused byte of the alias reader has a row,
  each shown red by widening the reader with it,
  and `SPEC.md` and the README state the bytes the reader trusts.
  Every slot refusal keeps the lines the policy stage printed before it,
  which closed issue 6624.
  That round ran the modules it changed and the whole `source_guard` module,
  and no `binary::` module and no gate.
  It put two more files of `invocation/` over the line budget,
  `entry_forward_action_planning.rs` and `global_arguments.rs`,
  and added one `group-file` line to the folder rule's allow list for a file it made;
  nine files of that folder are over the budget now,
  and their splits run after the crate's move
  (`doc/planning/cli-git-source-layout-target-tree.md`,
  the note of 2026-11-26T20:03:52-05:00).
  Its three picks wait in `doc/handover/questions-for-the-owner.md`.
  The tip checks passed on `beb61ec46b`,
  from 2026-11-27T18:40:16-05:00 to 2026-11-27T18:46:23-05:00 in a worktree no merge moved:
  `native:check`,
  the four Clippy tasks,
  the `source_guard` module (225 of 225),
  `native:ts-checks` and `lint:oxlint` with no warning and no error.
  The whole gate passed on `main` at `beb61ec46b`,
  started 2026-11-27T18:39:13-05:00 and read 2026-11-27T19:05:33-05:00:
  `12307 tests run: 12307 passed (7 slow), 51 skipped`,
  `gate-exit-status=0`,
  and no failed,
  flaky or signalled line in its log
  (unit `gpc-gate-wrapper-next-alpha-on-beb61ec46b-20261127T183913-0500`,
  log `~/temp/agent/gate/gpc-gate-wrapper-next-alpha-on-beb61ec46b-20261127T183913-0500.log`,
  the tip checks' logs in `~/temp/agent/wrapper-alpha-51-gate-and-tip-checks-2026-11-27/keep/`).
  Measured 2026-11-27T19:10:12-05:00 against `main` at `af1647ef36`:
  no path changed since the gated commit under the wrapper's package,
  under the sources of the crates it names by path
  (the ZFS request crate,
  `jsonc-edit`,
  `catalog-specifier`,
  the scanner's `src/` and the linter),
  under `package/crate-release` or in the release workflow,
  so the tree a dispatch builds is the gated one.
  The release run of `0.6.1-alpha.51` was started at 2026-11-27T19:16:27-05:00 from `e4c3117285`
  (<https://github.com/Aquaticats/Monochromatic/actions/runs/46087009444>);
  its release commit is `81b06993bd`,
  which changes one version row in each of four files,
  the crate's and the fuzz crate's `Cargo.toml` and `Cargo.lock`,
  and nothing else,
  and `main` is fast-forwarded to it.
  It is published for both targets
  (publish run 46087105171;
  the follower's log holds `PUBLISHED monochromatic-git-policy-cli-v0.6.1-alpha.51`),
  and unpacked at `.cache/wrapper-release-0.6.1-alpha.51/`,
  where the binary's version line says `0.6.1-alpha.51`.
  Its install proof over alpha.50 passed in a disposable container at 2026-11-27T19:27:02-05:00
  (`THE PROOF PASSED: the instance the older release loaded started as this release, and the pair of commits each landed once`;
  log `~/temp/agent/wrapper-alpha-51-install-proof-over-alpha-50-2026-11-27/keep/install-proof.log`).
  Two Claude Sonnet second passes of it,
  same-vendor reads and not independent reviews,
  one on the merges that change what a person meets and one on those that claim to change nothing,
  returned and were read whole
  ("What the wrapper's alpha.51 reads found").
  The round of issue 6625 is merged (`3caae5b48d`) and the issue is closed.
  It changed no release code:
  measured with Git 2.56.1 at a repository's top,
  in a folder below it,
  in its Git directory,
  in a folder inside that,
  in a bare repository,
  in a folder inside it and at a linked worktree's top,
  the directory the shell of a `!` alias prints
  and the directory `alias_run_directory` answers are the same everywhere.
  Its controls hold the bound-slot refusal for a removal,
  a move and a prune,
  typed directly and behind a shell alias,
  in a Git directory and in a bare repository,
  each removal and move compared word for word with the spelling typed at the top;
  three plants turned them red.
  `SPEC.md` says what a bare repository's records are.
  One shape is left to Git as before:
  a slot command typed with `-C` at a directory that resolves to no repository.
  The next gate on `main` is the first to run these controls in the container.
  Nine planted spellings passed their guard on `main`:
  a renamed import,
  a function taken as a value,
  a call with its types written out,
  another crate's name for the same call,
  a handle reached through a module,
  a macro defined outside the guard's scope,
  and a key passed through a constant.
  The call reader reads each now but the macro,
  which every guard's top doc names as unseen,
  beside a glob import and a line break between a name and its parenthesis.
  An excuse names the line of the one use it covers,
  where it named a count,
  so a use removed and another added fails twice;
  and the two exemptions that named no file are entries now.
  Its question about the line-break rule is answered by "The Markdown the line-break sweep left out":
  the package's findings were that sweep's,
  and the linter's own fix took them out after the alias round's merge (`beb61ec46b`).
  It reported that the rule broke an inline code span;
  a probe of `0.5.2-alpha.21` on a Markdown file found no finding for a comma inside one,
  beside two findings for a plain sentence on the next line,
  so the round's instance is not reproduced there.
  The round on a hunk a side also wrote into is merged (`85be73acf1`).
  An answer of the word merge is refused when it holds more copies of a line the base held than the two sides leave,
  for every shape of region,
  where the earlier rule judged only a region both sides deleted from;
  and a file a rule refuses keeps both sides of every region the sides disagree about.
  Over the read's own 2,300 seed cases,
  run through this crate's merge entry,
  21 of 427 resolved answers broke that bound on `main` and none does now;
  those 21 are conflicts now,
  and no answer moved the other way.
  Where both sides wrote more copies of one line than the base held,
  nothing judges the answer,
  as before.
  Its merge time against `main` sat inside the spread of two byte-identical copies.
  Its planning record's heading carries a round time,
  which the coordinator corrects from the commit's own.
  The round on the surface control is merged (`35fdc1797c`),
  after a check of the merged tree in a worktree,
  because two merges had changed the package after the branch last took `main` in:
  format,
  check and Clippy were clean,
  the whole `source_guard` module passed 219 of 219,
  and the modules the two merges and the narrowing touched passed.
  Planted shapes showed what the control missed on `main`:
  a constant of a published type,
  a member whose body opens on a later line,
  a gate that names the test inside a negation,
  a re-export under another name,
  a bare re-export read from the wrong module,
  and two functions qualified twice that collapsed into one wrongly keyed entry.
  The reader sees each now,
  with a control per shape that failed first.
  Ten names it newly saw are narrowed,
  because nothing outside their module reads them;
  one alias with no reader is deleted;
  and one line is added for an alias the binary's integration target names.
  Both rounds' picks wait in `doc/handover/questions-for-the-owner.md` with the veto open.
  The round on the two unwired sentences is merged (`e772d8ad66`).
  Both sentences show the name through `shown_so_it_cannot_rewrite_the_line` and stand in the guard's list;
  `CommandWord::of` keeps the kernel's bytes and escapes nothing,
  so a name is escaped once,
  at the sentence.
  A sentence that shows a name through a local of another spelling is not seen by the guard:
  the round planted one,
  measured two wider scans over the release sources and found each reports the program's own words,
  and the guard's top doc now says what a reader checks.
  `SPEC.md` says which lines the rule covers and what a record written as JSON does with a name.
  No process that serves more than one command reads the identity file
  (`main.rs` chooses the service and the handler's modes before the entry runs;
  one run of a serving process said the sentence zero times,
  with no commit through it,
  because a fixture has no manager),
  and the README says the sentence is said once for a command.
  The README's bullet on other targets says one thing,
  resting on the sources' imports and on one dated check that cannot be repeated on this machine;
  a clause that called two dependencies unix-only was false and is gone.
  The whole `source_guard` module passed 213 of 213 after its last merge of `main`,
  and its picks wait in `doc/handover/questions-for-the-owner.md` with the veto open.
  Of the `0.6.1-alpha.49` behaviour pass,
  all four rounds are merged,
  and the whole gate on `main` at `3aab810dd9` passed
  (unit `gpc-gate-wrapper-next-alpha-on-3aab810dd9-20261127T142758-0500`,
  started 2026-11-27T14:27:58-05:00,
  `gate-exit-status=0`):
  `Summary [ 883.520s] 12261 tests run: 12261 passed (6 slow), 51 skipped`
  and "Clippy passed beside the test run.".
  No file of the wrapper package changed between that commit and the release.
  `0.6.1-alpha.50` is released
  (release commit `3458afd18e`,
  published 2026-11-27T14:58:49-05:00,
  unpacked at `.cache/wrapper-release-0.6.1-alpha.50/`,
  never locked or installed).
  Its install proof over alpha.49 passed in a disposable container at 2026-11-27T15:01:26-05:00,
  on the gate's own image:
  "starts that failed at the EXEC step:
  0",
  no unit at the start limit,
  none left failed,
  and "THE PROOF PASSED:
  the instance the older release loaded started as this release,
  and the pair of commits each landed once".
  Two Claude Sonnet reads of it run,
  same-vendor second passes:
  of the four merges that change behaviour since 2026-11-27T15:02:11-05:00,
  writing `~/temp/agent/git-policy-cli-alpha-50-release-review-behaviour-2026-11-27/keep/review.md`,
  and of the two merges on guards and reach since 2026-11-27T15:02:41-05:00,
  writing `~/temp/agent/git-policy-cli-alpha-50-release-review-reach-and-guards-2026-11-27/keep/review.md`.
  A merge that lands after that commit and changes only the package's TypeScript,
- the linter:
  The choices the alpha.22 fix round's brief did not decide
  wait in `doc/handover/questions-for-the-owner.md`.
  Four picks of the linter round on `file-uses` lines and characters a reader cannot see
  wait in `doc/handover/questions-for-the-owner.md` with the veto open.
- rounds for the wrapper's `0.6.1-alpha.50` reads:
  Three picks of the round on a shell alias wait in `doc/handover/questions-for-the-owner.md`.
  The next gate on `main` is the first to run issue 6625's controls in the container.
  The hunk round's and the surface-control round's picks
  wait in `doc/handover/questions-for-the-owner.md` with the veto open.
  The two-unwired-sentences round's picks
  wait in `doc/handover/questions-for-the-owner.md` with the veto open.
  A merge that lands after the gated commit and changes only the package's TypeScript,
  its guide or test code leaves the gate standing,
  as one did for alpha.49 ("Releases of 2026-11-27"),
  with the tip checks run again on the pinned tree;
  issue 6612's branch changes only `bin/` and `e2e/`.
- rounds for `cargo-shadow`:
  The ten failures of 2026-11-27 came after the reexec had ended,
  no measurement reproduced them,
  and their words were not kept:
  issue 6628 holds that,
  with nothing to build until a red run's output is kept whole.
  One residue of the asking again:
  a host whose manager died and left its socket file or its directory behind is still asked five times.
  The round's commit closed issue 6629 by its `Closes` line at the merge,
  and the coordinator reopened the issue for that residue.
  What made an ask fail on 2026-11-27 is not measured (issue 6623).
  The `populated` read's picks wait in `doc/handover/questions-for-the-owner.md` with the veto open.
  A control shows that a scope whose directory was never made is read as collected,
  with its unit left loaded in silence;
  the fix belongs to the retire gate and is not made
  (`doc/handover/questions-for-the-owner.md`).
  A `populated` read that answers "No such file" while the group's directory is there is no longer read as the manager's collection,
  which is a changed decision with the owner's veto open
  (`doc/handover/questions-for-the-owner.md`).
  `doc/planning/cargo-shadow-a-scope-unit-a-killed-shadow-leaves.md` now holds a second road:
  the option that stops the unit a journal recorded cannot reach it,
  the two sweeps can,
  and the ranking stays as it was,
  with its first pair closer.
- a follow-up round for `mpm-shadow`:
  The pick is that the row declares the `rustfmt` component;
  it waits in `doc/handover/questions-for-the-owner.md` with the veto open (issue 6630).
  Two behaviours stay as they are,
  each held by a control and said in the README,
  and each waits for the owner:
  a move of `current` that fails once ends the run 1 and leaves the older version until `prune --toolchain`,
  and a recovery that puts an unfinished copy back points `current` at the newest finished version.
  What the sentences round chose beyond its brief waits in `doc/handover/questions-for-the-owner.md`.
  The choices of the round on the Rust row wait in `doc/handover/questions-for-the-owner.md` too.
  The follow-up round on the report's sentences left two wording choices for the owner,
  and they wait in `doc/handover/questions-for-the-owner.md`.
  A name of another boot is ended whatever its start time says,
  which is a changed decision with the owner's veto open
  (`doc/handover/questions-for-the-owner.md`).
  The round on a hidden name nobody can judge left proposals and a wording pick,
  which wait in `doc/handover/questions-for-the-owner.md`.
  The warning's wording for a lock that is satisfied already has no test:
  the recovery round could not build that state,
  and worded it to promise nothing about the copy.
  Where the words of two `mpm-shadow` rounds could not both hold,
  the round that joined them chose,
  and both choices wait in `doc/handover/questions-for-the-owner.md` with veto open:
  a finished copy of an older version stays hidden only when the lock vouches for it,
  and one no lock vouches for is removed;
  the copy a kill moved aside waits while a name of this boot whose installer cannot be judged may hold the version,
  and does not wait for a name in an earlier build's shape,
  which nothing ever removes.

A run of a built wrapper executable on the host still needs a fixture runtime directory and no bus address
(a release binary in a pass,
a binary-target test):
`env --unset=DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR=<a fixture folder>`.

The reads of the wrapper's `0.6.1-alpha.51`,
of the linter's `0.5.2-alpha.23` and of `mpm-shadow`'s `0.2.7-alpha.18` returned and were read whole
("What the wrapper's alpha.51 reads found",
"What the linter's alpha.23 read found",
"What `mpm-shadow`'s alpha.18 read found").
Each was a same-vendor second pass and not an independent review.
The coordinator rewrites what lasts from each into this file before scratch expires.

The alpha.50 behaviour read's merge finding is taken as a fix,
by the owner's request of 2026-11-10 that wrong text land less often,
and its round returns the pick and the other way for the owner.

Each point of the `mpm-shadow` alpha.15 read is closed,
or open on purpose with its entry in `doc/handover/questions-for-the-owner.md`:
one decision no claim named,
a recovery that puts an unfinished copy back now also points `current` at the newest finished version,
which the round holds with a control and writes into the README,
and which waits for the owner in `doc/handover/questions-for-the-owner.md`.

The rules on which names are judged,
held or removed stay as the round that joined two `mpm-shadow` rounds picked them,
with the owner's veto open and the read's costs written beside them
(`doc/handover/questions-for-the-owner.md`).

The `cargo-shadow` alpha.16 read's picks,
the coordinator's own with the veto open:
the read counts the transports the ask can take,
shown from systemd's source at both versions;
an ask the manager answered with a refusal ends the asking,
if a real reexec shows no such answer inside its window;
the records name every state in which the span is spent;
and each of the three edits gets a control shown red by it.

A state outside the `cargo-shadow` alpha.14 read's merges stays open:
a scope that does not exist yet may be read as collected and its unit left loaded in silence.

The coordinator's weighing:
all seven are taken,
by the two rounds the `mpm-shadow` alpha.17 release's passage names;
their picks are the coordinator's with the veto open,
and are written into `doc/handover/questions-for-the-owner.md` when the rounds' reports are read.

The raw characters in the linter's other messages wait for the owner,
because a command a person copies must hold the name raw
(`doc/handover/questions-for-the-owner.md`).

The control `the_home_says_whether_it_holds_a_record` holds the rule for an empty folder,
an unrelated file,
a record and a record being written;
the two reads of `0.6.1-alpha.49` say a folder that holds only an add's claim also counts as holding no record,
and no control shows that case.

The shell-alias round adds no refusal for an alias the wrapper cannot follow,
which is the open choice of `doc/planning/cli-git-slot-refusals-and-shell-aliases-they-cannot-read.md`.

Tip checks run in a worktree no merge moves:
on 2026-11-27 three Clippy arms run in the main checkout exited 0 while Rust merges landed under them,
and stood for no commit.

Round 3 of the crate split's order is done but for three lines.
Every folder's file loops are broken and merged,
the last being the removal files of `worktree/` (`ecb3486d9f`);
`doc/planning/cli-git-source-layout-target-tree.md` lists each folder's merge in its notes of 2026-11-27 under "Next",
and that round's note there says where the plan's reading of the moves did not fit.
`layout-allow-list/file-rule.txt` went from 544 lines to 25,
with no layout finding on `main`.
Its three `file-uses` lines are `foundation/`'s loop of `diagnostic_lines_off_the_calling_thread.rs`,
`diagnostic_log.rs` and `lines_written_by_a_thread.rs`,
which no move of items closes and which waits for the owner
(`doc/handover/questions-for-the-owner.md`).
Merges that meet in that list are resolved by hand as the union of the two sides' deletions,
with `cargo check --all-targets` and the linter run on the merged tree before the commit:
the installed session wrapper's merge pass keeps deleted lines there
(issue 6529;
the source is fixed in `5914dd3810` and the installed build is older).

Round 4,
the plan's five call changes,
is not started:
each is a changed signature in release code,
and no record shows the owner accepting them
(`doc/handover/questions-for-the-owner.md`,
"does the crate split's step 4 run now?").

Waiting on a named merge:
the two `truepeak` crates' one file each,
on the branch `refactor/flac-profiler-keeps-the-rust-one`.

`main`'s tip is checked after a batch of merges and not by each merge:
the merge routine runs `git merge-tree` and compiles nothing.
The batch's own gate carries the package's TypeScript side since the owner's answer of 2026-11-30
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Where the wrapper package's TypeScript checks start"):
`mise run //package/git-policy/cli:native:gate:main-tip` moves the gate worktree to `main`'s newest commit,
starts the gate there,
and starts `test:unit`,
`lint:types`,
and `lint:oxlint` on that same worktree,
each in a capped scope of its own beside the gate.
`mise run //package/git-policy/cli:native:gate:verdict -- <log path> <deadline seconds>` prints the gate's verdict
and then each check's answer:
passed,
failed with the check's own lines,
still running,
or that the run ended without an answer for it.
Its exit status is nonzero when any check is not green,
and a gate started by hand has no checks beside it and is named as that.
`mise run //package/git-policy/cli:native:ts-checks` still runs the same three checks alone,
which is what a person reaching for one answer by hand uses.
A tip check that a merge lands under is void and is run again.

A package-launched round has ended when `pi-runs/<round>-<n>/summary.json` exists,
which the package's `list-runs-that-ended-since` lists,
and it merges by its branch,
once `origin/<branch>` equals the local tip.
A run whose latest run folder holds no `summary.json` and has no process never started:
read the launch unit's `.out` file and the unit's journal.
The driver refuses a run folder that already holds anything,
so a steering note goes into `<run folder>/inbox/` only after the run's `feed.jsonl` exists:
a note written between the launcher making the folder and the driver starting
stopped issue 6566's first start on 2026-11-27.

#### What the wrapper's alpha.51 reads found

Both are Claude Sonnet's,
same-vendor second passes and not independent reviews
(`~/temp/agent/git-policy-cli-alpha-51-release-review-behaviour-2026-11-27/keep/review.md`
and `~/temp/agent/git-policy-cli-alpha-51-release-review-no-change-merges-2026-11-27/keep/review.md`,
scratch).
The behaviour read ran alpha.50,
alpha.51 and a byte-identical copy of alpha.51 beside real Git 2.56.1,
and found two High and six Low points;
the no-change read found seven Low points.
No session on this machine runs alpha.51:
the session wrapper is the build of `main` at `ee0cf2268b` of 2026-11-22 and the lock row is alpha.44,
both older than the merge that brought the two High points.

- High,
  both from the merge for issue 6624 (`461d441ef7`),
  filed as issue 6641 with the reproductions.
  With `alias.g = !git`,
  options typed before the alias name are dropped once the words after it name a place:
  `git --git-dir=<main>/.git --work-tree=<main> g -C <wt1> reset --hard`,
  typed in another linked worktree,
  is refused by alpha.50 and run by alpha.51,
  and the main checkout loses its unstaged edit and the staged new file is gone from disk.
  And from a linked worktree Git hands the alias's shell the caller's `GIT_DIR`,
  so a nested `-C` moves the files and not the repository:
  `git g -C <wt1> reset --hard` typed in a dirty worktree overwrites an untracked file of `wt1` with the caller's committed text,
  where alpha.50 refused because it judged the dirty caller.
  Of 110 rows,
  22 moved from run to refused as the merge meant,
  7 false refusals went,
  and 12 moved from refused to run with a change of state.
  The merge's one behaviour control compares verdicts through `plan_invocation`,
  which never starts Git.
- The merge pass's copies bound (`85be73acf1`) does what it says:
  in 1,672 merges four moved from resolved to conflict,
  none the other way,
  and no resolved byte differs.
- The `final-newline` hint (`0f69dbfe93`) was shown at an add,
  a direct check and a manual push.
  At an add refused at `error` it promises a commit that cannot take the file,
  and at a push it still says to stage a file whose commit is made
  (Low 3 and Low 4).
- The two sentences of `e772d8ad66` stand in a module nothing in the release calls;
  neither binary holds their text.
- The no-change read:
  of the 6,789 Rust lines `beb61ec46b` changed every one is a doc comment,
  the code is byte-identical in 471 of 471 files,
  and every changed Markdown file renders to the same HTML;
  the ten names `35fdc1797c` narrowed are used nowhere outside their new reach;
  no changed linter code is in the built wrapper;
  and the released binaries differ in nine of 53 compared commands,
  each by the version or by the `final-newline` hint.
- Weighed by the coordinator.
  Five rounds take what earned one ("Rounds running").
  Dismissed:
  the behaviour read's Low 2,
  the alias spellings `SPEC.md` names as the guard's boundary,
  documented and unchanged;
  and the no-change read's Low 2,
  that the internal-error notice prints line numbers every source edit moves.
  Its Low 7,
  the lone words the linter's fix left in doc comments,
  is the linter's and is issue 6642.
- The first of the five rounds is merged (`570402952b`):
  the three lint findings in `check_outcome.rs` are gone,
  cleared by what each rule asks for and by no suppression,
  and the package's findings on `main` are the thirteen files over the line budget and nothing else.
  The crate's one doc test compiled and passed when run alone;
  its assertion is a unit test the gate runs now,
  shown red by a plant,
  and the guide says a doc fence holds TypeScript pseudocode because no task runs doc tests.
  The round found that `src/native/policy/policy_forbidden_strings.rs` opens a doc fence at line 23 that no line closes,
  which no rule of the linter reports;
  it is noted on issue 6642 for the round that puts the wrapper's doc comments right.
- The `final-newline` round is merged (`dce0e58a56`).
  At an add,
  at `warn` and at `error` alike,
  the hint leads with `fix -- <path>` and then `git add -- <path>`,
  and says a commit corrects the file only when it takes the whole file;
  a landed commit and a manual push say to edit the file and commit the correction;
  the direct check's hint is unchanged.
  Its controls were shown red by two plants,
  and the read-only one derives its answer from `decide_selection`.
  Its open points wait in `doc/handover/questions-for-the-owner.md`.
- The round on the two failures and three records is merged (`efae1c2767`),
  after its branch passed format,
  check,
  clippy and its modules on the tree that held the `final-newline` merge,
  and check and the `source_guard` module again on the tree that held the surface control's.
  It changes no release code.
  Two controls hold the two failures the policy stage's lines lead,
  each handing `forward_action` the text a real stage rendered,
  because no state reaches either branch through `plan_invocation` with a finding printed;
  a third reaches the margin of the copies bound,
  red when the bound reads the smaller count.
  The README states the copies bound for one region and not for the file,
  and `SPEC.md` says a plain `git worktree prune` behind an unplaced alias is not refused.
- The round on the surface control and three guards is merged (`ee6dc2cd2f`),
  and changes no release code.
  The reader of module lines refuses a `mod` statement at a file's first column that it cannot place,
  where it used to step over one;
  the surface reader reads the public members of a type a `pub use` carries,
  through the root's globs,
  so the list of published names gained fifteen lines,
  `GuardedCommand::ALL` among them,
  and holds 12,415;
  and three guards read spellings they could not:
  a direct `libc::syscall` in the commit path's files,
  a `Command::new` of any literal that ends in `systemctl`,
  and a write to `libc::STDERR_FILENO` in the note lane.
  Each new control was red first,
  and the `source_guard` module went from 225 tests to 231.
  A name behind a feature gate still counts as published,
  and the list's header names the three.
  What it chose waits in `doc/handover/questions-for-the-owner.md`.
- Issue 6641's round is merged (`229d5310eb`) and the issue is closed.
  A bare `!git` alias is judged in the one state its nested Git acts in:
  the directory Git runs the shell in,
  the `GIT_DIR` Git gives that shell,
  asked of Git itself,
  the options the caller typed before the alias name without their `-C` chain,
  and then the alias's words.
  All twelve rows the issue names reproduced before any change and now stop;
  of 111 rows seventeen moved against alpha.51,
  none to a run that changes state,
  and the build runs nothing that changes state which alpha.50 or alpha.51 refused.
  Two controls drive the built executable with real Git behind it,
  two go through `plan_invocation`,
  one holds the reading of the exported `GIT_DIR` in seven shapes,
  and one holds the slot refusals behind the same spellings;
  each was red under one of two plants.
  The round judged the one state,
  where its brief had read `SPEC.md` as both places measured:
  three commands that change nothing in real Git are refused for it,
  and the refusal does not say that files and index come from two places.
  Both wait in `doc/handover/questions-for-the-owner.md`.
- All five rounds are merged.
  The gate on `main` at `229d5310eb`,
  started at 2026-11-27T22:06:58-05:00,
  ran no test:
  in its last step the compiler of the test build was ended by `(signal: 9, SIGKILL: kill)` while the machine was out of memory ("Memory"),
  and the unit failed at 22:48:48 with no compile error printed.
  That is a build the machine killed and no verdict on `main`.
  The gate runs again from a command of the coordinating session that waits until `MemAvailable` plus `SwapFree` reads 40,000,000 kB on three readings a minute apart,
  for six hours at most;
  a Claude Code restart stops that command,
  and the next session starts it again.
  The measure is the coordinating session's own,
  for this gate alone,
  with the owner's veto open (`doc/handover/questions-for-the-owner.md`).
  Nothing in a release's dispatch reads the container gate:
  the registry's dispatch gate is the btrfs controls,
  which an alpha skips.
  So `0.6.1-alpha.52` is cut from the first green gate whose commit still matches `main` under the package's paths at dispatch,
  and no merge waits for it.
  Parts A and C of this file's history changed three files the wrapper's tests read
  (three lines added to the README,
  a module doc comment,
  and the comment header of the list of published names)
  and no wrapper test ran on them before their merge,
  because the machine had no memory for the build:
  the next gate is their first run.

#### What the linter's alpha.23 read found

A Claude Sonnet read,
same vendor and not independent
(`~/temp/agent/monochromatic-lint-alpha-23-release-review-2026-11-27/keep/review.md`,
scratch):
no High,
one Medium and eight Low points.
Over 16,081 lists and 48,243 runs no list moved between read and refused,
between exit statuses or in its set of findings against alpha.22,
with a comparison first shown able to see a move.

- Medium:
  a long run of whitespace after `file-uses` in a six-word line costs time and memory with the square of the run.
  At 64,000 characters alpha.23 took 3.3 s and 2.17 GiB where alpha.22 took 11 MiB,
  so the reader's four-mebibyte bound no longer bounds the cost
  (`readings_of_a_written_folder`,
  `layout_allow_entries.rs`).
- Low:
  five sentences that promise an edit the next run refuses or finds dead again;
  a README sentence the list reader contradicts;
  two points of the alpha.22 read neither fixed nor listed as left;
  and three controls that would stay green under a named edit.
- One round took all nine.
  The coordinator's pick,
  with the veto open,
  stays:
  the read,
  fix and release loop of this package ends at the first read that finds no High and no Medium.
- That round is merged (`de1bd36d08`).
  Each point was reproduced on the released binary first.
  The names a gap could have left are offered to the file system one at a time and none is kept,
  and no name is offered whose first folder is longer than the package folder's longest name.
  On a line of 64,033 characters the branch took 1.10 times alpha.22's wall time (range 0.73 to 1.21)
  and 0.97 times its peak memory,
  where alpha.23 took 981 times and 180 times,
  over three rounds of three arms in rotating order.
  Every sentence a dead line or a refusal prints is true for the edit it names,
  and the three controls the read named were each shown red.
  Over 16,081 lists and 48,243 runs no list moved between read and refused against alpha.23;
  2,370 differ in message text alone.
  U+2800 stays as written and the README says why:
  the set a message spells is Unicode's `Cf`,
  `Cc` and `Default_Ignorable_Code_Point`,
  and none of them names it.
  The README dates that measurement 2026-11-28,
  the day in UTC of evidence written at 2026-11-27T21:03:10-05:00;
  the merge of issue 6642's branch carries the correction.
  The round's first release build ran outside a capped scope,
  by its own report.
- Issue 6642's round is merged (`cdf69930fd`),
  after its branch passed the package's `lint`,
  `lint:rustfmt` and `test` tasks (1196 of 1196) on the tree that holds the other round,
  with the README's measurement day corrected to the host's own.
  The released fix replaced one space with a break and touched nothing else,
  so a word that ended the old line became a line of its own,
  written at the paragraph's opening depth.
  Now a fragment of one or two words that this pass's own break cut,
  and that ends at no break-point character,
  joins the line that continues its clause while the joined line stays under 120 characters;
  a line the fix writes takes the indent of the paragraph's first continuation line;
  and no line the author wrote is rewritten.
  Over the wrapper's source as it stood before the merge that brought the lone words,
  the released fix wrote 834 doc lines of one or two words and the branch 732,
  every one of which ends where the rule wants a line to end.
  The words of all 4,141 files are unchanged,
  by a comparison first shown to see one changed word.
  Six controls were each shown red.
  The wrapper's own doc comments are not repaired:
  that is a round of the wrapper's once a linter holding the fix is released.
  Its proposal,
  `doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`,
  measured 199,796 breaks at no boundary in paragraphs the rule reports nothing for,
  in 8,623 files,
  and ranks first the reporting of the 158,514 a removal fix can join;
  its three questions wait in `doc/handover/questions-for-the-owner.md`.
- `rust/avoidable-closure` runs on no host run here:
  its Dylint driver is absent and the linter does not download one,
  so every count of findings taken on this machine leaves that rule out.
  Started through `mise run //:lint:monochromatic-lint` it is skipped the same way,
  measured on `package/mpm-shadow/cli` at 2026-11-27T20:15:12-05:00.
  It is issue 6643,
  whose round built nothing and whose proposal is merged (`e63f6d9226`):
  `doc/planning/monochromatic-lint-who-provides-the-dylint-driver-and-what-a-skipped-rule-returns.md`.
  Nobody in this repository provides the driver:
  the plan holds the nightly,
  `cargo-dylint` and `dylint-link`,
  and no step builds a driver;
  this machine has no `~/.dylint_drivers`,
  and its `cargo` on `PATH` is the repository's shadow and no rustup proxy.
  A skip is a warning of the rule's own code at the package's `Cargo.toml`,
  merged into the findings,
  so neither code nor position tells it from a finding;
  it exits 0 unless `--max-warnings` is passed.
  In a container the round built a driver on its fifth attempt
  (it needed `llvm-tools-preview` beside `rustc-dev`,
  and a `TMPDIR` the image's `git` could write),
  and the rule then found six findings in `package/wg/cli-quicker-exempt` in about two seconds.
  It ranks first that the toolchain install builds the driver,
  which waits on the owner's pause of that install (issue 6316),
  and says a code of its own for a skip is worth taking with whatever else is picked.
  The issue stays open,
  and the choice is the owner's (`doc/handover/questions-for-the-owner.md`).
- `0.5.2-alpha.24` is release commit `40710212ed`
  (dispatched 2026-11-27T21:42:43-05:00,
  release run 46099406752 and publish run 46099490612;
  the follower's log holds `PUBLISHED`),
  locked (`071793f045`) and installed here,
  where `.cache/toolchain-bin/monochromatic-lint --version` says `0.5.2-alpha.24`.
  The install named no unresolved bin and no removed link,
  the exposure folder held 174 names before and after,
  and the session's `git` link was put back at 2026-11-27T22:03:21-05:00.
  Its second pass runs ("Rounds running").
  The gate reviews of the two proposals are back ("What the gate reviews of the linter's two proposals found").
  The wrapper's own doc comments are repaired by a round of the wrapper's ("Rounds running").

#### What the gate reviews of the linter's two proposals found

Two Claude Sonnet reads,
same vendor and not independent,
each of a proposal on `main` before it is put to the owner.
Neither proposal is ready:
each read breaks the ranking its question would carry.
Each is revised by a round ("Rounds running"),
read again,
and only then asked.
The reads are scratch that expires a day after its last change,
`~/temp/agent/gate-review-of-the-line-break-proposal-2026-11-27/keep/review.md`
and `~/temp/agent/gate-review-of-the-dylint-driver-proposal-2026-11-27/keep/review.md`,
so what they found is written here.

The line-break proposal
(`doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`,
issue 6642):
five High,
eight Medium,
three Low.

- Its "no boundary" is a test on six punctuation characters.
  `AGENTS.md` rule MD1 names no set,
  rule MD8 permits a hard wrap between inline spans and is never cited,
  and `AGENTS.md`'s own breaks before `and` and before a parenthesis would be findings.
- The test does not climb emphasis delimiters,
  so a sentence that ends inside bold counts as no boundary where the rule itself breaks after it:
  the first option and the existing rule cannot both be satisfied.
- The third option's stated gain is false:
  the join only looks at what a break the same pass inserted cut off,
  so the issue's own lone `the` stays.
  The coordinating session saw both on the installed `0.5.2-alpha.24` at 2026-11-27T22:36:55-05:00:
  a paragraph `Aaa bbb, ccc ddd eee` / `the` / `fff ggg hhh.` keeps its lone word,
  and `worktree_clone_add_route/mod.rs` on `main` holds one with no finding.
- "Returns to green" has no baseline:
  `main` already fails on `rust/max-lines` findings no fix clears,
  and the wrapper's commit policy runs one Markdown rule.
  The options leave out a first release at warn severity,
  a list that only shrinks,
  and the rule's own history,
  the owner's "Put the semantic line break findings on hold."
  among it (`doc/planning/repository-linter-stays-at-zero.md`).
- Part of the first option's 41,282 unfixable breaks are ones MD1's own limit of 120 forces,
  and the option that reports a break only when its whole clause fits under 120 is missing.
- The counts do not add up:
  221,518 less 9,860 is 211,658,
  not 199,796.
  The removal model is not the shipped guards.
  "One `--fix` pass clears them" is not shown.
  The class the issue names,
  a short line that itself ends at no boundary,
  was never counted.
  The examples are the first files in path order,
  four of them cut short.
  The harness,
  its output and its file list live only in scratch.
- Of the ranking's two pairs,
  the first holds in direction and not in its stated reason,
  and the second does not hold as written.
- Three points are about shipped code and wait for the second pass of `0.5.2-alpha.24`,
  to be routed with it:
  the join's test has the same blind spot for a fragment that ends inside bold,
  the README's "The fix never rewrites a line the author wrote."
  is no longer true of a joined line,
  and its sentence on "the deepest indent of a rustdoc run" looks reversed against `run_margin`.

The Dylint driver proposal
(`doc/planning/monochromatic-lint-who-provides-the-dylint-driver-and-what-a-skipped-rule-returns.md`,
issue 6643):
four High,
six Medium,
six Low.
What a skipped rule returns holds against the source.

- Three toolchain names are in play on this machine and no option says which directory a provider fills:
  the floating default has no `rustc-dev` and no `llvm-tools`,
  the dated one has both,
  and Dylint drops `RUSTUP_TOOLCHAIN` and files the driver under what `rustup show active-toolchain` says.
  Whether the nightly is pinned is the owner's question,
  left open by `doc/decision/rust-closure-lint-dylint.md`.
- "No rustup-proxy `cargo` on `PATH`" is false,
  and one option's disqualification rests on it.
  Read by the coordinating session on 2026-11-27 between 22:38:12 and 22:43:10 -05:00:
  `type -a cargo` lists the repository's two and then `/usr/bin/cargo`,
  a link to `/usr/bin/rustup`.
  `doc/troubleshooting/dylint-driver-build-needs-a-rustup-proxy-cargo.md` said the same in two places and now carries a correction beside each.
- An exit status for any skip would be red with a perfect driver:
  of 39 lock directories nine are exempt by name,
  and six of the thirty left carry prerequisite manifests.
- CI cannot start the linter at all:
  the last log of that step that could be fetched,
  run 41274002049 of 2026-11-01,
  ends `monochromatic-lint: command not found`,
  and the workflow on `main` installs `file-enforcer mpm-shadow cargo-shadow` before it runs the lint task.
  Open issue 6267 already records it,
  so no issue was filed.
  Every provider option delivers nothing to a pull request until that is fixed.
- The clippy clone happens only for a dated toolchain name.
  The installer's environment file is written per worktree and CI's steps do not read it.
  A code of its own for a skip conflicts with the amendment of 2026-11-07 as much as an exit status does.
  A published driver carries an absolute path into its builder's toolchain.
  The record of 2026-10-30 already ranked an installer-owned warm below the linter-side probe.
  Six options were not weighed,
  the baseline among them:
  the owner warms the driver by hand.
- Of the ranking's six pairs two do not hold as reasoned,
  and a disclosure of a skip is a complement to any provider,
  not an alternative ranked below one.

#### What `mpm-shadow`'s alpha.18 read found

A Claude Sonnet read,
same vendor and not independent
(`~/temp/agent/mpm-shadow-alpha-18-release-review-2026-11-27/keep/review.md`,
scratch),
with a real `rustup 1.29.3` in a container:
no High,
two Medium and seven Low points.
It demonstrated that the Rust row's programs come from the pinned toolchain
(`rustc` through the exposure folder prints the pin's `5f4effd57 2026-11-13` where alpha.17 printed an older toolchain's),
and that the removal deletes symbolic links no row declares and leaves files,
directories and hard links.

- M-1:
  the removal deletes another install's in-flight temporary link,
  and a second remover fails on a link the first already removed,
  so two installs at once can exit 1 where alpha.17's both passed;
  the folder is right afterwards and a rerun passes.
- M-2:
  the exposure folder's `mpm-shadow` link is deleted when the running binary is no installed copy,
  although an installed one exists and the link resolves.
  This repository's plan declares the row,
  so a repository scope keeps it:
  the three installs made in the main checkout since alpha.18 each named no removed link,
  with 174 names in the folder before and after.
- Low:
  the directory rule accepts the channel,
  a hyphen and any text that is no date,
  so `mine-two` answers for `mine` and a second host triple answers for the pin;
  a removal made before a later failure is never named;
  an ordinary failed install's message lost the true sentence that the next run publishes without downloading;
  "a later run removes it" does not hold across process namespaces;
  a stale doc comment;
  three controls that stay green under named edits;
  and `list` starts `rustup` three times with no bound on the wait.
- Three rounds take them,
  by area ("Rounds running").
- The round on the failed install's message is merged (`27b745b6dd`).
  All six messages of an ordinary install's failed publish,
  where the read counted five,
  end with one sentence:
  a later install of that version publishes the kept copy without downloading while the version's name holds no finished copy,
  and removes it as a second copy once the name holds one;
  an install in another process namespace leaves it;
  and `prune --toolchain` prints its name.
  Each message was built on alpha.17,
  on alpha.18 and on the branch,
  with the install that follows.
  The other namespace was a real one,
  a rootless container sharing one scratch folder:
  the install inside printed nothing and left the copy,
  `prune --toolchain` inside printed its `left` line,
  and an install outside then removed it.
  The recovery's flag that no test read is now a value of three kinds,
  held by controls for the two kinds a fixture can build.
  No control holds the message that needs two failed renames in one publish,
  nor either recovery arm inside a run's warning.
  The package's task passed 934 of 934 after the merge of `main`.
  What the round chose waits in `doc/handover/questions-for-the-owner.md`.
- The round on the Rust row is merged (`b16e1fdca2`).
  The three wrong directories the read named reproduced on this machine's own `rustup 1.29.3`,
  with two of six links,
  and then all of them,
  taken from a neighbour.
  The row's directory is now the parent of the path `rustup which --toolchain <channel> rustc` prints,
  one `rustup` start for each such row in an install,
  and the name rule is gone:
  rustup's own source shows the host triple cannot be worked out by another program.
  `list` reads one listing,
  the targets being its `rust-std-<triple>` components,
  so it starts `rustup` twice for such a row where alpha.18 started it three times.
  No deadline ships for `list`:
  the measurement says what an answer costs and not where a late one is cut off,
  and the README says so.
  A control holds the failing listing's line,
  red under the plant the read named.
  The package's task passed 938 of 938.
- The round on the exposure folder's removal ended 2026-11-27T21:30:28-05:00 with its report read whole,
  and its branch was joined with `main` by a round of its own,
  merged as `79c2c4abc7`:
  the Rust row's merge had changed `exposure.rs` under it,
  and the one conflict was resolved with both intents kept.
  The joined tree's package task passed 949 of 949.
  No control drives a postinstall step on a `rustup-toolchain` row,
  so the two call sites the join took over rest on the compiler;
  that gap is older than both rounds,
  and the second pass of `0.2.7-alpha.19` is asked to drive it.
  Both races of M-1,
  M-2 and the unnamed removal reproduced with the released binary.
  On the branch a temporary link's name carries the install that holds it,
  by the four facts the hidden names already carry,
  so a rebuild leaves the link of an install that runs or cannot be judged,
  and removes and names one whose install ended;
  the `mpm-shadow` link stays while it resolves into an installed copy,
  whatever binary runs the rebuild;
  a link another run took first is no failure;
  and a run that fails at a later removal still names the ones it made.
  Eleven controls,
  six plants,
  and the package's task 945 of 945 on its own tree.
  Its three questions wait in `doc/handover/questions-for-the-owner.md`.

`0.2.7-alpha.19` holds the three rounds.
Its release commit is `1cd66ac8df`
(run 46101889021,
dispatched at 2026-11-27T22:14:33-05:00),
made on a `main` that a records commit had moved eighteen seconds before;
how the run sent its commit on a moved `main` is not yet read from its log.
The lock is `ba118ea127`,
merged as `68bac882d7`.
`mise run toolchain:install` ran twice in the main checkout,
ending at 22:30:36 and 22:30:41,
each `0 installed, 67 unchanged, 0 failed` with no unresolved bin and no removed link,
the exposure folder held 174 names before and after each,
and the session's `git` link was put back at 22:30:41.
Its second pass runs ("Rounds running").
`git worktree remove` of the lock's worktree,
slow under load,
removed the worktree and then failed with "is not a working tree" (issue 6648);
nothing was lost.
The [real service exercise][wrapper-checks] at 2026-12-13T02:37:50+00:00 distinguishes the timing cases.

#### What `cargo-shadow`'s alpha.16 round did, and its alpha.17

The round on the four Low points of the alpha.16 read is merged (`05e0758cb7`).
It reproduced each with the released binary in containers:
the asking again is spent in 11 of 24 states,
five asks and about 0.86 s a call,
each now named in the README with its cost.
An ask the manager answers with a refusal of its own ends the asking:
three asks and a median of 56.5 ms with `app.slice` masked in a container's own manager,
where alpha.16 made five asks and took 895 ms.
Because a failed start that names the unit can be a transport that died,
a refused start is followed by one more ask,
which ends the asking only if the manager answers it.
The read of the host counts the transports systemd takes at versions 255 and 262,
quoted from systemd's own source.
Ten controls were each shown red,
and 48 calls begun inside 48 real reexecs of a container's manager all took the delegated route.
The package's task passed 978 of 978 after the merge of `main`.
`0.1.5-alpha.17` is release commit `2ff68958b1`
(dispatched 2026-11-27T20:26:16-05:00 from `05e0758cb7`,
release run 46093112468 and publish run 46093197842;
the follower's log holds `PUBLISHED`),
locked (`7f21ae4ef9`,
which reached `main` without a merge commit:
"How work is run side by side")
and installed here,
where `.cache/toolchain-bin/cargo-shadow --version` says `0.1.5-alpha.17`;
the install named no unresolved bin and no removed link,
and the session's `git` link was put back at 2026-11-27T20:35:23-05:00.
Its second pass,
a Claude Sonnet read,
same vendor and not independent
(`~/temp/agent/cargo-shadow-alpha-17-release-review-2026-11-27/keep/review.md`,
scratch),
was read whole.
It ran the two released binaries and a byte-identical copy of alpha.17 in containers whose own manager it could reexec,
mask and stop,
and found no High,
two Medium and three Low points.

- Medium 1:
  after a failed start,
  any answer to the next ask ends the asking,
  a path among them,
  which is then thrown away
  (`control_group_route_discovery.rs`,
  the arm that answers `may_be_put_again: false` for an answered confirm ask).
  A unit load that fails once,
  a start whose reply is lost and a start refused once each took the weaker path in every call of alpha.17,
  where alpha.16 delegated in every call,
  each state built with a stand-in in the ask path.
  With a real reexec aligned to the start,
  2 of 24 calls of the alpha.17 binaries took the weaker path and none of alpha.16's 12;
  with the reexec fired from outside,
  none of 12.
  The round's own calls in real reexecs never sent a start from the branch binary,
  because the recipe's layout keeps `app.slice` active,
  so they did not exercise this arm.
- Medium 2:
  with a stop job queued on `app.slice`,
  the first ask answers the path,
  no start waits behind the stop,
  and the scope's own start is refused as destructive:
  10 of 10 calls of the alpha.17 binaries failed (exit 1,
  or 101 in shadow mode),
  where alpha.16 waited about 3.7 s and ran in 7 of 7.
- Low:
  three edits no control would catch
  (the arm after a failed confirm ask and the path it discards,
  the sleep at the call site,
  an address beside a runtime directory);
  five record sentences that are wrong or imprecise;
  and a reexec that begins after the discovery fails the whole call in both releases,
  which no record says.
- Borne out:
  one `systemctl` program a call where alpha.16 started two;
  three asks where a masked slice took five and an answer that is no path took ten;
  the span spent in the eleven named states;
  and of 240 compared files 21 differ,
  each by the version or by the missing `start` row.
- `0.1.5-alpha.17` is the copy installed on this machine,
  so a build begun here while `app.slice` has a stop job queued fails until the next release.
- Weighed by the coordinator:
  every point earns a fix,
  in two rounds by area ("Rounds running"),
  one on the discovery's two arms with the control that holds them,
  one on the records and the two other controls.
  Issue 6645 states the two Medium points.
What the round chose that its brief did not decide waits in `doc/handover/questions-for-the-owner.md`.

Of the two rounds on the read of `0.1.5-alpha.17`,
the one on its Low points is merged (`bf4457e7bf`):
two new controls,
each shown red by the edit the read names,
five record sentences corrected against their sources,
and the package's task at 980 of 980 on its merged tree once the machine had memory again
(two runs inside the out-of-memory stretch failed one and two controls it does not touch,
and each passed alone).
It wrote the read's third Low point into the README and built nothing:
a reexec of the manager that begins after the route is discovered fails the whole call,
and whether a scope's creation is then tried again is the owner's choice
(`doc/handover/questions-for-the-owner.md`).
The round on the two Medium points runs ("Rounds running");
its branch is joined with `main` in one tree,
because both rounds change the same two records.

### Releases of 2026-11-27

Alphas of the wrapper and of the tools on its path are published unasked
(`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
"How far the permission to publish reaches").
A release is dispatched when `main` equals `origin/main`,
which the dispatch task checks itself,
and `main` may move while it runs
("How work is run side by side").
After every `mise run toolchain:install` in the main checkout the session's `git` link points at the toolchain launcher,
and it is put back on the build of 2026-11-22
(last at 2026-11-27T20:35:23-05:00).
Since 2026-11-28T17:24-05:00 it is not put back:
the AppArmor rules name the launcher and the daily update owns the link
("Started and done between 16:26 and 17:26").

Before a release note is written,
`git merge-base --is-ancestor <merge> <the last release commit>` says what the release before already held.

In `mpm-shadow`,
the pick not to repeat a start refused as busy is before the owner again
(`doc/handover/questions-for-the-owner.md`).

The lock names each tool by its own id:
`cargo:monochromatic-lint`,
`cargo:monochromatic-cargo-shadow`,
and plain `mpm-shadow`.
`toolchain:update` refuses an id the plan does not hold and writes nothing,
which is how `f8f678c26d` came to name `mpm-shadow` in its message and lock only the linter
(a comment on that commit corrects it).
A command line that changes into a worktree ends there when the change fails (`cd <worktree> || exit`):
on 2026-11-27 one `toolchain:update` ran in the main checkout because the worktree it meant was gone,
and only that refusal left the main checkout's lock as it was.

### What the split rounds left

On `main` at `6037c4e0f8`,
measured with the installed linter at 2026-11-27T20:12 -05:00,
the wrapper has no layout finding and 13 files over the budget,
down from 264 before the splits:
`foundation/lines_written_by_a_thread.rs`,
`health/doctor.rs`,
`health/doctor_filesystem.rs`,
`worktree/mod.rs`,
and nine files of `invocation/`.

- `foundation/lines_written_by_a_thread.rs` waits for the owner,
  with its loop.
- The rest wait for the move of group-folder files into child folders,
  round 7 of the plan's order,
  which follows rounds 4 to 6:
  the files of `invocation/`,
  `health/doctor.rs` and `health/doctor_filesystem.rs`,
  where a new sibling file needs a `group-file` line,
  and `worktree/mod.rs` (339 lines of module declarations).

A brief names a file over the budget only from the linter's listing of `main` taken when the brief is written.

The coordinator's reading,
not the owner's:
a branch is open when a round or a session works on it or this handover names it,
because each crate's reformat already conflicts with every older branch in these files
(`57bf0918fc` for the wrapper,
`f262797330` for `mpm-shadow`,
`b4ae047c05` for `cargo-shadow`,
`639f90484d` for the linter).
The briefs say so,
and tell a round to leave a file only for a branch whose newest commit is later than 2026-11-26T12:00-05:00.

Outside the wrapper,
`mpm-shadow`,
`cargo-shadow` and the linter have no file over the budget,
and the two `truepeak` files wait on their branch.

### What the rounds found

- The issues these rounds filed are on GitHub,
  and each is closed by a merged round except those with a round ("Rounds that ended,
  and what each left") and these,
  which stay open on purpose and wait in `doc/handover/questions-for-the-owner.md`.
  Issues 6555,
  6557,
  6559 and 6563 have merged proposals.
  Issue 6556 (Pi starts that end without a run) has its explanation and its printed line merged (`faa52ab2af`);
  sizing the two bounds from a measurement under load is the owner's.
  Issue 6566 (a landing reads and hashes every changed path,
  about 30 s for a change list past `MAX_CHANGES` under load,
  against native Git's 0.6 s) names a cheaper form that is a decision,
  not a repair
  (`doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md`).
  Issue 6571 (a passing control wrote under the real home cache) is fixed for every writer but one (`c1a3b33db5`):
  a worktree removal's service-side Git still writes there,
  and reaching it changes a signature release callers see
  (`doc/planning/cli-git-removal-work-cache-place-the-caller-hands.md`);
  the issue was closed by the fix's commit and reopened for that writer.
  Issue 6577 follows issue 6528,
  `cargo-shadow`'s install step refusing a command because a process "could not be stopped":
  the round measured that the kernel does not count a member that has exited and waits to be reaped,
  so the zombie reading was not the cause,
  and made the refusal say how long the stop waited and name each member left (`41b9597adf`);
  the 5 s the stop gives a killed scope was sized on a quiet host and is unchanged,
  and what refused under heavy disk load on 2026-11-26 is not known.
  Issue 6523 (`package/ide/app` does not compile on `main`) has its compile fix on `main` since `4df352241d`,
  and what is left of it is the owner's (a comment on the issue).
- The release gate runs the Rust suite and Clippy,
  a round runs the Rust modules it touched,
  and the coordinator's tip check ran `native:check`,
  Clippy and `source_guard`;
  where the TypeScript checks should run is a proposal for the owner (issue 6584).
- Issue 6586's round makes it impossible for the whole test process to reach this account's own service manager,
  and writes a proposal on whether the release should refuse to provision from a program that is not an installed wrapper.
- That the planted controls a round repairs still compile,
  and that a campaign notices each of them,
  is owed to the next `native:mutation:planted` run.
- A round's session cannot read `/var/log/audit/audit.log`,
  where a denial's record is and the kernel journal's is not:
  when a round reports a refusal only one program meets,
  the coordinator reads that log.
- The reload proof's control arm cannot pass:
  it needs a release from before the remedy of 2026-11-12,
  and its choices are
  `doc/planning/git-wrapper-reload-proofs-control-arm-without-a-pre-remedy-release.md`,
  ranked C > A > B there.
- Two proposals wait for the owner:
  `doc/planning/cli-git-notice-of-a-stopped-step-keeps-promising-a-stop.md`
  and `doc/planning/git-policy-cli-a-step-whose-watch-cannot-start.md`.
- A round's `edit` tool wrote a planning file into the main checkout and not its worktree
  (issue 6586's round,
  twice seen untracked there,
  gone later).
  The branch that fences a run's writes is held (issue 6378).
- `pnpm-shadow` and `search-shadow` print a refused start with the system's own answer;
  neither is released,
  because the standing answer on alphas does not name them
  (`doc/handover/questions-for-the-owner.md`).
- No real gate has run on the gate's reader of a container's control group yet:
  the next whole gate is its first.
- A wait loop is started with `run_in_background: true`,
  and a step that depends on a merge or a commit is issued after that command's notification,
  never beside it.
- `START_RETRY_BUDGET`,
  the five seconds a refused start is repeated for in `mpm-shadow` and in the wrapper's `push/start_retry.rs`,
  cites no measurement and no decision (issue 6597,
  no round yet).
- The two fence measurement scripts of 2026-11-21 under `perf/` can no longer measure what they measured:
  the crate no longer reads their switch,
  and this host takes another rung
  (`doc/planning/cli-git-fence-size-read-beside-source-check.md`,
  "The harness after 2026-11-27").
  They are lint-clean and kept;
  whether they are removed is the owner's.
- Issue 6578 is reopened for one `cargo-shadow-<id>.scope` unit that a round's last whole-suite run left,
  which no single module reproduced.
  The coordinator stopped the twelve units of that shape that had been left.
- Worktrees of ended,
  merged rounds are not all removed.
  A removal of eleven on 2026-11-27 removed none:
  five were held by orphaned shells,
  three are dirty,
  and three are refused with "validation failed,
  cannot remove working tree:
  '.git' does not exist".
- A second writer makes issue 6339's shape:
  a build in a worktree whose add was interrupted writes that worktree's own `cargo-shadow` stamp,
  and the owed ignored-state copy can then never finish
  (a comment on that issue has the round's lines).
- The Slint round (`f1957916b0`,
  the owner's "Finish the move (Recommended)",
  `doc/decision/rust-dependency-catalog.md`) left three points open:
  the IDE's two `wrap_keys` fixtures need re-measuring for parley 0.13.0 (issue 6523),
  the IDE needs one container run before it is called green,
  and the three regenerated locks were written by `cargo fetch`,
  not through `cargo-shadow`'s trust policy.
- `source_guard/standards_review_boundary_tests.rs` now treats the declaration of a module
  whose name begins with a service-only module's name as a declaration,
  not a mention (`3fd13e17fe`);
  the round marked it for the owner to weigh.
- Two rounds split the four byte-identical copies of `src/shadow_identity.rs` in different ways.
  A file that several crates must keep identical belongs to one round.

### Next

- Merge each round when it has ended and its report is read,
  by the merge bar in "Standing directions".
- The last whole container gate ran on `main` at `6037c4e0f8`,
  started 2026-11-27T20:13:13-05:00:
  12321 of 12321 passed,
  51 skipped,
  exit status 0,
  the first whole gate to run issue 6625's twelve controls
  (log `~/temp/agent/gate/gpc-gate-wrapper-next-alpha-on-6037c4e0f8-20261127T201313-0500.log`,
  scratch).
  The next runs on the tip that holds the wrapper's five rounds,
  before `0.6.1-alpha.52`.
- A new brief names `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`
  and,
  for the wrapper,
  its guide.
- A round starts through the driver package,
  one batch list for all the rounds started together:
  `mise run //package/pi-shared/subagent-driver:start-a-batch-in-its-own-unit -- --batch-file=<list> --deadline-seconds=7200 --output-file=<list's name>.out`,
  the list a JSON array of entries with `name`,
  `branch`,
  `prompt`,
  `cpu`,
  `memory`,
  `tasks`,
  `wall`,
  `provider` (`rate-limit-fallback`) and `model` (`writer`),
  the briefs beside it in `~/temp/agent/pi-runs`.
  Never several lists side by side:
  three at once on 2026-11-27 overlapped 27 worktree adds,
  each passed its fifteen-minute bound twice,
  and sixteen of thirty starts failed (issue 6563,
  `doc/planning/pi-round-start-failures-and-what-would-stop-them.md`).
  A start that failed that way leaves its worktree,
  and starting its entry again needs no add.
  The launcher removes the worktree of a run that ended idle with nothing uncommitted,
  and a run's whole report is in `~/temp/agent/<round>-scratch/keep/report.md`,
  which each brief asks for.
  A merge is made by hand in the main checkout,
  one branch after another
  ("How work is run side by side"),
  since the cleanup of 2026-11-27T15:26:37-05:00 deleted the coordinator's scratch merge script:
  the branch's tip equals its tip on origin and `main` is not behind origin;
  `git merge-tree --write-tree --name-only main <branch>` shows no conflict;
  `git merge --no-ff --no-edit <branch>`;
  then the branch's tip is an ancestor of `HEAD` and `HEAD^2` is that tip,
  before the merge is called landed.
  A branch whose package changed on `main` since the branch last took `main` in is merged with `origin/main` in a worktree first,
  and the package's format check,
  compile,
  Clippy and whole test task run there:
  on 2026-11-27 three `mpm-shadow` rounds merged with no textual conflict,
  and the merged tree did not compile.
  After the last of a run of merges,
  origin holds the tip before anything is built on it:
  when the commit service's push of `main` is refused with `GH009`,
  it does not try again,
  and one `git push origin main` clears it
  (`doc/troubleshooting/github-lfs-integrity-rejection.md`).
  A release commit of the linter counts as such a change for the wrapper:
  it writes the new version into `Cargo.toml` and `Cargo.lock` of `package/git-policy/cli` and of its fuzz sidecar,
  so a wrapper branch that took `main` in before it is checked again with it.
  That last check is not ceremony:
  on 2026-11-25T17:24:39-05:00 `git merge` returned 0 and no merge commit landed,
  while another session committed to `main` in the same second,
  and the script of that day printed the other session's commit as the merge.
  The wrapper removes the worktrees that hold a branch once it has landed
  (its README,
  "A merge that lands a branch also removes the worktrees that hold it"),
  and the merged lock branches of 2026-11-27 were gone from origin before the coordinator asked for it,
  by a step that was not read.
  A merged branch is then deleted by hand,
  locally and on origin:
  deleting issue 6620's branch locally left origin's copy
  (2026-11-27T15:19:09-05:00).
  Since issue 6620's merge the package's unit tests give every fixture's `git` the standing Git and no session place,
  so the TypeScript checks at `main`'s tip start nothing on the account's manager:
  at `bc24b2e688` `test:unit` and `lint:types` exited 0 on the pinned tree,
  the journal held no line for a fixture repository,
  and the shared link was as before.
- The wrapper's gate has tasks of its own,
  which the coordinator's gate of 2026-11-27 did not use and the next one does:
  `mise run //package/git-policy/cli:native:gate:main-tip` starts it on `main`'s tip in a capped unit,
  and `native:gate:verdict -- <log path> <deadline seconds>` reads its verdict.
- The `forbidden-strings` workflow has failed or been cancelled on every push to `main`
  since run 44656950451 of 2026-11-20T01:54:13Z,
  which is issue 6632.
  The workflow hands the scanner every changed entry as a file,
  and each of the 139 tracked links under `uses/` folders points at a folder,
  so each prints `read error: Is a directory`;
  run 46079689494 scanned 8149 entries and printed those 139 lines and no other finding.
  Its round is merged (`fc1c84b58e`),
  and run 46083398424 on that commit was green,
  the first since 2026-11-20:
  it left out the 139 folder links,
  said so,
  scanned 8017 entries and found nothing.
  The issue is closed.
  The step reads each changed entry's mode from `git diff --raw`
  and leaves out a gitlink and a link whose target on disk is a folder;
  it became two steps,
  because the linter caps a shell step's length and the old one stood at the cap.
  One thing is narrower than before:
  the old step checked a folder link's own name against the name rules before its read failed,
  and the new one does not.
  The released scanner's `--name-path` takes a link's target text under the link's name,
  so the workflow hands it both with no release of the scanner:
  issue 6633,
  whose round is merged (`af1647ef36`) and whose issue is closed.
  A third step,
  `Scan the entries left out of the file scan`,
  gives the scanner each left-out entry's own name,
  and for a link its stored target text,
  read from Git's object for the link and never through the link.
  Run 46086113778 on that commit was green in all three steps;
  its delta held no link,
  so what shows the step on real links is the round's run of the workflow's own step bodies
  with the released `0.6.2` binary on the delta `82d6a89596..60ecd08eef`:
  139 of 8158 changed entries left out,
  8019 files scanned,
  the 139 scanned by name and target text,
  every step exit 0,
  and a planted rule for `../` gave 139 findings there.
  The record is `doc/troubleshooting/forbidden-strings-scan-step-treats-tracked-folder-links-as-files.md`.
  The workflow cancels a run in progress when a later push arrives
  (`concurrency` with `cancel-in-progress: true`),
  so a run that must be read is waited for before the next push to `main`.
  Its open choices wait in `doc/handover/questions-for-the-owner.md`,
  beside what a positional link means inside the scanner.
  What the record's limits left was issue 6640:
  a changed link to a file had its stored target text scanned by nothing,
  and the whole-tree arm inspected no link and no gitlink.
  Its round is merged (`bed3564da4`),
  with both inspections in the workflow and the scanner unchanged at `0.6.2`:
  one step writes a record for each link and gitlink,
  a delta's from its changed entries and a whole-tree run's from the index,
  and the next hands the scanner each one's name and each link's stored target text in one call.
  The module holds 34 cases,
  each control red under one of seven plants,
  and on this repository's tree the whole-tree arm scans 139 links,
  clean,
  after a planted rule found 139.
  The issue is closed,
  on push run 46098402786 at `b16e1fdca2`:
  every step passed,
  the two new ones among them,
  and its delta of 33 regular files held no link.
  So that run shows the steps run and pass,
  and the scanning of links rests on the module's cases and on the round's own whole-tree run.
- `cargo-shadow`'s `src/lib.rs` holds 218 `mod` declarations and no function,
  and is the package's one `rust/max-lines` finding.
  Its round is merged (`60ecd08eef`),
  under the owner's "Keep 300,
  split everything"
  (`doc/decision/rust-files-keep-the-300-line-budget-after-the-vertical-reformat.md`):
  the file holds 201 code lines,
  because 52 test files are declared by the module they test,
  as the crate's newest modules already were,
  and a module that brings tests costs the file one line where it cost three.
  The crate's 731 public paths,
  and the release binary's help and version,
  are byte-identical before and after;
  the same 919 unit test names are there,
  527 under a new module path;
  and the package's task ran 968 and passed 968.
  Two tests that start their own binary with a filter naming their old path matched nothing after the move,
  failed in the first run,
  and name the new path now.
  A round that starts in this package from the alpha.16 read declares a test file the same way.
- The store fixture that tests of several packages build with `createSopsFixture`
  joined a tool's output when the tool exited,
  before its pipe had closed,
  so a store was now and then written empty or cut:
  issue 6410.
  Its round is merged (`25dec7b462`),
  with the branch of 2026-11-18 merged into it first;
  that branch and its review branch are deleted,
  and issue 2031 is closed by it.
  The runner joins at `close`,
  stops the tool's whole process group at a deadline,
  and names the failure.
  Measured by the round at 2026-11-27T18:35:53-05:00,
  with eight children in flight and 80 waits per arm:
  joined at `exit` the whole document arrived in 0 of 80 waits,
  joined at `close` in 80 of 80.
  The default deadline of 2,000 ms then failed four `sops --encrypt` calls falsely
  when the driver's unit suite ran under `CPUQuota=400%`,
  so a second round sized it from a measurement and is merged (`e948095a53`);
  the issue is closed.
  With the deadline lifted by a loader that rewrote the fixture module in memory,
  one run of the driver's suite per cap logged every fixture call:
  at `CPUQuota=400%`,
  36 calls,
  median 104.2 ms,
  slowest 4,597.5 ms;
  at `CPUQuota=1000%`,
  36 calls,
  median 39.3 ms,
  slowest 513.7 ms.
  The default is 15,000 ms,
  the deadline the reader gives the same `sops` child,
  and the suite then passed whole at `CPUQuota=400%` with the shipped default
  (228 `[PASS]` lines and no `[FAIL]`).
  A true hang costs 15 s once where it cost 2 s.
  Why 32 test files run under a 400% cap:
  the repository's own test runner sizes its workers from `availableParallelism()`,
  which reads the affinity mask and not the control group's `cpu.max`;
  the cure and its cost are in `doc/troubleshooting/subagent-driver-suite-fails-under-host-load.md`.
  What both reports left waits in `doc/handover/questions-for-the-owner.md`.
- The driver package's unit test task ran its tests against the built copy and did not build first:
  issue 6635,
  whose round is merged (`8e4a0505bf`) and whose issue is closed.
  The task declares `depends = ["build"]`,
  as `package/zip-writer/core` and other packages already do,
  so mise builds before the first test file starts;
  a test asks mise for the task's dependency list and was red before the declaration.
  Shown before the change,
  with no edit:
  a built copy older than a source file ended the task with status 1,
  two files failing to load while 72 ran against the stale copy and passed;
  with no built copy 75 files failed to load.
  After it both states print 229 `[PASS]` lines and no `[FAIL]`.
  The cost is the build's own 5.053 s per run.
  `depends` and not a `run` list,
  because a `run` entry is handed the words after `--`,
  which name test files here;
  the root `mise.toml` says never to use `depends`,
  and that sentence against the tree is a question for the owner.
  The round counted 96 more packages whose unit tests import a built copy their task does not build,
  and the root aggregate `test:unit` builds nothing:
  issue 6637 holds the list,
  and none was changed.
- Rounds wrote edits into the main checkout on 2026-11-27:
  the round of issue 6632 by its own report,
  and the round of issue 6625 as the coordinating session found
  (the wrapper's `SPEC.md`,
  one of its test files and a planning document).
  Each brief said to read a file "on `main`",
  the round opened the main checkout's copy,
  and its next edit landed on the path it had opened.
  The coordinating session saved the files' differences as one patch in the round's `keep/`,
  put the main checkout's copies back with `git restore --no-enforce-worktree -- <paths>`
  (the way the wrapper's refusal of `git checkout -- <path>` names,
  once a patch is saved),
  and told the round,
  which applied the patch in its worktree.
  Its first note said the restore was done before it was;
  a second note corrected it.
  The gate did not build the stray test:
  its image is built from the gate's own worktree,
  and the probe's name is nowhere in the gate's log.
  A brief names a file to read as the worktree's copy,
  never as "on `main`";
  the brief rules say so now,
  and every live round was sent a note.
  Issue 6636 asked for such an edit to be refused;
  its round is merged (`6037c4e0f8`) and the issue is closed.
  The driver hands every run's Pi a second extension that refuses an `edit` or `write` call naming the main checkout,
  outside `.claude/worktrees/`,
  and answers with the worktree's copy of the path;
  a Pi the driver did not start loads nothing,
  and a run with no worktree is handed the word `off`.
  A run's record keeps the path of every `edit` and `write` call whole.
  The round's tests use a stand-in Pi,
  so the coordinator showed it with a real one after the merge:
  a probe round started 2026-11-27T20:11:05-05:00 had its edit and its write of two ignored files under the main checkout's `.cache/` refused
  (the one file still held its old word and the other did not exist),
  and its write in its own worktree succeeded.
  A shell command that writes into the main checkout is not refused,
  which the package's README and the brief rules say.
  The round's three open points wait in `doc/handover/questions-for-the-owner.md`.
- Worktrees and branches of ended rounds were cleared at 2026-11-27T20:15 -05:00 and after:
  110 local branches and 9 of origin's whose tip is on `main` are deleted,
  and the worktrees whose branch was merged by a merge commit,
  that hold nothing uncommitted and that no process names or stands in,
  are removed.
  Kept,
  each for its reason:
  six whose tip is not on `main`
  (`clone-rung-partial-clone-of-a-dirty-source`,
  `fence-faster-size-reader`,
  `fence-size-read-beside-source-check`,
  `integrate-worktree-removal-held-commit-control-failed-in-two-gates`,
  `pi-prewarm-of-a-new-worktree-acts-only-on-the-entry-it-checked`
  and the review worktree of the driver's queue of runs);
  and six whose branch is merged but that hold uncommitted paths,
  from 4 to 25,522 of them,
  which nobody has read
  (the three `pi-break-wrapper-file-loops-*`,
  `pi-split-cargo-shadow-cli-lean-files-and-crate-root-over-the-line-budget`,
  the second part of `pi-split-mpm-shadow-cli-toolchain-files-over-the-line-budget-second-wave`,
  and `pi-split-wrapper-merge-files-over-the-line-budget-4`).
- A merge of a branch whose worktree still stands makes the wrapper hand that worktree's removal to the commit service,
  and says so in a notice;
  check that the folder,
  the local branch and origin's branch are gone afterwards.
- Owner questions wait in `doc/handover/questions-for-the-owner.md`,
  among them the next step a typed network command names at a new host key
  (`doc/planning/cli-git-typed-network-command-next-step-at-a-new-host-key-design.md`).

### Scratch expires after a day

The owner set `/etc/tmpfiles.d/temp.conf` on 2026-11-26 to `d /home/user/temp - - - 24h -`.
`systemd-tmpfiles-clean.timer` runs daily (next at 2026-11-27T15:26:37-05:00) and 15 minutes after a boot,
and the home dataset is mounted `noatime`,
so a file under `~/temp` survives only if it changed in the last 24 hours.
The owner,
the same evening:
"Don't promote anything in ~/temp that breaks repo rules or plain broken into the repo.
If you can't move everything before the scheduled cleanup,
too bad.
That is for you to learn."

So the coordinator's private launchers,
merge lanes and gate runner under `~/temp/agent` expire
and are not carried into the repository.
What replaces them is built in the repository by its own rules;
until then a round starts through the driver package's commands
and a merge runs by hand under the merge bar.
801 repository documents cite paths under `~/temp/agent` (3827 citations,
counted 2026-11-26),
and those citations point at nothing once the cleanup reaches them.

### The session wrapper is a build of 2026-11-22

`.cache/monochromatic-git-policy-cli-bin/git` links to
`.cache/wrapper-built-by-cargo-from-main-ee0cf2268b-2026-11-22/monochromatic-git-policy-cli`.
That build predates `4acb1b04b6` (2026-11-24T19:39:21-05:00),
so every `git worktree remove` warns and keeps the removed worktree's service journal
because it "holds rules-repository,
a file this release does not know";
the kept journals are harmless and sit in `~/.local/state/monochromatic-git-policy-cli/service/`.
`0.6.1-alpha.47` (release commit `68af165851`) is unpacked at `.cache/wrapper-release-0.6.1-alpha.47/`,
and its sweep,
run by absolute path,
removes them.
The session link stays on the reviewed build:
the AppArmor rules name that exact path,
and pointing them at a newer build takes the fresh review that waits in `doc/handover/questions-for-the-owner.md`.
`mise run toolchain:install <tool>` in the main checkout re-points that link at the toolchain's launcher,
whichever tool it names:
on 2026-11-27 at 01:47 an install of `cargo:monochromatic-lint` did,
and the coordinator put the link back on the reviewed build about a minute later.
Until 2026-11-28 the rule here was to read the link after any toolchain install in the main checkout
and put it back if it had moved.
Since 2026-11-28T17:24-05:00 the rules name the launcher too,
by the owner's answer,
and the link is left where an install puts it.

### Threaded-only test failures

A control that passes in the gate and fails in a threaded `cargo test` is that control's defect
(`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"Tests hold as threads of one process").
A `panicked at` line from a thread named `git-policy-worker` in a combined run is not a failure:
it is the wrapper or the service started as a child by the fault-limit controls,
by the same guide's section.

### Memory

Memory is judged by the stall and by `MemAvailable` plus the ZFS ARC above `c_min`
(`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`).
No start or merge check waits on memory or on a spacing between starts:
the coordinator had applied both,
and the owner,
2026-11-26:
"I didn't tell you to apply the 3 minutes apart and memory test rules."
At 18:25 that evening,
with 58 worktree adds copying at once,
the disk stall read `some avg10=76.24` and `MemAvailable` 10290 MiB:
each add through the session wrapper copies about 39,000 ignored entries,
the cost the owner's hold of 2026-11-18 on heavy worktree use names.

On 2026-11-27,
with 23 rounds started between 21:11 and 21:42 -05:00,
the first builds of those rounds ran together.
At 21:48:24 `MemAvailable` read 1549 MiB,
swap held 50,404 of 66,219 MB,
and the memory stall read `full avg10=46.85`,
with `rustc` holding 28.8 GiB resident and seven guests each holding about 24 MiB of swap.
At 21:49:53 `MemAvailable` read 5833 MiB and the stall `full avg10=3.13`.
`systemd-oomd` killed nothing;
its limits are 90% of swap used and a memory stall of 60% for 30 s.
One start was lost in those minutes:
the driver's guard that asks which `git` a session would run waited 10 s for the wrapper's `--help` and refused the round,
which started from a list of its own afterwards (issue 6646).

The machine ran out of memory a second time that night,
for longer.
Eleven `run-p*.scope` units of the rounds ended with the result `oom-kill` between 22:34:15 and 22:48:09.
`systemd-oomd` wrote "Marked ... `mvm-libvirt-session.service` for killing" at least fourteen times between 22:47:44 and 22:48:10,
with memory used at 66,220,068,864 of 66,220,068,864 bytes and swap used up to 65,982,111,744 of 66,219,667,456;
the unit stayed active,
started 20:03:51 with no restart,
and its seven guests were running at 22:49:20.
Why a marked unit lived is not known.
The wrapper gate's compiler was ended by signal 9 in those minutes.
At 22:51:42 `MemAvailable` read 0 kB and `SwapFree` 2,267,792 of 64,667,644 kB,
with eleven `rustc` processes and nineteen rounds;
at 22:57:32 they read 7,961,472 kB and 15,256,480 kB.
Whether the kernel's own killer or a unit's limit ended each build was not read:
the kernel's log gave this account nothing.
What held the memory was read at 23:20:27,
in a third such stretch:
the unit that holds the guests,
`mvm-libvirt-session.service`,
held 29,937,127,424 bytes of memory and 50,694,000,640 of swap with ten guests running,
and the whole of `agent-work.slice`,
where the rounds' builds run,
held 15,762,833,408 and 1,350,725,632.
Each guest is at `mvm`'s default of 8,192 MiB,
which the owner kept until the crate split (`doc/planning/mvm-guest-memory-held-for-a-rounds-life.md`).
That reading counts what was left:
it was taken seconds after twelve builds had been killed,
with three compilers alive.
Over its life the builds' slice has peaked at 55,702,958,080 bytes of memory and 56,149,524,480 of swap,
and the guests' unit,
since it started at 20:03:51,
at 33,109,938,176 and 52,823,150,592
(`MemoryPeak` and `MemorySwapPeak`,
read at 23:25:24),
so neither is shown to be the larger at the moment the memory ran out.
What both readings of the night show is that the guests' unit holds about 50 GB of the 64.7 GB of swap the whole time,
whether a guest is in use or not,
and a build holds its peak for minutes.
The builds are what the machine kills when the swap is full.
The coordinating session first wrote here that the fourteen rounds compiling the wrapper were the load,
and then that the guests were the largest holder;
the first was read off the process list and the second off a reading taken after the kills,
and the peaks correct both.
Between 23:15:47 and 23:19:55 twelve more scopes ended `oom-kill`,
and at 23:19:36 `SwapFree` read 55,744 kB of 64,667,644 with `MemAvailable` at 0.
From 23:06 to 23:20 the stall's `full avg300` stood between 30 and 54:
every task that could run was stalled on memory for a third to a half of that time.
By the owner's criteria for a level of agents at once the stall fails no level
(`doc/handover/agents-at-once-on-this-machine.md`,
"What counts as the ceiling"),
and those criteria do not speak of a killed build.
What the coordinating session did:
it started nothing that compiles the wrapper,
wrote the live rounds one note ("Rounds running"),
put the gate's rerun behind a memory reading ("What the wrapper's alpha.51 reads found"),
and started a unit that writes one reading a minute for six hours,
`memory-readings-once-a-minute-on-the-night-of-2026-11-27`,
to `~/temp/agent/memory-exhausted-on-the-night-of-2026-11-27/keep/readings-once-a-minute.txt`.
It stopped and froze no round.
Whether rounds that compile the wrapper get a bound of their own is the owner's question
(`doc/handover/questions-for-the-owner.md`).
The record is `doc/troubleshooting/systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md`.

## Initiatives

### The ZFS worktree route

Why:
on this machine's ZFS pool `git worktree add` falls back to slower routes,
and the owner made a ZFS route the first priority on 2026-11-17.
The design is decided in `doc/decision/cli-git-zfs-worktree-design.md`
and built step by step from `doc/planning/cli-git-zfs-worktree-implementation-plan.md`.

State,
at 2026-12-07T11:36:15-05:00,
read from `main` at `78bc14069b04985dd6fee4cba5aef43fdec759ff`,
with every claim about code,
a release or an arm read there in this round.

What is whole:
the route's code,
in six merges of 2026-12-04:
the watches comparison a clone fill reaches (merge `2c049fcbce`,
2026-12-04T13:31:44-05:00),
`zfs-root write-boot-units` (merge `1c060d6a13`,
2026-12-04T14:09:16-05:00),
the sweep's check of the checkout's covered entry before its first attach (merge `6b957824ed`,
2026-12-04T14:49:30-05:00),
`doctor`'s report of the route's checks from one gather (merge `2a0a2933ec`,
2026-12-04T17:14:06-05:00),
`zfs-root shutdown-unmount`'s built pass (merge `efe6496e4f`,
2026-12-04T17:34:34-05:00),
and the sweep's private propagation first (merge `0902097df3`,
2026-12-04T18:19:12-05:00).
All six are carried by the release `monochromatic-git-policy-cli-v0.6.1-alpha.62`,
`c2a49086ce`,
2026-12-06T17:48:16Z:
the command `git tag --contains <commit> --list 'monochromatic-git-policy-cli-*' | sort -V | head -1`,
run for each of the six,
answers that tag for each of them.
Beside those six merges,
the removal route serves a person's `git worktree remove` of a bound slot in a release,
first carried by `monochromatic-git-policy-cli-v0.6.1-alpha.53`,
as `doc/planning/cli-git-zfs-worktree-implementation-plan.md` records,
in "Status and sources",
its note added 2026-12-04T19:19:00-05:00;
the order is `worktree_clone_removal_proof_and_plan/removal_command_path.rs:163`,
called at `worktree_copying/worktree_removal_of_a_bound_clone.rs:430`;
and the add route's one gate is the checkout's own dataset name,
`monochromatic-git-checkout`,
whose leaf name `zfs_mounted_dataset/the_dataset_names_the_design_fixes.rs:41` fixes,
with the gate at `worktree_clone_add_route/add_route_gate.rs:196` to `:214` and `:273` to `:284`,
which `worktree_copying/worktree_copy_forward.rs:347` hands a planned add to.
So nothing in the code keeps an add off the route once the migration has mounted the checkout from that dataset.

The code still leaves these undone,
each named by the package's own records and none of them met by a run:
the backup coverage check,
which still answers unknown,
and reading the space guard's effective settings for the scope comparison
(the Sanoid configuration comparison itself now runs from `the_sanoid_coverage_read`),
the wrapper reading the handler's progress file to give up early,
whose `gives_up` has no caller outside its own file,
`worktree_clone_forced_removal/the_progress_file_reads.rs:176`.
Open work also includes the settle that would destroy what a failed add made,
which `SPEC.md` records as not built,
under its heading "The add that registers a ZFS clone before it fills the slot",
in its sentence "That decline is the interim until plan step 16's settle lands".
The settle and the early stop still need checks against a real guest.

Note added 2026-12-11T12:37:28-05:00:
The [integration record][wrapper-checks] covers the ignored-file copy after a successful clone fill.

Met by a run since,
as of 2026-12-05T01:31:50-05:00:
the guest arm that reads `doctor` on a migrated checkout (merge `4e86bb2917`,
2026-12-05T01:27:10-05:00) read the boot setup's line as unknown,
and it answers unknown whatever stands on the machine,
because the gather hands the check a constant,
`machine_route_facts/the_facts_a_later_step_owns.rs:75` and `:111` to `:122`,
moved by `70788a74b5`,
where `SPEC.md:1025` to `:1032`,
now under that page's heading "The ZFS route's checks",
and V7 of `doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md` say the line reads the gate,
the files beside it and the datasets under the checkout.
A round is briefed for that read and held until two others merge:
`git-policy-cli-doctors-boot-setup-line-reads-the-plan-s-files-the-key-unit-and-the-datasets-under-the-checkout`.
The covered entry's line,
`boot-protection`,
answers unknown in the same shape against `SPEC.md:1033`,
now under that page's heading "The ZFS route's checks",
and no round is briefed for it yet.
Overtaken since `c0f49c2575`
(merged 2026-12-06T10:19:46-05:00):
that line now reads the covered entry,
because the gather hands the check one read of the entry at the checkout path
and the account of the folder above the checkout
(`machine_route_facts/the_covered_entry_read.rs`),
and a folder above the checkout that cannot be read leaves the check's unknown in the gather's list,
which the route section prints in the line's place.

Note added 2026-12-07T11:36:15-05:00:
the round the 2026-12-05 note was held for has merged,
and the round queued for the mount table has too.
The boot setup line's round merged as `70788a74b5` (2026-12-06T06:14:06-05:00):
the gather reads `machine_route_facts/the_boot_setup_read.rs` for the plan's files,
the key unit and the datasets under the checkout,
and hands that read to the boot setup's check,
so the line answers the machine in front of it.
The mount table's round is `4f585a2851` (2026-12-05T01:41:28-05:00),
which merged as `334c21e0f2`:
the gather reads the table it is handed,
so no control of `machine_route_facts` reads this machine's mounts,
which `machine_route_facts/the_machines_route_facts_tests.rs` states.

`doctor` prints the checkout record the boot gate's modes read on a line of its own:
`checkout-record`,
in the order `doctor` lists its checks,
between `service-unit` and `backup-coverage`,
as `health/doctor_zfs_route/check_outcome.rs:184` to `:186` names them.
A record that stands prints pass with its root-owned path,
the checkout it names,
its dataset,
GUID,
pool and container;
no record prints a finding at the path with the command that records one;
a file the reader refuses prints unknown with the reader's own reason.
The pinned section text of a machine where nothing of the route is configured holds the line,
`package/git-policy/cli/src/native/machine_route_facts/the_route_section_when_nothing_is_configured_tests.rs`,
from merge `96625da5c5`,
2026-12-07T07:26:01-05:00,
whose feature commits are `33dbdabc55`,
`096e3ea4c8` and `101592b046`.
The direction is the owner's V7,
"doctor prints the whole boot setup",
recorded in `doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md`,
and the owner-answers record of 2026-11-29 names the owner's choice 6 beside it,
`doc/decision/cli-git-zfs-root-modes-the-eleven-choices-of-the-one-program-design.md`,
with the layout the session took on 2026-12-07,
under that record's "The session's determinations of 2026-12-07T05:16:33-05:00 from the same gate read (veto open)",
as `096e3ea4c8`'s own message says of itself.
The line's seven controls have no red in any log yet,
as `96625da5c5`'s own message records.

The two guest arms no run had shown at 2026-12-04T22:23:18-05:00 have each run since,
and each has a page on `main`.
A real shutdown with an idle clone and with a busy one has its page,
`package/git-policy/cli/doc/the-step-19-stop-line-runs-the-pass-in-a-real-shutdown.md`,
added as `bd14970ed5`,
2026-12-05T08:37:26-05:00,
whose green log reads `STEP19-STOP idle=unmounted`,
`STEP19-STOP busy=held` and `STEP19-STOP counts=2-1-1-0`.
A real boot with a clone standing has its page,
`package/git-policy/cli/doc/the-step-19-boot-arm-reboots-the-guest-and-boots-the-built-openzfs.md`,
added as `75ef8ed402`,
2026-12-05T01:25:02-05:00,
whose arm a run of 2026-11-30 met red by two faults of its own driver,
a reboot asked without root that answered "Interactive authentication required" and was reported as done,
and a guest that loaded the image's own `spl` module,
and whose page holds the boot's own `STEP19-BOOT` lines.
The other three arms a run has shown:
`doctor` on a checkout this migration made,
whose reading is
`package/git-policy/cli/doc/doctor-s-route-report-on-the-checkout-the-pages-migration-made-2026-12-04.md`;
the watch arm of a clone fill (`binary/binary_zfs_step_21_watch_arm.rs`) passed in six runs on rented machines
(`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/measured-2026-11-29-driver-zfs-step-21/summary.tsv`,
its `arms-passed` column),
and the propagation step's arm (`checkout_propagation/propagation_guest_arms_tests.rs`) passed in the run that
`doc/planning/cli-git-zfs-private-propagation-guest-measurements.md` records.
Each of the route's fourteen controls was shown red once by a planted fault,
and what `doctor` prints on a host where the route is not configured is pinned
(merge `b5bfa38ec5`,
2026-12-04T21:47:49-05:00;
`package/git-policy/cli/doc/the-zfs-routes-fourteen-controls-each-shown-red-once-and-doctors-two-arms-pinned.md`).

The release that carries the six pieces is out,
so a person can write the runbook's units with `zfs-root write-boot-units`:
`monochromatic-git-policy-cli-v0.6.1-alpha.62`,
`c2a49086ce`,
2026-12-06T17:48:16Z.
The newest tag is `monochromatic-git-policy-cli-v0.6.1-alpha.67`,
`287ba7dd4d`,
2026-12-07T14:14:05Z,
which `git tag --list 'monochromatic-git-policy-cli-v0.6.1-alpha.6*' --sort=-v:refname | head -1` answers.
Clippy is green on `main`:
each ring provider call carries an expectation that names the deprecation it meets,
`standards_review/standards_review_client.rs:366` to `:370`,
and `standards_review/standards_review_client_tests.rs:555` to `:559`,
as the page beside it puts it,
`package/git-policy/cli/doc/a-deprecated-ring-provider-call-carries-an-expectation-until-the-provider-is-decided.md`,
under "The two calls",
and no issue stands for it.
The gate after alpha.67 ended with exit status 0,
with Clippy 64 s at status 0,
14,069 tests run and 14,069 passed,
as `package/git-policy/cli/doc/the-gate-after-the-release-of-0.6.1-alpha.67-2026-12-07.md` reports.
The newest three gates each ended status 0.

The December 7 workstation inventory was superseded by the [December 13 cutover][checkout-page].
The agent completed the migration and live tests in the window the owner opened.
The owner still decides the following items.

- whether and when to reboot the workstation,
  after a separate check for active sessions and unsaved work,
- that the release carrying the six pieces is qualified,
  since only the owner declares a release qualified,
  as `doc/planning/cli-git-zfs-step-23-host-kernel-qualification-run.md` says of itself under its title,
  and the run recorded there measured the release of 2026-11-26,
  merged as `0c4064831d`,
  2026-11-26T06:53:52-05:00,
  not one carrying these six;
- whether the propagation service and its drop-in stay,
  which its decision takes provisionally:
  it "is dropped if the guest measurement shows that it misses a replacement typed by hand or that it loops",
  as `doc/decision/cli-git-zfs-checkout-propagation-repair.md` says,
  under "Which triggers the route adds";
- and three points no round has put to the owner:
  the gate `zfs-root write-boot-units` writes names no key-loading unit,
  writes no unit for a nested dataset,
  and writes five files in all,
  as `SPEC.md` records,
  under "The boot and shutdown units,
  and the one root mode that writes them";
  a sweep whose checkout is mounted can only report the covered entry,
  because the flag is read while the checkout is unmounted,
  as `SPEC.md` records,
  under "The checkout's covered entry verified before the first attach";
  and that read takes the account of the folder that holds the entry,
  where no configuration key pins a user id,
  as `SPEC.md` records under that same heading.

The session determines the route's values,
by the owner's instruction of 2026-12-04T08:44:17-05:00,
that magic numbers are its own to determine,
and that it prefers none:
the mount and unmount waits,
where `PROVISIONAL_MOUNT_REQUEST_DEADLINE` is a typed 30,000 ms,
at `worktree_clone_mount_protocol/mount_request_wait.rs:66`,
and step 9's unmount has no constant of its own;
step 22's retention estimate after the first [live storage readings][checkout-page],
and whether the three forced waits stand,
which are the session's picks with the owner's veto open,
at `worktree_clone_forced_removal/forced_arm_numbers.rs:66` and `:89` and `:163` and `:195`,
and in `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
under "The three waits,
which are the session's picks with the veto open".
For each,
a wait bounded by progress or read from the program that owns it comes before a typed number,
and a number that stays cites a guest measurement beside it.

The remaining sequence is the owner's chosen reboot,
the boot checks and step 23 qualification.
Only the owner can declare that qualification.
The live worktree checks record actual mount and removal behavior on the existing boot.

Held behind the route:
`gh issue list --label 'blockedBy:zfs-route' --state open --json number --jq length` answered 20,
at 2026-12-07T11:28:15-05:00,
and the label's description is "Waits for the Git wrapper ZFS worktree route (owner hold on heavy worktree use,
2026-11-18)".
6377 carries no label and its body still reads as held,
although the owner's answer of 2026-12-02 took the hold off it and three others,
as `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` records,
under "The hold of 2026-11-18 on heavy worktree use is over";
and 6370's work is merged as `1be5690f05` while its label stands.

Where each record is:
the survey this state replaces is the planning page of 2026-12-04,
`doc/planning/cli-git-zfs-worktree-route-what-is-left-between-main-and-a-persons-add-2026-12-04.md`,
whose fifth section,
"The shortest order from today to a person's add taking the route on this machine",
holds the shortest order as it stood that morning;
each step's state is `doc/planning/cli-git-zfs-worktree-implementation-plan.md`;
the design and its decided answers are `doc/decision/cli-git-zfs-worktree-design.md`,
with the evidence and the open items in `doc/planning/cli-git-zfs-worktree-design-proposal.md`,
and the owner's answers in two records of 2026-11-28 and 2026-11-29;
the person's acts are `doc/runbook/zfs-checkout-migration-and-boot-setup.md`;
the behaviour is `package/git-policy/cli/SPEC.md`,
`package/git-policy/cli/README.md` beside it,
and the code under `package/git-policy/cli/src/native/`;
and the gate's own state is the gate page beside the code,
`package/git-policy/cli/doc/the-gate-after-the-release-of-0.6.1-alpha.67-2026-12-07.md`.
No pool,
dataset,
unit,
flag or property of this machine was changed by this round.

### The crate split, and the layout rules that land before it

Why:
the ZFS route's rounds build this crate alone,
and one build of it peaked around 6.6 GiB,
of which half its test code left out measured 4.7 GiB
(`package/git-policy/cli/doc/development-profile-measurements.md`,
"Memory per build,
measured 2026-11-25").
The owner chose how to cut it on 2026-11-25 at about 22:05:
"Window after live rounds (Recommended)".

State,
at 2026-11-26T18:55-05:00:
the split's round 1 merged as `3418cdaebc`,
round 2's 19 files that were over the budget before the reformat merged in five branches,
and the owner's "Keep 300,
split everything" put every Rust file over 300 lines in a round
("Rounds that ended,
and what each left").

The layout rules `AGENTS.md` sets for every crate are switched on for this one,
with every finding of the two rules on a list that only shrinks,
by the owner's answer "Everything now,
untangle over time."
(`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`,
"What the list holds").
`toolchain.lock.json` locks `monochromatic-lint` `0.5.2-alpha.17` (`d413a71714`).

Every crate outside this one is formatted by the root `rustfmt.toml`,
which the owner set on 2026-11-25.

### The wrapper's test gate tells the truth

Why:
one gate on `main` per batch of merges is the check the batch rest on afterwards,
and a control that fails once in a gate for no fault of the product costs a round each time.

State:
the gate's known causes are lettered in
`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`,
with what each fixes and the runs each appeared in.
Cause H,
the two standing failures,
is diagnosed and fixed in its controls
(issues 6466 and 6468).
AppArmor enforcement costs `main` no test now,
and every rule the work needed is in
`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
with the owner's "Always widen apparmor."
A denial the work meets is answered by a rule in the profile's `local/` file,
never by moving the work aside and never by naming the profile.

Next:
run the next whole gate on `main`'s tip,
read its window's denials with `list-denials-in-a-window.ts`,
and start a fix round for any failure outside the recorded baseline.

#### The Markdown the line-break sweep left out

`monochromatic-lint`'s `markdown/semantic-line-breaks` still reports in the files the whitespace-only
sweep of 2026-11-23 left out,
because the branches that were changing them could not take the diff:
`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md` alone reports 683 findings on
`main`,
and everything under `package/git-policy/cli` was the same.
Both are fixed (`beb61ec46b`):
4,062 findings in 480 files,
with `bin/` and `e2e/` left as they were while the round of issue 6612 worked there;
that round fixed the two findings one file kept.
The installed linter applies that fix itself with `--fix`,
which changes whitespace only,
so the scratch script of 2026-11-23 is not needed.
On 2026-11-27 it took 76 findings out of `package/mpm-shadow/cli` (`ee8871b190`)
and 11 out of `package/cargo-shadow/cli` (`f6b4dc0947`),
every one in a Rust doc comment,
and 778 out of five Markdown files of `package/pi-shared/subagent-driver` (`e6026dbd46`),
whose six Markdown files render to the same text as before,
in a window when no round worked in those packages:
in a worktree per package,
each changed file was equal to its old text once whitespace and comment markers were taken off,
`cargo fmt --check`,
`cargo check` and Clippy exited 0,
and the whole test task passed,
910 of 910 and 968 of 968.
The wrapper's fix was checked the same way,
and three ways more:
of 6,789 changed Rust lines none began with anything but a doc marker;
the linter reported no layout finding and no processing failure,
as before;
and the `source_guard` module (225 of 225) and the two modules whose tests read `SPEC.md` passed.
The same count,
of changed lines that are no doc comment,
is zero for the two packages' merges too.
`bin/` and `e2e/` need no sweep:
measured on `main` after issue 6612's merge,
the package holds no `markdown/semantic-line-breaks` finding.
The driver package's build,
`lint` and `lint:types` exited 0 in its worktree,
and its unit suite printed 228 `[PASS]` lines beside one failure that is not the fix's:
the store fixture of issue 6410,
which the Next list names.
`cargo-shadow`'s `src/lib.rs` is over the line budget,
305 code lines against 300,
and the Next list names its round.

#### The release passes

`0.6.1-alpha.47` is released from `68af165851`.
Its two Sonnet passes are read and their fixes are on `main`,
except the owner's two follow-up refusals,
which are in their merge check
(`doc/decision/cli-git-alpha-47-release-pass-two-removal-answers.md`).
The next alpha follows the next batch's gate.

### The desktop stays usable under agent runs

Why:
the desktop froze for minutes on 2026-11-22 under this session's runs.

State:
two kernel settings,
`vm.watermark_scale_factor` 125 and `lru_gen` `min_ttl_ms` 1000,
are in force and kept across reboots by `/etc/sysctl.d/90-vm-watermark-scale-factor.conf` and
`/etc/tmpfiles.d/lru-gen-min-ttl.conf`,
by the owner's "Install both files (Recommended)" of 2026-11-24
(`doc/decision/memory-settings-persist-and-lfs-url-mask-shows-short-segments.md`).
The swapping that followed was `kswapd` and not the ARC,
and the fix that held was Madvise defrag with `compaction_proactiveness` 20;
the measurement,
its limit,
and the zram writeback to the old NVMe are in
`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`.
`systemd-oomd` reads the cgroups again since AppArmor's rules allow it.

Next:
after the next reboot,
read both values once to confirm the files applied them.

## Held work

The wrapper and driver backlog waits under the owner's hold of 2026-11-18,
and other packages' work waits for the owner to name it.
It lives on GitHub,
by the owner's standing instruction of 2026-11-23
(`doc/agent/triage-labels.md`,
"Blocked work"):
an issue that waits on something carries a `blockedBy:<specific>` label,
most of them `blockedBy:zfs-route`,
some `blockedBy:owner-decision`,
some `blockedBy:wrapper-focus`,
and a few another issue's number.

What no public tracker holds,
or that is no issue:

- When the held queue is drained,
  the coordinating session re-reviews the whole wrapper effort once.
- Nothing of the WireGuard tools (`package/wg`) is deployed.
  Deploying is the owner's act,
  it takes a live connection down and up,
  and its steps were written for the owner on 2026-11-11 in a scratch digest,
  not in the repository.
- A scan on 2026-11-14 found secret values in the saved sessions of six Pi runs.
  Those sessions are never resumed or opened,
  and rotating the values is the owner's.

## Things a new session would not find elsewhere

- Do not run `pnpm install` in a new worktree (issue 6339).
- The coordinating session makes a host change the owner has authorised itself,
  with the passwordless `sudo`,
  and does not hand it back.
  The owner,
  2026-11-23,
  after enabling `audit-rules.service` when the session had left that to the owner:
  "I didn't need to run it myself but I just ran it as a courtesy."
  The rule against acting on the system service manager in the skill `pi-as-subagent` binds the agents a
  session briefs.
  The checkout migration is the agent's act by the owner's answer of 2026-11-24;
  the other ZFS host changes are the agent's act,
  logged (owner,
  2026-11-26),
  and the owner picks the moment of the migration and of any reboot.
- No round runs `mise run toolchain:install`,
  not even for one tool in its own worktree:
  it waits for issue 6316,
  in the owner's words
  "Because we need to make mpm-shadow prefer system package managers on non-atomic distros first."
- An answer from the owner changes the bar for reviewers that are already running.
  Send it to each of them in the turn it is recorded.
- A question to the owner blocks the coordinator until it is answered.
  Start every round that can run before asking one.
- A round's report is not evidence of its edits.
  Read the diff before a design goes to the owner or a branch is merged.
- A Pi round can hang in one command of its own without the driver noticing.
  The coordinator's watcher for that was a script in scratch,
  and it expires with it.
- The repository's tool links live in the main checkout's `.cache/toolchain-bin`,
  so `monochromatic-lint` and `file-enforcer` are there and not in a fresh worktree.
- Orphaned cargo build folders under `~/.cargo/build`,
  left by integration passes,
  are not removed without the owner.
- The checkout migration is the agent's act (owner,
  2026-11-24);
  the other ZFS host changes are the agent's act,
  logged (owner,
  2026-11-26),
  and the owner picks the moment of the migration and of any reboot.
  Old drives stay read-only and unwiped until the ZFS route is released.

## The evening of 2026-11-30: rounds on the owner's answers, and what the session itself owes: state at 2026-11-30T17:58:33-05:00, with how the work is run brought up to 2026-11-30T19:26:01-05:00

Unapproved and non-final;
the owner declares completion.

The owner's answers of 2026-11-30 are in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
in its four newest sections;
the newest,
from 17:31 to 17:39,
covers a public reproduction repository,
the worktree rule's shape,
the order of a two-force removal,
and four points of the move to iwd alone.

### Rounds running, each to be read whole and merged by the merge owner when it ends

Handed out at 17:43 and 17:56:

- The Git wrapper:
  a two-force removal makes the refusals its own reads allow before the clone leaves its slot
  (issue 6793;
  the owner's "Refuse first").
- A design page:
  a two-force removal ends what stops the clone's own unmount before the plan,
  ending in a question
  (the owner's "End it before the plan" decided only that it does).
- The page on holders the scan cannot see:
  a fourth revision that asks nothing and adopts what the records decide.
- The Git wrapper:
  a person's merge gets its word pass whichever way the command names its repository.
- The move to iwd alone:
  a way back that works beside the stand-in package,
  copies kept fresh by a hook and a unit that also dry-runs the way back,
  and the corrections of the fourth gate read.
- OpenSnitch:
  the reproduction runs on a machine fresh from its image
  and stands as the files of its own repository,
  in `doc/troubleshooting/opensnitch-forked-child-judged-as-its-parent-reproduction/`.
- The Git wrapper:
  six library tests on `main` expect text the crate no longer prints.
- The Git wrapper:
  two controls that pass alone and alternate under the whole library run.
- The Pi driver:
  the rebuild unit's install and removal ask the account's service manager for no reload.

Older rounds still running then:
controls that fail on a wall-clock bound,
the `mvm` destroy that answers done only when the machine is gone,
and a `cargo-shadow` round on empty scopes.

Resumed at 18:01:19,
each to bring its branch up to `main`,
the last two of the eight rounds on the wrapper's alpha.58 reads:
the forced act ends only a process shown to hold the clone,
and a copy that ended always leaves its record.

### What the session itself owes

- **The public reproduction repository.**
  The owner chose "Public now" at 17:31:06.
  It is not created yet:
  read whole,
  the workflow cannot pass on a machine fresh from its image
  (nothing generates the protocol file before the daemon is built,
  nothing puts the daemon's configuration where the script reads it,
  and the folder the kernel objects are installed into is never made).
  When the round has merged:
  copy its folder to scratch with no remote,
  read every file whole,
  make one commit whose author and committer are the account's noreply address,
  with no upstream issue,
  address or name in its message,
  create `opensnitch-forked-child-judged-as-its-parent-reproduction` public and standalone,
  and get two runs in which the stock job fails on its asserting step and the patched job passes.
  Every fix the runner forces goes into the folder on `main` first.
  Then the record gets the link,
  the visibility and the dates,
  and the filing question goes to the owner.
- **The plugin `refresh-before-load` is installed** in the account's Pi settings since 17:53:17,
  with the package's own task
  (`mise run //package/pi-plugin/refresh-before-load:put-this-plugin-first-in-the-account-settings -- --check` reads it,
  `--remove` takes it out).
  Measured by its round:
  on Pi 1.7.0 a reload does not import a rebuilt plugin file again,
  so the session that sets off a rebuild keeps the older code,
  and the next start loads the rebuilt files.
  Told of that at 2026-11-30T18:06:38-05:00,
  the owner chose to keep it as installed.
- **The rebuild unit is not installed.**
  Its task asks the account's service manager to reload,
  and a reload of that manager has a recorded failure on this workstation
  (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).
  Install it with its task once the round that removes the reload has merged.
- **No rehearsal of the network switch is run by the session**:
  the owner's later answer takes the first rehearsal out of the switch.
  The corrected page gets a gate read,
  and the switch itself is a boot the owner chooses.
- **The polkit rule.**
  The owner answered the page's four questions in its fourth reader's corrected words:
  a polkit rule and no second account;
  the 118 action ids;
  no for the twelve power ids when the helper cannot run;
  and the Claude Code shared command group matched too.
  Rule `RXS` of `AGENTS.md` now names `--slice=agent-work.slice`.
  A round started at 18:18:00 writes the rule,
  its helper,
  the two profile lines and the install's commands to those answers and shows them on a rented machine.
  Nothing is installed on the workstation.
  After its merge:
  a Sonnet read of the rule and the install commands,
  then the session places the three root-owned files with `sudo --non-interactive`,
  reloads the profile,
  runs the page's check that can raise no dialog,
  and logs the widening in `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`.
- **Gate reads before questions.**
  The design page on ending what stops the unmount gets a Sonnet gate read when it merges,
  and so does the corrected page on the move to iwd alone.
- **The worktree-place policy** is decided and not built:
  nothing is built until the owner says the ZFS clone route has landed.
- **Releases.**
  Published on the evening of 2026-11-30,
  each after a green dry run:
  `mpm-shadow` `0.2.7-alpha.30`,
  `search-shadow` `0.2.3-alpha.3` and `pnpm-shadow` `0.1.3-alpha.3`.
- **The wrapper's `0.6.1-alpha.59`.**
  The gate on `main` at `16d3943026` ended red at 18:30:05:
  13,264 tests,
  eight failed
  (`~/temp/agent/wrapper-gate-on-main-tip-before-alpha-59-2026-11-30/keep/verdict.txt`,
  and the log under `~/temp/agent/gate/`).
  Six are the stale expectations a round already mends.
  Two are new and are a regression of the code:
  both tests of `native_binary` `worktree_removal_around_a_volume` about a mount point,
  where the removal now exits 2 and prints a second sentence that contradicts its report
  (from `2105956edc`).
  Beside the gate,
  the package's unit tests failed on the planted-controls harness digest,
  oxlint ended with fourteen errors,
  and the type check passed.
  Rounds started at 18:34:14 on each:
  the removal that leaves a mount point;
  the package's TypeScript unit tests and oxlint;
  and one more,
  not a gate step,
  that gives the rented machine an action for the binary target,
  which the rented actions do not run.
  The release waits for five rounds
  (the two alpha.58 rounds resumed at 18:01:19,
  the six-test round,
  the mount-point round and the TypeScript round)
  and then one whole gate on `main`,
  green.
- **The shadow tools' next alphas.**
  The three alphas published on the evening of 2026-11-30 each had a Sonnet second pass,
  copied into the package's `doc` folder as `second-pass-read-of-<version>-of-2026-11-30.md`:
  `mpm-shadow` `0.2.7-alpha.30` (no high,
  four medium,
  nine low),
  `pnpm-shadow` `0.1.3-alpha.3` (four low),
  and `search-shadow` `0.2.3-alpha.3` (one medium,
  seven low).
  Every finding was judged worth a mend,
  and ten rounds started between 18:34 and 18:44 take them,
  grouped by code area,
  each writing under its own findings' headings in the read's file.
  Three of them change the folder of source all four shadows copy
  (the bound on arrival hops,
  the marker's reader,
  and the start that shows a digit as a started program's process name),
  so they merge one at a time with the copies check between.
  One round closes,
  by its commits,
  the `search-shadow` issues whose own reproduction it ran and saw mended.
  When a tool's rounds have merged,
  its next alpha goes out and gets its own second pass.
  `cargo-shadow` has seven merges since `0.1.5-alpha.27` and one round still running;
  its alpha follows that round,
  and brings its copy of the shared folder level with the other three.
- After any merge that changes `pnpm-lock.yaml` or `pnpm-workspace.yaml`,
  `mise run prepare:pnpm:install` is run in the main checkout,
  or no start rebuilds a plugin.

### How the work is run now

- **A round that changes the wrapper's crate builds on a rented machine**,
  with a machine prefix its brief gives it
  (`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`).
  A prefix given later by inbox note is also appended to the round's own prompt file,
  because the watch on rented machines takes a machine's owner from the prompt that names its prefix.
- **The provider's quota**,
  read at 13:32:37 after the owner raised it:
  10 machines,
  34 cores and 430,080 MB in each of nine regions.
  `c3-16-flex` is the size of a round's build machine,
  the session's pick under the owner's "fewest total minutes",
  open to a veto.
- **The firewall.**
  The script that hands out rounds runs a check first and starts nothing
  when a program rounds connect with has no allow rule
  (`~/temp/agent/briefs-script-of-2026-11-29/check-the-firewall-has-a-rule-for-every-program-rounds-connect-with.sh.txt`,
  scratch;
  issue 6787 asks `wg/cli-quicker` for the same check as a command).
  The daemon runs the patched kernel program since 15:36:12;
  the way back is the release 1 package file in the recipe folder.
- **Watches run as user units and write to disk**,
  under `~/temp/agent/watches-that-outlive-a-claude-code-restart-2026-11-30/keep/`:
  on deny answers of the firewall,
  on rented machines without a running round,
  on the hardware's first attested line,
  and on the pool reaching 75 percent.
  A file that is empty or absent means nothing was seen.
- **No round starts a guest on the workstation.**
- **The merge owner** merges a branch that changes the driver's source itself,
  after a build,
  one run of the unit tests and the type check in a worktree of its own,
  with a fifteen-minute watch for a failed start afterwards.
  A branch whose scan for machine identifiers exits non-zero is named to the session unmerged,
  whatever the merge owner reads the findings as.
- **Two merge owners since 2026-11-30T19:15-05:00**,
  so merges no longer wait in one line.
  One takes every round whose run folder begins `mpm-shadow`,
  `pnpm-shadow`,
  `search-shadow`,
  `cargo-shadow` or `shadow-identity`
  (its digest and read list:
  `~/temp/agent/merge-owner-of-the-shadow-tools-2026-11-30/`,
  scratch);
  the other takes the rest.
  Pi plugin branches merge as driver source does:
  one at a time,
  with a start watched clean between two.
- **Two rules a merge owner follows since the merge of 2026-12-01T17:19:18-05:00**,
  each from a mistake of that afternoon;
  the merge bar itself is unchanged.
  When two rounds that touch one struct,
  trait or name are merged in one sitting,
  the later branch is searched for every use of what the earlier removed or renamed:
  a merge compares text,
  so each of two branches can merge cleanly and the two together fail.
  That happened twice on 2026-12-01.
  The crate's library test target did not compile on `main` from 15:56:53 to 17:19:18
  (error E0560:
  a field the round on issue 6820 had removed was still set by the control of round C3's seat),
  and the guard `every_test_wait_is_bounded` is red on `main` since 15:55:16
  (a ledger line of the round on issue 6809 names a control that the round on issue 6824 renamed;
  issue 6859).
  No text handed to a shell holds a backtick:
  two commands quoted that way inside a merge's message were run by the shell at 17:19,
  in the main checkout,
  and the message lost them.
  Both answered that the name is no working tree,
  so nothing was removed,
  and a comment on commit `2fe6b78011` gives the lost words.
- **A loop resumes rounds without the session**,
  as the user unit `resume-rounds-and-name-silent-ones-every-five-minutes-2026-12-01`
  (twelve hours from 2026-12-01T07:28:27-05:00,
  so until 19:28:27;
  its script and log are scratch,
  `~/temp/agent/briefs-script-of-2026-11-29/resume-rounds-and-name-silent-ones-every-five-minutes.sh.txt`).
  Every five minutes it resumes a round a provider error ended
  (a member's server error,
  every member held,
  a full pool,
  and the sentence "Completion request failed.
  Please try again."),
  and a round that ended idle with a branch that does not merge into `main`,
  naming the conflicting paths in its note;
  a round is resumed at most three times,
  then the log says "left for a person".
  It also writes one line,
  to `silent-rounds.txt` in the watches' folder,
  for a running round whose feed has been silent for 45 minutes.
  Never run one of its two resume scripts by hand while it runs:
  on 2026-11-30 at 19:14 a hand run and the loop each wrote the same three rounds' notes,
  and the loop's copy overwrote a note the session had added to.
  The unit ends at its bound whether or not rounds are still being handed out:
  the unit of 2026-11-30 ended at 07:13:52 on 2026-12-01,
  and no loop ran for 14 minutes,
  until the session saw it and started this one.
  A session that still hands rounds out starts the next unit before the bound,
  under a name that carries that day's date,
  with the same script and a log of the same name.
  Stop the unit when rounds are no longer being handed out.
- **Why the loop exists**,
  measured at 19:07:44 after the owner asked whether the work could run more in parallel:
  the machine was not the bound
  (load 8 on 30 threads,
  25 GiB of 62 available,
  no retry or error event in any running round's feed).
  What held work back:
  two rounds had each sat about eleven hours inside one tool call with nothing naming them
  (issue 6795;
  the driver's overdue watch runs only while a session runs it,
  and none was running);
  six ended rounds stood unmerged,
  two since early afternoon,
  because one merge owner read them in one line and a conflict or a provider error waited for the session to write a resume by hand;
  and of 678 open issues marked ready for an agent,
  16 named one of the seven packages rounds work in,
  none of them carrying a `blockedBy` label.
  Rounds were started on 8 of those 16
  (2 more wait on one of the 8,
  3 were dropped as reaching past the seven packages,
  1 had its round already,
  1 is the session's own deletion of a branch,
  and 1 asks for a decision) on the reading that an issue with no `blockedBy` label is not held;
  the owner has not confirmed that reading.
- **Rounds that wait on a merge are started by a unit**,
  never by the session's memory.
  The user unit `start-two-search-shadow-rounds-once-the-stop-line-words-round-has-merged-2026-12-01`
  (started 2026-12-01T08:41:03-05:00,
  twelve-hour bound,
  log under `~/temp/agent/` by the same name)
  fetches every two minutes until `origin/main` holds the merge of the round on `search-shadow`'s stop-line words,
  then starts two batches:
  the round that leaves `ncdu` uncapped,
  and the round that gives standard error a pipe and a bound of its own.
  All three change the same stop line and the same sentences.
  A second unit,
  `start-the-mpm-shadow-update-round-once-the-machine-wide-sentence-round-has-merged-2026-12-01`
  (started 2026-12-01T09:06:53-05:00,
  the same bound),
  waits for the round on `mpm-shadow`'s machine-wide sentence,
  and then starts the round that builds `update <tool id>@<version>`.
  The first unit started both of its rounds at 09:15:54 and 09:17:40 and has ended.
  A third unit,
  `start-the-shared-lookup-round-once-the-round-on-pnpm-shadow-issue-6754-has-merged-2026-12-01`,
  was started at 09:19:41 and stopped by the session a few minutes later,
  before it had started anything.
  Its round is the one allowed to change the shadow tools' shared folder `src/shadow_identity/`,
  so that the lookup of a real tool can say it could not read a candidate's identity
  (the finding the round on issue 6767 left,
  merge `51115b0ce9`).
  Its brief told the round to pass such a candidate over,
  which no record decides:
  a real tool that is executable and not readable would then never be started,
  where today it runs.
  A Sonnet reader judged what the lookup does with such a candidate
  (`~/temp/agent/gate-read-of-what-the-shadow-tools-lookup-does-with-a-candidate-it-cannot-read-2026-12-01/keep/review.md`,
  scratch),
  and the session read its review whole:
  no lookup changes what it chooses,
  and the stop line says so when the stopped copy cannot read its own file.
  That is in the decision record under its heading on a lookup candidate whose identity cannot be read,
  with the one other way open to a veto in `doc/handover/questions-for-the-owner.md`.
  The withdrawn brief was never started.
  A new one,
  `one-round-the-shadow-tools-stop-line-says-when-the-stopped-copy-cannot-read-its-own-file.py`,
  was handed to the starter at 2026-12-01T09:57:49-05:00,
  after issue 6754's round had merged as `2b4d61d0c1`.
  A fourth unit,
  `start-the-round-on-issue-6831-once-the-landings-stat-data-round-has-merged-2026-12-01`
  (started 2026-12-01T09:34:00-05:00,
  the same bound),
  waits for the round that carries the staging index's stat data,
  and then starts the round on issue 6831 with the prefix `wc-`:
  a landing matches every index entry against every changed name,
  the second scan issue 6744 named beside its tree walk.
  Issue 6744 is closed for the walk,
  which merge `d9d3599ea8` mended,
  with a comment that gives the measurements and names issue 6831.
  If a unit reaches its bound first,
  start it again with the script of the same name under `~/temp/agent/briefs-script-of-2026-11-29/`.
- **The plugin rebuild units are installed** since 19:22:52,
  with `--repository=<the main checkout>` named,
  because the task's default takes the package folder and the wrapper refuses its Git question there
  (issue 6796,
  a round is on it);
  `--check` passes.
  Kept output:
  `~/temp/agent/pi-plugins-rebuild-unit-installed-2026-11-30/keep/install.txt` (scratch).
- **A brief's sentence on closing issues**,
  mended at 19:38 on 2026-11-30.
  The shared text every brief of this session opens with said "Write no `Closes` line in a commit",
  while task lines asked for one;
  two rounds ended with their issue mended and open (6775 and 6780,
  both closed by hand with the round's runs).
  The shared text
  (`~/temp/agent/briefs-script-of-2026-11-28/guest-memory-answers-four-rounds.py`,
  scratch) now says a `Closes #<number>` line is written only for an issue the task names,
  and only when that issue's own check passes;
  twelve running rounds that carried both sentences got a note saying the task line decides.
- **Started after the section's first count**,
  each confirmed running:
  the mvm round on issue 6797
  (the whole unit run is red on `main` in two files);
  `cargo-shadow-cli-the-readme-says-what-its-copy-of-the-arrival-rule-does-and-the-crates-own-tests-hold-each-sentence`;
  and `search-shadow-cli-the-reading-of-ripgreps-widening-flags-is-held-against-the-real-tool-for-every-pair-of-them`
  (handed to the starter at 19:39:01).
  Issue 6798 is the process-name defect two reports name;
  the shared-start round is on it.
- **Gate readers out since about 19:30**,
  four,
  each writing `keep/review.md` in a scratch folder under `~/temp/agent/`:
  `gate-read-of-six-wrapper-questions-2026-11-30`,
  `gate-read-of-six-shadow-tool-questions-2026-11-30`,
  `gate-read-of-the-unmount-designs-fourth-revision-2026-11-30`,
  and `gate-read-of-two-mvm-network-questions-2026-11-30`.
  An ASK verdict goes to the owner through the question tool the turn it returns.
- **The public OpenSnitch reproduction** is
  `https://github.com/Aquaticat/opensnitch-forked-child-judged-as-its-parent-reproduction`,
  public since 2026-11-30T19:43:36-05:00,
  in the poster's account,
  standalone.
  Its tree is this repository's folder
  `doc/troubleshooting/opensnitch-forked-child-judged-as-its-parent-reproduction/`,
  and its staging copy is scratch
  (`~/temp/agent/opensnitch-forked-child-judged-as-its-parent-reproduction-public-repository-2026-11-30/repo`).
  The copy has a remote,
  so a commit there is a publish:
  a change lands in this repository's folder first,
  and three things are made again before the commit there:
  the whole read of the difference,
  a scan of every file for an address,
  a host name,
  an identifier and a path of this machine,
  and the comparison of the two trees blob for blob.
  A push starts a run of the workflow unless the commit's message holds `[skip ci]`,
  which a commit that changes nothing the workflow runs carries.
  The eleventh commit,
  `d1e4ccca62`,
  was made at 2026-12-01T08:11:23-05:00 with that mark and pushed:
  the README counts seventeen runs,
  and a new file keeps the log lines the counts rest on,
  because the service keeps a run's log for 90 days.
  Counted over the seven runs of ten tries,
  the `stock` job showed the fault in five runs and on 15 of 70 tries,
  and the `patched` job on none of 70;
  the folder's README holds every run with its link.
  The session's read before that publish found two false sentences in the new file's head,
  which commit `ba802d72d3` corrected first.
  The copy's commit service is what pushes a commit made there,
  so it stays up while a publish is owed.
  The copy is scratch and expires a day after its last change:
  after the last publish its service is stopped,
  so that no service is left serving a folder that is gone.
  Owed before the filing question goes to the owner:
  the rounds on the draft and the record,
  two measurements on rented machines,
  runs of the workflow on two more upstream lines,
  and a second gate read.
  A round prepares those runs since about 08:45 on 2026-12-01
  (machine prefix `xy-`):
  the workflow takes a line,
  each with its own checksum and patch,
  shown on a rented machine first.
  After its merge the session reads the whole diff,
  publishes,
  starts the two runs by hand and adds their links to the README.
  The patch itself has a measured defect
  (merge `fb70b5571e`,
  the folder whose name ends `what-a-threads-exit-does-under-the-patch-2026-12-01`):
  it removes a live process's table entry when a thread that is not the leader exits.
  No connection was judged wrongly in the shape measured,
  and a sibling thread's exit losing an exec event is read from the source and not measured.
  This workstation has run that patch since 2026-11-30T15:36:12-05:00
  (package `opensnitch-ebpf-module-git`,
  release 2),
  and it stays installed:
  the stock program brings back the fault the patch mends.
  A round mends the patch since about 09:02
  (machine prefix `xz-`):
  an entry goes only when a program's last thread ends,
  measured against stock and the old patch,
  into a folder of its own.
  Owed after it:
  a round that carries the mended patch into the record,
  its patch file and the public folder;
  and a question to the owner before a mended program is installed here.
  The patch built the same as stock in every cell of upstream's matrix that builds
  (merge `886e90d792`).
- **A question dialog holds the whole session**:
  no tool call is made while one is open.
  The first of the night stood from 2026-11-30T21:11:30-05:00 to 2026-12-01T04:05:14-05:00.
  The two merge owners went on until their rounds ran out,
  three rounds they held for the session's word waited,
  and one rented machine stood without a round from 21:20:16 until its round was started again at 04:14:21.
  The second stood from 2026-12-01T04:56:47-05:00 until its answers were found at 06:12:19.
  Both merge owners merged through it,
  and the wrapper's merge owner destroyed a machine left without a round,
  by a standing word the session gave it for that case.
  In that time two runs ended on a provider's spent balance,
  at 05:14:58 and 05:45:11,
  and waited until about 06:13 to be started again:
  nothing but the session restarts such a run.
  So the third dialog waited for the router's mend for that answer,
  which merged as `245e8d789e` at 07:46:08,
  and it stood from 07:47:55 to 07:48:33.
  The fourth stood from 08:29:54 to 08:32:17,
  after a read that no run had ended in a way only the session restarts.
  Before a dialog the session gives the wrapper's merge owner its standing words for the time it is open:
  a leftover machine is destroyed,
  the resume loop is started again at its bound,
  and the install is run after a merge that changes the pnpm lock.
  Starting a round,
  resuming one by hand and anything that publishes outside this repository stay the session's.
- **The owner's answers of 2026-12-01** are in the decision record
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`),
  under two headings:
  when a two-force removal looks for the processes that stop the clone's own unmount,
  and four answers of the morning of 2026-12-01.
  On the unmount,
  the refusals a removal can make from reads now come before it asks for the unmount
  (merge `44ceb5511f`),
  and the plan of the rest is on `main`
  (`doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md`,
  merge `429878e2bf`):
  18 rounds in seven waves,
  each with the files it changes and the files it must not.
  Its first wave runs since 07:41:31,
  with the machine prefixes `xq-` to `xv-` and one round that needs none.
  A later wave's round starts when the merges its section names under "Waits for" are on `main`.
  The plan writes the four points the answer left open as questions,
  and a Sonnet reader runs on them since 07:38:55
  (`~/temp/agent/gate-read-of-the-four-points-the-unmount-answer-left-open-2026-12-01/keep/review.md`,
  scratch).
  On the four:
  the advisor's criteria are amended
  (merge `98f991ec93`);
  rounds run on the desktop notification for a named call and on the words for the cleanup's accepted limit;
  and the bound on `search-shadow`'s standard error is built after two rounds on its cap's stop have merged,
  because all three change the same files.
- **Released on 2026-12-01**:
  cargo-shadow `0.1.5-alpha.29` at 04:21:31,
  mpm-shadow `0.2.7-alpha.32` at 04:27:23,
  search-shadow `0.2.3-alpha.4` at 04:32:00,
  pnpm-shadow `0.1.3-alpha.4` at 04:37:32,
  and the wrapper's `0.6.1-alpha.59` at 04:51:20.
  The wrapper's gate ran on `29d6cbedc4`:
  every Rust test passed,
  and its one red lint was mended in `65f7e06b1c`.
  A Sonnet second pass read each release,
  and every read is in its package's `doc/` folder,
  under a name that begins `second-pass-read-of-`.
  The wrapper's two reads name no High finding and eleven Medium ones.
  Of those the one that matters most:
  after a removal that ended well,
  the look at the freed name deletes whatever stands there and prints nothing.
  cargo-shadow's read names four High findings,
  each a removal in a fault state,
  so the cleanup timer stays off.
  Two of those four are mended on `main`
  (a link below a mount point,
  merge `0ecb435a34`;
  the others run).
  search-shadow's one High finding,
  a wait with no bound after the cap's kill,
  is mended
  (merge `2c7597c0c5`).
  Rounds run on the findings still open.
  Not started:
  six Medium findings of the wrapper's removal read,
  which the planning round places among the build's rounds;
  what a gate read of 08:03:47 took of the shadow tools' design choices,
  which the decision record holds under its heading on those choices,
  and whose rounds are started;
  and the Low findings of all six reads.
  The next alphas follow when those rounds have merged,
  by the scripts under `~/temp/agent/search-shadow-and-pnpm-shadow-alpha-releases-2026-11-30/`
  (scratch).
- **Rounds running**:
  28 at 2026-12-01T07:06:45-05:00,
  with seven rented machines,
  each of which had its round running.
  Their briefs come from scripts under `~/temp/agent/briefs-script-of-2026-11-29/`
  (scratch),
  and each batch's rounds are listed in a file `batch-of-2026-11-29-<batch>.json` under `~/temp/agent/pi-runs/`.
  Started on this morning:
  the wrapper's rounds on its reads
  (machine prefixes `xl-`,
  `xm-` and `xn-`,
  the first of them the look at a freed name),
  the router's round on a spent balance,
  the rounds on two of the owner's answers,
  the shadow tools' rounds on their reads,
  the planning round,
  and one on `cargo-shadow` running a command a second time.
  Still running from the night:
  the hand-over line's reason
  (`xi-`,
  its second run),
  the rented machine's preparation
  (`xh-`,
  its second run),
  the whole gate on a rented machine
  (`xb-`),
  and the rounds with the prefixes `xf-`,
  `xg-`,
  `xj-` and `xk-`.
  Started since that count:
  four rounds on the OpenSnitch draft's corrections
  (`xo-` and `xp-` among them),
  one on the record of pnpm's `dedupeDirectDeps`,
  three on a `PATH` entry that is not UTF-8
  (issues 6802,
  6803 and 6751),
  one on two `cargo-shadow` controls that fail beside another run of the suite
  (issue 6804),
  and the unmount build's first wave.
  Started after 08:00:
  four rounds from the gate read of the shadow tools' design choices
  (`xw-` among them,
  a measurement of a fresh Android install),
  one that corrects the unmount build's plan against its gate read,
  and one on a landing's carry of the staging index's stat data
  (`xx-`),
  which waited for issue 6744's merge.
  At 08:20:55 the starter counted 35 rounds running.
  Started at about 08:44:
  two rounds on `pnpm-shadow` issues 6754 and 6767,
  which waited for issue 6751's merge
  (`e52e4c67c6`).
  A Sonnet gate reader has been out since about 08:39 on four items of the shadow merge owner's digest
  (a missing verb and a machine-wide sentence of `mpm-shadow`,
  two choices of `cargo-shadow`'s lean pass,
  and `mpm-shadow`'s own nesting count);
  its review is scratch
  (`~/temp/agent/gate-read-of-four-shadow-tool-items-of-the-merge-owners-digest-2026-12-01/keep/review.md`).
  Started at about 08:48:
  a round that takes every Low finding of the wrapper's two reads of `0.6.1-alpha.59` to a commit,
  a running round,
  an issue or a heading for the owner
  (its page goes to `package/git-policy/cli/doc/`);
  rounds on the issues it files follow its merge.
  The prefixes `xa-` to `xz-`,
  `wa-` to `wz-` and `va-` are all taken;
  the next free one is `vb-`,
  which the brief scripts' own scan finds.
  The count of standing machines against running rounds is one script,
  `~/temp/agent/records-script-of-2026-12-01/list-rented-machines-by-prefix-against-running-rounds.py`
  (scratch;
  it prints counts and two-letter prefixes and no name).
  Each merge owner has been told of every round of its area.
- **A provider's spent balance ends a run**.
  From 05:14:58 on 2026-12-01 one member of the writer answered `402`,
  with the words "Insufficient quota and token balance",
  and two runs ended on it.
  The session started both again by hand
  (`~/temp/agent/briefs-script-of-2026-11-29/resume-two-rounds-one-ended-on-a-members-402-and-one-never-built-for-the-providers-outage.py`,
  scratch).
  No run ended that way between 06:13 and 07:11.
  Since merge `245e8d789e` the router passes such a member over,
  reading the answer's status and not its words:
  a spent balance sent under another status would still end a run.
  The machine provider's interface answered 500 from about 05:02 to 06:07 on the same morning:
  one wrapper round ended idle with nothing built,
  and runs again since 06:15:23.
- **The owner answered three questions at 2026-12-01T08:32:17-05:00**,
  which the decision record holds under its heading on three answers of that time:
  `ncdu` is not capped by `search-shadow`;
  a `find` that prints and acts is still ended at the cap,
  and the stop line says its work is partial;
  and a later command says that a handed-on removal finished only when its report names something left to do.
  Owed from them:
  a round that builds the `ncdu` exemption,
  and the last answer written into the corrected plan of the unmount build.
  A fifth dialog stood from 09:09:13 to 09:11:48:
  the three clock states in which no pass of `cargo-shadow`'s cleanup can tell a stepped clock are stated limits,
  no longer counted against the bar,
  recorded under the decision record's heading on one answer of that time.
  It came from a gate read of four items the shadow merge owner had left,
  whose other takings are recorded there too;
  four rounds started from it at 09:08:53,
  and a fifth waits behind a unit for one of them to merge.
  The gate read of the shadow tools' design choices returned at 08:03:47 with no question of its own;
  its other takings stay open to a veto in `doc/handover/questions-for-the-owner.md`.
- **The three gate reads of the morning have returned**.
  What each said to take is in the decision record,
  and built or running.
  Of what they said to ask,
  the owner has answered four.
  The owner answered three more at 07:48:33,
  which the decision record holds under its heading on three answers of that time:
  one shared fake Pi host is built,
  under `package/pi-shared`,
  and `prune --toolchain` keeps to its line.
  The read of the OpenSnitch filing draft says the draft is not ready to put before the owner,
  and lists what must change in the draft,
  the public repository and the record;
  a second read follows those changes,
  and only then the filing question.
  The three reviews are scratch,
  under `~/temp/agent/` in folders whose names begin `gate-read-of-`,
  and each lives a day after it was last read or changed.
- **The build of the read before the first unmount** follows the plan
  `doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md`.
  Its first wave has run since 2026-12-01T07:41:31-05:00,
  seven rounds,
  six of them with a rented machine
  (`xq-` to `xv-`).
  A Sonnet reader's gate read of the plan's four open points returned at about 08:14
  (`~/temp/agent/gate-read-of-the-four-points-the-unmount-answer-left-open-2026-12-01/keep/review.md`,
  scratch,
  read whole by the session).
  What the session takes from it is in the decision record,
  under its heading on the four points the unmount answer left open,
  and its one question for the owner was answered at 08:32:17:
  a later command says that a handed-on removal finished only when its report names something left to do.
  The read found the plan's later waves unbuildable as written,
  and one placement that would end a process before a refusal.
  A round corrected the page,
  and its merge is `4ecdb362c1` (2026-12-01T09:07:05-05:00);
  every later brief is written from the corrected sections.
  The corrected order,
  by each round's own "Waits for":
  B4 waits for B1 and B2,
  and C3 for B5;
  C2 waits for C1 and B4,
  and C7 for C3 and B5;
  C4 waits for C2 and C3;
  C5 waits for C4,
  and E3 for C4 and B5;
  C6 waits for C5,
  and C9 for C1 and C5;
  D1 waits for C5,
  C6,
  C7 and B3;
  D2 waits for every round before it;
  E1 and E2 come last.
  A1 has merged (`0c32040da0`),
  and B1 (`a6a8b97f7f`,
  2026-12-01T09:46:24-05:00:
  the command refuses,
  before it forks,
  a holder no arm ends).
  A2 and C8 are retired,
  and B2,
  B3,
  B5,
  B6 and C1 run.
  So the next briefs are B4,
  written when the wrapper's merge owner reports B2 merged,
  and C3,
  when it reports B5 merged.
  B1's round named two gaps it left:
  its new sentence is not in the hand-kept list of
  `source_guard/every_sentence_that_names_a_process_shows_it_tests.rs`,
  and the linter's closure rule did not run,
  because its Dylint warm step no longer compiles against the pinned nightly.
  The page says of E1 that it waits for the owner's answer.
  It does not:
  the answer of 2026-11-28 decides that a holder which is a service of the person's own user manager
  is stopped through that manager first,
  and the two-forces design page takes it as decided.
  What E1 lacks is a way to make a locked unit of an unprivileged account in a test,
  which a measurement settles before a build;
  correct its section when it is briefed.
  Two first-wave rounds got a note in their inbox at about 08:24,
  because their plan sections carried a name that no longer exists and a path that is wrong:
  the round that refuses before it forks,
  and the round that reads the path holders of the command's own namespace.
  The round that corrected the package's words on two forces merged as `1e3fed9866`,
  and named two places where the code and a decision of the owner's disagree:
  a locked holder that is a service unit of the account's own manager is refused,
  where the answer of 2026-11-28 has it stopped through the manager first;
  and no journal line records who a forced removal ended,
  where the answer of 2026-11-22 makes the journal that record
  (`doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md`).
  The correcting round places both as rounds.
  Issue 6744's round merged as `d9d3599ea8`,
  and `cargo fmt --check` on `main` after it exited 0.
  The merge owners run no format check,
  so the session runs the package's `format:rust` task with `--check` after every wrapper merge that changes Rust.
  Merge `f339eb66bb` is the round on the copy killed at each ioctl:
  it found that a kill at the third clone call left the repository's configuration file at no bytes,
  which every command then refused,
  the printed remedy among them,
  and it mended the recovery's proof.
  After that merge the check was red on one line,
  and `dc74c70fd5` is the formatter's mend.
  It was red on one line again after merge `c6fc963858`
  (a copy killed between its ceiling's record and its journal's removal),
  mended by `252ac5fe16`.
  Since then the wrapper's merge owner runs the check after each merge that changes the wrapper's Rust,
  and commits what the formatter changes.
  The four shadow crates have no format task at all;
  a round adds one to each and counts what its check prints,
  changing no Rust file,
  so that each crate is laid out when its own rounds have merged.
- **A failure nobody can show is not filed.**
  A round reported one failure of a `search-shadow` control in a whole run of the suite on 2026-12-01,
  the test `the_replacing_start_names_the_process_after_the_tool`,
  and cited a log that a later run had written over:
  the log reads `282 passed`,
  and the run's feed holds no failing line.
  No issue was filed.
  Since `6c7c99ef78` the page of rules every Pi brief carries says what would have kept it:
  a failed run keeps its output under a name of its own.
  It failed again at about 09:14 in the shadow merge owner's whole run on `main` at `4ebe1175ac`,
  with the log kept,
  and passed in the next run:
  its one read of the process's command line came back empty.
  That is issue 6826,
  and its round runs since 09:18
  (its name begins `search-shadow-cli-issue-6826-`).
  Two more failures with kept logs came the same hour.
  The wrapper's control of the subvolume migration failed in two of five whole runs of its target on rented machines,
  the migration refusing for one entry absent from the destination:
  issue 6827,
  whose round runs since 09:18 with the prefix `wb-`.
  One of `cargo-shadow`'s two controls of issue 6804 failed once more in another round's whole run,
  with the log kept.
  That issue's first round merged as `848139b739`:
  it measured the state both controls meet,
  a control group the service manager has already removed when the run's own end looks,
  gave the look a switch of its own,
  and left the kept run unexplained,
  because that run printed a refusal naming another iteration's injection and a look that read a live member.
  The issue stays open.
  The session's comment on it withdrew two conditions that cannot hold as written,
  and a second round on that capture was started at 09:38:51
  (its name begins `cargo-shadow-cli-issue-6804-the-quiescence-controls-capture`).
  The merge also changed the shipped tool:
  it prints no warning of a unit left loaded when the kernel answers `ENODEV` for a group being removed,
  which the next release's read is to weigh.
  That last merge's page also records five pushes to a rented machine that failed on the provider's 500,
  told to the person only as a step that exited 1:
  issue 6829 is the driver's side
  (the step's log is written over by the next call,
  and a listing that failed is read as no machine),
  and issue 6830 is `mvm`'s
  (a single read of the machine listing ends the command on one failed answer).
  Both rounds and the format-task round started at about 09:30.
  For issue 6830 the session picked,
  open to the owner's veto in `doc/handover/questions-for-the-owner.md`,
  that the single read is sent again by the rule the waits use,
  inside a bound the round can cite a reason for.
  Merge `bf4c11e678` quoted the operand in the four removal commands a foreign volume's report prints,
  and measured what quoting does not reach:
  an operand that begins with a dash is read by Git as options,
  eleven printed commands still name an operand bare,
  and no guard holds the class.
  That is issue 6832,
  whose round was started at 2026-12-01T09:41:47-05:00 with the prefix `wd-`;
  it leaves the forced-removal folder's places to issue 6818 and to the rounds building there.
  One more name failed once with no issue yet,
  `commit_when_the_service_stops::a_commit_that_waits_longer_than_the_silence_still_lands`;
  the wrapper's merge owner keeps the log if it shows again.
- **The Low findings of the wrapper's two reads of `0.6.1-alpha.59` each have an issue**,
  and their page merged as `972ee2d731`
  (`package/git-policy/cli/doc/where-each-low-finding-of-the-two-reads-of-0.6.1-alpha.59-went.md`;
  issues 6805 to 6825 and 6828).
  Most were read from the source and never run,
  so each round first shows its finding on `main`,
  searches the decisions for what decides the mend,
  and changes nothing that alters what the tool refuses,
  ends or destroys where no record decides it.
  Sixteen rounds were handed to the starter at 2026-12-01T09:50:28-05:00:
  6805 to 6815,
  6817,
  6818,
  6819,
  6822 and 6823.
  Six wait:
  6828 behind a unit for 6808's merge,
  since both change one file;
  and 6816,
  6820,
  6821,
  6824 and 6825 for a Sonnet reader,
  who judges whether the project's records decide what the removal refuses there
  (`~/temp/agent/gate-read-of-five-removal-low-findings-that-would-change-what-the-removal-refuses-2026-12-01/keep/review.md`,
  scratch).
  Two outcomes of these rounds come to the session unmerged:
  a closing line taken because a record decides otherwise than the issue,
  and a report that its finding does not hold.
  The page's one choice for the owner,
  the form a printed command uses for a control character,
  was settled by running it:
  fish 4.9.3 does not read that form.
  That is issue 6833,
  with the session's pick open to a veto in `doc/handover/questions-for-the-owner.md`;
  a unit starts its round,
  with the prefix `va-`,
  when issue 6832's round has merged,
  since both change how a printed command spells its operand.
- **The afternoon of 2026-12-01 as it stands at 2026-12-01T16:19:49-05:00**:
  the owner's three answers,
  the rounds running,
  and what each merge left open.
  Unapproved and non-final,
  written by the coordinating session.
  - The owner answered three dialogs,
    all in the decision record
    (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
    its last four sections).
    Writer rounds carry on with the one provider that answers;
    standard Neuralwatt stays closed.
    An older `cargo-shadow` record of mount points that a power loss cut between two lines is a stated limit of the cleanup's bar.
    On how the rest of a two-force removal is started the owner chose none of three ways and wrote
    "Don't we already have the service?";
    nothing is decided,
    and the commit service is being weighed as the carrier by a design round
    (`doc/planning/cli-git-zfs-which-process-carries-the-rest-of-a-two-force-removal.md` is the page it writes).
    After it merges:
    a Sonnet gate read of the page,
    then the question goes back to the owner with the service in it.
    Rounds C4 and C7 of the unmount build are not briefed until that answer.
    Rule `YKZ` in `AGENTS.md` now names each program and service the repository already runs,
    by the owner's choice.
  - Rounds running at 2026-12-01T20:42:31-05:00:
    round C2 of the unmount build;
    the rounds on issues 6816,
    6833 and 6855 (the last decides which image a rented gate machine is made from);
    the round on issue 6831,
    resumed with a note because its one-pass selection dropped entries below a directory name
    (the entries `a.txt` then `a/x` with the name `a`);
    for `cargo-shadow` the rounds on issues 6849,
    6854 and 6857.
    Held for the next passes of the unit that starts batches:
    the rounds on issues 6861 to 6864.
    Two gate reads on Claude Sonnet are running:
    of the page on which process carries the rest of a two-force removal,
    and the second read of the `cargo-shadow` clock-flag proposal.
  - Waiting on a merge,
    each behind a unit:
    the round on issue 6856 (after 6857),
    which the shadow tools' merge owner holds for the session's acceptance when it ends,
    and the round on issue 6865 (after 6856).
  - What the merges of 17:19:18 and 17:21:32 brought and left:
    the resumed rounds on issues 6832 and 6835 are merged
    (`2fe6b78011` and `c0809408c7`),
    and the first of them mended the library test target.
    Issue 6818 is closed by the session,
    its one sentence read on `main` at `c0809408c7`.
    Two issues are filed with a round each:
    6859 (the ledger of test waits names a control by the name it had before a rename;
    its round also runs the package's check and clippy on a tree that holds `main`,
    the first such run since the two merges crossed)
    and 6860 (the namespace walk's refusal says an errno came from `listns` when the `NS_GET_ID` ioctl answered it).
    Until the round on issue 6859 has merged,
    a whole run of the `source_guard` module fails by that one test on every branch that holds `main`.
  - A gate may be started from `main` again since the merge of issue 6852 (`18572368da`,
    2026-12-01T18:47:38-05:00):
    a rented gate's machines are named by the call's own `--prefix`,
    and a call that gives none is refused before any machine is made.
    The round on issue 6855 decides the gate machine's image first;
    then the question of where the gate runs goes to the owner,
    and the wrapper's `0.6.1-alpha.60` follows a gate.
    Fifty-four branches on origin still hold an edit of the constant that round removed:
    each meets the removal when it merges `main` and passes `--prefix` on its command line.
  - A `cargo-shadow` release waits for the merge of issue 6849 alone:
    the rounds on issues 6843 and 6845 are merged (`faa9d91cd6`,
    `ebdfd0a5ff`),
    the first accepted by the session with one stated limit
    (a tree whose workspace was deleted below a dataset's bare mount point and is shown through a bind is kept until a person removes the record's line).
    The round on issue 6849 sat silent from 16:48:08 to 20:33:41 on 2026-12-01 in one call to its rented machine:
    `mvm exec` joins its words and the guest's shell reads the line again,
    so its `bash -c` word of several words ran as `bash -c bash`,
    a shell that read the connection's standard input for ever.
    The session placed a note and ended that one connection by process number;
    every result that round reports from a call of that shape is not a result of the script it names,
    and the merge owner asks for each such result again.
    Issue 6861 has a round on `mvm exec` itself.
    The rounds on issues 6857,
    6856 and 6865 (a staging sweep that asks one PID namespace whether a writer lives) follow each other and hold no release.
    Issue 6849 was found by the round on issue 6847:
    the mark a bounded start writes,
    `printf x 1>&200`,
    is refused by dash,
    so every bounded call fails where `/bin/sh` is dash.
    On this workstation `/bin/sh` is bash.
    Released `0.1.5-alpha.30` carries the defect,
    and the next release's notes say so.
  - Issues the afternoon's merges left open on purpose,
    each with a choice for the owner that is not yet in the questions file:
    6805,
    6806,
    6808,
    6810,
    6819,
    6836 and 6839.
    The wrapper's merge owner keeps each round's questions whole;
    a records round moves them into `doc/handover/questions-for-the-owner.md`,
    and it is running.
  - What the merges of 17:46 to 20:36 on 2026-12-01 brought and left
    (written at 2026-12-01T20:42:31-05:00):
    `main` compiles and lints for every target:
    the round on issue 6859 ran the package's check and its clippy on a tree holding `main` at `a4dd4e9509`,
    both exit 0,
    and the whole `source_guard` module there passed 263 of 263;
    the guard `every_test_wait_is_bounded` is green since `18572368da`.
    Merged for the wrapper:
    the rounds on issues 6821 (`516f2eac75`),
    6850 (`a4dd4e9509`),
    6851 (`6cfe929284`),
    6852 (`18572368da`),
    6853 (`f115ee4771`),
    6859 (`7cd056bcdd`),
    6860 (`3fdc8359a6`) and round B4 (`e5242b1ff1`,
    after a resume that resolved its conflict with issue 6821's merge and compiled the merged tree).
    Merged as records:
    the afternoon's choices in `doc/handover/questions-for-the-owner.md` (`58f4e5d910`,
    with three sentences corrected by the session since),
    the page on which process carries the rest of a two-force removal (`54839e8ab2`),
    the OpenSnitch record brought up to the runs of 2026-12-01 (`8a3e7841be`),
    and the corrected clock-flag proposal with its first gate read beside it (`1b5f604bdb`).
    Issue 6853 is closed by the session with its second done-sentence read as not covering ten stored inputs of the word merge's control.
    Issues filed from those merges,
    each with a round:
    6861 (`mvm exec` and its words),
    6862 (a control that expects a push command without the end of its options,
    and ten failures of the executable's target on a rented machine),
    6863 (two rented calls share one log name),
    6864 (no control holds that the progress file's last counter is taken after the join),
    and 6865.
    Six more followed from the shadow tools' merge owner's list and the session's own reading,
    6866 to 6871:
    rounds are briefed on 6866 (a note that is false of a link),
    6869 (two files over the linter's line limit),
    6870 (the cap of starts gets a measurement) and 6871 (a guard over path interpolations,
    held behind 6869);
    6867 and 6868 are choices rounds built their own way,
    written into `doc/handover/questions-for-the-owner.md` as open to the owner's veto.
    The session made no call between 17:44 and 20:32 that day and the cause is not established;
    the two merge owners went on,
    and two rounds waited on the session for that time
    (the one on issue 6843 for its acceptance,
    the one on issue 6849 for its hung call).
  - The page on which process carries the rest of a two-force removal is not ready to ask
    (written at 2026-12-01T21:02:13-05:00).
    Its gate read on Claude Sonnet answered "not ready" with 24 corrections.
    The page ranks one more exception to the rule against the wrapper starting itself first;
    the reader found that its one reason for that over a fork with no new program is a hazard nobody has observed,
    and that the page does not say what the rule protects against.
    With the unmeasured reasons set aside the reader's order begins with the fork with no new program,
    which is what the child after the plan already is.
    Three rounds follow:
    the page corrected against the review,
    with the review kept under the page's evidence folder
    (it is scratch until then,
    in `~/temp/agent/gate-read-of-the-page-on-which-process-carries-a-two-force-removals-rest-2026-12-01/keep/`);
    the threads a removal has at its hand-over fork,
    counted;
    and what a removal carried by the commit service meets,
    measured with a real service manager.
    A second gate read follows the corrected page,
    and no question goes to the owner before it says ready.
    Rounds C4 and C7 of the unmount build are not briefed until the owner has answered.
  - The `cargo-shadow` clock-flag proposal is not ready to ask either
    (written at 2026-12-01T21:04:05-05:00).
    Its second gate read answered "not ready" and called the revision a real improvement:
    fourteen of the first read's corrections are made and seven partly,
    and it adds eighteen findings and four replacement questions.
    The session read that review while its reader was still writing,
    at seventeen findings and three questions;
    the reader's file was last changed at 21:06:12,
    and the correction round's brief was written again from the finished file before the round started.
    A review counts as finished when its reader has returned,
    not when its file exists.
    The gravest:
    a question's stem says this workstation's flag read synchronized,
    and the one reading behind it was a property built from the kernel's error bound,
    so nobody has read the flag here.
    A second correction round keeps that review beside the first
    (scratch until then,
    in `~/temp/agent/second-gate-read-of-the-cargo-shadow-clock-flag-proposal-2026-12-01/keep/`)
    and a third gate read follows it.
    That round ended and is held unmerged at its tip `619f2d67b5`
    (written at 2026-12-01T22:33:32-05:00):
    its 25 entries each say only "Made.",
    where its own report calls two of them made in another shape,
    and most name no place in the page.
    The session resumed it with a note,
    queued at order 44 of the held batches:
    each entry opens with one of the three verdicts and names the page's heading where the change stands,
    and nothing else of the page changes.
    The shadow tools' merge owner merges the second run when only that section differs from the held tip.
  - Two instructions of the owner of 2026-12-01T21:22:10-05:00 are in force
    (written at 2026-12-01T21:38:09-05:00):
    "Overflow writers to sonnet."
    and "Avoid running short reviews at all for now to deal with the limited capacity."
    Their record is the last section of
    `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
    and the skill `pi-as-subagent` carries them in its section "Who writes and who reviews".
    No short review is started by anyone:
    both merge owners answered that nothing in their cycles starts one,
    and none of the day's batches names the reviewer.
    Gate reads on Sonnet go on.
    The capacity,
    read from the virtual writer's routing log:
    since about 20:00 the Neuralwatt flex member answers 98% of the requests,
    and the three members before it are passed over for retry windows their providers reported.
    To see it again,
    count the lines "dispatching to" by member in `node_modules/.monochromatic/<day>/`
    of the main checkout and of each round's worktree;
    a round's feed never names the member.
    No Pi round moved.
    An overflow writer is a Claude Code subagent on Sonnet that the session starts
    (Pi has no Claude provider),
    for a held batch that still waits 400 seconds after it was held and that the pool refuses
    (the owner at 2026-12-01T21:49:17-05:00:
    "Prefer Pi vs Claude Code native subagents,
    because Sonnet draws way more quota.",
    so a batch that waited because a pass was full starts on Pi at the next pass),
    rounds that rent no machine first,
    never a round the pool cut
    (the resume loop keeps those),
    and never the two page corrections that a Sonnet gate reads.
    None has been started yet:
    when one is,
    its agent id,
    worktree and branch go here,
    and its merge owner is told at its start and at its end.
    The unit that starts held batches was mended and started again at 21:37:27:
    a held file that leaves `waiting/` in the middle of a pass is skipped with a line,
    so a file may be taken out at any time
    (the control is kept in `~/temp/agent/starter-skips-a-held-file-that-left-mid-pass-fixture-2026-12-01/`,
    where the old script hands on a name of no characters and the mended one does not).
    The route is settled by the owner's answer of 2026-12-01T21:47:46-05:00:
    asked whether Sonnet also becomes the last member of Pi's virtual writer,
    the owner chose both routes and wrote "No,
    I don't plan to sign in..",
    so the subagents are the route and nothing is built inside Pi.
  - Merge owners run on Sonnet with a small context,
    by the owner's answer of 2026-12-01T21:54:11-05:00
    (written at 2026-12-01T21:56:21-05:00).
    Measured from the transcripts,
    the two merge owners were about 98% of the session's Sonnet draw,
    because each answer read 300,000 to 900,000 tokens of context again.
    Each merge owner now keeps a brief of at most 1,500 words for a successor,
    and the session starts a fresh Sonnet agent from it when the context read with an answer passes 250,000 tokens.
    The script that reads that from a transcript,
    with a mode that waits for the mark:
    `~/temp/agent/records-script-of-2026-12-01/context-a-claude-subagent-reads-with-each-answer.py`.
    The shadow tools' merge owner was replaced at 21:55:39 on 2026-12-01:
    the old agent `a916da8e56c6c48db` is stopped,
    and the new one is agent `a3b876f4df5d33792`,
    started from
    `~/temp/agent/merge-owner-of-the-shadow-tools-2026-11-30/keep/brief-for-the-next-merge-owner-2026-12-01.md`.
    The wrapper's merge owner was replaced at 2026-12-01T21:57:28-05:00:
    the old agent `adf56361bc98e29fc` wrote its brief and ended with nothing in hand
    (its last merge was `b93ecb2a58`),
    and the new one is agent `aa4b7d19300ac98c0`,
    started from
    `~/temp/agent/merge-owner-digest-2026-11-29/brief-for-the-next-merge-owner-2026-12-01.md`.
    Two bars the old brief lacked were given to the successors:
    the holders-in-place round is held for the session's acceptance,
    and the round on issue 6865 is the shadow tools' merge owner's.
    After a restart of Claude Code a message to either new agent id resumes it;
    a merge owner that cannot be resumed is started fresh from its brief.
    A message to a merge owner costs it one read of its whole context:
    send few.
  - What the merges of issues 6854,
    6855 and 6816 on the evening of 2026-12-01 left,
    and what was started on it
    (written at 2026-12-01T22:02:51-05:00).
    The round on issue 6854 merged as `d368523830`:
    a whole run of `cargo-shadow`'s suite no longer writes the account's records.
    Before that merge every such run did.
    The account's clock record was read after it,
    at 21:59:00:
    its wall second and its boot second both agree with the file's own age to the second,
    and the step it counts is 0,
    so no test's clock is left in it and nothing was changed there.
    The sibling crates were not measured by that round:
    issue 6873 asks it of `mpm-shadow`,
    `pnpm-shadow` and `search-shadow`,
    and its round is held by the unit
    `hold-the-round-on-issue-6873-until-the-round-on-issue-6871-has-merged-2026-12-01`
    because both change `mpm-shadow` widely.
    The round on issue 6855 merged as `b93ecb2a58`:
    the gate's machine is now made from the catalogue's `Ubuntu 26.04`,
    and four controls still fail there at one kernel rule,
    so every gate on `main` reads red on those four by name until the owner has chosen a way.
    The page that lays the ways out and ranks them,
    with a machine of each candidate image measured,
    is a round queued on the Pi writer
    (`planning-git-policy-cli-the-ways-to-run-the-four-controls-the-gates-container-refuses-a-procfs-to-are-laid-out-and-ranked-for-the-owner`,
    rented-machine prefix `ue`);
    a Sonnet gate read follows it before the question.
    The round on issue 6816 merged as `fdd5066663`,
    the first merge of the wrapper's new merge owner.
    The holders-in-place round of the unmount plan ended at about 22:01 and is held for the session's acceptance.
  - What the session accepted and filed on the holders-in-place round and on the merge of issue 6849
    (written at 2026-12-01T22:09:22-05:00).
    The holders-in-place round of the unmount plan was accepted for merge with three things in its note.
    Its branch scan exits 1 on one commit message that quotes a made-up fixture value of an identifier's shape,
    which the session checked against this workstation's boot and machine ids without printing it:
    it is neither.
    Its choice where the plan is silent,
    that a holder this account may not read stops the act,
    is against the recorded choice on issue 6821 and is not accepted as the behaviour:
    issue 6874 asks for the mend before round C4 composes the arm,
    and its round is not briefed yet.
    Its report leaves out two failures of its controls' first run.
    The round on issue 6849 merged as `d3b3e0d611` with no closing line:
    the mark is written on descriptor 9,
    and that choice,
    with no channel when 9 is already held,
    is the owner's to keep or change.
    It goes into the questions file as a veto-open section once the sorting read of that file has returned,
    because the read cites the file by line.
    The [matched Ubuntu runs][scope-deadline-evidence] resolve the evidence gaps in issue 6875.
    The original cause remains unknown.
    The release of `cargo-shadow` `0.1.5-alpha.31` is the session's:
    its dry run on GitHub was dispatched at 22:08:33 and ended green at 22:09:38
    (run 46800351704),
    with logs in `~/temp/agent/cargo-shadow-release-of-0.1.5-alpha.31-2026-12-01/keep/`.
    After a green dry run:
    the same command without `--dry-run`,
    then `release:wait`,
    then the dry run of `lean run` on the real build folder in its own unit,
    then the shadow tools' merge owner counts the guard's message in the release binary beside a positive control,
    then a second-pass read on Claude Sonnet.
    Issue 6876 asks for a place in the repository for the script that reads a long-lived subagent's context.
    A subagent's foreground command is handed back after 180 seconds
    (the shadow tools' merge owner tried one of 1,560 seconds),
    so a merge owner waits in loops of 175 seconds,
    each a read of its context.
  - Rounds queued and a release dispatched after the sorting read returned
    (written at 2026-12-01T22:12:04-05:00).
    The holders-in-place round merged as `e3881c836b`;
    the merged tree was not built or tested by the merge,
    and the round on issue 6874 builds it on a rented machine
    (prefix `uf`;
    the next prefix handed out is `ug`,
    and the wrapper's merge owner widened its masks to every prefix that begins with `u`).
    The correction round on the questions file and the round on issue 6874 are queued on the Pi writer,
    at orders 42 and 43 of the held batches.
    The release of `cargo-shadow` `0.1.5-alpha.31` was dispatched at 22:10:33 after the green dry run
    (run 46800598840);
    a background command of the session follows it through `release:wait`,
    and a restart of Claude Code stops that command and not the release:
    read `gh release view monochromatic-cargo-shadow-v0.1.5-alpha.31` and the kept logs before repeating anything.
    It is published:
    `monochromatic-cargo-shadow-v0.1.5-alpha.31`,
    at 2026-12-01T22:14:34-05:00,
    with logs in `~/temp/agent/cargo-shadow-release-of-0.1.5-alpha.31-2026-12-01/keep/`
    (written at 2026-12-01T22:16:04-05:00).
    Its second-pass read runs on Claude Sonnet as agent `a9bb8a09894e2c5e0`;
    the review goes to `~/temp/agent/second-pass-of-cargo-shadow-0.1.5-alpha.31-2026-12-01/keep/review.md`
    and is read only after the agent has returned.
    The test-only guard's message is in no release binary,
    counted twice:
    by the shadow tools' merge owner in its own release build at the tag
    (the message 0 times,
    a line the release prints 1 time),
    and by the session at 22:17:43 in the published `x86_64-unknown-linux-gnu` archive,
    whose sha256 matches the published sums
    (the message 0 times,
    the same line 1 time,
    and the message 1 time in the source at the tag,
    so the pattern can match).
    The published `aarch64-unknown-linux-gnu` archive was read the same way at 22:18:12:
    its sha256 matches the published sums,
    the message is in it 0 times and the same line 1 time.
    Those two archives and the sums file are every asset of the release.
    Still owed:
    the nightly update installs the release,
    then the dry run of `lean run` on the real build folder in a unit of its own;
    the read's findings go to rounds;
    and the veto-open section on descriptor 9 in the questions file.
    The round on issue 6857 merged as `edefcdce04` after the release
    (written at 2026-12-01T22:21:37-05:00):
    each arm of the question a pass puts to the kernel about a mount is held by a control,
    and no arm answers differently.
    It states one limit and does not close it:
    a lookup below an automount point still triggers the automount,
    which the crate's `README.md` now says.
    That limit goes into the questions file beside descriptor 9,
    as a stated limit the owner may keep or have mended.
    Its merge released the round on issue 6856,
    held at order 38 of the held batches at 22:18:56;
    that round is held for the session's acceptance when it ends.
    The second-pass read of `cargo-shadow` `0.1.5-alpha.31` came back
    (written at 2026-12-01T22:56:06-05:00;
    the reader finished at 2026-12-01T22:37:02-05:00):
    one High,
    two Medium and five Low,
    so the release does not meet the bar and the cleanup timer stays off.
    The read is in scratch,
    at `~/temp/agent/second-pass-of-cargo-shadow-0.1.5-alpha.31-2026-12-01/keep/review.md`,
    and the round on issue 6878 keeps it in the repository as its first commit.
    The High is issue 6878:
    a workspace below a bind mount is judged gone when the record of mount points cannot be read.
    The session read the arm at the tag and on `main`,
    where the file is the same,
    and it is as the read says.
    The first Medium is issue 6879:
    with descriptor 9 held by the caller and a manager that refuses `RuntimeMaxSec=`,
    a bounded call runs its command no time.
    The session takes the read's second way out,
    with the owner's veto open:
    the mark is written on a descriptor from 3 to 9 that the process does not hold.
    Whether a refusal with no mark is remembered is laid out by that round and not built.
    The second Medium was filed as issue 6880 and closed the same hour:
    the round on issue 6857 had merged after the tag and holds that arm by a control,
    corrects the page's kernel version and names the three arms in the README.
    What a pass does on a kernel or file system that cannot answer the question is a stated limit for the owner.
    One README sentence of that passage moved into issue 6881,
    which also holds four lows and one carry-over.
    The first text of issues 6879 and 6880 asked for more than the read did;
    both were corrected before a round started.
    The rounds on issues 6878 and 6879 were queued at orders 45 and 46 of the held batches,
    with machine prefixes `ug` and `uh`;
    both are held for the session's acceptance when they end.
    The round on issue 6881,
    prefix `ui`,
    waits in the unit `hold-the-round-on-issue-6881-until-the-round-on-issue-6878-has-merged-2026-12-01`.
    The next free order is 49 and the next free prefix is `uj`.
    The merge of issue 6866 (`233df94496`) left the clippy task of `cargo-shadow` red on `main`,
    because its round had not run it:
    three match arms bound a name again that the crate's lint forbids binding again.
    The session mended it in `1c83cc6e70`;
    the clippy task exits 0 and the whole suite passed on that commit.
    The shadow tools' merge owner now runs clippy on the dry-merged tree before a merge
    whenever a report shows no clippy run after its last merge of `main`.
    The same check showed that the format check fails in all four shadow crates,
    which is issue 6877.
    Every flagged file of `cargo-shadow` was changed or added after the whole-crate reformat `b4ae047c05`,
    so the files moved and not the formatter.
    One round lays the four crates out;
    it waits in the unit `hold-the-round-on-issue-6877-until-every-round-in-the-four-shadow-crates-has-merged-2026-12-01`,
    and after its merge the merge owner runs the format check on every round that changes Rust there.
    Both merge owners were replaced when their contexts reached the mark:
    the wrapper's is agent `abced3aed818fe9c8` and the shadow tools' is agent `ad881ee48a92a9c29`,
    each started from its predecessor's brief.
    The wrapper's merges of that hour:
    the page on which process carries a removal's rest as `79e4cb1ee9`,
    the question sections corrected against their sorting read as `8a95fab216`,
    and issue 6864 as `a7f8b88850`.
    The carrier page's second gate read waits until the two measuring rounds,
    prefixes `uc` and `ud`,
    have merged and a round has folded their results into the page:
    one read of the final page,
    because a read costs Sonnet quota the owner asked to spare.
    Three points go to that reader from the correction round's report:
    the base of 2026-11-12 no longer holds for a commit on Linux,
    the duration rule was written for a command that writes a request,
    and the page ranks three ways above the one the first reader put third.
    The session owes the questions file three entries for `cargo-shadow`,
    each a stated limit or a choice with the owner's veto open:
    the descriptor of the scope start's mark with what issue 6879 builds,
    the lookup below an automount point,
    and the pass on a kernel that cannot answer the question about a mount.
    The owner answered four questions at 2026-12-02T00:06:48-05:00
    (written at 2026-12-02T00:10:07-05:00),
    and the decision record's section of that time holds them:
    the line about an unfilled worktree keeps the record file's own time;
    a clone limit is judged by the checkout a declined add runs,
    with the ratio to plain Git reported beside it,
    and an add whose clone is declined must read as an add that succeeded;
    the one-mebibyte bound of the left-out list keeps its refusal;
    and a removal keeps three looks.
    Five sections left the questions file with those answers.
    Rounds owed for them:
    the clone limits measured again against the declined add's checkout,
    what a person sees when a clone is declined,
    and the two decisions written beside their values with issue 6808's open point closed.
    While the dialog stood open these merged:
    issue 6831 as `88c4b70e2f`,
    issue 6869 as `b773bb11a2`,
    issue 6870 as `b4eee4febc`,
    issue 6871 as `ab82abd5a6`,
    the gate's four-controls page as `1d3f8d07b9`,
    the threads at the hand-over fork as `bbf7cec743`,
    and the clock-flag page's second and third runs as `002d87fb5e` and `317641da9c`.
    Two gate reads on Claude Sonnet started at about that time:
    the third read of the clock-flag page (agent `aad75d3ebabb136fc`,
    review to `~/temp/agent/third-gate-read-of-the-cargo-shadow-clock-flag-proposal-2026-12-02/keep/review.md`)
    and the read of the gate's four-controls page (agent `a42980ec52a3c6b08`,
    review to `~/temp/agent/gate-read-of-the-page-on-the-four-controls-the-gates-container-refuses-2026-12-02/keep/review.md`).
    Each is read only after its reader has returned.
    The rounds on issues 6878 and 6879 ended with their bars met and were accepted for merge,
    6878 first.
    The round on issue 6862 was accepted for merge with its page.
    The round on issue 6861 stays held:
    its logs do not show the command line of each call after the mend,
    and no kept log shows `main` refusing the flag,
    so the session resumes it with a note.
    Two question sections are not ready as worded and go back to a round:
    the two on what a forced act leaves in `forced-acts`.
    The owner chose on 2026-11-22 that the journal's lines are the record of who a forced removal ended,
    and this build writes no journal,
    so the lines file is where that record stands
    (`package/git-policy/cli/README.md`,
    "and this build writes no journal for either").
    Neither section says so,
    and it changes both choices.
    The section on the record that answers whether a copy still runs is a defect and not a question:
    the function takes one standing record by name order,
    where a copy still runs when any standing record's owner is alive.
    Rounds briefed for all of that
    (written at 2026-12-02T00:17:58-05:00):
    issue 6886,
    an add whose clone is declined reads as an add that succeeded,
    prefix `uj`;
    issue 6885,
    the clone rung's limits judged by the checkout a declined add runs,
    prefix `uk`,
    waiting in the unit `hold-the-round-on-issue-6885-until-the-round-on-issue-6886-has-merged-2026-12-02`
    and held for the session's acceptance;
    the two decisions written beside their values with issue 6808,
    prefix `ul`;
    issue 6883,
    a copy still runs when any standing record's owner is alive,
    prefix `um`;
    issue 6884,
    the wrapper aborts just above the smallest memory limit a commit lands under,
    prefix `un`,
    held for the session's acceptance;
    the questions file brought in line with what the session found;
    and the page of issue 6831 with a corrective comment on one commit.
    The round on issue 6861 is queued for a second run with a note.
    The rounds on issues 6878 and 6879 merged as `29759547fd` and `7c9819b687`,
    and the whole suite of `cargo-shadow` passed on the tree after both.
    The round on issue 6862 merged as `fabc2ff89e`.
    The commit-service measurement merged as `a6e635b8d5`,
    so both measurements of the carrier page are on `main`.
    The wrapper's merge owner is agent `a536159fe7ccf6a21` since 2026-12-02T01:15,
    its fifth context,
    and the shadow tools' is agent `a077ffdf13e0360ae`.
    The owner said at 2026-12-02T00:22:48-05:00 that the session builds for edge cases of edge cases
    where effort should match their rareness
    (written at 2026-12-02T00:28:10-05:00),
    and answered three questions at 2026-12-02T00:25:50-05:00;
    the decision record's last section holds the words and the answers.
    In force from it:
    a finding is sized by whether a real run has met its state and what is lost when it is
    (rules `SZ1`,
    `SZ2` and `SZ3` in `AGENTS.md`);
    a state nobody has met that loses nothing gets one stated sentence and no round;
    a merge owner holds a round only for a changed behaviour,
    a false claim,
    a scan finding or a red build or test,
    and names everything else in its merge message.
    The bar for `cargo-shadow`'s cleanup timer counts one fault at a time:
    a state that needs two or more separate faults at once is a stated limit in the README.
    The next review of a `cargo-shadow` release is asked to say how many separate faults each finding needs.
    Withdrawn:
    the rounds on issues 6884 and 6865,
    each closed with one sentence in its package's README,
    the questions-file round and the round on the page of issue 6831.
    The round on issue 6884 had started ten seconds before its held file was moved away
    (written at 2026-12-02T01:17:34-05:00),
    so it ran until the session stopped it at about 01:16 and destroyed its one rented machine;
    its branch is kept unmerged.
    The lesson:
    a held file that is gone from the queue does not show that its round did not start,
    and the starter's log does.
    The rounds on issues 6856 and 6861 are no longer held for the session's acceptance.
    The session wrote those entries into the questions file at 2026-12-02T00:43:27-05:00,
    and closed the clock-flag proposal with no change after its third gate read;
    it still owes a corrective comment on commit `7ff84d5994`.
    State at 2026-12-02T02:24:43-05:00,
    after the merges of 01:10 to 02:13:
    the round on issue 6861 merged as `aad39e05a0`,
    and the one create it saw fail is issue 6889 with no round.
    The round on issue 6856 merged as `57d766a680`;
    the instant only a lazy unmount reaches is sized as a stated limit.
    The carrier page's fold round merged as `6ddcea7808`,
    and the page's second gate read returned "ready" for one question only
    (written at 2026-12-02T02:32:52-05:00).
    The read is kept in the page's evidence folder.
    The owner answered its question at 2026-12-02T03:27:12-05:00 with "Stop and name it (Recommended)":
    a two-force removal names a holder that is its own shell and exits,
    and no carrier is built.
    The session adopted with the owner's veto open that the commit service does not carry the removal.
    The owner then wrote "You don't need a planning round for something this small.",
    so the build plan carries the answer as a short note under its status,
    written by hand,
    and round C4 is briefed from that note
    (rule `SZ4` in `AGENTS.md`).
    Round C4 started at 2026-12-02T03:48:23-05:00 as the round whose name begins
    `git-policy-cli-before-the-plan-a-two-force-removal-`,
    with the machine prefix `up`;
    the next free prefix is `uq`,
    and the next free order of the held batches is 67.
    (Later the same night,
    written at 2026-12-02T04:28:31-05:00:
    orders 67 and 68 went to the two `cargo-shadow` rounds on issues 6891 and 6892,
    with the prefixes `ur` and `us`,
    and the session's own rented check bore `uq`.
    The next free order is 69 and the next free prefix is `ut`.)
    Asked by the owner at about 2026-12-02T04:55-05:00 how the wrapper is overall and whether the work can be spread wider,
    the session measured and started more
    (written at 2026-12-02T05:05:48-05:00).
    The machine has no cap on agents on this drive,
    six rounds were running,
    and what bounded the work was the briefs the session writes one after another.
    Of the unmount build plan's twenty live rounds,
    ten have merged (A1,
    B1 to B6,
    C1 to C3),
    C4 runs,
    and round E2 (the journal entry of who a forced removal ended) was ready by the plan's own table and unstarted:
    it is queued at order 69 with the prefix `ut`.
    Round C7 is not ready as written:
    its subject is a removal handed on before its plan,
    which the owner's answer cancelled,
    and what stands of it needs a hand note before a brief.
    Round E1 (a locked holder that is a unit of the account's own manager) is decided by two records,
    the answer of 2026-11-26T00:05-05:00 that keeps the refusal "until an arm watches the stop"
    and the answer of 2026-11-28 that the service is stopped through that manager first;
    it is briefed when C4 has merged,
    because both place an act in the same arm,
    and it needs a guest arm that watches the stop on a rented machine.
    (Asked in the question tool,
    the owner answered "Build the stop (Recommended)" at 2026-12-02T05:07:20-05:00,
    written at 2026-12-02T05:08:15-05:00;
    the round is briefed and held by a unit until C4's merge.)
    The repository has 5,185 open issues,
    of which 128 name the wrapper in their title:
    24 carry a `blockedBy` label,
    43 are named by a merge on `main` and are still open,
    and 61 by none.
    Eleven routing rounds are queued at orders 70 to 80 (folders that begin `routing-open-wrapper-issues-`),
    one slice each,
    writing a table under their own scratch folder and changing nothing;
    the session acts on each table.
    (Corrected at 2026-12-02T05:09:51-05:00:
    order 81 and the prefix `uu` went to round E1,
    which a hold unit named `hold-the-round-that-stops-a-locked-holders-service-until-the-own-shell-round-has-merged-2026-12-02`
    releases when C4 has merged.
    The next free order is 82 and the next free prefix is `uv`.)
    What followed,
    written at 2026-12-02T05:23:34-05:00.
    The format round on issue 6877 merged as `21d0e26038` at 2026-12-02T05:16:59-05:00,
    and on the merged tree the four format checks and the four clippy tasks exit 0
    and the four whole suites pass
    (cargo-shadow 1450 passed and 29 skipped,
    mpm-shadow 1430 and 6,
    pnpm-shadow 183 and 0,
    search-shadow 328 and 0,
    each list of passed names equal to the one before the reformat);
    its closing line closed the issue,
    and two comments on the issue say that its fifth "Done means" sentence was not met
    for the rounds on issues 6891 and 6892,
    which were started beside it.
    A dry merge of each of those two against `main` conflicts in `package/cargo-shadow/cli/src/lean_mounts.rs` alone,
    and each was sent a note at 2026-12-02T05:19:23-05:00 that says so
    and how its brief's own step applies
    (keep its own side of a file whose only change on `main` is the layout,
    run `format:rust`,
    read the diff against `main`).
    Both merge owners passed 250,000 tokens of context and were replaced by fresh ones on Sonnet,
    each from its predecessor's brief;
    nothing was in hand at either handover.
    Four more routing rounds are queued at orders 82 to 85
    (folders that begin `routing-open-issues-that-carry-a-blocked-by-label-`),
    over the 42 open issues of the session's packages that carry a `blockedBy` label:
    most carry `blockedBy:zfs-route`,
    and `doc/decision/heavy-worktree-use-waits-for-the-zfs-route.md` ends with the reading of 2026-11-29,
    open to the owner's veto,
    that the hold no longer binds work outside the ZFS route,
    so the label alone blocks nothing.
    Sixteen labelled issues are not routed:
    those labelled for the owner's focus on the wrapper,
    which are of other packages,
    and those the owner holds.
    The next free order is 86 and the next free prefix is `uv`.
    A gap in the brief of round E2 (`ut`) was found after it started and mended by a note at 2026-12-02T05:28:03-05:00
    (written at 2026-12-02T05:28:27-05:00):
    the brief named one of the two places that produce a `blocker-ended` line,
    and the endings made before the plan would have reached no journal.
    The plan's note says what the round was told;
    the brief of round E1 (`uu`),
    not yet started,
    gained a step that files the unit it stops;
    the wrapper's merge owner has both bars.
    If the round on issue 6891 or the one on issue 6892 ends without `21d0e26038` in its branch,
    it is resumed with the note kept under `~/temp/agent/notes-to-held-rounds-2026-12-01/`.
    The routing tables are acted on by a script
    (written at 2026-12-02T05:56:22-05:00).
    `~/temp/agent/acting-on-the-routing-tables-of-the-open-issues-2026-12-02/act-on-one-routing-table.py`
    checks that every file with its cited line,
    every commit and every long function or test name a closing comment cites exists on `origin/main`,
    posts the comment with a paragraph that says who sorted and what was checked,
    and closes the issue;
    a comment that fails the check is held and read by hand,
    and every other verdict goes into `keep/left-open-after-routing.tsv` in that folder.
    The first table was read whole and its six closings checked by hand before the script was trusted.
    Five of the fifteen tables were in by 2026-12-02T05:55-05:00,
    and the issues closed on them are listed by `gh issue list --state closed --search "closed:2026-12-02"`.
    Three fix rounds came out of them,
    queued at orders 86 to 88:
    the owed-copy line for a worktree that is gone (issue 6557,
    `uv`),
    a test filter on the gate's container task (issue 6438,
    `uw`),
    and the prewarm's proof that its worktree still stands (issue 6298,
    `ux`).
    Owed when all fifteen are in:
    the tables committed under `doc/planning/` as the routing's evidence,
    one docs round for every sentence the tables state,
    and one round that drafts the owner's dialog for the issues that wait on the owner
    (6313,
    6289 and 6286 so far).
    The scratch cleaner removed `~/temp/agent/briefs-script-of-2026-11-28/` at about 05:50,
    though a script there had been read at 05:09:
    reading a file does not keep it,
    only a change does.
    The session's tool folders were touched at 2026-12-02T05:52:45-05:00 and are touched each day they are needed,
    and wrapper briefs are now framed by
    `~/temp/agent/briefs-script-of-2026-11-29/brief-a-wrapper-round-from-a-kept-prompt.py`,
    which needs no older script.
    The next free order is 89 and the next free prefix is `uy`.
    The cleaner had taken more than that folder
    (written at 2026-12-02T05:59:15-05:00).
    Between 2026-12-02T05:20:55-05:00 and 2026-12-02T05:25:55-05:00 it removed the script that starts a batch,
    and the unit that starts held batches went on logging "starting the held batch" for eleven batches and started none:
    the routing rounds over the wrapper's issues that no merge names,
    slices 3 to 6,
    the four over labelled issues,
    and the three fix rounds `uv`,
    `uw` and `ux`.
    Found at 05:56 by counting run folders against the log.
    The launcher was restored from the session's transcript of the command that wrote it,
    the eleven batch files were put back into `waiting/` at 2026-12-02T05:57:57-05:00,
    and a user unit named `keep-the-coordinating-sessions-scratch-tools-from-the-day-old-cleaner-2026-12-02`
    changes the time of the tool files every four hours as a stopgap that ends after seven days.
    Issue 6893 holds what a real run met and asks for the tools to live in the driver package.
    Checked at 2026-12-02T06:22:03-05:00:
    each of the eleven has a run folder.
    The gate round merged as `38435caf03` at 2026-12-02T06:35:42-05:00
    (written at 2026-12-02T06:39:57-05:00).
    Its merge owner held it on one scan finding,
    the placeholder `a::b::c` in a commit message,
    which the session read and accepted;
    the provider's listing failed three times for the merge owner and four times for the session,
    answered the session at 06:35:10,
    and no standing machine's name occurs in the branch (a count of 0 beside a control string counted 43 times).
    Its own whole gate was red on three tests on a machine of another image and an older tree,
    which the session's gate decides.
    The whole gate of `main` at `38435caf03` for the release runs since 2026-12-02T06:38:04-05:00,
    in the user unit `whole-gate-of-main-on-a-rented-machine-for-the-wrappers-alpha-60-second-start-2026-12-02`,
    from the worktree `.claude/worktrees/whole-gate-of-main-for-the-wrappers-alpha-60-2026-12-02`,
    on a machine with the session's own prefix `uy`,
    its log and exit code under `~/temp/agent/whole-gate-of-main-for-the-wrappers-alpha-60-2026-12-02/keep/`.
    The session destroys that machine through the task's own `destroy` when the gate has ended,
    and removes the worktree after the release.
    Its first start was refused in 18 seconds:
    the README's command with `--backend ovh` and no `MVM_BACKEND` answers `no backend named`
    (issue 6894,
    and a fix round with the prefix `uz` queued at order 89).
    Six of the fifteen routing tables are acted on and 34 issues are closed on them.
    The next free order is 90 and the next free prefix is `xa`,
    since the series before it are used up.
    The release gate was red twice and nothing is released
    (written at 2026-12-02T06:55:21-05:00).
    Its first call,
    on the machine it had just made from the gate's own image,
    ended at the step the gate round built:
    `PID NAMESPACE CONTROLS RAN: 0 of 4`,
    each control a compile that failed,
    two naming `permission denied when opening file` for a crate's source under the account's `.cargo/registry/src`.
    Its second call on the same machine compiled and ended at the same step with 3 of 4:
    `service_commit::a_commit_from_a_pid_namespace_lands` failed,
    and the step's line holds none of the control's own words.
    So the suite of `main` at `38435caf03` has not run in the gate.
    The gate round had shown 4 of 4 on a machine it adopted,
    of another image and an older kernel.
    It is resumed for a third run (order 90) with both findings in two notes kept under
    `~/temp/agent/notes-to-held-rounds-2026-12-01/`,
    and its bar is a kept log of 4 of 4 from a machine its own gate call made from the gate's own image.
    The package's lint,
    red in that gate on two regular-expression literals and a module imported twice in one test file,
    is green again since `2a3a320369`
    (`lint:oxlint` for the whole package exits 0 with no warning and no error).
    The session's machine was destroyed through the task's own `destroy` at 2026-12-02T06:54:52-05:00,
    and the listing then showed no machine without a running round;
    the gate's worktree stays until the release,
    and the gate's logs are under `~/temp/agent/whole-gate-of-main-for-the-wrappers-alpha-60-2026-12-02/keep/`.
    Both cargo-shadow fix rounds on the read of 0.1.5-alpha.32 are merged,
    issue 6892 as `62fe449fb1` and issue 6891 as `6ded959952`
    (the crate's suite on the merged tree:
    1453 passed and 29 skipped),
    and both issues are closed.
    `monochromatic-cargo-shadow` 0.1.5-alpha.33 is released at `256951ca2c`
    (written at 2026-12-02T07:35:13-05:00):
    in both published archives the two guard sentences count 0 and the control sentence counts 1.
    Its one release read,
    by Claude Sonnet,
    says DOES NOT MEET THE BAR
    (written at 2026-12-02T07:59:36-05:00;
    0 High,
    0 Medium,
    3 Low;
    kept at `~/temp/agent/second-pass-read-of-cargo-shadow-0.1.5-alpha.33-2026-12-02/keep/review.md`).
    One finding counts,
    at one fault:
    the walk that measures a unit counts what a mount inside it shows,
    so the size cap can remove older units on that figure;
    what is lost is compiler output a build makes again,
    and no run has met it.
    Both findings of the read before are mended.
    Issue 6895 holds the findings,
    and one fix round is queued at order 101 with the prefix `xg`;
    it also lists every walk of the crate once,
    so that the next read finds no third walk that crosses a mount.
    The cleanup timer stays off,
    and the owner is not asked
    (the standing answer:
    asked again only if the pool passes 75% full).
    Both merge owners were replaced with fresh ones on Claude Sonnet:
    the wrapper area's passed 250,000 tokens,
    and the shadow tools' had been ended while no shadow round ran.
    Their start prompts are kept beside their briefs.
    Six closing comments that cite commits of unmerged branches were read by hand
    (written at 2026-12-02T07:35:13-05:00),
    and four of the six verdicts did not stand.
    Issue 6384 is closed:
    its fix came to `main` with issue 6795's round on 2026-11-30,
    red first.
    Issues 6373 (a landed worktree's removal can destroy work) and 6383 (the guard against discarding work) are not closed:
    every control the routing round named was on `main` before the issue or its branches existed,
    so two read-only survey rounds at orders 96 and 97 compare the unmerged branches with `main` state by state,
    and a fix round follows each table.
    Issue 6379 waits on 6373;
    issue 6381 is not closed,
    because the prune command the round named predates the issue;
    issue 6376 waits for one timed dry run.
    An audit of every issue closed on a routing table today,
    by whether its comment cites a commit later than the issue's filing,
    is kept beside the tool as `keep/audit-of-todays-closings-by-date-of-the-cited-commits.txt`:
    two closed issues cite none,
    6396 (a limit the project decided to record) and 6424 (its fix is of 2026-11-30,
    named without a hash),
    and both closings stand.
    Four of the five new fix rounds were sent the project records that bear on their subjects,
    kept under `~/temp/agent/notes-to-held-rounds-2026-12-01/`.
    Three more rounds are queued
    (written at 2026-12-02T07:40:46-05:00).
    At order 98,
    the round on issue 6893 that makes the session's tools for starting,
    holding and waiting for rounds into tested commands of `package/pi-shared/subagent-driver`;
    it switches nothing over,
    and the session switches its units after the merge.
    At order 99 with the prefix `xf`,
    a fix round on issue 6385
    (the gate's throwaway checkout is built by a fixture Git,
    and no control hands its service the machine's journal).
    At order 100,
    a third read-only survey,
    on issue 6381:
    which of the rules the project decided on 2026-11-15 for removing old tool versions `mpm-shadow` applies on `main`,
    where removals run,
    and where the measured cost of the unmerged branch came from.
    Round E2 of the unmount build plan merged as `ed1e6867ff`
    (written at 2026-12-02T07:47:18-05:00):
    every ending a forced removal makes is also filed as one journal entry.
    Round C4 still runs,
    and round E1 stays held until it merges;
    E1's brief gained a step for the two things E2 left,
    which the plan's hand notes name.
    The merge owner of the shadow tools was told to end,
    since no shadow round runs.
    All fifteen routing tables are in
    (written at 2026-12-02T07:59:36-05:00).
    The last two,
    over held work of November,
    close nothing by themselves:
    nine issues are sized as fixes
    (6446,
    6445,
    6441,
    6439,
    6435,
    6358,
    6355,
    6353 and 6316),
    three done or gone verdicts wait for a read by hand
    (6347,
    6426 and 6428),
    and six wait on the owner or on another issue.
    The session read both tables without posting
    (`keep/dry-*.txt` beside the tool).
    A machine prefix the session handed out,
    `xb`,
    was also the example label `main` prints in the wrapper's README and in `bin/native-rented-gate*.ts`,
    so the branch scan read `main`'s own example as a standing machine's name.
    The round on issue 6380 was told to destroy its machine and take `xh`,
    the example on `main` stays,
    and the session's allocator now skips every label the tree holds.
    From the last two tables the session queued,
    at orders 102 to 111
    (written at 2026-12-02T08:03:56-05:00):
    seven wrapper fix rounds
    (issues 6355,
    6353,
    6441,
    6445,
    6446,
    6435 and 6358,
    with the prefixes `xi`,
    `xj`,
    `ya`,
    `yb`,
    `yc`,
    `ye` and `yf`),
    one cargo-shadow fix round
    (issue 6439,
    prefix `yg`),
    and two more read-only surveys
    (issues 6426 and 6428,
    whose gone verdicts the session did not accept).
    Issue 6347 is closed as a limit the project decided to record.
    Issue 6316 waits for a design talk with the owner,
    which the owner's own comment on it asks for;
    its steps are in the session's task list and no round is started for it.
    The batch starter stood at its cap of 25 rounds when these were queued,
    so they start as running rounds end.
    The survey on issue 6373 ended
    (written at 2026-12-02T08:46:58-05:00).
    The issue's own three losses are guarded on `main` on both removal routes,
    by controls of 2026-11-12.
    What `main` does not keep is what the unmerged branches were built for after that,
    and the project decided it on 2026-11-12
    (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
    "How far the protection of a worktree being removed reaches"):
    a commit that only a name dying with the worktree reaches,
    an edit under `assume-unchanged` or `skip-worktree`,
    a commit only a nested detached worktree holds,
    and a typed unforced removal that does not ask what the two landed routes ask.
    One fix round is queued at order 112 with the prefix `yh`,
    in seven states,
    each with a control that fails first;
    the issue closes after a wrapper release carries the guards,
    and the session's task list holds the rest.
    The survey ran three probes with real Git by an absolute path,
    in throwaway repositories with a home of their own,
    which every brief forbids;
    nothing of this account was touched.
    The round on issue 6557 merged as `0df636a062`
    (the owed line stops for a worktree that is gone and unregistered),
    and the session closed the issue with its sentences read one by one.
    The gate round's third run merged as `dabdcedcdd`
    (written at 2026-12-02T08:54:46-05:00):
    on a machine the gate's own call makes its script ran as root,
    so the account's compile was refused its own registry;
    the script now hands that work to the account,
    and its kept log holds `PID NAMESPACE CONTROLS RAN: 4 of 4`.
    That gate's suite answered status 100 on two controls of `service_index_machine_tests.rs`,
    which were stale and not a matter of the machine:
    `8e9bae349d` prints a removal's path bare where it needs no quotes,
    and the two controls still asserted quotes.
    The session mended them as `c35cd2adce`
    (test-only,
    the layout checked,
    not compiled on the workstation),
    and a whole gate of that tree runs on a freshly made machine of the session's own prefix `yi`,
    in a user unit that destroys the machine when the gate ends;
    its logs are under `~/temp/agent/whole-gate-of-main-for-the-wrappers-alpha-60-second-gate-2026-12-02/keep/`.
    The round on issue 6885 (the clone rung's limits) still runs.
    At 2026-12-02T08:50:38-05:00 its worktree held seven changed files and one new page and no commit,
    of which the session keeps a copy under `~/temp/agent/kept-uncommitted-work-of-the-round-on-issue-6885-2026-12-02/`.
    Its report moves the changed-path cut for every file system on readings of XFS and btrfs alone,
    so a note asks it to commit,
    to measure the cut on ZFS before it moves there,
    and to correct one sentence that says the opposite of its code;
    the session accepts its limits only with that reading.
    Two follow-up rounds of the routing are queued:
    at order 113 a docs round that writes every stated sentence where its table names,
    and at order 114 a read-only round that drafts the questions for the issues waiting on the owner.
    A correction to that sentence,
    written at 2026-12-02T09:05:07-05:00:
    when it was first written the two were not queued,
    because the brief script had stopped on one of its own checks and the session had not read its output;
    they were queued at 2026-12-02T09:03 after the check was corrected.
    The gate's first call of that morning made no machine:
    `mvm` refused its create in 28 seconds,
    because a create that names a size ended at the first region that does not have it in stock
    (issue 6896;
    the first region of the list had no room and the second did not have the size).
    The session mended `mvm` on `main`,
    its three controls red first:
    a named size now asks each region of the list in turn,
    and the refusal lists what a region has in stock by name.
    The gate runs again on a machine made with two regions named in `MVM_OVH_REGIONS`,
    a workaround that the next gate call drops.
    A note tells each running round that has no machine yet to merge `origin/main` before its next create.
    The round on issue 6894 merged as `595e71d447`,
    so the gate takes its backend from the flag alone.
    The round on issue 6895 ended once when every writer route was held,
    and the resume loop started its second run within a minute.
    The wrapper's `0.6.1-alpha.60` no longer waits for a gate
    (written at 2026-12-02T09:18:29-05:00):
    the session had held it for a green whole gate,
    and no record supports that hold.
    The project's answer is "Gate after release."
    (`package/git-policy/cli/README.md`,
    "The wrapper's full gate runs after each release"):
    a release is dispatched and awaited,
    the gate then runs on `main`,
    and a failure the known red list does not explain becomes a finding for a round and holds no release.
    The release runs in the user unit `wrapper-release-of-0.6.1-alpha.60-dry-run-then-release-then-wait-2026-12-02`,
    its dry run first;
    its steps write under `~/temp/agent/wrapper-release-of-0.6.1-alpha.60-2026-12-02/keep/`.
    The gate of `c35cd2adce` goes on beside it;
    between that tree and `main` the wrapper package changed only under `bin/`.
    The writer pool refuses new rounds for now
    (it ended a run about every ten minutes from 08:46,
    each resumed by the loop),
    so by the owner's overflow rule the question-drafting round left the queue for a Sonnet subagent,
    and the docs round (order 113) waits for the pool.
    Beside it waits order 115,
    a round on issue 6897:
    the unit run of `package/mvm/cli` takes about half an hour,
    because one file sits idle after its cases pass.
    Issue 6896 is closed:
    its closing comment holds the three controls red and green,
    the package's whole unit run,
    and the one real create that walked past a region without the size.
    The wrapper's `0.6.1-alpha.60` is published
    (written at 2026-12-02T09:25:23-05:00):
    dry run 46900108769,
    release run 46900425015,
    publish run 46900693971,
    tag `monochromatic-git-policy-cli-v0.6.1-alpha.60` at `02efd3fb62`,
    with an archive for each of the two Linux targets and a checksum file;
    an alpha is not sent to crates.io.
    Its Rust outside test files measures 334,828 lines of code in 2,642 files by the guide's `tokei` command,
    the same on `main` and at the tag.
    Its two second-pass reads are in,
    each a same-vendor read and not an independent review,
    and each stands under `package/git-policy/cli/doc/` as its reader wrote it
    (written at 2026-12-02T09:58:36-05:00):
    `second-pass-read-of-0.6.1-alpha.60-of-2026-12-02-the-removal-and-what-ends-processes.md`
    and `second-pass-read-of-0.6.1-alpha.60-of-2026-12-02-commits-pushes-merges-and-the-rest.md`.
    The first found two High findings,
    neither met by a real run on record,
    and the session read their source lines at the tag:
    a command that gives up waiting for its detached child releases the slot's claim over the child (issue 6899),
    and the test for a locked holder namespace reads the scan's evidence process without checking it is still in that namespace (issue 6900).
    Each has a fix round,
    sized as the cheapest safe change with one control.
    Its two Medium findings are states the build plan already gives to rounds C5 and C6,
    whose briefs carry them.
    Its finding L1 is the session's own mistake:
    the release commit's subject says three things that are merged and called by no command,
    and a corrective comment stands on that commit.
    The second read found no High and no Medium.
    Round C4 of the unmount build plan merged as `4c248fb9ff`,
    and the hold unit released round E1 into the queue.
    The wrapper area's merge owner was replaced at its context bound;
    the new one started from
    `~/temp/agent/merge-owner-digest-2026-11-29/the-sessions-start-prompt-for-a-fresh-wrapper-merge-owner-of-2026-12-02-eighth-context.txt`.
    The round on issue 6385 was told to destroy its machine and take a prefix the tree does not hold,
    because a page on `main` quotes a destroyed machine's labels of its old prefix and the branch scan read them as live.
    The drafting round for the owner's questions returned:
    its draft is in scratch and no fact of it has been checked by the session yet.
    What followed,
    written at 2026-12-02T10:16:54-05:00:
    - The two High rounds left the Pi queue at 2026-12-02T10:07:39-05:00 for overflow writers on Sonnet,
      by the owner's rule "Overflow writers to sonnet.":
      they had waited past 400 seconds and the pool cut a run at every pass from 09:52.
      Issue 6899 is agent `ac17ed9d64ffb4ce9` with machine prefix `yj`,
      issue 6900 is agent `a49e2fa49e1e8dbd0` with prefix `yk`.
      Each works in `.claude/worktrees/pi-<its prompt's name>` on the branch `fix/<that name>`,
      and writes `keep/report.md` in the scratch folder its prompt names.
      Neither has a folder under `pi-runs`,
      so the wrapper's merge owner was told at their start and is told by the session when each ends.
    - Round C5 of the unmount build plan is queued at order 117 (prefix `ym`).
      What its brief says of `main` after round C4,
      from the session's own read:
      one call at the fresh entry does the read,
      the refusals and the endings,
      and it stands after the preparation's refusals,
      so no process is ended before a refusal today;
      a person's lock is deleted before the read can refuse,
      which is the release read's M1;
      and the endings' lines are dropped by the entry,
      so a removal ends a holder and its report prints no line for it.
      Round C5 mends M1 by the order and carries the lines.
    - Round C6 is briefed (prefix `yn`) and held by the user unit
      `hold-round-c6-of-the-unmount-build-until-round-c5-has-merged-2026-12-02`,
      which queues it at order 118 when round C5's branch has merged and gives up after 48 hours with a line in its log.
      Its brief carries both places of M2:
      the resumed entry,
      and the entry past a plan that could not be read (`removal_forced_start.rs`).
    - Round E3 is not briefed.
      It changes `removal_completion.rs` and `the_childs_act.rs`,
      which the round on issue 6899 changes now,
      so it is briefed when that round has merged,
      and it then also covers the claim left to the child and the release read's L3
      (the hand-over line that calls a file a folder).
    - Round C7 is not briefed and its section no longer holds as written:
      its reader for a removal handed on before the plan fell away with the hand-over.
      What stays of it is the owner's answer "Only when work is left (Recommended)"
      for a removal the child after the plan finished with something left to do,
      and the one clause for a lines file that stands and cannot be read.
      A hand note in the plan and a brief from the code as it stands are owed.
    - The Low findings are routed.
      Five rounds are queued at orders 119 to 123:
      the removal read's L2,
      L4 and L7 as words (prefix `yo`);
      the commit read's L2,
      L4 and L6 as words,
      with one SPEC sentence the merge of `6c89154697` named (prefix `yp`);
      issue 6479,
      reopened,
      whose control still has the margin its closing comment said was gone (prefix `yq`);
      the landing's carry,
      one stated sentence for its single racy test and one measurement of its cost for a commit of one path (prefix `yr`);
      and issue 6901,
      filed for the holder scan's spelling of a path outside ASCII (prefix `ys`).
      The removal read's L5 and L6 went into round E1's prompt as a note at 2026-12-02T10:14:01-05:00,
      before that round started.
    - The alpha's GitHub release is not flagged as a prerelease,
      as the two alphas before it are not:
      `package/crate-release/cli/README.md` says a release made by the publish workflow never is.
    - The round on issue 6380 merged as `6c89154697`,
      and the issue stays open.
      Of what its merge named,
      one thing is owed a small round and has none yet:
      the window after the new check,
      where the private index goes between the check and the change list.
      Nobody has met it,
      and it is the harm the round mended,
      so it gets the cheapest safe change and one control.
      The rest are stated:
      no control exercises the refusal on the Git-built route,
      the refusal is an engine failure and not a core finding,
      and the matrix the issue asks for was not rerun.
    - The read-only survey of issue 6383 ended with ten states it says need a round;
      its table is kept at `~/temp/agent/kept-survey-tables-2026-12-02/survey-of-issue-6383-table.md`,
      and its fix round was queued at order 124 (prefix `yt`) and has ended.
    What followed the owner's dialog,
    written at 2026-12-02T18:11:58-05:00:
    - A dialog of three questions was put to the owner at 2026-12-02T10:24:07-05:00 and read at 18:05:27-05:00.
      The session was held in it for the whole time between.
      The answers are in
      `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
      under "Three answers of 2026-12-02":
      the hold of 2026-11-18 on heavy worktree use is over;
      a forced or path checkout in a main worktree runs when the tree's status lists nothing;
      a commit whose admission record cannot be written keeps being refused and names the cause on the terminal.
      Done on them:
      the label `blockedBy:zfs-route` is off issues 6377,
      6386,
      6425 and 6440 with a comment each;
      rounds for issues 6790 and 6289 are queued at orders 125 and 126 (prefixes `yu` and `yv`);
      read-only surveys of the held branches of issues 6386,
      6425 and 6440 against `main` are queued at orders 128 to 130.
      Issue 6377 has a question of its own that is not asked yet.
    - Three issues were settled by the session without a question,
      under the owner's standing word on non-destructive options,
      each with the veto open:
      issue 6407,
      where the later of two answers says "leave the branch",
      is closed as not planned and the branch stays;
      issue 6403 gets one stated sentence in the specification and no code,
      not written yet;
      issue 6406 keeps retrying as an unknown host key does and says so in its notice,
      which needs one small round that is not briefed yet.
    - While the dialog was open,
      the wrapper's merge owner ended at its context bound at about 11:48 after eight merges,
      the last `9d6aeef2e9`,
      and nineteen wrapper rounds ended between 11:46 and 15:48 with nobody to read them.
      Its successor,
      agent `a8ebdc978fb82719c`,
      started at 2026-12-02T18:06:13-05:00 from
      `~/temp/agent/merge-owner-digest-2026-11-29/the-sessions-start-prompt-for-a-fresh-wrapper-merge-owner-of-2026-12-02-ninth-context.txt`
      and takes them oldest end first.
      It merged three rounds (`191242ba0e`,
      `782d52e4e4`,
      `8133ffb5a2`) and was itself replaced at its context bound by agent `ab81428b89f4d63c1`,
      whose start prompt stands beside the ninth's under a name ending `tenth-context.txt`.
      No rented machine stood at the listing the session made when the dialog closed.
    - Both overflow writers ended.
      Each was refused its own write of `keep/report.md`,
      so the session saved each writer's final answer to that path unchanged.
      Issue 6900's branch takes "locked" only from an evidence process still in the holder's namespace,
      with a control that was red on `main`.
      Issue 6899's branch leaves the claim to the child on every stop where a child exists,
      and it mends a second defect its control met:
      a forked child inherits the command's kept birth identity and writes it beside its own process number,
      so the slot reads as free while the child works.
      By the round's report the release `0.6.1-alpha.60` carries that defect on the ordinary hand-over too;
      a comment on issue 6899 says so.
      Neither branch is merged yet.
    - The shadow tools' merge owner merged the round on issue 6439 as `0c133a35f1`,
      held the round on issue 6895 because its list of walks lacks two,
      and ended at its context bound at 2026-12-02T18:10:01-05:00 with its brief brought up to date
      (`~/temp/agent/merge-owner-of-the-shadow-tools-2026-11-30/keep/brief-for-the-next-merge-owner-2026-12-01.md`).
      The round on issue 6895 is resumed with a note at order 127.
      A successor is started when that run ends;
      none runs now.
    - Queued after that entry,
      written at 2026-12-02T18:22:24-05:00:
      one fix round each for the states the surveys of issues 6426 and 6428 say need a round
      (orders 131 and 132,
      prefixes `yw` and `yx`);
      one small round for the session's own choices on issues 6406 and 6403 (order 133,
      prefix `yy`),
      which are recorded as the session's and open to veto in the decision record's section
      "Three issues the session settled on 2026-12-02 without a question";
      and the round on issue 6885,
      whose measurements are accepted,
      resumed at order 134 for one sentence that calls an eighth of the tree a quarter.
    - The round on issue 6383 (prefix `yt`) is held by the session's word.
      Its brief told it to take out `main`'s judging of a `!` shell alias,
      on the owner's answer of 2026-11-15.
      `main` has read and judged a plain `!git` alias since 2026-11-27
      (`356fd67456`,
      `c578ff0c80`),
      built after a release read found that the alias spelling reset a dirty main checkout,
      so the code is newer than the answer the brief quoted.
      The owner was asked and answered "Keep judging plain !git (Recommended)"
      (the decision record's section "A plain `!git` alias stays judged"),
      so that state of the round does not merge as briefed:
      if the round took the judging out it is returned with a note to put it back.
      The session read the round's report and branch at 2026-12-02T18:47:52-05:00:
      it stopped at that state by itself,
      the alias control file is not in its diff,
      and the hold is lifted,
      so the round merges on its bar in its turn.
      Its other state from the same answers,
      a forced clean that deletes a nested repository and logs it,
      may merge:
      the saved copy on `main` is older than the answer.
    - What the afternoon's merges named and how each is sized:
      issue 6296 (`0cbbc41348`) leaves one question for the owner,
      whether the copy's-stage arm gets the old branch's intended-record design;
      issue 6446 (`fec9e4e9de`) put a new build step into the release build that has never run on the real crate,
      so the next alpha's dry run is its first real run and is watched as that;
      issue 6902 is filed for an `mvm` run that ends 0 when its destroy could not confirm the machine gone;
      issue 6648 (`dd2c082445`) recorded a case with neither registration nor folder,
      which the [live check][wrapper-checks] at 2026-12-13T02:37:50+00:00 confirmed still goes to Git,
      issue 6441 (`1536588c0d`) is closed without a ZFS clone made;
      issues 6420 (`191242ba0e`),
      6298 (`f450724577`) and 6445 (`782d52e4e4`) each narrow a window they do not close,
      state it,
      and stay open.
      None of these gets a round of its own today.
    - Checked by the session:
      round E1's first run started at 10:15:14,
      after the note of 10:14:01,
      and its branch changes the three files the note names;
      at the release's tag the command's birth identity is kept in a value set once
      (`process_identity.rs`,
      `CURRENT_IDENTITY`) and the claim's own record takes it from there
      (`single_owner_claim_liveness.rs`),
      which is what the round on issue 6899 says a forked child inherits.
    - Two things to do otherwise next time:
      an overflow writer is told to write its report through the shell,
      because its file tool refuses reports;
      and a dialog can hold the session for hours,
      so before one a merge owner past half its context bound is replaced,
      and the dialog is put when few rounds are due to end.
    - The round on issue 6899 merged as `87f2dad8ac`
      (written at 2026-12-02T18:34:00-05:00).
      By the merge's account its one control is red without the second mend and green with it:
      the kept log at `c369c39fd6` shows the claim file naming the child's process with a birth identity that is not the child's.
      The issue stays open:
      the round wrote no closing line.
      Round E3 of the unmount build plan is queued on that merge at order 135 (prefix `yz`);
      it also names what force did in the sentence the round on issue 6899 added,
      and it takes the release read's finding on the hand-over line that calls a file a folder.
      The shadow tools have a merge owner again,
      agent `ae4d0ffd92b046680`,
      started when the fourth run of the round on issue 6895 ended idle.
    - The round on issue 6900 merged as `f80b731579`
      (written at 2026-12-02T18:36:59-05:00),
      so both High findings of the read of `0.6.1-alpha.60` are mended on `main`.
      Issues 6899 and 6900 stay open on purpose:
      neither merged tree was rebuilt after `main` moved,
      and no guest or threaded run was made.
      Each is closed by the session,
      with the evidence in its closing comment,
      when the wrapper's merge owner names the first round whose branch holds both merges
      and that round's check and suite are green;
      its merge message then carries a line that begins `FIRST BUILD ON BOTH HIGH MENDS:`.
      The two merged branches are deleted,
      local and on origin.
      One visible change to state when they close:
      a namespace that is locked,
      whose evidence process has moved away,
      now reads as not locked,
      so the removal refuses after the plan and ends nothing.
    - The cargo-shadow round on issue 6895 merged as `d03b034dee`
      (written at 2026-12-02T18:42:04-05:00),
      and its new control is red on this workstation:
      the whole suite on the merged tree ran 1457 tests,
      passed 1456 and failed
      `lean_size_caps_tests::a_mount_below_a_unit_is_counted_neither_by_the_size_cap_nor_by_its_figure`.
      The fixture measures the unit before it makes its two mount-point folders,
      and on ZFS a directory's size follows its entries;
      the mend of issue 6895 itself holds.
      Issue 6903 is filed and a test-only round is queued at order 136 (prefix `za`).
      The next cargo-shadow alpha waits for that round by the session's choice.
      The shadow tools' merge owner ended by itself after the merge,
      with its brief current,
      because no shadow round was running;
      a successor is started when the round on issue 6903 ends.
    - Three surveys of the branches the old hold kept ended at about 18:50
      (written at 2026-12-02T18:56:28-05:00;
      their tables and reports are copied to `~/temp/agent/kept-survey-tables-2026-12-02/`,
      which is scratch and expires a day after its last change).
      Issue 6386:
      twenty-four states,
      twelve to build;
      the session chose to rebuild them on `main` in rounds,
      and a read-only round at order 138 lays that out as a plan page in its `keep/` folder,
      which the session commits as an unapproved proposal and gives to a gate reader.
      Issue 6440:
      eighteen states,
      four to build;
      three of them are one mechanism that rests on answers of 2026-11-13 and 2026-11-15,
      older than the unit-age removal `main` has since 2026-11-28,
      so no round is briefed from them until the age of those answers against the code is settled;
      the fourth,
      a person's directory under the build base that a pass would remove after twenty-one idle days,
      gets the cheapest safe change and one control.
      Issue 6425:
      thirty-five states,
      ten to build;
      four are one-line changes,
      three are mechanisms,
      and the bound for a worktree nobody claims waits for the owner's number.
      None of these rounds is briefed yet except the plan round.
    - A read-only round at order 137 drafts the owner's questions from the survey of issue 6381,
      the merge of issue 6296 and entry 8 of the survey of issue 6428,
      with a check of each answer's age against the code.
      A gate reader on Claude Sonnet checks three questions drafted earlier (issues 6286,
      574 and 492);
      its file is `~/temp/agent/gate-read-of-three-drafted-owner-questions-issues-6286-574-492-2026-12-02/keep/review.md`.
    - The wrapper's merge owner reaches its context bound after two or three rounds
      (the tenth read 243,000 tokens after two merges and 14.5 million in all),
      which is why merges are the slowest step.
      The mend in hand:
      two merge owners at once,
      each with its own copy of the toolkit folder and its own list of rounds.
    - Two merge owners work in the wrapper's area at once since 19:01
      (written at 2026-12-02T19:00:58-05:00).
      The first,
      agent `ae59d906ffb849064`,
      keeps the folder `stretch-ten` and the brief its predecessors used,
      and takes unread rounds oldest end first.
      The second,
      agent `ab732d1335a17ebfb`,
      works from a copy,
      `stretch-ten-lane-b`,
      with a brief of its own beside the first's,
      on seven rounds that are its alone:
      C5,
      E1,
      the rounds on issues 6373 and 6383,
      two of the rounds on the Low findings,
      and the landing's stat-data round.
      Those seven stand on the first owner's held list so its triage passes them.
      Both merge in the main checkout with no lock between them:
      the Git wrapper is what makes that safe,
      and a collision is its defect to file.
      The script that made the copy runs once and is not run again.
      A successor of either starts from that lane's start prompt,
      which stands in `~/temp/agent/merge-owner-digest-2026-11-29/`.
      The tenth owner ended at 261,000 tokens after two merges,
      one hold and one round read.
    - The driver round on issue 6893 was held:
      two tests of its own file fail when the file runs alone,
      because the starter sleeps its pass interval after the last pass a caller asked for.
      It is returned with a note and resumed as its third run at order 139.
    - A cargo-shadow round at order 140 keeps a directory that holds nothing of Cargo's from being judged as a build tree
      (the one state of issue 6440 that could lose a person's files;
      nobody has met it).
    - A driver round at order 141 meets four small states of issue 6425,
      each by a small change with a control:
      two starts of one run name,
      a kept inbox message replaced without a word,
      a run whose last answer was empty,
      and a changed path Git quotes.
      Six states of that issue stay open,
      one of them for a number that is the owner's.
      A brief of the session had quoted "Merge when shown to narrow" as an answer about cargo-shadow;
      it is an answer about the wrapper's merge bar
      (`doc/decision/cli-git-wrapper-branch-merge-bar-for-integration-passes.md`),
      and the brief's own check caught it before the round was queued.
    - What stays of round C7 of the unmount build plan is briefed under the prefix `ze`.
      The unit `hold-round-c7-of-the-unmount-build-until-round-e3-has-merged-2026-12-02` holds it,
      and queues it at order 142 when round E3's branch is merged on `main`;
      the plan's hand notes of 2026-12-02T19:04 say what was narrowed.
    - An mvm round at order 143 makes a one-shot run whose destroy could not confirm the machine gone say so and end non-zero
      (issue 6902;
      nobody has run that state,
      so the round confirms it first).
    - The two merge owners merged three rounds within four minutes of each other,
      with no collision in the main checkout
      (written at 2026-12-02T19:12:57-05:00):
      the round on issue 6435 as `70cfb45dd6` at 19:06:02 and the round on issue 6479 as `b3721ef7bf` at 19:09:34,
      by the first,
      and round C5 of the unmount build plan as `569318daa1` at 19:08:39,
      by the second.
      Issue 6479 closed on push;
      issue 6435 stays open.
      Round C6 was queued by its unit at 19:10:39,
      and its prompt was extended before it started with two things the merge of round C5 named:
      that the resumed entry's order is unchanged whatever round C5's report says,
      and that a refusal at the second position still says nothing was changed where a person's lock is already gone.
      One defect of the session's setup:
      the round names given to the second merge owner were cut at about 110 characters,
      taken from a printed column;
      both owners were told,
      and the first mended its own held list.
      The session's task list was cut to open work:
      the finished entries were deleted.
    - Round E1 of the unmount build plan was held by the second merge owner at 19:13:
      its branch,
      based on `main` of the morning,
      no longer merges
      (two conflicting files,
      the package's README and the weighing's test file).
      It is returned with a note and resumed as its second run at order 144;
      the resumed run is the second merge owner's to read,
      because the round stands on the first owner's held list.
      Its merged tree holds both High mends and round C5,
      so its logs are asked for as the first build on both.
    - The docs round on the routing tables' stated sentences merged as `f3a66c20ad` at 19:12:55,
      and the session closed its twelve issues by hand at 19:15,
      each with a comment that names where its sentence stands
      (written at 2026-12-02T19:15:34-05:00):
      2052,
      630,
      6364,
      6389,
      6427,
      6429,
      6678,
      6723,
      6745,
      6788,
      6791 and 6808.
      That round left one thing for the owner,
      which the questions round at order 152 carries
      (the session first wrote here that the round at order 137 carried it,
      without having read that round's prompt for it):
      two lines of the wrapper's SPEC that still say a process whose working folder cannot be read keeps its worktree,
      against the age rule.
    - The round on issue 6373 was held by the second merge owner:
      Git merges it with no conflict,
      but the merged tree does not type-check,
      because the round on issue 6355 changed a parameter of a function the branch calls once more.
      The owner found it by reading the merged file,
      not by a build.
      It is returned with a note and resumed as its second run at order 146.
      Rounds that ended at midday rest on a `main` many merges old,
      so each is read against the merged tree before it merges,
      and the resumed runs of round E1 and of this round are the first builds on a tree that holds both High mends.
    - Round C9 of the unmount build plan,
      the measurement of what the read costs,
      is queued at order 145.
    - The gate read of three drafted questions ended
      (written at 2026-12-02T19:18:43-05:00;
      its file is `~/temp/agent/gate-read-of-three-drafted-owner-questions-issues-6286-574-492-2026-12-02/keep/review.md`,
      scratch).
      To ask,
      with its corrections:
      how the proof `test:service-manager` gets its harm (issue 6286);
      where the name check of issue 574 runs;
      and with which severity that check ships.
      Not to ask:
      the second question of issue 6286,
      where the cheapest safe change is taken
      (the fixture writes a recorded earlier unit text);
      which names count as understood for issue 574,
      which is not ready until a word list is named and the repository's own names are counted against it;
      and the three parts of issue 492 as drafted.
      The session asks one question on issue 492 all the same,
      because the issue carries the label `ready-for-human` and an answer of the owner of 2026-09-06 tracks it:
      close it as a stated limit,
      keep it open,
      or build the stage.
      The read also found that issue 492's design rests on plugin policies the wrapper retired on 2026-10-13.
      The round on issue 6385 merged as `f9b2614c77` at 19:16:35;
      that issue stays open,
      and its list of branches is the session's to correct.
    - Both merge owners of the wrapper's area handed over at their context bound and both have successors
      (written at 2026-12-02T19:22:47-05:00).
      The first lane's owner merged five rounds between 19:06:02 and 19:18:52,
      the last of them the round on issue 6665 as `3b8d80e0e7`,
      which closed its issue on push;
      its successor is agent `ab5c51d2efb287191`.
      The second lane's owner merged round C5 and the round on issue 6383 (`66d4fb8765` at 19:18:03;
      the issue stays open,
      three of its states built and five not),
      and held round E1 and the round on issue 6373;
      its successor is agent `a47a28a5cf5f2eca6`,
      whose list is the two rounds on the Low findings,
      the landing's stat-data round,
      and the two resumed runs when they end.
      A successor's start prompt is written by
      `~/temp/agent/merge-owner-digest-2026-11-29/write-the-start-prompt-for-a-lanes-successor-2026-12-02.py`.
    - The merge of the round on issue 6665 named a control that is red on `main` itself since 2026-11-28:
      it asserts words a refusal no longer prints.
      Issue 6904 is filed and a round is queued at order 147 (prefix `zg`).
    - The round on issue 6383 left one more place where an answer and the code disagree:
      the owner answered on 2026-11-15 that a forced clean deletes a nested repository and logs it,
      and `main` sets a saved copy aside,
      a move the clone route's preflight also uses.
      Nothing is changed;
      whether the saved copy stays is to be drafted as a question,
      with the date the saved copy was built.
    - The owner answered five questions in a dialog,
      read at 2026-12-02T19:26:09-05:00,
      each with the first option
      (written at 2026-12-02T19:29:22-05:00;
      the decision record's section "Five answers of 2026-12-02 in the evening" holds each option's whole text).
      The dialog was put only after both merge lanes had fresh owners and the shadow tools had one.
      What follows from each:
      issue 6286,
      a wrapper round at order 149 (prefix `zi`) that makes the proof plant one reload on one machine,
      with the fixture writing a recorded earlier unit text;
      issue 574,
      a read-only round at order 150 that counts candidate word lists against this repository's own names,
      since the policy cannot be built before a word list is picked;
      issue 6425,
      a driver round at order 148 for the bound of 24 hours;
      issue 492,
      closed by the session with its stated limit.
      The round on issue 6901 merged as `34fef09111` at 19:24:39 and closed its issue;
      the round on issue 6358 merged as `7cf834f9a5` at 19:27:18,
      and that issue stays open for the measurement it asks for.
    - After a review of the session's own setup
      (written at 2026-12-02T19:35:47-05:00):
      a round at order 151 (prefix `zj`) checks `main` once on a rented machine,
      because about fifteen merges of the day reached it with no merged tree built;
      a read-only round at order 152 drafts questions for three more places where a recorded answer and the code disagree
      (issue 6440's folder-level answers against the unit-age removal,
      the saved copy of a nested repository against "Delete and log",
      and two SPEC lines against the age rule);
      the session waits by itself on the resumed runs of round E1 and of the round on issue 6373,
      and the second merge owner ends instead of waiting for them;
      both merge owners now hand over at 200,000 tokens and name at once any round that had to mend a failure coming from `main`;
      and the unit `keep-the-merge-toolkits-and-kept-evidence-from-the-day-old-cleaner-2026-12-02` touches the merge toolkits,
      the kept survey tables and the gate review every six hours,
      never a reference-time file.
      The two reference-time files carry the time 11:47 of 2026-12-02 and are deleted by the sweep of 2026-12-04:
      before then each is set by hand to a time after the newest round its owner has read.
      The round on issue 6885 merged as `d799eb3fd4` at 19:29:54 with the first check and clippy on a tree that holds both High mends
      (both exit 0;
      its tests were one filter of fourteen),
      so issues 6899 and 6900 stay open for a run of the forced-removal and lock modules on such a tree,
      which the round at order 151 and the resumed run of round E1 both give.
      The two rounds on the Low findings merged as `bc757c7c5c` at 19:29:33 and `fc9621ef6a` at 19:33:47.
    - The second merge lane has no owner
      (written at 2026-12-02T19:37:09-05:00).
      Its second owner merged the two rounds on the Low findings and held the landing's stat-data round:
      one conflict in the SPEC,
      made by the lane's own merge a few minutes before,
      and one sentence of the report that says the landing-level arms exceeded their spread where its own numbers do not.
      The session accepts the two directly timed components as the basis for that round's gate,
      and returned it with a note as its second run at order 153.
      The lane's three rounds are all resumed runs still going
      (round E1,
      the round on issue 6373,
      and this one);
      the session's waits on them start a successor when one ends.
      The first lane's owner has read every ended round and waits for the next.
      The search of issue 6377 has no probe:
      the decision record now says so,
      and a probe written in Rust is owed before any reading.
    - The round on issues 6406 and 6403 merged as `531cdf880e` at 20:16:18,
      and the session closed both issues at 20:17 with what was shown and what was not
      (written at 2026-12-02T20:17:42-05:00):
      the record of a push that finds no `git-lfs` now says the push goes by itself at a later try;
      the service's own retry after a pause was not run end to end.
      The second run of the round on issue 6373 was ended by a model's server error after 27 turns,
      and the resume loop restarted it at 19:59:59 as its third run.
    - The owner asked "Can we parallelize better?"
      (written at 2026-12-02T20:24:19-05:00).
      Measured then:
      23 rounds ran against the owner's bound of 64,
      the queue was empty,
      and the runs that ended since 18:00 had met 2 rate-limit refusals in all,
      against 110 in the 10:00 hour,
      so the limit was neither the machine nor the writer pool but that the session writes every brief itself.
      The change:
      read-only Pi rounds write briefs in a fixed shape into `keep/briefs.json`,
      the session reads each brief,
      and `queue-the-briefs-a-brief-writing-round-wrote.py` in the session's script folder adds the frame and queues it.
      Three such rounds are queued at orders 154 to 156:
      the states the round on issue 6383 left unbuilt with the window issue 6380's merge left,
      the two decided driver mechanisms of issue 6425,
      and the splits of the wrapper's files over the line limit.
      A merge lane is added whenever more than about four rounds wait unread,
      and `main` is checked by a small round after each batch of merges.
      The first lane's owner changed again at 20:20:
      agent `a26d4a2cb97d1e7bb`,
      whose start prompt holds the hand-over mark of 200,000 tokens,
      because its predecessor,
      told the new mark by message while past it,
      ran on to 258,000.
    - Three more brief-writing rounds are queued at orders 157 to 159
      (written at 2026-12-02T20:25:28-05:00):
      the routing of the morning left 31 issues with the verdict `ROUND` and 29 with `PART`
      (`doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/issues-left-open-after-routing-with-their-verdicts.tsv.txt`),
      and each round takes twenty of them:
      it reads what merged or was briefed since,
      and writes a brief only for what is still owed.
      Each file of briefs is read by the session before its briefs are queued.
    - The second merge lane has an owner again
      (written at 2026-12-02T20:30:22-05:00):
      agent `a4157e30aa11a8487`,
      started when the second run of round E1 ended at 20:28:48.
      That run is its first read,
      and it owes the line on the forced-removal and lock modules built on a tree that holds both High mends.
      The round on issue 6373 goes on as its third run and the landing's stat-data round as its second;
      the session waits on each.
    - Round E1's second run is read and the session gave the word to merge it
      (written at 2026-12-02T20:38:16-05:00).
      Its one hold was a scan finding on a boot id a test made up:
      the session checked by script,
      without printing the value,
      that it is neither this boot's id nor the machine id,
      and that three test files on `main` already hold it.
      The package's guide now says a made-up identifier in a test is assigned to a name,
      which the scan lets pass.
      Issue 6900 is closed on that run's logs:
      on a tree that holds both High mends the check and clippy exited 0 and the issue's own control passed.
      Issue 6899 stays open:
      none of its own tests ran there,
      and the round that checks `main` (prefix `zj`) runs the three modules that hold them.
      Round E1 left two things the session owes a round each,
      after its merge:
      the refusal for a holder in the command's own unit names the holder but not the line to run again,
      which the owner's answer of 2026-12-02T03:27:12-05:00 states
      ("the command names the holder and the line to run again");
      and the preflight for a locked unit that the stop replaced is dead code to cut.
      The merged tree's whole `source_guard` module was not run by that round.
    - Round E1 merged as `906984403c` at 20:38:47
      (written at 2026-12-02T20:42:11-05:00),
      1,734 lines added and 81 removed outside test files by its report.
      The round for the refusal sentence it left short is queued at order 160 (prefix `zk`):
      it also runs the whole `source_guard` module on `main`'s tree before its change,
      which round E1 did not after its last merges.
      The cut of the dead preflight waits for that round's merge.
      The second lane's owner ended after this one merge;
      its other two rounds still run,
      and a successor starts when one ends.
    - The writer pool is the bound again at about 25 rounds
      (written at 2026-12-02T21:00:26-05:00).
      Between 20:32 and 20:59 a model's error ended six rounds while 24 to 26 ran,
      and the refusals each had met before its end rose from 1 to 30;
      from 18:00 to 20:00,
      with about 20 running,
      two runs ended and met 2 refusals between them.
      So the session's sentence of 20:20,
      that the limit was not the writer pool,
      held at 23 rounds and no longer holds at 25.
      Nothing is changed for it:
      the starter holds queued batches while the pool has cut a run in the last quarter of an hour,
      and the resume loop restarts cut rounds one a pass,
      each from its own session with its work kept.
      Among the cut rounds are the resumed stat-data round
      (its second run,
      now restarted as its third),
      the rounds on issues 6289,
      6790 and 6904,
      and round C6.
    - The questions round at order 137 ended at 21:10:12
      (written at 2026-12-02T21:12:04-05:00).
      Of its six subjects it says three need a question
      (issue 6381's first decision,
      what carries the removal pass of `mpm-shadow` when nobody asks;
      issue 6296,
      whether the copy-stage arm gets the intended-record design;
      and entry 8 of issue 6428,
      the guard's sentence on its own parent chain against the code),
      two are answered by the record of 2026-11-15 for the shadow tools,
      and one owes a measurement and no decision.
      A reader on Claude Sonnet,
      bounded at 200,000 tokens,
      checks the draft against `main` and writes each question in the form a dialog takes;
      nothing is asked before its file is read.
      The second merge lane has its next owner,
      agent `a2f95c40b024058f8`,
      started on the third run of the round on issue 6373,
      which ended at 21:05:23.
      The cargo-shadow round on issue 6903 was cut by the pool at 21:05:11 and restarts.
    - The rounds collapsed from twenty-five to four between 2026-12-02T21:14:31-05:00 and 2026-12-02T21:17:28-05:00
      (written at 2026-12-02T21:23:30-05:00),
      and the entry of 21:00 that said nothing is changed for the pool no longer holds.
      The cause is measured and stands in the troubleshooting record on every member held
      (its section "What a day of rounds showed on 2026-12-02"):
      one member carries every round,
      one refusal holds it for two minutes,
      and the plugin ends every request that meets a hold longer than a minute.
      Changed the same hour,
      in the session's scratch tools:
      the resume loop starts none in the five minutes after a cut,
      then up to six a pass,
      and neither it nor the starter of held batches goes past twenty rounds running
      (`how-many-cut-rounds-to-resume-this-pass.py` and `whether-a-held-batch-may-start-this-pass.py`).
      Decided with the owner's veto open,
      in `doc/handover/questions-for-the-owner.md`:
      a plugin round builds the longer wait.
      Every wait of the session that fired between 21:14 and 21:18 fired on a cut and not on a finished round:
      the three brief-writing rounds,
      the survey of issue 574,
      the plan round for the commit service,
      the round on three more questions and the check of `main` all restart.
      The round on issue 6373 was held by the second lane's owner for a suite its filters missed:
      one of the 35 tests of the served removal's own suite ran.
      It returns with a note as its fourth run at order 161.
      The gate read of the drafted questions is done and its file is to be read before anything is asked:
      two questions stand,
      on issue 6381's carrier and on entry 8 of issue 6428;
      issue 6296 is not asked.
    - Two questions are ready for the owner and are not yet asked
      (written at 2026-12-02T21:26:59-05:00):
      what starts the removal pass of `mpm-shadow` when nobody types a command (issue 6381),
      and whether the code or the SPEC sentence stands for a removal's own chain of parents (entry 8 of issue 6428).
      Their words as the gate reader left them are in the session's scratch,
      `owner-dialog-three-2026-12-02/questions-as-they-are-to-be-asked.json`;
      each question's last sentence is moved behind its ranking when it is asked,
      so that it ends on the question.
      They wait on one test,
      which a command of the session watches:
      at least fifteen rounds run and the pool has cut none for ten minutes,
      because a dialog holds the session and the restart pace of 21:22 has not yet carried one recovery.
      Before the dialog both merge lanes get a fresh owner with the word to go on while the session is silent.
      The first lane's owner handed over at 21:27 after its one merge,
      the driver round on issue 6893 as `45152af77e`;
      the start prompt of the fourteenth is written,
      and carries the bar of the plugin round that mends the collapse.
      That owner starts when the first round finishes,
      which a second command of the session watches,
      or with the dialog.
      The plugin round is first in the queue of held batches.
    - The owner answered the two questions,
      read at 2026-12-02T21:56:46-05:00
      (written at 2026-12-02T21:58:47-05:00;
      the decision record's section "Two answers of 2026-12-02 in the late evening" holds each chosen option's whole text).
      For issue 6381 the owner chose `mpm-shadow`'s own user service,
      where the session had ranked a step in the daily update first:
      the pass is built on `main` first,
      then the command that writes and enables the unit,
      then the interval from a measurement;
      service or timer is not decided.
      For entry 8 of issue 6428 the owner chose to keep the code:
      one round rewrites the SPEC passage and changes no code.
      No round is briefed for either yet.
      Before the dialog the rounds had recovered to sixteen with no cut for ten minutes,
      and both merge lanes got an owner with the word to go on while the session is silent:
      `aa9ac356a9ab2fa9c` for the first lane and `aa0a40804b3fbf341` for the second,
      which waits for its two rounds.
      During the dialog another session relayed the owner's words on host memory and on hook processes that do not exit:
      at 21:56:46 this session had none standing and stopped none,
      and it sent its account to the session that owns the fix.
      This session watches no host memory and none of its own child processes,
      which is the gap that account names.
    - The owner gave the host memory incident of 2026-12-02 to this session
      (written at 2026-12-02T22:15:35-05:00;
      the record is `doc/troubleshooting/claude-code-cost-dismissal-hook-read-its-whole-log-and-filled-host-memory.md`).
      The owner's words,
      in order:
      "For now turn off cost-dismissal entirely.
      In the long term we'll fix it.";
      "And you gotta do the automatic monitoring for every session part too.";
      "Also make our Claude Code block an identical command called within no other events of another saying "poll blocked"."
      Done:
      the hook is off in three places
      (the Claude Code plugin's manifest and entry,
      the three `cccd` entries of the project's local settings,
      and the Pi extension of the same name,
      which every Pi round had loaded).
      Running:
      two writers on Claude Sonnet,
      because the Pi pool is at the ceiling the session set after the evening's collapse,
      each in a worktree of its own with its task file under the session's scratch folder
      `briefs-for-two-sonnet-writers-after-the-memory-incident-2026-12-02`:
      agent `ae9698224a970c516` builds the guardrail's denial of an identical tool call as a poll,
      and agent `a1791b4b2689ec2de` extends `claude-cpu-watch` to see a session's runaway children and memory running short.
      Neither merges;
      the session reads each report,
      and for the guardrail proves the denial in a live session after the merge,
      since its bundle in the main checkout runs before every tool call of every session.
      Claude Code restarted at about 22:10 when the terminal was ended from outside:
      the session's units and the rounds went on,
      both merge owners were resumed by a message to their ids,
      and every background wait of the session was lost and is started again.
    - Three tests of `source_guard` are red on `main`
      (written at 2026-12-02T22:26:11-05:00),
      in files the merge of round E1,
      `906984403c`,
      brought:
      two printed commands without the end-of-options mark,
      a blocking sleep on the runtime,
      and three test waits with no deadline.
      The round on issue 6790,
      merged as `a11a98677c` at 22:22:55 and closing its issue,
      was the first whose logs ran the whole module on such a tree;
      nobody has run `main` bare.
      The session had given the word to merge round E1 knowing that run was missing.
      A round that mends the three in the code the guards name is first in the queue,
      and the refusal-line round,
      which changes files of the same folder,
      is held by the unit `hold-the-refusal-line-round-until-the-three-red-guards-are-mended-2026-12-02` until that mend is merged.
      Until then every round's whole `source_guard` run shows the three,
      and no round is held for them.
      The plan for the commit service's rebuild,
      which is issue 6386,
      finished at 22:22:45 and is committed as an unapproved proposal,
      `doc/planning/cli-git-the-rebuild-of-the-commit-service-that-needs-no-service-manager-laid-out-in-rounds.md`;
      a reader on Claude Sonnet,
      agent `a56071b8dd5f7f8b5`,
      checks it round by round before any round of it starts.
      The owner decided the block of polls:
      every tool,
      and any entry at all between two identical calls lets the second one through
      (the decision record's section "Two answers of 2026-12-02 on the guardrail's block of polls",
      which also holds the count that made the session withdraw its ranking).
      The writer for the watcher passed 363,000 tokens against its limit of 200,000 and was told to commit,
      report and end;
      a fresh writer goes on from its branch and report.
    - State at 2026-12-02T22:49:28-05:00.
      Merged since the restart:
      the round on issue 6790 as `a11a98677c`,
      and the landing's stat-data round as `096f5f9524` at 22:46:46.
      The stat-data round was merged on the session's word although two of its four test filters matched nothing:
      the names `service_instance_tests` and `slot_identity_store_tests` stood in the session's own note,
      copied from a merge message and never checked against the source,
      where the tests are `service::service_instance::tests` and `worktree_clone_mount::slot_identity_store::tests`.
      The round that mends the three red guards has a note in its inbox to run both once under those names.
      Running past the starter,
      by the session's hand,
      because cut rounds still waited and these go first:
      the mend of the three red guards,
      the watcher round that goes on from a first writer's branch,
      and the round that finishes the guardrail's block of polls from another first writer's branch.
      Both first writers ran on Claude Sonnet and ended past their limit of 200,000 tokens with the work part done;
      their reports are kept in the session's scratch folder `kept-survey-tables-2026-12-02`.
      That makes twenty-three rounds against the ceiling of twenty the session set after the collapse.
      The owner answered two more questions,
      both in the decision record:
      the wait helper of Code Mode goes and the block of polls denies its repeat,
      and the commit server is the one exception to the rule on a program starting itself.
      The plan for the commit service has its second read
      (one round can start as written,
      ten need corrections,
      one is a stated sentence,
      one is folded into another,
      one is split),
      and a read-only round at order 158 writes its briefs.
      A brief-writing round has delivered its first file:
      two briefs for the driver mechanisms of issue 6425,
      both waiting on the two driver rounds of that issue;
      the session reads each before queueing it.
      The cargo-shadow round on issue 6903 finished and the shadow tools' merge owner,
      resumed after the restart,
      reads it.
      Neither wrapper merge lane has an owner:
      each is started when a round of its lane finishes,
      since an owner started early spent about 190,000 tokens waiting.
      The fourth run of the round on issue 6373 waits in the queue at order 161.
    - State at 2026-12-02T23:21:10-05:00.
      The wait helper of Code Mode is withdrawn:
      rule `RPW` says to end the script and act on the notification,
      and the helper's code is out of its troubleshooting page (`2db9dbf4ae`).
      `cargo-shadow` 0.1.5-alpha.34 is published and installed on this workstation,
      by a lock commit that moves its one row;
      cargo uses the same build directory before and after.
      Its release read does not meet the bar by one finding,
      a file mounted over a unit's file,
      and the owner decided that a mount placed inside a build tree is no state the bar counts
      (decision record,
      "The bar of the `cargo-shadow` cleanup does not count a mount placed inside a build tree").
      The README states the size cap's two limits.
      The cleanup's dry run on the real build folder runs as the user unit
      `cargo-shadow-lean-dry-run-of-0-1-5-alpha-34-on-the-real-build-folder-2026-12-02`,
      and the service goes on only when its list has been read against the tests the session's task holds.
      The service is to be turned on with `systemctl --user enable --no-reload` and `start`,
      never through `cargo-shadow lean service-install`,
      which reloads the user manager;
      the unit file that release writes is byte for byte the installed one.
      Both wrapper merge lanes have an owner again:
      the first lane's has the round on issue 6289,
      the check of `main` and the driver round on issue 6425,
      the second lane's has round E3 of the unmount plan.
      Three briefs a brief-writing round delivered are queued at orders 162 to 164
      (issues 6474,
      6661 and 6615).
      The round that writes the briefs of the commit service's rebuild waits at order 158.
    - Merged between 23:23 and 23:28 on 2026-12-02,
      written at 2026-12-02T23:28:52-05:00:
      the round on issue 6289 as `f92d7d1353` (the issue is closed),
      the check of `main` as `94e2bf14c2`,
      and round E3 of the unmount plan as `58558a0cfd`.
      The check of `main` measured the tree `1677a20e47`,
      which precedes round E1,
      so `main` as it stands is unchecked:
      a fresh check is owed after the mend of the three red guards merges and before the next alpha of the wrapper.
      Issue 6899 is closed by the session on that check's kept logs,
      read by test name.
      Open from round E3,
      each to be sized before anything is built:
      the README and `SPEC.md` say every stop after the deletion names the lock,
      while two stops of the act's ask
      (`TheForcedArmMadeNoEnding` and `HoldersSeeTheClone`) still print without the acts,
      a mend the round named as one line and did not build;
      and on the merged tree the new hand-over sentence also names an ended process,
      which no control covers.
      The first lane's sixteenth merge owner has the driver round on issue 6425;
      the second lane has no owner until the fourth run of the round on issue 6373 finishes.
    - State at 2026-12-03T00:41:07-05:00.
      Merged since 23:50 on 2026-12-02:
      the driver round on issue 6425 as `7007dbd183`
      (its removal is forced and loses uncommitted entries,
      by the owner's answer "Force,
      as built" in the decision record;
      the driver's README and task description say so),
      round C9 of the unmount plan as `d03aa3428c`
      (a record of a measurement and no source),
      the `cargo-shadow` round on issue 6440 as `18e1123acf`,
      and the round on issue 6426 as `9cddf35b82`.
      Each merge lane's working brief had grown past twenty thousand words,
      and a new owner read 291,000 tokens within eight minutes of its start;
      both briefs were cut to their current state by an agent,
      each with its old text in an archive beside it,
      and an owner now starts only on a finished round and never waits for one.
      The lanes are split by kind:
      the first takes wrapper rounds,
      the second everything else and the round on issue 6373,
      and the shadow tools keep an owner and a brief of their own.
      The pacing ceiling is 22 Pi rounds,
      raised from 20 on the evening's readings,
      and is to be raised again by measurement once the plugin round that waits a short window out is merged and loaded.
      That round is read and merges on its two-arm check;
      it carries one typed number that Pi owns,
      against its bar,
      and a follow-up round replaces it by a read from Pi itself.
      Open from the round on issue 6426,
      sized as one stated sentence because no run has met it and nothing is lost:
      a push with a renaming refspec is now refused with a recipe for the name it pushed to.
      Open for `mvm`,
      from the same round's rented create:
      a create on the OVH backend failed three times because the image listing's body is a list,
      the tool deleted the machine each time,
      and the third attempt worked;
      no issue is filed yet.
      The dry run of the `cargo-shadow` cleanup still runs,
      and the service stays off until its whole list is checked by script.
    - State at 2026-12-04T00:42:08-05:00.
      The whole `source_guard` module ran 271 of 271 on the final tree of the ledger round,
      merged as `6a2ecdda93`.
      No one has run it on `main` since:
      the two merges after it (`919530577a`,
      `33cf2f3438`) each ran it on a branch that still held the one red guard,
      and the session's read of their diff finds no child start added to a test file and no ledger line changed.
      The round on issue 6908 is read against a guard log on a tree that holds `33cf2f3438`,
      and the wrapper's next alpha waits for that log.
      Merged in the night of 2026-12-03 to 2026-12-04,
      besides that:
      the guardrail's block of polls as `de99949b14`,
      live in every session since 2026-12-03T23:36:30-05:00
      (an identical tool call straight after the previous one is denied;
      the troubleshooting page of the memory incident holds the replay,
      the probes and the live proof);
      the commit that Git builds in the shadow as `919530577a`
      (its control was red:
      with the private index gone where that commit starts,
      an empty tree had landed with status 0 on a detached `HEAD`;
      issue 6380 stays open,
      because the road of a checked-out branch has no control);
      a mistyped word as `33cf2f3438`
      (a word that names no command is forwarded with Git's autocorrection switched off,
      also under the wrapper's own no-enforce option;
      the owner's veto is open);
      the measurement of issue 6358 as `a1c4355742`
      (most of the commit shapes it measured cost more than the rule allows,
      and a round brings them inside it);
      the driver's guard of issue 6378 as `05ff2328b4`;
      issue 6906 as `e28dd94ce2`,
      closed;
      the holder scan as `4149611f48`,
      issue 6615 closed;
      and the watcher's alert words as `fce2e6f675`.
      The `cargo-shadow` cleanup service is on since 2026-12-03T22:17:06-05:00 by the owner's answer;
      its first pass has not been read against the dry run's list.
    - State at 2026-12-04T05:56:05-05:00.
      The owner answered the session's questions on the morning of 2026-12-04;
      each answer is in the decision record of the owner's answers,
      `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
      with the chosen option's text whole,
      under the headings that carry that date.
      Issue 6908,
      the owner's ask of 2026-12-03,
      a `git merge` that Git refused beside another session's open merge in the main checkout:
      merged as `12ec8b3ece`,
      its printed sentences corrected as `be9e099352`,
      and the issue stays open.
      Such a merge waits up to `MERGE_LOCK_CEILING`,
      then is saved on a side ref with exit 0,
      and the next git command lands it once the open merge is aborted.
      By the owner's answers a saved merge is merged again once the open merge is concluded
      (its round is queued),
      a merge typed with other options waits first and is then passed on
      (its round runs),
      and the refusal for the same paths and Git's refusal of a fast-forward stay.
      The wrapper's `0.6.1-alpha.61` is published
      (dry run 47279621299,
      release run 47279825447,
      tag `monochromatic-git-policy-cli-v0.6.1-alpha.61` at `7ef41e4e31`)
      and installed on this machine by moving its lock row alone,
      commit `942e25663f`;
      the gate after the release is queued as a round.
      The nightly toolchain update has landed nothing since 2026-12-01:
      one tool's lookup fails,
      and `mpm-shadow update` writes no lock when any lookup fails.
      Issue 6917 holds it,
      with the session's choice and the owner's veto open:
      hold the failed tool,
      move the rest,
      and give that outcome a status of its own;
      its round merged as `a93a777561`,
      `mpm-shadow` `0.2.7-alpha.34` carries it
      (published 2026-12-04,
      installed here by moving its lock row alone),
      and a held tool ends the update with status 3.
      Until the queued round for the daily update's reading of that status merges,
      the nightly run reads status 3 as a failed step and still lands nothing.
      The commit service rebuild of issue 6386:
      merged are `9594600752`,
      the process note as `d6c43b2950`,
      a newer release kept as `3e3b80e4af`,
      and the first commit that starts its service with no service manager as `1e5bf31a0a`;
      the rounds that waited for that last merge are queued,
      and the session's task on the rebuild holds each round's waits.
      The round tools of issue 6893:
      merged are the start gate that counts running rounds against a ceiling as `1696dfa3ea`
      and the next free machine prefix as `1f6d073492`;
      the brief that waited for the prefix is queued.
      The driver's round on issue 6425 merged as `fb10e5fa23`.
      Nobody has run the whole `source_guard` module or the layout lint on `main` since `6a2ecdda93`:
      every wrapper merge after it ran them on its own branch,
      and several landed on trees nobody built.
      A round ran them on `main`'s tip on 2026-12-04:
      no guard is red,
      and the layout lint's findings are those that already stood at `6a2ecdda93`
      (the folder links that the crate split untangles,
      files over the line limit,
      and a lint library that does not build against the pinned nightly,
      issue 6766);
      no wrapper merge since brought one.
      So the wrapper's next alpha asks for the guards green on the release's tip
      and no layout finding beyond those.
      The gate after `0.6.1-alpha.61` ended red and incomplete:
      a signal ended its suite after a test of the forced removal's stop stage failed,
      and a test of a commit's shadow tree failed only in the gate's container;
      `package/git-policy/cli/doc/the-gate-after-the-release-of-0.6.1-alpha.61-2026-12-04.md` holds the run,
      a round is queued on each of the two,
      and the next alpha also waits for a gate that runs to its last test.
      Issue 6358,
      the cost of a commit of thousands of files:
      a round's four mends merged as `4530203451`,
      and three of the four shapes are still outside the rule.
      One item is large in all three,
      the pass that reads every candidate's bytes before the commit lands;
      its round is queued.
      By the page's own figures no single item brings the shape with a correction pass inside,
      so whether that shape gets more mends or the rule changes for it goes to the owner after that round.
      Issue 574,
      the name policy:
      the owner pointed at the lint rule `no-low-information-symbol-description`,
      and chose its classifier without the repetition test,
      with no word list;
      the build round runs,
      and it reports which names that programs make the policy would refuse before it merges.
      Issue 6321:
      a short list of programs whose hidden processes do not keep a landed worktree,
      beginning with the screen locker;
      the build round runs.
      Hooks of this repository's Claude Code plugins:
      a hook that makes no progress is ended,
      by the watcher of `package/claude-cpu-cap/daemon`;
      the first round makes the watcher's test for a hook run exact and measures real hook runs,
      it ends nothing,
      and the window and the number of bytes go to the owner with its figures;
      a second round then builds the ending.
      Pi moved to 1.8.0 in the daily update of 2026-12-04,
      and the type checks of several packages fail on it
      (issues 6909 to 6916);
      the round that mends them was ended by a provider's answer and is started again.
      That answer,
      `The model did not begin responding in time. Please retry.`,
      ended two runs within a second of each other;
      `doc/troubleshooting/pi-virtual-writer-a-members-completion-failure-ended-five-rounds.md` holds it,
      and a plugin round is queued so that it ends no run.
      Of the open issues a merge was said to have met,
      a line-by-line check found two met,
      6298 and 6438,
      both closed;
      the others stay open with a comment each.
      Both merge lanes have an owner,
      and the shadow tools have theirs.
      The owner's instruction for this session,
      of 2026-12-04:
      "From here on this session:
      Determine magic numbers yourself,
      and prefer none."
      So no value goes to the owner as a question:
      the session determines it from a measurement or from the program that owns the limit,
      and a design with no typed number comes first;
      the decision record's newest section says which pending questions that withdraws.
      The writer pool cut two runs on 2026-12-04,
      at 08:16:40 and at 08:40:41,
      each naming every member as held for hours,
      while the other rounds received about a hundred model answers in every five minutes through the same pool;
      a plugin round on that is queued first,
      and both cut rounds start again when fewer than 22 rounds run.
      The pace ceiling for Pi rounds is 22.
      It stood at 26 from 2026-12-04T07:14:38-05:00 to 2026-12-04T08:31:09-05:00,
      raised on a morning's readings with no cut at 21 to 22 rounds.
      A watch of one hour saw no cut;
      two minutes after it ended,
      at 08:16:40,
      the pool cut one run with 25 to 26 rounds running
      (every member held,
      the window that ended first 2.4 hours away).
      By the kept summaries,
      of 111 runs that ended at a ceiling of 22 since 2026-12-02T23:38-05:00 none ended on a pool cut,
      and of 4 that ended at 26 one did,
      so the ceiling went back.
      Why that run met every member held while the other rounds went on is not established;
      the cut round waits for room under the ceiling,
      because the resume loop's pace helper holds the same 22.
      The loop that starts ended rounds again starts only rounds a provider's answer ended:
      its helper for a round whose branch conflicts with `main` was deleted by the scratch sweep,
      the loop logged nothing about it,
      and a placeholder stands in its place since 2026-12-04.
      Such a round is started again by the session by hand when a merge lane holds it,
      until the driver package has a command for it with a stated rule for which rounds it may start.
      Queued rounds are started by the driver package's own unit,
      `start-held-batches-at-the-writers-pace.service`,
      which has no runtime bound.
      The loop that starts ended rounds again was renewed under its own name at 04:26 on 2026-12-07,
      ends by its three-day bound,
      and the session's task on it holds the command.
      The `cargo-shadow` cleanup's first pass is still not read against the dry run's list.
    - Owed next,
      in this order:
      act on each merge owner's report and queue what a merge makes ready;
      when the two rounds on issue 6908 have merged,
      release the wrapper's next alpha,
      install it by moving its lock row alone,
      and close the issue with the evidence;
      when the watcher's round has merged,
      have its drafted question read by a gate reader and put the two values to the owner;
      when the daily update's round on a held tool's status has merged,
      read the first real night after it;
      read the first pass of the `cargo-shadow` cleanup;
      brief one small `mvm` round for the sentence `run_in_vm` owes when its machine is gone;
      draft the questions still owed
      (where the wrapper's gate runs,
      the parked proposals,
      the turn-on of the cost-dismissal hook);
      and have the release of `0.6.1-alpha.61` read once the lanes' backlog is down.
    The gate's verdict,
    recorded at 2026-12-02T09:33:39-05:00:
    green.
    One whole gate of `c35cd2adce` ran on a machine its own call made,
    from 2026-12-02T08:58:02-05:00 to 2026-12-02T09:31:36-05:00,
    and ended with exit 0:
    `PID NAMESPACE CONTROLS RAN: 4 of 4`;
    the stages for those controls,
    the base image,
    the compile,
    the suite and Clippy each status 0;
    the suite's summary `13550 tests run: 13550 passed (7 slow), 65 skipped`;
    and the three checks beside it,
    oxlint,
    the type check and the unit tests,
    each exit 0.
    Between that tree and the release's tag the crate's Rust and build inputs differ in the version line alone,
    so the verdict stands for the released source.
    The machine is destroyed and the gate's worktree is removed;
    the logs are under `~/temp/agent/whole-gate-of-main-for-the-wrappers-alpha-60-second-gate-2026-12-02/keep/`.
    That call still carried the two workarounds,
    `MVM_BACKEND` and `MVM_OVH_REGIONS`,
    so the next gate call is the first to run without them.
    One line of it is filed as issue 6898:
    the lint's logger is refused its file under `node_modules/.monochromatic` on the rented machine,
    and the lint exits 0.
    The session still runs wrapper `0.6.1-alpha.57`,
    the release `toolchain.lock.json` names.
    The next free order is 165;
    the next free prefix is whatever the brief helper's `fresh()` hands out,
    which now skips every label the tree holds.
    A defect that stalled every rented call of the wrapper's tasks was mended on `main` on 2026-12-02
    (issue 6890,
    commits `e984765fbb` and `f2e05db225`):
    `mvm exec` quotes each of several words since `b3116f58f8`,
    and the log follower's page ask and the read of the memory samples were handed as several words.
    One real `native:rented:check` from `f2e05db225` exited 0.
    The rounds running then (prefixes `um`,
    `uk`,
    `uo` and `up`) have a note to merge `origin/main` before their next rented call.
    The record is `doc/troubleshooting/a-rented-machines-log-page-is-never-read-once-mvm-hands-its-words-as-words.md`.
    The round on issue 6881 merged as `0eb0480c5c` and the session closed its issue.
    The round on issue 6873 merged as `fb47d0d01b` and left `main` red for `cargo-shadow`:
    four of its tests trip the round's own new guard at `src/shadow_identity/start_name_directory.rs:393`.
    The round is resumed with a note to state a folder in those four tests,
    as the batch `one-round-resumed-with-a-note-issue-6873-four-cargo-shadow-tests-trip-the-new-guard`.
    The round's second run mended the four tests and merged as `f755293c33`,
    and the whole suite of `cargo-shadow` passed on the merged tree.
    `cargo-shadow` 0.1.5-alpha.32 was released at 2026-12-02T03:50-05:00
    (written at 2026-12-02T03:52:20-05:00),
    tag `monochromatic-cargo-shadow-v0.1.5-alpha.32` at `dbb4d3d9c6`.
    Both archives' checksums hold,
    and neither binary holds a test-only guard sentence while each holds the control sentence once.
    Its release read came back at 2026-12-02T04:17:46-05:00 and does not meet the bar
    (written at 2026-12-02T04:28:31-05:00):
    no High,
    one Medium and three Low,
    kept for now at `~/temp/agent/second-pass-of-cargo-shadow-0.1.5-alpha.32-2026-12-02/keep/review.md`.
    Two findings each need one fault,
    so the cleanup timer stays off.
    The Medium is issue 6891:
    the removal walk enters a mount of the same file system below a claimed tree.
    Its round started at 2026-12-02T04:25:53-05:00 with the machine prefix `ur`,
    and its first commit keeps the read in the crate's `doc/` folder.
    The other is issue 6892:
    an idle tree is removed when its workspace is below an automount point whose daemon is gone.
    Its round is queued at order 68 with the prefix `us`.
    Both touch one README sentence,
    and whichever merges second brings it in line.
    When both have merged,
    the next release is 0.1.5-alpha.33 by the same recipe,
    with one more read that counts faults.
    Issue 6872 is closed as a stated limit with one README sentence (`d2207a3866`),
    and Codex later reproduced the misleading warning during the [Ubuntu checks][scope-deadline-evidence].
    The fix in `102bb50bcd` passed the refusal tests at 2026-12-13T07:15:07+00:00.

    [scope-deadline-evidence]: ../../package/cargo-shadow/cli/doc/what-dash-and-the-user-manager-did-with-the-same-stale-lockfile-2026-12-13.md

    The format round on issue 6877 started at 2026-12-02T02:21:09-05:00,
    released by its hold when the round on issue 6873 merged.
    It is not held behind the mend,
    and a collision is settled by resuming whichever of the two merges second.
    GitHub's own hosts did not answer from this machine from about 02:13 to 02:21:59;
    `doc/troubleshooting/github-hosts-do-not-answer-for-nine-minutes-while-other-sites-do.md` has the measurements.
    The dialog of 2026-12-02T03:25:42-05:00 settled the round on issue 6884 as well:
    it stays stopped.
    The journal of a forced removal needed no question:
    the owner's choice of 2026-11-22 stands and round E2 of the same plan builds it.
    The owner's network was down that night
    (written at 2026-12-02T03:35:58-05:00):
    the rounds' model requests failed from about 03:00 to 03:18:18,
    two rounds had ended on provider errors at 02:33 and were resumed by the resume loop at 02:56,
    and nothing was lost.
    The owner's VPN was down from 01:38:02 to 03:40:54
    (corrected at 2026-12-02T04:53:10-05:00:
    this line said a reconnect on the owner's word did not bring it up,
    from a reading taken in the reconnect's first minute;
    the client connected thirteen minutes after that reconnect and has stayed connected);
    `doc/troubleshooting/ivpn-3-15-waits-for-a-handshake-when-its-v2ray-server-answers-nothing.md` has the measurements.
    The session's traffic and the rounds' do not use the tunnel.
    The format round on issue 6877 had its own checker script loop for 48 minutes on one core;
    the session left a note in its inbox and ended that one process.
    The next free order of the held batches is 66 and the next free machine prefix is `up`.
    The owner set a size budget for the wrapper at 2026-12-02T00:33:54-05:00
    (written at 2026-12-02T00:35:06-05:00):
    about 500,000 lines of Rust code at most,
    test files exempt,
    with the words "cut and clean as you go".
    Measured with `tokei` that hour:
    334,569 lines of code outside test files and 579,883 in them.
    The package's guide holds the budget and the command;
    every brief for the wrapper from now on asks a round to say how many lines it adds and removes outside test files.
    The owner added at 2026-12-02T00:35:49-05:00 that this cutting follows the rules on sizing a remedy to its state
    (written at 2026-12-02T00:36:44-05:00):
    when work touches an area,
    code built there for a state nobody has met that loses nothing is cut with the tests that hold only it,
    and one stated sentence takes its place;
    the package's guide says so in its last section,
    and every wrapper brief points at that section.
    The gate's four-controls page came back from its gate read "not ready",
    with one way recommended that is measured and widens nothing:
    the four run on the rented machine itself,
    outside the containers,
    as a named step of the gate.
    The session takes that way with the owner's veto open and briefed one round for it,
    prefix `uo`,
    queued at order 59;
    the page gets no further correction.
    The review is in scratch at
    `~/temp/agent/gate-read-of-the-page-on-the-four-controls-the-gates-container-refuses-2026-12-02/keep/review.md`
    and that round keeps it beside the page.
  - The public OpenSnitch reproduction has its seventeenth commit,
    `1449a10` of 2026-12-01T16:56:17-05:00
    (state written at 2026-12-01T16:49:49-05:00).
    Issue 6841 is closed:
    the stops in the workflow's setup came from the setup's own check,
    a table's listing piped into a search that stops at its first match under `pipefail`,
    and not from the daemon.
    The folder's other scripts were read for the same shape:
    no pipeline that a verdict or a wait rests on has it,
    and one print in a failure path that had it is mended.
    The folder's README on `main` says how that was shown on hosted runners and counts thirty runs
    (`doc/troubleshooting/opensnitch-forked-child-judged-as-its-parent-reproduction/README.md`,
    its passage on what was run on GitHub).
    The fault now reproduces on three upstream lines,
    `master` at `a1353848` among them for the first time.
    A round brings the troubleshooting record and its draft up to those runs;
    it files nothing.
    Still owed before the filing question goes to the owner,
    in this order:
    the mended patches of the round that removed an entry at a program's last thread are carried into the public repository and run once per line,
    as a hosted series of their own;
    the record's four links are pinned again and each is confirmed in a browser;
    the owner is asked before a mended kernel program is installed on this workstation;
    then a second Sonnet gate read of the draft.
    The setup script still asks the piped form beside the other,
    so every run's log shows how often that form would have misread.
  - The session owes,
    beside the above:
    a second gate read of the clock-flag proposal once its correction round has merged
    (the first read said not ready with 21 corrections,
    and its review is kept beside the page by that round);
    a second gate read of the page on the removal's carrier and a third of the clock-flag proposal,
    each when its correction round has merged;
    the acceptance of the rounds on issues 6856 and 6861 when their merge owners hold them;
    the questions the sorting read made ready,
    put to the owner through the question tool once the correction round on the questions file has merged
    (the read returned at 22:09:16 on 2026-12-01:
    8 sections can be asked as worded,
    8 need correcting first,
    3 are not the owner's and 1 was overtaken;
    its review is `~/temp/agent/sorting-read-of-the-twenty-question-sections-recorded-2026-12-01T165612/keep/review.md`,
    scratch until that round commits it under `doc/handover/questions-for-the-owner-evidence/`);
    and two untracked files in the checkout's root that are not the session's
    (`final-message-ledger.md` and `triage-run-15.out`,
    both last changed at 13:09:09 on 2026-12-01),
    left where they are.
- **Two mends of the resume loop's script were made between its passes on 2026-12-01**
  (`resume-every-round-a-provider-error-ended-four-kinds.py` in the briefs-script folder).
  A round whose branch is merged with nothing since is skipped:
  the loop had started round B2 of the unmount build again as a fourth run after its merge as `4a1a930181`,
  because its third run had ended on a pool cut and nothing looked at the merge.
  That run was told by a note in its inbox to end without a commit.
  And the bound that leaves a round for a person after four ends no longer counts an end that was a pool cut:
  a pool cut says nothing about the round,
  and the pacing bounds those.
  At 12:35 two rounds stood at their fourth run and five at their third on pool cuts alone.
  Held behind the unit that starts batches at the writer's pace since then,
  beside what the entry on that unit lists:
  the round on issue 6848
  (three end-to-end guest drivers still read a machine listing that failed as no machine),
  and a proposal round on whether a `cargo-shadow` pass reads the kernel's synchronized-clock flag.
  Round C1 of the unmount build merged as `0e73bfa63b`,
  so its first wave is all merged;
  round C2 is briefed and a holding unit puts it into the held folder once round B4 and the round on issue 6821 have merged.
  For issue 6842 the session measured this workstation's mount table:
  46 readings over a quarter of an hour with 33 rounds working showed 40 mount points,
  none lost and none new,
  so a file system unmounted during a pass is a fault state here and not what rounds do.
- **Rounds that are ready no longer start by hand** since 2026-12-01T12:28:30-05:00.
  The unit `start-held-batches-at-the-writers-pace-several-a-pass-2026-12-01`
  (started 2026-12-01T16:00:58-05:00;
  it replaced the first unit,
  which started one batch a pass and kept ready work waiting half an hour while seven rounds ran)
  starts up to four held batches a pass while fewer than 25 rounds run,
  and one otherwise,
  in a written order,
  when the pool cut no run in the last fifteen minutes,
  the resume loop's last pass left no cut round waiting,
  and that loop is active
  (`whether-a-held-batch-may-start-this-pass.py` in the briefs-script folder is the test).
  A batch is held by a file in `~/temp/agent/held-batches-started-at-the-writers-pace-2026-12-01/waiting/`,
  named by its order and its batch,
  written under a dotted name and renamed;
  a started batch's file moves to `started/`.
  The session renewed the unit under its own name at 16:54 on 2026-12-01 with a bound of three days,
  and the resume loop with it:
  the unit's test names that loop's unit and reads that loop's log by a fixed path,
  so a successor under another name would leave every held batch waiting with nothing said.
  The pool's cuts fell once the resume loop paced itself:
  11 in the fifteen minutes before 12:05,
  then 10,
  3,
  2,
  and none before 12:26.
  The 25 is the session's:
  with one provider answering,
  about 33 rounds ran on 2026-12-01 without a run ended for want of room,
  and the difference is left to rounds the resume loop starts again.
  A round that must follow another's merge gets a holding unit that puts its batch into the folder at that merge
  (`hold-...-until-...-has-merged-2026-12-01`,
  each with its script in the briefs-script folder).
- **The second-pass read of `cargo-shadow` `0.1.5-alpha.30` says the cleanup timer's bar is not met**,
  and the timer stays off.
  The read is in the crate's docs
  (`package/cargo-shadow/cli/doc/second-pass-read-of-0.1.5-alpha.30-of-2026-12-01.md`),
  and the reads page beside it has a section on it.
  Two removals it rates High are older than the release:
  the mount table is read once in a pass that may last five hours (issue 6842),
  and a bind mount of a path written another way is not matched with the record of mount points (issue 6843).
  One Medium:
  a record cut short inside its last line still parses (issue 6844).
  Four Lows are issue 6845,
  the words the code does not do are issue 6846,
  and two things no read has checked are issue 6847.
  The route is the project's own:
  the bar's section of the decision record sends every finding to a fix round and a new alpha.
  One choice is open and no round may settle it:
  what a pass does with a record an older release wrote that carries no mark of being whole.
  The round on issue 6844 lays it out and is merged only on the session's word;
  the shadow merge owner knows.
  The kernel-flag measurement round merged as `a54706f8e8`:
  the kernel's flag read unsynchronized in every stepped-clock state it built,
  and also for the first seconds of every boot and for good on a machine with no time service.
  Whether a pass reads that flag is the session's to propose,
  with a gate read before anything is built,
  because it would change what a pass withholds in the three clock states the owner accepted as limits.
- **The public OpenSnitch reproduction has its thirteenth commit**,
  `b4d3a53`,
  made at 2026-12-01T12:11:52-05:00 with `[skip ci]` and confirmed on its remote,
  after the same read,
  scan and comparison of trees as the twelfth
  (`72d74e503f` on `main` first).
  It records the five runs started by hand after the twelfth.
  Run 18,
  `v1.7.2`:
  the `stock` job misjudged two of ten tries and failed on the asserting step,
  the `patched` job none.
  Run 19,
  `master` at `a1353848`:
  no misjudged try in either job.
  Runs 20,
  21 and 22,
  `v1.8.0`:
  in each,
  one job stopped in the setup step because the daemon had no rule that queues a connection after its second start,
  and the other job made its ten tries and misjudged none.
  So the setup script as changed by `12fa8ff5ba` stops on `v1.8.0` in three of six jobs.
  The earlier counts stand:
  the session counted,
  in every kept log,
  the tries and the daemon's verdict lines of each job,
  and each of the 33 jobs of runs 2 to 17 that made a try printed a verdict for it.
  Issue 6841 holds the setup stop,
  and its round's brief is written and not started
  (`one-round-issue-6841-the-public-opensnitch-reproductions-setup-finds-its-queue-rule.py`).
  Until it merges and is published,
  a push to the public repository without `[skip ci]` can go red in the setup of either job.
  Still owed there:
  re-pin the record's four links to the public head with each confirmed in `agent-browser`,
  and one more publish each for the mended setup and for the mended patches.
- **The resume loop paces itself since 12:05:43 on 2026-12-01**,
  under a new unit,
  `resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes-2026-12-01`,
  which ended twelve hours after its start until the session renewed it under the same name at 16:54 on 2026-12-01;
  it now ends three days after that.
  The old unit was stopped between two passes and is not to be started again.
  The reason is measured:
  the pool cut 11 runs in the fifteen minutes before,
  the old loop put every cut round straight back into the full pool,
  and a round that ends four times is left for a person.
  Before a pass starts cut rounds again,
  the new loop counts the runs the pool cut in the last fifteen minutes
  (`how-many-cut-rounds-to-resume-this-pass.py` in the briefs-script folder):
  three or more,
  it starts none;
  one or two,
  one round;
  none,
  two rounds;
  the round that waited longest goes first.
  The flex pool's own limit,
  read from its refusal,
  is 22 requests in flight at once.
  Both merge owners know the new unit's name and that a cut round may now wait several passes.
  The background wait that fires at 19:10 was written for the old unit's bound:
  when it fires,
  read the new unit instead.
  Also in this stretch:
  issue 6838 (a build on a rented machine can skip a changed source,
  measured by round B2) has a round running since 12:00:30,
  and both merge owners found no merged round whose last log ended on such a stale green;
  issues 6839 and 6840 hold the two defects the gate round on a rented machine left open,
  with briefs written (`two-rounds-issues-6839-and-6840-what-the-gate-on-a-rented-machine-left-open.py`) and not started;
  the round on issue 6821 started at 11:58:43 by its unit,
  after round B2 merged.
- **The writer ran on one member from about 11:30 on 2026-12-01**,
  which is why rounds were cut so often after that.
  At the cut of 11:52:00 the pool's own error named its four members:
  the Qwen plan's and `opencode-go`'s each held by the provider's answer for longer than a day,
  Synthetic's for less than an hour more,
  and Neuralwatt's flex member the only one answering,
  refusing for the moment on its count of requests at once.
  So about thirty rounds shared the flex pool's slots.
  Round B2 of the unmount build was cut three times (11:30:48,
  11:34:23 and 11:48:04),
  the last two after 2 and 18 turns,
  with its work pushed;
  the wrapper merge owner read its branch and its report whole and merged it as `4a1a930181` at 11:55:56,
  and the units that wait on that merge line start their rounds by themselves.
  A background wait in the session reads the writer again at 12:20:
  the count of runs cut in the fifteen minutes before,
  and which members were still held.
  Whether to add writer capacity is not asked yet;
  it is asked if that count stays high once Synthetic's member answers again.
- **The public OpenSnitch reproduction has its twelfth commit**,
  `76a7acf`,
  made at 2026-12-01T11:56:04-05:00 with `[skip ci]` and confirmed on its remote:
  the workflow takes an upstream line by hand (`v1.7.2`,
  `v1.8.0`,
  `master-a1353848`),
  and the folder holds a second patch for `master`.
  Before it,
  the session read the whole difference (kept as `the-whole-difference-before-the-publish.diff`),
  corrected two counts in the folder on `main` first (`44c6d54b08`:
  each patch adds 20 lines,
  not 19;
  the four counted arms ran on four machines,
  not three),
  scanned every file with a script that also finds six planted lines,
  and compared the two trees blob for blob (16 of 16).
  The script and its outputs are in `~/temp/agent/opensnitch-public-publish-of-two-more-lines-2026-12-01/`.
  Three runs were started by hand at 11:56:25:
  `46697224773` for `v1.7.2`,
  `46697230101` for `master-a1353848`,
  and `46697234886` for `v1.8.0`,
  whose setup script changed.
  The unit `follow-the-three-runs-of-the-public-opensnitch-workflow-2026-12-01` keeps each run's jobs and log in that folder's `keep/`.
  Owed after they end:
  read them,
  add their links and counts to the README and their lines to the kept log lines on `main`,
  publish again with `[skip ci]`,
  re-pin the record's four links to the public head with each confirmed in `agent-browser`,
  and only then stop the staging copy's commit service.
  Both patches still carry the thread-exit defect that a running round mends.
- **What was done from 11:25 to 11:50 on 2026-12-01 with what that hour left**.
  Round C3 of the unmount build was started (every round of its batch running at 11:30:01),
  with a note that README and SPEC are round D2's.
  The gate reader weighed its four other verdicts again after the owner's answer:
  three stand,
  and for issue 6821 it asked for a question,
  recommending a stop.
  The session took the question's other way,
  going on and naming the process in the report,
  with the veto open
  (decision record,
  the heading on four Low findings of the forced removal;
  the reader's whole text is now a page of the package's docs,
  commits `98f7d5e890` and `8dfd4134b0`).
  Rounds on issues 6820,
  6824 and 6825 were started (11:49:41).
  Three units wait on merges:
  one starts round B4 when round B2 and the round on issue 6820 have merged;
  one starts the round on issue 6821 when round B2 has merged;
  one starts the round on issue 6816 when the round on issue 6820 and round B4 have merged.
  Their scripts are in `~/temp/agent/briefs-script-of-2026-11-29/` under names that begin `start-round-b4-`,
  `start-the-round-on-issue-6821-` and `start-the-round-on-issue-6816-`,
  and each unit ended twelve hours after its start;
  the session renewed every unit still waiting at 16:54 on 2026-12-01,
  each under its own name with a bound of three days.
  The two controls that failed in round B6's whole-folder run have issues 6835 and 6836 with a round each,
  and the XFS point has issue 6837 with a measuring round (all three running at 11:44:06).
  `cargo-shadow` `0.1.5-alpha.30` was dispatched after a green dry run and is published
  (release wait ended 11:41:58;
  logs in `~/temp/agent/cargo-shadow-release-of-0.1.5-alpha.30-2026-12-01/keep/`),
  and a Claude Sonnet reader is on its second-pass read
  (`~/temp/agent/second-pass-of-cargo-shadow-0.1.5-alpha.30-2026-12-01/keep/review.md` when it ends).
  Still owed for that release:
  the nightly update installs it,
  then the dry run of `lean run` on the real build folder in a unit of its own,
  then the read's findings go to rounds.
  The brief of the round on issue 6833 gained `dash` as a shell it measures and builds nothing for.
  The clock page's two stale wordings are mended (`98aa49c07a`);
  three line-break findings stand on that page from before.
  Not started:
  the round merged as `12fa8ff5ba` made the public OpenSnitch reproduction runnable on two more upstream lines,
  and publishing that folder and starting its two workflow runs is the session's,
  by the rules recorded for that repository;
  the three end-to-end guest drivers that ask the machine listing another way;
  the layout of the four shadow crates.
  The writer was held often in this stretch:
  runs cut by it in a fifteen-minute window were counted at five,
  twice,
  with about thirty rounds running,
  and one run ended on the flex pool's own limit of requests at once.
- **What the hour from 10:20 to 11:25 on 2026-12-01 left to do**,
  while a dialog with the owner stood and both merge owners went on merging.
  The owner answered at the end of it:
  no unfinished read of the holder scan stops a two-force removal
  (decision record,
  its heading on one answer of 2026-12-01 about the holder scan;
  commit `abf616483e`).
  A round on issue 6820 builds that:
  the check `the_scan_fell_short` no longer stops the act at either placement,
  the report keeps its count of unfinished reads,
  and SPEC and README say so.
  Round B4 of the unmount build changes the sentence that refusal printed,
  so B4's brief carries the answer and issue 6820's round follows B4.
  The same gate read gave four more verdicts with no question
  (`~/temp/agent/gate-read-of-five-removal-low-findings-that-would-change-what-the-removal-refuses-2026-12-01/keep/review.md`,
  scratch;
  the session has read its head,
  its verdicts,
  its section on 6820 and its order of rounds,
  and has still to read its sections on the other four before briefing them):
  6816 and 6825 are defects with one mend each,
  6821 and 6824 are decided by records.
  Their order:
  6816 after B4 and before C4,
  6825 before C4,
  6821 after B2 and before C2 and E1,
  6824 whenever.
  Merged in that hour for the unmount build:
  B3 (`5d21619171`),
  B5 (`d9655a2d51`) and B6 (`d74f1af149`).
  So C3 waits for nothing and its brief is the next to write,
  B4 waits for B2,
  and B2 and C1 still run.
  Merged for the wrapper beside it:
  the five controls of the executables' target (`023d805db5`),
  the freed-name round (`ac490be730`,
  which stopped a removal from silently deleting a person's file standing at the name Git freed),
  and issue 6829 (`c70b7b4b59`).
  Four questions for the owner came with them and are saved whole,
  three from the freed-name round and one on XFS,
  in `~/temp/agent/merge-owner-digest-2026-11-29/stretch-ten/questions/` (scratch):
  search the decisions for each and send them to a Sonnet reader.
  B6's round saw a control fail in a whole-folder run and pass alone,
  `two_forces_hand_a_holder_of_the_removal_s_own_unit_to_the_child`;
  its failing output is kept under the same `stretch-ten` folder in `evidence/`,
  and it wants an issue and a round.
  Merged for the shadow tools:
  `cargo-shadow`'s mount record keeps every line again (`d6fa4a3339`),
  so its next alpha and that alpha's Sonnet read are due;
  the unreadable clock record (`adb1ed3b7f`),
  whose new page has a heading written before the owner's answer and a time broken over four lines;
  the format task in four crates (`d103c8217f`),
  whose check counts 297 files to lay out;
  issues 6802,
  6804 and 6826 closed by their merges;
  `ncdu` uncapped (`135fe9db3d`);
  `mpm-shadow`'s quoting of printed paths (`32cd9e2520`),
  which found that `dash` does not read the form issue 6833 is about either,
  so that issue's brief gains `dash` before its unit starts it;
  and the two `mpm-shadow` rounds of the 09:05 batch (`cc19601bc4`,
  `25e04c1ab0`),
  the first of which lets the unit start the round on `update <tool id>@<version>`.
- **Every member of the writer was held at once twice so far today**.
  Two rounds ended at 09:55 and 09:56 with "There is no eligible writer-pool member",
  and the resume loop started both again.
  Two of the writer's four members are held for longer than a round lasts,
  so the rounds share the other two,
  whose holds last about a minute.
  About 44 rounds ran then.
  Measured from 09:50,
  with 43 to 46 rounds running:
  4 such endings in 15 minutes,
  each started again 135 to 291 seconds later,
  which is about one part in fifty of the rounds' running time;
  from 09:00 to 09:50,
  with 28 to 34 rounds,
  there was none.
  So no round is held back for it.
  The session's pick,
  open to the owner's veto in `doc/handover/questions-for-the-owner.md`:
  add no provider and let the loop start again what ends.
  Measure again after each large batch,
  and hand out fewer only when a round ends this way again within minutes of its own restart,
  which would show it makes no progress.
  A second count at 10:07:44:
  six such endings in eighteen minutes with 44 to 46 rounds running,
  every one started again by the loop,
  about one part in forty of the running time.
  One round was cut twice,
  the second time after seventeen turns and about five minutes after its restart,
  which is the sign named here.
  So the next batch goes out a few rounds at a time,
  after a fresh count of such endings in the fifteen minutes before it;
  the rounds that run stay,
  and the rounds that units start at a merge still start.
  No round changes the plugin for it now.
  Its README states the design,
  "One request waits once",
  with a wait whose length is Pi's own cap and no number of the package;
  a second wait would be a change of that design,
  and at one part in fifty of the running time the loop covers what it would buy.
  Brief it only if the measured share grows.
- **Three more merges of the hour and what each left**.
  The shared fake Pi host merged as `c02c86ca6f` with a lock change;
  the session ran `mise run prepare:pnpm:install` after it,
  and the new package is linked in the main checkout.
  `pnpm-shadow` issue 6754 merged as `2b4d61d0c1`;
  its round left two choices of wording in the shadow merge owner's digest
  (whether every failing line names the shadow's own program,
  and whether the closing line accounts for a `PATH` folder that holds no `pnpm`),
  which the session settles with the gate read of the shared lookup.
  The Android install measurement merged as `118ef396f7`:
  a fresh install converged,
  so the rule merged as `cc957b238e` is not shown wrong.
  It found that `mpm-shadow install <tool>` converges every row of the lock,
  against a README sentence that says it installs the tool:
  issue 6834,
  whose round finds what decides it and corrects the words.
- **The gate read of `cargo-shadow`'s new rule for its record of mount points has returned**,
  and the session read it whole:
  the drop and the stamped line shape are taken back,
  recorded in the decision record under its heading on the mount record's seven-day drop,
  and the round that withdraws them was handed to the starter at 2026-12-01T09:52:13-05:00.
  What this bullet says from here on was written while the read ran.
  It began at about 09:20.
  Merge `2aa4235aff` mended what matching a path against that record costs,
  and also made a pass drop a line whose folder is gone and which no pass saw mounted for seven days,
  so trees below such a mount point are then removed at the seven-day bar.
  A Sonnet reader judges that against the owner's bar for the cleanup service,
  the figure's grounds,
  and what an older release does with the record's new line shape;
  its review is scratch
  (`~/temp/agent/gate-read-of-cargo-shadows-mount-record-drop-rule-2026-12-01/keep/review.md`).
  No `cargo-shadow` release is made before it has returned and been read whole.
  The bar itself stands as the owner amended it at 09:11:48,
  and what it still needs is a release with the running mends,
  that release installed,
  a dry run listing neither named tree,
  and a read naming no wrong removal outside the four accepted states.
- **The daily update of 2026-12-01** landed the pnpm lock and not Cargo's:
  its commit `d5b529111a` quotes cargo refusing `sha2`,
  whose `0.11.2` is yanked and whose `0.11.3` it calls unavailable.
  GitHub's alert 86 on the pnpm lock is open and critical:
  `cross-spawn` from `7.0.0` up to `7.1.0`,
  a command injection on Windows when a batch file is spawned.
- **The nightly scratch clean runs**.
  Its first working run,
  what it could not remove and what was done about that are in `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
  under its heading on the first run on the real tree.
  Every script this handover names under `~/temp/agent` now lives a day after its last change,
  the resume loop's and the starter's among them:
  what must last is rewritten into the repository or made again.
  Owed:
  read in the journal that the run of 2026-12-02 ends with status 0;
  read the audit log after the next package transaction,
  for the proof the same page's batch of 2026-12-01T07:26:21-05:00 lacks;
  and note the rule's current file in the two decision records that quote the old one.
- **`search-shadow` did not compile on `main` from 20:31:42 to 20:32:50 on 2026-11-30**:
  one merge gave a function of the shared folder a second argument,
  and another merge of the same evening had added a caller with one,
  so each branch built alone and `main` did not.
  `624d68ab71` passes the tool's name at that caller and `661422cecc` writes one match in a new test as clippy asks;
  after them the package's test task passed 234 of 234 and its clippy task exits 0.
  A dry merge that exits 0 does not show the merged tree builds:
  the shadow tools' merge owner now names a round that changes a shared signature before merging it.
- **Small and open**:
  issue 6790 (the wrapper refuses a build tool's forced checkout in its own fresh clone);
  the freeze record `doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`
  holds a partition identifier of the old drive,
  which the session's own rule keeps out of records;
  whether the hardware watcher compares its first counters after a restart with the last ones it wrote;
  `systemctl` says the firewall daemon's unit file changed on disk,
  and no reload was run;
  a package's own `node_modules` lacks a dependency the root manifest also declares,
  which is the workspace's `dedupeDirectDeps` and no failed install
  (issue 6801 was filed on that misreading and closed,
  and a comment beside the setting says so).
- **Root's holder read runs at every removal** (`feat/git-policy-cli-root-holder-scan-at-every-removal`,
  issue 6793,
  unapproved and non-final;
  the owner answered on 2026-12-07 that root scans at every removal,
  `doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md`).
  The unmount turn asks the read with the request's own nonce and whether the
  clone's force property names it,
  files the scan under that nonce at both counts,
  and an ordinary removal that met a holder stops before its first mount call
  with the new receipt step `holder-held`,
  whose sentence names every namespace,
  mount point,
  mount and task the scan saw,
  says nothing was changed,
  and names the two ways forward.
  The forced path keeps its refusals and its order;
  the page is now `package/git-policy/cli/doc/the-order-an-unmount-turn-reads-every-holder-namespace-before-its-first-mount-call-2026-12-07T14-01-08-05-00.md`.
  The [live guest check][snapshot-loss] exercised an ordinary refusal across accounts.
  The published `0.6.1-alpha.77` only pointed at the file.
  The candidate prints the matching root scan in the `holder-held` refusal.
  Verify the task and the mount in the guest.
  To compare namespaces,
  `proving_a_zfs_clone_may_be_removed/uses/` gained a link to the kernel folder
  for that comparison,
  one-way (the kernel folder's release code uses nothing there);
  and the round's own added lines carry the same
  `markdown/semantic-line-breaks-at-no-boundary` warns the merge of `2d53522769`
  named,
  with no linter error on any touched file.
- **A `mise run //package/git-policy/cli:test:unit` left a stand-in `mvm` child running**
  (2026-12-11T02:38-05:00):
  pid 585875,
  a `node .../bin-native-rented-machine-log-names-unit-test-ts/home/.../path/mvm --backend libvirt push zh-r1`
  under `target/a-check-that-reaches-a-stand-in-mvm-writes-under-no-watched-home/`,
  re-parented to `systemd --user` and alive about seventy minutes after the
  task exited 0.
  The round stopped it with `kill --signal TERM`.
  The fixture is `bin/native-rented-machine-log-names.unit.test.ts`'s,
  and no round has yet said why its child outlives it;
  what a suite that leaves a process behind costs is one more machine named
  `zh-r1` in a later listing.
