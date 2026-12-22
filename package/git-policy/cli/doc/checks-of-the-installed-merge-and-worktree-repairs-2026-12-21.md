# Checking ordinary Git merges and worktree repairs

## Incoming packages at 2026-12-21T00:34:04-05:00

Codex checked issue 7034 against merge parents and the commit service log.
The version check change in `1c2d2c2eddd` reached release `0.6.1-alpha.118`,
installed at `a2c44c30d5e`.
The service log shows `0.6.1-alpha.121` processing merge `2eac2f35948` and pushing it to `main`.
The first parent lacked the advisor packages `evidence-size` and `reviewer-prompt`.
Both kept version `0.0.1` from the incoming side.
Existing advisor versions rose in the same merge.
The service on `0.6.1-alpha.122` also pushed `5f7729000f0`,
which introduced the advisor Claude Code MCP package.
These were ordinary project merges.
Codex closed issue 7034 with the delivery and use evidence.

## Time before a link repair at 2026-12-21T00:33:46-05:00

For issue 7010 Codex read completed relink records in the main checkout's
`.git/monochromatic-git-policy-cli/work/done` and the commit service log in the runtime directory.
The interval began at 2026-12-20T00:00:00-05:00.
The log spans releases `0.6.1-alpha.121` through `0.6.1-alpha.124`.
`ask_relink` in `service_work_drain_waves_of_one_kind.rs` logs `relink_ms` at the end of a successful call.
Subtracting that duration and the record's creation time from `at_ms` estimates the delay before that call.
For retries the result includes the failed attempts.

There were 208 success lines and 279 completed records.
Codex restricted the calculation to repository paths with exactly one success line and one completed record,
leaving 95 pairs.
The other 71 completed records without a success line and the 14 failed records cannot establish a duration.
No relink was pending or claimed at inspection.

- Among 94 pairs with no retries the median delay was 20 ms,
  the 90th percentile was 84 ms and the maximum was 1,961 ms.
- The other pair had two failed attempts,
  including a pnpm lockfile check refusal.
  It took 240,113 ms to reach the successful attempt.
- The median duration of the successful repair itself across the 95 pairs was 4,844 ms.

This sample cannot show how long an add waited when no service took its record.
The dedicated test in which a service reads the wake but never claims the record passed.
The missing offline metadata and failed online retry tests for issue 7122 passed too.
The log contained no successful relink with the online fetch note.
Codex left these issues open for the affected conditions in normal use.

## Branch queries at 2026-12-21T00:38:16-05:00

The issue 7019 fix is on `main` in `60666161829`.
Codex ran the nextest controls for a push whose branch question could not start
and a deleted branch whose refs could not be read.
Both passed.
The tests check that the retry names the failed question and scratch folder and distinguishes a missing branch.
This check cites no ordinary incident under the published fix or owner sign-off.

## Checkout migration fixtures at 2026-12-21T00:41:05-05:00

Codex reran the issue 6420 controls on the local Btrfs filesystem.
The first fixture name fell outside the [Git profile's test directory rule][test-root].
The kernel audit log showed the `git` AppArmor profile denying creation of the fixture's `.git` directory.
The first run passed the real subvolume exchange but failed ten cases at `git init`.
The plain directory controls and the separate relink and branch query controls passed.

Codex set `CLI_GIT_REAL_BTRFS_ROOT` to a disposable directory matching the existing rule.
The new selection ran all eleven Btrfs tests and passed,
including actual subvolume exchange,
concurrent writes,
hard links,
named pipes and rollback.
There were no `REAL BTRFS CONTROL NOT RUN` lines.
No security profile or mount changed.
This confirms the covered cases.
It does not settle the remaining [rollback review and concurrent write windows][migration].

[test-root]: ../../../../doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md#git-on-the-btrfs-test-mount-at-2026-12-12t0528330000
[migration]: ../../../../doc/audit/eight-issues-that-wait-for-the-owners-sign-off-checked-against-main-2026-12-15.md#issue-6420

## Recognizing add evidence in doctor at 2026-12-21T00:53:58-05:00

Codex filed issue 7139 when the installed `0.6.1-alpha.125` doctor marked the wrapper's own capture and settle files
as unrecognized during a real add.
That made the listing incomplete for unrelated slots.
The test at `7e26a5eb7f5` reproduced the refusal on `topic.claim.7.capture`.
The doctor now uses the add writer's suffixes,
validates the slot and preserves the evidence without treating it as a binding.
The listing still reports a record whose binding is missing.
Unknown files and unsafe names still mark the listing incomplete.
No cleanup or recovery decision changed.

Codex compared the installed program with a fresh `native.build` from `main` after removing the test worktree.
The installed report counted 13 records and marked 14 capture and four settle files unrecognized.
The fresh report counted 31 records and no longer marked those names unrecognized.
Both reported 1,395 claims,
the copied administration at the retained layout slot and a passing handler installation.
The fresh report named the individual records without a binding.
The 35 selected route tests,
Clippy and the repository linter passed.
The fix in `43771db6eb2` and the folder link in `a92d0ca1bd7` postdate the installed release.
This record cites no owner sign-off on the reporting change.

## Installed doctor at 2026-12-21T11:57:44-05:00

Codex verified the checksum and workflow attestation of the [published Linux archive][release126]
against the source commit reported by `native.release.wait`.
The toolchain commit `3348cb9e645` changed the Git version,
Linux archive URLs and digests,
and the lock digest.
The account command and root-owned handler both reported `0.6.1-alpha.126` and matched byte for byte.
The replacement kept no manual backup under the standing authorization.

Codex used the installed doctor on the working store for the retained clone in issue 7134.
It reported 1,400 claims and 49 records.
The store contained 14 capture and four settle files.
None appeared as unrecognized.
Doctor identified 11 records without a binding,
passed the handler check and reported the retained slot's copied Git directory.
The slot still had its managed lock and no destruction plan.
Codex kept the draft intact and closed [issue 7139][checked126].
This check cites no separate owner review.

[release126]: https://github.com/Aquaticats/Monochromatic/actions/runs/50849838786
[checked126]: https://github.com/Aquaticats/Monochromatic/issues/7139#issuecomment-7920108834

## Worktree protection and retried commits at 2026-12-21T18:24:38-05:00

Codex coordinated the release and tested the installed program.
Pi implemented the retry over a changed manifest at `1c1ad8b31b2`.
Sonnet checked the release changes.
This report cites no separate owner acceptance of the build.

### Release checks

At `9720fa4c6a3` a matching directory pair from the previous service was treated as a new worktree.
The same control failed on ZFS and Btrfs.
A second control showed that a delayed first sweep could still request removal after a rewind.
The corrections at `1c5029b394e` and `8ed5a23fe52` compare old records against the same live directories,
keep mismatches intact and check the destination again after the expensive scans.
New Linux records require observable creation times.
Without that proof the sweep retains the worktree.

The ZFS-host selection passed 446 tests.
Both Clippy configurations passed.
The checkout and default test directory are on ZFS.
The separate `/mnt/encrypted` mount is Btrfs with `user_subvol_rm_allowed`.
Git reported `Permission denied` on `git init` at a new fixture path on that mount.
Codex ran the tests with that fixture directory bound privately under `~/temp/agent` in a temporary test service.
The path reported Btrfs in the service and ZFS outside.
No profile changed.
The selected `native.test.host.btrfs` run passed 136 tests,
including both named subvolume removal controls and both old-identity cases.
The [encrypted guest checks][proof128] cover the recovery path.
These selections and the binary tests covered the changed paths for the [alpha release decision][alpha-gate].
Codex did not run the full container gate.

[Release run 50920591824](https://github.com/Aquaticats/Monochromatic/actions/runs/50920591824)
signed the version bump `62471f8859f`.
[Publication run 50920909619](https://github.com/Aquaticats/Monochromatic/actions/runs/50920909619)
published Linux ARM64 and x86-64 archives.
Codex verified the x86-64 checksum and GitHub attestation against the signed commit and `cargo-publish.yml`.
`native.install` moved both locks to `0.6.1-alpha.128` and committed the repository lock at `9f22a3d6a71`.
An extra `git monochromatic-git-policy-cli --version` probe returned usage.
`git --version` and `git monochromatic-git-policy-cli zfs-root --version` reported the installed version.
The root handler matched the archive and the managed executable byte for byte after atomic replacement.
`doctor` passed handler installation,
configuration and folders.
It also reported old registration and inventory records and service or journal state for 13,408 removed worktrees.
That count does not identify active services.

### Rebuilding a commit after the branch advanced

For [issue 7155](https://github.com/Aquaticats/Monochromatic/issues/7155)
Codex used a disposable repository with its own home,
runtime directory and commit service.
Git could not start Node directly as a clean filter.
A `cat` filter reading an empty named pipe before the source bytes held the first read instead.
A concurrent commit advanced the branch before the pipe was closed.
The installed wrapper reported the branch move,
the rejected build and the actual landed commit.
The commands also used `--literal-pathspecs`.
`GitRequest::own_pathspecs` removes caller modes from both the environment and the forwarded options.

- After a winning change to the manifest,
  the committed version,
  index and worktree all gave `0.0.164`.
- After an unrelated winner all three gave `0.0.168`.
- An intervening edit and deletion survived separately.
  The initial edit assertion expected another bump.
  The existing binary controls and `SPEC.md` require the policy to skip a dirty or missing copy.
  The corrected checks observed `policy-incomplete` and both the old and the new commit retained the winning version.
  The real index matched those bytes.
  The worktree still contained the exact edit or the deletion.

### Retrying a retained worktree

For [issue 6387](https://github.com/Aquaticats/Monochromatic/issues/6387)
a draft present only as the ignored `.env` kept the first worktree after its branch landed.
The next unrelated landing named the same draft and kept the worktree again.
Codex moved the draft to safety.
Ordinary `status` and `log` commands left the now-clean worktree in place.
The next merge removed it and the shared record.
The draft remained intact.
The fixture services stopped and the main fixture's status reported no listener.

An explicit removal named the process working in a different disposable worktree and refused to remove it.
After that process exited,
removal succeeded but the delegated path left no log of the ignored entry.
[Issue 7159](https://github.com/Aquaticats/Monochromatic/issues/7159) tracks the gap.

Codex reopened issues 6387 and 7155 after checking the [issue tracker rule][track128].
These are reproduced user scenarios on the release,
with ordinary project use of the specific retry paths still to be verified.

[proof128]: ../../../../doc/planning/cli-git-what-to-keep-when-a-zfs-add-stops-before-the-pointer-exchange.md
[alpha-gate]: ../../../../doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md
[track128]: ../../../../doc/agent/issue-tracker.md

## Installed deletion evidence at 2026-12-21T21:12:13-05:00

Codex built the wrapper from `510c6a18617` and checked the signed `0.6.1-alpha.129` release.
The [release job][archive129] prepared the version and tag.
The [publication run][registry129] published the crate and produced GNU Linux archives for x86-64 and arm64.
The verified x86-64 archive SHA-256 was `d8dd1c8775b7e06c33b4301811b2e560d0001a1bd9d7b1a3fbb1262b75723e51`.
`gh attestation verify` confirmed the source.
The toolchain commit was `5393db4bf0b`.
The personal executable and the root-owned handler matched byte for byte after the atomic replacement.
The owner authorized this update and future ones without a manual copy because ZFS retains snapshots.
No new acceptance of the implementation is recorded.

The built wrapper passed the 285 selected Btrfs checks.
A source visibility check first found an exported removal setting.
Restricting the field to the crate made the affected controls pass.
The [foreign volume decision][foreign129] says "Remove around it (Recommended)".
The tests cover a volume at the top of the tree,
multiple nested volumes and refusing to remove a volume with a registered worktree.
An untracked item can still prevent an unforced removal.
The wrapper leaves foreign contents in place.

Codex replayed installed `git worktree remove` in disposable repositories.
An ordinary removal,
a removal with `--no-worktree-copy` and a shell alias each logged the ignored local note exactly once.
The caller supplied `core.excludesFile`.
The check compared the named file with Git's own ignore result.
A process still using a tree prevented its removal.
[Issue 7159][log129] still needs evidence of ordinary use on that path.

## A backup push and a finished Pi worktree at 2026-12-21T22:32:04-05:00

Live cleanup ran while a service push still used the linked checkout.
Pi reproduced the conflict with a disposable local server and wrote the binary regression in `ed9ef95d04f`.
The busy guard correctly refused removal.
Codex changed the transfer working directory for [issue 7160][push129] in `018ed99cd2d`.
The same remote gate stayed closed while an unforced removal completed and the registration disappeared.
After releasing the gate,
the remote branch named the exact commit.
The checks for a worktree-specific destination and a relative destination also passed.
The relative path still needs the checkout until delivery ends.
LFS and the ordinary installed path remain to check.

[archive129]: https://github.com/Aquaticats/Monochromatic/actions/runs/50949780139
[registry129]: https://github.com/Aquaticats/Monochromatic/actions/runs/50950057994
[foreign129]: ../../../../doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md
[log129]: https://github.com/Aquaticats/Monochromatic/issues/7159
[push129]: https://github.com/Aquaticats/Monochromatic/issues/7160

## Service backup while removing the checkout at 2026-12-22T01:46:26-05:00

Codex verified the [release][publish130] of `0.6.1-alpha.130` from signed commit `b48190232f2`.
The published Linux archive passed its checksum and workflow attestation.
The system handler and the executable reached from the global launcher matched.
The repository lock changed in `11744a4c279`.

For [the linked backup][push129],
Codex installed the release and held a disposable server's receive hook.
While the hook waited,
ordinary removal released the checkout and registration.
The server received the expected commit and file contents after the hook resumed.
That pass used a missing file as the explicit global configuration.
With `GIT_CONFIG_GLOBAL=/dev/null` the same removal still reported a holder.
The missing file control does not establish that the device case works.
The previously captured suite includes conditional configuration,
index-only LFS configuration,
relative paths and a change to the main checkout during delivery.
Codex checked the release and the recipient.
No acceptance of the implementation is recorded.

## Git outside an interrupted add at 2026-12-22T01:35:43-05:00

A failed Pi start for [the Rust port][port131] left a mounted clone with a copied `.git` directory.
The record lacked the first tree digest.
Release `0.6.1-alpha.130` stopped Git across the checkout,
including the daily update and Pi starts.
The checkout remained mounted during the verification of [issue 7165][local131].
The user directed that faults affect only work on which they can have a bearing.
[The rule][agents131] and [the rationale][why131] are in `25674d551e7`.

Codex reproduced the failure in an encrypted guest in `73746c2cfdc`.
A second control reached the separate registration selected by `--git-dir`.
At `14b8c224b43` the six guest controls passed,
including direct and environment selection,
changed clone identity,
drafts in both directories and a prepared exchange.
A Sonnet review considered the initial refusal and retry changes.
Codex added the registration check and verified it in the guest.
The merge is `4b814645c72`.

The [release][release131] and [publication][publish131] succeeded.
GitHub verified the signature of `f20aa56e4c0`.
Codex checked the published archive against the checksum and the attestation for that commit.
The repository lock is `9f34c2218c4`.
The first installation updated the repository launcher but found the older global launcher first.
Selecting the repository launcher for the installation updated the global lock.
Running `pants --no-pantsd run //:chromapm.install -- --global --frozen-lockfile`
then updated the ordinary Git command.
The root handler was replaced atomically with the byte-checked release under the standing authorization.
No extra backup was retained.

Both launchers and the root handler reported `0.6.1-alpha.131`.
With the same unproved clone still mounted,
`git status`,
`git log`,
`git rev-parse --show-toplevel`,
branch lookup in both healthy trees and `gh issue view 7165` all worked.
The active wrapper still reported the affected tree.
Codex restarted the Pi investigators through the driver and checked the session records.
The [removal of the late mount][late131] is a separate failure.
No acceptance of the implementation is recorded.

[publish130]: https://github.com/Aquaticats/Monochromatic/actions/runs/50977350335
[release131]: https://github.com/Aquaticats/Monochromatic/actions/runs/50989548724
[publish131]: https://github.com/Aquaticats/Monochromatic/actions/runs/50989828080
[local131]: https://github.com/Aquaticats/Monochromatic/issues/7165
[late131]: https://github.com/Aquaticats/Monochromatic/issues/7170
[port131]: https://github.com/Aquaticats/Monochromatic/issues/6360
[agents131]: ../../../../AGENTS.md#architecture-decisions
[why131]: ../../../../doc/philosophy/agents.md#what-a-fault-can-affect

## Removing the late mount and an independent backup at 2026-12-22T02:18:18-05:00

For [the late mount][late131],
Codex identified the original dataset and origin snapshot,
confirmed that the writer never started,
and checked the entries modified after clone creation.
The changes were the empty directory from setting aside the unchanged inherited client identifier,
a dead helper's lock record and its parent directory.
The identifier matched its copy in the checkout.
The candidate wrapper removed the bound clone,
its own snapshot and the registration with one explicit force.
The operation stopped no helper and used no lock override.
The main checkout then reported no warning on `git log` or `git status`.
The separate `async-prompt-cli-layout` draft was left intact.

The [backup control][push129] reproduced the busy checkout with the global file set to `/dev/null`.
The control with a missing file passed.
Codex changed the reader to accept an empty configuration only for the verified Linux null device.
The variant with `/dev/zero` still declined the read.
Both held transfers,
seven configuration controls and all 26 selected push-failure controls passed.
A Sonnet review of the combined changes reported no confirmed defect.
The merge is `2669be1f49e`.

GitHub verified the signature on `3e1d01b0610` and the [publisher][publish132] produced `0.6.1-alpha.132`.
Codex verified the archive checksum and workflow attestation,
installed it through the release task,
and compared the active binary to the root handler after its atomic replacement.
The lock change is `cbd495c3178`.
Both launchers reported the release.
The standard installed command removed the linked checkout and its registration without force
while a local server still held the backup.
After the hook resumed,
the server named the requested commit and the tracked file held the requested bytes.
The disabled global configuration was active throughout.
The probe checked identity and delivery.
It did not measure service shutdown.
No acceptance of this implementation is recorded.

[publish132]: https://github.com/Aquaticats/Monochromatic/actions/runs/50995977871

## A stopped fallback after unmount at 2026-12-22T04:23:52-05:00

Codex found [issue 7191][unmounted-issue] while checking abandoned Pi launches for issue 6360.
The affected adds had recorded `phase=settling`,
`settleReason=proof` and `next=fallback`.
The clone had been unmounted and its destroy returned `EBUSY`.
Each slot held only a Git pointer and an indexless locked registration.
No Pi writer had started and the branches were already in both copies of `main`.
The installed `0.6.1-alpha.132` removed one pointer and registration through ordinary folder cleanup.
The dataset,
its origin and its recovery records remained.
Codex left the remaining registrations in place.

The host control failed before the change.
The unrecorded and pre-clone controls retained their existing behavior.
Codex reproduced the missing pointer on a real encrypted pool in a disposable `mvm` guest,
using the ordinary wrapper and root handler from the same nextest archive.
The retry path still reports an add in progress.
The removal path at `2d3147fc104` keeps unmounted clones under managed removal as soon as their identity is recorded.
The selected host tests passed 53 cases.
An initial guest experiment unmounted the slot directly.
It left the handler's previous mount request and identity in place,
so the handler reached a different state.
The improved control placed a snapshot on the clone and resumed a refused proof through the actual handler.
That unmounted the clone before its destroy failed.
An unforced removal then preserved the two pointer files.
One explicit force removed the clone,
its own snapshot,
the slot and its registration.

The guest fixture at `dd1ed45fcae` also expects a replacement empty pool to allocate a new inode,
even on the same device.
It refuses a change to a nonempty checkout or to the owner's identity or permissions.
Both guest cases passed on Linux `7.3.5-1-cachyos` with OpenZFS `2.4.4-1`.
Codex checked both Clippy configurations and the repository linter.
This is a test and source record.
It records no owner acceptance or authorization to discard any unverified checkout.

[unmounted-issue]: https://github.com/Aquaticats/Monochromatic/issues/7191

## Checking the installed handler after an interrupted add at 2026-12-22T06:21:24-05:00

Codex verified the signed release commit `7fb8b8f43a3`,
the release checksum and the build attestation for `0.6.1-alpha.133`.
The standard installer updated the lock in `f2f73ecef77`.
The ordinary executable and atomically installed root handler had the same SHA256 digest as the verified download.
The owner authorized the handler update and chose ZFS snapshots in place of a separate backup.

The published executable omits the switches that interrupt a test add.
It could not create the interrupted state on its own.
At `1a34fce6b24` the fixture creates that state with the instrumented build,
then uses `CLI_GIT_ZFS_ADD_RECOVERY_WRAPPER` for both subsequent Git requests and the mount handler.
The selector checks that the path is absolute and refers to a file.
Codex compared the executable's digest on the host and inside the guest,
then checked the selected path in every recovery transcript.
The encrypted guest passed the late mount,
unmounted clone and independent worktree tests with the release.
Those tests cover preservation of a still registered clone.
They do not reconstruct the registration lost on the host before the update.
No discarded host data or additional owner acceptance is recorded here.

## Checking an origin record and released commit directories at 2026-12-22T06:46:04-05:00

Codex and Pi addressed [issue 7192][retired-name].
An independent cleanup could retire a record after another command listed it.
The old diagnostic claimed that the file and snapshot would remain until a person acted.
Both were already absent.
The readers now separate a positively retired name from a failed read.
The look,
direct removal and deferred removal claim the opened file for that origin alone.
A writer which cannot claim a record leaves it for its owner.
A changed name must still identify the same file before a write or retirement.
Doctor reports the latest validated contents without claiming the file.
These checks coordinate the repository's writers.
They do not exclude an arbitrary nonparticipating writer during a filesystem operation.

In the control at `e99db51cb4c` a different clone published a record after the removal had staged its own bytes.
The removal still reported a completed destruction.
The fix at `8a0b4eba580` publishes only into an absent name and checks the winner before allowing destruction.
The 466 selected host cases passed,
including the competing writer and the doctor reading the new reason.
Both Clippy configurations and the repository linter passed.
The release review by Sonnet identified a distinct diagnostic after a completed snapshot destruction.
Codex checked the absence path in `origin_cleanup_attempt.rs` and filed [issue 7196][retirement-error].
A later retry cannot reconstruct the original destruction.

Codex checked [the dispatch][dispatch134],
[the published artifacts][publication134],
signed commit `a289180b6ba`,
the release tag,
checksum and workflow attestation.
The normal installer committed the new lock at `b120cd94dc7` and advanced the global lock for this tool alone.
Both ordinary launchers reported `0.6.1-alpha.134`.
Codex replaced the root handler atomically under the standing authorization and kept no manual backup.
The installed wrapper,
handler and program inside the encrypted guest had identical bytes.
The late mount,
already unmounted clone and independent command passed.
All three transcripts named the installed binary for both recovery and the handler.

The Git service now queues released trees for deletion when another deletion holds the last blocking place.
[The named control and both consumers][comparisons] cover the waiting deletion and the ownership transfer.
Codex mounted a copy of the installed executable read-only over the image's Git wrapper.
The version and SHA256 digest inside the container matched the verified copy.
On Git `2.56.1` both cases passed for each of 0,
1 and 4294967295.
In [the prune case][prune-fix] the rejected workers reported the expected diagnostic.
In [the foreign lock case][foreign-fix] the foreign writer and all workers succeeded.
The retained-directory check passed in each case.
No owner acceptance of this implementation is recorded here.

[retired-name]: https://github.com/Aquaticats/Monochromatic/issues/7192
[retirement-error]: https://github.com/Aquaticats/Monochromatic/issues/7196
[dispatch134]: https://github.com/Aquaticats/Monochromatic/actions/runs/51045517384
[publication134]: https://github.com/Aquaticats/Monochromatic/actions/runs/51045887195
[comparisons]: ../../../../doc/planning/git-wrapper-rust-port-current-work.md
[prune-fix]: https://github.com/Aquaticats/Monochromatic/issues/7193
[foreign-fix]: https://github.com/Aquaticats/Monochromatic/issues/7194

## The installed command after an interruption at 2026-12-22T08:18:02-05:00

Codex compared the released `0.6.1-alpha.133` and `0.6.1-alpha.134` in a disposable guest for
[the disappearing record][retired-name].
The fixture held the real Git worktree listing at a pipe write.
The cleanup reader had listed a name but the Git process had yet to return.
Retiring that record produced a missing file diagnostic on the old release.
The installed command skipped the retired name,
retained a concurrent replacement byte for byte,
read it on the next command and still reported an unrelated corrupt record.
The commands all returned success.
Checking their status alone would miss the defect.

Codex changed the guest controls at `114775ec72e` and `64bd4ba807b`.
Only the first command needs the test switches to stop it at a chosen step.
After each of 11 interruptions the verified installer copy took over both recovery and the mount handler.
The two controls for interruptions and a command inside the copied administration passed.
All six checks of edits and retries passed.
They cover drafts under both the working tree and the copied Git directory and a same-length overwrite.
For [the concurrent commit][concurrent-capture] this proves an independently started retry.
The first command still had test holds for the capture and proof steps.
No owner acceptance of this revision is recorded here.

### A record that cannot be changed at 2026-12-22T08:08:56-05:00

Pi implemented the [snapshot report correction][retirement-error] merged in `dc9a21cf6de`.
Codex checked 493 selected tests.
The release review by Sonnet identified a retry promise after a record update failed.
Codex verified that a second command also refuses a record whose mode is still wrong.
Restoring private permissions lets the next command retire it.
The control counted one snapshot destruction request across those attempts.
The record writer returns success directly after replacing the name.
The remover returns success directly after unlinking it.

The warnings failed four checks at `6630bed5956`.
The fix in `491b662afc4` reports the actual blocker and the need to correct the record or folder first.
The selection on main passed 411 tests.
Both Clippy configurations and the repository linter passed after the comment correction at `3f0d8aa3558`.
Codex dispatched an alpha under the [coordinator's gate decision][gate-choice].
The changed operations had host tests and guest checks where they require an actual ZFS pool.
The full container suite was not run for this alpha.

[concurrent-capture]: https://github.com/Aquaticats/Monochromatic/issues/7162
[gate-choice]: ../../../../doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md#the-coordinating-session-decides-when-an-alpha-skips-its-gate

## Release and ordinary cleanup at 2026-12-22T08:27:17-05:00

Codex verified the [release revision][dispatch135],
signed commit `ecf4184fb88`,
tag and [publication][publication135] of `0.6.1-alpha.135`.
The Linux archive passed its SHA256 check and the workflow attestation check.
The normal installer changed this tool alone in both locks.
The workspace lock commit is `481a3200c37`.
Both launchers reported this version.
Codex installed the root handler atomically under the standing permission,
without a manual backup.
The installed program,
the handler and the guest copy matched the executable in the archive.

On a fresh encrypted guest the interrupted-add selection passed 11 tests.
The log named this release for both the command and the handler on all 21 selections.
These included every interruption before and during the exchange.
The following comparisons used the production executable from the beginning of each add.

### A concurrent commit and two drafts

Codex used filesystem notifications in the guest to pause the [add process][installed7162]
when it started writing its capture and when it published the first fill digest.
A commit in main during the first pause changed the index.
During the second pause Codex wrote a draft in the mounted worktree and another under its copied Git directory.
The first add reported the frozen proof mismatch.
It refused the retry when it could no longer prove the tree unchanged.
A fresh process refused the edited slot too.
Both files kept their exact bytes,
the binding recorded `settling` and `git rev-parse --show-toplevel` from main succeeded.
The release ran without test switches.

### A held snapshot and an unwritable record

Codex held [a disposable origin][installed7196] through removal,
prevented updates to the remaining record and released the hold.
A worktree listing succeeded.
Only the recorded snapshot disappeared,
and the report named the destruction and the record failure together.
The next listing reported that the snapshot was absent.
The file still held its original bytes.
Restoring access allowed the next listing to retire the record without another destruction report.

For a different origin,
Codex kept the hold through the first listing.
The report included the pin and the write error together.
Restoring writes left that unchanged blocker quiet.
Releasing the hold let the next listing finish the cleanup.
Both drafts in the unrelated checkout still matched.
These checks cite no owner acceptance of the implementation.

[dispatch135]: https://github.com/Aquaticats/Monochromatic/actions/runs/51065647366
[publication135]: https://github.com/Aquaticats/Monochromatic/actions/runs/51066014885
[installed7162]: https://github.com/Aquaticats/Monochromatic/issues/7162#issuecomment-7952643845
[installed7196]: https://github.com/Aquaticats/Monochromatic/issues/7196#issuecomment-7952691001

## Retrying unrelated removals at 2026-12-22T09:46:02-05:00

Codex compared the installed service's work records for merges `1593024d695` and `aac0bc75d77`
with the removal notices in their command logs.
Each merge introduced one new removal.
Each named the same nine unrelated worktrees again.
Codex checked their registrations and paths after both attempts.
All nine still stood.
The service completed both records even though the retained worktrees stayed busy.
The [ordinary retries][repeated6387] establish that a subsequent landing reconsiders a retained slot.
They do not establish why those paths remained busy.
That separate investigation belongs to [issue 7183](https://github.com/Aquaticats/Monochromatic/issues/7183).
This record cites no owner acceptance of the implementation.

[repeated6387]: https://github.com/Aquaticats/Monochromatic/issues/6387#issuecomment-7953244300
