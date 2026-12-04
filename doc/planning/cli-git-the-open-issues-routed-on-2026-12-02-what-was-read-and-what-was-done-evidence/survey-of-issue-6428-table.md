# What `main` does for each finding of issue 6428

Unapproved and non-final;
the owner declares completion.
Nothing was built,
run or changed in the worktree.

Read in the worktree `pi-survey-what-main-does-for-each-finding-of-issue-6428-...`,
made from `origin/main` at `22fbd921e8`.
`main` moved three times while the round ran:
the survey read `22fbd921e8`,
and the worktree was merged to `0c133a35f1` (2026-12-02T10:38:26-05:00) before the round ended,
a range that names `package/git-policy/cli/SPEC.md` among its files.
Every quotation below was checked against its line at that head by `keep/citation-check.sh`,
whose last output is `keep/citation-check-2026-12-02T10-46-00.log`,
kept beside this file:
85 quotations,
0 mismatches.
Issue 6428 was created `2026-11-24T01:42:58Z` (`gh api "repos/{owner}/{repo}/issues/6428" --jq .created_at`),
which is `2026-11-23T20:42:58-05:00`;
that date is the cut-off for step 2's evidence rule.
Every arrival date this table gives is a commit's own committer time,
read with `git log --reverse --format='%cI %h' -S'<the control's name>' -- package/git-policy/cli | head --lines=1`.
Every quotation is copied from the file the line names and checked against it by `keep/citation-check.sh`.

## The count of findings by verdict

Nineteen findings,
listed in step 1.

- `ROUND`:
  nine,
  findings 1 to 4 and 8 and 10 and 15 and 18 and 19.
- `SENTENCE`:
  two,
  findings 14 and 16.
- `KEPT`:
  eight,
  findings 5 to 7 and 9 and 11 to 13 and 17.

Of the nine `ROUND`s,
four are the first section's own subject (findings 1 to 4),
one is a specification sentence describing a guard `main` does not have (finding 8),
one is a subvolume taken on its name (finding 10),
one is a queue budget two commands at once can overshoot (finding 15),
and two are controls that fail for a reason outside what they judge (findings 18 and 19).

## What the routing round's reading got wrong, in one place

Its text is what this table tests.
Four of its claims do not survive the reading.

- "A typed removal refuses a worktree a process works in."
  The typed route reads no process table at all:
  `rg --line-number 'process|working|holder' package/git-policy/cli/src/native/worktree/worktree_remove_when_every_condition_holds.rs` prints nothing.
  The process read the round points at belongs to the automatic route (finding 1).
- "The ignored files a person wrote are protected by keeping the worktree rather than by logging each one it deletes."
  That is what `main` does,
  and it is the opposite of the owner's answer of 2026-11-12T13:04:14,
  "ignored files and whole ignored directories" going "with it and is logged" (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:97-100`).
  `main`'s own `SPEC.md:4379` says that log is still to join,
  at the branch (finding 2).
- "`SPEC.md:7754` says the guard ...
  leaves out the wrapper's own process and each of its parents".
  The sentence is `SPEC.md:7759` and arrived `2026-11-23T19:04:15-05:00` (`a2b4fca7c8`),
  one hour and thirty-nine minutes before the issue;
  and `main`'s code counts the command's own process and keeps that worktree,
  which is the opposite (finding 8).
- "Everything this issue asks four branches to mend is on `main`."
  Nine of nineteen findings are not.

Where the round is right,
its own words overreach:
the controls it leans on for the process,
nested-worktree and ignored-file states arrived between `2026-11-11T00:16:27-05:00` and `2026-11-11T23:46:16-05:00`,
twelve days before the issue,
so they are no evidence of mending since.

## 1. The findings, in the issue's own order, with the branch each names

The issue's own section headings and its own words for each finding.

### "A typed `git worktree remove` that refuses a worktree a process works in, and logs each ignored file it deletes"

Branches:
`fix/git-policy-cli-removal-refuses-a-worktree-a-process-works-in-and-logs-each-ignored-file-it-deletes`,
tip `5db8e64c00` (2026-11-15T06:26:31-05:00),
33 commits ahead of `origin/main` (`git rev-list --count origin/main..origin/5db8e64c00`);
`integrate/git-policy-cli-pass-41-removal-refuses-a-worktree-a-process-works-in`,
tip `c878269337` (2026-11-14T17:38:42-05:00),
40 ahead.

1.  A typed removal refuses a worktree a process works in (the section's first subject).
2.  A typed removal logs each ignored file it deletes (the section's second subject).
3.  "the landed sweep drops every registration with a detached HEAD,
    so a nested worktree's tracked edit is deleted with its parent".
4.  "a nested worktree whose path is not UTF-8 is invisible to the guard and the deletion record".
5.  "a hidden process older than the worktree is taken for nobody,
    also after it has entered".
6.  "the typed removal's looks and its deletion are apart,
    so an edit made between them is deleted".
7.  "a kept-record that is a named pipe blocks a merge with no end".
8.  "what a removal does from inside a user namespace where other processes cannot be read",
   with the branch's two answers,
   the guard's `find_worktree` rule and the owner's "Skip own parent chain",
   and with integration pass 41's "No,
   not as it stands".

### "A renamed subvolume of a removal handed over is never left with no owner"

Branches:
`fix/git-policy-cli-renamed-subvolume-of-a-removal-handed-over-is-never-left-with-no-owner`,
tip `6195681670` (2026-11-16T14:26:15-05:00),
17 ahead;
`fix/git-policy-cli-renamed-subvolume-of-a-removal-says-true-words-about-its-attempts-and-its-scan-costs-nothing-per-entry`,
tip `5d4e355e36` (2026-11-16T18:31:01-05:00),
22 ahead.

9.  A renamed subvolume of a removal handed over is never left with no owner (the section's subject).
10. "the scan deleted a subvolume on the strength of its name alone".
11. "[it] scanned beside the main checkout where no removal renames anything".
12. "[it] blocked with no end on a path that became a named pipe between check and open".
13. "[it] answered `Done` at another path for a parent directory whose name is not UTF-8".
14. "[it] gave a delete already pending no wake".
15. "[it] queued the delete again two to five times in 297 of 300 rounds" with one attempt left and eight commands at once.
16. "a leaving whose record is lost is stranded by `main` with nothing said".
17. "an orphan whose directory holds no registration of the repository any more".

### "Controls that judge their fixture's path or wait on other wrapper programs"

Branches:
`fix/git-policy-cli-settle-command-controls-pass-whatever-other-wrapper-programs-run-on-the-machine`,
tip `b60102dea9` (2026-11-16T07:14:57-05:00),
5 ahead,
7 files;
`test/git-policy-cli-control-of-a-lock-held-commits-words-passes-whatever-the-fixture-path-is-named`,
tip `98629b3061` (2026-11-16T13:53:00-05:00),
1 ahead,
held by issue 6385.

18. A control "forbids the letters `refus` in an output that carries the fixture's path" and "fails when the scratch folder is named for a removal that refuses".
19. "four `service::the_settle_command_*` controls failed once because another agent's live wrapper program with a relative `--journal` could not be ruled out".

Not findings about `main`,
and answered under step 5:
the four things the Sonnet review of 2026-11-16 found on the renamed-subvolume branch itself,
and integration pass 41's two failing mount controls.

## 2, 3 and 4. Each finding against `main`, and the verdict

Each section's first line is the finding and its verdict.

### A typed removal refuses a worktree a process works in | ROUND

**The code path on `main`.**
`package/git-policy/cli/src/native/worktree/worktree_remove_when_every_condition_holds.rs:4-14` names every condition the typed removal answers:
the registration and its lock,
the conversion's record,
the volumes below the worktree that this program did not make,
the `modules` folder,
the proof of cleanliness,
and the caller's last look;
`remove_with` at `:272` answers them,
and the last look is asked at `:481`.
No process is read on this route.
The hand-over then makes the folder disappear in one rename:
`package/git-policy/cli/src/native/worktree/worktree_remove_hand_over.rs:304` `if let Err(error) = rename_at(parent, name, parent, deleting.as_os_str(), false) {`.
The service's delete of a renamed subvolume is a kernel destroy (`worktree_remove_hand_over_service_removal.rs:99-102`),
which reads `/proc` into the call and asks it nothing about a cwd.

**The control on `main`:
`NONE` for this route.**
The guard lives one route over,
on the automatic removal:
`package/git-policy/cli/src/native/worktree/worktree_removal_second_look.rs:161-164` `if let Some(working) = process_working_inside(worktree, admin, look.proc_root, age_of(worktree))`,
reached from the landed sweep (`worktree_landed_removal_one_candidate.rs:249`) and from the service's removal of a whole worktree (`worktree_remove_hand_over_service_removal.rs:266`),
controlled by `a_worktree_a_process_is_working_in_stays_on_the_second_look` (`worktree_removal_second_look_tests.rs:297-310`),
whose assertion is `assert_eq!(why, Some(String::from("process 4242 is working in it")));` and which arrived `2026-11-11T23:46:16-05:00` (`cd2b00a887`),
before the issue.

**So the finding holds.**
`main` refuses a busy worktree when a merge's sweep removes it and not when a person types it.

**The owner's answer covers both routes,
and it is not `main`'s:**
"a worktree with a live process inside is refused,
naming the process,
with a `--no-enforce-*` opt-out" (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:396-400`),
and the later answer of 13:04:14 keeps it:
"Unchanged:
a worktree a live process works in is refused with an opt-out" (`:102`).

**The branch's own test for it** is `a_process_working_in_the_worktree_is_refused_by_its_number_and_its_program` (`git show origin/5db8e64c00:package/git-policy/cli/src/native/worktree/worktree_removal_refusal_tests.rs`),
with its siblings `a_forced_removal_is_not_refused_by_a_process_working_in_the_worktree` and `a_process_table_that_cannot_be_read_refuses`.
Its refusal module,
`worktree_removal_refusal.rs`,
is not in `main`'s tree (checked with `ls`).

**Can a command reach it without a person forcing anything?**
Yes:
one `git worktree remove <path>` reaches it,
and the process that loses its folder need not be the person typing.
A build started with `-C` from elsewhere,
an agent's session,
or a pager standing in the worktree loses the folder at once,
and a build fails the moment it does (the words of `worktree_process_inside.rs:4-8`).

**Has a real run met it?**
Not recorded as a person's loss.
Integration pass 41 met it in the opposite direction:
two controls of `main`,
in a file the branch does not change,
"failed with the branch's refusal" (the issue's words),
which is a run that met the refusal the branch adds,
not a person who lost a folder.

**What is lost,
and the cheapest change.**
A running program's working folder and every file it holds there go at once.
Cheapest change:
ask the guard `main` already has,
once,
in the typed route before the hand-over:
in `worktree_remove_when_every_condition_holds.rs`,
before the `held` step,
call `process_working_inside(target, registration.admin.as_path(), Path::new("/proc"), age_of(target))` and answer `RemoveOutcome::Refused(working.why())`,
which needs one `use` and one match arm and no new module.
One control:
a typed removal whose process table holds one process in the worktree is refused and names it,
in `worktree_remove_guard_tests.rs`,
on the shape of the branch's `a_process_working_in_the_worktree_is_refused_by_its_number_and_its_program`.

### A typed removal logs each ignored file it deletes | ROUND

**The code path on `main`.**
`package/git-policy/cli/src/native/worktree/worktree_landed_ignored_files.rs:237-239` `if here.is_dir() {` / `return Ok(false);` makes an ignored directory,
and every file a person keeps inside one,
no reason to keep a worktree.
The only words about it are one class sentence:
`package/git-policy/cli/src/native/worktree/worktree_landed_sweep_notice.rs:125` "the ignored files there went with it",
"A directory Git ignores went with it unread".
No record names an entry.

`main`'s own `SPEC.md:4377-4379` says this is unfinished and names where it would join:
"Every entry the pass removes is removed by `take` in that file,
which is where the log of what a removal deletes joins it (`removal-refuses-a-worktree-a-process-works-in-and-logs-each-ignored-file-it-deletes`)."
That sentence arrived `2026-11-13T13:07:25-05:00` (`8a191e78b7`),
before the issue.

**The control on `main` for the narrowing behaviour,
and neither is for a log:**
`a_worktree_holding_an_ignored_file_the_compared_worktree_does_not_hold_stays` (`worktree_removal_second_look_tests.rs:364`) arrived `2026-11-11T23:46:16-05:00` (`cd2b00a887`),
and `an_ignored_directory_is_never_read` (`worktree_landed_ignored_files_tests.rs:162`) arrived `2026-11-11T00:16:27-05:00` (`c82d043aa9`),
with the assertion `alone.is_empty(),` / `"a directory is the build state the sweep gives back: {alone:?}"` A control that a removal writes one line per entry it deletes:
`NONE`.

**So the finding holds in its narrow half and is reversed in its wide one.**
An ignored file a person wrote in a landed worktree keeps the worktree,
which is more than the owner asked for;
an ignored directory and its contents go with no log naming them,
which is less.
The owner asked for the second:
"Everything else a person put into the worktree goes with it and is logged:
ignored files and whole ignored directories" (`doc/decision/...-2026-11-12.md:97-100`),
reaffirmed on 2026-11-15 as "the nested repository goes with the worktree and the deletion is logged" (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:449-455`).

**The branch's own tests for it** are in `worktree_removal_deletions_tests.rs` on `5db8e64c00`:
`a_whole_ignored_directory_is_one_entry_and_every_other_name_is_its_own`,
`one_record_names_the_worktree_the_command_the_time_and_the_entries`,
`a_nested_worktree_is_named_with_its_own_files`,
`a_record_of_a_listing_that_cannot_be_read_says_so_rather_than_naming_nothing`,
`a_removal_that_deleted_nothing_a_person_could_miss_writes_no_record`.
`main` has none of that behaviour:
`worktree_removal_deletions.rs` is not in its tree (`ls package/git-policy/cli/src/native/worktree/ | grep deletions` prints nothing).

**Can a command reach it without a person forcing anything?**
Yes:
every merge that lands a branch sweeps,
and a worktree whose ignored directory holds anything a person kept loses it with no line naming it.

**Has a real run met it?**
No record under `doc/` names a person losing such a file;
`rg --line-number -i 'nested worktree' doc/` finds plans and audits,
none of a loss by a removal.
The state is met,
but no loss is on record.

**What is lost,
and the cheapest change.**
The files inside an ignored directory are deleted and afterwards nothing says which ones went.
Cheapest change:
log each entry at the seam `SPEC.md:4377-4379` already names,
inside the one `take` that removes an entry of an emptied tree,
one appending line per entry under the removal's own record folder.
One control:
a removal of a worktree holding an ignored directory writes one line naming each entry it took,
beside `an_ignored_directory_is_never_read`.

### The landed sweep drops every detached-HEAD registration, so a nested worktree's tracked edit dies with it | ROUND

**The code path on `main`.**
`package/git-policy/cli/src/native/worktree/worktree_landed_registrations.rs:94` `let Some(branch) = one.branch else { continue };` leaves out every registration whose `HEAD` names no branch,
and the nested-worktree look is built on that reader:
`worktree_removal_second_look.rs:130` `let registered: Vec<Registration> = match registrations_of(look.common_dir) {`,
then `:138` `let inside: Vec<&Registration> = worktrees_inside(worktree, registered.as_slice());`.
A nested worktree with a detached `HEAD` is not in that list and keeps nothing.

The ignored-file proof does not catch it either,
because a directory is never read (`worktree_landed_ignored_files.rs:237-239`,
finding 2),
which is the sentence the routing round relied on.
A nested worktree this program made is a subvolume,
and `volumes_below` (`worktree_removal_goes_around_a_foreign_volume.rs:100`) keeps that one;
a nested worktree plain `git worktree add` made is an ordinary directory and is not protected.

**The control on `main` is for the branch-shaped case only:**
`a_worktree_another_worktree_was_added_inside_stays_on_the_second_look` (`worktree_removal_second_look_tests.rs:321`),
arrived `2026-11-11T23:46:16-05:00` (`cd2b00a887`),
before the issue,
asserting `said.contains("another worktree this repository registers is inside it")`,
and its fixture adds the nested worktree on a branch:
`"worktree", "add", "--quiet", "-b", "sub"`.
A control for a detached `HEAD`:
`NONE`.

**So the finding holds**,
on the typed route as well:
the branch's own control for that route says why,
in `a_destroy_records_a_detached_nested_worktree_and_its_file` (`git show origin/5db8e64c00:package/git-policy/cli/src/native/worktree/worktree_remove_guard_tests.rs`),
whose doc reads "that reader used to keep only branch-bearing registrations,
so a detached nested worktree went with the destroy and nothing named it (a review of this change,
finding 2)".

**The branch's own tests for it** are `a_detached_commit_that_no_reference_names_is_found` and `an_edit_to_a_tracked_file_of_a_nested_worktree_is_found_and_named` (`worktree_nested_git_work_tests.rs` on `5db8e64c00`),
whose assertions are `found.len()` of one and `found[0].changed.shown` naming `README.md`.
`main` has no such module:
`worktree_nested_git_work.rs` is not in its tree.

**Can a command reach it without a person forcing anything?**
Yes:
`git worktree add --detach ../wt/nested` inside a worktree,
an edit to a tracked file there,
and then a merge that lands the outer worktree's branch.
The sweep removes the outer one and Git unlinks the nested one's files,
because the nested directory is ignored and so is in no `git status` Git would refuse on.

**Has a real run met it?**
The issue records it reproduced by seven review branches with the built wrapper on real btrfs fixtures,
and the branch's own controls reproduce it.
No record under `doc/` names a person losing such an edit.

**What is lost,
and the cheapest change.**
An edit to a tracked file that exists nowhere else,
and a commit only the nested `HEAD` names.
Cheapest change:
read the nested-worktree look from `registered_worktrees`,
which keeps every registration,
and take the branch only where a candidate needs one:
at `worktree_removal_second_look.rs:130`,
`worktree_landed_removal_last_look.rs:120` and `worktree_landed_removal_one_candidate.rs:233`,
with `worktrees_inside` widened to `&[RegisteredWorktree]`.
One control:
a worktree holding a nested worktree on a detached `HEAD` with a changed tracked file stays,
on the shape of `a_worktree_another_worktree_was_added_inside_stays_on_the_second_look` with `--detach` in place of `-b sub`.

### A nested worktree whose path is not UTF-8 is invisible to the guard and the record | ROUND

**The code path on `main`.**
`package/git-policy/cli/src/native/worktree/worktree_landed_registrations.rs:156` `PathBuf::from(String::from_utf8_lossy(text.trim_ascii_end()).into_owned())` turns the `gitdir` record's bytes into text,
with a replacement character where a byte is not UTF-8,
so `canonicalize` names nothing and the function answers `None`,
which the caller at `:133-136` skips as nothing to read (`let Some(worktree) = registered_worktree(admin.as_path()) else {`).
A nested worktree whose path holds one such byte is therefore invisible to the nested-worktree guard,
and the deletion record is built from the same reader.

**The control on `main`:
`NONE`.**
The nested-worktree control opens its own fixture path with `inside.to_str().expect("a UTF-8 fixture path")` (`worktree_removal_second_look_tests.rs:332`),
and the reader's own controls exercise names,
pipes and separators,
not a byte that is not UTF-8.

**So the finding holds**,
by the same reading as finding 3,
and it is the same one change:
keeping the bytes of the record rather than its lossy text.

**The branch's own tests for it** are `a_place_whose_name_is_not_text_is_refused_and_named_once` and `a_marked_leftover_under_a_parent_whose_name_is_not_text_is_refused_and_named_once` (`worktree_removal_leavings_no_record_names_tests.rs` on `5d4e355e36`),
and on the first branch the reader keeps the bytes (`git diff origin/main...origin/5db8e64c00 -- .../worktree_landed_registrations.rs`,
the `OsStrExt` block).
`main` refuses such a path only where a record cannot name it at all:
`a_parent_path_no_record_can_name_is_not_handed_over` (`worktree_remove_hand_over_tests.rs:529`),
arrived `2026-11-11T00:15:10-05:00` (`72c7eecb52`),
before the issue,
whose code is `worktree_remove_hand_over_queue_and_wake.rs:169-175`.

**Can a command reach it without a person forcing anything?**
Only where a worktree path already holds a byte that is not UTF-8,
which a broken locale or a script can make and a person rarely types.
Nothing forces it,
and nothing prevents it.

**Has a real run met it?**
No record.
`rg --line-number -i 'not UTF-8' doc/` finds none about a nested worktree going with its parent.

**What is lost,
and the cheapest change.**
The same edit as finding 3,
in a narrower state.
Cheapest change:
the same one change as finding 3,
`PathBuf::from(OsStr::from_bytes(text.trim_ascii_end()))` at `worktree_landed_registrations.rs:156`.
One control:
a nested worktree whose directory name holds one byte that is not UTF-8 keeps the outer worktree,
using the `in_a_fixture_root_taking_any_name` guard `main` already has (`worktree_remove_hand_over_tests.rs:530`,
the `in_a_fixture_root_taking_any_name` guard).

### A hidden process older than the worktree is taken for nobody, even after entering | KEPT

**The code path on `main`,
which states the miss as a miss.**
`package/git-policy/cli/src/native/worktree/worktree_process_inside.rs:74-79` "a process of this account whose working folder cannot be read is taken to be working inside the worktree when it started after the worktree was made ...
and taken to be outside when it started before the worktree was made",
and `:81-84` names the consequence:
"a process that started before the worktree was made can change into it afterwards,
and one that does is the miss this rule leaves".
The same age rule decides a descriptor table the account cannot read (`:117-120`).

**The control on `main` is the one that asserts the miss,
not its absence:**
`a_hidden_process_older_than_the_worktree_does_not_count` (`worktree_process_inside_tests.rs:861`),
arrived `2026-11-11T01:06:14-05:00` (`b5e9eb9731`),
before the issue,
with `a_process_whose_descriptor_table_cannot_be_read_keeps_the_worktree_only_before_the_worktree_is_older_than_it` (`:498`) arrived `2026-11-15T07:25:42-05:00` (`ccf12a90b9`),
also before.

**The owner answered exactly this state**,
and `main` records the answer:
"Accept the gap",
2026-11-15T19:16:23-05:00,
"the docs and the notice say the gap in these words instead of calling such a process outside" (`doc/planning/git-policy-cli-cleans-up-after-its-own-worktrees.md:530-542`).
The issue says the branch's hidden-process rule is that same answer.

**The branch's own tests** keep the gap and narrow it for one class `main` does not have:
`a_hidden_process_of_this_commands_own_group_keeps_the_worktree_whatever_its_start` and `a_hidden_process_of_another_group_and_an_older_start_is_taken_as_outside` (`git show origin/5db8e64c00:.../worktree_process_inside_tests.rs`).
That narrowing is the branch's own idea and not one of the issue's findings,
and it is a behaviour `main` lacks.

**Verdict `KEPT`:**
the finding is a state the owner accepted and `main` documents in the words the owner asked for.
Nothing more is owed.

### The typed removal's looks and its deletion are apart, so an edit between them is deleted | KEPT

**The code path on `main`,
and the decision that keeps it.**
`worktree_remove_when_every_condition_holds.rs:481` `if let Err(reason) = last_look::before_the_destroy(request, target) {` asks the caller's last look,
and four record writes follow it before the rename (`worktree_remove_hand_over.rs:289-304`:
the work item,
the leaving record (`record_a_leaving`),
the queue record (`queue_the_removal`),
the leaving beside the registration (`record_leaving`),
then `rename_at`),
with `record_destroy` written before the hand-over.
`SPEC.md:3920-3935` records the owner's answer to that window:
"the check and the destroy are not one step,
and neither are Git's check and its deletion",
"The owner's decision is that the person who runs `git worktree remove` accepts that risk,
and that no machinery is built to close races that other processes cause."
That paragraph arrived `2026-11-03T00:18:27-05:00` (`7d3f5177de`),
before the issue.

**The control on `main`:
`NONE`**,
which is what an accepted risk looks like;
the branch narrows the window rather than closing it,
in its own words (`git show origin/5db8e64c00:.../worktree_remove_last_look.rs`):
"the last look is the last thing the wrapper does before the destroy".

**Verdict `KEPT`:**
the state is the risk the owner accepted,
in the same words,
and the branch's reordering is a narrower window,
not a behaviour `main` lacks.

### A kept-record that is a named pipe blocks a merge with no end | KEPT

**The code path on `main`,
on the record this finding means there.**
`package/git-policy/cli/src/native/worktree/worktree_kept_notices.rs:370` `let text: String = crate::plain_file::read_plain_text(path).ok()?;` reads through the one open of `package/git-policy/cli/src/native/foundation/plain_file.rs:112-115`,
`.custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC | following)`,
and `:156-161` refuses anything that is not a plain file:
`if !file.metadata()?.file_type().is_file() {`.
The same open serves the registration records (`worktree_registration_proof.rs:91`).
`main` has no kept-worktree retry record at all:
`ls package/git-policy/cli/src/native/worktree/ | grep kept_retry` prints nothing.

**The control on `main` for that file:
`NONE`.**
The class is controlled elsewhere:
`a_pointer_that_is_a_named_pipe_is_refused_without_waiting` (`worktree_remove_registry_tests.rs:278`),
`a_reflog_that_is_a_named_pipe_answers_at_once` (`worktree_branch_reflog_tests.rs:233`),
`a_named_pipe_as_an_attributes_file_does_not_block` (`worktree_clean_content_safety_tests.rs:587`).

**The branch's own test** is `a_named_pipe_among_the_records_does_not_hold_the_reader` (`worktree_landed_kept_retry_tests.rs` on `5db8e64c00`),
asserting `assert_eq!(counted, Ok(1), "the records that are files are read and the named pipe is not waited on");`

**Verdict `KEPT`:**
`main`'s reader cannot wait on a named pipe,
and the record class the branch adds is the one that was missing rather than a state `main` hangs in.

### The guard's own-parent-chain answer records a guard main does not have | ROUND

**What `main` records.**
`SPEC.md:7748-7765`,
"The removal guard leaves out the command's own chain of parents (2026-11-14,
answered by 18:19-05:00)",
whose first bullet at `:7759` is "The guard that refuses to remove a worktree a process works in leaves out the wrapper's own process and each of its parents,
and no other process."
That section arrived `2026-11-23T19:04:15-05:00` (`a2b4fca7c8`),
one hour and thirty-nine minutes before the issue was written.

**What `main`'s code does.**
`package/git-policy/cli/src/native/worktree/worktree_process_inside.rs:276` `for entry in listing.flatten() {` walks every numbered entry of the process table and skips none,
and `:193` names the command's own process rather than leaving it out.
The control that asserts `main`'s behaviour is `this_command_working_in_the_folder_keeps_it` (`worktree_process_inside_tests.rs:337`),
arrived `2026-11-11T12:38:25-05:00` (`5a5bdcf543`),
before the issue,
with `assert_eq!(` / `why,` / `"this command is working in it, because it was started in that folder"` at `:359-362`,
and its doc gives the reproduced defect the skip would bring back:
"skipping the command's own number removed that folder (a cross-vendor audit of the landed sweep)".

**So `main` departs from the sentence in two ways**,
and the second would undo a fix a review reproduced.
The branch's control for the answer is `this_command_and_its_parents_are_left_out_of_the_scan` (`git show origin/5db8e64c00:.../worktree_process_inside_tests.rs`),
which `main` does not have.

**Can a command reach it without a person forcing anything?**
The integration pass that raised the question read 2 of 1,162 processes' working folders inside an unprivileged user namespace,
on a btrfs root,
in a real run.

**What is lost,
and the cheapest change.**
Nothing is lost by the departure:
`main` keeps a worktree the sentence would let go.
What is wrong is the record,
and it is a record a coordinating session read as evidence this issue was closed.
Cheapest change:
correct `SPEC.md:7759` to say that this release counts the command's own process,
does not skip its parents,
and why,
naming `worktree_process_inside.rs` and `this_command_working_in_the_folder_keeps_it`.
One control,
and it already exists:
that control must be the sentence's warrant.
Making the code match the sentence is the owner's decision,
not a reader's,
because it re-opens the reproduced defect.

### A renamed subvolume of a removal handed over is never left with no owner | KEPT

**The code path on `main`.**
`worktree_remove_hand_over.rs:289` `let leaving: Leaving = record_a_leaving(common_dir, &item)?;` writes the leaving record before the queue record,
before the leaving beside the registration,
and before the rename at `:304`,
so the record exists before the name does;
`worktree_removal_leavings_a_command_queues_again.rs:110-133` is the look every command makes at those records.

**The control on `main`** is `a_leaving_a_killed_removal_left_is_queued_again_by_the_next_command` (`worktree_removal_leavings_a_command_queues_again_tests.rs:131`),
arrived `2026-11-14T01:37:17-05:00` (`fe6be8cc1b`),
ten days before the issue,
with `assert!(answer.queued, "the next command queues the delete again: {:?}", answer.said);`

**Verdict `KEPT`.**
The round's citation is right about the code and wrong to treat its date as evidence:
the commit is `fe6be8cc1b`,
older than the issue,
as the round itself says.
The code is what decides,
and it decides for the finding.

### The scan deleted a subvolume on the strength of its name alone | ROUND

**One path on `main` proves the id and one does not.**
The record path proves it,
and that is the half the routing round read:
`worktree_removal_leavings_a_command_queues_again.rs:184` `if !target.is_absolute() || !is_a_leaving_name(target) {`,
then `open_root` and `open_directory_at` with `O_DIRECTORY` (`package/git-policy/cli/src/native/subvolume/fs_beneath_open.rs:167-172`),
then `:214-215` `Ok(id) if id == recorded => Standing::TheSubvolumeItNames,` and `Ok(_other) => Standing::SomebodyElses,`.

The tree walk proves only the name and the kind,
and that is the finding:
`package/git-policy/cli/src/native/worktree/worktree_removal_takes_its_pending_deletions.rs:164-167` `if is_a_leaving_name(found.path.as_path()) && is_subvolume_root(found.path.as_path()).unwrap_or(false) {` then `leave_a_subvolume_for_the_service(common_dir, found.path.as_path(), held.parent_path.as_path())?;`,
and that callee (`worktree_removal_leaves_a_subvolume_for_the_service.rs:174-176`) reads the id it finds and writes the two records for it,
never comparing it with the sixteen hexadecimal digits the name holds and never asking a record.
So a subvolume a person made whose name is `cli-git-deleting-` and sixteen lowercase hexadecimal digits,
standing inside a worktree a removal is emptying,
is renamed into the registration's own folder and destroyed by the service.
`SPEC.md:3884-3893` states this rule as the project's own choice.

**The control on `main`** is `a_directory_that_is_not_the_subvolume_the_record_names_is_left_as_it_is_and_named` (`worktree_removal_leavings_a_command_queues_again_tests.rs:278`),
arrived `2026-11-14T01:37:17-05:00` (`fe6be8cc1b`),
before the issue,
with `"a directory that is not the record's subvolume is never queued for a delete"` and `"another command's bytes\n"` read back unchanged:
it covers the record path,
not the walk.
A control for the walk refusing a name whose digits are another id:
`NONE`.

**The branch's own tests** are `a_subvolume_no_mark_and_no_record_names_is_left_as_it_is_and_named_once`,
`the_mark_this_program_sets_proves_a_leftover_and_another_id_proves_nothing` and `a_plain_directory_at_a_leaving_name_is_left_as_it_is_and_named_once` (`worktree_removal_leavings_no_record_names_tests.rs` on `5d4e355e36`),
whose module doc says why a name proves nothing:
"a person can read a subvolume's id (`btrfs subvolume show`) and name their own directory after it,
so a name is no proof of who renamed a directory,
and this look never deletes on one".

**Can a command reach it?**
Yes,
without a force:
one `git worktree remove` of a clean worktree that holds such an entry,
or a merge whose sweep removes one.
The entry has to exist first,
and this program's own renames are what make a name of that shape reachable for a copy or a snapshot of one.

**What is lost.**
Every file of the person's subvolume,
with one line at most,
and the destroy cannot be undone.

**Has a real run met it?**
No record under `doc/` and none in the issues I read.

**The cheapest change.**
Refuse a leaving-shaped subvolume whose id the name does not spell,
which is one comparison at `take_the_pending_deletions_below` between the id `leave_a_subvolume_for_the_service` already reads and the sixteen digits of the name,
and name the directory for the person when they differ.
One control:
a subvolume named `cli-git-deleting-` plus another id's digits is left exactly where it is,
named once,
beside `an_ignored_directory_is_never_read`'s shape.

### It scanned beside the main checkout where no removal renames anything | KEPT

**The code path on `main`:**
none.
The look reads `leaving_records(common_dir)` (`worktree_removal_leavings_a_command_queues_again.rs:120`),
one record per rename this program made,
and lists no directory a removal did not write down.
**The control on `main`** is `a_repository_in_which_no_removal_left_anything_says_nothing` (`worktree_removal_leavings_a_command_queues_again_tests.rs:423`),
arrived `2026-11-14T01:37:17-05:00`.
**The branch's own tests** are `a_subvolume_beside_the_main_checkout_alone_is_never_looked_at` and `a_leftover_in_a_directory_no_removal_recorded_is_not_looked_at`.
**Verdict `KEPT`:**
`main` pays no scan at all,
so it pays nothing per command.

### It blocked with no end on a path that became a named pipe between check and open | KEPT

**The code path on `main`.**
The look reads the record through `read_plain_file` (`worktree_removal_leavings_a_command_queues_again.rs:248`),
which opens `O_NONBLOCK` and refuses a non-plain file,
and opens the target as a directory with `O_DIRECTORY` (`fs_beneath_open.rs:167-172`),
which a named pipe answers with `ENOTDIR` at once,
reported as `Standing::Unreadable` and said as one line (`:322-329`).
**The control on `main`** for a pipe at a record:
`NONE`;
for a pipe at the target:
`a_directory_that_is_not_the_subvolume_the_record_names_is_left_as_it_is_and_named` plants a subvolume,
not a pipe.
The class is controlled at `worktree_remove_registry_tests.rs:278`.
**The branch's own test** is `a_named_pipe_at_a_leaving_name_does_not_hold_the_command`.
**Verdict `KEPT`.**

### It answered `Done` at another path for a parent directory whose name is not UTF-8 | KEPT

**The code path on `main`.**
No record of `main`'s can name such a path,
because the hand-over refuses before anything moves:
`worktree_remove_hand_over_queue_and_wake.rs:169-175` `if parent_path.to_str().is_none() { return Err(format!(` ...
"is not named by text,
so no work record can name the directory the removal would rename it to".
So a leaving of `main`'s cannot stand under a name that is not text,
and the mangled-path answer cannot arise.
**The control on `main`** is `a_parent_path_no_record_can_name_is_not_handed_over` (`worktree_remove_hand_over_tests.rs:529`),
arrived `2026-11-11T00:15:10-05:00` (`72c7eecb52`),
before the issue.
**The branch's own tests** are `a_place_whose_name_is_not_text_is_refused_and_named_once` and `a_marked_leftover_under_a_parent_whose_name_is_not_text_is_refused_and_named_once`.
**Verdict `KEPT`:**
`main` refuses that removal up front and says why,
so it never answers `Done` about it.

### It gave a delete already pending no wake | SENTENCE

**The code path on `main`.**
`worktree_removal_leavings_a_command_queues_again.rs:366` `if owed.contains(leaving.item.id().as_str()) {` answers with one `debug` line and no words,
and `queued_ids` (`package/git-policy/cli/src/native/landing/work_item_queued_ids.rs:49-56`) counts `PENDING`,
`CLAIMED`,
`RECOVERING` and `HELD` as owed.
A record the service claimed and then died on is therefore treated as owed,
and nothing wakes it;
the delete waits until a round starts for another reason.
**The control on `main`:**
`NONE`.
The nearest is `a_leaving_whose_command_may_still_be_running_is_left_alone` (`worktree_removal_leavings_a_command_queues_again_tests.rs:226`),
which is the owner-may-be-running state,
not this one.
**The branch's own test** is `a_pending_delete_found_again_is_told_and_the_wakes_are_bounded`.
**Can a command reach it?**
Yes:
a service killed after claiming a delete leaves its record in `claimed`.
**What is lost?**
Nothing;
what waits is the delete of a renamed subvolume,
and it waits for ever if no other round runs.
**Has a real run met it?**
No record under `doc/` and none in the issues I read.
**The sentence,
and where it belongs:**
under the SPEC's paragraph on the removal that leaves a subvolume for the service,
and in the module doc of `worktree_removal_leavings_a_command_queues_again.rs`,
in these words:
"A delete the queue still holds is not woken again by a later command,
and a record a service claimed and did not finish waits for the next round of the queue;
`btrfs subvolume delete <that directory>` removes it by hand."

### With one attempt left and eight commands at once, the delete was queued again two to five times | ROUND

**The code path on `main`.**
`worktree_removal_leavings_a_command_queues_again.rs:377` `if leaving.tries >= MAX_TRIES {` compares a count that was read from the record,
and `note_the_attempt` (`worktree_removal_leaving_that_outlives_its_record.rs:461-478`) writes `leaving.tries.saturating_add(1)` back with no exclusion between the read and the write.
`MAX_TRIES` is three (`package/git-policy/cli/src/native/landing/service_work_kinds_and_a_wake.rs:85`).
Two commands at once therefore both read the same count,
both queue,
and both write the same next count.
**The control on `main`:**
`NONE` for the concurrent shape;
`a_leaving_whose_attempts_ran_out_names_the_directory_and_the_commands_that_end_it` (`worktree_removal_leavings_a_command_queues_again_tests.rs:345`) is one command at a time and asserts `"a leaving whose attempts are spent is not queued again"`.
**The branch's own tests** are `commands_at_once_ask_for_no_more_wakes_than_the_attempts_a_record_may_cost`,
`every_path_that_acts_on_a_leaving_stays_inside_the_attempt_budget` and `a_budget_held_by_commands_that_may_still_act_says_nothing_about_attempts` (`worktree_removal_leavings_no_record_names_tests.rs` on `5d4e355e36`).
**Can a command reach it?**
Yes:
several wrapper commands in one repository at once,
which this machine runs all day.
**What is lost?**
No file;
a queue item's attempts are spent two to five times over,
and the service runs destroys the budget said it would not.
**Has a real run met it?**
The issue records a measurement of 300 rounds with eight commands at once,
`main` queueing two to five times in 297 of them,
and the tip once in 298.
That is the issue's measurement,
not mine;
I built and ran nothing.
**The cheapest change:**
make the count and the queue one step,
a compare-and-swap on the leaving record or an exclusive create of the queue record that carries the attempt,
so a command that lost the race queues nothing.
**One control:**
eight commands at once with one attempt left queue the delete once,
on the shape of `commands_at_once_ask_for_no_more_wakes_than_the_attempts_a_record_may_cost`.

### A leaving whose record is lost is stranded with nothing said | SENTENCE

**The code path on `main`.**
The look reads records only (`worktree_removal_leavings_a_command_queues_again.rs:120-133`).
A directory of the leaving shape whose record is gone is found by nothing,
and the one state `main` reaches itself is a record it drops:
`worktree_removal_leavings_a_command_queues_again.rs:268-280` calls `forget_the_leaving` on a record it cannot use,
and `worktree_removal_leaving_that_outlives_its_record.rs:439-443` drops the `done` and `failed` records of the same delete.
A leftover of a release before `2026-11-14` is in the same state,
because that release wrote no leaving record:
the issue's own words are "a renamed subvolume no record names is deleted by the next command" for `fe6be8cc1b`.
**The control on `main`:**
`NONE`.
**The branch's own tests** are `a_settled_record_of_this_program_proves_the_leftover_of_an_earlier_release`,
`the_mark_this_program_sets_proves_a_leftover_and_another_id_proves_nothing` and `a_leftover_of_a_directory_whose_last_registration_went_is_found_through_the_place_its_removal_recorded`.
**Can a command reach it?**
Yes,
through the mangled-path route or an older release's leftover,
and no forcing beyond a kill.
**What is lost?**
No file:
the renamed subvolume keeps every byte.
The space it holds waits for ever,
and no line names it.
**Has a real run met it?**
No record under `doc/`.
A subvolume whose name has the leaving shape may stand on this machine now,
and I did not look:
`btrfs subvolume list` needs a privilege this run does not use.
**The sentence,
and where it belongs:**
`SPEC.md`'s paragraph on the removal that leaves a subvolume for the service,
and the module doc of `worktree_removal_leaving_that_outlives_its_record.rs`,
in these words:
"A renamed subvolume whose leaving record is lost is found by nothing,
and the space it holds stays until a person removes it;
`btrfs subvolume delete <that directory>` is the way,
and a directory of the leaving shape is no proof of what stands at it."

### An orphan whose directory holds no registration of the repository any more | KEPT

**The code path on `main`.**
The leaving is found by its record,
and the record holds the place and the id (`worktree_removal_leaving_that_outlives_its_record.rs:1-35`),
so a directory no registration mentions is still found while the record stands.
**The control on `main`** is `a_leaving_a_killed_removal_left_is_queued_again_by_the_next_command`,
which plants no registration for the place.
**Verdict `KEPT`:**
the state the issue says still had no owner is the state `main`'s record already covers,
and it is the state the branch's scan had to reach the hard way.

### A control judges its fixture's path and fails when the folder is named for a removal that refuses | ROUND

**The code path on `main`.**
`package/git-policy/cli/src/native/binary/binary_service_reference_lock_tests.rs:698-701` reads `!about_a_batch.contains("refus"),` with the words `"a commit that is kept and lands is not one that was refused: {logged}"`,
on a log whose every line names the repository by its path:
`let names_it: String = format!("in the repository at {}", repo.display());` at `:646`,
and the loop at `:656-663` requires every such line to contain it.
So a fixture standing under a folder whose name holds `refus` fails this control with a message about a commit it did not refuse.
**When it arrived:**
`2026-11-16T13:53:00-05:00` (`98629b3061`) is the branch that mends it;
on `main` the assertion arrived with its control,
twelve days or more before the issue (`git log --reverse -S'contains("refus")' -- .../binary_service_reference_lock_tests.rs`).
**The control on `main` for the state:**
the assertion itself,
`NONE` for its own name-sensitivity.
**The branch's own controls** are `without_the_paths` and its own controls (`text_without_the_paths_a_fixture_chose.rs` and its test on `98629b3061`),
asserting the words compared are the wrapper's alone.
**Can a command reach it?**
Yes:
a run whose scratch folder is named for the removal that refuses,
which is what `git worktree add` does for a branch named that way.
**What is lost?**
Nothing;
a real run went red for a name.
**Has a real run met it?**
The issue records it:
the control "fails when the scratch folder is named for a removal that refuses",
met by the integration pass of 2026-11-14.
**The cheapest change:**
compare the words with the fixture's own paths removed,
as `98629b3061` does in fifteen lines.
**One control:**
the same assertion under a planted path that holds `refus`.

### Four settle-command controls failed once beside another program with a relative `--journal` | ROUND

**The code path on `main`.**
`package/git-policy/cli/src/native/landing/earlier_service_process_start_arguments.rs:165` `Err(error) if absolute && error.kind() == std::io::ErrorKind::NotFound => {` settles a folder that is not there only for an absolute word;
a relative word whose named folder is gone falls to `:186-191` `Err(error) => {` / `return JournalWord::Unsure {`,
and the settle command then holds and changes nothing (`binary_service_tests.rs:823-831`:
"a process whose `--journal` folder does not" ...
"may be an earlier helper",
"Both are a refusal that changes nothing and leaves standard output empty").
**The control on `main`:**
`NONE` for that state.
**The branch's own control** is `the_settle_command_is_not_held_by_a_program_of_another_worktree_whose_relative_journal_folder_is_gone` (`b60102dea9`),
with `assert_eq!(settled.code, Some(0), "{stdout}{stderr}");` and `assert!(stdout.contains("finished batch 1"), "{stdout} (standard error: {stderr})");` **Can a command reach it?**
Yes:
any program of this account alive with a relative `--journal` whose folder went,
which the review of 2026-11-14 produced with a wrapper of its own.
**What is lost?**
Nothing;
`settle` refuses,
and running it again does not help while that program lives.
**Has a real run met it?**
The issue records four `service::the_settle_command_*` controls failing once for it.
**The cheapest change:**
drop the `absolute &&` at `earlier_service_process_start_arguments.rs:165`,
so a word whose folder is gone is compared by the path it names,
which `:153-159` already resolved in the program's own cwd (`names.process.join("cwd").join(spelled)`).
**One control:**
the branch's own control `the_settle_command_is_not_held_by_a_program_of_another_worktree_whose_relative_journal_folder_is_gone`.

## 5. Each branch and tip: what it alone holds

Every tip is on `origin` and none is merged (`git rev-list --count origin/main..origin/<branch>` gave each count).

- `5db8e64c00`,
  `fix/...-removal-refuses-a-worktree-a-process-works-in-and-logs-each-ignored-file-it-deletes`,
  33 ahead.
  Holds findings 1 to 4,
  and three behaviours no finding names:
  the same-group narrowing of the hidden-process gap,
  a process whose executable is inside the worktree keeping it (`a_process_running_a_program_from_the_worktree_keeps_it`),
  and the deletion record `worktree_removal_deletions.rs` with its own `begun` line.
  Everything else it carries is already reading `main`'s.
- `c878269337`,
  `integrate/...-pass-41-removal-refuses-a-worktree-a-process-works-in`,
  40 ahead.
  Holds the same findings as `5db8e64c00` and is its integration pass,
  whose two failing mount controls the issue records.
  It holds nothing the newer tip lacks except that pass's own merge record.
- `6195681670`,
  `fix/...-renamed-subvolume-of-a-removal-handed-over-is-never-left-with-no-owner`,
  17 ahead.
  Holds findings 14 and 15 and the mark on a leaving subvolume,
  and no finding `main` lacks that `5d4e355e36` also holds.
- `5d4e355e36`,
  `fix/...-says-true-words-about-its-attempts-and-its-scan-costs-nothing-per-entry`,
  22 ahead.
  Holds findings 10 and 15 to 17,
  and the four things the Sonnet review found on the first tip,
  mended.
  It is the newer tip of its pair and holds everything the pair mends.
- `b60102dea9`,
  `fix/...-settle-command-controls-pass-whatever-other-wrapper-programs-run-on-the-machine`,
  5 ahead.
  Holds finding 19 alone,
  and nothing else.
- `98629b3061`,
  `test/...-control-of-a-lock-held-commits-words-passes-whatever-the-fixture-path-is-named`,
  1 ahead.
  Holds finding 18 alone,
  and is held by issue 6385,
  which names it as one of three test-only branches.

So no tip is fully `KEPT` on `main`:
four of the six hold at least one finding `main` does not have,
and the two that hold none of the `ROUND` findings (the integration pass and the first renamed-subvolume tip) are superseded by their pair's newer tip.

## 6. My reading of the issue

**What a closing would have to show**,
finding by finding:
that `main` refuses a busy worktree on the typed route,
logs each entry a removal deletes,
keeps a nested worktree whatever its `HEAD` says and whatever bytes its path holds,
and that its own specification does not describe a guard it lacks.
`main` shows none of those,
so **the issue is not closed by what `main` does now**,
and the routing round's verdict does not stand.

What a closing could show,
and does not need the branches for:
findings 5 to 7 and 9 and 11 to 13 and 17 are already `main`'s,
and they are eight of nineteen.
Two of them rest on controls older than the issue and on the code,
which is the reading this table made.

The label `blockedBy:owner-decision` no longer names an open question:
the question is answered at `SPEC.md:7748` and recorded,
so the label is stale in that half.
The other label,
`blockedBy:zfs-route`,
is not this table's subject.

The issue's own "What would settle it" lists four things,
and this table can speak to three:
two of them,
the owner's question and the superseded tips,
are answered in findings 8 and 5;
the settle-command controls branch holds finding 19 alone;
and merging "the newest branch of each pair" would carry findings 1 to 4 and 15 to 17 into `main`,
of which 16's sentence and findings 5 to 7 and 9 and 11 to 14 and 17 are not owed by any `ROUND` here.
A merge is the owner's decision and not this table's.
