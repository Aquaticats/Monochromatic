# Move the checkout onto its own dataset and install the boot route

Codex verified the [checkout switch and recovery][covered-checkout] in disposable guests
at 2026-12-13T16:48:07+00:00 with the published Git `0.6.1-alpha.97`.
The workstation switched during the owner's window on 2026-12-13.
See [the live record](#workstation-cutover-on-2026-12-13) before using the procedure.
The instructions remain open for review.
The `migration` step in `package/git-policy/cli/e2e/zfs-step-19-guest.ts` first ran on 2026-11-27.

[covered-checkout]: ../troubleshooting/git-zfs-migration-leaves-the-original-checkout-writable-while-unmounted.md

Every act here is the agent's to run,
on the owner's answers of two records:
`doc/decision/cli-git-zfs-step-10-reach-plan-text-grants-and-migration-timing.md`,
section "Who runs the checkout migration",
where the owner's words are "You run it whenever you feel convenient.",
and `doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
sections "The host setup" and "Two answers of 2026-12-07".
The acts:
the migration,
each property change on an existing dataset,
the immutable flag,
and the units.
The owner chooses the moment,
and the reboot stays the owner's own to choose.

The boot sources now live under `package/git-policy/cli/src/`
in `the_programs_a_machine_start_runs_and_the_dataset_it_reads/`.
The wrapper's `zfs-root record-checkout` mode records the checkout.

- At 2026-12-10T01:55:37-05:00 the unit and drop-in texts moved from `native/checkout_boot_units/`
  to `the_boot_units_that_reconcile_zfs_clones/`.
- The verdict for the immutable entry left `native/checkout_underlay_entry/` at 2026-12-07T21:16:06-05:00.
  It reached `the_dataset_the_checkout_sits_on/underlay_entry_verdict.rs` at 2026-12-10T01:58:15-05:00.

The design this page follows is `doc/planning/cli-git-zfs-worktree-design-proposal.md`,
"One-time move and checkout boot protection" and "Boot and shutdown unit",
with the owner's answers in `doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md`
and `doc/decision/cli-git-zfs-checkout-propagation-repair.md`.

## Workstation cutover on 2026-12-13

The checkout is live at `~/Monochromatic` on `zpcachyos/ROOT/cos/home/monochromatic-git-checkout`.
The clone parent is `zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets`.
The private maintenance record is at `~/.local/state/monochromatic-dev/zfs-cutover-20261213T205526Z/`.
Its README gives the original directory,
snapshot,
recorded identities and verification commands.
Use those records before any recovery.
Do not repeat the migration or roll back the home dataset.

### What the checks established

- Before the exchange,
  two privileged holder checks found no open files.
  The exclusions applied only to the two unrelated desktop FUSE portals.
  The copy included ignored data and hard links.
  The transfer covered 4,425,902 entries in 24 minutes 16 seconds.
  A separate comparison took 35 minutes 26 seconds and reported an empty difference and error stream.
  ZFS verifies reads against each dataset's own checksums.
  The comparison established that the paths and bytes in two independently written trees agreed.
- At 22:11 UTC the original went into root-only custody.
  Its recovery snapshot was `zpcachyos/ROOT/cos/home@before-checkout-migration-2026-12-13`.
  Both were deleted on 2026-12-23 by the owner's decision
  ([answers of that day](../decision/owner-answers-of-2026-12-23-on-the-full-home-drive.md)).
  The immutable flag was checked on the empty directory before mounting over it.
  A mounted checkout hides that flag from `doctor`.
- All 29 Git registrations and 149 administration file digests matched.
  The 17 worktrees with local changes retained them,
  including the unresolved merge.
  Connectivity checks passed.
  The tracked,
  untracked and ignored status inventories matched after the switch and again after cleanup.
- The readiness gate and private propagation service are active.
  The startup probe passed and the checkout shares the pool's loaded encryption key.
  The installed scripts matched their guest counterparts before ZED started at 22:16 UTC.
  Three fresh worktrees mounted through the handler across the two installed releases.
  The unmount receipts reported completion.
  The private origins and staging records disappeared after removal.
  A retained root-owned record for a removed slot is expected.
  Never delete it to clear a diagnostic.
- The [first workstation reboot](#first-workstation-reboot-on-december-15) verified startup on December 15.
  Repeat [the post-boot checks](#after-the-boot) on subsequent boots.

### Space and removal checks

After verification the owner requested removal of exactly 48 duplicate nested directories in 13 linked worktrees.
The comparison covered 1,169,250 regular files by SHA-256,
owner and mode.
The 448 differing link texts pointed at the same package locations.
All seven top-level peers,
all registered worktrees and both recovery sources remain.

- The apparent size measured by `du` fell from 312,867,099,686 to 178,022,533,925 bytes.
- ZFS `referenced` fell from 243,999,559,680 to 136,501,092,352 bytes after settlement.

The two values measure different things.
Neither is the space freed across the whole pool while the original and snapshots are retained.
The first two live clones wrote 809,377,792 and 322,621,440 bytes after dependency repair and trash cleanup.
The published release trial below wrote 322,162,688 bytes.
All three readings include background work.
Three observations cannot set a retention budget.

The first unforced removal under `0.6.1-alpha.98` refused a clean Git LFS path.
A normal `git status` refreshed the index without changing its staged entries.
A second removal succeeded.
The next clone had 179 image candidates written in the index's own second.
The installed client again refused an LFS image.
The client built from the changes in `ae3f65f693` removed the same clone without force or an intervening index refresh.
The index digest and timestamps were identical at both attempts.
Both hourly snapshots and every original registration remained.
The [AppArmor record][event-policy-record] describes the remaining limits on private namespace checks.

### Published client and handler verification

[Release 0.6.1-alpha.99][git-99] includes the fix.
Codex checked the published checksums,
GitHub asset digests and build attestations for both GNU Linux archives against commit `65da8e0191`.
The checkout and global commands,
the running commit service and the root handler used the same x86-64 executable.
Its SHA-256 was `33c7e64cb2bfb18951419abcd8ae70d81bb36a3f5e259d25e14b6c3bc8a3a1dc`.

With no clones or outstanding requests,
Codex installed a root-owned copy beside the handler,
verified its hash,
ownership and mode and exchanged the two files atomically.
The daemon stayed in enforce mode with the same PID and the event link retained its target.
The old executable stayed available until the live test succeeded.
A copy remains in the private cutover record.

The released client added a detached worktree and ZED returned a matching mount receipt.
Of 1,746 image candidates,
118 had a modification time in the same second as the index.
Their combined 23,818,094 bytes matched the committed LFS sizes and SHA-256 values.
The nearest file preceded the index by 13,999,948 nanoseconds.
The worktree's own package links resolved and its local Oxlint ran.
The index checksum and times stayed unchanged through the last check.
The first `git worktree remove` succeeded without force.
A matching unmount receipt,
absence of the test dataset and private origin,
empty staging and all 29 original registrations confirmed removal.

The final report had 31 passes,
three retained slot records,
one covered directory and one unknown backup result.
There were no unresolved requests.
Each of these findings is explained above or in the [snapshot runbook][sanoid-live].
Keep the post-boot checks separate from the live test.

[git-99]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.99
[sanoid-live]: zfs-sanoid-coverage-and-the-space-guard.md#workstation-coverage-on-2026-12-13

### Published Git and ZFS timing at 2026-12-14T01:27:54+00:00

Codex checked both GNU archives of [Git alpha.100][git-100] against `62b2bf858d`.
File checksums,
GitHub digests and the release workflow attestations matched.
The x86-64 executable had SHA-256 `cc5738550f9c4ea5aab9427ceb72d1e0c294ef6796d5c8df0183566d8f439bf5`.
The client in both scopes,
the updated commit service and the installed ZED handler matched that file.

The 15 packaged event files,
their targets and the permanent AppArmor profiles matched the verified inventory.
The daemon remained active and confined under its original PID during the exchange.
The root-owned sibling `.provider-before-0.6.1-alpha.100` holds the verified alpha.99 executable.
Never exchange them based on the filename alone.
Compare both digests,
the boot and dataset identities and the idle state first.
The private record at `~/.local/state/monochromatic-dev/git-client-0.6.1-alpha.100-20261214T0034Z/` holds the checks,
exact exchange command and reversal procedure.

The published pair created and removed a detached worktree.
Of 1,746 image candidates,
eight had timestamps in the same second as the index.
Their 2,506,448 bytes matched their Git LFS pointers.
Both the explicit flag and `GIT_OPTIONAL_LOCKS=0` returned a clean status and preserved the index digest and timestamps.
Removal without force took 0.817 seconds.

The published add took about 47 seconds but left the timing log unchanged.
The ZFS route returned before the ordinary checkout started its recorder.
The post-release client built from `6d5010f318` ran by path for a second detached worktree.
It still printed the package version alpha.100.
The installed client,
service and handler stayed at the published build.

The new record showed 43,647.648 ms in the foreground.
The mount took 113.462 ms.
File and index preparation took 38,382.563 ms excluding nested steps.
Git's `checkout-index` added 3,510.470 ms.
All seven ZFS steps appeared once.
The step total plus unassigned time differed from the reported total by 0.010 ms after rounding.
The background cleanup,
package link repair and tool preparation all finished with zero retries.
The second clone held 143 Git LFS images written in the index's second.
All 25,864,252 bytes matched.
Removal without force took 0.917 seconds.

Each trial returned matching mount and unmount receipts.
Both private origins and both test datasets were gone after removal.
The 29 existing registrations,
the snapshots and the checkout's existing edits remained.
Each fresh worktree inherited the committed `rumdl` version.
Codex restored the owner's working version with a named frozen install and compared the executable and tool registry with their saved copies.

The last report had 31 passes,
five retained slot records,
one covered directory and one unknown backup result.
No request or staging claim remained.
This check preceded the [first reboot](#first-workstation-reboot-on-december-15).

[git-100]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.100

### Git alpha.101 on the workstation at 2026-12-14T02:20:03+00:00

Codex verified the GNU x86-64 and ARM64 archives of [Git alpha.101][git-101].
The checksums,
GitHub asset digests and attestations from `cargo-publish.yml` matched source `e835fcd927` on `main`.
The repository pin is `28dd8abb01`.
The repository and global commands resolve to the same installed Git executable.
Its SHA-256 is `26e51b1cdb0c90d08ebb39cd900c7d35359d7f776a6ad519df5c138aa793ac66`.
The running commit service and the root event handler matched it.

The daemon stayed in enforce mode with the same PID during the atomic exchange.
The 15 packaged event files and their link targets matched the saved inventory.
The root-owned sibling `.provider-before-0.6.1-alpha.101` now holds the verified alpha.100 handler.
Its SHA-256 is `cc5738550f9c4ea5aab9427ceb72d1e0c294ef6796d5c8df0183566d8f439bf5`.
Use the exact commands and reversal checks in `~/.local/state/monochromatic-dev/git-client-0.6.1-alpha.101-20261214T0201Z/replace-the-verified-event-handler-with-alpha-101.record`.
Verify the files,
mounts,
boot and idle state again before a reversal.
The sibling for alpha.100 still holds alpha.99.

The [live add][workstation-cost] created `.claude/worktrees/zfs-milestone-proof-20261214` at `8235ce9f56`.
The mount receipt matched the private dataset and the current boot.
Both `GIT_OPTIONAL_LOCKS=0` and `--no-optional-locks` returned clean status including untracked files.
The index bytes and timestamps stayed unchanged.
The 291 images written within the index's second matched the SHA-256 and size in each Git LFS pointer.
Those checks covered 45,629,167 bytes.

All three background jobs finished without retries.
The package links resolved to the expected targets and Oxlint ran from the worktree.
With no open file holders,
ordinary `git worktree remove` returned zero on the first attempt in 0.920 seconds.
The unmount receipt matched the boot and dataset.
The test dataset,
its private origin and its staging files were gone.
The 29 existing registrations and all five snapshots of the checkout remained.
The test had installed the committed `rumdl` version.
A named frozen install restored the working version and its registry byte for byte.

The pool was online.
The clone parent had no children.
The doctor reported 31 passes,
eight retained slot identities and one mount obscuring the underlying directory.
The only unknown was backup coverage.
The backup destination was absent.
No request or staging claim remained.
The owner still chooses when to reboot.

[git-101]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.101
[workstation-cost]: ../../package/git-policy/cli/doc/where-a-zfs-worktree-add-spends-its-time-2026-12-14.md#the-installed-release-at-2026-12-14t0217410000

### Git alpha.103 and the native package manager

On 2026-12-14 at 15:02 UTC the workstation switched to [Git alpha.103][git-103].
The main and account clients,
the program listening on the main checkout's commit socket
and the root event handler match the attested x86-64 GNU binary.
Its SHA-256 is `ef4d8ada650082ed12489fa9c19d2004a47bdfbfcfb92de472c34e2202cbecf6`.
The 15 packaged event scripts and their targets still match the cutover inventory.
The daemon kept its process ID and AppArmor remained in enforce mode.

Before any reversal,
consult the checks in `~/.local/state/monochromatic-dev/shadow-migration-20261214T1244Z/`.
The file `atomically-match-the-zed-provider-to-the-installed-client.record` describes the exchange.
The root-owned sibling `.provider-before-0.6.1-alpha.103` retains alpha.101.
It has SHA-256 `26e51b1cdb0c90d08ebb39cd900c7d35359d7f776a6ad519df5c138aa793ac66`.
Check the release digests,
ownership,
event symlink,
daemon,
dataset IDs and requests again
before considering an exchange.

The detached checkout trial used commit `fc8cb2282c` under concurrent worktree updates.
The foreground command ran from 15:03:22 to 15:03:58 UTC.
The change times on the three completed queue records show when they entered `done`.
The relink finished at 15:04:00,
Cargo prewarming at 15:04:02 and trash removal at 15:05:05 UTC.
These times establish the order under this load.
The first ignored-file dry run crossed a disappearing trash entry.
The second found 688 generated or inherited paths and no unexpected additions.
The new launcher verified all 68 locked tools offline.
Ordinary removal left 29 registered worktrees,
no clone datasets and no outstanding staging claims or requests.
Leave the root identity records in place.

[git-103]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.103

### Git alpha.104 and Cargo mount retirement at 2026-12-15T02:08:10+00:00

Codex installed [Git alpha.104][git-104] in the project and account.
The [project lock][git-104-lock] also selects [chromapm alpha.4][manager-4] and [Cargo shadow alpha.53][cargo-53].
The bootstrap and the frozen installs used the verified release archives.
Codex matched all 10 archives to the release tags,
source attestations and SHA-256 digests.
Both x86-64 variants of Cargo and chromapm ran locally.
Git publishes GNU builds for x86-64 and ARM64.
The local ARM64 checks covered the executable format and provenance.
The Linux x86-64 Git executable has 35,400,456 bytes.
Its SHA-256 is `0141954ea76508c93dd094b99018a1edc0915fc912e6488078ab82242da5f7b7`.

The [owner's removal decisions][retire-after-merge] apply to new,
proven clones.
Use the [Git removal checks][removal-checks] before relying on automatic removal.
In particular,
an ignored directory goes with its worktree,
including a nested repository it contains.
Keep work that must survive outside those directories.
Git leaves an unproven or user-locked clone for manual handling.
The root handler still handles the mount and unmount.
The account performs the removal.

In the offline OpenZFS guest Codex merged a branch through the installed release.
Its branch and commits survived.
The clone,
its registration,
its snapshot and the origin snapshot disappeared.
The 12 other clones and their registrations kept their identities.
The first Cargo dry run preserved the exact mount record.
The next maintenance pass retired only that record and its evidence.
A second pass left the file unchanged.
Use [the mount history procedure][cargo-observation] if a record remains.

On the workstation Codex checked all 15 packaged event scripts,
the mapping from the checkout to the live dataset and the empty request and staging lists.
The atomic exchange kept the ZED process running under the enforcing AppArmor profile.
Both Git launchers,
the main checkout's commit service and the root handler matched the signed executable.
The Cargo service ran the signed alpha.53 after a dry run kept all eight dated nightlies.
The original mount file had 67 protected paths and two comment lines.
Codex found all 68 project tools and all 59 account tools in sync with their locks.

For a reversal consult `~/.local/state/monochromatic-dev/shadow-migration-20261214T1244Z/`.
The `reviewed-milestone-20261215/` directory holds the previous archive,
its checksum and both saved lockfiles.
The root-owned `.provider-before-0.6.1-alpha.104` beside the handler holds alpha.103.
Check both hashes against `match-the-running-zfs-hook-to-verified-client-104.log`
and inspect any changes since the exchange before using its companion `.record`.
Keep the matching manager,
clients and handler together.
Do not discard a mount record or a root identity record as part of a rollback.
The owner authorized the behavior in the decision.
This record cites no owner review of the installed revisions.

[git-104]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.104
[git-104-lock]: ../../chromapm.lock.json
[manager-4]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-chromapm-v0.3.0-alpha.4
[cargo-53]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-cargo-shadow-v0.1.5-alpha.53
[retire-after-merge]: ../decision/managed-zfs-removal-after-merge-and-cargo-mount-retirement.md
[removal-checks]:
  ../../package/git-policy/cli/README.md#what-a-worktree-snapshot-holds-and-when-the-wrapper-removes-one
[cargo-observation]: ../troubleshooting/cargo-cleanup-after-a-zfs-worktree-removal.md

### Git alpha.105 and the shadow releases at 2026-12-15T11:13:45+00:00

The [project lock][pins-105] selects [Git alpha.105][git-105],
[chromapm alpha.5][manager-5],
[Cargo shadow alpha.54][cargo-54],
[pnpm shadow alpha.12][pnpm-12] and [search shadow alpha.15][search-15].
The account uses the same Git client.
Codex verified each release tag,
the 18 archive digests and their GitHub build attestations.
Native runners executed the binaries on x86-64 and ARM64.
All eight musl builds passed static linking checks.
Git ships GNU builds on both architectures.
All five GNU builds installed from the cache in a container with no network.
A second frozen install kept the same executables.
On the workstation both locks matched the staged copies.
The signed manager resolved the same releases again against GitHub.

#### Check the upgrade in an offline guest

The guest began with the Git alpha.104 client and handler and Cargo alpha.53.
Codex created a managed clone and left a tracked edit in it.
The guest then took the new Git client,
handler and Cargo shadow without restarting ZED.
Git merged a second worktree and retained its branch.
The [automatic removal checks][removal-checks] admitted the second clone.
Its registration,
dataset,
own snapshot and origin snapshot disappeared.
The first clone kept its dataset identity and edit.

Cargo previewed retirement of the matching mount in a dry run.
The [mount history][cargo-observation] and observed receipt stayed intact.
The next pass retired just that mount and its evidence.
A further pass left the original history unchanged.
Codex discarded the guest and its private share and kept the cached image.

#### Check the running workstation

The Git clients and root handler matched the signed GNU x86-64 executable.
Its SHA-256 is `ffae160c3ea701055f1d485f61825aac34e650df56cb910cdeb81de407e08537`.
Codex checked the checkout and parent dataset identities,
the 15 packaged ZED scripts and the absence of pending requests and staging claims.
The atomic exchange kept the same ZED process and enforcing AppArmor profile.
The new doctor preserved all 59 ZFS check outcomes and named the same 26 missing recorded folders.
Keep these root records.
The boot check still cannot see the directory under the active mount.
The report could not confirm backup coverage.

The live Cargo dry run retained all eight dated nightlies across 29 checkouts.
The running Cargo service matched the published binary after a restart.
The 67 protected mount entries and both comment lines stayed byte for byte the same.

#### Reverse the release if needed

Consult `~/.local/state/monochromatic-dev/shadow-milestone-20261215T104321Z/`.
Check `activation/previous.sha256` against `activation/previous.tar` before restoring any file.
The archive holds both original locks,
the launchers and their corresponding programs.
The root-owned `.provider-before-0.6.1-alpha.105` beside the handler contains alpha.104.
Compare both root files with `match-the-installed-zfs-event-handler-to-the-verified-git-105.log`.
Review any intervening changes and the checks in its companion `.record` before reversing the exchange.
Keep the two clients,
handler and locks together.
Preserve all mount and identity evidence.
This record describes the agent's checks.
The owner requested publication.
This record cites no owner review of the installed revisions.

[pins-105]: https://github.com/Aquaticats/Monochromatic/commit/d074d9a132ce8108039ec524414438e60da13b58
[git-105]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.105
[manager-5]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-chromapm-v0.3.0-alpha.5
[cargo-54]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-cargo-shadow-v0.1.5-alpha.54
[pnpm-12]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-pnpm-shadow-v0.1.3-alpha.12
[search-15]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-search-shadow-v0.2.3-alpha.15

### First workstation reboot on December 15

The owner rebooted into `7.3.8-1-cachyos` with ZFS `2.4.5-1` at 12:01 UTC.
The preceding shutdown withdrew readiness with no mounted clones.
The new boot ID starts with `520f8dbf`.
The following observations are for Git alpha.105.
The private record is `~/.local/state/monochromatic-dev/shadow-reboot-20261215T120125Z/`.

- ZFS finished mounting at 12:01:57 UTC.
  The checkout was private before reconciliation finished at 12:01:59.
  All 23 probe steps passed.
  The propagation,
  probe and readiness records agreed with the running boot.
  ZED was enabled and active under its enforcing profile.
- The online pool supplied the loaded key.
  The checkout GUID stayed `67111959965849805`.
  The checkout's device number changed from 150 to 66.
  Its worktree parent kept inode 13228.
  The trusted record still matched.
  Both the original checkout and the migration snapshot survived.
  Leave both in place.
- The first sweep had no live clone to reattach.
  It therefore tested the checkout and the empty parent.
  The guest evidence below covers reattachment.
  After startup two new lowercase worktrees mounted through ZED.
  Their respective merges at 12:35 and 12:56 UTC left both branches intact.
  Git removed both eligible clones and their private origins.
  All 28 earlier linked worktrees kept their branch and head.
- The [failed add with an uppercase name][name-refusal] reached the handler too.
  It left an unmounted registration.
  The linked record covers the evidence and recovery for just that test.
  Never force a removal on the strength of a missing folder.

[name-refusal]: ../troubleshooting/git-zfs-worktree-name-accepted-by-the-client-and-refused-at-mount.md

### Git alpha.106 after the reboot

At 2026-12-15T13:52:02+00:00 the workstation switched to [Git alpha.106][git-106].
The [project lock][pins-106] and account lock changed only the Git tool and the document digest.
Both include x86-64 and ARM64 GNU Linux.
The [release workflow][build-106] built and smoke-tested both on native runners.
Codex checked the signed version commit,
the four version changes,
both release digests,
both checksums and the attestations against that commit.
The manager and the three other shadows kept their earlier versions.

#### What the signed programs did in the offline guests

- An older handler had refused the [uppercase test name][name-refusal].
  The new client refused to reuse that binding without waiting for a mount.
  The binding,
  capture,
  lock and pointer stayed byte for byte the same.
  A new uppercase destination and a 250-byte dataset name used ordinary Git.
  Both kept their requested spelling.
  Neither made a clone or a private snapshot.
- A mounted alpha.105 worktree held a tracked edit,
  an ignored file and an untracked file during the exchange.
  Its dataset,
  mount,
  index,
  registration,
  managed lock and edits stayed intact.
  The new client could use the preceding handler and the preceding client could use the new handler.
- On a clean boot the handler had no receipt to write.
  Git reported that state without creating a results folder.
  The report still flagged a wrong mode,
  a wrong owner,
  missing readiness and a pending clone with no results directory.
  A caller asking for an ordinary worktree lock kept its lock.
- Stopping ZED in the guest left a normal add waiting for a receipt.
  The timeout named both the event journal and the startup unit.
  A startup sweep restored the first pending mount.
  In a second trial ZED replayed the mount on restart.
  Repeating the original add completed each worktree on the same dataset GUID.
  Removal produced a matching unmount receipt and left no clone or private origin.
- With just the event hook temporarily absent in the guest,
  the daemon stayed active and missed the event.
  Restoring the hook left the clone unmounted.
  Six `git --no-optional-locks status --short --branch` calls left the same sweep nonce in place.
  Ordinary `git status --short --branch` changed the nonce and recovered the mount through the commit server.
  A fourth trial distinguished the two ways to disable optional locks.
  The command-line option left the request pending.
  `GIT_OPTIONAL_LOCKS=0 git status --short --branch` recovered the mount.
  Both trials retained the original dataset and finished with a confirmed unmount.
  The [retry instructions][status-trigger] explain which command to use.

[status-trigger]: ../../package/git-policy/cli/README.md#which-zfs-events-run-a-sweep

The two post-boot test worktrees returned matching unmount receipts.
They recorded 1,802 and 1,801 unreadable namespace links respectively.
Each report listed 1,024 individual links,
a count for the rest and three namespaces for which no process at the namespace root was found.
A later unprivileged check could read 829 of the listed links in each report.
Those all pointed to the same host namespace.
It could not read another 191 and four no longer existed.
This later sample does not prove the earlier absence of a private holder.
The existing [ZED profile][zed-profile] permits the peer read for unconfined tasks.
Permissions there apply to the packaged event scripts as well.
The deployment did not extend them to confined applications.

[zed-profile]: ../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md

#### Check or reverse the workstation update

The project and account launchers share one installed executable.
The root handler is a separate copy.
The SHA-256 for all three paths is `7446448cd4d5f61bd6e0329611aef05df9e0ac9244a2dcbb5862eb6be1c0caf2`.
The executable is 35,437,928 bytes.
An atomic exchange left ZED running with the same PID and enforcing profile.
All 15 packaged event scripts still matched the cutover inventory.
The first check after exchange caught a concurrent worktree add still filling its registration.
The installation restored the verified alpha.105 handler.
After the new registration reached `filled`,
a fresh comparison of its mount and matching receipt passed.
The second exchange completed at the time above.
The live clone kept its dataset GUID,
mount ID,
receipt,
registration and managed lock.
Two more additions returned successful mount receipts at 13:55:28 and 13:55:57 UTC.
Their live mount IDs were 642 and 643.

Use `~/.local/state/monochromatic-dev/shadow-reboot-20261215T120125Z/` for the private record.
Work from its `deploy/` directory and check the archive before using any member.

```bash
sha256sum --check programs.sha256
tar --list --file=programs.tar
sha256sum --check after.sha256
```

The archive has both old locks,
the launchers,
the shared program and the previous Git download.
The sibling `.provider-before-0.6.1-alpha.106` holds the preceding alpha.105 handler.
Its SHA-256 is `ffae160c3ea701055f1d485f61825aac34e650df56cb910cdeb81de407e08537`.
Check it against `deploy/previous-provider`.
Compare current files and clone receipts to the recorded state before considering reversal.
Resolve any new or unanswered request first.
Review `commands/deploy-with-active.record` for the identity checks and reverse exchange.
Keep the clients,
both locks and the root handler together.
Never extract the archive over a running checkout.
This operation does not require restoring or unmounting the checkout.

[git-106]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.106
[pins-106]: https://github.com/Aquaticats/Monochromatic/commit/93ea3a3a96132d1cbcf27c6e5d883e5ed197edfd
[build-106]: https://github.com/Aquaticats/Monochromatic/actions/runs/49552114064

## What this page changes

- Two sibling datasets under the home dataset:
  `monochromatic-git-checkout`,
  mounted at the checkout path,
  and the unmounted container `monochromatic-git-worktree-clone-datasets`.
- The empty startup source `zpcachyos/nosnap/git-worktree-probe@ready`.
- The immutable flag on the checkout path's covered entry in the home underlay.
- `snapdir=disabled` on both datasets,
  so `.zfs/snapshot` refuses every name.
- The root-owned configuration and the checkout record the route's gate reads.
- The boot and shutdown units,
  their drop-ins,
  and the propagation pair.
- The ZED hook's root-owned file and its link,
  where ZED will run it.

What it does not do:
enable ZED,
write `sanoid.conf`,
set `zfs allow`,
change any other dataset,
or reboot.
Writing `sanoid.conf`,
setting `zfs allow`,
and changing a property on any other dataset are host-setup commands the agent runs,
by the owner's answer "You apply,
logged (Recommended)",
with the command's output and its undo in that step's record,
in `doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
section "The host setup".
The agent also starts ZED at the chosen cutover under the same decision.
See “Start event delivery in the chosen window” for verification and rollback.
A reboot is the owner's,
who chooses the moment before one,
by the same record's section "The moments everything stops".

## Workstation check at 2026-12-13T16:26:22+00:00

Codex checked the live layout without moving the checkout.
These readings are unapproved.
Repeat them during the maintenance window.

- `zpool status -x` reported healthy pools.
  The checkout and all 28 linked worktrees were on the home dataset.
  The encryption key was available.
  The [module version check][versions] returned userspace `2.4.4-1` and running module `2.4.5-1`.
- Git `0.6.1-alpha.97` doctor exited zero with `zfs route: no check could be answered`.
  The checkout dataset,
  clone container,
  configuration,
  root handler and slot identity store were absent.
  The manager reported `not-found` for the propagation and reconciliation services.
  The enabled `zfs-mount.service` had succeeded and `zfs-zed.service` was disabled.
- A real add ran Git's checkout and copied 300,450 ignored entries.
  The source held 700,256,927 tracked bytes.
  This measures the fallback used for that checkout,
  without a clone.
- The live tree occupied 241,788,958,208 allocated bytes in one pass.
  A separate pass measured 312,865,433,346 apparent bytes.
  Both finished without reporting unreadable entries.
  The home dataset had 2,776,905,277,440 bytes available at the second read.
  The checkout was active during both reads.
- The home snapshot at `2026-12-13T16:00:03+00:00` held commit `352d63efbe`.
  Reading its saved Git tree and reading that commit in the live repository gave identical listings
  for all 38,898 entries.
  Codex compared the saved copies of `AGENTS.md` and `package/git-policy/cli/Cargo.toml` too.
  This checks a local snapshot and a sample of the working files.
  It leaves the [full restoration and backup limits](zfs-sanoid-coverage-and-the-space-guard.md) unchanged.
- Processes including Codex and editor tools had working directories inside the checkout.
  This was a sample from `/proc`.
  Check all open files after sessions close.

[versions]: ../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md

## Leave the checkout before starting the window

At 2026-12-13T20:50:51+00:00 Codex verified all 29 registrations still used the home dataset.
All their commits were reachable from the fetched remote history.
There were 17 worktrees with local changes,
including the checkout and one linked worktree with unresolved merge entries.
Preserve the working files and indexes exactly.
The account-level process sample found 20 holders.
Codex,
editor helpers,
shells,
Cargo and the Git service were among them.
This sample could not inspect every process.
It never replaces the privileged check in **Before anything**.

A shell started by Codex can change its own working directory while Codex still holds the checkout.
The owner can close the application and resume from an independent terminal outside both trees.
Codex CLI `0.177.4` lists `codex resume --cd <DIR> <SESSION_ID>`.
Use the session ID supplied at the handoff.
The owner must also close other clients of the checkout before the move.
For the new session,
keep its starting directory outside the checkout.
Recheck all holders from there before any switch.

The [hourly checks][hourly-git] passed for the retained 19:00 and 20:00 UTC snapshots with Git enforcing.
The new child will still need its own snapshot coverage.
Those checks establish no off-machine backup.
No reboot or checkout migration ran in this check.

[hourly-git]: ../troubleshooting/apparmor-git-cannot-read-the-commit-in-an-hourly-checkout-snapshot.md

## Before anything

Check for a [changed ZFS device number][changed-device] before scheduling the move.
In a disposable guest,
the same checkout dataset kept its GUID and inode but received a different device number after an import.
With version 2 records the service refused the parent identity and left the clone unmounted.
On 2026-12-12T12:46:36+00:00 Codex tested the published `0.6.1-alpha.74` executable with version 3 records.
The service attached the intended clone after the checkout device changed from 42 to 55.
Keep any unproven older record in place.
A matching name and inode alone cannot establish which dataset holds the folder.
Check [snapshot coverage](zfs-sanoid-coverage-and-the-space-guard.md) before and after the move.
The workstation's current home snapshots cannot cover a new child dataset without the configuration change.
The [recovery checks](zfs-sanoid-coverage-and-the-space-guard.md) restored the saved tracked files.
The [configured Kopia job][checkout-exclusion] intentionally excludes this checkout.
Its older off-machine copy cannot recover later edits.
Keep that exclusion and verify the pre-migration snapshot separately.
The guest restore kept the same checkout dataset and its trusted worktree directories.
It does not verify a replacement dataset or establish a current off-machine copy.

[checkout-exclusion]: ../troubleshooting/kopia-skips-the-checkout-and-an-explicit-snapshot-restores-no-files.md
Verify that the probe passes,
the gate reports a successful sweep and the expected clones are actually mounted.

[changed-device]: ../troubleshooting/git-zfs-worktree-mount-refused-after-the-device-number-changes.md

Save the configuration and checkout record before replacing them.
Inventory every path in **Write the units** and record which files are absent.
Include the mount drop-in and the enabled units.
Record the loaded service dependencies.
Keep these copies outside the trees being switched for use during rollback.

Start outside the checkout as the account that owns it.
Keep a single Bash session for the paths and checks.
Use `sudo --non-interactive` for privileged operations.
Record each command,
its output and how to undo it outside both trees.
Run Git as the checkout account so repository configuration and hooks never run as root.
The owner closes all sessions working inside the checkout,
including linked worktrees.
The agent checks for holders before starting and again before switching.
The [host setup decision][who] records the division of work.

[who]: ../decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md

1.  Confirm no process holds the checkout.

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    cd -- "$HOME"
    set -euo pipefail
    checkout="$HOME/Monochromatic"
    stage_guard=/mnt/checkout-migration
    stage="$stage_guard/checkout"
    home_dataset=zpcachyos/ROOT/cos/home
    dataset="$home_dataset/monochromatic-git-checkout"
    test -d "$checkout"
    test ! -L "$checkout"
    test "$(findmnt --noheadings --output SOURCE --target "$checkout")" = "$home_dataset"
    test ! -e "$stage_guard"
    test ! -L "$stage_guard"
    sudo --non-interactive --validate
    status=0
    holders=$(sudo --non-interactive lsof +D "$checkout" 2>&1) || status=$?
    printf '%s\n' "$holders"
    test "$status" = 1
    test -z "$holders"
    ```

    At 2026-12-13T16:52:49+00:00 the guest check stopped for a file held open in the checkout
    and for a missing directory with a warning.
    It accepted an empty result after the holder closed.
    Stop for any holder or warning,
    including an unreadable path or a failed privilege check.
    Exit 1 can mean an empty selection or an error.
    Never rely on the exit code alone.
    On the workstation `lsof` could not inspect two desktop FUSE portals.
    After checking their mountpoints were external to the checkout,
    the run used `-nP -e /run/user/1000/gvfs -e /run/user/1000/doc` before `+D`.
    Verify the exclusions again before reuse.
    Test the command against a known holder and repeat the empty check immediately before the exchange.
    If the paths differ from this installation,
    reconcile them with the saved checkout record before proceeding.

2.  Record what is there,
    before anything moves:

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    set -o pipefail
    git -C ~/Monochromatic worktree list --porcelain
    findmnt --list --json --output TARGET,SOURCE,FSTYPE |
      jq --arg root ~/Monochromatic \
        '[.filesystems[] | select(.target == $root or (.target | startswith($root + "/")))]'
    zfs list -H -o name,mountpoint,used,avail -r zpcachyos/ROOT/cos/home
    ```

    Stop on a failed command.
    The array includes the checkout mount itself when present and any mount below it,
    including a dataset from outside the home subtree.
    Inspect every match.
    A nested mount must be detached before switching and restored at the same path after either switch.
    Keep its contents out of the copy and never write through its mount point.
    Stop for a same-filesystem bind mount.
    A filesystem boundary check alone cannot exclude one.

    On this workstation at 2026-12-13T16:24:45+00:00,
    `findmnt --submounts ~` exited 1 without printing a row.
    The account's home directory is part of the mount at `/home`.
    Filtering the full table by path found the four mounts for npm,
    the Cargo registry,
    the user cache and Cargo builds.
    Only the filtered read established that no mount was under the checkout.

3.  Estimate how much data the copy needs to read.

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    du --one-file-system --summarize --apparent-size --block-size=1 ~/Monochromatic
    ```

    Check for errors and compare the result with the destination's available space and quotas.
    The apparent size counts hard-linked files once.
    Allocation on the destination also depends on compression,
    sparse files and metadata.
    At 2026-12-13T16:24:25+00:00 a sparse file of 1,048,576 bytes gave 512 with `--block-size=1` alone.
    Adding `--apparent-size` gave 1,048,576.

4.  Take a recoverable backup and prove it:

    ```bash
    sudo --non-interactive zfs snapshot "$home_dataset@before-checkout-migration-$(date --iso-8601=date)"
    sudo --non-interactive zfs list -H -o name,used,refer -t snapshot -r "$home_dataset"
    ```

    Corrected 2026-11-27:
    the name carried the day the page was written,
    so a second run on another day failed on an existing snapshot or named one a reader could not tell from the first.
    The name is the day the operator runs the step,
    and the second command lists the snapshots the parent holds.

    Keep the snapshot until the checkout,
    every linked worktree and every nested mount pass the checks below.
    A rollback to a snapshot taken before the immutable flag also removes the flag,
    which is why the protection is verified after a rollback and not only at installation.

5.  Confirm the copies' free space covers the measured bytes plus a margin:

    ```bash
    zfs list -H -o name,avail zpcachyos/ROOT/cos/home
    ```

## Create the two datasets

Create the checkout dataset once at the unused staging path.
Keep `canmount=noauto` until the empty directory is protected.
Keep the staging mount inside a directory owned by root.
Give the checkout account traversal alone on that directory so Git can verify the copy.
The explicit mount supplies the destination for the copy.
The unmounted container supplies `mountpoint=legacy` to its clones.

```bash
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
test "$(stat --format='%u:%g:%a' /mnt)" = 0:0:755
sudo --non-interactive mkdir --mode=0700 -- "$stage_guard"
sudo --non-interactive setfacl --modify="u:$(id --user):--x" "$stage_guard"
sudo --non-interactive getfacl --numeric --absolute-names "$stage_guard"
sudo --non-interactive mkdir --mode=0700 -- "$stage"
sudo --non-interactive zfs create -o canmount=noauto -o mountpoint="$stage" -o snapdir=disabled "$dataset"
sudo --non-interactive zfs mount "$dataset"
test "$(findmnt --noheadings --output SOURCE --mountpoint "$stage")" = "$dataset"
sudo --non-interactive zfs create -o mountpoint=legacy -o canmount=off \
  -o setuid=off -o devices=off -o snapdir=disabled "$home_dataset/monochromatic-git-worktree-clone-datasets"
```

The 2026-11-27 rehearsal showed that mounting the copy at the final path hides the source
and trying to create the same dataset again fails.
On 2026-12-13 a guest service reload also reattached a nested dataset with `canmount=on`.
Record the nested dataset properties,
arrange `noauto` as described in **Write the units**,
detach them and repeat the complete mount inventory before copying.
Stop unless the checkout and its descendants are free of mounts.
Restore the original properties on rollback.

`snapdir=disabled` is the project's answer of 2026-11-23
(`doc/decision/cli-git-zfs-step-8-sweep-choices.md`,
"What hiding comes to,
answered 2026-11-23").
It exists from OpenZFS 2.3.0 on,
and where the loaded module refuses the value the two commands fail with the module's own error.
Read that as the answer it is:
this module cannot hide the snapshot directories,
the mount table's bound is all that stands in their place,
and the next mount is when a value takes effect.
Report the refusal with `zfs version` and stop rather than reporting a set that was not made.

A value set on a live mount is only partly in force,
and a clone inherits the container's value,
so both datasets carry it before the account's next mount of either.

## Copy the checkout

Copy the contents,
including ignored files,
links,
access lists and extended attributes,
to the mounted staging dataset.
Keep nested mounts out of the copy.
Use the verified paths from **Before anything**.

```bash
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
test "$(findmnt --noheadings --output SOURCE --mountpoint "$stage")" = "$dataset"
copy_options=(--archive --hard-links --acls --xattrs --numeric-ids --one-file-system --sparse)
sudo --non-interactive rsync "${copy_options[@]}" "$checkout/" "$stage/"
```

## Verify before the switch

Keep the original in place on any error.
Check the complete copy for differences in either direction.
Use `--delete` only together with `--dry-run` in this check.
An extra file on the copy must appear in the report and must be investigated.

```bash
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
changes=$(sudo --non-interactive rsync "${copy_options[@]}" --dry-run --checksum \
  --modify-window=-1 --itemize-changes --delete "$checkout/" "$stage/")
printf '%s\n' "$changes"
test -z "$changes"
/usr/bin/git --no-optional-locks -C "$stage" fsck --no-progress --connectivity-only
for tree in "$checkout" "$stage"; do
  /usr/bin/git --no-optional-locks -C "$tree" status --porcelain=v1 --untracked-files=all --ignored=matching
  /usr/bin/git --no-optional-locks -C "$tree" worktree list --porcelain
done
```

Compare status output and every worktree entry.
Only the main checkout's path can differ.
The absolute pointers of linked worktrees must continue to name the final checkout.
Verify each linked `.git` file and the corresponding `.git/worktrees/<name>/gitdir` against the source.
Never repair the staging copy to point at the temporary location.
An equal Git status alone misses changes to ignored data.

## Switch the mounts at the same path

1.  Prepare a root-only recovery directory on the same home dataset,
    outside the account's home.
    Save its printed path in the maintenance record.
    The new empty directory must match the verified owner,
    group and mode of the checkout.
    On this workstation at 2026-12-13T16:49:13+00:00 they matched the account,
    its primary group and `0755` with no additional access list.
    Stop on any difference or extra access entry.

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    test "$(findmnt --noheadings --output SOURCE --target /home)" = "$home_dataset"
    test "$(stat --format='%u:%g:%a' "$checkout")" = "$(id --user):$(id --group):755"
    getfacl --absolute-names --numeric "$checkout" /home
    recovery=$(sudo --non-interactive mktemp --directory --tmpdir=/home .checkout-recovery.XXXXXXXXXX)
    printf 'Recovery directory %s\n' "$recovery"
    original="$recovery/original"
    test "$(stat --format='%u:%g:%a' "$recovery")" = 0:0:700
    sudo --non-interactive install --directory --mode=0755 --owner="$(id --user)" \
      --group="$(id --group)" "$original"
    identity='%d:%i:%u:%g:%a'
    stat --format="$identity" "$checkout" | sudo --non-interactive tee "$recovery/before"
    sudo --non-interactive stat --format="$identity" "$original" | sudo --non-interactive tee "$recovery/empty"
    sudo --non-interactive getfacl --absolute-names --numeric "$recovery" "$original"
    test "$(stat --format=%d "$checkout")" = "$(stat --format=%d "$recovery")"
    ```

2.  Repeat the holder and mount inventory checks in **Before anything**.
    Unmount only the verified staging dataset.
    Exchange the empty directory and the original atomically.
    This requires `mv --exchange --no-copy --no-target-directory`,
    exercised on the workstation with GNU coreutils `9.12`.
    The source is an ordinary folder on the home dataset.
    Never unmount the entire home dataset.

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    test "$(findmnt --noheadings --output SOURCE --mountpoint "$stage")" = "$dataset"
    test "$(zfs get -H -o value canmount "$dataset")" = noauto
    sudo --non-interactive zfs unmount "$dataset"
    sudo --non-interactive mv --exchange --no-copy --no-target-directory -- "$original" "$checkout"
    ```

3.  Verify both directories and protect the empty one.
    Stop on a different device,
    inode,
    owner,
    group or mode.
    Check the immutable `i` in the attribute field.
    The [guest reproduction][covered-checkout] shows why setting this flag on the old populated directory fails.

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    before=$(sudo --non-interactive cat "$recovery/before")
    empty=$(sudo --non-interactive cat "$recovery/empty")
    test "$(findmnt --noheadings --output SOURCE --target "$checkout")" = "$home_dataset"
    test "$(stat --format="$identity" "$checkout")" = "$empty"
    test "$(sudo --non-interactive stat --format="$identity" "$original")" = "$before"
    contents=$(sudo --non-interactive find "$checkout" -mindepth 1 -maxdepth 1 -printf x -quit)
    test -z "$contents"
    sudo --non-interactive chattr +i "$checkout"
    sudo --non-interactive lsattr -d "$checkout" | grep --extended-regexp '^[^ ]*i'
    ```

4.  Move the mount point while the dataset is unmounted and still requires an explicit mount.
    Attach it once and keep it shared before allowing normal mounts.
    Changing the mount point of an already mounted dataset can mount it at the new location automatically.
    A second `zfs mount` then fails with `filesystem already mounted`.

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    sudo --non-interactive zfs set mountpoint="$checkout" "$dataset"
    test "$(zfs get -H -o value mounted "$dataset")" = no
    sudo --non-interactive zfs mount "$dataset"
    sudo --non-interactive mount --make-shared "$checkout"
    sudo --non-interactive zfs set canmount=on "$dataset"
    test "$(findmnt --noheadings --output SOURCE --mountpoint "$checkout")" = "$dataset"
    test "$(findmnt --noheadings --output PROPAGATION --mountpoint "$checkout")" = shared
    /usr/bin/git --no-optional-locks -C "$checkout" worktree list --porcelain
    ```

A checkout configured the old way is still private until the boot unit's propagation step or one command changes it.
The step makes a private checkout shared at the next root run or boot.
Without a reboot,
make the checkout and any clone mounted beneath it shared with one command:

```bash
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
sudo --non-interactive mount --make-rshared ~/Monochromatic
```

Repeat status,
registration and linked worktree checks at their normal paths.
A shared checkout propagates clone attachments into other mount namespaces,
so an unmount at the slot reaches their copies.
Keep sessions closed until the root configuration,
backup policy,
nested mounts and boot checks pass.
Keep the original,
the snapshot and the recorded identities until the switch is verified.

## Roll back, if a check fails

Keep sessions closed and preserve the copy if anything wrote to it.
The home snapshot covers the original tree.
It cannot recover changes written to a separate dataset after the switch.

If the switch changed root-owned files or units,
restore their recorded state before detaching the checkout.
Undo only changes verified against this run's log.
While the checkout is mounted,
its mount unit can [restart the propagation service and cancel a stop of reconciliation][canceled-stop].
Check the generated `10-upholds-propagation.conf` against the saved plan.
If this switch installed the file,
preserve it outside the unit search path and reload the manager before stopping either worktree service.
Check `Upholds=` on the checkout mount and `UpheldBy=` on `checkout-propagation.service`.
If the dependency remains,
locate the other source before proceeding.
Stop the propagation service first and reconciliation second if this switch started them.
Check their actual states.
Preserve the prior state of the event daemon and any service another dataset uses.
Restore previous unit files,
reload the manager and compare the dependencies with the saved answers.
When reinstalling,
restore the verified mount dependency before relying on automatic reconciliation.

[canceled-stop]: ../troubleshooting/why-stopping-zfs-worktree-reconciliation-was-canceled.md

```sh
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
sudo --non-interactive systemctl daemon-reload
systemctl show --property=RequiresMountsFor reconcile-git-worktree-clone-mounts.service
systemctl show --property=BindsTo checkout-propagation.service
```

If a unit was absent before the switch,
verify that the switch has left no dependency on the new mount.
Stop if the old state is uncertain.
A clean Git status cannot rule out [a stale boot service][stale-boot].

[stale-boot]: ../../package/git-policy/cli/doc/when-systemd-keeps-the-migration-path-after-rollback.md

An exchange is its own inverse.
After an interruption,
identify both directories before deciding which action is left.
If the original is already at the checkout path,
leave it there.
If either identity is unproved,
stop and keep both trees.
After a reboot a device number may have changed.
Never accept a different identity on the strength of an inode alone.

For a completed switch with the new dataset still mounted,
detach the nested mounts first.
Keep the copy for recovery.
The staging path must be unused and empty if it exists.
The workstation retired both empty staging directories after recording their identities and access lists.
Recreate the two empty directories with the access checks from **Create the two datasets** if necessary.
Skip the dataset creation commands during recovery.
Check that `recovery` and the saved paths still name the run's root-only directory on the home dataset.
If the shell closed,
restore the path variables from the maintenance record,
including `original="$recovery/original"` and `identity='%d:%i:%u:%g:%a'`.
Start with `set -euo pipefail` outside the checkout.
The initial unmounted-source checks in **Before anything** will refuse a mounted checkout.

```bash
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
test "$(findmnt --noheadings --output SOURCE --mountpoint "$checkout")" = "$dataset"
sudo --non-interactive zfs set canmount=noauto "$dataset"
sudo --non-interactive zfs unmount "$dataset"
test "$(findmnt --noheadings --output SOURCE --target "$checkout")" = "$home_dataset"
test "$(stat --format="$identity" "$checkout")" = "$(sudo --non-interactive cat "$recovery/empty")"
saved=$(sudo --non-interactive stat --format="$identity" "$original")
test "$saved" = "$(sudo --non-interactive cat "$recovery/before")"
contents=$(sudo --non-interactive find "$checkout" -mindepth 1 -maxdepth 1 -printf x -quit)
test -z "$contents"
sudo --non-interactive zfs set mountpoint="$stage" "$dataset"
test "$(zfs get -H -o value mounted "$dataset")" = no
sudo --non-interactive chattr -i "$checkout"
sudo --non-interactive mv --exchange --no-copy --no-target-directory -- "$original" "$checkout"
test "$(stat --format="$identity" "$checkout")" = "$saved"
parked=$(sudo --non-interactive stat --format="$identity" "$original")
test "$parked" = "$(sudo --non-interactive cat "$recovery/empty")"
/usr/bin/git --no-optional-locks -C "$checkout" worktree list --porcelain
```

Compare the original worktrees,
edits and backups with the saved evidence.
Restore the original nested mounts and verify their contents.
To inspect post-switch work,
mount the retained dataset at staging with `sudo --non-interactive zfs mount -o ro "$dataset"`.
Verify the source with `findmnt --mountpoint "$stage"`.
Preserve any work that exists only there.
Unmount it with `sudo --non-interactive zfs unmount "$dataset"`.
Leave `canmount=noauto`.
Do not destroy either tree or roll back the entire home dataset to undo a checkout switch.

## Protect the covered entry

The account can replace an unmounted checkout path on its own dataset,
so the project decided an ordinary checkout mountpoint plus an immutable covered entry
(VM item 8 measured that the flag refused the account's rename and removal while unmounted,
still allowed ordinary mounting,
and survived a reboot with a manual import and key load).

Use the installation's maintenance window.
Stop processes using the checkout and arrange for nested mounts to be down first.
Work outside the tree as the account that owns the checkout.
The commands assume that account's checkout is at `$HOME/Monochromatic`.

1.  Unmount the checkout during setup.

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    cd -- "$HOME"
    checkout="$HOME/Monochromatic"
    sudo --non-interactive umount "$checkout"
    ```

    Stop on any error.
    The empty directory on the home dataset should now be visible.

2.  Inspect the directory before changing any attribute.

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    stat --format='%F %d %i %u %a %n' "$HOME" "$checkout"
    sudo --non-interactive ls --almost-all "$checkout"
    sudo --non-interactive lsattr -d "$checkout"
    ```

    Both paths must be directories on the home device and belong to the checkout account.
    Compare the inodes and permissions with the saved setup record.
    The listing of the checkout path must be empty.
    A different device,
    a symbolic link,
    unexpected contents or an unproved identity means stop and check the migration records.
    A device match alone cannot rule out another bind of the same filesystem.

3.  If the entry is correct and the flag is absent,
    set it and check it again.

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    sudo --non-interactive chattr +i "$checkout"
    sudo --non-interactive lsattr -d "$checkout"
    ```

    Expect `i` among the attribute letters.
    The other letters depend on the filesystem.
    If the operation fails or the flag is absent,
    keep the checkout unmounted and resolve the failure before enabling automatic mounting.

4.  If another Git repository on ZFS is available,
    run `git monochromatic-git-policy-cli doctor` from that repository while the checkout is still unmounted.
    Check the installed configuration names this checkout.
    Expect `zfs: boot-protection: pass` and a separate `checkout-mount` finding.
    The checkout path is empty at this point.
    Running Git inside it fails to find a repository.
    A repository on ext4 did not print the ZFS section in the [guest check][covered-entry].

Check again before mounting after a reimport,
restore or rollback.
A rollback to a snapshot taken before the flag was set can remove it.
Once mounted,
the checkout hides the entry.
A `boot-protection: finding: mount` then describes the limit of that read.
A successful boot or clone attachment cannot prove the hidden flag.
Use the migration rollback procedure if setup must be undone.
Never clear the flag on a mounted checkout.

Codex verified the unmounted owner repair and remount with Git `0.6.1-alpha.96`
in the [disposable guest][covered-entry] at 2026-12-13T12:35:40+00:00.
That check used an ext4 parent.
Repeat the check on the intended parent before mounting the workstation checkout.

[covered-entry]: ../troubleshooting/git-doctor-mistakes-a-mounted-checkout-for-proof-of-boot-protection.md

## The key provider the boot needs

Added 2026-11-27:
the checkout dataset is encrypted,
and `zfs mount -a` does not load a key from a file `keylocation`.
Measured in the guest of 2026-11-27:
with the key unloaded,
`zfs mount -a` exits zero and mounts nothing,
and the checkout's `keystatus` stays `unavailable`,
so a boot with no key provider comes up with no checkout,
and the gate then refuses for the checkout's own state rather than for its ordering.

Check which service,
if any,
loads the key before the boot gate starts.

```bash
# Read the system manager's unit files and loaded units.
systemctl list-unit-files 'zfs-load-key*'
systemctl list-units --all 'zfs-load-key*' 'zfs-load-key@*'
```

An installed template and the state of a running instance answer different questions.
On the disposable encrypted guest,
the global service was masked.
The test template appeared as `static` in the first listing even with no loaded instance in the second.
The checkout record does not select a key service.
`write-boot-units` leaves the key service out of the gate's `Requires=` and `After=` lines.
Running it again leaves that ordering unchanged.

For an encrypted checkout,
`doctor` asks the system manager about the service for the dataset that owns the key.
An available service can still be inactive.
Check the key and mount separately before starting the gate.
If boot does not load the key first,
load it through the machine's normal key provider before bringing the checkout up.
If the mount is unavailable,
use [the key recovery checks](#diagnose-an-unavailable-key-without-changing-the-checkout).

## Write the route's root-owned files

Use the release archive the repository lock selects.
Run the installation from the trusted checkout as the usual account.
It verifies the archive and can reuse a matching installation.
Use the actual program under `current`.
The `git` launcher on `PATH` can be the tool manager's dispatcher.

```bash
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
pants --no-pantsd run //:chromapm.install -- --frozen-lockfile
data="${XDG_DATA_HOME:-$HOME/.local/share}"
tool="$data/monochromatic-dev/toolchain/cargo-monochromatic-git-policy-cli"
bin="$tool/current/monochromatic-git-policy-cli"
"$bin" monochromatic-git-policy-cli zfs-root --version
```

Check the version against `cargo:monochromatic-git-policy-cli` in `chromapm.lock.json`.
Stop on a failed install,
missing file or version difference.
Keep the source and destination in the same shell.
Install the root program and the event link during setup,
while the route is inactive.

```bash
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
handler=/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets
sudo --non-interactive install -D --mode=0755 --owner=root --group=root "$bin" "$handler" &&
  cmp "$bin" "$handler" &&
  sudo --non-interactive ln --symbolic --force "$handler" /etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets
```

The wrapper itself runs the root modes.
Check for `zfs: handler-installation: pass` in the route report.
The root program must be executable by its owner and deny group and other writes.
Keep the ZED name as a link to the program.
[The link diagnostic][event-link] explains how to verify older builds that flag this layout.

[event-link]: ../../package/git-policy/cli/doc/doctor-and-the-installed-zed-event-link.md

See [the single program decision](../decision/cli-git-zfs-one-program-only-the-root-modes-join-the-wrapper.md).
Check the installed bytes with the words that carry no mode:

```bash
/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets \
  monochromatic-git-policy-cli zfs-root --version
```

Two files carry the route's names for a person and for root:

- `/etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc`,
  naming `cloneMounts.checkout`,
  `cloneMounts.checkoutDataset` and `cloneMounts.parent`.
  Step 8's handler answers a file that names neither dataset through its own names,
  so naming them here is the preferred reading and never the condition of the route.
- The checkout record,
  written by the wrapper's own mode rather than by hand:

    ```bash
    sudo --non-interactive /usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets \
      monochromatic-git-policy-cli zfs-root record-checkout --checkout ~/Monochromatic
    ```

  The mode proves the checkout's path,
  dataset,
  GUID,
  container and pool against the kernel,
  refuses rather than writing a name the pool does not answer for,
  and prints the GUID a later `--replace` takes when a legitimate restore moves it.
  It writes `/var/lib/monochromatic-git-policy-cli/git-worktree-clone-checkout.json`.
  It refuses before the path's dataset exists,
  so it runs after the switch at the checkout path.
  Verify the recorded identity and the mode as root and check readability as the checkout account.
  A restrictive process umask left the live record at `0600`.
  After checking the contents and root ownership,
  Codex set that record to `0644` and verified its digest again.
  A successful `zfs allow` exit also needs a readback of the actual account and scope of every grant.
  See [the local rules](../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md#workstation-activation-and-repository-tests-on-2026-12-13).

### Prepare the worktrees folder before the gate runs

Let the checkout account create its worktrees folder on the mounted dataset.
Keep any existing records under `/var/lib`.
The boot gate creates the missing store itself,
after checking the folder that holds it.
It refuses unsafe ownership,
links and permissions that allow another account to write.

```bash
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
mkdir --parents .claude/worktrees
stat --format='%F %u:%g %a %n' .claude/worktrees
```

The checkout account owns `.claude/worktrees`.
The gate checks the mounted checkout before it records that folder as `.parent`,
even when there are no clones.
It accepts the same identity on the next run.
If the identity changed,
preserve the records and investigate before any adoption.
`adopt-worktree-parent` only replaces a verified existing record.
It cannot create the first one.
Check `zfs: parent-identity: pass` with `git monochromatic-git-policy-cli doctor` as the checkout account.
Keep the configuration and checkout record owned by root and readable by that account.

### Record the checkout account's cache dataset before the first removal

This is a one-time root operation on the mounted checkout.
The wrapper needs this record before it can prepare the temporary directory for an unmount.
The installed unit writer and `record-checkout` do not write the cache record.
The [cache decision](../decision/cli-git-zfs-staging-under-cache.md) requires both the dataset source
and the inode of its mounted root.
The device number describes the mount in this boot and may change.
Keep the JSON quotes around the inode and device number in the `printf` command.
The reader requires decimal strings for both fields and refuses bare numbers.

In a trusted root Bash shell,
start in the mounted checkout owned by the account that will remove the worktrees.
Use the account database for its home directory.
On this machine the expected dataset is `zpcachyos/nosnap/user-cache`.
Confirm the approved dataset for the machine before running the block.
Do not substitute a value copied from an unverified mount.
Keep the mount and account unchanged during setup.

If a record already exists,
keep it.
Compare the recorded source and root inode with the intended dataset at the account's `.cache`.
Stop on disagreement and inspect the mounts before considering a change.
A different device number alone does not require a new pin.
For a first installation the check requires the root-owned state directory at mode `0755`.
A second attempt stops before writing a temporary file.
An interrupted installation can leave an unpublished `.cache-pin.` file.
The final move refuses to replace a record that appeared during installation.

```bash
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
(
  set -euo pipefail
  expected=zpcachyos/nosnap/user-cache
  owner=$(stat --format=%u .)
  test "$owner" != 0
  home=$(getent passwd "$owner" | cut --delimiter=: --fields=6)
  test -n "$home"
  cache="$home/.cache"
  test "$(realpath --canonicalize-existing "$cache")" = "$cache"
  test "$(stat --format=%u "$cache")" = "$owner"
  test "$(findmnt --mountpoint "$cache" --noheadings --output=FSTYPE)" = zfs
  test "$(findmnt --mountpoint "$cache" --noheadings --output=FSROOT)" = /
  test "$(findmnt --mountpoint "$cache" --noheadings --output=SOURCE)" = "$expected"
  test "$(zfs get -H -o value mountpoint "$expected")" = "$cache"
  identity=$(stat --format='%i %d' "$cache")
  state=/var/lib/monochromatic-git-policy-cli
  test "$(realpath --canonicalize-existing "$state")" = "$state"
  test "$(stat --format=%u:%g:%a "$state")" = 0:0:755
  pin="$state/user-cache-pin"
  test ! -e "$pin"
  test ! -L "$pin"
  pending=$(mktemp --tmpdir="$state" .cache-pin.XXXXXXXXXX)
  printf '{"version":"v1","kind":"user-cache-pin","source":"%s","root-inode":"%s","device":"%s"}\n' \
    "$expected" "${identity% *}" "${identity#* }" > "$pending"
  chmod 0644 "$pending"
  sync "$pending"
  test "$(findmnt --mountpoint "$cache" --noheadings --output=SOURCE)" = "$expected"
  test "$(stat --format='%i %d' "$cache")" = "$identity"
  mv --update=none-fail --no-target-directory "$pending" "$pin"
  sync "$state"
  stat --format='%u:%g %a %n' "$pin"
  cat "$pin"
)
```

The named file must belong to root with mode `0644`.
Return to the checkout account before running Git.
On 2026-12-12T08:12:47+00:00 Codex ran this procedure with the guest dataset `zfsrelease/user-cache`.
The result matched the record used by a successful removal byte for byte.
Running the same commands with the file present stopped at the existence check.
The host measurement verified the expected source,
a ZFS mount root and the checkout user's process identity.
No record was installed on the workstation.

### Diagnose an unavailable key without changing the checkout

On 2026-12-11T15:56:55-05:00 Codex checked the mount-first decision in a disposable guest.
An unmounted checkout hid its Git repository.
A diagnostic repository on another filesystem skipped ZFS checks.
A repository on a mounted ZFS dataset in the same pool reached them,
but without configured names the missing mount also hid the layout.

Keep the root-owned configuration in the setup record.
These are the names for this runbook's layout.
Preserve other entries and verify each name against the migration inventory.

```jsonc
// /etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc
{
  "cloneMounts": {
    "checkout": "~/Monochromatic",
    "checkoutDataset": "zpcachyos/ROOT/cos/home/monochromatic-git-checkout",
    "parent": "zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets"
  }
}
```

If the gate cannot prove the checkout mount,
check the key and the mount directly.
Run the diagnostic command from an accessible Git repository on ZFS with this configuration in place.
The property read works independently of that repository.

```bash
# Check the registered checkout dataset without mounting it or loading a key.
sudo --non-interactive zfs get -H -o property,value encryptionroot,keystatus,mounted \
  zpcachyos/ROOT/cos/home/monochromatic-git-checkout
git monochromatic-git-policy-cli doctor
```

The guest reported `keystatus` as `unavailable` and `mounted` as `no`.
With the layout configured,
`zfs: key: finding` named the encryption root
and `zfs: checkout-mount: finding` named the missing mount.
After the key provider loaded the key,
the checkout was mounted and the gate ran again,
both checks and `zfs: readiness` passed.
Do not initialize a repository in the exposed directory or write there while the checkout is absent.

### Compare the pool with the installed wrapper's report

Codex verified this distinction in a disposable pool at 2026-12-11T19:28:52-05:00.
For this machine's planned layout run the following from the mounted checkout.
The account needs permission to read the pool and root dataset.

```sh
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
git monochromatic-git-policy-cli doctor
zpool get -H -o value guid zpcachyos
zfs get -H -p -o value guid zpcachyos
```

The GUID in `zfs: pool: pass` must match the `zpool` answer.
The `zfs` answer belongs to the root dataset.
The worktree binding's `poolGuid` must match the pool.
The checkout record instead stores the checkout dataset's `guid` and the pool name in `pool`.
An older wrapper can report a pass while printing that dataset's GUID instead.
If the pool value is missing or differs,
stop before using the route and check the installed build and pool.
Preserve existing worktrees and their records.
[The pool identity report](../../package/git-policy/cli/doc/zfs-pool-and-root-dataset-identities.md)
shows how to check them without forcing removal.

The source of the machine readings moved out of `package/git-policy/cli/src/native/machine_route_facts/`
at 2026-12-10T02:04:26-05:00.
See `the_facts_of_this_machine_the_zfs_route_report_reads/`
under `package/git-policy/cli/src/the_doctor_report_of_your_setup/`.

## Give the startup probe its empty snapshot

Codex checked this sequence in a disposable encrypted pool on 2026-12-11T15:50:38-05:00.
The setup has to supply a private source for a real attach and detach,
as [the probe decision](../decision/cli-git-zfs-start-probe.md) requires.
Neither `record-checkout` nor `write-boot-units` creates it.
In the guest both commands succeeded without it and `start-probe` still recorded
`step attach-exclusive-create not-exercised errno ENOENT reason missing-source`.
The mounted checkout and working key alone did not enable managed attaches.

### Check the parent and any previous setup

Use the checkout's own pool.
These commands use this machine's existing `zpcachyos/nosnap` parent and the default source.
If the root configuration names a different `startProbe.dataset`,
use that dataset with its `@ready` snapshot.
The parent must exist and any encryption key it passes to the source must be available when the probe runs.

```bash
# Check the existing parent and look for the dedicated child and its snapshots.
sudo --non-interactive zfs list -H -o name,canmount,mountpoint,keystatus zpcachyos/nosnap
sudo --non-interactive zfs list -H -r -t filesystem,snapshot -o name,mounted zpcachyos/nosnap
```

Leave the parent and its other children alone.
If the dedicated child exists,
check the setup record for its origin and use the verification commands.
Stop on a missing parent,
missing key,
unknown contents or a conflicting source.
Never snapshot an existing tree to fill a missing `@ready` or replace an existing snapshot by name.

### Create a fresh source only when the child is absent

Keep it empty and unmounted.
Run the snapshot only if creation succeeded.
Also give the probe its own Sanoid section to exclude it from automatic snapshots.

```bash
# The child inherits encryption from the parent. Neither command mounts it.
sudo --non-interactive zfs create -o mountpoint=legacy -o canmount=off -o com.sun:auto-snapshot=false \
  zpcachyos/nosnap/git-worktree-probe &&
  sudo --non-interactive zfs snapshot zpcachyos/nosnap/git-worktree-probe@ready
```

Both commands should exit successfully without output.
If snapshot creation fails,
leave the new dataset unmounted and record the failure.
Resume only after verifying that this setup made the child and it has stayed empty.
Keep the source during rollback until its origin and every boot consumer have been checked.

### Check the source before loading the units

```bash
# Read the properties, the exact snapshot and the result of exercising it.
sudo --non-interactive zfs get -H -o property,value mountpoint,canmount,com.sun:auto-snapshot,keystatus,mounted \
  zpcachyos/nosnap/git-worktree-probe
sudo --non-interactive zfs list -H -t snapshot -o name zpcachyos/nosnap/git-worktree-probe@ready
sudo --non-interactive /usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets \
  monochromatic-git-policy-cli zfs-root start-probe
sudo --non-interactive cat /run/git-worktree-clone-mount-probe/result
```

Expect `legacy`,
`off`,
`false`,
`available` for encrypted storage and `no`,
then the exact snapshot name.
Read the result even when the command exits successfully.
Require `verdict passed` and a pass for every arm before counting the route as usable.
With the empty snapshot the guest passed every arm and the live gate published checkout and pool readiness.
This did not move a live checkout or test the workstation's boot.

## Write the units

The texts are built by the release code,
not retyped here.
`checkout_boot_units::install_plan` returns the whole list,
in the order a setup run writes it:

- `/etc/systemd/system/reconcile-git-worktree-clone-mounts.service`
- `/etc/systemd/system/reconcile-git-worktree-clone-mounts.service.d/zz-checkout-stop-failure-mode.conf`
- `/etc/systemd/system/zfs-mount.service.d/reconcile-git-worktree-clone-mounts-after-checkout.conf`
- `/etc/systemd/system/checkout-propagation.service`
- `/etc/systemd/system/<the checkout's mount unit>.d/10-upholds-propagation.conf`
- one `/etc/systemd/system/git-worktree-nested-<short word>-mount.service` per dataset whose mountpoint
  lies inside the checkout

The plan refuses a value a systemd line cannot carry,
and it refuses to write the propagation pair beside a gate whose text lacks `ExecReload=`:
without that line the pair's request is a restart,
which runs the gate's stop pass and unmounts every attached clone.

Each nested dataset also carries `canmount=noauto`,
which the agent sets on an existing dataset,
itself with sudo,
in the moment the owner picks for the migration:
the record's section "Who runs the checkout migration",
`doc/decision/cli-git-zfs-step-10-reach-plan-text-grants-and-migration-timing.md`,
said "at a time it chooses",
and the later record's section "The moments everything stops",
`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
gives that moment to the owner
("You pick,
I prepare"),
and what keeps `zfs mount -a` from mounting it before the gate proved the checkout.
The one this page was written for,
`zpcachyos/nosnap/vm-builder-output`,
was destroyed by the owner on 2026-11-30,
so the command is the step for a nested dataset the inventory finds,
and this host has none to run it on:

```bash
sudo --non-interactive zfs set canmount=noauto <the nested dataset the inventory found>
```

One command writes the plan where systemd reads it,
since the merge `1c060d6a13` (2026-12-04T14:09:16-05:00).
It is typed as the step that writes the checkout record is typed,
through the installed file and as root,
because it writes inside `/etc/systemd/system`:

```bash
sudo --non-interactive /usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets \
  monochromatic-git-policy-cli zfs-root write-boot-units --checkout ~/Monochromatic
```

Its `--print` answers the same texts and writes nothing,
and it refuses a file another writer left unless `--replace` is passed.
It loads nothing and enables nothing,
which is the README's own account of the mode,
and so the two commands below are not its acts,
and the host setup's record makes them the agent's too,
because its list names the boot and shutdown units,
in `doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
section "The host setup",
and in `package/git-policy/cli/README.md`,
"The boot and shutdown units,
and the one root mode that writes them".

Load the units and enable the gate:

```bash
sudo --non-interactive systemctl daemon-reload
sudo --non-interactive systemctl enable --now reconcile-git-worktree-clone-mounts.service
store=/var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities
stat --format='%F %u:%g %a %n' "$store" "$store/.parent"
```

On a fresh store expect root ownership,
mode `755` on the directory and `644` on its parent record.
Check the version line in `$store/.parent` and each slot record.
For a fresh version 3 record,
compare its last field with the checkout dataset GUID from `zfs get -H -o value guid` on that dataset.
Use the checkout dataset for the parent and for the slot beneath a clone.
A mounted clone hides that slot.
A matching live mount and GUID can account for a change of device alone.
The inode,
owner,
mode and both access lists must still agree.
Keep the root records in place.
A version 2 record lacks that proof and still requires its original device number.
If the numbers differ,
keep the clone unmounted and [inspect the recorded and live evidence][renumbered-checkout].
Never copy the current GUID into an old file or delete a record to make the gate pass.

[renumbered-checkout]: ../troubleshooting/git-zfs-worktree-mount-refused-after-the-device-number-changes.md

An older gate can start without leaving a parent record.
If that happened,
verify the installed release and read the gate's journal before adding a worktree.

Do not start the propagation service by hand:
the mount unit's `Upholds=` starts it,
and an enabled copy would run at a boot whose checkout may not be mounted at all.
The provider drop-in asks the gate for a reload after `zfs mount -a`,
including a provider started by something other than the boot,
which is the trigger a key-load event before the checkout cannot give.

Read what the manager loaded,
rather than trusting the files:

```bash
systemctl show --property=TimeoutStartUSec,TimeoutStopUSec,DropInPaths,CanReload \
  reconcile-git-worktree-clone-mounts.service
systemd-analyze verify /etc/systemd/system/reconcile-git-worktree-clone-mounts.service
```

The verify command reports one line for the propagation pair on a machine whose mount unit systemd
learned from the mount table (`Unit <escaped checkout path>.mount not found`);
that is an artifact of verify having no live manager,
and the pair resolves once the mount unit is loaded.
Any other line is a finding.

## Start event delivery in the chosen window

The [host setup decision](../decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md)
assigns the agent this step after the owner chooses cutover.
The agent records commands,
output,
and the undo in the cutover log.
Keep the daemon in its original state until the checks in the guest and on the installed scripts pass.

1.  Read `systemctl cat zfs-zed.service`,
    `systemctl is-enabled zfs-zed.service`,
    `systemctl is-active zfs-zed.service` and the existing links for `zed.service` and `zfs.target`.
    Inspect `/etc/zfs/zed.d`,
    resolved programs,
    their ownership,
    `zed.rc` and the loaded `zed` profile.
    Recheck any change against the guest before starting it.
    Keep another consumer's daemon running if it was already running.
2.  With the hook in place and the route ready,
    start from the recorded disabled,
    inactive state with `sudo systemctl enable --now zfs-zed.service`.
    Check enablement,
    activity,
    the running process's AppArmor label and the journal.
    Confirm a disposable `git worktree add` receives a matching fresh mount receipt.
    Match the reported mount,
    source and path against `findmnt` and check removal through the wrapper.
    Check the audit log for the handler and packaged scripts.
3.  If startup or delivery fails,
    keep the failure evidence and restore the initial states separately.
    For the verified disabled,
    inactive baseline,
    run `sudo systemctl disable --now zfs-zed.service`.
    Recheck both states and both links.
    For a changed baseline undo only changes made in this window.
    Leave an unresolved worktree and its evidence for recovery.
    Do not stop `zfs.target`.

### Daemon rollback in the guest at 2026-12-13T17:52:07+00:00

Codex reproduced a daemon that was active and enabled while AppArmor denied the handler's execution.
Disabling it removed both links,
returned it to inactive and left `zfs.target` active.
With access restored,
the process ran under `zed (enforce)`.
The published client created `zed-restored-delivery`,
the handler reported mount 314,
and `findmnt` confirmed that private clone at the requested slot.
The workstation remained disabled and inactive.
At 2026-12-13T19:58:53+00:00 Codex verified the installed scripts against the guest and loaded
[the permanent local profile][event-policy-record].
The workstation was still disabled and inactive at that check.
The later [workstation cutover](#workstation-cutover-on-2026-12-13) verified delivery with ZED enabled.
Review the installed scripts and current local rules again after an update.

[event-policy-record]: ../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md#permanent-rules-for-the-installed-event-scripts-at-2026-12-13t1958530000

## After the boot

A reboot is the owner's act,
never this page's,
because it ends every session and the desktop
(`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
"The moments everything stops").
After a reboot,
read the order and check the startup probe as well as readiness and propagation.

```bash
journalctl --boot --unit=reconcile-git-worktree-clone-mounts.service --unit=checkout-propagation.service
sudo --non-interactive cat /run/git-worktree-clone-mount-probe/result
cat /run/git-worktree-clone-mount-readiness/result
cat /run/git-worktree-clone-mount-propagation/result
```

The gate's start bound is `5min` and its stop bound `1min`,
the owner's numbers,
which plan step 22 replaces with measured ceilings.
A start that failed its stop pass leaves the stop line prefixed with `-`,
so a shutdown reports the unmount refusal and still ends.

### When the active journal is hidden by the ZFS mount

Use the normal event query first.

```bash
journalctl --boot --identifier=monochromatic-git-policy-cli _UID=0 --no-pager
systemctl show --property=ActiveEnterTimestampMonotonic systemd-journal-flush.service var-log.mount
findmnt --mountpoint /var/log --output SOURCE,FSTYPE
```

An empty result cannot establish that no event reached the handler.
On the [first workstation boot](#first-workstation-reboot-on-december-15) the system journal reported `-- No entries --`.
The flush completed 30,968,064 microseconds after boot.
The ZFS mount over `/var/log` appeared at 31,883,031.
Journald still held its open file on device 32 while the same visible pathname led to device 62.

If those symptoms recur with a separate log dataset,
this read-only check uses the current system journal that the daemon has open.
It restricts the query to root's Git events for this boot.
Run it only on this workstation with access to the system journal.
It stops if the daemon or its single active system file cannot be identified.

```bash
pid="$(systemctl show --property=MainPID --value systemd-journald.service)"
sudo --non-interactive /usr/bin/python3 -I - "$pid" <<'PY'
import os
from pathlib import Path
import subprocess
import sys

pid = int(sys.argv[1])
assert pid > 1
daemon = Path("/proc") / str(pid)
assert (daemon / "exe").resolve().name == "systemd-journald"
machine = Path("/etc/machine-id").read_text().strip()
journal = Path("/var/log/journal") / machine / "system.journal"
active, = (entry for entry in (daemon / "fd").iterdir() if os.readlink(entry) == str(journal))
with active.open("rb") as stream:
    file = os.fstat(stream.fileno())
    assert file.st_uid == 0 and stream.read(8) == b"LPKSHHRH"
    print("Active and visible device numbers", file.st_dev, journal.stat().st_dev, flush=True)
    stream.seek(0)
    subprocess.run([
        "/usr/bin/journalctl", "--file=/proc/self/fd/0", "--boot",
        "--identifier=monochromatic-git-policy-cli", "_UID=0",
        "--no-pager", "--no-hostname", "--output=short-iso-precise",
    ], stdin=stream, check=True)
PY
```

The first read recovered 161 entries on systemd 262.2.
Eleven included `step=clone-name`.
A repeat found the same entries followed by newly logged events.
The query cannot recover entries from a file that has already rotated away.
It leaves the mount,
journal settings and running services alone.
Save the relevant entries before any logging maintenance.

## Check dependency repair before relying on a clone

Keep the pnpm store in the account's home and preserve the matching registry metadata cache.
See [offline verification](../troubleshooting/pnpm-offline-verifier-metadata-mirrors.md) for the missing inputs.
Wait for the worktree's named `relink` record to reach `done` and check the worktree's own package links.
A normal import can succeed using the original checkout's dependency.
The [registry check][offline-clone] shows how to distinguish them and how to recover from a missing mirror.

[offline-clone]: ../../package/git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md

## Deployment checks and guest evidence

The [empty directory and rollback test][covered-checkout] at 2026-12-13T16:53:19+00:00
used a separate account on an encrypted home dataset.
Its checks replace the old test that ran Git in the exposed original directory.
The workstation passed its [first boot checks](#first-workstation-reboot-on-december-15) on December 15.

Codex repeated the migration and rollback on 2026-12-11T20:23:48-05:00.
The migrated checkout passed the pool,
checkout record,
handler installation and service unit checks.
The unmounted read passed the immutable entry check.
The [guest record][migrated-guest] lists the other findings and what the rollback restored.

[migrated-guest]: ../../package/git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md

Run in a throwaway guest on 2026-11-27 by plan step 19's own round
(`package/git-policy/cli/e2e/zfs-step-19-guest.ts`):
the migration and its rollback on a disposable layout,
each step's command and output kept in that run's logs;
the install plan written at the paths systemd reads,
each unit file parsed by the guest's own `systemd-analyze verify`,
and every drop-in read back from the guest's manager;
the immutable entry's verdict against a real folder carrying the kernel's flag on a real dataset,
with the account's own refused rename and removal beside it;
the `snapdir=disabled` set on both datasets and the clone that inherits it;
and a reboot of the guest with the plan installed,
and three boots whose import,
key and checkout mount did not happen,
where nothing attached and no mountpoint folder appeared in the home underlay.

What the boot arms showed:

- The plan's files written where systemd reads them,
  the gate enabled and the guest rebooted,
  the manager starts the gate,
  its `ExecStartPre` runs the start probe,
  and a probe that cannot prove the route refuses the whole reconciliation:
  the gate ends `failed` with `Result=exit-code`,
  no readiness record is published for that boot,
  the nested dataset's unit stays `inactive`,
  no nested dataset is mounted,
  and no mountpoint folder appears under the checkout path in the home underlay.
  That is the plan's "fail a prerequisite,
  assert no nested dataset attaches or creates mountpoint folders in the home underlay" arm,
  run against a real manager (the step 19 guest of 2026-11-27,
  `STEP19-BOOT read expect=failed gate=failed ... nested-mounted=false underlay-folder=false`).
- The same boot also ran `ExecStopPost`'s `shutdown-unmount`,
  which refuses in words that name plan step 19,
  so the journal of one boot carries both an undone start and an undone stop.
- `zfs-root shutdown-unmount` runs its built pass in this release,
  and `worktree_clone_mount_handler/shutdown_unmount_mode.rs` calls `run_the_pass` there,
  so a real shutdown read it:
  one guest booted,
  then shut down under a live manager with two clones,
  an idle one and one a process still held,
  and the reading stands at:
  `package/git-policy/cli/doc/the-step-19-stop-line-runs-the-pass-in-a-real-shutdown.md`,
  merged `26ab6378ac` (2026-12-06T05:50:12-05:00):
  `STEP19-STOP stop-lines=3` counts the stop lines that ran,
  `STEP19-STOP idle=unmounted` and `STEP19-STOP busy=held` say what each clone did,
  and `STEP19-STOP counts=2-1-1-0` totals them.
- The arm that expects an idle clone attached again after a reboot has run.
  The guest of the Ubuntu recipe boots its own packaged ZFS module
  (2.2.2),
  because `modprobe` searches `kernel/` before the `extra/` folder
  which the recipe installs the release it built into,
  so the route's compatibility gate refuses that boot and nothing attaches.
  The module the arm waited for is the one the route's releases are built against,
  and one guest booted it:
  `package/git-policy/cli/doc/the-step-19-boot-arm-reboots-the-guest-and-boots-the-built-openzfs.md`,
  merged `13328452d3` (2026-12-05T02:29:10-05:00).
  Its line `STEP19-BOOT clone-attached=…` follows a boot that read `expect=healthy`,
  and there the gate attached the idle clone at the slot the driver named.

### Remaining checks on the workstation

- `boot-reconcile` and the default sweep run the propagation step (`checkout_propagation`) at their head
  (`worktree_clone_mount_handler/propagation_step_before_a_sweep.rs`),
  which makes a private checkout shared before it reconciles a clone mount,
  so an old checkout changes over at the next root run or boot.
  [The shared-propagation step, reached by both sweeps](../../package/git-policy/cli/SPEC.md#the-shared-propagation-step-reached-by-both-sweeps) in `SPEC.md`
  states every check and state the step reports.
  Its kernel half is the arm in a throwaway guest
  (`propagation_guest_arms_tests.rs`,
  driven by `package/git-policy/cli.e2e/src/bin/check_guest_propagation.rs`),
  which is also the measurement the accepted design asks of the provisional systemd trigger:
  whether it sees a replacement typed by hand and whether it loops.
  That measurement's numbers are recorded,
  in `doc/planning/cli-git-zfs-private-propagation-guest-measurements.md`,
  and whether the trigger stays is still the project's to decide,
  which neither that page nor this one does.
- The [release checks][event-checks] covered ZED restart,
  an unrelated event,
  overlapping sweeps,
  stale receipts and pending removal in a disposable guest.
  A separate test of the ordering used the test binary with real ZED and a stand-in for the sweep body.
  Check the workstation's `/etc/apparmor.d/local/zed` and delivery here before relying on it.
  Use `journalctl --boot --identifier=monochromatic-git-policy-cli _UID=0` for decisions.
  Read `journalctl --boot --unit=zfs-zed.service` for ZED's starts and stops.
  A decision can lack a service field.
  Compare the dataset and time of the change to the handler's report.
- See [the workstation record](#workstation-cutover-on-2026-12-13) for the live deployment.
  Preserve both recovery sources and recheck the boot evidence when the owner next reboots.

[event-checks]: ../../package/git-policy/cli/doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md

## A removal whose holder only keeps a copy of the mount

A removal without `--force` whose fresh scan after the unmount finds only holders that keep a copy of the clone's mount,
and no task using a file or a working folder in it,
removes the worktree folder and Git's entry at once.
The clone stays unmounted and its destruction is owed in a plan keyed by the clone's GUID.
The removal prints one line saying the space is freed later and what it waits for,
and `git monochromatic-git-policy-cli doctor` lists the clone's name,
its `used` size,
who holds it and since when.
The commit service destroys the clone once the last copy of the mount is gone,
or a later wrapper command does when the service is gone,
and the boot unit leaves such a clone unmounted
([the plan's head and who takes it up](../../package/git-policy/cli/SPEC.md#which-states-a-removal-passes-without-a-force) in `SPEC.md`).
Such a removal cannot be cancelled,
and the cancel command says so.
A new worktree of the same name can be a clone again while the old clone is still owed.
A holder with an open file,
a working folder,
its root or a mapped file in the clone still cancels the removal as before,
and `--force --force` is unchanged.

## The release that unmounts at the slot

### Whether the part that runs as root changed

Before replacing root's copy,
ask whether the source files root's modes reach changed between the version root's copy runs and the new release:

```sh
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
pants --no-pantsd run //package/git-policy/cli:native.release.root-part -- <from version or commit> <to version or commit>
```

It exits 0 when it prints that no file root's code can reach changed.
It exits 1 and names the files when root's code reaches a changed one,
or when the code of another package of this repository that root's code uses changed.
It exits 2 when it cannot say,
for example when the folders root's code starts in are not there.
It does not compare `Cargo.lock`,
the compiler version,
or the version requirements of outside libraries in the manifests of packages root's code uses,
and its output says so.
Replace root's copy only when it names a file
([the owner's answer](../decision/owner-answer-of-2026-12-30-on-version-153-and-the-part-that-runs-as-root.md)).

The release whose removal unmounts a clone at its slot needs the checkout's mount shared.
The [standing authorization for Codex][handler-authorization] covers replacing the root handler
after the account has installed the published release.
For a routine handler update stop after step 2.
Ask before changing boot units or mount settings.
With about twenty worktrees mounted,
none of these unmounts or removes a worktree.

Root's own copy comes before the mount change and the boot units.
While `/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets` is older than this release,
every root run and every boot makes the checkout private again,
so the mount change and the unit rewrite do not last.
Read both versions with the words that carry no mode:

```bash
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
data="${XDG_DATA_HOME:-$HOME/.local/share}"
bin="$data/monochromatic-dev/toolchain/cargo-monochromatic-git-policy-cli/current/monochromatic-git-policy-cli"
handler=/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets
"$bin" monochromatic-git-policy-cli zfs-root --version
"$handler" monochromatic-git-policy-cli zfs-root --version
```

The second line is root's copy.
If it names a release older than `0.6.1-alpha.110`,
that copy is the cause when `doctor` or a clone attach says the checkout is not a whole shared mount,
and the cure is replacing root's copy first,
not `mount --make-shared` alone.

The `zed` AppArmor profile comes with it.
Root's program runs inside that profile when ZFS events call it,
and it needs a line that allows the unmount at the worktree:

```apparmor
# /etc/apparmor.d/local/zed
  umount fstype=zfs ~/Monochromatic/.claude/worktrees/[a-z0-9]*/,
```

Load it with `sudo --non-interactive apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/zed`.
Without it a removal ends with `cancelled`,
root's journal says `step=unmount` and `Permission denied (os error 13)`,
and the request stays open:
loading the line later unmounts every worktree whose removal was refused meanwhile.
`git monochromatic-git-policy-cli cancel-worktree-removal -- <slot>` brings each mount back,
and the ordinary removal works after that.

1.  Install the release:
    `pants --no-pantsd run //package/git-policy/cli:native.install -- <version>`.
    This exchanges the account's installed executable and the commit service's copy atomically
    and updates `chromapm.lock.json`;
    it does not replace root's copy under `/usr/libexec`;
    running worktrees and their mounts are untouched.
    Omitted:
    the account keeps the previous release's program and none of this release's add or removal changes are in use.
2.  Install the account's verified release under a temporary name in the handler's directory.
    Compare before and after the rename.
    Rely on ZFS snapshots for recovery and make no manual backup.
    Run the block only after both version commands have identified the expected releases.

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    (
      set -eu
      exchange="${handler%/*}/.exchange-${BASHPID}"
      test ! -e "$exchange"
      test ! -L "$exchange"
      sudo --non-interactive install --mode=0755 --owner=root --group=root "$bin" "$exchange"
      sudo --non-interactive cmp "$bin" "$exchange"
      sudo --non-interactive mv --force "$exchange" "$handler"
      sudo --non-interactive cmp "$bin" "$handler"
      "$handler" monochromatic-git-policy-cli zfs-root --version
    )
    ```

    The last line must name the release `"$bin" ... zfs-root --version` names.
    Omitted:
    the old root copy keeps making the checkout private on every root run and boot,
    undoing the mount change below,
    and a removal still finds the checkout private.
3.  Rewrite the installed boot units as root:
    `sudo --non-interactive "$handler" monochromatic-git-policy-cli zfs-root write-boot-units --checkout ~/Monochromatic --replace`.
    The mode needs root:
    as an account it exits 2 and writes nothing.
    It rewrites only the files whose text differs from this build's plan;
    on the rehearsed setup that was one file,
    `/etc/systemd/system/checkout-propagation.service`,
    whose description changed from private to shared propagation.
    Omitted:
    the installed unit files keep the old description until the next rewrite or boot setup;
    their commands are unchanged,
    so no mount changes and the next root run still repairs the checkout.
4.  Reload the manager:
    `sudo --non-interactive systemctl daemon-reload`.
    This makes the manager read the rewritten files;
    it stops and starts nothing.
    Omitted:
    the manager keeps the old unit text loaded until the next reload or boot;
    the running gate and propagation service keep working.
5.  Make the checkout and every mounted clone beneath it shared:
    `sudo --non-interactive mount --make-rshared ~/Monochromatic`.
    This changes one mount subtree,
    the checkout and about twenty clone mounts,
    in one call.
    No file changes,
    no mount moves
    and no worktree is removed;
    each mounted worktree keeps working.
    New namespaces and programs restarted after this receive copies that follow the host's unmounts;
    a program already running with an old private copy keeps that copy until it is restarted.
    Omitted:
    the next root run's propagation step makes the checkout shared by itself,
    and the next boot does too,
    but the clone mounts already beneath it stay private until they are remounted or the machine reboots,
    and old copies in running programs keep stopping their removals until the program restarts.

### Restore the handler

Use a readable pre-update ZFS snapshot of the root dataset.
Check that the file at the handler path inside that snapshot answers the expected version.
An hourly snapshot may already have expired.
The toolchain may also retain the verified previous release in a version directory beside `current`.
If necessary obtain that release through the package's release installer.
For a handler-only restore set `bin` to the verified executable and repeat step 2.
Stop after comparing the file and reading its version.

### Reverse the original mount migration

The boot and mount commands are only for a separately authorized reversal of the original cutover.
Restore the pre-cutover handler first.

```bash
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
handler=/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets
"$handler" monochromatic-git-policy-cli zfs-root --version
sudo --non-interactive "$handler" monochromatic-git-policy-cli zfs-root write-boot-units --checkout ~/Monochromatic --replace
sudo --non-interactive systemctl daemon-reload
sudo --non-interactive mount --make-rprivate ~/Monochromatic
```

[handler-authorization]: ../decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md

In the guest rehearsal the way back restored the old five unit files byte for byte,
made the checkout and its clones private,
and left every remaining worktree answering with its uncommitted work intact.

The rehearsal ran on 2026-12-17 in a throwaway Ubuntu 24.04 guest with OpenZFS 2.4.4
against the published `0.6.1-alpha.106` and `0.6.1-alpha.110` archives,
and its verdict was `SAFE`.
The four commands left the checkout and every mounted clone shared while the worktrees kept working.
`write-boot-units --replace` as `ubuntu` exited 2 and wrote nothing,
and as root it changed only `/etc/systemd/system/checkout-propagation.service`.
The reboot kept the new root copy,
the shared mounts,
and the dirty worktree's uncommitted work,
and a new worktree added afterwards mounted shared.
The guest needed the source-built ZED's own zedlet folder and a user-cache pin;
the workstation's packaged ZED reads `/etc/zfs/zed.d`
and its cache pin is already recorded.
