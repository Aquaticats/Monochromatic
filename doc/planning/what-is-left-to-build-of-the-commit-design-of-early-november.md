Written by the Pi writer agent of the run for this page;
nobody has checked it;
unapproved and non-final.

# What is left to build of the commit design of early November, 2026-12-15T19:37:48-05:00

## What this page answers and what it read

The judged record of 2026-11-11,
`doc/planning/git-policy-cli-old-branches-judged-2026-11-11.md`,
kept two unmerged branches of the Git wrapper from 2026-11-04:
`fix/git-policy-cli-commits-never-fail` at `1fc759ba80` (2026-11-04T15:51:04-05:00),
and `feat/git-policy-cli-commit-protocol-models` at `11829f62e5` (2026-11-04T17:57:09-05:00).
This page answers four questions about that work against `main` at `1e990aa56f`
(2026-12-15T19:26:17-05:00):
the owner decisions the judged page said only the branch held,
each step of the ordered plan,
whether the resume the owner ordered has happened,
and what of the two branches must reach `main` so that nothing is lost when they go.

Line numbers on the branches come from `git show <branch>:<path> | nl -ba` at those tips
unless a commit is named.
Line numbers on `main` come from the worktree at `1e990aa56f`.
The judged page,
the owner answer record,
`package/git-policy/cli/SPEC.md` and `package/git-policy/cli/README.md`,
the decision records on `main`,
the budget page `doc/planning/git-policy-cli-full-tokio.md`,
and `package/git-policy/cli/doc/the-tokio-move-and-what-remains.md` were read.
The three design record files on the first branch and the handover on the second were read whole,
with the coverage map in `model_target_tests.rs` on the second branch.
In this page,
"the design record" names `doc/planning/cli-git-commits-never-fail.md`
on `fix/git-policy-cli-commits-never-fail`,
and "the handover" names `doc/handover/cli-git-commit-protocol-models.md`
on `feat/git-policy-cli-commit-protocol-models`.
No code,
test,
build,
or branch was changed by this run except this page.
No owner acceptance is quoted here;
this page has not been put to the owner.

## The owner decisions the judged page said only the branch held

The judged page listed five decisions as missing from the integration's `SPEC.md` on 2026-11-11:
a branch a foreign program keeps moving ("Save on the side ref"),
`--mirror` ("Leave out wrapper refs"),
an amend while commits are pending ("Amend the pending commit"),
deferred staging ("Update the index"),
and unclear publication ("Land it") (judged page lines 226-247).
The branch wrote them into `package/git-policy/cli/SPEC.md` in four commits.
The three in `2c61abcb77` read at the branch tip lines 1157-1161;
the two in `d09c58e7d1` read at lines 1164-1167.
Each quote here is the branch's sentence word for word with the commit it comes from.

What happened to all five on `main` since 2026-11-11:
the old handover was sorted on 2026-11-23 by commit `a2b4fca7c8`,
which moved the owner's words verbatim into two decision records on `main`.
So none of the five stands only on a branch as a recorded owner answer today,
but the branch's fuller meaning is still not all in `main`'s `SPEC.md` or code.
Each subsection says where the answer is on `main`
and whether a later answer or another implementation replaced it.

### A branch a foreign program keeps moving

From `fix/git-policy-cli-commits-never-fail`,
`package/git-policy/cli/SPEC.md` lines 1157-1159,
commit `2c61abcb77`:

> a branch that a foreign program keeps moving:
> "Save on the side ref (Recommended)"
> (after the swap is lost,
> the commit is saved under `refs/cli-git/pending/<id>`,
> the command exits 0 saying so,
> and the service lands it in order when the branch lets it);

On `main` the label is recorded in
`doc/decision/cli-git-commit-protocol-owner-answers-of-2026-11-03-and-2026-11-04.md` lines 176-178
as moved on 2026-11-23,
and `main`'s `SPEC.md` lines 12058-12059 quote "Save on a side ref (Recommended)"
for a commit that meets a live foreign ref lock.
The named mechanism is not on `main`:
`SPEC.md` line 23749 lists a symbolic `HEAD` naming a pending ref under `refs/cli-git/` as culled,
and `doc/decision/cli-git-concurrent-commits.md` lines 590-593 say no `refs/cli-git/` pending ref exists.
For a branch that moved,
`main` does another thing:
`SPEC.md` lines 25095-25155 rebuild the captured change on the moved tip
and retry under `MOVED_BRANCH_REBUILD_CEILING`,
with the later owner answer of 2026-11-09
"I would consider this to be a defect in our wrapper.
Agents should never wait on each other on commits or merges."
(`SPEC.md` lines 25217-25220).
For a reference lock a killed Git left,
the later owner answer of 2026-11-09
"Make it,
hold until lock goes (Recommended)"
stands in `SPEC.md` lines 12076-12085 and 17928-18066:
the commit is kept on `refs/cli-git/kept/<batch>` and moved when the lock goes,
not left on a pending ref that the service later lands.
So the recorded answer is on `main`,
and its named mechanism and exit-0 wording for a client
are replaced by later answers and another implementation.

### A mirror push while wrapper refs exist

From `fix/git-policy-cli-commits-never-fail`,
`package/git-policy/cli/SPEC.md` lines 1159-1160,
commit `2c61abcb77`:

> a `--mirror` push while wrapper refs exist:
> "Leave out wrapper refs (Recommended)"
> (everything except `refs/cli-git/*` is sent,
> with a line saying those were left out and why);

On `main` the label and its parenthetical are in
`doc/decision/cli-git-commit-protocol-owner-answers-of-2026-11-03-and-2026-11-04.md` lines 177-178,
moved on 2026-11-23.
Neither `main`'s `SPEC.md` nor its source carries the rule or the phrase "Leave out wrapper refs".
`SPEC.md` line 19148 says `--mirror` and `remote.<name>.mirror` upload everything
in the LFS upload plan,
and `main` keeps wrapper references under `refs/cli-git/` that a mirror would see:
`SPEC.md` lines 4856-4859 name `refs/cli-git/kept/`,
`refs/cli-git/carried/` and `refs/cli-git/auto-push/fetch-<pid>`.
No later owner answer replaces this one.
It is still only on the branch in behavior and in `SPEC.md` wording;
the decision record on `main` preserves only the label and the short parenthetical.

### An amend while commits are pending

From `fix/git-policy-cli-commits-never-fail`,
`package/git-policy/cli/SPEC.md` lines 1160-1161,
commit `2c61abcb77`:

> an amend while commits are pending:
> "Amend the pending commit (Recommended)"
> (the amend replaces the newest pending commit before it lands).

The label is on `main` in
`doc/decision/cli-git-commit-protocol-owner-answers-of-2026-11-03-and-2026-11-04.md` lines 178-179.
`main` has no queue of pending commits for an amend to replace.
The later owner answer of 2026-11-09 replaces it:
"A:
land as a new commit (Recommended)"
(`doc/decision/cli-git-concurrent-commits.md` lines 112-125;
`SPEC.md` lines 24283-24328).
`SPEC.md` lines 24283-24300 say an amend whose branch is no longer at the commit it replaces
lands its changes as a new commit on the branch as it is now,
and a line tells the person what the amend became (`SPEC.md` lines 24322-24326).
The branch's own later reading still assumes a pending commit:
its `SPEC.md` line 1157 and design record lines 1937-2003 describe the pending request,
while the owner's 2026-11-09 answer makes a moved branch produce a new commit on top.
So the recorded decision is on `main` and a later owner answer replaced it.

### Deferred staging

From `fix/git-policy-cli-commits-never-fail`,
`package/git-policy/cli/SPEC.md` lines 1164-1166,
commit `d09c58e7d1`:

> deferred staging,
> "Update the index (Recommended)" (the follow-up stages the committed
> content as `git commit -- path` would;
> a deliberate restage to exactly the old entry inside
> a foreign index lock's window is replaced,
> accepted and not detectable);

The branch design record has the fuller scenario at lines 143-147 of
`doc/planning/cli-git-commits-never-fail.md`:
a commit of `x` is published while another program holds `index.lock`;
when the lock frees,
the follow-up stages the committed content as `git commit -- path` would,
and a deliberate restage to exactly the old entry inside the lock's window is replaced and cannot be detected.
On `main` the words are in
`doc/decision/cli-git-concurrent-commits.md` lines 681-683,
moved on 2026-11-23,
and `main`'s `SPEC.md` lines 12060-12068 quote the same-date answer
"Same as the ref lock (Recommended)":
a commit lands on the branch and exits 0,
the index catches up when the lock is free,
and the command says so.
`main` does this in another form:
its owed index record is written before anything tries to install the index
(`SPEC.md` lines 20866-20884;
`package/git-policy/cli/src/the_background_commit_helper/landing_commits/owed_index_update.rs`),
it is settled when the index update is installed (`SPEC.md` lines 20882-20884),
and a next commit whose index still holds an entry the landing replaced
leaves those paths out and names both ways on,
`git reset -- <paths>` to catch the index up with the branch,
or `git commit -- <paths>` to take the worktree's content (`SPEC.md` lines 20923-20931).
`main`'s landing also waits for a foreign `index.lock` only to `LANDING_LOCK_CEILING`
and withdraws the batch before the branch moves when the lock outlasts it,
keeping the commit on `refs/cli-git/kept/<batch>` (`SPEC.md` lines 14618-14643;
`package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_land_take_index_lock.rs`).
So the answer is recorded on `main`,
the catch-up exists in the owed index record's form,
and the exact "stages the committed content as `git commit -- path` would" wording is not main's mechanism.

### Unclear publication

From `fix/git-policy-cli-commits-never-fail`,
`package/git-policy/cli/SPEC.md` lines 1166-1167,
commit `d09c58e7d1`:

> unclear publication,
> "Land it (Recommended)" (when the final traces cannot tell
> never-published from published-then-deliberately-removed,
> the service lands the commit
> with a message naming it and the command to drop it).

The branch design record lines 148-151 give the scenario:
after the owner died around the swap,
the branch shows neither the commit nor proof that it was published and removed,
and the service lands the commit with a message naming it and the command to drop it.
The label and short meaning are on `main` in
`doc/decision/cli-git-concurrent-commits.md` lines 684,
moved on 2026-11-23.
`main`'s `SPEC.md` has no "Land it" rule and no command to drop a landed commit by identity:
`git monochromatic-git-policy-cli --help` lists `check`,
`fix`,
`service`,
`doctor`,
`kept-references`,
the migration and conversion commands,
and the ZFS and removal settling commands,
not `git commit-status`,
`git commit-drop` or `git commit-retry`
(`package/git-policy/cli/src/extra_working_folders_for_one_project/reading_the_wrapper_words_out_of_one_invocation/management_arguments.rs` lines 74-103).
`main`'s recovery does another thing:
a service journal of finished batches answers a lost answer as already landed (`SPEC.md` lines 25235-25250),
and a batch whose branch does not show its commit is dropped while its commit is kept on
`refs/cli-git/kept/<batch>` (`SPEC.md` lines 25300-25320;
`package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_land.rs`).
Decision 19 on the branch,
"Retry it,
leave a notice (Recommended)",
is also on `main` (`doc/decision/cli-git-commit-protocol-owner-answers-of-2026-11-03-and-2026-11-04.md` lines 89-106),
and its behavior is not built on `main`.
No later owner answer replaces "Land it";
it is on `main` as a recorded answer only,
and not in `SPEC.md` or code.

### The design record's later owner answers and the launch route

The other owner answers of the branch's design record,
decisions 1 to 24,
are in the two decision records on `main` moved on 2026-11-23
and in `main`'s `SPEC.md` lines 11972-12085 and 14253-14340 where behavior exists.
Their fuller question text,
options,
rankings and scenarios stand only in the branch's design record
and review history,
which is why those files must be preserved.
One later answer of 2026-11-12 replaces decision 22,
"Systemd unit + fallback (Recommended)" (branch design record lines 2460-2467;
`doc/decision/cli-git-commit-protocol-owner-answers-of-2026-11-03-and-2026-11-04.md` lines 56-62):
"Remove systemd as a hard dependency.
Bazel doesn't need it."
and then
"Progressively enhance.
You can also test on Alpine."
(`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`
lines 88-90 and 133-135).
`main`'s commit service is started,
found,
replaced and stopped by the wrapper itself,
and a manager is used only as an enhancement where it exists (`SPEC.md` lines 20318-20341).
The manager question is withdrawn at lines 173-184 of that decision record.

## Each step of the ordered plan against `main`

The seven steps are in the branch design record
`doc/planning/cli-git-commits-never-fail.md` lines 2403-2620.
The second branch built steps 1 to 3 as models,
components and callables,
and its handover opens with "Nothing here is wired into the live wrapper"
(`doc/handover/cli-git-commit-protocol-models.md` lines 3-6).
`main` has no file under `package/git-policy/cli/src/native/model/` or
`package/git-policy/cli/src/native/commit/commit_lane_state.rs`,
and none of `flusher`,
`doorbell`,
`--lane` or `LaneDocument` appears in its source,
`SPEC.md` or `README.md`.

### Step 1: the real state document and its closure

On the second branch,
the checked representation and its models are built:
`commit_lane_state.rs`,
`commit_state_log.rs`,
`commit_ledger.rs`,
`commit_request.rs`,
`commit_spool.rs`,
`commit_inbox.rs`,
`commit_disposal.rs` and `commit_replay.rs`
under `package/git-policy/cli/src/native/commit/`
(`doc/handover/cli-git-commit-protocol-models.md` lines 1584-1660,
1689-1692),
with the models `model_capture_reclaim_r23.rs` and `model_disposal_r23.rs`.
Nothing calls it at a real commit site (`doc/handover/cli-git-commit-protocol-models.md` lines 3-6,
1689-1692;
design record lines 2424-2427).
`main` does not have this state document or its checked representation.
What `main` does in another form is its own per-batch journal and records:
the service journal of each batch it lands (`SPEC.md` lines 20311-20420,
25235-25290;
`package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_journal.rs`),
a finished record's age read from boot and machine identity and monotonic and wall clocks
(`SPEC.md` lines 25262-25271;
`package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_journal_record_age.rs`),
the held-commit record (`SPEC.md` lines 17928-18066;
`package/git-policy/cli/src/what_the_wrapper_and_the_commit_helper_say_to_each_other/the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps/held_commit_record.rs`),
the owed index record (`SPEC.md` lines 20866-20884 and 20923-20931;
`package/git-policy/cli/src/the_background_commit_helper/landing_commits/owed_index_update.rs`),
and kept references `refs/cli-git/kept/<batch>` (`SPEC.md` lines 4856-4859,
17956-17960).
`main` has no adoption order,
ledger extent,
decision marks,
spool or inbox for a pending request,
and no `LaneDocument`.

What a person who commits notices:
an ordinary commit looks the same.
The missing record shows when something goes wrong:
there is no request identity a person can ask about with a status command,
and after a crash the person meets a batch line,
a held-commit line,
a kept reference listed by `git monochromatic-git-policy-cli kept-references`,
or an owed-index notice,
not a request state with its retained inputs.

### Step 2: lifecycle and continuing forcing at the real call sites

On the second branch,
the lifecycle is built as callables that no shipped commit path calls:
`commit_lane_lifecycle.rs`,
`commit_flusher.rs`,
`commit_flusher_unit.rs`,
`commit_helper_launch.rs` and `commit_drain.rs`,
and the service's `--flush-lane` mode
(`doc/handover/cli-git-commit-protocol-models.md` lines 1689-1707,
1724-1796;
design record lines 2449-2467).
The launch route is a transient systemd user unit from `systemd-run --user`
with the double-forked helper as fallback
(`commit_flusher_unit.rs`;
design record lines 2460-2467).
`WAIT_DRAIN` is unshipped because no real drain exists to measure
(`doc/handover/cli-git-commit-protocol-models.md` lines 1706-1707).
`main` does not have the helper,
the flusher,
the receipt or the lane service.
What `main` does in another form is its service lifecycle:
the first command that needs the commit service starts it,
the service inherits that command's environment,
and a manager only gives it a transient scope where one exists;
no unit file is written (`SPEC.md` lines 20318-20341;
`package/git-policy/cli/README.md` lines 89-110 and 177-190).
The owner's later answer of 2026-11-12 replaced the systemd unit as the primary route
(`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`
lines 88-90,
133-135).
`main` does its after-commit work as a task of its runtime
(`package/git-policy/cli/doc/the-tokio-move-and-what-remains.md` lines 3-24),
keeps its service journal,
and prunes finished records by age and count
(`SPEC.md` lines 25245-25265).

What a person who commits notices:
on `main` a commit does not depend on a service manager:
it commits where no manager exists,
the service starts on the first commit that needs it,
and an older release's service is asked to retire
(`SPEC.md` lines 15590-15640,
15640-15740).
The design's one-shot flusher and systemd transient unit are absent;
`main` states its trade instead:
some records are written in the background and reach the disk through the operating system's write-back
(`SPEC.md` lines 20895-20900 and 15620-15629).
A person notices the lack of a manager only as no dependency,
not as a missing flusher command.

### Step 3: cutover with a fence

On the second branch,
step 3 is built behind a switch:
`commit_lane_service.rs`,
the new lock name `flusher.v2.lock`,
the legacy probe seam on the old name,
and `cli-git-service --lane <dir>` with `--lane-interval-millis`
(`doc/handover/cli-git-commit-protocol-models.md` lines 1798-1823;
design record lines 2477-2480;
`package/git-policy/cli/src/native/service/service_main.rs` at branch lines 107-119 and 184-192),
while the shipped unit files do not pass the flag.
The cutover with a real old binary and the owner's step of passing the flag were never done
(`doc/handover/cli-git-commit-protocol-models.md` lines 1994-2053).
`main` does not do this in the same form:
it has no `--lane`,
no `--flush-lane`,
no `flusher.v2.lock`,
no doorbell and no lane service.
Its service was rebuilt on 2026-11-12 to start from the wrapper itself and needs no unit file
(`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`;
`SPEC.md` lines 20318-20341),
and an earlier release's service is retired when a client greets it
(`SPEC.md` lines 20323-20328,
15590-15640).
`main`'s lock names are Git's `index.lock` with the `cli-git-service` marker
and `cli-reclaim-*` claim files for stale locks (`SPEC.md` lines 21304-21550),
and `refs/worktree/cli-git-service/<batch>` for a batch's scratch reference
(`SPEC.md` lines 17938-17944).
The branch's decision 23 record is on `main` in
`doc/decision/cli-git-commit-protocol-owner-answers-of-2026-11-03-and-2026-11-04.md` line 62,
but its implementation and cutover fence are not.

What a person who commits notices:
on `main` there is no lane flag and no cutover step to run;
a release change writes no unit file and asks the manager for no reload
(`SPEC.md` lines 15640-15740),
and a commit that finds an older service running has that service retire first.
The missing fence would be visible only if the old flusher protocol were live,
which on `main` it is not.

### Step 4: recovery and preservation

On the second branch,
the models and components of recovery and preservation exist:
crash models `model_m1_crash.rs` and `model_m1_reclaim_r19.rs`,
disposal and ledger components (`commit_disposal.rs`,
`commit_ledger.rs`,
`commit_inbox.rs`,
`commit_spool.rs`) and crash injection at disposal steps
(`doc/handover/cli-git-commit-protocol-models.md` lines 1662-1796,
1994-2053;
design record lines 2491-2498).
The coverage map still marks several step 4 rows `NotYet`:
preservation-boundary crashes (`model_target_tests.rs` line 84),
every forcing error (line 134),
held-version completion (line 97),
and the retention row and capture row `Narrower`
(`model_target_tests.rs` lines 85-98 and 134-138).
So even on the branch step 4 is partial and not wired.

`main` does recovery and preservation in another form,
with a different protocol:
the service journal settles an unfinished batch before its next batch (`SPEC.md` lines 25235-25330),
a dropped batch's commit is written to `refs/cli-git/kept/<batch>` before the intent goes
(`SPEC.md` lines 25300-25320;
`package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_land.rs`),
a held batch is settled when its lock goes (`SPEC.md` lines 17928-18066;
`package/git-policy/cli/src/the_background_commit_helper/landing_commits/held_commit_settle.rs`),
a commit leaves the paths of an owed index update out of its own index and names
`git reset -- <paths>` or `git commit -- <paths>`
(`SPEC.md` lines 20923-20931;
`package/git-policy/cli/src/the_background_commit_helper/landing_commits/owed_index_repair.rs`),
and isolated merges and worktree copies have their own journals and recovery
(`SPEC.md` lines 25330-25600).
`main` has no permanent ledger of every retired request,
no spool of request bytes for recomputation,
and no augmented-delta recomputation:
its finished records are pruned by `A_FINISHED_RECORD_IS_READ` and `DONE_RETAINED`
(`SPEC.md` lines 25245-25265).

What a person who commits notices:
on `main` after a kill or a crash,
the next command or the service settles a held commit and prints a line with the commit and its lock,
names the paths an owed index record holds and gives `git reset -- <paths>`
or `git commit -- <paths>`,
and keeps a commit whose branch does not show it on `refs/cli-git/kept/<batch>`,
which `git monochromatic-git-policy-cli kept-references` lists.
The design's stored outcome notice,
request identity and `commit-status` or `commit-drop`
commands are missing:
after a power loss `main` has no fresh attempt and no stored notice of what happened.

### Step 5: installation

On the second branch,
the step 5 models are not built:
the coverage map marks open-descriptor writes,
atomic saves,
oversized and raced reads,
and expiry between clock check and marker as `NotYet`
(`model_target_tests.rs` lines 165-168),
and the design record lines 2500-2508 say the models come first,
then components,
with the lock reclaim of decision 20 wired after the review of
`fix/git-policy-cli-index-lock-reclaim-without-flock`.
The only step 5 work on the branch is the decision 20 model
`model_m1_reclaim_r19.rs` (handover lines 751-764)
and the map row `Narrower` for the claim chain's remaining slot handling.

`main` already does parts of step 5 in its own form:
the lock reclaim of decision 20 is shipped as a claim chain on every file system
(`SPEC.md` lines 16992-17455 and 21375-21550;
`package/git-policy/cli/src/waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/choosing_one_reclaimer_of_a_stale_lock.rs`
and `service_index_claim_files.rs`),
with the owner's answer "Claim files always" (`SPEC.md` lines 21387-21389).
`main`'s landing holds `index.lock` only for the branch move and the index build
(`SPEC.md` lines 20530-20560),
keeps the racy stat times of the index (`SPEC.md` lines 20542-20550),
saves files by a crash-safe folder and rename path
(`package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file`),
and bounds reads with measured ceilings (`SPEC.md` lines 14253-14465).
The branch's step 5 models and components do not exist on `main`.

What a person who commits notices:
on `main` a killed service's stale `index.lock` is reclaimed by the next landing,
so the commit lands instead of waiting;
a lock nothing proves stale is named with the file and the `rm --` command
(`SPEC.md` lines 21304-21375).
An ordinary commit notices nothing of the missing models;
only a race at install,
an open-descriptor write or an expiry between check and marker
would show the gap,
and `main` has not measured that window with these models.

### Step 6: whole-command latency and notices

On the second branch,
step 6 is mostly not built:
the notice texts are drafts in the design record lines 2527-2608,
with option B's exact lines for landed,
conflict,
refusal,
signing failure,
stuck write and fresh attempt,
and `git commit-status`,
`git commit-drop` and `git commit-retry` named as placeholders
(design record lines 2522-2530,
2584-2608).
Decision 19's model `model_fresh_attempt_r19.rs` exists
(`model_target_tests.rs` lines 170-176;
handover lines 1662-1715),
and the coverage map marks whole-command timing,
no-manager preparation timeout and the notice rows as `NotYet` or `Narrower`
(`model_target_tests.rs` lines 169-176;
handover lines 540-543).
`WAIT_DRAIN` is unshipped.

`main` does some of step 6 in another form:
it has a commit timing log and measured ceilings
(`SPEC.md` lines 13590-13625 and 14353-14465;
`package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs`),
a summary line after a landing (`SPEC.md` lines 20603-20608),
an amend note naming the branch,
the landed commit and that earlier commits were left as they are
(`SPEC.md` lines 24322-24326;
`amend_lands_as_new_note` in
`package/git-policy/cli/src/asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/landed_summary.rs`),
held-commit lines and `kept-references` (`SPEC.md` lines 700-735,
17956-18030),
a replay conflict message saved in a file with the command that reuses it
(`SPEC.md` lines 25107-25112),
and the owed-index notice with `git reset -- <paths>` or `git commit -- <paths>` (`SPEC.md` lines 20923-20931).
It has no `commit-status`,
`commit-drop` or `commit-retry` command,
no `kept:` lines with retained versions and saved copies,
and no stored outcome notice:
`git monochromatic-git-policy-cli --help` lists only `service status`,
`kept-references` and the other commands named here (`management_arguments.rs` lines 74-103),
and decision 19's fresh attempt and notice are not implemented in `main`'s recovery
(`SPEC.md` lines 25235-25330).

What a person who commits notices:
on `main` a commit prints its own summary line and each outcome has its own message:
a conflict names the paths and saves the typed message with a command to reuse it,
an amend on a moved branch says it became a new commit,
a commit held behind a lock says it is kept and names the lock and `rm --` path,
a push failure leaves its own notice.
The design's option B lines,
with request identity,
`kept:`,
`saved copies:`,
`conflicted path:` and `signer:`,
are absent,
and after a power loss there is no stored notice and no fresh attempt:
a person sees no `git commit-drop` or `git commit-retry` command to run.

### Step 7: scope and enablement

On the second branch,
the disposable Git experiments exist in `model_git_experiments_tests.rs`
(design record lines 2611-2618;
handover lines 1458-1543):
packed refs,
linked worktrees,
the side-ref transaction,
torn instructions,
the order of the ref and the answer,
and a kill at each persistence boundary.
The warning for an older Git,
the level 2 decision and the no-opt-out rule
are stated in the design record lines 2616-2619,
but the branch changed no shipped program for them.

`main` does step 7's warning and no-opt-out rule:
`SPEC.md` lines 27067-27095 say the executable is tested with Git 2.56.0,
`MINIMUM_GIT_VERSION` names it,
and an older Git prints one warning to standard error naming the Git found,
the version it reported and the version the wrapper was tested with,
then runs the command as usual,
by the owner decision of 2026-11-04
"Raise minimum,
drop the test,
merely print a warning on older git and not refuse."
`SPEC.md` lines 20313-20316 say the commit path is on in every repository
with no configuration key or environment variable that opts out of it.
`main` has no level 2 behavior to enable or disable;
the branch's design keeps it off.
The branch's `model_git_experiments_tests.rs` and its rows are not on `main`.

What a person who commits notices:
on `main` with Git older than 2.56.0 one warning line appears on standard error before the command,
naming both versions,
and the commit continues;
there is no opt-out and no level 2 switch.
Nothing of step 7 is visibly missing in an ordinary commit.

## Was the work ordered to be resumed, and did the waited-for step land

Yes,
the work was ordered to resume after the tokio commit-path step.
The judged page records the owner's answer of 2026-11-04
(`doc/planning/git-policy-cli-old-branches-judged-2026-11-11.md` lines 165-170,
repeated at lines 380-385):

> The owner answered the pause of 2026-11-04 with "Resume after tokio's step (Recommended)"
> ("The commit protocol paused on 2026-11-04",
> a questions-file section that left the file on 2026-11-19;
> this file keeps its answer),
> and named this branch and `feat/git-policy-cli-commit-protocol-models` as the two to compare with main
> "before anything is built".

The judged page adds at lines 172-174:
"The gate of that answer is not met yet.
`doc/planning/git-policy-cli-full-tokio.md` ends at step T13 and puts the commit path last,
and the handover's tokio entries of 2026-11-10 record steps T12 and T13 as the current work."

On `main` at `1e990aa56f`,
the waited-for step has not landed.
`package/git-policy/cli/doc/the-tokio-move-and-what-remains.md` lines 3-34 say:
the service's request queue and after-commit work are on the runtime,
the landing's thread enters the runtime for each queue wait,
and "The landing's own Git steps are still called synchronously from that thread".
The same page's "What remains" says:
"The rest of step T12 and the commit path are issue 6364's,
and the plan they belong to is `doc/planning/git-policy-cli-full-tokio.md`."
Step T13's guards landed on `main`:
`package/git-policy/cli/src/checking_the_source_tree_against_the_rules/blocking_code_off_the_runtime_tests.rs`,
`..._rules_tests.rs` and `..._fixture_tests.rs` exist,
and the full-tokio plan records T13 and its merge into the jam-fix integration
(`doc/planning/git-policy-cli-full-tokio.md` lines 9476-9770).
Four slices named by the routing table of 2026-12-02 are not ancestors of `main`:
`7ed062b33a`,
`d45106ed1d`,
`3a1de3fd9e` and `dd78289ee1`
(`git merge-base --is-ancestor` answers no for each at `1e990aa56f`).
The routing table also records issue 6364's four unmerged slices
(`doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/routing-table-of-open-issues-that-carry-a-blocked-by-label-slice-2-of-4.txt`
lines 165-190,
especially lines 182-185).
So the tokio commit-path step has not landed:
T13's guards and part of T12 are on `main`,
and the rest of T12 and the commit path are not.
The owner's comparison before building has therefore not started.

## What of the two branches must reach `main` so that nothing is lost

The judged page proposes keeping both branches and merging nothing as is.
This section names only what `main` lacks;
it does not propose deleting or merging a branch.

### From fix/git-policy-cli-commits-never-fail

Three files exist only on this branch and none of their content is on `main`.
They carry the design,
its review history and the owner answer meanings:

- `doc/planning/cli-git-commits-never-fail.md` (2711 lines at the tip).
  Sections that stand nowhere else:
  "How this record reads" (lines 13-45),
  "Scope:
  what the owner settled" (lines 46-100),
  "What the code shows about why these fail" (lines 101-123),
  "Transaction model" and "Owner decisions of 2026-11-03 (question tool),
  with the scenarios shown" (lines 124-286),
  the "Normative state machine (revision 19)" and its rationale sections (lines 287-1850),
  "What is guaranteed to complete,
  and what may wait (revision 18)" (lines 1851-1921),
  "Item 4" and its moved-head decisions (lines 1937-2012),
  "Merges,
  by the same lens" (lines 2013-2084),
  "Residues,
  by class" (lines 2085-2132),
  "Exits that stay nonzero" (lines 2133-2154),
  "Questions for the owner (picks in force)" (lines 2155-2206),
  "Owner questions for revision 12 (answered)" (lines 2207-2233),
  "Acceptance target" (lines 2239-2375),
  "Rule conflicts and the decisions that rank them" (lines 2376-2402),
  "Ordered plan to the live protocol (round 22)" (lines 2403-2620),
  including all seven step statuses and the accepted option B notice drafts (lines 2527-2608),
  and "Verification plan and build order" (lines 2621-2711).
  Its owner decision entries carry the fuller meanings,
  options and scenarios
  that `main`'s decision records hold only as labels or short answers,
  and the owner decisions those five sentences record are stated there with their scenarios.
- `doc/planning/cli-git-commits-never-fail-review-history.md` (2108 lines).
  It holds the revision 11 onward review history,
  the answers to the eleventh through seventeenth reviews,
  the full text of owner questions 5 to 8 and revision 12's questions,
  the moved rationale sections and the evidence for the 120 s commit
  (headings at lines 11,
  72,
  123,
  247,
  276,
  343,
  394,
  466,
  714,
  813,
  920,
  1055,
  1093,
  1115,
  1396,
  1431,
  1520,
  1590,
  1730,
  1797,
  1841,
  1935,
  2030).
- `doc/planning/cli-git-commits-never-fail-review-history-archive.md` (703 lines).
  It holds the answers to the first ten reviews,
  the revision 9,
  10 and 11 changelogs and the retired MG-A merge text
  (headings at lines 6,
  28,
  69,
  147,
  227,
  300,
  360,
  405,
  441,
  532,
  568,
  595,
  640).

The branch's `package/git-policy/cli/SPEC.md` edits in the six commits
need no separate port:
`main`'s `SPEC.md` lines 11972-12085 and the two decision records on `main`
already carry the labels and many meanings,
and the five sentences whose fuller wording the judged page named are quoted word for word
in this page with their commits.
Nothing from the branch's code commits `53e40e9fc0`,
`7b7d9870f3` and `26db9e54af`
must reach `main`:
`main` already states the rule in another form
(`SPEC.md` lines 13282-13360;
`package/git-policy/cli/src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/transaction_git.rs`)
and the retry direction is superseded by the owner's correction
"never fail doesn't primarily mean retries!"
(`SPEC.md` lines 11980-11986).
The design record's own "What exists on the branch from before the correction"
(lines 30-43) names those three commits and their retry attempt,
so the record preserves what the code commits were.

### From feat/git-policy-cli-commit-protocol-models

The handover and the models and components exist only on this branch.
`main` has no file under `package/git-policy/cli/src/native/model/` or
`package/git-policy/cli/src/native/commit/commit_lane_state.rs`,
and no matches for `LaneDocument`,
`flusher`,
`doorbell` or `--lane`.

Files and sections that must reach `main`:

- `doc/handover/cli-git-commit-protocol-models.md` (2053 lines at the tip).
  Sections that stand nowhere else:
  "Closed in round 13" (lines 8-61),
  "Observations for the design reviewer" (lines 62-80),
  "Coverage of the revision 18 acceptance target" (lines 81-544),
  "Still queued" (lines 545-567),
  "Round 14 state" through "Round 30" (lines 568-2053),
  including "Step 1 built" (lines 1584-1661),
  "Round 24:
  the step 1 review fixed,
  and plan step 2 built" (lines 1662-1723),
  "Round 26:
  plan step 3,
  the cutover fence and the service side behind a switch" (lines 1798-1824),
  and "Open,
  not started" (lines 2041-2053).
  The coverage map counts at the tip are 66 covered,
  20 narrower,
  9 historical and 13 not yet
  (`doc/handover/cli-git-commit-protocol-models.md` line 1823;
  `package/git-policy/cli/src/native/model/model_target_tests.rs` lines 212-218).
- `package/git-policy/cli/src/native/model/` whole (76 files at the branch tip):
  the models and their tests,
  `model_target_tests.rs` with the coverage map and its count check,
  `model_git_experiments_tests.rs`,
  `model_fresh_attempt_r19.rs`,
  `model_capture_reclaim_r23.rs`,
  `model_disposal_r23.rs`,
  `model_helper_bound_r20.rs` and the rest of the list in the branch's tree.
  These are the evidence the design's acceptance target is checked against.
- `package/git-policy/cli/src/native/commit/` (38 new files and changes to `mod.rs` against the branch's merge base):
  `commit_lane_state.rs` and `commit_state_log.rs` with their tests;
  `commit_ledger.rs`,
  `commit_request.rs`,
  `commit_spool.rs`,
  `commit_inbox.rs`,
  `commit_identity.rs`,
  `commit_integrity.rs`,
  `commit_disposal.rs`,
  `commit_replay.rs` and their tests;
  `commit_lane_lifecycle.rs`,
  `commit_flusher.rs`,
  `commit_flusher_unit.rs`,
  `commit_helper_launch.rs`,
  `commit_drain.rs`,
  `commit_lane_service.rs` and their tests;
  and the `mod.rs` declarations of those modules (branch `commit/mod.rs` lines 86-140).
  `main`'s source has moved since;
  these files must be ported by step to the folders `main` uses,
  not copied beside it as is.
- `package/git-policy/cli/src/native/service/service_main.rs` additions in the branch:
  the `--flush-lane`,
  `--lane` and `--lane-interval-millis` switches
  (branch `service_main.rs` lines 104-115 and 181-190;
  handover lines 1994-2004).
  `main`'s service entry differs and the launch route was replaced on 2026-11-12,
  so the service hook is the piece to judge on its own;
  the lane service code in `commit_lane_service.rs` and `commit_flusher.rs` is otherwise unique.
- The build wiring in `package/git-policy/cli/Cargo.toml`:
  the `[[test]]` target `native_models` and the `test-seams` feature;
  in `package/git-policy/cli/mise.toml`:
  `native:test:model` and `native:clippy:seams`;
  and the `model/` paragraph in the package `README.md`.
  These are unique to the branch and needed to build and run the models,
  but `main`'s Cargo,
  mise and README files have changed,
  so each belongs at `main`'s current location when the models are ported.

What `main` already says,
so it must not be ported as if new:
the labels and short meanings of the owner decisions,
in the two decision records named in this page;
the claim-chain dependency of step 5,
which landed on `main` separately (`SPEC.md` lines 21375-21550);
the older-Git warning and the no-opt-out rule (step 7);
`main`'s own journal,
held-commit,
kept-reference and owed-index mechanisms (steps 1,
4 and 6);
and the service start without a service manager (step 2 and 3).
The branch's models and components still carry the design work the judged page called
still wanted and missing;
when they are ported,
the design record's "Ordered plan" and the acceptance map are the list
of what to close.

## What this run did not do and what it decided

- It changed no code and no test,
  built nothing,
  and ran no test or guard,
  so there is no red guard to show and no test result to report.
- It did not merge,
  rebase,
  delete or propose a round for either branch.
  It read the branch records through `git show` and left the branches untouched.
- It did not edit `doc/decision/` or any generated file.
- It decided to quote the five decisions from the branch's `SPEC.md` word for word
  even though their labels are now in `main`'s decision records,
  because the branch's sentences carry the mechanism and the full meaning
  that the decision records on `main` shorten;
  this page therefore holds that meaning on `main` once merged.
- It decided that the three design record files and the models handover plus the model and
  commit component files are what must reach `main`,
  while the branch's old `SPEC.md` edits,
  the three code commits and the already-landed
  claim chain and Git-version warning do not need a port.
- It left out the other two branches of the judged record
  (`refactor/git-policy-cli-source-layout` and `fix/git-policy-cli-open-issues-next-batch`)
  because the task names only the two commit-design branches.
- It left out the release state,
  the issue tracker state and any current issue closure
  for issue 6364 beyond what `main`'s own records state:
  four named slices are not ancestors of `main`,
  and the package page says the rest of T12
  and the commit path remain.
- Open question for the owner:
  whether the five fuller sentences should also be inserted into `main`'s `SPEC.md`
  or stay recorded in this page and the preserved design record.
  This run left `SPEC.md` unchanged because it changes no code.
