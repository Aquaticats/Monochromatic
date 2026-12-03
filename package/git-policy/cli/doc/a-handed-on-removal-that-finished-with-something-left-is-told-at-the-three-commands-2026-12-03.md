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
each kept log listed with the run.

(pending:
filled after the red runs)

## 6. The state between the hand-over and the record

The command is ended after it handed the removal on and before it wrote the record:
a person sees nothing at the three commands,
and nothing is lost,
because the child writes the whole record when it finishes,
and the report,
the receipt and the lines stand in the record home either way;
a child that never finishes leaves the plan standing,
so the plan's own reader speaks.

## 7. The README and the SPEC

(pending)

## 8. The stale comment

`removal_completion.rs:187`'s comment said the refusals were made "by the same arm's `before_the_clone_leaves_its_slot`",
a method C5 removed.
It now says `the_read_and_its_refusals_before_the_locks_answer`,
which is the arm method that makes them (`the_holders_the_arm_ends_before_the_plan.rs:434`,
over `the_refusals_of_one_read`).

## 9. The size budget

(pending)

## 10. Runs, suite counts and exit statuses

(pending)

## 11. Files touched, and why

(pending)

## 12. Not verified, choices, and what was not run

(pending)
