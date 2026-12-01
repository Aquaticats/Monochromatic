# Triage of the Git wrapper's open issues 6404 to 6436

Status:
triage,
unapproved and non-final,
written by an agent round that fixes nothing,
on `main` at `c9e72edd1c7983430565469dd565cd2f7b13b71a`
(`git log -1 --format=%cI` there:
2026-11-30T05:53:20-05:00).

The issues:
6436,
6430,
6424,
6420,
6414,
6411,
6408,
6407,
6406,
6405,
6404,
all against `package/git-policy/cli`,
read with `gh issue view <number> --json number,title,state,labels,body,comments`.
Each was checked against this worktree's copy of `main` by reading code and records,
and by a search or a count where one settles it;
no suite and no whole build was run for this triage.

The counts here are each the output of the command written beside it.
Where a line number is written,
it was read from that file in this worktree at the commit above.

## 6436 git-policy-cli: no source guard refuses a process start with no bound in the wrapper's tests

**A brief is written**:
`6436-a-test-that-starts-a-child-or-waits-with-no-bound-is-refused.brief.md`.

Searched:
`ls package/git-policy/cli/src/native/source_guard/*.rs | wc -l` prints 63,
`rg -l 'bound|deadline|timeout' package/git-policy/cli/src/native/source_guard | wc -l` prints 21,
and no file of the folder guards a wait a test holds:
`blocking_code_off_the_runtime_tests.rs` reads release sources only
(`release_sources_in`,
line 102,
`if !file.test_only`),
and `test_children_owned_tests.rs` guards who owns a child a test starts,
not whether the start or the wait has a bound.
`package/git-policy/cli/src/native/source_guard/test_children_not_yet_owned.txt` holds
142 ledger lines (`rg -c ' \| ' <file>`),
which is what a bound guard would likewise need on today's tree.
The bounded helper the issue names exists:
`rg --count-matches 'real_git_within\(' package/git-policy/cli/src/native` prints 16 matches in 11 files,
for example `repo_read/git_metadata_tests.rs:80`.

## 6430 git-policy-cli: remove the copy-saving code that nothing calls since the guards refuse instead, with its specification text

**A brief is written**:
`6430-the-conflicted-file-saving-code-and-its-pages-are-gone.brief.md`.
One part of the issue's reading is answered in the brief and not followed:
`SPEC.md:162` records an owner answer and its supersession,
so it is not a sentence about behaviour the wrapper has today.

Searched:
`rg -n 'save_copies' package/git-policy/cli` prints the definition at `src/native/conflict/conflict_sides.rs:155`,
seven uses in `conflict_sides_tests.rs`,
three in `discarded_prune_tests.rs`,
and the ledger line `conflict::conflict_sides fn save_copies` at
`src/native/source_guard/items_nameable_from_outside_release.txt:2010`;
no production caller.
The three branches the issue names still exist on origin
(`git ls-remote --heads origin` lists each of the three names) and two of them still call the function,
so the removal's cost to them is the brief's report item.

## 6424 git-policy-cli: the waiting commit service scans every process twice at each look at an empty index.lock that a process still has open

**A brief is written**:
`6424-one-look-at-a-held-index-lock-walks-the-processes-once.brief.md`.

Read:
`landing/service_index_attempts.rs:245` calls `remove_if_unheld(platform, index, &platform.scan)` in the `Kept` branch,
and line 279 of the same loop calls `look_at_holder(platform.scan, index, lock, waited, first, ceiling)`,
which calls `gather_with(index, host_pid_process, scan)` at `landing/service_index_holder_look.rs:146`;
`remove_if_unheld` is at `landing/service_index_unheld_removal.rs:241`
and its one body walks with `scan(...)` after the lock is judged empty.
So one look walks the process table twice,
as the issue says,
and the file's own comment at `service_index_holder_look.rs:135` says the scan is
"the same one the removal is decided on,
so one acquisition reads one host".

## 6420 git-policy-cli: the released checkout migration (--remove-old, --rollback) loses a person's data in four ways, and the fix branch is held

**Not for a brief of yours**:
the work is a removal's order,
the order in which a migration removes a person's old tree and a rollback puts it back,
which is one of the pieces this round leaves to the coordinating session.

Read and not rerun:
`b785062e78` is not an ancestor of `main`
(`git merge-base --is-ancestor b785062e78 main` exits 1),
the branch still exists on origin,
`subvolume_migrate.rs` has been touched since the issue's re-check
(`git log -1 -- package/git-policy/cli/src/native/subvolume/subvolume_migrate.rs` prints `195b1c00e1`,
2026-11-26T19:30:17-05:00,
a refactor of the migration's options and words),
and `package/git-policy/cli/README.md` still holds no sentence telling a person who migrated
with the released wrapper while tools wrote into it to compare against a backup
(`rg -n backup package/git-policy/cli/README.md` finds four lines,
none of them that).

The page note the issue asks for in the meantime is not written by a brief of this round either:
it belongs with the branch work it warns about,
and the coordinating session can hand it out alone if it wants it sooner.

## 6414 git-policy-cli: a killed Git's lock is never cleared where the lock and its process-number file get the identical birth time

**A brief is written**:
`6414-a-killed-gits-lock-is-cleared-where-both-births-are-equal.brief.md`.

Read:
`pid_file_standing` at `src/native/lock/stale_ref_lock_judge.rs:155` still answers `Names` only on `pid_at > lock_at`,
`Older` only on `pid_at < lock_at`,
and `Unproven` for everything else,
and `Judge::pid_file_state` (line 288) feeds it;
the clearing of a lock that carries no service marker goes through `clear_one` in `src/native/lock/abandoned_lock_proving.rs:234`,
which returns unless the state is `Names`,
so a lock whose two birth stamps are equal is never cleared.
The branch that fixes it is still on origin at `f6dce5b9f7`
(`git ls-remote --heads origin` names
`fix/git-policy-cli-watch-for-a-killed-gits-lock-costs-a-git-start-nothing-that-grows-with-the-folders-under-the-git-directory` at that commit),
and is not merged.

## 6411 git-policy-cli: readers of a linked worktree's .git file trim spaces from the gitdir path, and two controls are missing

**A brief is written**:
`6411-the-gitfile-reads-trim-what-git-trims-and-the-two-controls-exist.brief.md`.

Read:
the trim is at five places today,
`rg -n 'strip_prefix\("gitdir:"\)' package/git-policy/cli/src/native` finds `repo_read/git_directory_roots.rs:60`,
`worktree/worktree_snapshot_ahead_job.rs:98`,
`worktree/worktree_convert_candidate.rs:105`,
`subvolume/subvolume_command.rs:127`
and `worktree/worktree_trash_dispose_the_worktree_is_the_recorded_one.rs:126`,
each followed by `.trim()` or by text trimmed before the prefix is stripped.
`src/native/repo_read/git_directory_roots_tests.rs` does exist now,
with three controls
(a `gitdir:` file,
a `.git` that is a named pipe,
and a `commondir` that is a named pipe),
so the issue's "no test file" is stale,
but none of the three drives a Git directory name that ends in a space,
and nothing on this host has compared the wrapper's answer with real Git's.
`AskTheService::forget_programs` is the trait's method at `landing/held_push_release_wakes_the_service.rs:83`,
implemented at line 188,
and the doc comment of the order control at `held_push_release_wakes_the_service_tests.rs:122` still says "No control constructed `AskTheService`".

## 6408 git-policy-cli: seven btrfs guest controls need an unprivileged caller, one landed-removal hand-over fails undiagnosed, and the subvolume-info follow-up has open lows

**A brief is written**:
`6408-the-btrfs-controls-run-as-an-unprivileged-caller-and-the-pages-follow.brief.md`.
The landed-removal hand-over is in it as a diagnosis only,
and the brief says where a fix would cross into what a removal ends or the order it removes in.

Read:
`doc/troubleshooting/btrfs-get-subvol-info-returns-one-on-success.md` still holds a
"What stays unchecked" item saying the top-level subvolume's control
"did not run" on this ZFS host or in the container gate
(`rg -n 'did not run in either' <file>` prints it),
`SPEC.md`'s passage at line 4873 names the four controls that hold the ioctl's answer,
and the package's own task `native:test:host:btrfs` exists to run these controls where a btrfs root exists
(`package/git-policy/cli/mise.toml`),
and this ZFS host has no btrfs root
(`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`,
the loop-device and dataset lines).

## 6407 git-policy-cli: delete the unmerged copy-in-service branch, as the owner decided on 2026-11-10

**The owner's to decide.**
The record holds two owner answers about this branch and they disagree,
and the issue's premise is the earlier one:

> On 2026-11-10,
> through the question tool,
> the owner chose "Triage,
> then delete (Recommended)",
> whose option text is "An agent checks each finding against today's main,
> fixes what still holds,
> records the rest,
> and the branch goes once that is done."

while the later record says the branch stays.
`doc/decision/owner-answers-of-2026-11-15-machine-housekeeping-and-tooling.md:69` to `71` lists,
among "Four older picks,
each ticked as confirmed",
`Port three fixes, leave the branch` marked as the copy-in-service pick;
and `doc/handover/questions-for-the-owner.md:3097` to `3102` still describes that pick as "neither merged nor deleted",
with the veto open.
So a deletion now rests on the earlier answer governing,
which the record does not say,
and it would be irreversible on a public remote:
the branch's 19 commits exist nowhere else.

Read,
not rerun:
`git rev-list --count main..worktree-agent-ab3dd6294f9d91284` prints 19,
`git ls-remote --heads origin` names the branch at `fe2081f2a1`,
the triage the 2026-11-10 decision asked for is `750069907a` (2026-11-10T07:05:13-05:00),
its section ends "The branch can be deleted once this lands" (line 1813),
and the replacement's controls exist:
`binary/binary_fault_trace_tests.rs:1693` starts ten `a_worktree_copy_killed_at_each_*` controls.

The issue's precondition is worth running whoever decides it:
the ten controls have not been rerun since the triage read them,
so a round or the coordinating session should run them before any deletion.

## 6406 git-policy-cli: a push the LFS step refuses because git-lfs or its upload plan is missing is retried every ten minutes for as long as the cause stays

**The owner's to decide.**
The issue itself puts two designs side by side and says the record does not settle which:

> the choice is between a final class (stop until the next commit,
> as a login does) and keeping the retry with a notice that says the push goes by itself once the program is installed.
> This draft's proposal was the final class;
> the host key answer argues for the second.

Read:
`final_failure` at `src/native/push/push_retry_failure.rs:243` still knows three classes only
(`Conflict`,
`Login`,
`Declined`),
and `SPEC.md:11448` to `11470` holds both rules the choice is between:
"The person must act for a conflict,
for a login the service does not have,
..."
and "A host key this machine does not know is no stop".
A missing program clears without a new commit,
as an unknown host key does,
and it is also a cause only the person can clear;
either recorded rule can be read over it,
so the classification is a decision and not a defect this round can settle.

## 6405 git-policy-cli: a standards review control still asserts a wall clock bound that host load can stretch

**A brief is written**:
`6405-the-standards-review-ceiling-control-claims-an-order.brief.md`.

Read:
the control is `the_runner_stops_waiting_for_a_job_at_its_ceiling`,
`src/native/standards_review/standards_review_run_tests.rs:402`,
and the assertion the issue names is now at line 418,
unchanged in shape:
it compares the elapsed wait with `ceiling` and `ceiling * 20`.
The package's own guide names this defect:
`doc/how-to-write-this-packages-code-and-tests.md`,
the section "Every wait has a deadline",
says a bound in an assertion must hold under this host's load
"because other sessions build on it all the time (issue 6405 is a bound that did not)".

## 6404 git-policy-cli: the process-limit fault control failed once in a container gate and its cause is not shown

**A brief is written**:
`6404-the-process-limit-fault-control-names-its-cause.brief.md`.

Read:
the control is at `src/native/binary/binary_fault_limits_tests.rs:913`,
with a `process_limit_bites` skip above it,
and nothing on `main` reproduces the failure:
no record of a rerun exists in the repository,
the cause the gate saw is the service's own line about a thread it could not start,
and the fixture now keeps that line
(`binary/binary_support_fixture_service_log.rs`,
`SERVICE_LOG_KEPT_BYTES` = 8 KiB,
carried into a failure by `with_service_log`).
So the task begins by finding the cause,
which is what the brief says.
