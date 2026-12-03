# Round C7: a handed-on removal that finished with something left is told at the three commands that name its slot

Unapproved and non-final.
The owner declares completion.
Round C7 of the unmount build plan (`doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md`),
as the plan's hand note of `2026-12-02T19:04:24-05:00` narrows it:
no removal is handed on before its plan since the owner's answer of 2026-12-02,
so the half of the round for a start that stopped before any plan has no subject and is not built,
and what stays is the owner's answer of `2026-12-01T08:32:17-05:00`,
"Only when work is left (Recommended)",
for the child after the plan,
with the clause for a forced act's lines file that stands and cannot be read beside it.
This file is not committed.

Worktree `.claude/worktrees/pi-git-policy-cli-a-handed-on-removal-that-finished-with-something-left-to-do-is-told-at-the-three-commands-that-name-its-slot`,
branch `feat/git-policy-cli-a-handed-on-removal-that-finished-with-something-left-to-do-is-told-at-the-three-commands-that-name-its-slot`,
made from `main`.

## 1. Every statement of the plan's section and of this brief that no longer holds

Read against `main` as this worktree holds it,
at `b3cd68a4ea` before the round's first edit.

- The plan cites the reader's start as `the_failed_acts_receipt_line.rs:200`.
  The file is `package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/the_failed_acts_receipt_line.rs` and the binding's read is at `:228` (`read_the_recorded_binding(ask.common_dir, ask.slot)` on `:228`),
  not `:200`,
  which is inside the sentence-building arm.
- The plan says "a finished removal removes that binding (`removal_report.rs:229-232`)".
  `removal_report.rs:229-232` is the report's own printed line about the plan,
  its binding and the two inventories,
  not the removal.
  What removes the binding is `worktree_clone_removal_proof_and_plan/removal_records_end.rs::remove_the_removal_records` (`:111`),
  whose loop at `:137-152` unlinks the two inventories and the binding,
  and the report's `records.plan_removed` is what says so (`removal_report.rs:232`).
- The plan says the report "has no such flag today" over `removal_report.rs:157-260`.
  It has one since this round:
  `TheRemovalDone::names_something_a_person_has_to_do` (`removal_report.rs:324`),
  and `removal_report.rs:157-260` is now the `lines()` body that method reads and changes nothing of.
- The plan names `add_plan_stop.rs` as where the add could print the line.
  It cannot:
  that file's `refuse_while_a_plan_stands` runs only to refuse a standing plan,
  and a removal that finished removed its plan,
  so no plan stands at the add that follows.
  The add's line belongs at the served add's own tail,
  which is `worktree_clone_add_route/add_route_run.rs::run_the_route`.
- The plan says the finish pass's place for the line "does hold,
  because it runs before every forwarded command (`pass_over_the_plans.rs:7`)".
  The pass does run before every forwarded command (`pass_over_the_plans.rs:5-7`),
  but it reads plans,
  and the state this round is about has no plan:
  the owner's answer names three commands,
  not every forwarded command.
- The plan's sentence about reusing the existing sentence cites `the_failed_acts_receipt_sentence.rs:170` for the words "The destruction plan that still stands is what this line is read from".
  Those words are at `:228` in that file's one `format!`.
- The plan's "Its rule that the reader stores nothing holds only while a plan is the state (`the_failed_acts_receipt_line.rs:18-22`)" holds:
  `:18-22` is still that paragraph.
- The plan's "Must not touch:
  `the_start_before_the_plan.rs`,
  whose record shape it reads" has no subject:
  no file of that name stands anywhere in the tree (`rg --files package/git-policy/cli/src/native | rg start_before` prints nothing).
  The pre-plan hand-over's other machinery is gone too:
  C4 removed `the_place_of_the_act_before_the_plan` (`rg -n the_place_of_the_act_before_the_plan package/git-policy/cli/src` prints nothing).
- The plan's controls for a "stopped start" at four commands,
  its "what ends a stopped start's line",
  and its two paragraphs about a pre-plan start stopping before or after the unmount have no subject by the hand note,
  and are not built.
- The brief says the stale comment of `removal_completion.rs` "near line 187" still names `before_the_clone_leaves_its_slot`.
  It did,
  at `:187`,
  and it said `the_read_and_its_refusals_before_the_locks_answer` does not exist;
  that method is `the_refusals_before_the_clone_leaves_its_slot.rs::the_refusals_of_one_read` (`:120`),
  asked through `the_holders_the_arm_ends_before_the_plan.rs::the_read_and_its_refusals_before_the_locks_answer` (`:434`).
  The comment now names the latter.
- Everything else the brief states about the source held:
  a removal is handed on in `worktree_clone_forced_removal/the_childs_act.rs::detach_the_act` (`:131`),
  whose line is `the_line_naming_a_child` (`:269`) and `the_line_naming_a_child_that_may_be_running` (`:340`),
  behind round E3's sentence in `removal_completion.rs::the_hand_over_naming_what_force_did` (`:260`);
  the child's report is kept by round B5 in `worktree_clone_forced_removal/the_childs_act.rs:670` (`request.rest.the_report_of_the_rest()`) and filed in the forced act's lines file;
  the child finishes in `worktree_clone_removal_proof_and_plan/removal_completion.rs::make_the_rest`;
  and the three commands are `git worktree add <slot>` (`worktree_clone_add_route/add_route_run.rs::run_the_route`),
  `cancel-worktree-removal` (`worktree_clone_cancel_and_settle_commands/a_cancel_command_answered.rs`) and `settle-worktree-clone-record` (`worktree_clone_cancel_and_settle_commands/a_settling_command_answered.rs`),
  the last two through one seam,
  `the_receipt_of_a_failed_act_a_word_says.rs::the_failed_acts_line_a_word_says`.

## 2. The record

One small file per handed-on removal,
keyed by the slot's name,
in the folder a command already reads a slot's traces from:
`<common Git directory>/monochromatic-git-policy-cli/worktree-clones/v1/forced-acts/<slot>.handed-on-removal` (`the_record_of_a_handed_on_removal.rs::the_record_path`,
whose folder is `forced_act_traces.rs`'s `FORCED_ACTS_FOLDER`,
now named once through `ForcedActTraces::folder`).
It is written as a private file (`0600` inside the `0700` folder) by `replace_private_file`,
staged beside the name and published by one rename,
so a reader meets one whole record or the one that stood there.

Its grammar is four lines,
the fourth optional (`a_finished_removal_whose_report_names_work_is_a_line_naming_the_lines_file`'s fixture and `a_record_read_back_holds_what_its_writer_wrote`):

```text
handed-on-removal v1
slot <the slot's name>
clone <the clone's GUID>
finished <the clock's own time> names-work|nothing-to-do
```

- The command writes it when it hands the removal on (`removal_act_the_order_asks_for.rs`,
  the arm that answers `TheActWentToAChildOfItsOwnSession`),
  without the finish line.
- The child adds the finish when its rest finished (`removal_completion.rs::make_the_rest`,
  `write_the_finished_record(... done.names_something_a_person_has_to_do())`),
  writing the whole record rather than reading and rewriting it,
  because it may finish before the command's own write lands and a finish added to a record that does not stand would be lost.
  A rest that stopped writes no finish:
  the plan still stands,
  and the reader keyed on the plan already speaks (`the_failed_acts_receipt_line.rs`).
- What bounds the count:
  one file per slot name.
  A later hand-over of the same name replaces it,
  the add of that slot removes it (`end_the_record`,
  called at the served add's tail),
  and a slot name is bounded by the add route's own rule (`slot_of` refuses a word with a separator,
  a leading dot,
  a space or a control character).
  So the bound is the slot names whose handed-on removal finished since that name was last added,
  and no folder of unrelated entries grows.
- A record a command cannot read is said to be so and stops nothing:
  `the_line_of_a_handed_on_removal` answers one line naming the file and the reader's own reason (`a_record_that_stands_and_cannot_be_read_is_named_with_the_readers_reason`),
  because such a file may be the only thing that says work is left,
  and silence would hide exactly what this round exists to tell.
- A file whose slot disagrees with the name it is filed under is refused (`a_record_file_the_slot_does_not_match_is_refused`),
  and a word that is no plain slot name names no file of this folder at all (`is_a_plain_slot_name`,
  over the route's own `slot_of`).
- A record whose clone is not the slot's clone is not this slot's work:
  the reader compares the record's GUID with the binding's `cloneGuid` where a binding stands (`a_record_of_another_clone_is_not_read_as_this_slots`),
  and a slot with no binding is one whose removal took it,
  so the record is the only trace that slot has.
  A binding that stands and cannot be read proves neither clone,
  so the record is read as this slot's there,
  because the line names the report's file and silence is the worse answer.
- The add therefore reads the record **before** it writes the binding of the clone it fills (`add_route_run.rs`,
  above `open_or_create_home`),
  and ends it after its last step that can refuse:
  a read after that write would see a slot whose clone is not the record's and would say nothing.

## 3. The line

One sentence,
printed from one place (`the_record_of_a_handed_on_removal.rs::the_line_of_a_removal_that_left_work`),
and quoted here from `a_finished_removal_whose_report_names_work_is_a_line_naming_the_lines_file`:

```text
the removal of the slot `a-slot-a-hand-over-left`, which went on in a new program, finished, and its report names something still to do: read <forced-acts folder>/7828944690444299989.forced-act-lines, the file that program kept the removal's report in. Nothing was written, moved or rewritten to say this line.
```

`git worktree add <slot>` prints it among the add's own lines and goes on,
`cancel-worktree-removal <slot>` and `settle-worktree-clone-record` print it before they run,
in front of their own words (`the_receipt_of_a_failed_act_a_word_says.rs`).
A finish whose report names nothing prints nothing at any of them,
and so does a slot whose removal has not finished.
The record ends when that slot is added again.

## 4. The clause for a lines file that stands and cannot be read

`the_failed_acts_receipt_sentence.rs` now takes the read's three answers (`TheActsLines`):
no file,
the lines,
and a file that stands and could not be read.
The third says so with the reader's own reason,
which names the file,
and the sentence no longer says the act filed none.
Quoted from `the_failed_acts_receipt_line_tests.rs::a_lines_file_that_cannot_be_read_is_named_with_the_readers_reason`'s own assertion:
the line holds `could not be read` and the lines file's path,
and it does not hold `filed no lines of its own`.

## 5. Controls

Reds were shown by kept patches on the final tree,
each patch putting the old behaviour back,
and each kept log is named with the run.
Every green below is the same control passing on the tree without its patch.

- A finished removal whose report names nothing to do prints nothing at the three commands:
  `the_record_of_a_handed_on_removal::tests::a_finished_removal_whose_report_names_nothing_prints_nothing` and `removal_completion_forced_arm::a_handed_on_removal_that_left_nothing_prints_nothing_and_ends_at_the_add`.
  Red under the patch that answered a line for every finished record (`keep/red-5-nothing-to-do.log`:
  1 test run,
  0 passed,
  1 failed).
- A report that names a snapshot not destroyed,
  a blocked origin cleanup or a claim not released prints one line naming the report's file,
  and the add goes on:
  `removal_completion_forced_arm::a_handed_on_removal_that_left_work_is_a_line_at_the_three_commands` (a real detach over the B5 pool,
  whose child finished,
  read at the record and at the two words),
  `removal_report::tests::each_line_the_report_owes_a_person_counts`,
  and `the_record_of_a_handed_on_removal::tests::a_finished_removal_whose_report_names_work_is_a_line_naming_the_lines_file`.
  Red under two patches:
  the reader's line answered nothing (`keep/red-1-line-and-clause.log`:
  25 filtered,
  12 ran,
  10 passed,
  2 failed,
  one of them this control),
  and the judgement answered false for every report (`keep/red-4-judgement-second-call.log`:
  1 test run,
  0 passed,
  1 failed).
- A record of another clone is not read as this slot's:
  `the_record_of_a_handed_on_removal::tests::a_record_of_another_clone_is_not_read_as_this_slots`.
  Red under the patch that read every record as this slot's (`keep/red-3-another-clone.log`:
  1 test run,
  0 passed,
  1 failed).
- A slot added again has its record removed:
  `the_record_of_a_handed_on_removal::tests::a_slot_added_again_has_its_record_removed` (and the end-to-end control above removes it too).
  Red under the patch that never unlinked the record (`keep/red-2-record-end.log`:
  1 test run,
  0 passed,
  1 failed).
- A lines file that stands and cannot be read is named with the reader's reason,
  and the sentence no longer says the act filed none:
  `the_failed_acts_receipt_line::tests::a_lines_file_that_cannot_be_read_is_named_with_the_readers_reason`.
  Red under the patch that put the old answer back (`keep/red-1-line-and-clause.log`:
  the other of its 2 failures).
- The two management words print the record's line and then silence:
  `the_receipt_of_a_failed_act_a_word_says::tests::a_word_says_what_a_handed_on_removal_left_and_nothing_after_a_clean_finish`.
  Its red is the same reader patch as the first control (`keep/red-1-line-and-clause.log`).

The first red call was killed by hand after 10 seconds (`keep/red-4-judgement.log`,
kept,
named),
and the same call was run again under its own name.

## 7. The README and the SPEC

Both said nothing about a handed-on removal that finished,
so what they now say is quoted here from the branch.

README,
in the passage a person reads about what the detached child leaves (`:3359` onwards):

```text
A removal that went on in that child and finished says what it left in a record of its own,
because its own report is kept in the lines file and the binding the receipt's reader starts from is gone
(`src/native/worktree_clone_removal_proof_and_plan/the_record_of_a_handed_on_removal.rs`).
The command writes one small record when it hands the removal on,
under the slot's name in the same `forced-acts` folder,
and the child adds, before it ends,
whether the report it kept names something a person still has to act on,
read from the report's own fields
(`src/native/worktree_clone_removal_proof_and_plan/removal_report.rs`,
`TheRemovalDone::names_something_a_person_has_to_do`)
and changing no printed line of the report.
Three commands print that as one line naming the slot and the file the report stands in,
and each goes on: ...
```

SPEC,
in the same place (`:7926` onwards of the passage on a failure in that child),
says:

```text
A removal that went on in that child and finished is named by a record of its own,
because its report is kept in the lines file and the binding the receipt's reader starts from is gone
(`src/native/worktree_clone_removal_proof_and_plan/the_record_of_a_handed_on_removal.rs`).
...
A record that stands and cannot be read is said to be so,
with the file and the reader's own reason,
and stops nothing,
because such a file may be the only thing that says work is left.
What a report names a person has to act on is a snapshot the plan recorded and this run did not destroy, ...
```

and both the README and the SPEC now leave true the sentence that the act's receipt's line is what a person reads about a failed act,
which this round did not change.

## 8. The stale comment

Done,
as section 1's last point says.

## 9. The size budget

Against `main` at `b3cd68a4ea`,
`git diff --numstat`,
outside test files:
1111 lines added and 22 removed,
of which Rust is 1037 added and 22 removed (`the_record_of_a_handed_on_removal.rs` 709 added,
`removal_report.rs` 98,
`add_route_run.rs` 39,
`the_failed_acts_receipt_sentence.rs` 49,
`removal_act_the_order_asks_for.rs` 34,
`the_receipt_of_a_failed_act_a_word_says.rs` 26,
`removal_completion.rs` 25,
`forced_act_traces.rs` 16,
`the_failed_acts_receipt_line.rs` 36,
`mod.rs` 5,
the published-names list 1),
the README 27 and the SPEC 46 are prose.
Test files:
717 added and 6 removed.
By `tokei`'s code lines outside test files:
1310 before,
1702 after,
so 392 added.
Measured after the merge of `origin/main` at `221d5fd831`,
which changed nothing under `package/git-policy/cli/src/native` outside other files.

What was cut and what was refactored:
- The seam function first written in `add_plan_stop.rs` was cut:
  the add has to read the record before it writes the binding of the clone it fills,
  and `refuse_while_a_plan_stands` runs after the preflight,
  so the function could not do that,
  and the read and the end live in `add_route_run.rs` instead (net zero,
  `add_plan_stop.rs` is not in the diff).
- `ForcedActTraces::directory()` now answers `self.folder()`,
  so the folder's name is read once.
- The two words ask one function for the record's line and the receipt's line,
  so a slot's two possible lines cannot be spelled or ordered two ways.
- `is_a_plain_slot_name` asks the add route's own `slot_of` rather than restating what a slot name may hold,
  so the record's file name and the route's own key cannot drift apart.
- `is_this_slots_clone` reads the same binding reader the add's own record uses.
- Nothing of the existing reader was cut for the kind of hand-over that is gone,
  because none of it exists:
  the reader is keyed on a standing plan,
  which a child that stopped still leaves,
  and the pre-plan half's machinery (`the_start_before_the_plan.rs`,
  `the_place_of_the_act_before_the_plan`) was removed by rounds C3 and C4 (`rg` for both prints nothing).

## 10. Runs, suite counts and exit statuses

Every call was made from the repository's top level with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex` and the machine `ze-r1`,
each under a `timeout` of its own (3,
000 seconds for a build or a test call,
900 for the destroy),
and each log is in this run's `keep/`.

- `native:rented:check`:
  `keep/first-check-compile-failure.log` is kept and named,
  a compile error in this round's own test (it passed a `TheSlotsReceiptLine` where the words' seam takes a `TheSlotAWordReads`),
  mended in the same step;
  `keep/check-before-the-merge.log` exit 0;
  `keep/final-check.log` on the merged tree,
  exit 0 (`Finished dev profile ... in 34.41s`).
- `native:rented:clippy`:
  `keep/clippy-before-the-merge.log` exit 0;
  `keep/final-clippy.log` is kept and named:
  21 findings,
  all `clippy::shadow_unrelated` or `clippy::err_expect` in this round's own bindings (the record's parse and the words' match arms,
  and nine shadowed `done` values in the report's controls,
  which became one helper,
  `a_finished_removal_with`);
  `keep/final-clippy-2.log` is kept too:
  one more shadowed `said` in the forced-arm control;
  `keep/final-clippy-3.log` exit 0,
  `Finished dev profile ... in 1m 36s`.
- `native:rented:test` with this round's filters on the tree before the merge:
  `keep/green-before-the-merge.log`,
  115 tests run,
  115 passed,
  0 failed,
  12,
  190 skipped.
- `native:rented:test` on the merged tree,
  with the same filters and `source_guard` added (the whole module,
  as the package's guide asks of a round that changes Rust under `src/native`):
  `keep/final-test.log`,
  386 tests run,
  386 passed,
  0 failed,
  11,
  922 skipped.
- `mise run //package/git-policy/cli:format:rust -- --check`:
  exit 0.
- `monochromatic-lint` over every file this round changed:
  `keep/linter-on-changed-files.log` is the first sweep (exit 2),
  and the findings on the lines this round wrote were mended until none stood;
  `keep/linter-on-changed-files-final.log` and `keep/linter-on-changed-files-final-2.log` are the same sweep on the final tree,
  the second after this page's last edit.
  What still stands is on `main`'s lines:
  `rust/folder-uses-links` in the `invocation`,
  `worktree_clone_cancel_and_settle_commands` and `worktree_clone_forced_removal` folders,
  `rust/file-order-in-folder` in `subvolume_what_a_deletion_keeps.rs`,
  and `markdown/semantic-line-breaks` rows in `removal_completion_forced_arm_tests.rs`,
  `README.md`,
  `SPEC.md` and `the_failed_acts_receipt_line.rs`.
  The last of those,
  at `:160`,
  is on `main`'s line in a file this round touches and is mended here.
- `keep/red-*.log` are the five red runs of section 5,
  and `keep/red-4-judgement.log` is the first red call that was killed by hand,
  kept and named.
- Every machine call ended with its own memory line and the destroy line;
  the machine was destroyed once all runs were done:
  `keep/final-destroy.log`.
  `mise exec -- mvm --backend ovh list --prefix ze-` answers no machine of this round's prefix:
  `keep/final-listing.log`,
  whose counts are the only thing quoted here.
- The branch's privacy scan and its branch scan are the merge owner's;
  this page names no machine,
  no address and no identifier of one.

## 11. Files touched, and why

Release code (11 files):
- `the_record_of_a_handed_on_removal.rs` (new):
  the record's path,
  grammar,
  two writes,
  end,
  the reader's line,
  the unreadable-record line,
  and the slot-name guard.
- `mod.rs`:
  declares it and lists it among the folder's files.
- `forced_act_traces.rs`:
  `folder()`,
  so the record's folder is one rule.
- `removal_report.rs`:
  `TheRemovalDone::names_something_a_person_has_to_do`.
- `removal_completion.rs`:
  the child's finish write in `make_the_rest`,
  and the stale comment.
- `removal_act_the_order_asks_for.rs`:
  the command's hand-over write and the clause for a write that failed.
- `the_failed_acts_receipt_line.rs`:
  hands the lines read's three answers to the sentence,
  and mends `main`'s one doc break at `:160`.
- `the_failed_acts_receipt_sentence.rs`:
  `TheActsLines` and the unreadable-lines clause.
- `add_route_run.rs`:
  reads the record before the binding write,
  prints its line and ends it at the served tail.
- `the_receipt_of_a_failed_act_a_word_says.rs`:
  the two words answer the record's line too.
- `items_nameable_from_outside_release.txt`:
  the line the new published method needs.
  Prose:
  `README.md`,
  `SPEC.md`,
  and this page.
  Tests (6 files):
  `the_record_of_a_handed_on_removal_tests.rs` (new,
  10 controls),
  `removal_report_tests.rs` (2),
  `removal_completion_forced_arm_tests.rs` (2),
  `the_failed_acts_receipt_line_tests.rs` (1),
  `the_failed_acts_receipt_sentence_tests.rs` (the `TheActsLines` shape),
  `the_receipt_of_a_failed_act_a_word_says_tests.rs` (1).
  Not touched,
  as the brief says:
  `removal_entry.rs`,
  `removal_resume.rs`,
  `a_stops_first_act.rs`,
  the bound on the wait for the child,
  the child's order of work,
  and what the cancel command does to a plan.

## 12. Not verified, choices, and what was not run

Not verified:
- The add's own wiring has no control:
  a served add needs a ZFS pool,
  which this workstation may not open and the rented machine has not.
  What is controlled is the record's reader and `end_the_record` (section 5),
  and the wiring is one read above `open_or_create_home` and one call at the served tail.
- The command's hand-over write is not observable once the child has finished,
  because the child's write lands last;
  only `write_the_handed_on_record` and the child's write are controlled.
- The clause for a hand-over whose record could not be written has no control.
- The child writes the record before it files the lines file,
  so a child killed in that window leaves a record naming a report that is not there yet;
  the same window already loses the report,
  which is round B5's shape and not this round's.
- No guest arm,
  no whole-library run,
  no executable-target run:
  the binary target names none of this code.

Choices this brief did not decide,
each with the way not taken and its cost:
- The line's words (section 3).
  The way not taken:
  the decision's example verbatim,
  which names `<record home>/forced-acts/<clone GUID>.forced-act-lines` as a path to derive;
  the taken line prints the path itself,
  so nothing is derived.
- The record's folder:
  the same `forced-acts` folder.
  The way not taken:
  a folder of its own,
  which the wrapper's record home's listing readers (`record_name_of`,
  `holds_a_record`,
  doctor) would have had to learn to skip;
  the taken way costs one sentence in `forced_act_traces.rs`'s doc,
  which said two files stand there per clone.
- What counts as work left (section 2's field list).
  The way not taken:
  counting `holder_reads_unfinished` too,
  which the owner's answer of 2026-12-01 accepts as a residual and the report's own line states;
  the taken way keeps a clean finish silent.
- A record that stands and cannot be read prints a line.
  The way not taken:
  silence,
  which is what a reader with nothing to say answers;
  the taken way can print a line about a file a person damaged,
  which is said to stop nothing.
- The child writes the whole record rather than reading and adding to the command's.
  The way not taken:
  a read-modify-write,
  which loses the finish when the child finishes before the command's write lands.
- The add reads the record before it writes the binding.
  The way not taken:
  reading it at the tail,
  which would find the binding naming the new clone and answer nothing.

What was not run and why:
- no whole-library run and no executable-target run (section 12's first point);
- no ZFS guest arm:
  a record's write and read need no pool,
  and the detach control runs on the rented machine;
- no release and no workflow dispatch.
