# What `main` does for each finding of issue 6426

Status:
 unapproved,
 non-final.
The owner declares completion.
Kind of work:
 reading only.
No file of the repository was changed,
no test,
build or command that changes a repository was run,
and no guest or container was started.

Read from my worktree `pi-survey-what-main-does-for-each-finding-of-issue-6426-on-held-push-and-landing-branches`,
which was `origin/main` at `22fbd921e8989592023498933777bc5b9684f594`
(2026-12-02T08:03:56-05:00) while this read was made
and stands at `dd69785fda6d15d4b3c0c6618b4358345e81b6d1`
(2026-12-02T09:56:31-05:00) after the merge the resumed run made.
The merge touched no file any verdict here rests on,
and every `SPEC.md` line cited below was moved to where it now stands.
The tips `52701f4a5b`,
`a38c6dbcc7`,
`a2f64e8f36`,
`d12acf3d2a`,
`bdcdbca2d6`,
`44647d7aa6`,
`f350db8065`,
`ad03d5c8cf`,
`b5353bf258`,
`bba41f27d6`,
`874425487f`,
`de9bb8c909`,
`2d3d754c7d`,
`5ca7b7cc9c`
and `c4b8220a3b` were read through `git show` and `git diff origin/main...<tip>` without checking any of them out.

The issue was written 2026-11-24T00:50:30Z
(`gh issue view 6426 --json createdAt`),
so a control that came to `main` before that date is no evidence that a finding was mended after it.
Every such control below says so,
and then the finding is judged on the code.

## Count by verdict

41 findings were weighed,
in the issue's own order:
46 rows,
five of which name a defect the review found in a branch rather than a state of `main`.

- `ROUND`:
  3 (`F4`,
  the push of a branch that is not checked out,
  and `F25` and `F32`,
  which name one state of `main` in the two sections the issue puts it in:
  the retiring service that does not end within a bound).
- `SENTENCE`:
  12 (`F6`,
  `F11`,
  `F19`,
  `F26`,
  `F29`,
  `F34`,
  `F35`,
  `F38`,
  `F39`,
  `F42`,
  `F43`,
  `F46`).
- `KEPT`:
  23 (14 of the push section,
  both of the relink section,
  three of the landing section,
  the drain's own use by controls,
  the stopped push's sweep and the lock judgement,
  and the three blocking-wait states that `main` states and bounds).
- Not reached by reading:
  3 (`F18`,
  `F27`,
  `F28`).

## Step 1: every finding the issue names, in its order and words

The issue names five sections,
each with a branch or tip.
Its one comment (2026-11-24T01:45:53Z,
by the same author) adds branches of the same two lines of work
and the findings its sections lack;
those are listed with the section they belong to
and marked "(comment)".

### Push of a branch that is not checked out (`52701f4a5b`)

- F1.
  "one unstaged edit of a file a recorded branch move changes stops every command in that worktree for ever".
- F2.
  "the same state with the file deleted writes the branch's content back over the deletion and calls the edit kept".
- F3.
  "any command deletes the record of a move still in flight
  (`auto_push_branch_move_repairs.rs:454`,
  two reproductions)".
- F4.
  "The fix it makes to `main`:
  `git push origin topic` with `main` checked out publishes
  "Merge origin/topic into main" and leaves local `topic` at its old tip."
- F5 (comment).
  "the repair after the move overwrote an edit a person staged to a file the merge wrote".
- F6 (comment).
  "a move of a reference that no worktree holds,
  raced by `git worktree add` of that branch,
  reported the branch "is not at it" when it was and left a checkout whose next commit reverses the published merge".
- F7 (comment).
  "an explicit push whose merge landed on the remote but was reported failed
  exited with the first rejection and never said the merge is published".
- F8 (comment).
  "recovery of a merge that already landed installed over a file the person had staged and then unstaged".
- F9 (comment).
  "a `git worktree list` that fails was read as "no worktree holds the branch",
  so a branch that is checked out was moved without its checkout".
- F10 (comment).
  "a stop between the move of the reference and the look for a holder
  left a raced checkout with no record for recovery to finish".
- F11 (comment).
  "a mixed reset in the window before the move made the index agree with the branch
  while the merge's bytes stayed in the worktree,
  so the next commit put them on another branch".
- F12 (comment).
  "an automatic push whose merge the remote accepted but whose connection dropped
  is reported failed and never looked up".
- F13 (comment).
  "a record of a moved branch whose owner is the resident service is skipped at every later sweep,
  so a worktree stays at the new tip with the old files".
- F14 (comment).
  "after a mixed `git reset` the recovery calls the checkout right and deletes the record,
  so `git commit --all` commits the old files over the merge".
- F15 (comment).
  "a record left for a branch no worktree holds is never removed,
  and deleting or renaming that branch then stops every wrapper command,
  `git commit` among them".
- F16 (comment).
  "a file the merge added that the person deleted comes back on the next command".
- F17 (comment).
  "`git rm --cached` of such a file stops `status`,
  `add`,
  `log` and `commit`,
  with a printed remedy that overwrites the person's file".
- F18 (comment,
  branch `ad03d5c8cf`).
  "the retry drain forgets a plan when the notice of a final failure could not be written
  (no plan,
  no notice,
  nothing pushes the commit again)".
- F19 (comment,
  branch `b5353bf258`).
  "a push reads its gate records on a runtime worker with no ceiling".

### Wake of the relink (`a2f64e8f36`)

- F20.
  "A wake no service took is no longer answered as delivered".
- F21.
  "a landed commit's unconfirmed hand-over says what is known".

### Landing never waits (`d12acf3d2a`)

- F22.
  "Landing never waits":
  a commit never waits behind housekeeping in its service
  (the section's title and its two branches,
  `de9bb8c909` and `d12acf3d2a`).
- F23.
  the same,
  behind a push in its service.
- F24.
  the same,
  behind a package repair in its service.
- F25.
  "the service's exit calls a drain that waits with no timeout,
  so a service asked to retire would end only when a removal does
  (this issue's `bdcdbca2d6` section holds that)".
- F26.
  "a slow permit given back while its timed-out job still ran" (seventh review of the landing branch).
- F27.
  "a package repair's clone removing a destination file it never made" (seventh review).
- F28.
  "a look cut at 150 s while a trash is still inside its own 120 s bound,
  the cut spending a try".
- F29.
  "a landing's background sync dropped,
  not retried,
  when both slow places are busy for five seconds".
- F30.
  "`taken` added to the protocol with no version change,
  so a new wrapper against an older service says "could not be handed over" for work that was done".
- F31.
  "the lease moved from 120 s to 240 s with comments still citing the old measurement".

### Retiring service ends within a bound (`bdcdbca2d6`)

- F32.
  "A control and three unit tests that fail with the release of the waiting batch taken out;
  four ways out each end at about 2.0 s";
  the bound is the finding:
  a service asked to retire ends within it.
- F33.
  "`drain()` still waits without end for controls" (stated as unchanged on the branch).
- F34.
  "Main too:
  an `fsync` in the kernel holds the exiting process past the bound".
- F35.
  "Main too:
  a push cut off by a retire is taken up again only after about 120 s".
- F36.
  "The drain-ceiling branch `f350db8065` does the same thing twice and is to be set aside once this one is merged".

### Stopped push (`44647d7aa6`)

- F37.
  "The sweep a stop owes is recorded in the repository's Git directory".
- F38.
  "the guard follows the stop's path over 152 files and fails on five planted shapes".
- F39.
  "Unchanged and stated:
  a `setsid` child the stop cannot reach,
  finding 6's size".
- F40.
  The review's first finding on the branch:
  "with the blocking pool held,
  the stop returns at its ceiling with the sweep undone
  and nothing ever does that sweep (the record of owed sweeps is never read)".
- F41.
  The review's second finding on the branch:
  "its new guard covers two files and misses `eprint!`,
  `println!`,
  `libc::write` and a helper in another file".
- F42.
  "`main` has the defect of `44647d7aa6`
  (a member the kernel will not release:
  23,120 ms against 17,928 ms under an 18,095 ms ceiling".
- F43.
  the same review:
  "a held blocking pool:
  30,000 ms against 18,118 ms".
- F44.
  the same review:
  "a zombie `main` never collects".
- F45.
  "The helper that runs a job "no longer than" a duration applied the whole duration to the wait for a permit
  and again to the wait for the job,
  so a stop with a ceiling of one second answered after 1.35 s".
- F46.
  "a server-name query that runs after a push is stopped,
  inside the push's measured time,
  with a bound of its own of 30 s,
  which could account for the longest sighting of a stopped push in the gate (57.6 s)".

## Step 2 to step 4: each finding, the code on `main`, its control, and the verdict

Each section's first line is the finding in about ten words,
then its verdict.
`NONE` in a control line means no control on `main` asserts that behaviour.

### F1. An unstaged edit at a changed path stops every command | KEPT

Code:
 `package/git-policy/cli/src/native/merge/merge_isolation_recovery.rs` settles any record whose owner died,
 and `merge_isolation_recovery_record.rs` reads a record's owner.
The settle never writes over a path that holds neither its old nor its merged content.
Control,
 quoting its assertion:
 `merge_isolation_recovery_record_decisions_tests.rs:417` `a_foreign_edit_stops_the_completion`:
`error.0.contains("f.txt") && error.0.contains("Nothing was changed"),` with its message `"{error}"`
and `assert!(record.exists());`.
When it came:
 2026-10-29T10:16:52-04:00 `1bb9d06ef0`,
 before the issue,
 so it is no evidence that the finding was mended since it was written.
Why the finding does not hold:
 the state the finding names is a record left by a killed move,
 and `main` refuses to finish it and says so,
 so no command is stuck on it,
 and `SPEC.md:14375` records the rule that a staged version is never written over
("Staged content is never written over:").
The branch's repair (`auto_push_branch_move_repairs.rs`) does not exist on `main`
(`git ls-tree -r --name-only origin/main | grep auto_push_branch_move` prints nothing),
and the same state is met by the merge isolation's own recovery.

### F2. A deleted file comes back over the deletion | KEPT

Code and control:
 `merge_isolation_carry_kept_path.rs` with `merge_isolation_carry_kept_path_tests.rs:66`
 `a_deleted_path_names_the_deletion_and_the_way_to_the_merges_version`:
`assert!(line.contains("a.txt holds nothing of yours"), "{line}");`
`assert!(line.contains("the merge's version of a.txt is in the merge commit"), "{line}");`.
A file that appears where the merge deletes is the same family:
 `merge_isolation_recovery_late_changes_tests.rs:410` `a_file_that_appears_where_the_merge_deletes_is_not_deleted`.
When it came:
 2026-11-09T01:03:19-05:00 `8f3474b0bf` introduced that late-changes control,
 before the issue.
Why:
 a deletion the person made is captured as a deletion of their own and is named as theirs,
 so nothing writes the merge's version back and calls it their edit.

### F3. A command deletes a record of a move in flight | KEPT

Code:
 `merge_isolation_recovery_records.rs` decides which records are looked at,
 and `merge_isolation_recovery_record_decisions_tests.rs:92` `a_live_owners_record_is_left_alone` is its control.
When it came:
 2026-10-29T10:16:52-04:00 `1bb9d06ef0`,
 before the issue.
Why:
 the record names its owner by transaction id and liveness,
 and a record whose owner lives is not touched,
 so no command deletes a move that is still in flight.
The branch's own file and its two reproductions are about a record shape `main` does not have.

### F4. A push of an unchecked-out branch is named after the checked-out one | ROUND

Code:
 `package/git-policy/cli/src/native/push/the_stacking_of_a_failed_push.rs:260`
 takes the branch from the worktree's `HEAD`
(`let branch_ref: Option<String> = checked_out_branch(&git);`,
 `checked_out_branch` at `push_stacking_the_command_itself.rs:196`),
while `local` is the pushed update's own object,
so the plan is `Reconcile { local: <the pushed branch's tip>, branch_ref: Some("refs/heads/main"), .. }`
(`the_stacking_of_a_failed_push.rs:261`).
 `auto_push_reconcile_plan.rs:143` words the merge from that field,
 and `:159` builds
`"Merge {remote}/{short} into {merged_into}\n\nCreated by monochromatic-git-policy-cli {label} because {remote}/{short} advanced after the commit landed.{published}"`,
where `{merged_into}` is `main` in this state.
The push then reports
(`auto_push_reconcile_run.rs:426`)
`"{branch} itself and the worktree are unchanged ({reason}); update {branch} with `git merge --ff-only -- {quoted_remote}/{quoted_short}` when the worktree allows."`
with the reason `"the branch moved after the commit landed"`
(`auto_push_reconcile_branch_advance.rs:299`) or `"this worktree has another branch checked out"`
(`:293`).
Control:
 `NONE`.
 `grep --line-number --recursive --ignore-case 'not checked out' package/git-policy/cli/src`
 finds no control and only the doc comment at `push/auto_push_destination.rs:147`
("so a push of a branch that is not checked out names both sides;"),
which is about where the push goes,
 not about the merge and the branch.
Reached without a person forcing anything:
 yes.
A typed `git push origin topic` whose `origin/topic` moved under it
(the daily race this wrapper exists for) takes this path,
and an automatic push whose branch is checked out in another worktree of the same repository meets the same field:
`plan.branch_ref` is that worktree's `HEAD` branch.
What is lost:
 not bytes,
 but a published statement.
The merge on `origin/topic` says it was made into `main`
and that a commit of the person's landed and the remote advanced after it,
and neither is true of `main`,
which cannot be corrected without rewriting published history.
Both facts stand in the repository's records:
`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:360`
("also for a push a person typed and for a branch that is not checked out",
with the four things that change:
 the names,
 the local branch advanced to its own merge,
 the wording,
 and a branch checked out in another worktree) and `doc/planning/cli-git-save-and-go-on-behaviours-and-their-refusals.md:568`
names the merge's family and the wrong subject.
Real run met it:
 yes,
 the old handover's section
"A typed push of a branch that was not checked out published a merge labelled with the checked-out branch",
moved verbatim into `doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:467`.
Cheapest change and its one control:
 set `plan.branch_ref` to the pushed update's own branch (`update.remote_ref`) instead of the worktree's `HEAD`,
so the merge is worded into `topic` and `advance_local_branch_moving` finds the branch it must move,
and add one control in the shape of the branch's `binary_push_of_a_branch_not_checked_out_tests.rs:142`
`a_typed_push_of_a_branch_that_is_not_checked_out_is_named_after_that_branch` asserting `message.contains("Merge origin/feat/topic into feat/topic")`
and
`assert_eq!(tip(fixture, world.repo.as_path(), "refs/heads/feat/topic"), published, "the pushed branch follows its merge");`.
The routing round's closing comment read
`auto_push_reconcile_branch_move.rs` and `auto_push_destination.rs:147` as "done another way";
both are real,
and neither is the field that words the merge.

### F5. The repair overwrote a staged edit of a merge's file | KEPT

Code:
 `SPEC.md:14375`
("Staged content is never written over:",
with the reason that "a staged version has no other name").
Control:
 `merge_isolation_recovery_record_decisions_tests.rs:482` `a_staged_change_of_a_merged_path_is_not_a_started_merge`:
`assert_eq!(outcomes[0].action, MergeRecoveryAction::Discarded);` `assert_eq!(snapshot(&world), before);`
`assert_eq!(git_text(world.repo.as_path(), &["rev-parse", "main"]), world.old_oid);`.
When it came:
 2026-10-29T10:16:52-04:00 `1bb9d06ef0`,
 before the issue.
Why:
 a staged change to a path the merge changes is another session's work,
 and recovery discards the record rather than the work.

### F6. A reference move raced by `git worktree add` | SENTENCE

Code:
 the move is a compare-and-swap of the named branch
(`auto_push_reconcile_branch_move.rs:324`,
`"update-ref"` with `-m`,
 the branch,
 the merge and `local`),
made only after `still_on_the_branch` (`:105`) has asked `symbolic-ref --quiet HEAD` and `rev-parse --verify HEAD^{commit}`,
and the worktree's files are written before it.
Control:
 `NONE`,
 and no message on `main` says a branch "is not at it":
`grep --line-number --recursive 'is not at it' package/git-policy/cli/src` finds only two unrelated controls.
Reached:
 a `git worktree add` of that branch that finishes between the tip read and the swap
leaves a new checkout at the old tip while the branch moves,
so the next commit there is a sibling of the merge and the remote refuses it as a non-fast-forward.
Nothing reverses the merge,
 which is what the finding names as the loss.
Nobody has met this on `main` and nothing is lost while the branch is one merge ahead.
Sentence and where it belongs:
 in `package/git-policy/cli/doc/` under the merge-recovery heading that already states when a branch moves,
one line:
 "a checkout made of the branch while its files are being brought to the merge sits at the old tip,
 and its next commit is a sibling of the merge the remote then refuses as a non-fast-forward".
This is reasoned from the code and was not probed.

### F7. A published merge reported as a failure | KEPT

Code:
 `push/matching_push_delivered_the_recorded_branch.rs` asks the remote with `git ls-remote`
before a failed push is called failed,
and its doc says why the status is not evidence:
`"the remote may or may not have taken that commit" about a commit the remote had`.
Control:
 `matching_push_delivered_the_recorded_branch_tests.rs:92` `every_push_url_must_name_the_commit`,
 and `:177` `the_commit_the_remote_names_was_delivered`.
When it came:
 2026-11-10T23:09:51-05:00 `47c1f07a35`,
 before the issue,
 so this is no evidence that the finding was mended after it was written.
Why it covers the finding:
 the state is a push whose connection dropped after the remote took the objects,
 and on `main` that push's own status is questioned by reading the remote,
 so the words and the retry both follow what the remote holds.

### F8. Recovery installed over a staged-then-unstaged file | KEPT

Same code and reading as F5:
 the staged content is the thing `SPEC.md:14375` and `a_staged_change_of_a_merged_path_is_not_a_started_merge` protect,
and unstaging it leaves a worktree file that is neither the branch's nor the merge's,
which `a_foreign_edit_stops_the_completion` refuses to write over.
Control:
 `merge_isolation_recovery_record_decisions_tests.rs:417` and `:482`.
When they came:
 2026-10-29T10:16:52-04:00 `1bb9d06ef0`,
 before the issue.

### F9. A failed worktree listing read as "no worktree holds the branch" | KEPT

Code:
 `main` never asks `git worktree list` to decide whether a branch may move.
`advance_local_branch_moving` asks this worktree's `HEAD` and tip
(`auto_push_reconcile_branch_advance.rs:287` and `:296`),
and the move asks the same question again either side of its write
(`auto_push_reconcile_branch_move.rs:262` and `:286`);
where a worktree's branch is read elsewhere it comes from the Git directory
(`push/push_failure_notice_worktrees.rs:66` `checked_out_branches`).
Control:
 `NONE`,
 and none is needed:
 the failing question of the finding is not asked,
 so its misreading cannot happen.
When the replacement came:
 the layout of the question is older than the issue
(`still_on_the_branch`'s file was created 2026-11-26T20:33:46-05:00 `d66e6ae5b5`,
and the checks it holds were in `auto_push_reconcile_branch_advance.rs` from 2026-11-04T19:02:46-05:00 `c32574a402`).
Why it covers the finding:
 a command of another worktree can switch the branch between the two questions,
 and that refusal is the state the finding asks not to be read as a move.

### F10. A stop between the reference move and the look for its holder | KEPT

Code:
 `fast_forward_recorded` writes the merge's intent
(`record_merge_intent`,
 `auto_push_reconcile_branch_advance.rs:361`) before the move runs,
and removes it only after the move answered `Ok`;
a record whose owner died is settled by the next command
(`merge_isolation_recovery.rs`).
Control:
 `merge_isolation_recovery_record_decisions_tests.rs:320`
 `a_merge_killed_after_the_checkout_update_is_completed` and `:382`
 `a_merge_killed_between_the_worktree_and_the_index_is_completed`.
When they came:
 2026-10-29T10:16:52-04:00 `1bb9d06ef0`,
 before the issue.
Why:
 the record exists before anything is written,
 so a stop cannot leave a changed checkout with no record.

### F11. A mixed reset in the window before the move | SENTENCE

Code:
 the status read and the write are two Git runs of `advance_local_branch_moving`
(`--no-optional-locks status --porcelain=v1 -z --untracked-files=no` at `:303`,
then the move),
and the window between them is the one a person's command can open.
Control:
 `NONE`.
 `merge_isolation_*` covers the record a killed move leaves,
not a reset landing inside a living one.
Reached:
 a `git reset --mixed` typed in that window on the branch the move is about to fast-forward,
which leaves the index agreeing with the branch while the worktree holds the merge's bytes.
Nobody has met it and the window is one Git start.
Sentence and where it belongs:
 beside `advance_local_branch_moving`'s own doc,
 one line:
 "a reset that lands between the status read and the move leaves the index and the worktree disagreeing with the branch,
 and the next `git commit --all` there carries the merge's bytes onto another branch".
This is reasoned from the code and was not probed.

### F12. An automatic push whose merge the remote took, reported failed | KEPT

Same code and control as F7:
 `matching_push_delivered_the_recorded_branch.rs`
and its controls `:92`,
 `:177`,
 `:196` and `:250`
(`a_remote_naming_another_object_proves_nothing`,
 `a_remote_that_cannot_be_asked_proves_nothing`).
When it came:
 2026-11-10T23:09:51-05:00 `47c1f07a35`,
 before the issue.
Why:
 the recorded branch's delivery is read from the remote itself,
and a delivery the wrapper cannot prove is never claimed,
so the automatic push's words follow the remote.

### F13. A record owned by the resident service skipped at every sweep | KEPT

Code:
 `merge_isolation_recovery_records.rs` reads the owner of every record,
and `merge_isolation_recovery_record_decisions_tests.rs:92` `a_live_owners_record_is_left_alone` is its control:
the record of a live owner is left,
 and the move either completes or the record stays for the owner.
Where the owner is the service and its move landed in another branch's checkout,
 `merge_isolation_recovery_settle_and_other_commands_tests.rs:294`
 `a_landed_merge_in_another_branchs_worktree_keeps_its_record` carries the message `"the record that names the installed merge is kept"`
and `SPEC.md:25195` states the rule
("another branch's checkout has nothing for it to finish and nothing of it was saved").
When they came:
 2026-10-29T10:16:52-04:00 `1bb9d06ef0` and 2026-11-10T10:19:57-05:00 `27e1a5e859`,
 before the issue.
Why:
 the record is kept and named rather than skipped,
so the worktree is not left at the new tip with the old files,
and a command there either finishes the merge or says which branch it is for.

### F14. Recovery calls the checkout right and deletes the record | KEPT

Control and assertion:
 `merge_isolation_recovery_record_decisions_tests.rs:482` `a_staged_change_of_a_merged_path_is_not_a_started_merge`
(`assert!(!record.exists());` only because nothing of the merge had begun)
against `:417` `a_foreign_edit_stops_the_completion`,
which keeps the record:
`assert!(record.exists());`.
`SPEC.md:14375` gives the rule:
 a begun merge that meets a foreign file stops the command and says the merge is partly installed,
decided by what the index and the checkout hold.
When they came:
 2026-10-29T10:16:52-04:00 `1bb9d06ef0`,
 before the issue.
Why:
 the record goes only when the merge is complete or when nothing of it began,
so a checkout that disagrees with the branch is never called right.

### F15. A record for a branch no worktree holds is never removed | KEPT

Code:
 `merge_isolation_recovery_cleanup.rs` removes a record once the merge lands,
drops a kept side ref that is already gone
(`drop_side_ref_awaiting`,
 quoted in `SPEC.md:14372`),
and a record with no side ref that has nothing of the merge in the checkout goes
(`SPEC.md:25195`).
Control:
 `merge_isolation_recovery_record_decisions_tests.rs:140` `a_landed_merge_only_loses_its_record` and `:204`
 `a_branch_that_moved_before_the_checkout_changed_only_loses_its_record`.
When they came:
 2026-10-29T10:16:52-04:00 `1bb9d06ef0`,
 before the issue.
What remains,
 and why it is not the finding:
 when the merge did land in another branch's checkout,
`main` keeps the record and stops the command with a line naming both branches
(`a_landed_merge_in_another_branchs_worktree_keeps_its_record`);
that is a deliberate refusal with a named way out,
not a record nothing can clear,
and the branch's fix removes a record `main` chose to keep.

### F16. A file the merge added that the person deleted comes back | KEPT

Same code and reading as F2:
 the deletion is captured as the person's own,
named,
and the merge's version is pointed at
(`merge_isolation_carry_kept_path_tests.rs:66`,
`"a.txt holds nothing of yours"`,
`"the merge's version of a.txt is in the merge commit"`),
with `merge_isolation_recovery_late_changes_tests.rs:410`
 `a_file_that_appears_where_the_merge_deletes_is_not_deleted` for the other side.
When they came:
 2026-11-09T01:03:19-05:00 `8f3474b0bf`,
 before the issue.

### F17. `git rm --cached` of a merge's file stops four commands | KEPT

Reading:
 the state is an index without the path and a worktree without it,
which `merge_isolation_carry_kept_path.rs`'s `deleted()` capture holds as a deletion
(`worktree: None,` and `index: None,` inside `fn deleted(path: &str) -> CapturedPath`,
`merge_isolation_carry_kept_path_tests.rs:30`),
so the carry names it as the person's deletion and writes nothing.
`SPEC.md:14375` covers the other half,
an index entry that is neither the branch's nor the merge's,
which stops the finish and names the paths.
Control for this exact shape (a staged deletion of a path the merge writes):
 `NONE`.
What would settle it:
 one control that stages `git rm --cached` at a path the merge writes
and asserts `status`,
 `add`,
 `log` and `commit` all run.
This is my reading of the code,
 not a measured state.

### F18. The retry drain forgets a plan a notice could not be written for | NOT REACHED

What I read:
 `push/push_retry.rs` mentions an owed record
("so it is owed again at the next pause",
 `:280`) and `push_retry_store.rs` keeps a plan on disk,
which suggests the notice and the plan are separate.
The branch `ad03d5c8cf` adds `push/push_retry_owed_record.rs` and `landing/service_push_retry_owed_record_tests.rs:146`
 `a_refusal_no_retry_mends_keeps_the_plan_and_its_words_until_a_look_writes_them`.
What would settle it:
 reading `push_retry.rs`'s failure path with the store,
 or a probe of a plan whose notice cannot be written.
Nobody in the records I read has met it.

### F19. A push reads its gate records on a worker with no ceiling | SENTENCE

Code:
 `landing/work_item_holding.rs` reads each held record with
`crate::plain_file::read_plain_text` on the round's own thread,
with no ceiling around it
(`work_item_holding.rs:341` and the loop above it).
The branch `b5353bf258` adds `landing/gate_records_read_off_the_runtime.rs`
and its control `a_verdict_record_that_does_not_answer_ends_the_round_within_the_ceiling_and_the_push_is_tried_again`
(`gate_records_read_off_the_runtime_tests.rs:343`),
which builds its record as a FIFO (`make_pipe`,
 `:206`).
Control on `main`:
 `NONE`.
Reached:
 only a record that is a FIFO or on a mount whose server stopped,
which no ordinary run makes,
so nothing is lost and a round would hang.
Sentence and where it belongs:
 in the package's own doc on the service's work directory,
 under the heading for a round's reads,
one line:
 "a held record that is a pipe or on a stopped mount holds the round that reads it with no bound,
 and the push it was deciding waits with it".

### F20. A wake no service took is not answered as delivered | KEPT

Code:
 `repair/package_repair_relink_hand_over.rs` hands the relink over
(`hand_over_in_a_job` at `:198`) and the add runs the relink itself when no service took the record.
Control and assertion:
 `repair/package_repair_relink_tests.rs:563` `a_hand_over_with_no_service_leaves_its_record_queued`:
`assert_eq!(pending_names(pending.as_path()).len(), 1,
 "the record the add relinks for is gone before the add's own run");` with `:369` `a_hand_over_whose_record_was_taken_elsewhere_leaves_the_add_its_own_run`.
When they came:
 2026-11-10T18:40:38-05:00 `02b328d4d4`,
 and the record-kept names 2026-11-11T10:56:54-05:00 `017696be5e`,
 both before the issue,
so neither is evidence that the finding was mended after it was written.
Why they cover it:
 the hand-over answers whether a service took the record,
 the add relinks when none did,
 and the record stays queued until that run finished,
 so a killed add still has a record to recover from.
The branch `a2f64e8f36` adds a claim (`package_repair_relink_claim.rs`) and a tighter proof
(`binary_a_wake_nothing_read_tests.rs:149`,
`binary_a_worktrees_relink_runs_once_tests.rs:109`);
`main` covers the behaviour the finding names.

### F21. A landed commit's unconfirmed hand-over says what is known | KEPT

Code:
 `landing/service_messages_of_a_work_that_was_not_handed_over.rs`
 is the failure built for work a commit could not hand over,
and its doc states the reason the wake's own words cannot be shown:
"the words of the wake's own failure are false when they reach the person".
Control:
 `landing/service_messages_tests.rs:700` `only_the_unsure_failure_does_not_claim_nothing_changed` and `:738`
 `a_request_that_reached_the_service_is_not_described_as_one_that_never_can_land`.
When they came:
 2026-11-15T03:51:40-05:00 `78750dd149`,
 before the issue.
Why:
 every reason of that failure says what became of the work,
and the one unsure failure is the only one that does not claim nothing changed.

### F22. A commit waits behind housekeeping in its service | KEPT

Code:
 `landing/service_work_slow_lane.rs` gives housekeeping (`WorkKind::Maintenance`,
 `Trash`,
 `Review` and the rest of `SLOW_KINDS`,
`landing/service_work_kinds_and_a_wake.rs:74`) a lane of its own task,
while the round that answers a wake claims pushes alone (`PUSH_KINDS`,
`landing/service_round.rs:272`),
and `foundation/blocking_jobs_within_the_budget.rs:155` leaves one place of the blocking pool for a client
(`places_a_round_may_take`).
Control and assertion:
 `landing/service_work_slow_lane_tests.rs:629` `a_push_is_taken_while_the_service_is_inside_a_trash`:
`assert!(wait_until(&|| { return remote_tip(&staged) == staged.landed; }),
 "the push landed while the trash was still running");`.
When it came:
 2026-11-10T21:06:41-05:00 `b8dadd2e6c`
(`fix(git-policy-cli): the round that serves a person's push claims no slow step`)
with the pool reserve from 2026-11-10T22:33:46-05:00 `28e12ba7ae`,
before the issue.
Why:
 the named steps no longer run on the round that answers the person,
 and the places a client's own steps need are kept free of them.
What it does not do,
 and the records say so:
 one step is never interrupted once started,
so a single trash of a large `target/` still holds its own lane for as long as the removal takes
(`doc/troubleshooting/git-policy-cli-service-answers-a-commit-late-while-a-round-is-busy.md`,
"What to do about it",
"The trash itself is still unbounded").
That is a lengthened answer and not the finding,
 which is a commit waiting behind the work.

### F23. A commit waits behind a push in its service | KEPT

Code:
 same lane and round as F22,
with the round's own claims made by `PUSH_KINDS` alone
(`landing/service_round.rs:272` and `:293`),
so a push waits for no other kind and no other kind waits for a push.
Control:
 `landing/service_work_slow_lane_tests.rs:274`
 `the_round_that_serves_the_person_takes_the_push_and_leaves_the_slow_kinds` and `:398`
 `the_two_claim_lists_partition_the_kinds_the_service_runs`.
When they came:
 2026-11-10T21:06:41-05:00 `b8dadd2e6c`,
 before the issue.

### F24. A commit waits behind a package repair in its service | KEPT

Code:
 the relink and the prewarm are slow kinds
(`WorkKind::Prewarm` and `WorkKind::Relink`,
 `landing/service_work_kinds_and_a_wake.rs:76` and `:77`),
so they are claimed by the lane and never by the round,
and their storage steps ask through the slow places
(`run_a_slow_job_within_the_budget`,
 `foundation/blocking_jobs_within_the_budget.rs:390`).
Control:
 `landing/service_work_slow_lane_tests.rs:629` (as F22) and `:398`.
When it came:
 2026-11-10T21:06:41-05:00 `b8dadd2e6c`,
 before the issue.

### F25. The service's exit drains with no timeout | ROUND

Code:
 `landing/service_durable_the_background_sync_thread.rs:256` `pub fn drain() {` waits on `let _waited = answered.recv();` (`:259`) until the background task has made every sync handed to it,
and every way out of `service/service_server.rs` calls it:
`:332` (own worktree gone),
`:349` (idle),
`:355` (the receiver closed),
`:417` (retire).
Control:
 `NONE`.
The doc of `drain()` says it is a control's tool and that "the service does not wait for it on a commit's path",
which is true of a commit's path and not of the exit.
Reached without a person forcing anything:
 yes.
The service exits on its idle timer,
 on a retire,
 on a closed socket and on its worktree going,
and each of those waits for the sync queue.
What waits,
 and how long:
 the process that asked the service to retire waits `RETIREMENT_WAIT` = ten seconds
(`service/service_provision_host_and_manager.rs:75`)
and then the commit fails instead of starting an instance beside the retiring one,
while the service goes when its queue empties.
The same queue is measured in the repository's own record:
`doc/troubleshooting/git-policy-cli-service-answers-a-commit-late-while-a-round-is-busy.md` quotes a journal line `the background sync of 6 records of a landing took 62465 ms`,
and the same record notes the answer path's own writes competing with removals on one btrfs.
The routing round's closing comment cited that constant as the bound;
the constant bounds the client's patience,
 not the service's exit.
Real run met the exit's lateness:
 not measured;
what is measured is the queue that the exit waits on.
Cheapest change and its one control:
 give `drain()` a ceiling and answer the exit when it passes,
leaving the rest of the syncs to the operating system's write-back
(as the branch `bdcdbca2d6` does through `landing/service_durable.rs`),
and add one control in the shape of the branch's
`binary/binary_a_service_asked_to_retire_leaves_within_a_bound_tests.rs`
asserting that a service asked to retire with a full sync queue has left within the bound,
the way `landing/service_durable_tests.rs` already drives the queue.

### F26. A slow permit given back while its job still ran | SENTENCE

Code:
 `run_a_slow_job_within_the_budget` holds the slow place in its own frame
(`foundation/blocking_jobs_within_the_budget.rs:390`),
and its doc states the consequence:
"a job the pool queued and this frame stopped waiting for therefore runs with no place for slow work,
which is one slow job more than the lane offers and never more blocking work than the process allows".
Control:
 `NONE` for the extra job;
the process-wide place is held by the job itself
(`a_job_that_outlasted_its_ceiling` in the same file's doc,
 `:566`).
Reached:
 only a slow job whose read outlasts the caller's ceiling,
which is a storage stall;
the extra job still takes one of the process's places.
Nobody has met it and nothing is lost.
Sentence and where it belongs:
 in the same file's doc,
 one line:
 "a slow job whose own read outlasted its caller's ceiling runs on with no slow place,
 so the lane offers one job more than its places,
 bounded by the process's own places".

### F27. A package repair's clone removing a file it never made | NOT REACHED

What I read:
 `repair/package_repair_pnpm.rs` and the package repair's report carry no line I could tie to that state,
and the branch `d12acf3d2a` holds the fix inside 83 source files and 6,320 lines.
What would settle it:
 reading the branch's own control for it
(`git show d12acf3d2a -- <the repair files>`) and `main`'s package repair's write path side by side.

### F28. A look cut at 150 s while a trash is inside its 120 s bound | NOT REACHED

What I read:
 `main` has no 150-second look:
 a slow item's claim is held under `CLAIM_LEASE`
(`landing/service_work.rs`) and looked at again when that runs out
(`landing/service_work_slow_lane_tests.rs:945` and `:1024`),
and the trash's own length is unbounded by design
(`doc/troubleshooting/git-policy-cli-service-answers-a-commit-late-while-a-round-is-busy.md`).
What would settle it:
 reading the branch's look and its lease constants against `CLAIM_LEASE`.

### F29. A landing's background sync dropped when both slow places are busy | SENTENCE

Code:
 `landing/service_durable_the_background_sync_thread.rs` hands a batch to the background task,
 or answers it back when the task no longer takes it
(`hand`,
 quoted at `:270`),
and `start_background` says what happens then:
"each flush is left to the operating system's write-back".
So a sync can be dropped,
 and it is never retried.
Control:
 `NONE` for the drop;
`landing/service_durable_tests.rs` drives the queue and `drain()`.
Reached:
 a landing answered while no worker can start the background task,
or while its channel is gone;
the landed bytes then reach the disk by the kernel's write-back.
Nobody has met a loss from it and the repository's own record shows the syncs taking 62,465 ms rather than failing.
Sentence and where it belongs:
 in the doc of that background sync task,
 under its statement that the service does not wait for it,
one line:
 "a sync answered back because no task takes it is never retried,
 and the landing's bytes then reach the disk only by the operating system's write-back".
The branch `d12acf3d2a` carries a retry.

### F30. `taken` added to the protocol with no version change | not a finding against `main`

That is a defect the review found in the branch `d12acf3d2a`.
`main`'s protocol states its version
(`service/service_protocol.rs`,
`PROTOCOL_VERSION`,
announced in `Welcome`),
so there is nothing of it to weigh here;
`service_protocol_tests.rs:628` `retire_round_trips_and_crosses_protocol_versions`
is the control on `main` for what it does carry.

### F31. The lease moved to 240 s with comments citing 120 s | not a finding against `main`

That is a defect the review found in the branch.
`main`'s only lease is `CLAIM_LEASE` (`landing/service_work.rs`),
which I did not read to its value and comments inside this run's budget,
so nothing of it is claimed here.

### F32. A retiring service ends within a bound | ROUND

Same code,
 control,
 reach and remedy as F25:
 the bound the issue's section asks for does not exist on `main`,
because the exit waits on `drain()` with no deadline,
and the branch's controls
(`binary_a_service_asked_to_retire_leaves_within_a_bound_tests.rs`) are not on `main`.
The routing round's closing comment answered this section with `RETIREMENT_WAIT`;
that constant bounds the client that asked,
 not the service that was asked.

### F33. `drain()` still waits without end for controls | KEPT

Code:
 `landing/service_durable_the_background_sync_thread.rs:256`,
whose doc says "the service does not wait for it on a commit's path".
Control:
 `landing/service_durable_tests.rs:44`,
 `:366` and `:407` drain between assertions.
When it came:
 the drain predates the issue
(`landing/service_durable.rs` from 2026-11-03T22:17:43-05:00 `ac5414810a`,
the thread split to its own file 2026-11-26T21:16:43-05:00 `7477abdaa8`).
What the branch states about it is true of `main`;
it is the exit's use of it that F25 weighs.

### F34. An `fsync` in the kernel holds the exiting process past the bound | SENTENCE

Code:
 the exit's wait is `answered.recv()` (F25),
and the wall time of an `fsync` is the kernel's to give;
nothing in the wrapper can end it from the exiting process,
which is why `work_awaited_within_a_ceiling.rs` exists for the reads that can be left behind on a thread.
Control:
 `NONE`.
Nobody has measured an exit held by one,
 on `main`,
 in the records I read.
Sentence and where it belongs:
 beside `drain()`'s doc,
 one line:
 "a storage call the kernel has begun cannot be ended from the process that waits for it,
 so a service's exit can outlast any ceiling while the device holds one write".
This one is a limit rather than a defect,
 and the branch `bdcdbca2d6` records it as such.

### F35. A push cut off by a retire is taken up again after about 120 s | SENTENCE

Code:
 a push a service stopped or that failed is retried by the plan in
`push/push_retry.rs` and `push/push_retry_pauses.rs`,
which is why the take-up does not need a person;
the figure of 120 s is the issue's,
 not re-measured here.
Control for the delay:
 `push/push_retry_pauses.rs`'s own pause control,
not read to its assertion in this run's budget.
Nobody has met a loss from the delay:
 the plan survives a restart
(`push/push_retry_store.rs`) and the retry's words name the branch.
Sentence and where it belongs:
 in `push/push_retry_pauses.rs`'s doc,
 one line:
 "a push cut off by a retiring service is tried again after the pause its plan holds,
 which the person learns from the line the push prints".

### F36. `f350db8065` does the same thing twice | not a finding against `main`

That is a statement about two branches of the same hold:
 the tip changes `landing/service_durable.rs` and `service/wait_ceilings.rs` only,
and its commit subject is
`fix(git-policy-cli): a service that ends waits for its answers' syncs within a ceiling, not fo...`
(2026-11-16T10:38:10-05:00).
It is weighed as `main`'s gap under F25 and F32,
 not twice.

### F37. The sweep a stop owes is recorded in the Git directory | KEPT

Code:
 `push/stop_of_a_push_and_sweep_of_its_locks.rs` waits for the stopped tree no longer than the stop's own ceiling
(`let gone: bool = wait_until_gone(tree.as_slice(), STOP_CEILING).await;`,
 `:199`) and then sweeps,
on the blocking pool,
even when the tree did not end:
its own line says what is left to the stale-lock judgement.
 `lock/stopped_git_locks.rs` is that judgement,
and every later push and fetch asks it.
Control and assertion:
 `push/stop_of_a_push_and_sweep_of_its_locks_tests.rs:9`
 `the_sweep_waits_for_the_tree_no_longer_than_the_ceiling_of_a_stop`,
`:44` `the_sweep_gives_up_on_a_child_the_kernel_does_not_release`,
`:88` `a_child_left_behind_is_collected_by_a_later_round`.
When they came:
 2026-11-08T23:56:05-05:00 `1e8f358711` (`fix(git-policy-cli): bound the sweep of a stopped push's locks`),
before the issue.
Why:
 `main` records no debt;
 it judges each lock on its own proof,
and a lock a stop left is named and left to that judgement,
so the state "the sweep is owed and nothing does it" does not exist as a debt on `main`.
The branch `44647d7aa6` records the debt (`lock/owed_lock_sweeps.rs`);
`main`'s answer is the judgement,
 which the branch does not have.

### F38. A guard over the stop's path over 152 files | SENTENCE

Code:
 `main`'s source guards cover blocking code off the runtime
(`source_guard/blocking_code_off_the_runtime*.rs`) and records read without blocking
(`source_guard/records_read_without_blocking*.rs`),
and none follows a stop's writes.
Control:
 `NONE`.
Reached:
 nothing in a run;
a guard is a maintenance control,
 and its absence costs the next round that widens the stop's path.
Sentence and where it belongs:
 in `doc/planning/cli-git-no-unbounded-waits.md`,
 whose rule is that every wait has a bound,
one line under its inventory:
 "no source guard follows a stop's own writes,
 so a new unbounded wait on that path is found by a review rather than by a run".

### F39. A `setsid` child the stop cannot reach | SENTENCE

Code:
 `stop_push` signals the child it adopted and the descendants it read before signalling
(`descendants_of` at `push/stop_of_a_push_and_sweep_of_its_locks.rs:381`),
and a child that left the process group is out of both reads;
its own doc says so:
"one that left the process group the signal reached,
 is left to the stale-lock judgement every later push and fetch makes".
Control:
 `NONE` for a `setsid` child,
 which is the gap the branch states openly.
Reached:
 a program of the stopped step that calls `setsid`;
its locks are then judged stale by the next push rather than swept.
Nobody has met a loss from it.
Sentence and where it belongs:
 beside `stop_push`'s doc,
 one line:
 "a process the stopped step started with `setsid` is outside the tree this stop reads,
 so its locks wait for the stale-lock judgement rather than the sweep".
This is already stated in the file and needs a heading a reader can find;
`main` keeps the state the branch states.

### F40. The owed sweep is never read (on the branch) | not a finding against `main`

`main` has no owed-sweep record,
so there is nothing on `main` for that finding to hold;
it is the branch's own defect and is F37's branch-side cost.

### F41. The branch's guard misses four writes | not a finding against `main`

The branch's guard is not on `main`;
`main` has no such guard (F38).

### F42. A member the kernel will not release | SENTENCE

Code:
 `process/stop_waits_while_a_member_cannot_be_interrupted.rs:135`
 `escalation_waits` waits past the grace only while a member is uninterruptible and the ceiling has not passed,
and `STOP_CEILING` is `WORST_CASE_WITH_MARGIN` (`foundation/worst_delay_seen_on_this_host.rs:45`) = 3 × 6.031986 s = 18.095958 s,
which is the 18,095 ms ceiling the issue quotes.
Control and assertion:
 `push/stop_of_a_push_and_sweep_of_its_locks_tests.rs:44` `the_sweep_gives_up_on_a_child_the_kernel_does_not_release`.
When it came:
 2026-11-08T23:56:05-05:00 `1e8f358711`,
 before the issue.
What the issue measured:
 a stop at 23,120 ms against 17,928 ms under that ceiling,
on a build of 2026-11-16;
`main` now ends the stop at the ceiling for the child and the tree
(`timeout(ceiling, owned.wait())`,
 `wait_until_gone(..., STOP_CEILING)`),
leaving the unreleased child to a later round (`:88` `a_child_left_behind_is_collected_by_a_later_round`).
And the tree wait and the child wait can be added to the escalation and the grace,
so one stop's whole path can still come to about three ceilings.
Nobody in the records I read has measured `main` since 2026-11-16.
Sentence and where it belongs:
 beside `escalation_waits`'s doc,
 one line:
 "the stop's own path adds an escalation past the grace to a ceiling for the child and a ceiling for its tree,
 so one stop can answer after about three ceilings".

### F43. A held blocking pool holds a stop for 30 s | SENTENCE

Code:
 the stop's own waits are bounded by `STOP_CEILING` and the grace,
and the sweep is a blocking job that `stop_push` awaits when the tree had ended
(`settle_locks`,
 `push/stop_of_a_push_and_sweep_of_its_locks.rs:453`),
so a fully held blocking pool holds that await.
Control:
 `NONE` for a held pool in the stop's path.
The issue's 30,000 ms was measured on a build of 2026-11-16 and is not re-measured here.
Nothing is lost:
 the push was already reported at its deadline and the sweep is a lock judgement.
Sentence and where it belongs:
 beside `settle_locks`'s doc,
 one line:
 "the stop's sweep is one job of the blocking pool,
 so a pool that is wholly held makes a stop answer after that job's wait".

### F44. A zombie `main` never collects | KEPT

Code and control:
 a child the kernel has not released is kept and collected by a later round
(`keep_abandoned` in `stop_of_a_push_and_sweep_of_its_locks.rs`,
`reap_abandoned_children` at `:325`),
asserted by `stop_of_a_push_and_sweep_of_its_locks_tests.rs:88` `a_child_left_behind_is_collected_by_a_later_round`.
When it came:
 2026-11-08T23:56:05-05:00 `1e8f358711`,
 before the issue.
Why:
 the handle is kept rather than dropped,
so the process is collected once the kernel releases it,
which is what the review found missing on the build of 2026-11-16.

### F45. The helper gave the ceiling twice | KEPT

Code:
 `run_a_job_once_awaited_no_longer_than` (`foundation/blocking_jobs_within_the_budget.rs:617`)
bounds the wait for a place and then the wait for the job,
each by the ceiling,
and its doc states both and why they are told apart:
"no place within the ceiling proves the job never started and changed nothing,
while a job that outlasted its own ceiling may have done its work".
Control:
 `foundation/blocking_jobs_within_the_budget_tests.rs` and `foundation/the_place_of_one_blocking_job_tests.rs`.
When it came:
 the pool's claim and this doc are older than the issue,
and the doc gives the two waits and their reasons.
Why the finding does not hold as the issue words it:
 a caller can still wait two ceilings,
and that is now stated in the code with its reason,
while a job that outlives its ceiling leaves its place held rather than giving it back.
F42's sentence is where the added totals are named.

### F46. A server-name query after a push is stopped, 30 s | SENTENCE

Code:
 `push/push_server_naming.rs` is that query,
run after a push is stopped,
 and its own bound is not read to the line in this run.
Control:
 `NONE` that bounds it against the stop.
Nobody has met it as a loss:
 the push was reported at its deadline,
and what this state costs is the sighting the issue names (57.6 s).
Sentence and where it belongs:
 in `push/push_server_naming.rs`'s doc,
 one line:
 "the server a stopped push waited for is named by one query of its own after the stop,
 which can add its bound to the stop's measured time".

## Step 3: what each branch's own tests name, and whether `main` has the same behaviour

### `52701f4a5b`, a push of a branch that is not checked out

`git diff origin/main...52701f4a5b --stat -- package/git-policy/cli`:
 37 files,
 8,333 insertions.
Its controls,
 `src/native/binary/binary_push_of_a_branch_not_checked_out_tests.rs`
(`git show 52701f4a5b:<path>`),
 read whole:
 `a_typed_push_of_a_branch_that_is_not_checked_out_is_named_after_that_branch` (`:142`),
 `a_push_naming_the_branch_is_named_after_it` (`:210`),
 `a_push_with_head_detached_names_no_local_branch` (`:232`),
 `a_push_from_a_linked_worktree_names_the_branch_it_sends` (`:263`),
 `a_push_whose_two_sides_are_named_differently_names_both` (`:298`),
 `several_refspecs_keep_gits_own_report` (`:351`),
 `a_tag_push_keeps_gits_own_report` (`:387`),
 `a_branch_checked_out_in_another_clean_worktree_follows_its_merge` (`:411`),
 `a_branch_checked_out_elsewhere_follows_beside_work_the_merge_does_not_write` (`:458`),
 `a_branch_checked_out_elsewhere_is_left_when_its_work_is_in_the_merges_way` (`:501`),
 `a_conflicting_merge_publishes_nothing_and_moves_nothing` (`:555`),
 `a_checked_out_branch_at_the_pushed_tip_is_not_moved_over_another_branchs_merge` (`:600`),
 `a_pushed_branch_whose_worktree_folder_is_gone_follows_its_merge` (`:648`),
 `a_persons_removal_of_a_file_the_merge_added_stays_removed_in_every_place_it_is_made_in` (`:714`),
 `after_untracking_a_file_the_merge_added_every_command_runs_and_exits_as_real_git` (`:768`).
Every one of them asserts something about a branch that is not the worktree's `HEAD`,
which is the field F4 shows `main` takes from `HEAD`,
so `main` does not have the same behaviour by this reading.
The last two are the same family as F16 and F17,
where `main`'s merge isolation has the same intent by a different reading
and no control for the `git rm --cached` shape.

### `a2f64e8f36`, the wake of the relink

New controls:
 `binary/binary_a_wake_nothing_read_tests.rs:149`
 `a_wake_the_service_never_read_answers_with_the_add_relinking_the_worktree_itself`,
 `binary/binary_a_worktrees_relink_runs_once_tests.rs:109`
 `a_service_started_during_the_adds_own_relink_relinks_the_worktree_once`,
 `repair/package_repair_relink_claim_tests.rs`.
`main` has the same behaviour at the level the finding names,
with a record kept queued until the add's own run ends
(`package_repair_relink_tests.rs:563`,
 `:369`),
and the two additions the branch makes are a claim and a once-only proof,
not a behaviour `main` lacks.
The second half of the section,
the unconfirmed hand-over's words,
is `main`'s `landing/service_messages_of_a_work_that_was_not_handed_over.rs` (F21).

### `d12acf3d2a`, the landing that never waits

It is 77 commits ahead and changes the landing's queue,
its leases and its look.
Its own controls are the ones the comment lists;
`main` covers the three kinds the section names with the slow lane,
the round that claims pushes,
and the pool's reserved place (F22 to F24),
and does not cover the exit's drain (F25).
F27,
F28 and F31 were not reached.

### `bdcdbca2d6`, the retiring service

New controls:
 `binary/binary_a_service_asked_to_retire_leaves_within_a_bound_tests.rs`,
 `binary/binary_a_commit_lands_while_every_kind_of_work_is_held_tests.rs`,
 `binary/binary_a_trash_left_by_its_ceiling_comes_back_after_its_lease_tests.rs`.
`main` does not have the bound (F25,
 F32),
and has the same intent for the other two states
(the lane and the round for the first,
the claim's lease for the third,
`service_work_slow_lane_tests.rs:945`).

### `44647d7aa6`, the stopped push

New files:
 `lock/owed_lock_sweeps.rs` and `lock/owed_lock_sweeps_tests.rs`.
`main` has the bounded stop and the stale-lock judgement instead (F37),
and the same states are stated in the same words in `main`'s own stop file.

### The other tips in the comment

- `a38c6dbcc7`:
  its added files are the same family as `52701f4a5b`'s
  (`auto_push_branch_move_record.rs`,
  `auto_push_branch_move_repairs.rs`,
  `auto_push_reconcile_*` of the checkout and the record),
  so F1 to F11 and F15 to F17 weigh it.
- `ad03d5c8cf`:
  F18,
  not reached.
- `b5353bf258`:
  F19,
  and its control is `gate_records_read_off_the_runtime_tests.rs:343`.
- `de9bb8c909`,
  `2d3d754c7d`,
  `5ca7b7cc9c`:
  the landing line's earlier passes,
  whose states are `main`'s slow lane and round (F22 to F24);
  their own controls were not read.
- `bba41f27d6`:
  not weighed as a finding of the issue's five sections,
  and met on the way:
  `main`'s repository-location read calls `std::fs::canonicalize` on the round's own thread
  (`repo_read/repo_read_layout.rs:306`,
  reached from `commit/capture_invocation.rs:191` `read_layout_in`),
  so that read has no ceiling on `main` while the branch bounds it
  (`repo_read/repo_read_layout_within.rs`).
- `874425487f`:
  `main` has the behaviour it mends:
  the service's log lines are handed to a queue of bounded length and a line that finds no room is dropped and counted,
  not written on the caller's thread
  (`service/service_log_lines_off_the_calling_thread.rs`,
  `foundation/lines_written_by_a_thread.rs`),
  with the control `service/service_log_lines_off_the_calling_thread_tests.rs:106` `a_stream_nobody_drains_holds_no_caller` asserting
`"a stream nobody drains makes the queue drop lines rather than hold the caller: {queued} queued, {dropped} dropped"`,
  which came 2026-11-12T15:44:55-05:00 `404378277c`,
  before the issue.

## Step 5: what each branch alone holds

- `52701f4a5b` (and `a38c6dbcc7` behind it):
  F4 `ROUND`,
  and the fifteen controls that keep a branch not checked out following its own merge;
  every record-related finding it mends (F1 to F3,
  F5,
  F8,
  F10,
  F14 to F17) is `KEPT` on `main` by the merge isolation.
- `a2f64e8f36`:
  nothing the finding names,
  by my reading;
  it holds a claim on the relink record and a once-only proof,
  which `main` does not have,
  and those are additions rather than the finding.
- `d12acf3d2a`:
  F25 and F32 (the exit's bound),
  and the not-reached F27,
  F28 and F31.
- `bdcdbca2d6`:
  F25 and F32,
  by `landing/service_durable.rs` and the three binary controls.
- `f350db8065`:
  the same as `bdcdbca2d6`'s drain change and nothing else (F36).
- `44647d7aa6`:
  F37's debt record,
  which is stronger than `main`'s judgement,
  and F38's guard.
- `ad03d5c8cf`:
  F18,
  not reached.
- `b5353bf258`:
  F19's ceiling on the gate records.
- `bba41f27d6`:
  the bound on the repository-location read,
  met on the way.

## Step 6: my reading of the issue

What a closing would have to show:
 for each of the five sections,
 a path on `main` that does the thing the finding asks,
 a control that asserts it,
 and,
 where the control predates 2026-11-24,
 a reason from the code that the state cannot arise.
For three of the five sections that is shown:
 the relink's wake (F20,
 F21),
 the landing's three waits (F22 to F24),
 and the stopped push's sweep (F37,
 with F42 to F45 for what may still be long).
For the push of a branch that is not checked out,
`main` does not do what the issue asks:
 a typed push of an unchecked-out branch is worded into the checked-out branch
and leaves the pushed branch behind (F4),
which is the state the issue quotes in its own words,
and it is on `main` today with no control.
For the retiring service,
`main`'s exit waits on its sync queue with no deadline (F25,
 F32),
and the constant the routing comment cited bounds the client,
 not the service.
So closing the issue as it stands would be wrong on two of its five sections,
and the routing round's own closing comment already named what it did not cover.

## Seen on the way

- `main`'s explicit-push reconcile words a merge into the checked-out branch and then reports
  `update main with git merge --ff-only -- origin/topic`,
  which is advice for a branch that has nothing to do with the push (F4).
- `main`'s repository-location read calls `std::fs::canonicalize` with no ceiling on the round's own thread,
  which is what `bba41f27d6` mends and no control on `main` covers.
