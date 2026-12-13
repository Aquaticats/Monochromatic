# Git wrapper and shadow integration on 2026-12-11T16:05:28-05:00

## Verify the published first observation change at 2026-12-13T14:34:40+00:00

Codex checked the signed release commit `7c4c933686` and [the GitHub release of 0.6.1-alpha.97][git-observation].
The release workflow started before the project adopted [the release timing rule][when-release].
A successful `gpc-publish-crate` job can skip publication.
The release log confirmed that this alpha skipped crates.io.
Both GNU Linux archives passed their native smoke steps,
the published checksums and the GitHub attestations for the source commit and `cargo-publish.yml`.
The lock entry in `dcb453778d` matched the output of the resolver in a clean checkout byte for byte.
The working checkout kept its separate `rumdl` change.
The global and repository installs each replaced one tool with no failures.
Both commands reported the published version and their executable bytes matched the x86-64 download.

In the guest with 4,097 children,
Codex repeated all six orders with the two published Git wrappers.
The `.97` executable took 0.621 times as long as `.96` (0.619 to 0.644).
Repeating `.96` gave 1.002 (0.991 to 1.026).
The charged time ratio was 0.617 (0.615 to 0.640) against 1.003 (0.990 to 1.027) for the repeat.
Both listed children with 4,097 calls and the separate statistics calls fell from 4,101 to five.
The result digest matched the candidate comparison across all 4,096 reached entries.
The mount ID and the external records stayed unchanged.

### Compare the parent at and below the listing limit

Codex moved two unmounted test children under a third in sequence,
checking dataset IDs before and after each move.
With 4,096 direct children both releases reported the exact total.
Each made 4,097 listing calls.
With 4,095 children both reported that exact total in 4,096 calls.
In those cases the separate statistics calls fell from 4,101 and 4,100 respectively to five.
The action and reason for every child agreed between the releases.
One worktree remained attached and all siblings without a clone origin were refused.
An empty timing series broke the counts-only script after the first comparison.
The repaired check repeated that comparison and verified the unchanged records and mount ID in both cases.

With 4,097 children and the allowance already spent,
`.97` held a parent event,
answered an unanswered clone with a done receipt and held the duplicate request.
An expired record let the next parent event through.
That event completed and spent the new allowance.
The doctor report distinguished the spent and expired states.
These were manual events in a disposable guest.
They did not change the workstation's root handler or mount policy.

On the workstation the installed program answered `git --version` as `.97`.
The service socket still belonged to `.96` after installation.
The next commit through the wrapper replaced that service.
Codex matched the executable of the process listening on the socket to the archive with SHA-256.
The service answered `git monochromatic-git-policy-cli service status`.
Owner review remains open.

[git-observation]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.97
[when-release]: ../../../../AGENTS.md#when-to-release

## Use the first observation returned by OpenZFS at 2026-12-13T14:20:30+00:00

Codex compared the installed `0.6.1-alpha.96` wrapper with the optimized build from `e3af42e5e0`.
See [the sweep's checks](../SPEC.md#the-sweeps-checks) for the listing and the later claim checks.
Pi used DeepSeek through Synthetic to write the regression test in `0dd2d890ed`.
With that test on `4e6c65d50b` the counter reported one identity call when the test expected none.
With `8d0c08590a` merged with the test,
the reader still queried the pool once if the listing carried no observation.
The listed observation answered the same decision with no extra query.

The matched nextest archives were built on an OVH worker and replayed in user namespaces on the host.
All 42 listing and sweep tests passed.
They include a change during a claim and another read after its release.
In a separate selection 149 lookup and removal tests passed.
The filter for `sweep_intent_read_again` matched no test of its own.
Its claim cases are in `sweep_one_clone::tests` in the first selection.
Clippy with test switches passed.
The [Dylint compiler error][listing-closure] still leaves the closure check open.

### Compare sweeps in the OpenZFS guest

Codex invoked the event handler with the same parent and slot in the disposable OpenZFS 2.4.4 guest.
Each comparison interleaved the shipped binary,
a copy of the same command and the candidate in all six orders.
Private mounts isolated the receipts and the charge record.
Every event began with no charge.
Ratios compare elapsed time to the shipped command in the same group.
Each reported median comes with the minimum and maximum.
Separate `strace` runs counted the calls to the ZFS device.
The checks compared the summary and every reached child's result byte for byte.
The original mount ID and the saved checkout and receipt checksums stayed unchanged.

- With one attached worktree the listing made two calls including the end of the list.
  The separate statistics calls fell from six to five.
  Elapsed time was 0.995 times the original (0.846 to 1.122).
  Repeating the original gave 0.945 (0.770 to 0.980).
- Adding an unmounted sibling without a clone origin left three listing calls and reduced statistics calls
  from seven to five.
  The same sibling was refused.
  The candidate ratio was 0.996 (0.692 to 1.326) and the repeat was 0.974 (0.738 to 1.081).
  Neither of the short cases establishes an elapsed time improvement.
- With 4,097 children the handler reached 4,096.
  One worktree stayed attached and 4,095 siblings were refused for lack of a clone origin.
  Both builds made 4,097 listing calls.
  Separate statistics calls fell from 4,101 to five.
  The candidate took 0.623 times as long (0.617 to 0.640) and the repeat took 0.997 (0.984 to 1.001).
  The charged time ratio was 0.620 (0.614 to 0.637) against a repeat of 0.998 (0.985 to 1.002).
  Both passes spent the one second allowance and finished.

ZED was stopped in the disposable guest while Codex created the large set and drove those events manually.
The entries in that set mostly exercise refusal before taking a claim.
The comparison says nothing about the elapsed time for thousands of valid attachments.
Owner review remains open.

[listing-closure]: ../../../../doc/troubleshooting/dylint-linting-call-to-declare-lint-misses-the-trailing-comma.md

## Sweep allowance from the first charge at 2026-12-13T11:56:43+00:00

The project chose one second of completed sweep time per minute from the first charge.
A general event after the allowance is spent leaves the work marked.
At expiry the next eligible event can run.
There is no idle timer.
A pass that has already started finishes even if it exceeds the allowance.
An unanswered clone request can still get through and its work counts.
The 30 second ceiling for a Git command's retry through the commit server is separate.

Codex checked the configuration and the full route report with nextest on OVH.
Both tests failed with the limit inactive at `a6daa3864c`.
The 29 selected tests passed at `8b732f82da`,
including a general event held just before expiry and admitted at the exact boundary,
the exception for an unanswered request,
the charge for a refused pass,
the record checks and the report.
Only the wrapper crate recompiled for the selected run.

### Check the released event handler at 2026-12-13T12:20:44+00:00

Codex ran the handler from [Git 0.6.1-alpha.96][git-96] in a private guest namespace.
The fixture supplied a spent window and a separate expired one.
The window ages were inputs to the check.

- A general event with 1,000 milliseconds already charged returned 2 and left the mark.
- The unanswered request ran,
  wrote its receipt and raised the charge to 1,003 milliseconds.
  Repeating the event with its answer present returned 2 and kept the charge.
- The next eligible event with an expired window ran and recorded 3 milliseconds.
  The report showed 997 milliseconds remaining.
- The external receipt,
  sweep state and saved files kept their checksums.

[git-96]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.96

Codex's verification record is unapproved.
It records integration and checks in a disposable environment.
The owner decides on release qualification and the time to move the checkout.
[The decisions](../../../../doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md)
give the intended behavior.

## Verify the published snapshot recovery on 2026-12-12T11:49:41+00:00

Codex checked [Git 0.6.1-alpha.73][published-retry] from `fcb79252eb` in release run `48969199344`.
It includes the [origin retry][origin],
[hold count][holds],
[timestamp][clock],
[mounted slot][slot] and [removal permission][permission] changes.
The release used the four version files generated after `f53675c1ae`.
The release review request reached the Sonnet quota.
The full wrapper suite has not passed on this exact revision.

### Check the published binaries

The release metadata and hash file matched the SHA-256 of both Linux archives.
The binaries were ELF machines 62 and 183 for x86-64 and ARM64 respectively.
Only the x86-64 binary ran here.
The copy in the workstation installation and the copy transferred to the guest matched the extracted file.
The repository lock at `1c82cb7425` changes only the Git entry and digest.
The separate global update kept the other 59 tool entries.
The local frozen install followed the concurrent working lock,
including its change to `rumdl` from `0.4.1` to `0.4.2`.
It installed two tools,
kept 67 and failed none.
The help and alias checks matched Git and the invalid option returned 129 with the same error.
The registrations remained unchanged.

### Reproduce the request on the encrypted guest

After the [outer package upgrade][upgrade],
the kernel booted from a verified copy of the exported checkout.
The installed startup service was still from the preceding release.
Codex ran the published `.73` wrapper as the unprivileged account.
On an ordinary hold with deferred destruction off,
doctor identified one hold without changing the record.
The first list reported the new reason,
the alias repeated the list quietly and both outputs matched native Git byte for byte.
With the hold released,
doctor named the eligible snapshot.
The preview kept both snapshot and record.
The next successful add reclaimed that snapshot and kept its own clone mounted.
The tracked and ignored file checksums matched.
Doctor reported the underlying slot as hidden.

Withdrawing only descendant `destroy` from the clone container stopped removal with status 1.
The clone was unmounted.
The snapshot and clone identifiers and the plan survived.
Doctor named the missing grant without changing the plan.
After restoring that grant the same account finished the same removal.
No clone,
snapshot or plan remained.

Reusing the same slot kept its protected root record.
The add declined a new clone and made an ordinary Git checkout with matching files.
The account removed that checkout and Git listed only the original one.
The pre-removal report had still invited the reader to use the mounted clone.
Doctor had also advised making the missing folder without explaining that the record prevents a replacement clone.
These observations concern the messages.
Neither changes what the startup service trusts.

[published-retry]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.73
[holds]: ../../../../doc/troubleshooting/git-zfs-ordinary-hold-mistaken-for-a-free-origin.md
[clock]: ../../../../doc/troubleshooting/git-zfs-retry-timestamp-refused-by-its-reader.md
[upgrade]: ../../../../doc/troubleshooting/unattended-upgrade-restarts-a-test-kernel-without-its-virtiofs-server.md

## Check the published wrapper on 2026-12-12T10:33:19+00:00

Commit `970a3037e5` published [Git 0.6.1-alpha.72][published-probe] in run `48962253347`.
The release includes the [change to the startup probe][timeout].
Commit `ed23b11978` passed both Clippy tasks and the 39 selected tests in Kubernetes.
The run before the variable rename passed 460 selected tests at `d2fe36ef89`.
The experiment at `dadafa8b6f` failed the rule against changing the working directory.
Commit `1930566c5a` replaced it with directory handles before publication.
An Ubuntu VM hosted the CachyOS guest under KVM.
The installed tool ran inside CachyOS.

Codex checked each Linux archive against its GitHub digest and checksum file.
The ELF headers identified x86-64 and AArch64.
Only x86-64 ran.
The frozen install changed one tool and left 68 unchanged.
Commit `d2b7cb93ad` contains the generated Git update alone.
Both the global executable and the repository launcher reported the release.
The help and invalid option checks matched Git and the Git registrations stayed intact.
The final Claude Sonnet review attempt hit the weekly usage limit.
Release qualification remains open.

### Verify a worktree across a cold boot

The installed binary recorded a new encrypted checkout and wrote its startup files.
With no delegation the add named six missing grants.
The identity store kept its parent alone,
the clone container remained empty and Git listed only the checkout.
After the named grants,
the unprivileged add created a clone.
The startup service stopped and detached it.
Codex exported the pool and booted from that image.
The probe passed once at 10:28:44 UTC.
Before a call to Git or a retry,
the worktree was on its own encrypted ZFS clone.
The checkout and the parent retained device 55 and their original inode numbers.
The clone GUID,
the root records,
the binding and all five unit files matched.
The tracked file and ignored cache file matched their initial checksums.

On the older checkout the probe passed once at 10:33:19 UTC.
The service [refused the changed device][device] and kept the records.
These checks did not move the workstation checkout.

### Check removal and recovery

With only the add permissions,
the head destroy failed with `errno 1` after unmount.
Granting only descendant `destroy` under the clone container let the retry finish that removal.
The checkout snapshot remained with a blocked record.
With the full nine grants the next add and removal succeeded and reclaimed their own snapshot.
The old snapshot and its record remained through `list`,
`add` and `remove`.
The mounted slot also drew a `slot-identity` finding.
The checks exposed [misleading permission advice][permission],
[an unreclaimed origin][origin] and a [mounted slot finding][slot].

[permission]: ../../../../doc/troubleshooting/git-zfs-removal-suggests-a-holder-for-a-permission-error.md
[origin]: ../../../../doc/troubleshooting/git-zfs-worktree-commands-leave-a-recoverable-origin-snapshot.md
[slot]: ../../../../doc/troubleshooting/git-zfs-doctor-calls-a-mounted-clone-folder-misplaced.md

[published-probe]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.72
[timeout]: ../../../../doc/troubleshooting/git-zfs-start-probe-timeout-reports-no-step.md
[device]: ../../../../doc/troubleshooting/git-zfs-worktree-mount-refused-after-the-device-number-changes.md

## Check diagnostics on the encrypted checkout on 2026-12-12T09:54:15+00:00

The [probe timeout](../../../../doc/troubleshooting/git-zfs-start-probe-timeout-reports-no-step.md) and the
[device change](../../../../doc/troubleshooting/git-zfs-worktree-mount-refused-after-the-device-number-changes.md) each blocked an unattended boot.
Codex checked both refusals on a real disposable checkout.
The check of the library's published names also caught a method exposed by `8eeaf7b8bd`.
Commit `25a4e0d7ef` kept `Bus::unit_file_is_available` within the crate.
The public list and the test that compares it with the library stayed intact.

At `4edf28c304` the Kubernetes run passed 618 of 624 tests.
The six cases that required user namespaces or Btrfs passed separately
on the encrypted Btrfs filesystem at `dadafa8b6f`.
That result covers the selected checks across the environments.
The full package suite has not run on this revision.
The Clippy runs rejected the repeated test variable names.
Commit `b26d030d51` renamed them.
The worker's new scan and the corrected lint run still need verification.

## Verify the published Git wrapper on 2026-12-12T09:25:20+00:00

GitHub verified the signature of the release commit `237280af7b`.
The [GitHub release][git71] published the Linux builds of `0.6.1-alpha.71`.
The release job skipped publication to `crates.io`.
Codex compared both archives with their separate checksums and GitHub digests.
Both target names matched the ELF machine fields.
Only the build for `x86_64` ran here.
The lock update in `4d5c5dde39` changed the Git wrapper alone.
The frozen installation replaced one tool and kept 68.
Both the global and checkout commands reported `0.6.1-alpha.71` with Git `2.56.1`.
The toolchain check verified the digest of the lock covering 69 tools.

The [help comparison](../../../../doc/troubleshooting/git-worktree-add-help-reports-a-missed-copy.md)
includes the released binary.
The [service checks](../../../../doc/troubleshooting/git-zfs-doctor-boot-units-in-the-encrypted-guest.md)
include a real system manager in the guest.
A fresh add through the release mounted the intended clone.
The committed file and ignored cache file matched the checkout by SHA-256.
Ordinary removal deleted the clone and its origin snapshot.
Reusing the name with a lock and a reason used the ordinary Git route without changing the dataset or snapshot inventory.
The retained root records and cache pin matched their original hashes.

A separate live clone reattached after the service restarted and after a new guest kernel booted with manual import.
The ordinary removal after that boot passed too.
The cache had device 63 where the pin held 64.
The [mount order check][device-change] found a different result when the checkout itself changed device.
That blocked migration with legacy records.
The [device check][device-change] records the release that accepted the same dataset with version 3 evidence.

[git71]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.71
[device-change]: ../../../../doc/troubleshooting/git-zfs-worktree-mount-refused-after-the-device-number-changes.md

## Test the installed Git wrapper with real ZFS events on 2026-12-12T07:53:45+00:00

The [guest record](../../../../doc/troubleshooting/git-zfs-first-mount-and-repeated-worktree-name.md) separates a missing parent record on first boot
from the retained record of a removed slot.
The guest attached an interrupted clone,
resumed its original add,
and used the ordinary add for a vacated name.
The release review also identified an existing staging directory left with mode `2700`.
Codex reproduced the refusal without losing the clone.
The [removal and cache checks](../../../../doc/troubleshooting/git-zfs-removing-a-clone-with-an-inherited-staging-mode.md)
cover retrying with an attached clone and preserving the cache record.
A clean shutdown left another clone unmounted,
and ordinary removal refused to assume its contents could be discarded.

The [boot service checks](../../../../doc/troubleshooting/git-zfs-doctor-boot-units-in-the-encrypted-guest.md) distinguish
a changed unit file from a missing dependency and verify the ZED link on this image.

## Check worktree help on 2026-12-12T09:04:24+00:00

The [command comparison](../../../../doc/troubleshooting/git-worktree-add-help-reports-a-missed-copy.md)
shows why help must leave the copy route before Git answers successfully.
The executable checks include a real destination and lock reason spelled `--help`.

## What landed together

The integration started at `14a0092aee` with a Cargo shim merge in progress.
The shim now uses the existing catalog root constant.
The merge at `e2da8b2fdb` brought that install check onto `main`.
The first GitHub release fallback landed at `7dea963593`.
The additional ordering control and fix landed at `20a278396e`.

For worktree adds,
`2fe03edd36` protects the clone fill against an extra copy of ignored files.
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

## A push after the checkout moves, checked 2026-12-11T18:19:21-05:00

Issue 6657 asks about two observations.
A file ending in `.owed` records an index update.
Whether a branch reached its remote is a separate question.

### What can be recovered about the late merge

For merge `8200df4622` on 2026-11-28,
the local `refs/heads/main` reflog recorded the change at 10:02:04 UTC.
The tracking ref `refs/remotes/origin/main` recorded `update by push` at 10:07:25 UTC.
The GitHub push workflow was created at 10:07:27 UTC.
Its entry is in `advisory-core-newest-400-push-arrivals-2026-11-28.json`
under the [runner measurements](../../../../doc/planning/github-hosted-runners-for-package-checks-and-a-guest-evidence).
The [handover](../../../../doc/handover/cli-git-rust-implementation.md) records a manual push.

Codex looked up each full commit name in the work records.
The entries for `373f5761e5` and `ed7bfaad44` on either side both have a push in `work/done`.
The merge has no surviving record of its own there or elsewhere under `work`.
The system journal's first retained boot starts on 2026-11-29.
These facts cannot establish whether a push was filed,
delayed or retried.
Issue 6657's original delay remains unexplained.

### Which records a real service settled

The workstation's old index path now resolves to a regular file.
Its device and inode pair differs from the current checkout's index.
The two Git directories also differ.
Even with the landing already on the branch the file is ineligible for automatic settlement.

Codex ran the wrapper at `a92c8d7833` inside disposable containers without networking.
Each had its own home,
service socket,
checkout on `main` and local bare `origin`.
Codex pushed the initial landing with Git,
planted the moved checkout's record under `work/owed` when applicable,
ran `doctor` and committed a new version of the tracked file with the wrapper.

- With no old record,
  `doctor` printed no batch line and the commit reached the bare repository.
- With an index in the earlier checkout,
  the record and the earlier index both stayed byte for byte unchanged.
- With the earlier checkout missing,
  the service logged settlement and the record disappeared.
- With the same missing checkout and `keepOrphanedOwedIndexRecords` set to true,
  the record stayed byte for byte unchanged.

For each planted record `doctor` identified the batch and branch and left the record untouched.
In every case the push finished with `outcome=done`.
The bare repository's branch matched the new commit,
the file there held the new bytes and the working tree was clean.
This tests whether the record prevents a push in these states.
It cannot identify what delayed the historical push.

## The whole wrapper check

Codex ran the package's `native:rented:gate` at `a0a6e7ba99` from a clean detached checkout.
The rented machine's four process namespace controls passed outside the container.
The build,
suite and Clippy stages all exited zero.
Nextest reported 13742 passed and 65 skipped.
The output included the linked-worktree configuration,
failed rename,
mismatched batch and unreadable index-link controls.
The package's `test:unit`,
`lint:types` and `lint:oxlint` checks also exited zero.
The driver reported `GATE-END=0`.
The machine was destroyed and the follow-up listing found none under its prefix.

A native test with an unset guest variable can return successfully without running its ZFS operations.
The suite count cannot prove a real mount.
The [current kernel checks](zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md)
name the separate experiments and their limits.
The wrapper's Rust sources stayed unchanged from the gate through `20a278396e`.

### A refused snapshot batch and the combined run at 2026-12-11T18:36:01-05:00

On the current kernel a refused destroy request removed a snapshot that the error list did not mention.
The [OpenZFS investigation](../../../../doc/troubleshooting/openzfs-2-4-5-destroys-a-prefix-of-a-refused-snapshot-batch.md)
records the separate outcomes on the two module versions.
At `cd0cd4414b` the wrapper keeps each missing answer as `unknown` on disk.
A retry checks the recorded identities against the pool before settling them.
The [guest checks](zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md)
cover the real refusal and retry,
worktree adds,
the forced removal checks and the limits of a power test on the rented backend.

At `e5d36e1735` all 13745 selected Rust tests passed,
but Clippy reported `clippy::cloned_ref_to_slice_refs` twice in `removal_head_destroy_tests.rs`.
Clippy exited 101 and the driver reported `GATE-END=1`.
After `4379086317` brought in the guest pool checks,
`a92c8d7833` changed the expectations to borrow the names with `std::slice::from_ref`.

Codex repeated `native:rented:gate` from a detached checkout of `a92c8d7833`.
The Ubuntu 26.04 machine booted `7.0.0-28-generic`.
The namespace controls,
base image,
compile,
suite and Clippy stages all returned zero.
Nextest reported 13745 passed and 65 skipped.
Counting distinct pass names gave the same total despite the repeated output.
They include `a_partial_batch_is_unknown_on_disk_until_a_retry_checks_each_identity`
and `a_delivered_record_whose_index_file_is_gone_is_settled`.
The unit log had 390 passes.
The type check passed and Oxlint reported no warnings or errors across 716 files.
The driver reported `GATE-END=0` and exited zero.
After Codex removed the machine,
`mvm --backend ovh list` reported no VMs.
The `split:left` check at `c2cda3c95a` read all 13 parts as done.

A separate local unit run reached the launcher's 640-task limit.
The cgroup recorded 11 refused task creations.
With the same code,
CPU and memory limits and a ceiling of 1720 tasks,
the run reached 695 tasks with no refused creations and all 390 cases passed.
These limits only applied to the test launcher.

### Guest tooling checked at 2026-12-11T18:36:01-05:00

The guest cleanup now checks which image backs the pool before removing it or its files.
The [fixture instructions](../../../zfs/request-to-openzfs-kernel-device/e2e/README.md)
describe what to inspect when it refuses.
In the live wrong-image case,
both setup and teardown refused to destroy `zfsstep10`.
The pool identities and image digests survived.
The tooling run at `4be2f4b400` passed,
including 20 cleanup cases for the checkout and snapshot fixtures.
After the command types and failure messages changed at `f8e1fd6dc6` and `5745d15bc1`,
the tooling type check and all 58 backend checks passed.
The command line rejected `constructor` as unknown and refused the power-cycle command `zfs-add` on OVH.

Oxlint reported no errors or warnings on the six selected fixture files.
The existing ZFS driver `e2e/run-fixture.ts` still has lint findings.
The same 492 rules reported 453 warnings and 151 errors there,
down from 540 warnings and 163 errors on the base.
The separate wrapper gate does not include this file.

### Pool identity integration checked at 2026-12-11T19:52:49-05:00

Codex ran `native:rented:gate` from a detached checkout of `90cd4eb6c4`.
The namespace checks,
base image,
compilation and Clippy passed.
Nextest reported 13744 passes,
one failure and 65 skips.
The unit log had 390 passes.
The type check passed and Oxlint reported no warnings or errors in 716 files.
The driver reported `GATE-END=1`.
The provider no longer listed the guest at 2026-12-11T19:53:22-05:00.

The only failing case was `the_list_of_published_names_holds_every_published_name_and_no_other`.
The [pool identity change](zfs-pool-and-root-dataset-identities.md) made `OpenedDevice::pool_guid` public.
Only the add route needs that method.
Commit `0dc12232f3` restricted it to the parent module.
The same check then passed on the host.
The combined check of add and published names passed all 63 selected cases.
The [holder check](when-the-guest-reports-a-holder-before-it-enters-the-clone.md) also passed in its guest.
The [verification decision](../../../../doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md)
calls for the affected checks after a fix.
The whole run at `90cd4eb6c4` remains a failed run.

The local [boot fixture report](doctor-boot-fixtures-with-long-systemd-unit-names.md)
records two failures that depended on the escaped checkout path.
After the fixture changes at `57f7927029`,
all 513 selected checks passed on the host,
including the pool identity control,
the expected report and the public names check.
Rust formatting and Clippy passed.

### Installation and migration checks on 2026-12-11T20:25:54-05:00

Codex checked the installed wrapper in a second layout.
The [link check](doctor-and-the-installed-zed-event-link.md) passed in the corrected release build.
The broader doctor selection passed 516 tests.
The focused handler selection with the link loop passed 37.
The selections overlap.

The [migration rehearsal][rollback-run] exposed
[a service that survived rollback](when-systemd-keeps-the-migration-path-after-rollback.md).
With the driver repair,
the guest verified the loaded dependencies on both checkouts.
The original Git state and the saved service files matched on return.
Both setup refusal cases passed.
The package type check and Oxlint on the five affected driver and test files reported no errors or warnings.
These are targeted checks after the whole run.

[rollback-run]: zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md

## The shadow checks

Codex ran each package's release tests and checked the built programs in disposable homes.
The totals use each package's latest suite including the release ordering and singular count controls.

- `cargo-shadow` passed 1550 tests with 30 skipped.
  A catalog-root crate survived the shim's install step and a frozen check verified the lock.
- `mpm-shadow` passed 1613 with 9 skipped.
  The new controls reproduced the selection of a higher version between requests.
  The [release fallback record](../../../../doc/troubleshooting/watchexec-2.9.0-release-carries-no-assets.md)
  includes the built program's lookup of `watchexec`.
- `pnpm-shadow` passed 216 with 1 skipped.
  The fixture refused a file without an interpreter for `--help`,
  `--version` and `install` with exit 126.
  The warning checks covered `pkg`,
  `set-script`,
  `ss`,
  `patch-commit` and `pipeline`.
  The `root` control ran without that warning.
- `search-shadow` passed 345 with 1 skipped.
  The consumer reached the real search tool past another shadow copy.
  With only the shadow left the command exited 127.

The four suites reported 3724 passes and 41 skips in total.
The package formatting and Clippy checks passed.
The repository's additional Rust lint coverage is incomplete.
The [Dylint issue](../../../../doc/troubleshooting/dylint-linting-does-not-build-against-the-locked-nightly.md)
kept `rust/avoidable-closure` from running.
The `rust/file-order-in-folder` diagnostic at `src/lib.rs` concerns the existing crate alias.
These checks did not publish a release or install a new workstation wrapper.

### The merged updater on 2026-12-11T18:34:11-05:00

Codex checked the built `mpm-shadow` against GitHub and two disposable repositories.
The `watchexec` release `v2.9.0` listed no assets and `v2.8.0` listed 132.
A plan containing just that tool had no lock.
The other repository had the committed plan and lock from `c2cda3c95a`.
In both repositories `update watchexec` warned about the skipped version and chose `2.8.0`.
The fresh lock had the same complete entry as the existing lock,
with Linux archives for x64 and arm64 on both glibc and musl.
The 69-tool plan and lock stayed byte for byte identical to the committed files.
Both runs passed `install --lockfile-only --frozen-lockfile --offline`.
This checks resolution and the lock digest.
It does not install the archives or establish that a later nightly update has moved the tool.

The run exposed the singular count in the fresh result as `1 tools`.
At `f72bba4fd1` the focused selection failed 9 of 194 cases.
At `1b1c59c8e4` every selected case passed as part of the 1613-test suite.
Both Clippy configurations passed.
After import sorting at `2b6904611b` the formatting check passed.
The merged binary reported `1 tool moved` and `1 tool, digest verified`.
The fresh lock was byte for byte the same before and after the wording change.
The daily updater's `readUpdateReport` produced the same result for both wordings in all three affected fixtures.
Changing the per-tool status word changed its answer in each one.

## Checks after the PATH and timeout decisions on 2026-12-11T21:35:45-05:00

### Git

The first host test of a pnpm store on the root mount returned no dataset.
Matching path components in `340498ee7b` picked the root or the deepest mount as appropriate.
The combined coverage selection passed 160 cases and encountered one fixture error.
The host's `utf8only` dataset refused the test's invalid byte in a filename.
The path conversion now has an in-memory control.
All seven selected coverage reader tests passed at `770c5f6f5d`.
The production and test-switch Clippy tasks and the Rust formatting check passed at `ca2ae13d2a`.

The scope check used to print the decided limits even after finding a recursive guard
or a guard pointed at the checkout.
It also accepted a guard that selected other names.
All three controls failed before `21e3b288e7`.
The seven scope tests then passed.
The [runbook](../../../../doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md)
distinguishes this comparison from measuring the live service.
Codex read the installed unit and program without starting the pruner or changing the settings.

On the detached `ca2ae13d2a` tree,
the rented machine's placement test named missing rows for `the_cancel_command_read.rs`
and `the_sanoid_coverage_read.rs`.
The same test passed on the host after `c0a1a6cf91`.
It compares the two placement readers and the mover across the entire crate.
The rows name the folder that supplies the ZFS report with machine and build facts.

### Cargo

At `f087cdbbdd` either Git timeout uses the unreadable base lockfile path.
An ordinary command warns and runs with `--locked` without the age and trust comparison.
Explicit frozen installs and updates fail.
An absent base file still requires checking every newly locked version.
The suite passed 1550 tests and skipped 30.
See the [timeout reproduction](../../../../doc/troubleshooting/cargo-shadow-base-lockfile-read-times-out.md).

### Search

The wrapper at `8eae7786ae` keeps `--no-config` as a pattern after `rg -e`.
The suite passed 347 tests with one helper skipped.
Codex compared the built wrapper and ripgrep 16.0 across 12 invocations.
A separate pseudo-terminal kept the color escapes and line numbers with standard error redirected.
Reversing the streams capped the file at 8,388,608 bytes and returned 124 with an output cap warning.

### pnpm

All 18 comparisons of directory selection and help against pnpm 12.29.0 passed.
The [directory record](../../../pnpm-shadow/cli/doc/the-workspace-pnpm-selects-with-the-directory-option.md)
names the command forms.
The first conditional warning passed 220 tests with one helper skipped.
After shortening it,
the nine selected tests passed.
At `17753ed9ec` the built shadow on a PATH with only itself and an empty folder returned 127.
It named its own entry and the repair,
omitted the empty folder and explained the omission.
With real pnpm behind it,
`pnpm --dir ../to install --offline --frozen-lockfile` and direct pnpm both returned 1 without the lock
and 0 with the fixture lock in place.
The manifest warning appeared on both wrapped calls.

### mpm

At `bed34dc30d` an empty asset array still permits a search for an older release.
Missing,
null or malformed asset lists no longer certify an empty release.
The suite passed 1615 tests and skipped nine.
Codex ran the built `mpm-shadow outdated watchexec` against GitHub in a disposable checkout.
The new release had an empty list.
The command kept `2.8.0`,
returned 0 and left the digests of the plan and lock unchanged.

## Snapshot corrections in the Git report on 2026-12-12T03:25:41+00:00

The published `0.6.1-alpha.68` executable reached the ZFS section on a mounted checkout.
It detected a wrong snapshot marker and a recursive setting that would include excluded datasets.
The [missing correction](../../../../doc/troubleshooting/git-doctor-omitted-the-sanoid-correction.md) reproduced with both changes.
At `7b27b17c73` the same guest printed the command and the configuration edit.
On Kubernetes,
47 selected tests passed and the formatter and both Clippy configurations succeeded.
The test build used the guest's C library target.

The release driver run `48925117216` and publication run `48925235557` succeeded.
GitHub published `0.6.1-alpha.69` at 2026-12-12T03:34:47+00:00.
Codex checked the downloaded x86-64 binary against the same real guest.
It gave both corrections together and each separately.
The symlink refusal produced an unknown with no earlier advice.
The file and the marker still had the supplied values after the report.

One of the 312 source checks at `caa8e080a2` found `FIELD_GUARD_PREFIX` visible outside its module.
The specification check passed.
`388fcb12f1` made the label local without widening the allowed list.
All nine checks selected for the label and its documentation passed on Kubernetes.
The formatter and both Clippy tasks also passed.
This visibility change followed publication and has no command output of its own.
The release workflow builds the distributed binaries separately.

## Released tools checked on 2026-12-12T03:36:49+00:00

Codex verified the GitHub assets and committed the generated lock entries.
This record is unapproved.
The checks cover Linux x86-64 execution and the archive bytes for Linux AArch64.
No AArch64 process ran in these checks.

- `git-policy-cli` shipped `0.6.1-alpha.69` with the Sanoid corrections.
  `bd04ee4041` replaced the `0.6.1-alpha.68` pin from `0ec93a7934`.
- `cargo-shadow` shipped `0.1.5-alpha.43` through publication run `48921757539`.
- `search-shadow` shipped `0.2.3-alpha.10` through publication run `48921296794`.
- `pnpm-shadow` shipped `0.1.3-alpha.8` through publication run `48921004435`.
- `mpm-shadow` shipped `0.2.7-alpha.44` through publication run `48921502432`.

The [compute decision](../../../../doc/decision/ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md)
records which jobs used the existing cluster.
The first Kubernetes job verified the five releases at `0ec93a7934` and their checksum files.
The build job checked both replacement Git archives against the updated lock on download and again from cache.
All ten URLs and digests at `bd04ee4041` matched GitHub.
In the isolated checkout `toolchain:lock:check` verified 69 entries.
`toolchain:outdated` found no change to any of the five entries.
The unrelated local `rumdl` change stayed outside both commits.

### Controls that failed and were repaired

At `ca2ae13d2a` the Git run passed 13753 tests and failed one with 65 skipped.
The failing documentation check expected the report to leave Sanoid disconnected.
`0a54e26181` required both guides to describe the connected check.
It passed alone and in the source checks.
These targeted results do not turn the original full run green.

When Cargo tried to stop a group that had already ended,
the kernel could report `No such device (os error 19)` on `cgroup.kill`.
The implementation at `ade55e28ff` checks whether work remains before announcing a fallback.
The Cargo run passed 1555 tests and skipped 30.
Genuine errors still appear.

At `15c74d50dc` the guest drivers restrict compilation to the test targets their arms use.
After the indentation correction at `95dfa807d7`,
the Git package type check passed and Oxlint reported zero warnings and errors across the eight edited drivers.

## Installed command checks at 2026-12-12T03:56:36+00:00

Codex ran the published `mpm-shadow` in a fresh Kubernetes job with a read-only root.
It verified all 69 entries of the committed lock.
No Cargo or Rust compiler was installed in the container.
The working directory and the tool store were disposable.

To exercise the five releases together,
Codex copied the checked-in plan rows into a separate test plan.
The updater generated its own lock with `install --lockfile-only --offline`.
Each of the five records matched the full lock.
Adding names to an install would have converged the rest of the plan too.

The initial frozen install reported `5 installed, 0 unchanged, 0 failed`.
A repeat reported `0 installed, 5 unchanged, 0 failed`.
Codex compared SHA-256,
inode and modification time on the versioned executables.
All five stayed unchanged.
The store's `current` link names the same copy.
Counting both paths had made the first check expect one executable where it saw two.
The updated check counts only the version folder.
A further frozen install restored a deliberately displaced `cargo` link and retained the installed files.

- The installed Git link ran `status` and `doctor`.
- The search link directory initially omitted `rg` because ripgrep was absent.
  With ripgrep on `PATH`,
  a further install created the link.
  The installed search wrapper ran the locked ripgrep and matched the literal `--no-config`.
- The installed pnpm wrapper ran the locked pnpm.
  With a writable runtime directory,
  both programs refused a missing project lock with `ERR_PNPM_NO_LOCKFILE`.
  Both `-C` and `--dir` selected the child project after lock generation.
  Its dependency was present and no parent lock appeared.
- Cargo and mpm each returned 127 when the isolated path lacked the downstream command.
  This job did not exercise a downstream Cargo or mpm installation.
  The installed `mpm-shadow` verified the five-entry fixture lock.

The first pnpm attempt and its direct control both printed `ERR_PNPM_STORE_DIR_OPEN_OPERATION_LOCK`.
The diagnostic named `pnpm-store-operation-locks` and `Read-only file system (os error 30)`.
Setting `XDG_RUNTIME_DIR` to a private writable directory fixed that fixture.
The container kept its read-only root.

## Isolated command and fixture checks at 2026-12-12T04:33:18+00:00

Codex ran these checks on a temporary OVHcloud Kubernetes worker.
The container ran as an unprivileged user with a read-only root.
The application files and the compiler cache lived in the job's writable directory.
This record is unapproved.

### Git worktrees and snapshots

The real Sanoid guest had already exercised the snapshot checks.
The additional controls at `60101eed2f` and `5afc22e694` protect the test fixture itself.
A mismatched machine name stops the fixture before it prepares the pool.
Creating the fixture directory must succeed exclusively.
An occupied directory and a symlink to a directory both caused a refusal and retained the existing image.
The built test rejected a deliberately wrong guest name before setup.
The test with no guest setting returned from its skip branch.
It gives no further evidence about ZFS in the container.

In a separate live use of the installed Git wrapper,
the release workflow published `e913992faf` while Codex committed `3fbe890cfe`.
The wrapper published merge `94be662c61`,
advanced the checkout and retained unrelated edits.
Codex confirmed both parents and compared the local ref with `git ls-remote`.

### Installed commands

- The first checkout's search link followed `current` when another checkout installed
  `0.2.3-alpha.10` over `0.2.3-alpha.9`.
  The first link kept its inode and modification time.
  The old payload had gone.
  With a config file containing `--hidden`,
  direct ripgrep found a hidden file for both `rg -e --no-config` and `rg --regexp --no-config`.
  The old checkout's link refused each unbounded walk with status 2 and named `RIPGREP_CONFIG_PATH`.
  Both `rg --no-config -e --no-config` and `rg -e --no-config .` matched direct output.
  The control had to give ripgrep a null input device.
  An empty pipe made ripgrep read standard input and returned status 1 on both sides.
- Cargo through `0.1.5-alpha.43` gave the same `metadata --offline --format-version 1` result as direct Cargo.
  A real `cargo check --offline` succeeded and left the fixture lock unchanged.
- A clean install of `mpm` found a difference between the installed package and the exposed commands.
  The [uv directory check](../../../../doc/troubleshooting/mpm-shadow-cannot-find-the-tools-uv-installed.md)
  records the failing release,
  the working override and the corrected install.

### The names on a stopped chain

The four suites all reproduced the same missing second lookup before `eb025d5d36`.
An extra end-to-end test at `517b5c4fd4` reproduced it with a link outside an empty `PATH`.
The fix compares names before deciding whether to print a second result.
A missing entry now produces an explicit sentence.

Codex ran `cargo`,
`mpm`,
`pnpm` and `rg` by absolute path with a marker at the chain limit.
For each command,
the search path held both names,
neither name,
only the marker's name or only the running name.
All 16 combinations printed the marker's lookup first and the running command's lookup second on one line,
wrote nothing to standard output and returned status 2.
The first attempt populated the folder as it went,
so its first commands could see only some links.
The counted run created and checked every link before it started any command.

### Package results

- The pnpm suite passed 220 tests with one skipped.
- The mpm suite passed 1618 tests with nine skipped.
  The earlier missing-toolchain control inherited a system `rustup` dependency.
  At `785fe049cf` the fixture supplies its own empty listing and refuses other Rust manager calls.
- Search passed 347 tests with one skipped.
  The clean container needed the lock's ripgrep 16.0.0.
  The page inventory had missed the literal `--no-config` guide.
  A group kill left the dead tool in the process table while the container's first process had yet to reap it.
  At `67afaa5aae` the signal tests adopt the tool and collect its actual termination status.
  The positive control still observes the running tool when only its parent dies.
  The focused run after formatting passed the page check and both signals without adding any zombie.
- Cargo passed 1353 tests on the worker.
  Of the remaining tests,
  30 were skipped and 202 failed.
  The failures included tests that require a delegated cgroup,
  a machine identity,
  tracing or a writable runtime directory.
  Codex selected the 202 failed names from the worker log.
  All 202 passed on the Linux workstation.
  These are results across two environments.

All four packages passed their Rust format and Clippy tasks.
Claude Sonnet reviewed the shared stop change and the uv lookup separately.
The live uv check found both link targets kept the parent step.
The lookup can therefore recognize the stored prefix under the same environment.
A changed launch environment remains a separate case.

## Combined installation checked at 2026-12-12T04:42:13+00:00

Codex checked the following GitHub releases.
These are alpha binaries.
This record remains unapproved.

- `pnpm-shadow` shipped [`0.1.3-alpha.9`][pnpm-shadow] at `23c1b24686` in run `48930734464`.
- `search-shadow` shipped [`0.2.3-alpha.11`][search-shadow] at `e913992faf` in run `48931162711`.
- `mpm-shadow` shipped [`0.2.7-alpha.45`][mpm-shadow] at `1ecde04860` in run `48931336196`.
- `cargo-shadow` shipped [`0.1.5-alpha.44`][cargo-shadow] at `a6c8dc8a5c` in run `48930931063`.
- `git-policy-cli` shipped [`0.6.1-alpha.69`][git] at `d5c5f293b5` in run `48925235557`.

[pnpm-shadow]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-pnpm-shadow-v0.1.3-alpha.9
[search-shadow]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-search-shadow-v0.2.3-alpha.11
[mpm-shadow]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-mpm-shadow-v0.2.7-alpha.45
[cargo-shadow]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-cargo-shadow-v0.1.5-alpha.44
[git]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.69

The updater replaced the four shadow entries and the top digest at `1618d856b5`.
The unrelated `rumdl` edit stayed local.
`mise run toolchain:lock:check` verified all 69 entries.
The targeted `toolchain:outdated` run reported zero moves.
Checking the lock replaced `mpm-shadow` in the local bootstrap cache with `0.2.7-alpha.45`.
No general workstation toolchain installation ran.

On OVHcloud Kubernetes the two Linux archives per release matched the lock,
GitHub's asset digests and the published checksum files.
The ELF machine fields matched x86-64 and AArch64.
Codex ran only the x86-64 binaries.
All 16 stopped-chain checks passed with the published shadows.
The separate source checks for the Git wrapper at `1ecde04860` passed all 312 selected tests,
including `every_piece_built_ahead_has_its_passage_in_both_documents`.
This selection did not repeat the whole Git test suite.

### A new root and repeated installs

The disposable plan used the five entries and their supporting commands from the committed lock.
A first fixture omitted `bin`.
The installer reported two failures and named it as the prerequisite for pnpm and ripgrep.
Adding it installed the three missing tools and reused the seven present.

A fresh toolchain root then used all ten entries,
including `bin`,
`pnpm`,
`uv`,
`mpm` and `ripgrep`.
`mpm-shadow install --lockfile-only --offline` retained their resolutions.
`mpm-shadow install --frozen-lockfile` reported ten installed and zero failures.
The two runs through the newly installed launcher each reported ten unchanged and zero failures.
Those runs set `UV_OFFLINE` and pointed HTTP and HTTPS proxies at a closed local port.
They did not measure network traffic.

Switching from the downloaded installer to the installed copy changed the launchers' inode.
The launchers shared the inode of the installer that ran each time.
Their bytes matched.
Repeating the same installed launcher left the launcher paths,
inodes,
modification times and digests unchanged.
The installed release files retained their inodes,
modification times and digests,
and the generated lock kept the same digest.

Through the installed links,
`git`,
`cargo`,
`pnpm`,
`mpm` and `rg` reported the expected versions.
Git listed the fixture changes and ripgrep matched the literal `--no-config`.

### Fuzz package at 2026-12-12T04:44:54+00:00

At `1618d856b5`,
the first offline `lint:types` run failed on the worker.
Cargo reported ``error: no matching package named `libfuzzer-sys` found``.
The package's lock includes `borsh` version `1.9.0`,
the dependency named in [issue 6939](https://github.com/Aquaticats/Monochromatic/issues/6939).
`mise run fetch:rust-dependencies -- package/git-policy/cli.fuzz` populated the missing inputs.
`mise run //package/git-policy/cli.fuzz:lint:types` then passed both offline Cargo checks.
All 47 generator tests passed in `mise run //package/git-policy/cli.fuzz:test`,
including `generated_arguments_reach_every_frontier_ending`.
This verifies the current lock with the downloads present.
It does not identify the cause of the original download failure or cover a fuzz campaign.

## Live worktree removal and release replacement at 2026-12-12T06:04:24+00:00

Codex checked the two commands in disposable repositories with a local bare remote.
The release and the lock update have landed.
This verification remains unapproved.

### When a service finishes a removal

A real service from `0.6.1-alpha.69` removed a landed worktree while the foreground command was checking it.
Pausing the foreground at the listing or status check produced an exit of `128`.
Pausing it at a reference or object check instead produced an exit of `1` and obsolete advice.
The [removal record](../../../../doc/troubleshooting/git-worktree-remove-races-the-commit-service.md)
gives the commands,
the separate conditions and their controls for issue 6648.

The checks failed at `b1c7997273`.
With `8cea6c64f7` every live invocation returned zero,
but two still printed advice meant for a refusal.
At `5e23bb981e` all returned a single notice.
The worker also passed eight executable controls and 345 library checks.
The final published executable repeated all four live cases,
including a fresh request whose `128` proved that success needs an observation of a real worktree.

A separate Btrfs reproduction put a repository under a submodule during an interrupted removal.
Another put a nested volume in the target.
Both reported the refusal twice before `bd8582560e`.
After the change 13 executable tests and 317 library checks passed on Btrfs.
Both Clippy configurations passed.
The workstation needed a
[local AppArmor rule](../../../../doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md)
to reach the disposable Btrfs fixtures.
These checks did not move the main checkout.

### When the first commit meets an older service

On this machine,
after the Git launcher switched from `alpha.67` to `alpha.69`,
the first commit retired the old process and failed.
The Kubernetes reproduction found the original file and tip intact.
Only a second attempt landed the change.
The [replacement record](../../../../doc/troubleshooting/git-wrapper-commit-after-replacing-the-service.md)
explains why starting a successor in the test had missed this case.

The new binary control failed at `280a8fc58b` and passed with `01e6022367`.
Commit `356ce102ed` kept the replacement within the remaining greeting budget.
The worker passed ten executable controls and 340 library checks with that change.
The wrapper only starts a service on the command's own behalf before submitting work.
It does not use a lost reply to justify resubmitting a commit.

### Released archive and checkout

GitHub signed `678b490151` in run `48938271008`.
Run `48938396100` published
[release](https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.70).
The tag resolved to that commit.
The verification worker compared each Linux archive with the GitHub asset digest and the published checksum list.
It verified the ELF architecture for x86-64 and ARM64.
Only x86-64 ran.

With the installed archive of `alpha.69` serving each test checkout,
the published `alpha.70` handled both cases on the first attempt.

- One scoped commit advanced the branch by one and the file had its new value.
  The log recorded a single new service.
- Two simultaneous scoped commits both returned zero.
  The range contained exactly their two subjects,
  both new file values were present,
  and the log showed one new service.

On that worker the published shadows also passed their executable identity checks.
The observed tool names matched `pgrep --exact` and the corresponding executables.

`mise run toolchain:update -- cargo:monochromatic-git-policy-cli` produced the repository pin in `d0506f29a9`.
Codex compared its bytes against a separately generated lock from a clean tree.
An unrelated working change to `rumdl` stayed outside the commit.
`mise run toolchain:lock:check` verified all 69 tools and the digest.
The release archive URLs and checksums in the lock matched GitHub.

The clean lock let `mise run toolchain:install -- --frozen-lockfile` install just Git on this workstation.
The installation replaced Git and left the other 68 tools unchanged with no failures.
All 69 then matched the committed lock.
The local launcher's warning came from a machine-wide Git lock still at `alpha.67`.
`mise run toolchain:update:global -- cargo:monochromatic-git-policy-cli` updated that row to `alpha.70`.
The plan and all other rows retained their previous digests.
The named global update check found no further change.
`git --version` reported Git `2.56.1` and wrapper `0.6.1-alpha.70`.
`git status` returned zero with empty standard error.
No machine-wide installation of the other tools ran.

## Checking the source changes after publication at 2026-12-12T06:44:35+00:00

Codex checked the source separately from the published archives.
This record is unapproved.

### Lint and the source layout

The full lint run `48939081892` reported line lengths and Rust findings.
Commit `4cd4b2271c` wrapped the related documentation.
The owner authorized the other 68 line breaks at 2026-12-12T06:12:41+00:00.
Commit `f1e7afafbf` touched only those lines in the Wi-Fi,
video thumbnail,
music and website documents.
The words and the rendered Markdown agreed with their pre-edit versions after whitespace normalization.

The Git changes moved a private import and separated worktree removal planning from the forwarding entry point.
During the change Rust reported `E0425` on `count_of_the_force`.
The guard for an unforced removal with `--no-worktree-copy` still reads the force count.
The subject of `38bdbed7d3` attributed the import to a shell alias in error.
Commit `8f171f33db` documents the caller.
Clippy then caught a missing `return` and two reused names.
At `05b7168b51` both Clippy configurations passed.
The `split:left` task read all 13 parts as done.

### Workstation and Kubernetes

The [compute record](../../../../doc/decision/ovh-kubernetes-for-jobs-and-prebuilt-component-releases.md)
covers the worker and its retirement.
The selections overlap.

- At `38bdbed7d3` the worker passed 344 of 345 selected Git library checks and 17 executable checks.
  The forced removal of a modified Btrfs subvolume needed a Btrfs filesystem.
  The workstation passed the Btrfs selections of 27 library and 13 executable checks.
  At `05b7168b51` the worker passed all 343 selected library checks and all 17 executable checks.
  The tests covered the removal plan,
  service handover,
  shell aliases and source layout.
  The workstation passed the five selected executable cases around subvolumes on that revision.
- Cargo split the control group reader and the test clock into their own modules.
  On the worker eight of nine selected tests passed.
  The retirement check for a directory without a `populated` line needed a user service manager.
  It passed in the workstation session,
  where the four checks of a complete or interrupted listing also passed.
- pnpm's command record now describes the invocation and the working directory once each.
  The worker passed all 15 selected checks.
  Both pnpm and Cargo passed Clippy.

The GitHub push checks at `52bc2a7d97` and `9e776aa286` succeeded in runs `48942120184` and `48942603205`.
The latter included changed-file lint and a type check of the Git fuzz package.
Some steps are selected by changes to their inputs.
These runs leave the earlier full Git test result as recorded.

## Running pnpm immediately after an add at 2026-12-12T06:46:41+00:00

For [issue 6339](https://github.com/Aquaticats/Monochromatic/issues/6339),
Codex ran the installed Git wrapper `0.6.1-alpha.70` and pnpm shadow `0.1.3-alpha.9` on the workstation.
This used a private home,
a local bare remote,
a committed pnpm lock,
a local package with an executable and a disposable working directory on ZFS.
The results await owner review.

In each of two trials `git worktree add --detach` printed a relink identifier and the queue location.
The identifier was in `claimed` when the add returned.
An immediate `pnpm install --offline --frozen-lockfile` succeeded with pnpm `12.29.0`.
The identifier reached `done`.
The executable reported its own path inside the new worktree's `node_modules`.
The main checkout and the linked checkout were clean.
This exercises a live handover with a local dependency.
The two installers' individual filesystem writes were not traced.

Codex separately wrote a terminal `.unfilled` record with the linked directory's identity
and the copy owner's token after the owner process exited.
A status command in that worktree printed its reason once each time.
Status in the main checkout and in a different linked worktree stayed quiet.
Both preserved the record byte for byte while the destination existed.

After native Git removed the destination,
Codex first expected status in the main checkout to settle the record.
That expectation was incorrect.
The [specification](../SPEC.md) distinguishes commands that run recovery.
A trace showed main-checkout status leave the record alone and a new add remove it.
In the second trial status from the other linked worktree removed it.
The fixture's service confirmed that it had stopped.
The [worktree instructions](../README.md) distinguish an interrupted copy from one that ended.

## Use the release across a reboot and a second worktree at 2026-12-12T12:53:23+00:00

Codex checked [the Git release][git74] on the same encrypted guest pool as the [device check][device-change].
GitHub reported a valid signature for `c893319be4`.
The Linux x86-64 and ARM64 archives matched the release manifest and GitHub asset hashes.
Both ELF machine fields matched their targets.
Only the x86-64 download ran here.

After the reboot,
`doctor` named the three missing permissions on the disposable fixture.
Granting the missing descendant permissions brought its delegation check to nine grants and no excess.
`git worktree add --detach` created a second mounted clone under a new name.
The parent record kept device 42 and the new record named 55.
Both named the same checkout GUID.
The tracked file,
ignore file and ignored cache agreed with the source.

`git worktree remove` told the caller to stay out while it worked.
The new clone and its origin disappeared.
The command preserved the first mount,
its files,
its origin and all three root records.
`doctor` explained why the removed slot retained a record,
which name to choose for a fresh clone and which routes could reuse a free name.
A separate [start failure][directory-start] reproduced only from an inaccessible directory.

Commit `2ebc6b350b` pinned both architectures.
The clean project lock passed for 69 tools.
Only Git changed in the global lock and its second check selected no updates.
The installed command matched Git's worktree help,
alias expansion and unknown option results in a disposable repository.

## Compare the absolute directory fix at 2026-12-12T13:03:50+00:00

Codex verified GitHub's signature on commit `f4c2bbffaa` and both archives of [the directory fix][git75].
The archive sizes,
release checksums,
GitHub digests and ELF targets agreed.
The [guest comparison][directory-start] exercised the published x86-64 binary.
ARM64 execution remains unchecked.
Commit `ba80b72244` pinned the project.
The 69-tool digest passed in the release checkout.
The global update changed Git alone and its follow-up selected nothing.
The installed command passed the worktree help and unknown option comparisons.
The live checkout's separate `rumdl` change stayed out of the pin.
Sonnet returned a weekly limit for both release reads,
so these results do not include an independent assessment.

## Check a refused mount at 2026-12-12T13:11:41+00:00

Codex separated checkout mount evidence from folder and key remedies.
The known unbindable mount caused an unrelated permissions suggestion in the released service.
The [guest replay](../../../../doc/troubleshooting/git-zfs-worktree-mount-refused-after-the-device-number-changes.md) at `67dc8a58f2`
gave just the mount remedy and preserved the refusal.
The focused Kubernetes run passed all 17 selected checkout checks and the Rust format check passed.
Codex then ran the [published build][git76] through the same refusal and recovery.

## Verify the published service at 2026-12-12T13:30:50+00:00

Codex checked both Linux release archives against GitHub's asset digests,
the release checksums and their ELF architectures.
Commit `3e6235a571` selected `0.6.1-alpha.76`.
The frozen install changed Git alone and a second pass changed nothing.
The released checkout passed the tool digest check.
The disposable help check covered the supported forms and a rejected unknown option.
The independent release review remained unavailable.
The prebuilt x86-64 CLI and root helper matched in the guest.
The [refusal record](../../../../doc/troubleshooting/git-zfs-worktree-mount-refused-after-the-device-number-changes.md)
distinguishes the unsafe mount from a changed folder or a missing key.
This is a check by Codex.
Release qualification and the migration window remain open.

## Distinguish a queue receipt from a repair at 2026-12-12T14:08:15+00:00

The [offline guest](zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md)
left a stale link after a successful add.
The service then lost the link while trying to reinstall the package without the full registry mirror.
The add had already said the package state was ready.
The service also promised another try at the retry limit.
Codex checked the queue record and service output in addition to the command's exit status.

### Verify the changed paths

- The built pnpm refusal check at `ad9a5f89c7` exposed the premature claim.
  The repair library's notice tests at `3f114c2eeb` exposed the unsupported claim that the links still existed.
  Those tests passed at `4d986601ac`.
  The last attempt check passed at `0721183789`.
  A command that reads notices identifies the failure and directs the person to check the cause before retrying.
- On the Kubernetes worker the repair library passed all 26 tests and its type check.
  At `5a18d2a7f4` the selected 9 binary and 32 unit tests passed.
  A separate Cargo command check then failed at `0110c55f80`.
  The service request had been written but the work was still queued.
  A failed attempt to save a job could also claim it was in the queue.
- At `6bfd88eceb` the 13 selected command tests and 46 selected unit tests passed.
  These cover the queue write refusal,
  a recorded job whose wake failed,
  background and inline repair,
  quiet output,
  retry exhaustion and the set of public Git wrapper names.
  Both production and test switch Clippy tasks passed.
  The selected suites overlap.
  Codex did not rerun the whole Git suite on this revision.

### Verify the release

GitHub reported a valid signature on `bc5f45a80b` after preflight `48982639766` and dispatch `48982776044`.
The release commit changes only the versions in the Git and fuzz manifests and their locks.
Both archives of [Git 0.6.1-alpha.77][git77] in run `48982932123` matched the published sums,
asset digests and ELF machine types.
Codex ran only the x86-64 binary.
The lock at `ef3ded300f` changes only Git and the generated digest.
The independent working copy change to `rumdl` remained outside that commit.
The global update kept the other 59 tools.
The project lock check verified 69 tools.
The help and alias cases matched Git,
the unknown option returned 129 with matching output and the registrations stayed unchanged.
The running helper and the installed binary matched the downloaded executable byte for byte.

Sonnet reported its weekly quota at 2026-12-12T13:57:05+00:00.
This release check has no independent review.
Release qualification and the timing of the checkout move remain the owner's decisions.

## Check the service after the last retry at 2026-12-12T14:26:06+00:00

Codex ran the installed `0.6.1-alpha.77` and its service in a disposable Git repository on the shared ZFS filesystem.
The project depended on `ms@2.1.3`.
The package bytes were present.
With the full metadata mirror and the verified lockfile list both withheld,
`git worktree add --detach` reported a queued repair.
The service exhausted its retries and recorded `ERR_PNPM_META_FETCH_FAIL`.
The worktree's link was missing.
The stored warning survived `git status`,
`git status --short`,
`git rev-parse`,
`git log`,
`git branch --list` and `git diff --stat`.
Running `git add --dry-run -- package.json` there printed exactly its bytes and a newline.
The same command then printed no warning.

Restoring only the mirror let `pnpm install --offline --frozen-lockfile` repair the worktree.
After setting the new verified list aside,
a fresh add with the mirror present reached `done` without a warning.
In each repaired worktree Node resolved the local link with `--preserve-symlinks`.
The module returned `7200000` for `2h`.
The tracked lockfile stayed unchanged.
This is a test of the wrapper and its background service with one registry package.
The multi-package checkout and migration remain unapproved.

## Released cancellation and retry at 2026-12-12T15:39:41+00:00

Codex verified [Git 0.6.1-alpha.78][git78] from signed commit `0077e3c33e`.
The dry run `48990094827`,
publication `48990298292` and Cargo publication `48990450120` ran on GitHub.
Both Linux archives matched their digests and their x86-64 and AArch64 ELF targets.
The lock change in `a8159967cc` selected only Git.
The frozen install and the lock check passed.
The installed client matched the release on the version,
ten help invocations and the invalid option control.
The AArch64 binary was inspected only.

The [reported losses and retry][retry78] matched the guest's inventory.
The check also reproduced [snapshot loss with a private copy][private78].
The disposable guest and its host are gone.
The Sonnet review returned no verdict.
Qualification and migration are open and unapproved.

## Git 0.6.1-alpha.79 at 2026-12-12T16:52:24+00:00

Codex checked [the prebuilt archives][git79] of signed release commit `c142c96687`
against the release checksums and ELF machine types.
The preparation ran at `56a2b7c111` in workflow runs `48997082114` and `48997265803`.
The archive run was `48997403759`.
The lock update at `1e8afa157c` left the other tools unchanged.
The installed x86-64 executable matched the archive.
The AArch64 executable was inspected only.
Help,
alias and unknown-option checks matched native Git in a linked worktree.

- The OVH Kubernetes job at `ba53f3a94f` passed 599 selected tests and both Clippy configurations.
  It filtered out 11,681 tests.
  The host ran the selected Btrfs and mount namespace suites with 11 and 13 passes respectively.
  The Sonnet release review reached its weekly quota without a verdict.
- [Removal with a private mount][private78] kept both the dataset and its snapshots in the encrypted guest.
  Both directions of client and service version skew preserved the data in the tested cases.
  The ordinary retry after the holder exited succeeded.
- A real [plain copy][copy79] with incomplete maker information survived `git add`.
  The warning incorrectly attributed that copy to an interrupted worktree add.
- The [Btrfs check][order79] rejected both the previous snapshot and the obsolete receipt.
- The [startup probe][probe79] missed its deadline on cold starts of the same guest.
  The unchanged service passed on a manual retry.
  Qualification and workstation migration remain open and unapproved.

## What remains in the cache after removal at 2026-12-12T17:07:57+00:00

Codex checked the released wrapper's [documented retention][retained] on an encrypted guest.
A successful removal on `0.6.1-alpha.79` left a mode `0700` empty directory and a root-owned JSON record.
No claim had been created.
This is the documented behavior in the resolution of [issue 6678][retention].
The missing claim directory warning from the cancellation check does not prove that a claim was lost.

On a different clone Codex prepared a mode `2700` staging directory containing a file.
Removal stopped at `staging-folder` before creating a destruction plan.
The file contents,
mode,
inode,
registration,
mounted dataset and checkout control files stayed unchanged.
After saving that file outside the staging directory,
Codex retried against the same empty directory.
The retry cleared the inherited setgid bit,
completed the requested removal and kept that directory and its record.
These guest controls are unapproved.

## Boot, removal and copy checks with Git 0.6.1-alpha.80 at 2026-12-12T17:29:48+00:00

Codex verified [the Git archives][git80] from signed commit `e3288b568b`.
At `952bc1f145` the dry run and publication ran as `49001937453` and `49002116582`.
Archive run `49002254731` supplied Linux x86-64 and AArch64 binaries.
Both checksums and machine types matched.
The release changed only Cargo package versions and lock entries.
The pin at `089bdc9147` preserved the other tools.
The frozen install matched the x86-64 archive byte for byte.
Help,
a worktree alias and an unknown option agreed with Git without changing registrations.
The AArch64 binary was inspected only.

- The [startup probe][probe79] kept the existing deadline.
  The encrypted guest completed three cold starts with the new build,
  including one traced start.
  The previous build passed both interleaved comparisons after two earlier failures.
  The traced reduction in requests does not guarantee every boot will succeed.
- A separate mount of the clone in a private namespace stopped even `git worktree remove --force --force`.
  The report named namespace `4026532343` and mount `458`.
  The holder's working directory was `/`.
  Codex checked the dataset and snapshot IDs,
  mount,
  records,
  registration and file checksums before and after refusal.
  After the holder exited,
  ordinary removal succeeded and listed the destroyed snapshot.
  The checkout controls were intact.
  The maximum number of incomplete reads in one caller scan was 198.
  The separate root service receipt for that unmount covered 11 namespaces with no incomplete reads.
- The installed Git removed only the [staged copy][copy79] with evidence of an exited maker.
  Live,
  missing,
  invalid and unproven records left their data in place.

The release review returned a provider quota notice.
Codex's evidence remains unapproved.
The workstation checkout stayed in place.

## Cargo 0.1.5-alpha.45 at 2026-12-12T17:34:00+00:00

The [packed commit check][cargo-delta] used signed [release][cargo45] commit `79f5d89eb8`.
The dry,
publish and archive runs were `49003422638`,
`49003580318` and `49003739423`.
The Linux archives matched the published checksums and expected machine types.
Only package versions and lock entries changed in the release commit.
The pin at `71a91ae96f` left the other tools alone.
The installed project launchers for Git and Cargo matched the extracted x86-64 binaries.
The global toolchain did not change.
The release review encountered the same quota.
Codex's checks remain unapproved.

## Check the Git 0.6.1-alpha.81 release at 2026-12-12T18:04:32+00:00

Codex verified [the Git binaries][git81] from signed commit `22157edb86`.
At `7707c42ff9` the dry run and release ran as `49006520030` and `49006673233`.
Archive run `49006802966` produced Linux x86-64 and AArch64 archives.
The archive hashes agreed with GitHub and the published checksums.
The executable headers named the expected architectures.
Only the x86-64 executable ran here.
The release changed only the expected manifest versions and lock entries.
Commit `592a2f828c` pinned Git without moving any other tool.
The project and global launchers both selected the verified executable.
The frozen install changed one tool and left 68 unchanged.
The global update left the other 59 entries alone.
The worktree help and alias checks matched Git.
An unknown option produced exit 129 and no new worktree registration.

- On one mounted [Btrfs filesystem][order79],
  Codex used real snapshots and wrote the records a stopped add can leave before the object ID is recorded.
  The command in the main checkout left the stages in place.
  The first `git add` in a linked worktree inspected all three stages.
  Only the matching record allowed removal.
  A missing ID and a simulated different ID each preserved the snapshot UUID,
  ignored file and creation record.
  The source retained its ignored file.
- The encrypted guest result for [Git 0.6.1-alpha.80][git80] led to the diagnostic correction at `3d1219853e`.
  The ZFS removal message now distinguishes the most incomplete reads in one caller scan
  from the root service's separate mount check.
  The evidence from the guest was gathered with `0.6.1-alpha.80`.
  The new message was tested in the Rust suite.
  No removal or mount policy changed.
- The worker reported nine failures in 177 selected tests where `unshare` returned `Operation not permitted`.
  All nine names passed among the 262 host checks.
  The worker passed 53 portable checks and both Clippy configurations.
  After `4077cc9cb7` and `f074283147`,
  the fixture reported the child's failed start directly.
  The host passed 36 forced removal checks.
  The pod reproduced the refusal with the child status and diagnostic.

Sonnet reported the weekly quota.
Codex's checks remain unapproved.
The workstation checkout was not migrated.

## Check read-only status in Git 0.6.1-alpha.82 at 2026-12-12T18:30:21+00:00

Codex verified [the published Git wrapper][git82] from signed commit `4460bf463c`.
The release started at `e1b507da29`.
Runs `49009035813`,
`49009228335` and `49009378269` checked the version change,
made the release commit and published the archives.
The commit changed only the expected version entries in four files.
Both Linux archives matched GitHub and the published checksums.
The extracted binaries had the expected x86-64 and AArch64 headers.
Codex ran only the x86-64 build.
The project lock change at `129219271e` left the concurrent `rumdl` edit outside the commit.
The frozen install changed one tool and kept 68.
The global update changed only Git and kept 59.
The project and global launchers selected the same executable as the downloaded archive.

- In [the read-only status check](./which-forwarded-commands-take-no-lock.md),
  the test at `f2acc8545c` found the extra scan and the fix at `4730b9e06f` removed it.
  The worker passed 35 focused tests and both Clippy configurations.
  The binary controls passed on the host.
  The published executable skipped every planted record only when the command allowed that shortcut.
- Worktree help and alias expansion matched native Git.
  The unknown option returned 129 without changing the worktrees.
- The [Cargo timeout tests][t82] at `1dcdeadd4a` changed test processes only.
  The worker passed the 43 selected tests.
  The Cargo release remains `0.1.5-alpha.45`.

The Sonnet review could not run within its weekly quota.
These checks remain unapproved.
The ZED filter and overlapping sweeps are separate work after this release.

## Check Git 0.6.1-alpha.83 and live ZFS delivery at 2026-12-12T19:12:06+00:00

Codex checked [the Git release][git83] at signed commit `4cac2af270`.
The dry run,
release and publication jobs were `49011961835`,
`49012124931` and `49012265999`.
Both Linux archives matched their published checksums and machine types.
Only the x86-64 binary ran here.
The project pin at `db071835cf` kept the concurrent `rumdl` edit separate.
The frozen install and lock check passed.
The global launcher used the downloaded binary and kept the other 59 tools.
The worktree help checks preserved both registrations in the disposable repository.
The Sonnet review is still blocked by its quota.
The results are unapproved.

### Release and source checks

- The filter test at `db12b26476` caught an unrelated event opening the ZFS device.
  The fix at `c78e9ced9d` drops events known to lie outside the parent before opening the device.
  The readiness controls at `447db13a6c` preceded the merge of overlapping passes at `0a62d385fb`.
- The Kubernetes worker passed the final selection of 425 tests and three Clippy configurations.
  The worker could not create the user namespaces needed by two controls.
  The host passed the 36 selected tests including those controls.
  The worker's filesystem also lacked Btrfs.
  The host passed all 23 selected Btrfs checks including the ten affected tests.
  The stale documentation check was corrected in `6eeed86228`.
  These counts include overlapping selections.
- A mount namespace with a test device and a journal socket isolated the released handler.
  Events for `demo/clones-other` and `remote/clones` each opened the device zero times,
  reported the drop once and exited successfully.
  The parent,
  child,
  child snapshot,
  missing dataset and manual invocation each opened the device once,
  left two journal entries and refused the test device.
  The previous release opened the device on both unrelated inputs as well.

### Encrypted checkout with both copies on the release

The guest ran kernel `7.3.8-1-cachyos` with OpenZFS tools `2.4.4-1` and module `2.4.5-1`.
It kept the old records offline and created version 3 proofs in its own root store.
A delivery before the records were ready was refused.
Boot reconciliation attached the control clone.

- A property change on the separate checkout dataset left the receipt and run generation unchanged.
  The parent,
  child and a snapshot of the child each reached the sweep.
  The root journal query by identifier found seven drops where the service query found four.
  The count includes a direct invocation.
  One observed ZED drop had a root UID,
  wrapper identifier and handler executable with no service field.
  Both queries found 18 passes through the filter,
  two busy reports and one extra pass.
  Use the [runbook][event-runbook] to find decisions.
- With the handler stopped by a signal while holding a real run claim,
  the concurrent delivery left a pending mark and ran no sweep of its own.
  The resumed holder ran one extra pass and removed the mark.
  A separate service reload cleared the pending mark during an active claim,
  left that claim with its owner and preserved the mount.
- The released `git worktree add --detach` created a separate encrypted trial clone.
  A fresh mount request issued with ZED stopped replaced the older receipt after restart.
  The mount ID was unchanged.
  An unmount without the wrapper's staged removal was refused at `open-bind` with both clones still present.
- For the positive removal the guest granted the permissions for the trial operation.
  With ZED stopped,
  the real `git worktree remove` created its stage and waited.
  A direct unrelated invocation left it waiting.
  ZED replayed the unmount after restart.
  Its receipt matched the request and Git exited successfully.
  The trial clone,
  origin snapshot and registration were gone.
  Dataset identities and file checksums for the checkout and control clone still matched.
  `doctor` reported the retained root record of the removed slot and could not see the occupied slot underneath its mount.
  It confirmed the handler installation,
  wiring and completed readiness record.
- The service and ZED stopped and the clone,
  checkout and cache unmounted.
  Systemd printed `Failed unmounting /opt/zfs-fresh-fixture` for the temporary backing store during poweroff.
  The kernel powered down and the saved pool image retained its checksum.
  This is a limit of this shutdown check.

### Real ZED with the cached test executable

A separate boot masked the checkout services,
started with no imported pool and kept the production handler link outside the ZED directory.
The reused `native_binary` from the guest test archive listed 1,587 tests.
Both bare names selected zero.
The generated commands from `855d9a55ae` used the full test paths.
The judge ran one test and saw eight deliveries,
two drops and six passes.
The replay,
drops with and without a caller,
overlapping handlers,
stale receipt replacement and pending unmount all passed.
This test uses the crate's receipt writer and a stand-in for the sweep body.
The release check used the real sweep.

Changing the stale evidence back to `answered` failed the judge.
Restoring the verified `replaced` result passed.
A second launch refused the occupied handler before changing ZED,
receipts,
pool identity or logs.
The guest exported its only pool and unmounted the temporary backing store before poweroff.
Both kernels stopped and the original image checksum held.
The generated case and judge scripts ran directly in the guest.
The guest provisioning and log transfer of the TypeScript entry point are separate checks.

## Check the Ubuntu ZED driver at 2026-12-12T19:31:30+00:00

Codex ran `e2e:lost-event-triggers` through the OVH backend with `--keep-guest`.
The `all` step selected both exact tests from a trusted archive before creating the machine.
Ubuntu 24.04 booted `6.8.0-136-generic`.
The shared recipe built OpenZFS for those headers and loaded the `2.4.4-1` module.
The system unit invoked `/opt/openzfs-2.4.4/sbin/zed -F`.

The previous `prepare` also started `cargo install cargo-nextest`.
During the build `du` reported 397 MiB in `/root/.cargo` and 600 MiB in `/root/.rustup`.
After verifying the installer by PID,
parent and command line,
Codex interrupted it.
The resulting `mvm exec` exit was 130.
The original `all` invocation therefore failed in preparation.

The following individual steps ran through the driver in that guest.

- `arms` unpacked the 49,969,168 byte executable again from the same 87,108,221 byte archive.
  The guest's digest check printed `native_binary: OK`.
  ZED ran the handler installed under `/opt/openzfs-2.4.4/etc/zfs/zed.d`.
  The detached log recorded replay,
  a drop without a caller,
  a drop with a pending caller,
  two overlapping deliveries,
  replacement of the stale receipt and the pending unmount.
- `judge` ran exactly one test,
  `zfs_lost_event_triggers_guest::zfs_lost_event_triggers_guest`.
  It reported eight deliveries and six passes.
  The delivery trace independently counts two drops.
  This case uses a stand-in for the sweep.
  The encrypted guest check of [Git 0.6.1-alpha.83][git83] ran the production sweep.
- `destroy` removed the guest.
  The provider's listing and a separate lookup by instance ID agreed.

### Check the reduced preparation steps at 2026-12-12T19:37:24+00:00

`ede4365c05`,
`6704976cb0` and `e0b74acc89` separate preparation for prebuilt tests from preparation for source builds.
Codex intercepted the guest commands on the host.
The ordinary cloud and template build commands matched the commands at `eef7584c65` byte for byte.
The `prepare-zfs` commands omitted only installation and template checks for Rust.
Injecting a failed preparation showed `prepare` calls that step.
With the same archive the `all` driver requested `create`,
`prepare-zfs` and `destroy` in order on failure.
No second guest was rented to repeat the kernel build.

Both packages passed `lint:types`.
Oxlint reported no findings on the Git driver or the extracted installer.
The shared recipe and installer together had 445 warnings and 150 errors.
Before the change the same check on the recipe had 453 warnings and 151 errors.
The existing file length finding remained,
with its count down from 1,630 to 1,624.
The comparison found no new rule violations.

## Claim a guest only after creation at 2026-12-12T19:54:43+00:00

Codex checked the drivers against stand-ins.
These are command and cleanup checks.
They leave the guest kernel and the real provider's deletion behavior untested.

- At `dead7c7050`,
  the forced act driver passed eleven simulated runs.
  The build overlaps guest creation and preparation.
  A failed build,
  preparation,
  stop measurement,
  transfer or test attempts to release a created guest unless explicitly retained.
- At `93e34f6d85`,
  the deferred origin check driver passed eight simulations.
  Before the fix four cases failed,
  including retention after success and cleanup after a failed preparation.
- At `0e4c23e3ed` and `15e2139c8f`,
  the doctor driver kept the original failure visible when deletion also failed.
  All nine simulations passed after the change.
  The existing slot state driver passed eight checks unchanged.
- The four selected forced act and shared driver suites passed.
  The backend and command checks ran again after the doctor change.
  The wrapper package passed type checks.
  Oxlint accepted the changed drivers and the doctor's required log lines.

The binding's [whole command check][guest-claim] reproduced a different defect.
An `arm` that failed before requesting a machine still asked for deletion by name.
At `1531561328` all ten ownership checks and all 22 creation checks passed.
The changed stand-in and checks passed Oxlint.
The shared `run-fixture.ts` file still reported 433 warnings and 140 errors.
None of their locations was in the changed cleanup or dispatch code.

## Use the published nextest release at 2026-12-12T19:54:43+00:00

`8864a9e5c2` and `6df5d92ae9` change the Rust installation in ordinary `prepare`.
`prepare-zfs` still makes no Rust request on either image route.
All preparation commands outside the nextest installation matched the earlier recipe.
The binding passed type checks and Oxlint accepted the installer.

Codex checked the 12,393,262 byte archive against both the release asset digest and the publisher's checksum.
The URL in the generated command returned HTTP 200 after a redirect with the same length.
The actual generated commands ran in an offline Ubuntu 24.04 container,
using the release binary,
Cargo 1.100.1 and a stand-in for `curl`.
The guest still requests Rust 1.100.0 on a fresh installation.

- The first run installed `cargo-nextest 0.9.152` without a compiler.
  This container could not run the previous source installation.
- Restoring the executable from the archive requested no additional download.
  An installed executable also needed no archive.
  A corrupt local archive triggered a replacement.
- A bad download failed verification before publishing the executable.
  A simulated download refusal retained status 22.
  A retry produced a byte-identical executable.

[guest-claim]: ../../../../doc/troubleshooting/zfs-guest-arm-requests-deletion-after-refusing-a-name.md

## Check private retry files in the installed wrapper at 2026-12-12T21:08:12+00:00

This record is unapproved.
Codex checked [Git 0.6.1-alpha.84][git84] at `c2ad6f82b7` and the pin at `e8fd9c4c89`.
The dry release ran as `49024539509`,
the live release as `49025036546`
and the archive build as `49025164120`.
Native Git and the wrapper verified the commit with [a disposable keyring][keyring84].
The release checksums and GitHub's asset digests agreed for both GNU/Linux archives.
Each held an executable with the expected ELF machine,
a directory and a README.
Only the x86-64 executable ran here.

The committed lock matched a separate resolution from the signed release byte for byte.
The working copy kept its independent `rumdl` change.
Both locks passed the frozen digest check for 69 tools.
After installation,
`strace` on the repository launcher and the global `git` showed both executing the same file.
Its bytes matched the x86-64 archive.
Both reported `0.6.1-alpha.84` over native Git `2.56.1`.

In an isolated home and repository,
`git status --porcelain=v1` matched native Git with no extra diagnostic in every case.
The request folder and its contents stayed unchanged.
A private request naming its own dataset ID reached the receipt lookup.
A different ID in the payload,
a symbolic link in place of the request
and a symbolic link in place of the folder made no receipt lookup.
None opened `/dev/zfs`.
The packaged build still leaves the automatic nudge disabled.

At `772cbba96d` the selected nextest cases passed on the Kubernetes worker,
99 with the nudge feature and 150 in the default build.
The selections overlap.
Clippy passed in the ordinary configuration,
with the test switches and with the nudge feature.
These checks cover the private retry reader and the command boundary.
The real encrypted guest and ZED results in this record apply to `0.6.1-alpha.83`.

## Check the installed Cargo shadow at 2026-12-12T21:42:38+00:00

Codex checked [Cargo `0.1.5-alpha.46`][cargo46] and the pin at `e7d28cf634`.
This is an unapproved record.
The released commit `f87388fcd7` has GitHub's verified signature.
The release rehearsal was run `49028918232`,
the release was run `49029207021` and publication was run `49029333396`.
Both Linux archives matched their published checksums,
architecture,
readme and licenses.
The installed x86-64 executable matched the downloaded file byte for byte.
The ARM binary was inspected without running it.

On the same 29 real checkouts with isolated home and Cargo folders,
`cargo-shadow lean run --dry-run --only units` at `0.1.5-alpha.45` reported a timeout and judged no profiles.
Both the test build and the installed release read all 750 listed profiles,
excluded 309 incomplete targets with 25 examples and proposed no removal.
The [listing failure][profile46] was distinct from a deadline.
The shared build directory was outside that dry run.
The already running cleanup pass had started with `0.1.5-alpha.45`,
so the dry run does not describe that pass.

A [replacement that reuses the inode][handle46] was deleted by the old code on ext4.
The corrected controls kept the replacement while deleting an unchanged claimed file.
On the OVH Kubernetes worker all 462 selected tests passed.
The 19 host tests included the mount and tracing cases that needed the host.
The focused set including the added file name boundaries passed on both ext4 and ZFS.
Clippy passed and the repository linter found no errors in the 15 changed Rust files.
The [Dylint driver failure][dylint46] kept `rust/avoidable-closure` out of that result.

[cargo46]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-cargo-shadow-v0.1.5-alpha.46
[profile46]: ../../../../doc/troubleshooting/cargo-shadow-checkout-target-reported-as-profile-listing-timeout.md
[handle46]: ../../../../doc/troubleshooting/cargo-shadow-reused-inode-matches-a-trash-claim.md
[dylint46]: ../../../../doc/troubleshooting/dylint-linting-call-to-declare-lint-misses-the-trailing-comma.md
## Check scheduled Cargo cleanup at 2026-12-12T22:18:32+00:00

Codex checked the scheduled service through its executable in `/proc` and the user journal.
This unapproved record covers these passes only.
The service picked up [Cargo `0.1.5-alpha.46`][cargo46] on its ordinary restart at 2026-12-12T21:51:14+00:00.
Its older compiler sweep read all 28,778 profile directories and removed no units or incremental directories.
It judged all 43,844 idle trees and kept them.
The separate age policy removed 18,769 units and reported 9.91 GiB.
The service reported 171 unreadable pin files or ledgers and retired no dated compiler.

The [empty directory rule][lean-empty] kept every compiler.
Nineteen distinct recorded workspace names led to three empty test directories.
A private fixture with those 19 ledgers reproduced all 171 checks.
A read-only view of the real checkouts and host processes gave the following results
with a separate copy of the live mount history for each comparison.

- The original view reproduced 171.
- Hiding the two Cargo test directories left 144.
- Hiding the old merge scratch left 27.
- Hiding all three left one unpinned compiler eligible for retirement.

Reusing the private history across these comparisons recorded the test mounts and changed the count to 133.
The separate copies resolved that error.
The count measures failed checks.
It does not count distinct workspaces.

The project authorized removal of only the empty scratch directories at 2026-12-12T22:16:33+00:00.
After checking ownership,
mounts and contents,
Codex used `rmdir` on `~/.cargo/build/dd/2da2c52d7d62d9/tmp`,
`~/.cargo/build/bf/197d1bb74a6049/tmp`,
`~/temp/agent/merge-owner-digest-2026-11-29/stretch-ten-lane-b`
and its then empty scratch parent.
Both Cargo build directories stayed in place.
The next ordinary service pass judged 13 dated nightlies and retired
`nightly-2026-12-05-x86_64-unknown-linux-gnu` alone (823,888,384 bytes).
The installed directory was absent on inspection.
Using that compiler again can require another download.
No scheduler setting or unmounted filesystem check changed.

[lean-empty]: ../../../cargo-shadow/cli/README.md#keeping-the-build-folders-lean
## Offer work to the running commit server at 2026-12-12T22:36:23+00:00

Codex checked the retry path at `8cc6111b4c` on the Kubernetes worker.
This is an unapproved development check.
The release still leaves retries off.

- With the feature enabled,
  123 selected tests passed.
  In the default feature configuration 91 selected tests passed.
  Both selections use the host task with test switches and overlap.
  Clippy passed for the retry feature,
  the default features and the test switches.
- The controls at `6acd989690` could not compile before the receipt wait knew about the record.
  The working path covers an add,
  an unmount and a request to reverse the removal.
  A verified answer ends its own wait.
  A timed out request stays on disk.
- Only the winner of a retry claim offers it.
  A full socket queue cannot make the foreground client wait for space.
  A server that receives a retry checks the worktree and claim,
  the live kernel gate,
  the filesystem identity and its local intent.
  A different request or an answer arriving during the device read prevents a write.
- A claim left behind by an interrupted writer remains eligible after its gap.
  An absent intent or a different nonce can retire an old request only past the request deadline.
  A read failure does not supply that evidence.
  The controls exercise changes to the attempt and the request during the retry.
- The worker has no Btrfs scratch mount.
  The removal control that needs one passed separately on this host's Btrfs test mount.
  The worker has no OpenZFS device either.
  These tests cannot establish a release delay or show that the kernel delivered a real event.

## Recover a lost mount through the commit server at 2026-12-12T22:55:30+00:00

This is an unapproved development measurement by Codex.
The ordinary build and the explicit test build came from `61cf5883ff`.
The Kubernetes worker passed 158 selected Rust tests,
including the module inventory after the receipt and namespace imports changed.
The installed wrapper and guest handler were the published Git release `0.6.1-alpha.84`.
The test build used separate command and server processes under the guest's ordinary account.

### Compare the commands

The host ran `git rev-parse --is-inside-work-tree` in disposable mount namespaces.
The fixture compared the exit status,
standard output and standard error with native Git and checked the request files after each command.
The four arms rotated their starting position on every cycle.
They were the ordinary build,
the candidate,
the same ordinary executable again and the published release.
Each case had 12 timed rounds of 16 commands per arm after warmup.
The 4,608 timed commands exclude setup.
The receipt fixture used root inside its user namespace.
The other cases used the ordinary account.

Each ratio divides a round's median wall time by the ordinary build's median in that round.
The figures give the median of the ratios and their range.
The same executable compared to itself shows the run-to-run variation.

- Absent folder.
  Same executable 0.998 (0.873 to 1.066),
  candidate 1.036 (0.989 to 1.165) and release 1.025 (0.949 to 1.080).
- Empty folder.
  Same executable 0.998 (0.944 to 1.090),
  candidate 1.006 (0.963 to 1.117) and release 1.011 (0.948 to 1.139).
- Inside the gap.
  Same executable 1.010 (0.953 to 1.073),
  candidate 1.070 (0.954 to 1.109) and release 1.036 (0.903 to 1.073).
- Due with no server.
  Same executable 1.008 (0.940 to 1.088),
  candidate 1.072 (1.010 to 1.164) and release 1.012 (0.933 to 1.120).
- Due with a server but no device.
  Same executable 1.004 (0.937 to 1.074),
  candidate 1.069 (1.023 to 1.143) and release 0.996 (0.956 to 1.130).
- Answered.
  Same executable 1.008 (0.945 to 1.073),
  candidate 1.051 (0.973 to 1.194) and release 1.024 (0.951 to 1.120).

All candidate medians fell within the corresponding unchanged executable's range.
The experiment cannot resolve an overhead smaller than that variation.
The trace of the matching receipt showed cleanup with no device or connection.
An absent server left the claim in place without starting a retry program.
A separate trace of four simultaneous commands showed one `retry-zfs` message and one device open.
The server recorded `refused-device`.
The published server logged `unknown message type retry-zfs` for the new message and left the claim retryable.
A running version that understands the message is needed before enabling this path.

### Exercise the encrypted checkout

The isolated guest used the cached CachyOS image with OpenZFS `2.4.4-1`,
an encrypted checkout,
the real ZED service and the released root handler.
The release created the first clone.
Codex stopped ZED,
changed the local mount request as the ordinary account,
cleared the sole guest pool's events and started ZED.
The old receipt still stood.
Codex planted a due wait matching the new request in the checkout's private folder.
The next forwarded Git command reached the server.
One new history event led to a matching `done` receipt and the original mount ID `289` stayed unchanged.
A subsequent command removed the attempts.

The first attempt to test a waiting add instead took the ordinary route.
The empty fixture lacked this repository's `/.claude/` ignore rule and already held a nested worktree.
Codex verified that the fallback copy had the same commit and no changes or ignored files,
removed it with ordinary Git and committed that ignore rule in the disposable repository.

The next `git worktree add --quiet --detach` published its own wait with ZED stopped.
The clone was unmounted and had neither a receipt nor a sweep property.
Codex cleared the guest's events and resumed ZED with an empty queue.
The waiting add offered its request to the running commit server without a second command.
Exactly one history event followed.
The handler mounted the AES-256-GCM clone at mount ID `290` and published a matching `done` receipt.
The add exited successfully,
the worktree's `HEAD` matched the checkout and the request folder was gone.
The fixture used a three-second delay so it could discard the initial delivery.
That delay is an input to the experiment.
No release interval was set.

## Retry a removal and measure real event delivery at 2026-12-12T23:16:22+00:00

Codex ran these unapproved checks in the isolated encrypted guest with the builds from `61cf5883ff`
and the installed `0.6.1-alpha.84` handler.
The host checkout and its mounts did not participate.

### Recover a lost unmount during removal

Without a cache pin the removal stopped before a request.
The guest's cache had its own mounted ZFS dataset.
With bare JSON numbers Git returned `` `root-inode` is absent or is not text ``.
Changing the same values to quoted decimal strings let removal reach its wait.

With ZED stopped the add's clone remained mounted while the waiting removal had a new unmount request.
Codex cleared the pool's 22 queued events and restarted ZED with the queue empty.
The waiting command's three-second test delay expired.
The commit server wrote the new property at `2026-12-12T23:05:36.374Z`.
The matching `done` unmount receipt at `2026-12-12T23:05:36.458Z`
preceded the clone and origin destruction events at `23:05:36.515Z` and `23:05:36.522Z`.
The command exited successfully.
The registration,
clone and origin were gone.
The separate control worktree retained mount ID `289`.

### Compare a due command with the same Git command on the ordinary build

Each case ran 12 timed rounds after a warmup.
Each round cycled the starting position across five arms,
for 25 commands.
Two arms ran the identical ordinary executable.
Two more used the same retry build with separate running commit servers.
A disposable comparison server skipped repeated compatibility checks after a positive first check.
It was confined to this measurement.
These were warm servers.
The ordinary and retry builds were unchanged for the comparison.

Each command was `git rev-parse --is-inside-work-tree` as the guest account.
The fixture checked Git's output and status,
the request folder,
the intent and the sweep property.
It aged the pending entry before the command.
A matching receipt removed the attempts without a nudge.
When the intent was absent or its nonce differed,
the server retired the stale entry and left the property alone.
The original intent was restored.

Ratios compare the median per round to the ordinary executable in the same round.
The figures give the median ratio and its range.
The two ordinary arms show how much a repeat varies.

- Matching receipt.
  Repeat 0.986 (0.945 to 1.044),
  retry build 1.018 (0.980 to 1.082).
- Changed intent.
  Repeat 0.943 (0.911 to 0.997),
  retry build 1.021 (0.986 to 1.125).
- Missing intent.
  Repeat 0.969 (0.837 to 1.023),
  retry build 1.101 (1.010 to 1.155).
- Due with a writable receipt directory.
  Repeat 0.990 (0.881 to 1.064),
  retry build 1.161 (1.031 to 1.201).
- Due with a read-only receipt directory.
  Repeat 0.999 (0.953 to 1.108),
  retry build 1.169 (1.044 to 1.314).

The last two cases ran against two mounted clones.
Codex moved only the target receipt aside.
For a request that could never finish,
a read-only bind of the guest receipt directory prevented publication.
The handler reported the read-only error and the fixture restored the mount and receipt.
Each retry command generated one history event,
one admitted handler and one pass.
There were 180 of each for each case and none for the 240 ordinary commands.
The journal matched the admission and summary by process ID.

For elapsed time from admission to summary,
the unchanged retry builds compared at 1.003 (0.943 to 1.049) with publication
and 0.987 (0.939 to 1.052) without it.
The reference medians were 71.419 ms (63.141 to 93.117) and 71.106 ms (63.898 to 85.838).
These are elapsed times,
including waits.

The server measurement ran from command start until the observer saw the new attempt and retirement of the old one.
With publication,
the repeat compared at 0.981 (0.686 to 1.540) and the comparison server at 1.084 (0.904 to 1.210).
Without publication the ratios were 0.883 (0.542 to 1.213) and 0.892 (0.534 to 1.200).
This gives no reason to remove the gate.

### Check prompt replies with genuine adds and removals

The fixture timed a fresh detached add and its removal.
It recorded the elapsed time from the waiting record's timestamp to the matching receipt.
It checked the dataset,
mount,
Git registration,
contents,
exit and absence of a leftover attempt.
The mounted clone had no sweep property.
The sample excludes a checkout that contained 932 saved observations in its Git directory.
Each saved observation matched its copy outside the checkout.
The fixture let Git finish retiring its copied metadata before checking ignored files.

In each population the ordinary,
retry and identical ordinary executable rotated across eight rounds.
Each round included three pairs per arm.
The smaller population started with one clone and used a three-second test delay.
With 27 other clones an add brought the registration count to 29 including the checkout,
the count observed on the host.
The larger case used a 250 ms first gap and wait delay.

- One other clone.
  For 72 mounts,
  repeat 1.067 (0.838 to 1.109),
  retry build 1.038 (0.878 to 1.155).
  For 72 unmounts,
  repeat 0.994 (0.752 to 1.051),
  retry build 0.975 (0.708 to 1.152).
  No receipt reached 150 ms.
- With 27 other clones.
  For 72 mounts,
  repeat 1.056 (0.881 to 1.184),
  retry build 1.087 (0.937 to 1.197).
  For 72 unmounts,
  repeat 1.028 (0.884 to 1.282),
  retry build 1.098 (0.950 to 1.263).
  One unmount reached 153 ms and no receipt reached 200 ms.

The earlier [guest measurements](../../../../doc/planning/cli-git-zfs-step-22-guest-half-measurements.md)
recorded a 219 ms mount wait through the sweep.
A first retry at the next 50 ms polling interval leaves all these observed waits alone.
The earlier figure measures a whole phase,
whereas the new times end at publication.
The samples give no guarantee for a larger population or a slower disk.

### Size the last gap against the number of worktrees in use

Codex repeated the due command with 28 mounted clones at `2026-12-12T23:17:25+00:00`.
This matched the host registration count including the checkout.
The guest needed `journalctl --all`.
For the same journal cursor the default JSON output gave a null message and the full output gave 7,295 characters.
The summary counted the children only.
The preflight matched all 28 clones before timing.

There were 600 timed commands.
All 360 retry commands generated one event and one handler pass each.
The ordinary commands generated none.
The two arms that used the normal server accounted for 120 passes per outcome.

- Writable receipts.
  For command time the ordinary repeat compared at 0.991 (0.946 to 1.086) and the retry at 1.126 (1.057 to 1.260).
  For the pass the two matching builds compared at 0.990 (0.959 to 1.019).
  The reference pass took a median of 115.856 ms (110.184 to 135.767).
- Read-only receipts.
  For command time the ordinary repeat compared at 0.986 (0.881 to 1.084) and the retry at 1.104 (1.003 to 1.299).
  For the pass the two matching builds compared at 1.002 (0.942 to 1.042).
  The reference pass took a median of 120.844 ms (110.866 to 152.307).

With a request that could never finish the two ordinary server arms together took 120.81 ms per pass at the median.
At a sustained rate of one due command every 30 seconds for that request,
120 passes in an hour give about 14.50 seconds of handler time at that median.
At 60 seconds it is 7.25 seconds and at 15 seconds it is 28.99 seconds.
These examples describe a request already at the cap.
They omit the initial doubling and count elapsed time including waits.
A larger population can cost more.
Without a Git command there is no periodic retry.
The [retry decision][retry-gap-choice] sets the cap at 30 seconds.

[retry-gap-choice]: ../../../../doc/decision/cli-git-zfs-lost-event-triggers-hook-nudge-and-cost-cap.md

## Exercise both kinds of retry on the default build at 2026-12-12T23:35:30+00:00

Codex ran these controls.
The results are incomplete and awaiting review.
The checkout on the workstation stayed in place.

### Require the cache identity in the form the reader accepts

An unmount in the isolated guest refused the cache pin when an operator could have followed the old message.
The inode and device must be JSON strings containing decimal digits.
The release accepted neither field as a JSON number.
Two controls at `68e1af9d01` showed that the messages omitted the types and how to put them right.
The change at `3a35d029b0` kept the file checks.

Run each case on an encrypted disposable clone with the published Git and then with the fix.
Remove the pin from its usual place,
then try a number in `root-inode` alone,
then a number in `device` alone.
Each removal exited 1 before changing the request,
receipt or registration.
The new messages say which field needs a quoted decimal string.
Reinstating the verified pin allowed both removals to finish.
In the Kubernetes job,
93 of 96 selected tests passed.
Two needed `unshare`,
which returned `Operation not permitted`,
and one needed a password database entry for the worker account.
All three and both diagnostic controls passed on the workstation.

### Drop the original delivery on a build with no timing switches

The control at `1bafabde21` found no schedule on a regular invocation.
At `892372e78a` the package ran 187 selected tests on the reused Kubernetes node.
All passed.
Clippy passed on the default build,
with the test switches and without the retry feature.
The guest used the node's debug executable with its hash checked after transfer.
No test variable selected the gaps.
The released handler and the encrypted pool stayed in service.

With 28 other clones mounted,
stop ZED and start an ordinary detached add for a new slot.
Wait for its own pending record and matching durable property.
Discard the pending events and resume ZED with no receipt and no sweep nonce yet.
The waiting add recovered.
Its matching mount receipt named mount ID 324.
The one new history event followed the discarded queue.
On the same slot,
repeat the loss with a clean removal.
Its unmount receipt matched the new nonce and the same dataset GUID.
The command removed the registration,
clone and origin snapshot.
Both commands exited 0.
The other 28 clones and their snapshots remained and the control mount kept ID 289.

### Replace the server between attempts

Start the published server on an isolated socket,
place a due entry with a stale request nonce in the disposable Git directory
and run the regular client.
The forwarded command returned Git's answer.
The server stayed alive and left the waiting record and the next claim.
An immediate command created no further claim.
Stop the fixture server and start the new one on the same socket.
After the next gap,
the same Git command retired the stale request without changing the intent,
sweep property or mount.
The test replaced its own server explicitly.
It did not exercise a package upgrade on an active account.

## Recover a late result in the checkout at 2026-12-12T23:54:22+00:00

Codex tested this on the disposable encrypted pool with real ZED and the published root handler.
The findings are unapproved.
No checkout or service on the workstation was moved for these tests.

### Let the full receipt wait expire

Stop the guest event service,
keep the checkout accessible and start a detached worktree add.
Leave the service down through the whole 30 second wait.
While the command waited,
the pending folder gained the next retry claim.
The request remained durable after exit 1.
Clear the queued events in the isolated guest and resume the service.
The test checked the missing receipt again before forwarding
`git rev-parse --is-inside-work-tree` through a client and server in their own runtime folder.
A fresh event resulted in an answer for the original request.
A further forwarded command retired the pending folder.

The receipt now confirmed the mount.
The binding still said `cloned` and the slot held a copy of the checkout's `.git` directory.
In the original checkout,
repeat `git worktree add --quiet --detach .claude/worktrees/lost-wait-new-deadline`.
That kept the binding nonce,
finished at `filled` and left a `.git` file.
Git in that slot then resolved its common directory to the checkout and could read the index.

Repeat the interruption on the removal of that worktree.
For the run at `8136ed0bc9`,
the discarded queues held six events on add and three on removal.
The removal also timed out,
and the next Git command after the gap recovered an unmount receipt for the original request.
The slot was unmounted.
The clone and origin snapshot survived.
In the first case with this failure,
a plain removal from the checkout declined because it could not check the unmounted clone for edits.
Asking to cancel the removal from the checkout with the slot's bare name restored the mount.

### Distinguish the command from the operation

The receipt wait at `b93059b095` omitted the retry route.
The change at `83e379635f` names the command and the server.
The published `doctor` reported the status of 28 clone requests when all 28 had answers.
The control at `93dbea7a1c` caught the misleading description of that check,
corrected at `0fcdf5daef`.
The check also printed a finding for the unresolved request before recovery and exited 0.
Its exit status alone does not prove all requests have answers.

At `b1418569c4`,
the unmount advice recommended an add.
The fix at `be83682ab6` distinguished unmount and reversal from add.
The add command actually read its result through the add route's own wait.
A guest run through the full deadline showed that its message still omitted the retry.
The control at `112bfcd8a5` failed and `8136ed0bc9` supplied the missing explanation.
Nextest on Kubernetes passed 220 selected tests with the retry and 117 without it.
Clippy passed in the production and test configurations.

A missing unmount receipt also led to advice about a holder when none had been identified.
The control at `4a513748fa` exposed it and `22898f5211` changed that branch.
The confirmed holder keeps its own advice.

### Check cancellation even when the command fails

The guest at `b1418569c4` restored the first clone and confirmed a mount receipt.
The cleanup error still said the removal was not reversed and suggested another removal.
The control at `39ecb891d6` caught the contradiction.
The correction at `059c2a1add` kept exit 1 and distinguished cleanup from the observed mount.

Use the second late unmount as a fresh case and the default build at `f3c9f2eb21` for the cancellation.
The command returned 1 with the missing claim folder and the advice to retain the staging folder.
The live mount at ID 325 had the original dataset GUID,
the answer named the new mount request and no pending entry remained.
A repeat left the same mount ID,
request value and receipt bytes.
The clone and origin snapshot count stayed at 30.
No force or manual cleanup was needed to inspect the files.

### Check the folder list against the handler's actual output

The handler left 154 empty folders and 154 regular JSON records in the guest cache.
The old `doctor` stopped at the first record with the finding that it was a file.
A test that looked up the expected folders at `6359eaf44d` passed with the defect.
The additional check at `f3c9f2eb21` measured the entire returned set.
With the file type filter disabled in the worker,
it got four entries when the fixture had two folders.
With the production code restored,
all 281 selected cases passed.

The change at `279c2089be` excludes only regular files with a complete record or temporary name.
The guest check reported the 154 folders as empty and at mode `0700`.
It still reported a directory created under a spare valid record name.
The fixture removed that directory with `rmdir`.
The test also covers a link to a file and a regular file whose name has no dataset number.
No staging claim writer or automatic deletion was added.

## The published retry and its recovery messages at 2026-12-13T00:12:39+00:00

Codex verified [Git 0.6.1-alpha.85][git85] at `4890b67321` and its lock entry at `9db47926b2`.
The release rehearsal was GitHub Actions run `49042790400`,
the release commit ran under `49042922608`
and the publication under `49043036552`.
Native Git and the wrapper verified the signature with a disposable public keyring.
Both Linux archives passed SHA-256 verification and the GitHub provenance check
against that commit and `cargo-publish.yml`.
The packaged README matched the released tree.
The published binaries passed the workflow smoke tests on x86-64 and ARM64.
Only the x86-64 binary was exercised here.

The checkout and global installations reused the archive.
The installed executable matched the extracted bytes.
Both the checkout and the account launchers reported the new version over Git `2.56.1`.
A detached checkout reproduced the exact committed lock.
The isolated checkout was removed after comparing its generated file to the pin.

In the encrypted guest with OpenZFS `2.4.4-1` and the installed `0.6.1-alpha.84` root handler,
Codex discarded the queued history events for an add and again for its removal.
The release recovered both while each caller waited,
with a receipt matching the requested dataset,
operation and nonce.
On an older commit server an unanswered retry remained available.
With the new server a later Git command retired the superseded request without a sweep.
The control clone retained mount ID `289`.

For a separate pair of operations ZED stayed stopped until each caller had exited with status 1.
Each reported its own unconfirmed operation,
the pending request and the opportunity to retry through the commit server.
`doctor` found one request without an answer.
After dropping the original events and resuming ZED,
ordinary `git rev-parse --is-inside-work-tree` calls triggered the missing work.

- After the late mount,
  the add had left the clone in phase `cloned`.
  Repeating the same add reached `filled` with its original nonce,
  linked the checkout's common Git directory and left no tracked changes.
- After the late unmount,
  cancellation restored the mount.
  It reported exit 1 because the missing staging claim could not justify cleanup.
  Repeating cancellation left the mount,
  request and receipt unchanged.
  Normal removal took only the intended clone and origin snapshot.

The closing check found matching current-boot receipts for all 28 surviving clones
and 156 empty staging folders at mode `0700`.
`doctor` also reported 156 retained root identities for missing slots
and 28 covered by mounts.
The root records stay in place so a new folder cannot inherit a recorded identity.
This check does not certify the workstation's backup or boot configuration.

## A matching root handler and the operation check at 2026-12-13T00:29:06+00:00

Codex installed the released x86-64 `0.6.1-alpha.85` image as the root handler in the encrypted guest.
Both its direct path and its ZED name reported that version.
The installation check passed.
With the matching published client and server,
discarding the first history notifications still let the waiting add and removal finish.
The receipts matched both operations for dataset `13861827144726759793`.
Removal retired only that clone and registration.
All 28 control clones remained.

The receipt's operation matters to diagnosis too.
In a [private guest view][wrong-operation] the published `doctor` counted an unmount receipt toward a mount.
The build at `6c93b8ad41` reported the two different operations.
It used the same comparison as the waiting command.
Changing only the nonce also produced a finding.
The unmodified receipts passed before and after both checks.
This control deliberately repeated a nonce and establishes no frequency of that condition.

[wrong-operation]: ../../../../doc/troubleshooting/git-zfs-doctor-counted-an-unmount-receipt-for-a-mount.md
## Holding duplicates while admitting an unanswered clone at 2026-12-13T00:59:51+00:00

Codex tested Git at `6e231ad6f2`.
The threshold remains undecided and the installed release stays at [alpha.85][git85].
The measurements use disposable builds inside the OpenZFS 2.4.4-1 guest.

- The public request check keeps its typed fields because the external guest control and `doctor` share it.
  The old scalar fields are gone.
  A first fixture failed when the real receipt publisher rejected a non-UUID boot name.
  Valid distinct boot IDs passed all 43 selected host tests.
  On OVH both Clippy modes and all 357 selected library and source checks passed after restoring the production source.
- The worker produced optimized controls from one checkout using the same build cache.
  Each copy matched its digest at the guest.
  The controls used the shipping root entry name and event environment.
  The first exploratory namespace inherited the guest receipt directory.
  Its receipt recorded a namespace-local mount ID.
  A pass in the original namespace restored the correct IDs and every one of the 28 mounts matched its receipt.
  The comparisons then mounted separate receipt and sweep directories inside each private namespace.
- A one millisecond allowance per hour admitted a first pass,
  charged 50 milliseconds and held a duplicate with status 2.
  The mark and budget had root ownership and mode `0644`.
  A parent event,
  a missing child and a nested name also held.
  An unrelated dataset was filtered out before admission.
  With the matching receipt moved away,
  the build without the exception held and left it missing.
  The build with the exception admitted the same event,
  replaced the receipt and raised the original window's charge to 99 milliseconds.
  The next repeat held.
  The build without any budget ran and consumed the mark.
- Across 588 interleaved held events for the same clone,
  each even-sized sample used the mean of the middle observations.
  The seven rounds gave a median ratio of 1.0094 for reading the request and receipt versus omitting the exception,
  with a range from 0.9917 to 1.0315.
  Identical builds ranged from 0.9503 to 1.0490.
  These runs did not distinguish the added read from ordinary variation.
- Another 240 invocations compared held,
  filtered and full passes in five interleaved rounds.
  Identical controls ranged from 0.9448 to 1.0320.
  A held event with the exception took a median 0.5711 of a full invocation,
  ranging from 0.5641 to 0.5850.
  A full invocation cost 63.0259 times the same binary dropping an out-of-scope event,
  ranging from 61.2424 to 63.6328.
  A held event still runs the compatibility gate.
  The comparison did not isolate its share of elapsed time.
  No timing arm changed the saved charge.

The command deadline controls in this record cover the waits on real adds and removals.
The per-pass budget and the separately chosen 30 second maximum command retry delay govern different work.

## Command deadlines and recovery with the budget spent at 2026-12-13T01:09:46+00:00

Codex compared the published [alpha.85][git85] client and commit server against root handlers built at `6e231ad6f2`.
Only the disposable encrypted guest's handler changed between trials.
After each trial the released handler was restored and its digest checked.
The candidate used one second of charged pass time per minute.
That value was a measurement setting and remains undecided.

### Compare ordinary commands

Each trial started with 28 mounted worktrees.
A normal add and removal each produced three history events.
The 30 commands across three interleaved rounds produced 90 events and 90 corresponding filter decisions.
All waits succeeded and left no pending request.

- With the allowance already spent and the receipt exception active,
  six adds and six removals each ran one pass,
  held one event and dropped one out-of-scope event.
  Each of these paired trials used 21 actual passes to reach the limit.
- With no budget,
  six adds ran a pass each and six removals ran two passes each.
  Three adds and three removals with available time and no exception had the same per-command counts.
- The elapsed add ratio with a spent allowance and the exception versus no budget
  had a median of 1.0038 and ranged from 0.8718 to 1.0147.
  The identical controls ranged from 0.7547 to 1.0540.
  For removal the median was 1.0169 with a range from 1.0097 to 1.0997.
  The identical controls ranged from 0.8169 to 1.2036.
  Neither comparison separates the effect from variation between identical runs.

The first collection failed on a null journal message.
Of the same 12 entries,
three JSON messages were null by default and all were strings with `journalctl --all`.
The rerun included long messages and required a string per decision.
An attempt to move a spent test record from `/run` to `/opt` returned `EXDEV`.
The repeated trials saved their records on the original filesystem.

### Force both deadline failures

With the same spent allowance and the exception compiled out,
the add hit its 30 second deadline with three held events and one dropped event.
Removal hit its deadline with two held events.
Neither ran a pass.
Each left one unanswered record.
The error path was exercised separately from the successful command samples.

- The late mount contained a copied `.git` directory.
  Once `doctor` showed all 29 receipts answered,
  the same detached add finished registration,
  replacing the copied directory with the pointer file and clearing the retry.
- The late unmount kept the clone.
  Checked cancellation restored the original GUID,
  a matching mount receipt,
  its Git pointer and a clean worktree at the original revision.
  The command exited 1 at `claim-folder`.
  The mode `0700` staging directory and root-owned record stood without a staging claim.
  This is the documented retention in [issue 6678][retention].
  A new removal after checking the mount and files succeeded with the exception enabled.
  The staging pair remained.
- The original 28 mounts and snapshot count stood after the controls.
  The primary control kept its mount ID and the released handler was back in place.

## What a held event and an incomplete listing mean at 2026-12-13T01:24:13+00:00

Codex ran the [allowance controls][measured-charge] against the limit in the source.
All seven passes over 4,097 children reported 27 attached and 4,069 refused.
The child outside the listing kept its mount.
A large pass can run past the allowance.
The observed 7,102 millisecond charge held the next event without changing the receipt or the window.

The old summary called the partial list the parent's child count.
The stopped-listing control in `c1cd62aac9` reproduced it.
All 25 selected enumeration and handler controls passed with `5b7a6ce5df`.
The new wording awaits a check with the built program.

A file at the account's cache path and a loop at the claim directory each produced `NoStagedFolder`
in the controls at `5404939cee`.
At `b091620e44` all 90 selected cancellation and cleanup tests passed.
The report names the unreadable path and keeps the files.
A missing claim after an actual reversal still cannot prove ownership of an existing folder.

The unconfigured doctor text at `27afefd364` failed without the new details.
At `895595f167` the complete report and 52 related controls passed.
The guest's `run.1905` still existed after a successful sweep.
This confirms that the filename alone cannot establish a live owner.
At `fd7a16967c` all 371 selected report,
budget,
ownership and source controls passed.
They include real written claims before and after release,
a mark that retains its bytes and timestamp,
expired and current windows,
a malformed record,
a link and a directory with excess permissions.
The ordinary account and root still need a built-program check.
The installed release is [alpha.85][git85].

[measured-charge]: ../../../../doc/planning/cli-git-zfs-lost-last-event-triggers-design.md

## Check the newest claim and the end of a listing at 2026-12-13T01:49:11+00:00

Codex compared the released handler with the revised report on the encrypted guest.
The release counted 4,096 of 4,096 children when 4,097 existed.
The revised build called them listed children,
said that the total was unknown and gave the reason the listing stopped.
Both completed the same 27 attachments and 4,069 refusals.
The run removed only the temporary children,
restored the published handler and checked the original 28 mounts against their receipts.

### Distinguish the owner evidence

The report inherited a writer's advice to remove an unreadable claim.
It also described a claim from another PID namespace as a live process.
The controls in `a3fb90c74c` and `bb8c08d5db` failed before `066f20ffdc`.
The report and writer now share the same observations and give advice for their own operations.
The 42 selected ownership and sweep controls passed on the workstation.

The guest isolated the sweep and receipt directories in a private mount namespace.
The test build with an allowance recorded 1,019 ms in 21 passes before holding the next attempt.
The candidate at `4b7cee8729` read the saved window and reported the limit inactive.
The account could see the newest generation and the pending mark.
Only root could read the claim.
Root saw a released record,
a malformed record,
a recent claim from another PID namespace and one dated ahead of the clock.
Only the recent one was held by age.
The uncertain cases kept the claim and named it without advice to delete it.
Every inspection preserved the bytes,
inodes and modification and change times of the private records.
The guest's external sweep records and receipts matched their original checksums.

### Refuse cleanup without evidence

The disposable OVH checkout restored the old fallback for a failed mount read.
Nextest reported `Removed { record: true, claim: true }` when the table was missing.
Restoring the guard in `75c6aa264d` kept the folder and records.
The checks also cover an empty table,
a partial final row and a malformed row after real rows.
A complete table with no covering mount permits the expected cleanup.

The released cancellation command followed a link to an unrelated folder's pointer.
When the same slot held a named pipe with no writer,
the command stayed blocked until the control stopped it.
The build at `d8c6406f00` refused both names with exit 1 and named the folder.
Each run also distinguished an absent name and a real empty directory.
The target file,
requests,
slot names and mount receipt stayed intact.

The pod denied an unprivileged user namespace with `unshare: Operation not permitted`.
All 32 affected sweep cases passed by their complete names on the host.
The busy staged unmount passed there too in the 94 selected cancellation and file checks.
At `d8c6406f00` the pod passed 945 selected tests and both Clippy configurations.
These checks leave release qualification open.

## Check the first cancellation lookup at 2026-12-13T01:56:28+00:00

The earlier cleanup check in `b091620e44` could only run after cancellation had established a removal.
An earlier proof treated every failed staging lookup as absence.
With an active mount and no plan,
the released command told the caller there was no removal even when the cache was inaccessible.

Codex ran the command as the checkout account in a private mount namespace over the encrypted guest.
With the cache absent,
both versions refused the untouched slot with exit 2.
When a file blocked the cache lookup,
the published version gave the same answer.
The candidate returned exit 1 and named the account record and the error.
The receipt,
requested state,
slot names and the account file stayed intact.

The control in `5f063d6eba` reproduced the status mismatch before `173b6f4a3d`.
It also proves a recorded unmount still identifies the removal when this lookup cannot.
The host passed the 89 selected checks.
The pointer split initially changed the public path of `cancel_refusal::of_pointer`.
The published names check caught it.
Commit `e2d4b715d3` moved the messages and preserved the function at the published path.
All 78 selected cancellation and public name checks passed.
The 14 focused checks after `9aba78c027` and the Rust formatting check passed.
The [Dylint driver][dylint-gap] still could not run the closure rule.

[dylint-gap]: ../../../../doc/troubleshooting/dylint-linting-call-to-declare-lint-misses-the-trailing-comma.md

## Check the published claim and cancellation changes at 2026-12-13T02:13:29+00:00

Codex checked [Git `0.6.1-alpha.86`][git86].
These checks await owner review.
The sweep time limit was inactive in this build.
The project selected the allowance and window on 2026-12-13.

### Check the downloads and installed programs

[The rehearsal][git86-rehearsal] passed.
[The release][git86-release] produced `955b9e0b35` with only the Git and fuzz manifests and locks changed.
Native and wrapped Git both verified the commit signature with the public release key.
GitHub also reported a valid signature.
[The publication][git86-publish] passed the native x86-64 and ARM64 GNU smoke tests.
Both archives matched the release digests and the published checksum file.
Both GitHub attestations named the release commit and the `cargo-publish.yml` workflow.

Codex generated the checkout lock in a clean worktree and verified the 69 tool rows.
Only `cargo:monochromatic-git-policy-cli` moved.
The committed lock in `ee768a33f1` matched that generated file byte for byte.
The main checkout retained its separate local `rumdl` change.
The frozen installs reported one install each,
59 unchanged global tools and 68 unchanged checkout tools.
The checkout's `current` link follows the global installation.
Both paths and the running commit service matched the downloaded x86-64 executable byte for byte.
All three launcher paths reported the new release and found this checkout.

The `git` and `git//gpg` profiles remained in enforce mode.
The [public keyring rules][keyring86] remained in the root-owned local include.
The active audit file and its preceding rotation contained 5,611 events from 00:06 to 02:12 UTC.
The only two AppArmor denials named another profile.

### Check both ends of live event delivery

Codex used the verified x86-64 release for the command,
commit server and ZED history event handler in the encrypted OpenZFS fixture.
The private tests distinguished the absent cache from an unreadable path.
A pipe without a writer and a linked path returned a refusal.
The account and root inspections preserved the owner records and receipts.
An account can see the generation.
Only root can read the protected ownership record.

With no test overrides,
an add and a removal took the registered tree count from 29 to 30 and back to 29.
The root record advanced from `run.1910` to `run.1912` and then `run.1914`.
Each answer matched the operation and request nonce.
The check found all 28 original clones mounted with available keys.
The original slot retained its mount ID and receipt.
The extra dataset and Git worktree registration were gone.
No unanswered request or further pass remained.
Both `doctor` calls found receipts from this boot for all 28 clones.
The account reported 178 empty staging folders at mode `0700` after removal,
up from 177 under the [retention rule][retention].

This fixture ran ZED for the live test.
It lacked the boot reconciliation unit and the checked ZED enablement link.
The root command without `HOME` reported the account staging check as unknown.
This run establishes live behavior only.
It does not establish an unattended boot of this release or readiness to move the workstation checkout.

## Reboot the published handler with encrypted worktrees at 2026-12-13T02:20:35+00:00

Codex checked the [published release][git86] again in the disposable Arch Linux guest.
This account is unapproved.
Only the guest restarted.
Its CachyOS kernel was `7.3.5-1-cachyos` and the OpenZFS module reported `2.4.4-1`.
The guest imported its own file-backed pool by GUID and loaded the checkout and cache keys from guest storage.
That deliberately avoids an operator at boot.
It does not test the workstation's key supply or backup job.

The installed helper wrote the boot units.
Codex enabled the import fixture,
ZFS targets,
ZED and the gate.
The gate passed `systemd-analyze verify`.
The offline check of the propagation service could not see the checkout mount unit.
The running manager had learned it from `/proc/self/mountinfo` and showed the expected `Upholds` dependency.
The service was active.
The guest had no manual page viewer,
so the checks of the distribution's ZFS services used `--man=no`.

After the guest agent reconnected,
the boot ID had changed.
The probe passed and the service finished without an interactive command.
Before starting Git,
Codex compared the 37 ZFS name,
GUID and mounted rows,
the 28 snapshot names and GUIDs and the 29 requested-state rows against the saved lists.
They matched.
The service logged 15 attachments and 13 slots held by another handler.
Every one of the 28 clones was mounted with its key available.
For each clone the receipt matched the live dataset GUID,
nonce,
operation,
source,
canonical path,
mount ID,
device and inode.
The receipts reported success.
All 29 Git registrations matched the saved list and all 28 clones had clean status.
The original 206 root identity files passed their saved checksums.

The checkout device changed from 55 to 50,
the watched clone's from 58 to 67 and the cache's from 60 to 48.
The folder inodes,
owners and modes matched the saved values.
The cache record still said 60.
The [cache decision][cache-identity-boot] checks the source and root inode and records the device for information.
The published client added and removed a fresh clone as the account through live ZED.
Registrations went from 29 to 30 and back to 29 and the newest claims from `run.1` to `run.3` and `run.5`.
The watched mount and receipt stayed in place.
The 28 receipt comparisons passed again.
A missing newline in the test command joined a timestamp argument to the final comparison.
Codex ran the remaining read-only comparisons separately and verified the cache and checkout records,
registrations and pool inventory without repeating either mutation.

The account's `doctor` passed readiness,
service wiring,
ZED wiring,
propagation and the staging check.
It reported 179 empty staging folders and 179 retained records for absent slots.
It could not inspect the covered directories of the 28 mounted clones or the checkout underlay.
The backup and Sanoid checks were unknown.
At 2026-12-13T02:22:26+00:00 Codex checked the 27 extra peers for changed or ignored contents.
Each had a clean working tree and only the empty worktree container under `.claude`.
The published wrapper removed each peer that had reattached in the new boot.
Each removal returned its own successful unmount receipt and retired its dataset and Git registration.
The checkout and the watched clone remained with the watched mount and receipt unchanged.
One origin snapshot remained.
The account now reported 206 empty staging folders.
[Issue 6678][retention] closed after documenting this retention.
The new observations agree with that rule.
Keep each empty folder unless a claim establishes who made it.

At 2026-12-13T02:24:12+00:00 Codex checked the remaining clone.
Its detached commit was an ancestor of the checkout tip and it held no changed or ignored files.
The same client removed it and left the checkout alone with no clone snapshots or requests.
The account reported 207 empty staging folders.
The gate withdrew readiness and stopped successfully.
The pool exported with no remaining ZFS mounts.
Codex retained the measurements and verified the guest was gone from the machine list,
libvirt and disk at 2026-12-13T02:25:21+00:00.
The workstation checks remain open.

[cache-identity-boot]: ../../../../doc/decision/cli-git-zfs-staging-under-cache.md

## Remove a merged worktree while the real service is removing it at 2026-12-13T02:37:50+00:00

Codex ran the [issue 6648][removal-race] timing with the [published wrapper][git86],
its own commit service and `/usr/bin/git` on the workstation.
These were disposable repositories with separate homes,
journals and sockets and no remote.
The results are unapproved.
No real checkout was slowed down or removed.

Each repository began with a tracked file.
The wrapper created a worktree on a fresh branch.
A commit changed that file on the branch.
The worktree had no changes and its ignored contents were an empty worktree container.
The wrapper merged the branch into `main` with `--no-ff`.
In the ordinary control the service removed the worktree and registration.
A script substituted for Git failed to intercept that removal.
Tracing child starts identified the actual Git and its first unlink.

For the slow case,
`strace` followed the private service and delayed only the native unlink of the linked worktree's `.git` file.
The delay was 12 seconds to cross the bulk notice at 10 seconds.
The service reported `still waiting for git worktree remove` with the native process ID.
The worktree and registration were still present.

- A competing command while that process held the folder refused with exit 1.
  Its explanation named the same process and its open file.
- In a fresh repository the competing command opened the linked worktree's `.git` file.
  A separate trace delayed return from that open for 4 seconds,
  longer than the unelapsed part of the native unlink delay.
  Both traces marked the calls `DELAYED`.
  The service completed removal during that read.
  The command exited 0 with one line beginning `monochromatic-git-policy-cli: nothing was removed here`.
  That line named the missing worktree and confirmed that no registration remained.
- A fresh command with the same operand after removal exited 128.
  Git reported `is not a working tree`.

The merged commit and changed file remained on `main`.
Only the main worktree stood in each checked repository.
The service exit logs recorded its termination.
The test exercises the timing in the report and the current answer.
It does not establish which process checked the missing path in the historical failure.

[removal-race]: https://github.com/Aquaticats/Monochromatic/issues/6648

## Check the published failed job and lock fixes at 2026-12-13T04:12:27+00:00

Codex checked [Git `0.6.1-alpha.88`][git88].
This record awaits owner review.

- The lock walk treated a displaced `Cargo.lock` as a held Git lock.
  The reproduction at `9dca66c0e6` failed before the fix in `2be3dbbe91`.
  Private queue storage must also be skipped outside `refs`.
  The name of a branch can include the same folder names.
  The control at `cc56e57265` exposed that distinction and `4f6de32192` kept real ref locks visible.
- The review name at `5859b42599` contained a removal record.
  The repair at `fd3c0f842c` checks the job kind in the filename before reading the record.
  The claim at `9c4f0f8d46` crossed its deadline.
  Commit `c2aee5e647` rechecked the held item before the rename and on refusal.
  In a disposable worker each of the four reversions failed its control.
- [The rehearsal][rehearse88] ran at `caa8b222b7`.
  The release parent `f887f3c9cf` also removed a re-export outside the folder index.
  [The release][dispatch88] created `abc4d36e43`,
  changing just the Git and fuzz manifests and lockfiles.
  System Git and the wrapper verified its signature.
  GitHub reported `valid`.
  [The publisher][publish88] passed both native GNU smoke tests.
  Both archives matched the listed files,
  checksums and release digests.
  GitHub CLI verified both provenance statements and Codex checked the subjects,
  source commit and workflow.
- The clean lock matched `c83de3832e`.
  The unrelated `rumdl` change stayed in the working directory.
  The global install changed one tool and reused 59.
  The repository reused all 69.
  Both installations and the live commit service at PID 3467146 matched the published x86-64 file.
- The [published comparison][failed-jobs-88] covers the failed queue on a disposable tree.
  Of 1,436 generated records only 43 names needed metadata reads.
  On both Btrfs and ZFS the displaced lock fixture kept all 516 foreign holders and retired all 509 ended local holders
  by the third invocation.
  With a real ref lock each of the six invocations preserved all 1,025 original holders.
  Neither arm used the live checkout's queue.

## Check the published file modes at 2026-12-13T04:33:01+00:00

Codex checked [Git `0.6.1-alpha.89`][git89].
The release and findings await owner review.

- [The rehearsal][rehearse89] ran at `7ada64c586`.
  At `328b275598` the size control accounted for the host filesystem threshold.
  [The release][dispatch89] changed the Git and fuzz manifests and locks to produce `2c2445b191`.
  System Git and the wrapper verified the signature.
  GitHub reported `valid`.
- [The publisher][publish89] passed the native GNU x86-64 and ARM64 smoke tests.
  The downloaded archives matched the release digests and checksums.
  GitHub CLI verified both attestations.
  Codex matched the signed subjects to both files,
  the source commit and the publishing workflow.
- A clean generated toolchain lock matched the pin at `9222619fdc`.
  The workstation kept the unrelated `rumdl` edit.
  The global install changed one tool and reused 59.
  The repository reused all 69.
  The installations and live commit service at PID 3519737 matched the published x86-64 binary.
- [The private mask diagnosis][private-mask-89] separates file creation from permission to enter the result folder.
  The writer sets the mode on its new descriptor before publishing the file.

## Exercise encrypted removal at 2026-12-13T04:43:53+00:00

Codex ran the published x86-64 executable in a local disposable OpenZFS guest.
The guest had no external network.
These are handler and mount checks.
The evidence for a real reboot is the `.86` run.

- The initial request lacked startup readiness.
  The wrapper refused it.
  After the empty probe snapshot and startup reconciliation,
  the ordinary account made an encrypted clone.
  Shutdown unmounted it and retired readiness.
  Startup attached it again on a different mount ID with the same intent.
- Removal without a cache pin refused and left the clone mounted.
  With a verified pin the event daemon completed removal.
  Codex stopped the daemon and repeated the request with a direct handler under `0077`.
  The trace showed a mode change to `0644` on the temporary JSON file before rename.
  The handler and the caller both exited successfully.
  The account read both staged records.
  Only the main registration remained,
  with no clone datasets or origin snapshots.
- The guest ran the built wrapper tests from a reusable nextest archive.
  Supplying private home and runtime directories corrected the first harness run.
  The disabled block cloning case had expected a branch reached only after an attempt.
  At `4d1308967b` the control checks the early decline and the ordinary checkout instead.
  It passed with the same executable.
  The source measurement needed the matching `src` folder at the compiled path.
  The guest received it from the release commit.
- For 4,794 files and 203,385,197 source bytes across two alternating rounds,
  Git's checkout added 57,170,944 bytes and the clone added 15,523,328.
  The difference was 41,647,616 bytes on this fixture.
  The counter reported 21,185,536 cloned bytes.
  A separate 800,000 byte control shared 499,200 bytes within a dataset
  and none across datasets with the same or different keys.
  This does not estimate savings on the workstation.

## Check the released process diagnostics at 2026-12-13T05:31:39+00:00

Codex verified [Git `0.6.1-alpha.90`][git90] and the running commit server.
This is an unapproved record of the checked paths.
The rehearsal was `49070622912`,
the release run was `49070994069` and the signed commit was `8b87c7cc67`.
The GNU/Linux jobs in `49071110416` ran the command on x86-64 and ARM64.
Each archive matched the checksum list and its verified GitHub attestation named the expected digest,
source commit and publishing workflow.

The frozen global install put one tool in place and found 59 unchanged.
The repository reused the same tool and found all 69 unchanged.
Both the global executable and the running server's `/proc/3669048/exe` matched the extracted x86-64 binary byte for byte.
The global command and both repository entry points reported Git `2.56.1` and the new wrapper,
then returned the main checkout path.
The generated lock at `0f323ef8ab` passed the digest check on all 69 rows in the clean checkout.
The main checkout retained its separate uncommitted `rumdl` change.
The release verification worktree was removed after comparing its files with the main checkout.

The [installed command checks][git90-results] cover a failed start,
a lost result and the shell fallback.
They leave the retry budget unchanged.

[git90]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.90
[git90-results]: ../../../../doc/troubleshooting/git-recommends-reinstalling-after-a-refused-start-or-lost-wait.md

## Restore the directory dependency check at 2026-12-13T04:46:21+00:00

The abandoned lock scan needed the name of the job directory.
Importing the record reader for that name brought the scan back to commit preparation through the merge code.
Codex moved the name into the shared naming module and removed the stale dependency link
in `1d4b46d91b` and `e29ace563c`.
Both Clippy configurations passed.
Of 133 selected unit checks,
111 passed on ZFS and 22 required and passed on Btrfs.
All 22 selected built wrapper repair cases passed on Btrfs too.
The folder lint reported zero errors.
The [Dylint failure][macro-89] still prevents the separate closure check from running.
This source change follows the published build.
Owner review is open.

[git89]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.89
[rehearse89]: https://github.com/Aquaticats/Monochromatic/actions/runs/49065899995
[dispatch89]: https://github.com/Aquaticats/Monochromatic/actions/runs/49066253694
[publish89]: https://github.com/Aquaticats/Monochromatic/actions/runs/49066357141
[private-mask-89]: ../../../../doc/troubleshooting/git-zfs-removal-progress-unreadable-under-a-private-creation-mask.md
[macro-89]: ../../../../doc/troubleshooting/dylint-linting-call-to-declare-lint-misses-the-trailing-comma.md

[git88]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.88
[rehearse88]: https://github.com/Aquaticats/Monochromatic/actions/runs/49063674788
[dispatch88]: https://github.com/Aquaticats/Monochromatic/actions/runs/49064191519
[publish88]: https://github.com/Aquaticats/Monochromatic/actions/runs/49064285185
[failed-jobs-88]: ../../../../doc/troubleshooting/git-status-opens-unrelated-failed-jobs.md

## Check the lock record release at 2026-12-13T03:20:39+00:00

Codex checked [Git `0.6.1-alpha.87`][git87].
The release and the findings await owner review.
The encrypted reboot evidence applies to `.86`.

- [The rehearsal][rehearse87] passed at `97b1d9102c`.
  [The release][dispatch87] produced `765b87553e`.
  Only the Git and fuzz manifests and locks changed.
  System Git and the wrapper both verified the release key signature.
  GitHub reported `valid`.
- [The publisher][publish87] passed the native GNU x86-64 and ARM64 smoke tests.
  Both archives matched their digests,
  checksums and expected file lists.
  GitHub CLI verified both provenance statements against the source commit and publishing workflow.
  The signed subjects identified the downloaded archives by name and SHA-256.
- The generated lock in a clean worktree matched the committed lock at `9c35d2f50f`.
  The workstation kept the unrelated `rumdl` edit.
  The global install changed one tool and reused 59.
  The repository install changed one tool and reused 68.
  Both `current` paths selected the same executable in the global store.
  The repository did not need a second version directory.
  Both files reached via the links and the running commit service at PID 3225500
  matched the extracted x86-64 binary byte for byte.
  All three public paths returned `.87` and the main checkout.
  Codex removed the verification worktree after checking its changes,
  ignored files and users.
- The [lock tests][recordwalk87] passed with sets of ended and foreign records in ZFS and Btrfs fixtures.
  A linked holder directory received no writes.
  Each ordinary directory received one.
  A separate test reproduced a remaining obstacle on the workstation.
  In `.87` a saved `Cargo.lock` could make cleanup read the first group over and over.
  The displaced lock check with [Git `0.6.1-alpha.88`][git88] verified recovery on both file systems.
  A genuine lock under `refs` still protected every record.

### Measure the installed command

The 2026-12-13T03:16:01+00:00 run used 29 worktrees,
4,200 refs and the same `HEAD` throughout.
Codex rotated two system Git invocations,
the extracted release as installed and its launcher through each group.
It compared outputs and exit codes with `GIT_OPTIONAL_LOCKS=0`.
The ratios compare the launcher to the mean of the paired system runs.
The control divides one system run by the other.

- `--version` measured 2.461 times native (2.167 to 2.650).
  The control measured 0.855 (0.711 to 1.235).
- `rev-parse HEAD` measured 1.877 times native (1.526 to 1.983).
  The control measured 0.966 (0.867 to 1.184).
- `rev-list --count origin/main..origin/main` measured 1.735 times native (1.386 to 1.965).
  The control measured 1.026 (0.869 to 1.343).
- `status --short --untracked-files=no` measured 4.038 times native (3.586 to 4.533).
  The control measured 0.980 (0.779 to 1.188).
  A separate system call trace found reads of both holder records and failed review records.
  The trace counts alone cannot attribute the time to either group.

[git87]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.87
[rehearse87]: https://github.com/Aquaticats/Monochromatic/actions/runs/49059330284
[dispatch87]: https://github.com/Aquaticats/Monochromatic/actions/runs/49059564062
[publish87]: https://github.com/Aquaticats/Monochromatic/actions/runs/49059707389
[recordwalk87]: ../../../../doc/troubleshooting/git-lock-record-cleanup-stays-on-the-same-files.md

[git86]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.86
[git86-rehearsal]: https://github.com/Aquaticats/Monochromatic/actions/runs/49053486486
[git86-release]: https://github.com/Aquaticats/Monochromatic/actions/runs/49054081498
[git86-publish]: https://github.com/Aquaticats/Monochromatic/actions/runs/49054201215
[keyring86]: ../../../../doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md

[git85]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.85
[keyring84]: ../../../../doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md
[git84]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.84
[git83]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.83
[event-runbook]: ../../../../doc/runbook/zfs-checkout-migration-and-boot-setup.md
[t82]: ../../../../doc/troubleshooting/cargo-shadow-git-timeout-tests-leave-a-sleeper-in-the-process-group.md
[git82]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.82
[git81]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.81

[git80]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.80
[cargo45]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-cargo-shadow-v0.1.5-alpha.45
[cargo-delta]: ../../../../doc/troubleshooting/cargo-shadow-packed-delta-commit.md
[retained]: ../README.md
[retention]: https://github.com/Aquaticats/Monochromatic/issues/6678

[git79]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.79
[copy79]: ../../../../doc/troubleshooting/git-copy-removes-staging-data-without-proof-the-maker-exited.md
[order79]: ../../../../doc/troubleshooting/git-btrfs-old-tree-generation-accepts-an-earlier-snapshot.md
[probe79]: ../../../../doc/troubleshooting/git-zfs-start-probe-timeout-reports-no-step.md

[retry78]: ../../../../doc/troubleshooting/git-zfs-removal-reports-snapshot-loss-before-any-delete.md
[private78]: ../../../../doc/troubleshooting/git-zfs-removal-deletes-snapshots-while-a-private-copy-is-mounted.md
[git78]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.78
[git77]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.77

[git76]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.76

[git75]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.75
[git74]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.74
[directory-start]: ../../../../doc/troubleshooting/git-doctor-cannot-leave-an-inaccessible-starting-directory.md

## Install the Git and Cargo milestones at 2026-12-13T20:32:32+00:00

Codex checked the releases and the running programs.
Owner review and workstation cutover remain open.

- Git `0.6.1-alpha.98` used version run `49156143181`,
  signed commit `f598882e52` and publish run `49156277447`.
  Cargo `0.1.5-alpha.49` used `49156181909`,
  `4b1c3ec8a8` and `49156402992` respectively.
  Both release tags start with the crate name followed by `-v`.
  The GNU Git downloads and the GNU and musl Cargo downloads covered x86-64 and ARM64.
  The checksum file for each release and each digest GitHub returned matched the downloads.
  Codex verified each attestation against the publishing workflow,
  source commit and archive hash.
- `mise run toolchain:update -- cargo:monochromatic-git-policy-cli cargo:monochromatic-cargo-shadow`
  generated the two release rows separately on a clean checkout and on the workstation.
  All six URLs and hashes matched the published files.
  The lock in `8e4bf6f9cc` matched the clean file byte for byte.
  The working checkout kept the unrelated `rumdl 0.4.2` change.
  Its frozen install reported three installations,
  66 unchanged and zero failures.
  The global lock changed only Git and the frozen global install reused all 60 entries.
- The running commit server at PID `2080646` and the installed Git matched the x86-64 release.
  Its SHA-256 was `64f2e910d7cf10d3f19349a588d1e9c9b6a1bbf0f701b7cade13bf81a2fd192a`.
  The service answered `git monochromatic-git-policy-cli service status`.
  Git dispatched to `/usr/bin/git`.
  Its root command and the guest hook both ran the released version.
  The [guest checks](zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md)
  cover interruption and recovery.
  The workstation doctor still found no configured route.
- The installed Cargo matched the x86-64 GNU release.
  Its SHA-256 was `1732e171eae2ca1cc9e18cd0cbe2e9ab9e63deafb5cb43b08142135115dc9e8c`.
  The [packed commit fixture](../../../../doc/troubleshooting/cargo-shadow-packed-delta-commit.md)
  produced identical metadata and working inputs.
  The trace had three Git starts instead of four.
  It omitted `cat-file --batch-check` and kept the same base for `show` and `ls-tree`.
  This counts processes on one fixture.
  There is no elapsed time claim.
- The installed pnpm and mpm wrappers dispatched to the real tools.
  The search wrapper ran `rg` on `AGENTS.md` and found the release timing rule.
  [Alpine verification](../../../../doc/decision/static-musl-release-archives-of-the-four-shadow-tools.md)
  covered the four published shadow launchers and a repeated frozen installation.
