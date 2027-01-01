Unapproved and non-final;
written by a Pi run on 2026-12-15,
and nobody has checked it.

# Removal branches of November read against main, 2026-12-15

Tried since with the installed 0.6.1-alpha.107,
on 2026-12-15:

- Piece 13 and 14 is not so:
  on a btrfs disk a removal kept a person's nested subvolume and named it,
  also one that bore the name the wrapper gives to what it deletes.
- Piece 12 is not so in the state tried:
  a typed push of a branch that is not checked out moved no branch and published no merge (issue 6426 holds the trial).
- Piece 8 meets no release:
  all 170 releases wrote a holder's identity in one spelling.
- Piece 18 is so,
  and stated as a known limit in the package's README (issue 6982).
- Pieces 2,
  5,
  15 and 17 were not tried:
  they are rare,
  and wait until somebody meets them.

This page reads the eighteen unmerged branches whose names begin `fix/git-policy-cli-`
and whose tips were written in November 2026,
against `main` at `f76d2fa0fb`
(2026-12-15T20:26:00-05:00).
The branch list and tips are the ones a Pi run collected on 2026-12-15;
every branch was checked with `git merge-base --is-ancestor` and none is merged into `main`.
`main` moved while the reading ran,
from `5e28a4b2da` to `f76d2fa0fb`;
the source reads were made from the worktree at `368f225b48`,
and later commits were read with `git show main:<path>` or `git show <commit>`.
No program was built,
no test ran,
no container and no service manager was started,
no `pnpm install` ran,
and no network or GitHub write was made.
`gh issue view` and `gh issue list --search` were read-only.
The two earlier surveys cited here are read as evidence of what `main` did on 2026-12-02;
each was checked against `main` where a later commit could have changed its answer.

Each chain is taken together under its last round.
The four questions for each piece are:
what `main` does today;
if `main` does not,
what a person loses and whether a real run met it;
the decision for or against,
quoted from `doc/decision`,
package docs or `doc/handover`;
and the open issue found by `gh issue list --search`.
Where an issue search found nothing,
the searched words are written beside "not found".

## Count by kind

- On `main` in another form (6 pieces):
  1 and 4,
  3,
  7,
  6 and 9,
  10,
  and 11.
- Decided against or overtaken (1 piece):
  16's mechanism is overtaken by `main`'s December snapshot-origin change.
  In 9,
  the alias half is decided against by the owner's answer "Forward them unguarded";
  the rest of 9 is on `main` in another form.
  No piece is wholly decided against.
- Missing,
  and a real run met it or work can be lost (8 pieces):
  2,
  5,
  8,
  12,
  13 and 14,
  15,
  17,
  and 18.
- Missing and neither (no whole piece):
  one sub-piece is missing and neither:
  the kept-worktree retry in 7,
  open as issue 6387,
  which loses space and no file.

## Pieces on main in another form

### Piece 1 and 4: removal while dependencies are being linked

Branches and tips:
`fix/git-policy-cli-worktree-removal-finishes-while-its-dependencies-are-being-linked` at `fbaf3fe41a`,
and its descendent `fix/git-policy-cli-removal-while-linking-brought-onto-main-with-controls-that-can-fail`
at `1f7730d50d`,
the last round of the chain.

What the branch states:
a removal of a worktree just added handed the folder to Git,
whose walk raced the ignored-state copy
and the relink writer,
and `git worktree remove --force` could report success while the folder stayed holding `node_modules/.pnpm-store/v11`;
the branch proves by content the fact Git's stat walked racy,
ends the relink's process group,
reads a second force word and finishes a folder in the service's own removal.

What `main` does today:
`main` looks at the folder a removal left behind and records or removes it by proof.
The two files are `worktree_removal_leftover_folder_comparison.rs`
(`look_at_leftover_folder`) and `worktree_removal_second_look.rs`,
and the removal code was changed by `97ac6ffb6e`,
`6d1dd1df9d` and the December removal rounds.
Issue 6298,
which records the leftover folder,
is closed as completed on 2026-12-04.
`main` proves a fresh worktree by content only around a foreign volume
(`check_clean_for_a_removal_by_content`,
added by `c2914226ef`),
and otherwise hands the removal to Git;
`worktree_remove_the_conditions_before_the_destroy.rs` has no second-force read,
and `SPEC.md` states a second force stays Git's own decision.
The relink runs under `worktree_copy_relink_job_worktree_proof.rs`:
`HeldWorktree::open` returns the record's worktree as gone when `root` is absent,
so the relink settles skipped instead of failing on a removed directory.
The owner's answer of 2026-11-16,
"Relink in the add (Recommended)",
is recorded at `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:16-27`.

What a person loses and whether a real run met it:
issue 6298 records two real runs of a throwaway clone in which
`git worktree remove --force` through the wrapper returned success,
the folder stayed with `node_modules/.pnpm-store/v11`,
and the next `git worktree add` at that path failed with `fatal: '<path>' already exists`.
The owner's 2026-11-11 report is cited in the branch's own SPEC.
Both states are addressed on `main` in another form.
Not carried from the branch:
the content proof for every fresh worktree,
the second force read,
the process-group end of a running relink,
and the branch's prune finish.
None of those loses a file on `main` today,
because the freed name is looked at and reported.

Decision:
`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:396` answers removal and ignored files "Delete ignored,
spare busy (Recommended)",
and `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:22` answers
"Relink in the add (Recommended)".

Issue:
6298 is closed completed.
`gh issue list --state all --search '"worktree remove" relink'` found 6298 only.
6373 and 6428 are open and held for other removal states.

Kind:
on `main` in another form.

### Piece 3: a held commit is kept again before a landed worktree is destroyed

Branch and tip:
`fix/git-policy-cli-held-commit-is-kept-again-before-a-landed-worktree-is-destroyed-in-process` at `c79d17060e`.

What `main` does today:
`main` keeps every held commit before the worktree goes.
`worktree_removal_held_commits.rs` has `keep_held_commits`,
called at `worktree_landed_removal.rs:234` and `worktree_remove_hand_over_service_removal.rs:249`;
the kept reference is `refs/cli-git/kept/<batch>`.
A worktree standing at the record's path that is not the one the record was written for is kept and
named through `worktree_remove_hand_over_kept_worktree_notice.rs`,
whose `keep_the_worktree` calls `record_kept_worktree`.
The branch's three statements are the survey's six `KEPT` rows for issue 6373,
which name `keep_held_commits` and the kept-worktree notice.

What a person loses and whether a real run met it:
the loss is a commit that no reference holds,
taken with the worktree by the subvolume destroy.
The branch cites reviews of the landed removal and of the landed sweep;
the survey at
`doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/survey-of-issue-6373-what-main-keeps-of-each-state-the-unmerged-branches-guard.txt`
finds all six states kept on `main` with named controls,
among them `a_landed_worktree_holding_a_commit_keeps_it_on_a_side_reference`.
The owner's rule is in `doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:66`,
heading "How far the protection of a worktree being removed reaches":
a commit no reference holds and a hidden edit are what the guard protects.

Issue:
no dedicated open issue was found.
`gh issue list --state all --search '"held commit"'` found 6373 open (held),
6345 open (a control's hand-over wait),
and 6385 open (test-only branches);
the state itself is addressed on `main`.

Kind:
on `main` in another form.

### Piece 7: removal refuses a worktree a process works in and logs each ignored file

Branch and tip:
`fix/git-policy-cli-removal-refuses-a-worktree-a-process-works-in-and-logs-each-ignored-file-it-deletes`
at `5db8e64c00`.

What `main` does today:
the typed removal now asks the process question too.
`worktree_remove_when_every_condition_holds.rs` names the condition that a process is not working in the worktree,
and `worktree_remove_the_conditions_before_the_destroy.rs` carries the proof
and the deletion record.
`worktree_removal_deletions.rs` has `record_the_entries_a_removal_takes`,
called from `worktree_remove_when_every_condition_holds.rs:472` and `worktree_remove_hand_over_managed_clone.rs:103`.
The survey of issue 6428 on 2026-12-02 had findings 1 to 4 as `ROUND`
(typed route reads no process table,
log not joined);
`main` changed after that survey and now has both.
`main` still compares the ignored files of a landed worktree with the worktree the sweep names
and keeps it when they differ (`SPEC.md:4142`,
`4250`),
where the branch's commit `191d95c784` drops that proof and logs each deleted entry instead.

What a person loses and whether a real run met it:
the state was the owner's "Delete ignored,
spare busy" and the typed route's missing process guard;
the survey of issue 6428 calls the issue not closed by what `main` did then,
and `main` has since taken the guards.
One sub-piece is missing:
a landed worktree a sweep kept is examined again by the next sweep,
the branch's commit `5af676a901`.
`main` records the kept worktree once and does not retry it.
This loses no file,
only space,
and no real run was recorded for it.

Decision:
`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:396`:
"Delete ignored,
spare busy (Recommended)".
`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:324-325`:
"Record it,
retry later (Recommended)".

Issue:
6387 is open:
"Retry a finished worktree the automatic removal kept at every later sweep",
and it states there is no branch for it,
which this branch's commit `5af676a901` partly answers.
6428 is open and held;
its body names `5db8e64c00` and its survey table has the per-finding verdicts.
`gh issue list --state all --search '"kept worktree" retry'` found 6387 only;
`gh issue list --state all --search '"worktree" "read-only directory"'` found 6427 closed
and 6703 closed.

Kind:
on `main` in another form.
Sub-piece:
the kept-worktree retry is missing and neither;
the smallest safe part is commit `5af676a901`'s kept-worktree record and retry pass.

### Piece 6 and 9: landed removal never destroys a nested repository, a detached worktree, a late commit or a hidden edit

Branches and tips:
`fix/git-policy-cli-landed-removal-never-destroys-a-nested-repository-a-detached-worktree-a-late-commit-or-a-hidden-edit`
at `915ef30e09`,
and its descendent
`fix/git-policy-cli-landed-removal-passes-every-control-main-passes-shell-aliases-forwarded-unread-and-three-removal-names-settled`
at `00ba90b007`,
the last round of the chain.

What `main` does today:
the six losses of step 1 of the survey of issue 6373 are `KEPT` on `main`.
The guards arrived by `5870201f63` (detached HEAD,
per-worktree references,
logs and operation records),
`2aff7c2aa2` (a commit or hidden edit made while the proof runs),
`8e5cb5a140` (an edit hidden by `assume-unchanged` or `skip-worktree`),
`97ac6ffb6e` (names each ignored entry before it goes) and `6d1dd1df9d`
(names a nested repository's path and branch tips).
The files are `worktree_removal_keeps_git_work.rs`,
`worktree_removal_git_work_it_would_destroy.rs`,
`worktree_removal_hidden_edits.rs` and `worktree_removal_deletions.rs`.
The three removal names are settled in `worktree_remove_plan.rs`;
current `main` also carries `29fd085ce4`,
which makes `--no-force` take the same questions as a plain removal.
The alias half is decided against:
`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:426-435` answers
"Forward them unguarded" for shell aliases,
narrowed on 2026-12-02 by "Keep judging plain !git (Recommended)" at `:474`;
`SPEC.md:6081-6082` states that plain `!git <words>` forms are read and judged.
The branch's reading of the aliases it cannot read is not on `main`.

What a person loses and whether a real run met it:
issue 6373 describes three losses reproduced by reviews:
a held commit taken with a destroyed worktree,
an ignored file written into a handed-over worktree,
and a stale removal record removing a worktree added again at the same path.
The survey of issue 6373 finds all three `KEPT` on `main`,
with controls.
The survey's other `ROUND` states are the branch's own added guards;
`main` has since taken the named commits for detached HEAD,
hidden edits,
late proof and the deletion naming.
No file loss remains on `main` from the six states the survey checked.

Decision:
`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:66` and its heading
"How far the protection of a worktree being removed reaches";
`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:426-435` and `:474`
for the alias decision.

Issue:
6373 is open and held.
6428 is open and held.
`gh issue list --state all --search '"shell alias" removal'` found 6373 open,
6621 closed,
6624 closed and 6429 closed;
no other open issue names the alias state.

Kind:
on `main` in another form;
the alias half is decided against and not carried.

### Piece 10: a landed worktree made as a snapshot is judged by when it was made

Branch and tip:
`fix/git-policy-cli-landed-worktree-made-as-a-snapshot-is-not-kept-because-of-a-process-older-than-it` at `cd1becbe05`.

What `main` does today:
`main` takes the made time from the record Git writes when it adds the worktree:
`worktree_age(admin)` in `worktree_removal_second_look.rs:328` reads the registration's birth time,
and `made_time_known` in `worktree_process_inside.rs:464` carries whether that reading existed.
This arrived by `52190dde21` on 2026-12-02,
which closes issue 6441.
`main` keeps the worktree when no birth time is recorded.
The branch read the earlier of two records,
the registration and the worktree's own `.git` file;
`main` reads the registration alone.

What a person loses and whether a real run met it:
the branch's commit `567375cba6` records that on 2026-11-16,
157 of the 172 worktree folders carried the repository subvolume's birth time to the nanosecond,
and that the merge at 2026-11-13T23:03:53-05:00 left `pi-integration-pass-27-for-alpha-25` in place
with a reason that was not true.
`main`'s `52190dde21` cites the same run and the closed issue 6441.
The branch's `.git` fallback would matter only if a registration were recreated later than the
add while a hidden process began between the two times;
the branch measured Git rewriting both records in place under `git worktree move` and `git worktree repair`,
and no run met that residual state.

Decision:
the accepted gap is stated in `doc/planning/git-policy-cli-cleans-up-after-its-own-worktrees.md`:
a hidden process older than the worktree is taken to hold nothing there.
No decision opposes the made-time rule.

Issue:
6441 is closed completed on 2026-12-02.
`gh issue list --state all --search '"process table" removal'` found 6387,
6381,
6321 closed,
6819 closed,
6424 closed and 6836 closed;
none is this branch's state after 6441.
Not found:
a dedicated open issue for the `.git` earlier-record fallback;
searched `"snapshot origin"`,
`"snapshot parent"` and `"process table" removal`.

Kind:
on `main` in another form.

### Piece 11: the merge that lands a branch keeps the held commit in the gate container

Branch and tip:
`fix/git-policy-cli-merge-that-lands-a-branch-keeps-the-held-commit-of-the-worktree-it-removes-in-the-gate-container`
at `0c12bcb31c`.
This branch changes tests only.

What `main` does today:
the production behaviour is on `main` through `keep_held_commits`
in `worktree_landed_removal.rs` and `worktree_remove_hand_over_service_removal.rs`.
The existing control,
`a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`,
is at `binary_worktree_removal_held_commit_tests.rs:1789` on `main`;
issue 6345's December rounds added `the_handed_over_removal_finishes`,
which makes the control wait for the hand-over instead of reading the filesystem at the instant the merge returned.
The branch's two extra controls,
`a_merge_whose_service_does_not_answer_keeps_the_commit_and_the_removal_runs_afterwards`
and `a_merge_whose_service_ends_before_the_removal_keeps_the_commit_and_the_next_command_removes_it`,
are not on `main` by name.

What a person loses and whether a real run met it:
the branch's commit records the release gate on `0f07c4f0ee` failing the control with the worktree
still there after the hand-over,
and measured 4 failures in 40 runs of the gate image.
The production code keeps the commit before the hand-over,
so no commit was lost in that failure.
Issue 6345 records the wait failure and the reworked control.

Decision:
no new decision;
the owner's 2026-11-12 rule at `doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:66` protects the held commit.

Issue:
6345 is open and was reopened for the hand-over wait.
`gh issue list --state all --search '"held commit"'` found 6345,
6373 open,
6385 open,
6387 open,
6332 closed and 6428 open.

Kind:
on `main` in another form.

### Piece 16: the snapshot-origin control that failed only inside the suite

Branch and tip:
`fix/git-policy-cli-snapshot-origin-control-that-fails-only-inside-the-suite` at `69154a083f`.

What `main` does today:
`main` replaced the transaction proof the branch corrects.
Commits `ea34d0a8f0` and `18b3e87989` on 2026-12-12 record
`afterJournalChange=<the last transaction excluded by the journal write>`
and compare snapshot and journal transactions on one Btrfs filesystem.
`worktree_copy_stage_snapshot_origin.rs` reads the journal's change transaction through
`subvolume_info_and_change` in `btrfs_folder_copy_calls.rs:534`,
takes `max(journal.generation, change - 1)` and requires the source's Btrfs filesystem UUID to equal the journal's.
A legacy `after=` record proves nothing and keeps its folder.
The branch instead wrote a timestamp into the journal directory and called `syncfs` before reading
the generation (`journal_subvolume_after_ending_the_running_transaction`),
and added a control for a snapshot made before the record in a running transaction.
Neither that function nor its controls are on `main` by name.

What a person loses and whether a real run met it:
the branch measured on 2026-11-16 with numbers 353363 to 353366 that the generation read in a running
transaction could stand below another writer's snapshot transaction,
and its control failed before the fix on every run.
`main`'s `afterJournalChange` bounds a snapshot already present before the journal write by the
write's change transaction,
so the state is answered on `main` in another form.
No file loss was recorded from the branch state;
the danger was accepting a person's earlier snapshot as the wrapper's own stage.
The owner's stated limit for the snapshot proof is at
`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:75-97` and `:221-225`:
the mechanism stands as built with no wait on the add,
and a snapshot a person made in the same instant as the record,
or with the clock set back,
is a stated limit.
The prior page `package/git-policy/cli/doc/whether-the-work-on-a-persons-snapshot-branch-reached-main.md`
finds that limit is not written on the package's `README.md` or in `main`'s `SPEC.md`.

Decision:
`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:86`
says "the snapshot branch's mechanism stands as built".

Issue:
`gh issue list --state all --search '"snapshot origin"'` found 6341 closed,
6296 closed and 6438 closed.
`gh issue list --state all --search '"snapshot origin suite"'` found 6296 closed,
6438 closed and unrelated issues 1427,
1791 and 6277.
`gh issue list --state all --search '"snapshot" "person"'` found 6296 closed,
6358 open and unrelated closed issues.
Not found:
a dedicated open issue for the old transaction race;
searched `"snapshot origin"`,
`"snapshot" "person"`,
`"snapshot parent"` and `"worktree add" allowance`.

Kind:
decided against or overtaken;
`main`'s December change overtakes the branch's proof and control.

## Pieces missing, met by a real run or losing work

### Piece 2: an add says when its copy is short and settles below a read-only directory

Branch and tip:
`fix/git-policy-cli-add-says-when-its-copy-is-short-and-settles-below-a-read-only-directory` at `965f3bdb2f`.

What `main` does today:
`main` does not have the branch's four changes.
`worktree_copy_settling.rs` applies the source's modes before comparing and has no widening module;
the branch's `worktree_copy_settling_stage_writing.rs` and `worktree_copy_notices.rs` are absent from `main`.
`main`'s `worktree_copy_settling.rs:225-226` calls `apply_entry_modes` before the comparison,
and `worktree_copy_journal_removal.rs:106` has `remove_stage` without the widening for a failed stage.
`main` does have `worktree_copy_source_still_being_filled.rs` and calls it in
`worktree_copy_owed_copy_making_it.rs:230` and `worktree_copy_synchronize_after_git.rs:210`,
but the snapshot rung does not call it:
`worktree_ladder_finish_snapshot.rs:317` `finish_snapshot` reaches `take_snapshot` without the check.
An entry the source gained during the copy is dropped in silence on `main`;
the branch's `appeared_notice` and `StagedSnapshot` carry it to one stderr line.

What a person loses and whether a real run met it:
the branch's first commit `fbb86d62ce` records two defects of the 0.6.1-alpha.12 release audit,
red at that commit.
The second,
in commit `d5b2079e39`,
records the audit's finding F1:
a snapshot of a source whose own ignored-state copy was still running was published as the whole ignored state,
measured at 0 of 2000 ignored files,
exit 0 and empty standard error.
The first records that a changed entry below a `0500` directory failed the settling with
`stage/cache/a.txt cannot be removed from the private stage (Permission denied (os error 13))`,
and the same add through the built wrapper exited 2 where real Git exited 0.
A failed copy's stage held the source's modes,
so `std::fs::remove_dir_all` was refused with the
same error and left the stage and its claim behind for a person to remove by hand.
The snapshot state loses no original file from the source worktree,
but the new worktree silently lacks the ignored state a person expects,
and a real release audit run met it.

Decision:
no decision was found against these fixes.
The owner's answer of 2026-11-16 at `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:75-97`
accepts only the snapshot proof's two rare losses and no wait on the add;
it does not accept publishing a half-filled source as whole.

Issue:
6339 is open:
"a pnpm install run right after git worktree add makes the ignored-state copy fail,
and every command in the repository then prints the failure until that worktree is removed".
It is adjacent but not this branch's state.
`gh issue list --state all --search '"worktree copy" read-only'` found 6339,
6648 open and unrelated issues;
`gh issue list --state all --search 'copy short'` found unrelated issues.
Not found:
a dedicated open issue for the snapshot-of-a-being-filled-source state or the read-only settling;
searched `"snapshot being filled"`,
`"worktree copy" read-only`,
`"worktree" "read-only directory"`,
`"copy short"` and `"worktree add" allowance`.

Smallest safe part:
for the snapshot state,
call the existing `source_is_still_being_filled` in `finish_snapshot` before `take_snapshot`,
declining with the slow-route sentence and letting Git's checkout complete the worktree;
this is the branch's `worktree_ladder_finish.rs` lines 415 to 427 at its tip.
For the read-only settling state,
the widening in `worktree_copy_settling_stage_writing.rs` and `remove_stage`'s widening,
plus naming the gained entries,
are separate pieces.

Kind:
missing,
and a real run met it.

### Piece 5: an add never skips the cargo repair because of a marker it carried

Branch and tip:
`fix/git-policy-cli-add-never-skips-the-cargo-repair-because-of-a-marker-it-carried` at `85a9f8523f`.

What `main` does today:
`main` lacks the branch's marker claim and workspace mirror.
`package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_prewarm_job_names.rs`
has one plain `MARKER_TEXT` (line 256) and `marker_claims` (line 285) that compares that text,
and `names_for` (line 334) removes names that marker claims without a per-filling claim.
The branch's `package_repair_prewarm_claim.rs`,
`package_repair_workspace_mirror.rs`,
JSON marker carrying repair,
build directory and add,
and flock lease are not on `main`;
neither are commits `8244aa2129`,
`e0064f633d`,
`85a9f8523f`,
`d6b9270723` and `992a440690`.
`main` still reads the repository's `info/exclude` with `std::fs::read` in `worktree_trash_exclude_line.rs:83`,
which blocks on a named pipe;
the branch's non-blocking exclude read arrived in `9d71142636` and is not on `main`.
The launcher record read that issue 6433 measured is fixed on `main` by
`read_text_at_most` and `read_at_most` with `O_NONBLOCK` and `O_NOFOLLOW` in
`package_repair_toolchain_object_identity.rs`,
so that part of the branch's unbounded-read state is on `main`.

What a person loses and whether a real run met it:
commit `992a440690` records finding 2 of the review at `a9423c5c88`:
two fillings of one build directory ran at once,
the second's `names_for` read the first's marker,
concluded the names were a killed filling's leftovers,
removed the live staging,
and an uncleaned copy was published by the first.
The branch also changed the repair to resolve and clean in a mirror so it never writes the person's
`Cargo.lock` (commit `d6b9270723`).
`main` keeps the lock bytes through `package_repair_cargo_lock_keeping_the_bytes.rs`,
so the reproduced loss is the live staging removal and the uncleaned published copy;
a carried marker beside a destination can still skip a repair on `main`.
The review reproduced the state through the library and the branch's wrapper,
and the branch commit `a9423c5c88` cites the run's reproductions.
Issue 6433 records a separate real run on this branch:
a launcher record read was held for 600 seconds and the add waited 90,008 ms on 2026-11-13.

Decision:
no decision was found against the marker claim,
the mirror or the non-blocking exclude read.
The owner's 2026-11-18 hold at issue 6427 says:
"We shouldn't use worktrees heavily before we implement the zfs parts for the git wrapper."

Issue:
6433 is closed completed on 2026-11-25 after `main`'s non-blocking launcher read.
6427 is closed completed on 2026-12-03 and names a prewarm branch of `4ebfded328`,
third run,
which is not this branch's tip `85a9f8523f`;
its four review findings are not on `main`.
`gh issue list --state all --search '"cargo repair" marker'` found 6427 closed and 6433 closed.
`gh issue list --state all --search '"prewarm claim"'` found nothing.
Not found:
an open issue for the carried-marker skip,
the workspace mirror or the live-staging removal;
searched `"cargo repair" marker`,
`"prewarm claim"`,
`"copy short"`,
`"worktree copy" read-only` and `"worktree add" allowance`.

Smallest safe part:
the claim that keeps a live filling's names from being removed,
in the branch's `package_repair_prewarm_claim.rs` and `package_repair_prewarm_job_names.rs` (commit `992a440690`),
and the workspace mirror in `package_repair_workspace_mirror.rs` (commit `d6b9270723`);
the non-blocking exclude read (`9d71142636`) closes the named-pipe wait on the add's path.

Kind:
missing,
and a real run met it.

### Piece 8: a copy owner and transaction owner spelled another way are never taken for gone

Branch and tip:
`fix/git-policy-cli-copy-owner-and-transaction-owner-spelled-another-way-are-never-taken-for-gone` at `eaacf58e50`.

What `main` does today:
`main` compares a recorded birth identity as text.
`what_a_reader_makes_of_a_holders_identity.rs:180` returns `HolderState::Running` only when `now == parts.birth`;
`telling_one_process_from_a_reused_number.rs:209` states
`isBirthIdentity('linux:08423337') // false, the same tick written with a leading zero`;
`worktree_copy_owner.rs:258` returns `Ok(current == self.birth_identity)` and
`token_owner_is_dead` treats a token it cannot parse as dead.
`main` has no `birth_identity_value`,
`pid_namespace_value`,
`RefusedUnreadableBirth` or `unreadable_owner_standing`.
The branch's commits `630f255749`,
`3a7b9c83da`,
`961521471e`,
`f32245dbc2` and `a70b326474` change those readers so a spelling another release wrote,
or one no reader can parse,
is never proof of a dead owner,
and a record that cannot be told is kept and named.

What a person loses and whether a real run met it:
the branch's commit `630f255749` names what a live owner holds and would lose if its record is read as dead:
the lock mark of a live holder is removed,
`CopyOwner::alive_by` removes a journal,
a stage claim,
an owed copy and the private index prediction,
`classify_transaction_owner` answers dead and recovery deletes a live merge's record,
the references that keep its commit and its kept copies,
and `owner_may_be_running` and `attempt_may_be_running` drop a removal record and discard a
snapshot of a removal that runs.
A merge commit that no other reference holds can then be pruned,
and a live copy's stage can be removed,
so work can be lost.
No real run of an older release's other spelling is recorded;
issue 6427 records that reviews on builds of `main` reproduced a live held-push holder,
claim owner or marker holder written in another spelling taken for gone.
The branch's commit `3a7b9c83da` records the review reproducing three things on the branch,
including a record whose holder cannot be told making several commands exit 2 past two minutes
where `main` exited 0.

Decision:
`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:43`:
"A record that cannot be judged stops a command only where going on is unsafe",
answered "Per command".
The branch's rule keeps the record and names it where no switch hides it;
no decision was found against it.

Issue:
6427 is closed completed on 2026-12-03;
its section "Copy owner and transaction owner spelled another way (`eaacf58e50`)" describes the review.
`gh issue list --state all --search '"copy owner"'` found 6427 closed and an unrelated closed issue.
`gh issue list --state all --search '"transaction owner spelling"'` found 6427 closed and unrelated closed issues.
`gh issue list --state all --search '"copy owner spelling"'` found unrelated issues only.
Not found:
an open dedicated issue;
searched `"copy owner"`,
`"copy owner spelling"`,
`"transaction owner spelling"`,
`"held commit"` and `"copy short"`.

Smallest safe part:
commit `630f255749` alone:
treat any birth identity this reader cannot compare as a holder that may still run and keep what it holds,
in `CopyOwner::alive_by`,
`classify_transaction_owner`,
`owner_may_be_running`,
`attempt_may_be_running` and the lock mark's reader.
Reading equal spellings as the same value while keeping a refusal named
(`birth_identity_value`,
`pid_namespace_value`) is the branch's next commit `3a7b9c83da`.

Kind:
missing,
and work can be lost.

### Piece 12: a push of a branch not checked out leaves a staged removal alone and stops no command

Branch and tip:
`fix/git-policy-cli-push-of-a-branch-not-checked-out-leaves-a-staged-removal-alone-and-stops-no-command`
at `52701f4a5b`.

What `main` does today:
the state issue 6426 calls F4 is still on `main` by reading.
`auto_push_reconcile_plan.rs` builds its plan from the branch whose tip is the merge's first parent,
not from the local side of the refspec the person typed;
`main` has no `auto_push_branch_move_record.rs`,
no `BRANCH_MOVE_DIRECTORY`,
no `record_branch_move` and no `list_branch_moves`.
The survey of issue 6426 on 2026-12-02 gives F4 `ROUND`,
and its count says 3 `ROUND` (F4,
F25 and F32),
12 `SENTENCE`,
23 `KEPT` and 3 not reached by reading.
The same survey's F4 names the exact state:
`git push origin topic` with `main` checked out publishes `Merge origin/topic into main`
and leaves local `topic` at its old tip.
F25 and F32 are the retiring service that does not end within a bound.
The 23 `KEPT` findings are `main`'s own guards that the branch passes or preserves;
they are not this branch's missing work.

What a person loses and whether a real run met it:
the branch's commit `89f46a3718` records a real run:
a typed push of `feat/cli-git-worktree-copy` while `main` was checked out published a merge whose subject,
body and report named `main`,
and left the pushed branch behind the merge published for it;
in the state where the checkout stood at the pushed tip,
that branch and its worktree were moved to a merge of another branch.
The same incident is recorded at `doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:350-370`,
where the owner answered "Yes the wrapper is supposed to do auto merge,
but it should definitely have done it better."
The local branch and its worktree are left or moved wrongly,
though no file is deleted.

Decision:
`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:356-370`:
the merge is wanted,
also for a push a person typed and for a branch that is not checked out,
and what changes is "the names,
the local branch advanced to the merge published for it and no other branch ever,
the wording,
a branch checked out in another worktree,
and what else 'better' asks for on that path."
The section heading is "A typed push of a branch that was not checked out published a merge
labelled with the checked-out branch".

Issue:
6426 is open and held;
its body names `52701f4a5b` and its survey table has F4 and F25 and F32 as `ROUND`.
`gh issue list --state all --search '"push" "not checked out"'` found 6426 only.

Smallest safe part:
the first fix,
commit `89f46a3718`,
which carries the push's local side in `auto_push_reconcile_plan.rs`,
names and reports only that branch,
and advances only it in `auto_push_reconcile.rs` and `auto_push_reconcile_branch_advance.rs`.
The branch's later commits add the branch-move record,
the dead-slot takeover and the run-when-checked-elsewhere routes;
those make the same naming rule hold when the pushed branch is checked out elsewhere or a command is interrupted,
and are not needed for the plain incident.

Kind:
missing,
and a real run met it.

### Piece 13 and 14: a renamed subvolume of a removal is never left with no owner, and its attempts and scan are true

Branches and tips:
`fix/git-policy-cli-renamed-subvolume-of-a-removal-handed-over-is-never-left-with-no-owner` at `6195681670`,
and its descendent
`fix/git-policy-cli-renamed-subvolume-of-a-removal-says-true-words-about-its-attempts-and-its-scan-costs-nothing-per-entry`
at `5d4e355e36`,
the last round of the chain.

What `main` does today:
`main` has the leaving record on rename (commit `fe6be8cc1b`),
`worktree_removal_leaving_that_outlives_its_record.rs`,
`worktree_removal_leavings_a_command_queues_again.rs` and `worktree_removal_takes_its_pending_deletions.rs`.
The survey of issue 6428 on 2026-12-02 finds:
finding 9 "never left with no owner" `KEPT`;
findings 11,
12,
13 and 17 `KEPT`;
findings 14 and 16 `SENTENCE`;
finding 10 "the scan deleted a subvolume on the strength of its name alone" `ROUND`;
and finding 15 "with one attempt left and eight commands at once the delete was queued again two
to five times" `ROUND`.
Current `main` still has the two `ROUND` states:
`worktree_removal_takes_its_pending_deletions.rs:164-167` queues a subvolume found by the walk when
`is_a_leaving_name` and `is_subvolume_root` hold,
and `worktree_removal_leaves_a_subvolume_for_the_service.rs:174-176` writes its records without
comparing the id it reads with the digits in the name;
`worktree_removal_leavings_a_command_queues_again.rs:377` compares `leaving.tries >= MAX_TRIES`
from the record read and `worktree_removal_leaving_that_outlives_its_record.rs:490`
`note_the_attempt` writes `saturating_add(1)` with no exclusion between the read and the write.
`MAX_TRIES` is 3.
`main` has no `worktree_removal_leaving_attempts.rs` and no `worktree_removal_leavings_no_record_names.rs`.

What a person loses and whether a real run met it:
the survey's finding 10 says a subvolume a person made whose name is `cli-git-deleting-` and
sixteen lowercase hexadecimal digits,
standing inside a worktree a removal empties,
is renamed into the registration's folder and destroyed by the service;
every file of the person's subvolume is lost,
and the destroy cannot be undone.
No real run met it;
the survey says no record under `doc/` and none in the issues it read.
Finding 15 has a real run:
the issue records a measurement of 300 rounds with eight commands at once,
and `main` queued the delete two to five times in 297 of them,
against once in 298 on the branch.
No file is lost there;
a queue item's attempts are spent two to five times over,
and the service runs destroys the budget said it would not.
Finding 16 loses no file:
a renamed subvolume whose record is lost keeps every byte and its space waits for ever with no line naming it.

Decision:
the owner's hold of 2026-11-18,
quoted in issue 6427 and issue 6428:
"We shouldn't use worktrees heavily before we implement the zfs parts for the git wrapper."
No decision was found against the branch's proofs or the attempt budget.

Issue:
6428 is open and held;
its body names `5d4e355e36` and `5db8e64c00` and its first section is this branch,
and the survey table's findings 10 and 15 are `ROUND`.
6375 is open:
"Decide what the wrapper does with a foreign nested subvolume inside a worktree it removes".
6427 is closed completed on 2026-12-03.
`gh issue list --state all --search '"subvolume" name removal'` found 6375 open,
6428 open,
6420 open,
6345 open,
6385 open and 6936 closed.
`gh issue list --state all --search '"process table" removal'` found 6387 open and unrelated issues.
Not found:
an open issue dedicated to the two-attempt race or the name-only walk;
searched `"subvolume" name removal`,
`"process table" removal`,
`"copy owner"`,
`"snapshot" "person"` and `"worktree copy" read-only`.

Smallest safe part:
for the name-only loss,
one comparison in `take_the_pending_deletions_below` between the id
`leave_a_subvolume_for_the_service` already reads and the sixteen digits in the name,
leaving the directory where it is and naming it once when they differ;
the branch's proof by a mark this program sets or a delete record is in
`worktree_removal_leavings_no_record_names.rs` (commits `55bb7ecd6c`,
`7229bc20c9`).
For the attempt race,
make the count and the queue one step:
an exclusive-create attempt slot or a compare-and-swap on the leaving record,
in the branch's `worktree_removal_leaving_attempts.rs` and the queue paths
(commits `dae8a04232`,
`0a2d7a7dd3`,
`d74f70af00`,
`6195681670` and `5d4e355e36`).
The record-less leftover naming is the finding 16 sentence and loses only space.

Kind:
missing,
and a real run met the attempt state and work can be lost on the name-only state.

### Piece 15: a snapshot of a person is never proved to be the wrapper's own

Branch and tip:
`fix/git-policy-cli-snapshot-of-a-person-is-never-proved-to-be-the-wrappers-own` at `8b7c98aa6e`.

What `main` does today:
the prior page `package/git-policy/cli/doc/whether-the-work-on-a-persons-snapshot-branch-reached-main.md`
compares this branch's rules with `main` at `7a76ea9fc4`.
`main` keeps the safety goal of the snapshot origin rule in another form:
`afterJournalChange`,
the source UUID,
one Btrfs filesystem and the legacy `after=` keep
(`ea34d0a8f0`,
`18b3e87989`).
For an add's stage,
`main` has a `.made` record and proves the maker by `worktree_copy_stage_maker_standing.rs` (`6a5f363392`,
2026-12-12).
For a plain copy's stage,
`main` removed a dead claim's stage when the maker was proved gone
after `assert_private_path` asks kind,
mode,
owner and canonical path
(`worktree_copy_stage_claim_reaping_of_a_claim.rs`,
`worktree_copy_stage_maker_standing.rs`);
the reaping's top doc says "A stage a record does not prove is reported and never removed".
What `main` still lacks,
as the prior page lists:
the `intended` record and deep proof that every entry in a copy's stage is one the record accounts
for,
the `.done` and `.made` proofs of an add,
the multi-name `ClaimFile` rule,
the no-absent-claim repair (`keep_aside` copies a claim's bytes into `unreadable/` before the claim is rewritten,
where `main`'s `settle_unreadable_claims` at
`worktree_copy_unreadable_records.rs:235` and `:243` calls `move_aside` first and only then rewrites),
the `.made` sweep guard,
and the kept-stage cache and clock-inversion keep.
The prior page also finds the owner's stated limit is not on the package's `README.md` or in `main`'s `SPEC.md`.

What a person loses and whether a real run met it:
the prior page says a person's btrfs snapshot can be deleted as an interrupted add's stage
with files that exist nowhere else;
a person's file put into an interrupted copy's stage folder can be deleted with the folder,
including the only copy;
and a hard-linked claim,
a Git-mode stage folder or a named pipe at a record can stop or hang
every command of the repository until the person removes it.
A real run met the person's file loss:
issue 6296 records a run on 2026-11-13 between 13:45:04 and 13:46:42 UTC-5 against the released
binary `0.6.1-alpha.16` in a disposable repository with its own `HOME` and `XDG_RUNTIME_DIR`:
before the run the person's file was present,
the wrapper add exited 0,
and after it the stage and the person's file were both gone.
The state was a claim with no `.made` and no `.add` record and a dead owner.
Issue 6296 was closed completed on 2026-12-15 as no longer holding,
citing the round `0cbbc41348` and the reaping's top doc;
`main`'s copy-stage arm still removes a stage folder whose maker is proved gone without checking
what files the folder holds,
so the content loss the branch's `intended` proof covers remains.

Decision:
`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:86`:
"the snapshot branch's mechanism stands as built";
`:75-97` and `:221-225`:
no wait on the add,
and the two rare losses,
a person's snapshot made in the same instant as the wrapper's record or with the clock set back,
are a stated limit.
The prior page finds that sentence absent from the package's page on both sides.

Issue:
6296 is closed completed on 2026-12-15.
6703 is closed:
"the stage reaping removes a stage another command is filling,
and removes without looking at what stands at the name".
`gh issue list --state all --search '"snapshot" "person"'` found 6296 closed,
6358 open and unrelated closed issues.
`gh issue list --state all --search '"worktree" "read-only directory"'` found 6427 closed,
6703 closed and 580 closed.
Not found:
an open dedicated issue for the missing `intended` proof or the absent-claim window;
searched `"snapshot" "person"`,
`"snapshot origin"`,
`"snapshot parent"`,
`"copy owner"`,
`"worktree copy" read-only` and `"worktree" "read-only directory"`.

Smallest safe part:
the `intended` entries record and the deep proof before reaping a copy's stage
(`worktree_copy_stage_reaping_proof_and_words.rs` and the `intended` record on the branch),
and the `.done` and `.made` proofs of an add;
these protect a person's file and snapshot from deletion.
The no-absent-claim repair (`keep_aside` in `worktree_copy_unreadable_record_aside.rs`)
and the own-account plain-file `ClaimFile` rule
(`worktree_copy_private_path.rs`) are the pieces that stop a hard link,
a Git-mode folder or a named pipe from holding every command.

Kind:
missing,
and a real run met it and work can be lost.

### Piece 17: a worktree add ends within a total bound when a Git child stalls again and again

Branch and tip:
`fix/git-policy-cli-worktree-add-ends-within-a-total-bound-when-a-git-child-of-its-copy-stalls-again-and-again`
at `01fef72be1`.

What `main` does today:
`main` has `ladder_step_ceilings.rs` and `SPEC.md:3457`,
which bounds one step the ladder starts itself;
no total allowance covers all the wrapper's own steps of one add.
A search of `main` for `OWN_WORK_CEILING`,
`worktree_add_own_work_deadline` and the branch's `worktree_copy_allowance_stop.rs` finds none of them.
The branch's commits `4e1cf1ae15`,
`f86abd35a3`,
`b35f85d10c` and `01fef72be1` add `WORKTREE_ADD_OWN_WORK_CEILING`,
a deadline in `worktree_add_own_work_deadline.rs`,
a clamp in `transaction_git.rs` and `transaction_git_awaiting.rs`,
and cleanup in `worktree_copy_allowance_stop.rs`.
`main` still reads `.git/info/exclude` with `std::fs::read` in `worktree_trash_exclude_line.rs:83`,
which hangs on a named pipe;
the branch's non-blocking exclude read is `9d71142636` and is not on `main`.
The launcher-record read issue 6433 measured is fixed on `main` by
`read_text_at_most` and `read_at_most` with `O_NONBLOCK` and `O_NOFOLLOW`.

What a person loses and whether a real run met it:
the branch's `SPEC.md` and commit `f86abd35a3` record a real run on 2026-11-13:
a pipe stood at a repository's `.git/info/exclude`,
every Git child of an add stalled in the same read,
each child was ended at its own window,
another followed,
and the add had not answered after 240 seconds.
The branch's commit `4e1cf1ae15` records the red control:
an add whose stand-in Git stalls the untracked scan every time was still running at the control's 60-second bound,
because every child is ended at its own window and another follows.
Issue 6433 records a second real run on branch 5 (`85a9f8523f`) on 2026-11-13:
one open of a launcher record was held for 600 seconds,
and the add waited 90,008 ms until the script that held the open ended it.
No file is lost;
the add hangs and a person waits.

Decision:
the project's rule is that no wrapper command waits without a bound,
listed in `doc/planning/cli-git-no-unbounded-waits.md` as issue 6433 cites.
The branch derives its twelve-minute ceiling from the repository's 167-record add timing log,
whose longest add was 132.6 seconds,
times five.
No decision was found against a total allowance.
The owner's 2026-11-18 hold is at issue 6427.

Issue:
6433 is closed completed on 2026-11-25 after `main` fixed the launcher read;
it states that `main` has no bound on an add as a whole.
6427 is closed completed on 2026-12-03;
its section "Total bound on a worktree add
(`01fef72be1`)" names this branch and the cost ratio 0.90 inside a 5.6-fold spread.
`gh issue list --state all --search '"worktree add" allowance'` found nothing.
`gh issue list --state all --search '"total bound worktree add"'` found 6427 closed and 6433 closed.
Not found:
an open issue for the total add bound;
searched `"worktree add" allowance`,
`"total bound worktree add"`,
`"worktree add" bound` and `"worktree copy" read-only`.

Smallest safe part:
one deadline for the add's own wrapper steps:
the branch's `worktree_add_own_work_deadline.rs` with its `WORKTREE_ADD_OWN_WORK_CEILING`,
the clamp in `transaction_git.rs` and `transaction_git_awaiting.rs`,
and the cleanup stop in `worktree_copy_allowance_stop.rs`;
the CLI switch `CLI_GIT_ADD_OWN_WORK_SECONDS` is the branch's own opt-out for one command.
The non-blocking `.git/info/exclude` read (`9d71142636`) closes the named-pipe cause separately.

Kind:
missing,
and a real run met it.

### Piece 18: a process table a removal could not read is never nothing works there

Branch and tip:
`fix/git-policy-cli-worktree-removal-a-process-table-it-could-not-read-is-never-nothing-works-there` at `dfea0fd4a9`.

What `main` does today:
`worktree_process_inside.rs` treats a process table it could not read as an empty one.
`every_process` at line 456 does `std::fs::read_dir(proc_root).ok()?`,
and line 473 iterates `listing.flatten()`,
which drops an entry the listing could not read.
`process_working_inside` returns `None` in both cases,
and the removal reads that as no process works there.
`main` has no check that the table is this process's own PID namespace or that a `hidepid` mount
does not hide other accounts' processes;
it does not look at the remaining threads when a first thread's `cwd` is `NotFound`,
does not read a process entry whose account `stat` cannot establish,
does not order a start time
and a folder birth within the clock's granularity,
does not compare a bind-mounted path,
and does not read a process's map table.
The branch's amendments of 2026-11-16T01:24:44-05:00 and 2026-11-16T14:27:12-05:00 are in
`doc/planning/git-policy-cli-cleans-up-after-its-own-worktrees.md` on the branch only;
`main`'s copy of that file has no "Amendment,
2026-11-16" heading and no "a live process is never read as absent" text.
`main`'s `6a14c58ad4` on 2026-12-15 makes a report and doctor say a scan file that is missing,
unreadable or older is that,
never nobody;
that scan is the clone and doctor holder file,
not this removal process table.

What a person loses and whether a real run met it:
the branch's first amendment records that a read that failed answered what an empty table answers,
and that it was found by reading the module and reproduced through the real removal:
a fixture worktree the wrapper made,
a `sleep` started with that worktree as its working folder,
and the proof read against a table this account may not list and against one that is not there;
the controls failed on the code before the change by handing the worktree's destruction to the commit service.
The second amendment records an independent review of 2026-11-16 reproducing seven ways the same
read answered nothing works there while a live process worked in the worktree,
and "the review removed a landed worktree through the built wrapper with a shell outside the namespace working in it",
kept by the review's `03-e2e-pidns`.
A removal then deletes the worktree with a live process's uncommitted edits and open files,
so work can be lost,
and a real built-wrapper run met it.
The branch's measurement put the cost of reading every process's map table at 4.2 to 4.7 times a walk,
from 63 to 98 milliseconds to 274 to 377 over thirty walks each;
that cost is the reason the seven-way amendment and the first amendment are separate.

Decision:
the owner's accepted gap in
`doc/planning/git-policy-cli-cleans-up-after-its-own-worktrees.md` is only a hidden process older
than the worktree;
it does not accept reading a refused table as empty.
The owner's 2026-11-16 answer "Record it,
retry later (Recommended)" (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:324-325`)
governs a kept worktree.
No decision was found against keeping the worktree when the table cannot be read.

Issue:
6427 is closed completed on 2026-12-03;
its section "Unreadable process table (`dfea0fd4a9`)" names this branch and the map-table cost.
6824 is closed (a copied mount namespace treated as a different folder).
`gh issue list --state all --search '"process table" removal'` found 6387 open,
6381 open and closed 6321,
6819,
6424 and 6836.
`gh issue list --state all --search '"process table worktree removal"'` found 6387 open,
6381 open and closed 6824,
6475,
6900,
6836,
6819 and 6321.
Not found:
an open issue for the unreadable or incomplete process table;
searched `"process table" removal`,
`"process table worktree removal"`,
`"snapshot" "person"` and `"worktree" "read-only directory"`.

Smallest safe part:
the first amendment:
make `process_working_inside` answer that the look could not be made when
`read_dir` fails or the listing stops before its end,
and keep the worktree,
naming the table's path and the operating system's error;
the removal's notice follows with the command that removes the worktree
(`worktree_process_inside.rs`,
`worktree_landed_removal.rs` and `worktree_removal_second_look.rs`).
The two namespace checks of the second amendment,
a table that is not this process's own PID namespace and a mount under which `hidepid` hides other accounts' processes,
answer the same way and belong in the same safe part.
The threads,
account,
clock-granularity,
bind-mount and map-table reads are the rest of the second amendment and cost the measured 4.2 to 4.7 times walk.

Kind:
missing,
and a real run met it and work can be lost.

## What could not be settled

- Issue 6296 was closed completed on 2026-12-15 as no longer holding,
  citing the round `0cbbc41348` and the reaping's top doc,
  while `main`'s copy-stage arm still removes a folder whose maker is proved gone after asking only the folder's kind,
  mode,
  owner and canonical path.
  Whether a person's file inside such a folder is accepted or still owed the branch's `intended`
  proof is not settled by any decision quoted here;
  no owner answer was found on it.
- Issue 6427 names a prewarm branch of `4ebfded328`,
  third run,
  under "Prewarm of a new worktree acts only on the entry it checked",
  which is not branch 5's tip `85a9f8523f`.
  Whether those are two lines of the same work or two branches was not settled;
  the review findings quoted in 6427 say "findings 1 and 2 are not on `main`,
  3 and 4 are on `main` in a worse shape",
  and their files were not identified in the 18 branches read here.
- Piece 10's residual:
  `main` reads the registration's birth time alone and the branch reads the
  earlier of the registration and the worktree's `.git` file.
  The branch measured Git rewriting both in place under `git worktree move` and `git worktree repair`,
  and no run met a registration recreated later than the add.
  Whether another tool can recreate it is not settled.
- Piece 12's F4 and F25 and F32 verdicts are from the 2026-12-02 survey checked against
  `auto_push_reconcile_plan.rs` by reading;
  no test ran on `main` for the incident,
  and whether the branch's retiring-service fix covers F25 and F32 fully was not read beyond the
  survey's `ROUND` verdict.
- Piece 13 and 14's finding 10 and finding 15 `ROUND` verdicts are from the 2026-12-02 survey
  checked against the cited `main` lines by reading;
  no test ran on `main`.
- Piece 16's state was judged from the branch's measurement and `main`'s December rewrite by reading;
  no test ran against `main`.
- Piece 17's cost ratio and the seven-way process-table cost are the branches' own measurements,
  not remade here.
- The owner's hold of 2026-11-18 stands over every held branch:
  "We shouldn't use worktrees heavily before we implement the zfs parts for the git wrapper."
  This page proposes no merge and no round.
