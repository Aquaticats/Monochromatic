# Issue 6821: the weighing names each task of a holder namespace that it could not read

Round started 2026-12-01T12:23:30-05:00 (`date --iso-8601=seconds`).
Unapproved and non-final.
Only the owner declares work complete.
No independent review has been made of this round:
nothing here is reviewed by another vendor's model,
and this round's own second pass would be the same vendor's.

This is the round for finding L6 of
`package/git-policy/cli/doc/where-each-low-finding-of-the-two-reads-of-0.6.1-alpha.59-went.md`,
under "The part about the removal and what ends processes",
which is issue 6821:
a task of a holder namespace whose mount-namespace link or whose control-group line
the kernel refuses to show the wrapper is skipped by the act's weighing,
and no sentence says a task was skipped.

The mend is not the one the issue's "What done would look like" proposes.
A gate read put three options to the owner,
the project took the second with the owner's veto open
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Four Low findings of the forced removal:
what the session takes after a gate read,
with the owner's veto open",
commit `8dfd4134b0`),
and step 3 of this record quotes it.

How to read a claim about behaviour here:
"run" means a command of this round printed it and the command is named beside it,
"source" means the file and line named beside it,
and a stand-in is named where it stands in for a program's output.

## Step 0: the base

- `origin/main` at `d6b04d692670efb396c3e1eae8c94af280231c1c` (`2026-12-01T12:16:00-05:00`),
  fetched and merged into the branch at 2026-12-01T12:24:14-05:00.
  The work now rests on `origin/main` at
  `55c2a23fe1` (`2026-12-01T14:55:36-05:00`),
  merged as `ece3a486ab`,
  and the two merges are named at the end of this record.
- The branch is `fix/git-policy-cli-issue-6821-...`,
  made from `main` at `5e35ea1240`,
  which is the tree every line number in step 1 was read on.
- These files of the finding are unchanged between `5e35ea1240` and `d6b04d6926`:
  `the_tasks_the_act_weighs.rs`,
  `the_tasks_a_holder_namespace_has.rs`,
  `the_live_process_table.rs`,
  `the_act_the_removal_asks_for.rs` and `the_weighing_the_act_makes.rs`
  (`git diff --stat 5e35ea1240 d6b04d6926 -- <the five>` answers nothing).

## Step 1: does the finding hold on `main`

It holds,
read from the source and shown red by a control (step 5 keeps the log).

The two skips,
on the tree this round started from
(`package/git-policy/cli/src/native/worktree_clone_forced_removal/the_tasks_the_act_weighs.rs`):

- lines 284-287:
  the act's own read of the task's namespace link,
  `let now: String = match namespaces.the_namespace_of(task.as_path()) { Ok(now) => now, Err(_ended) => continue };`
  - the error is bound to `_ended`,
    so every refusal is read as a task that ended;
- lines 315-317:
  the same for the control-group line,
  `let Ok(line) = namespaces.the_control_group_line_of(task.as_path()) else { continue; };`
  - a line that could not be read and a line that printed no unified control-group line both leave `continue`.

The cause the gate read gives is the trait's error type,
and it holds:
`the_tasks_a_holder_namespace_has.rs:225-240` declares `the_namespace_of` as
`Result<String, String>`,
whose own doc says the refusal "is a blind spot rather than a task that has gone:
the act's weighing skips the task rather than refusing on this answer,
so a holder it could not read stays where it is and no sentence names it";
`the_control_group_line_of` is `Result<String, String>` at `:242-249`.
`the_live_process_table.rs:158-182` builds both answers as a formatted `String`,
in which the kernel's `ENOENT`/`ESRCH` are indistinguishable from `EACCES`,
although the same file already tells them apart for the hold reads
(`is_a_task_that_ended`,
`:223-235`,
which `why_this_task_holds` uses at `:109`,
`:123`,
`:137`).

Its two neighbours in the same function refuse,
which is what makes the two skips a hole
rather than a policy:
a record that cannot be read (`:258-275`) and a read of what a task holds that is refused (`:297-306`)
both end the act with `cannot_end`.

What the issue's own section says about how it was established:
the finding was read from the source and not run
(`package/git-policy/cli/doc/second-pass-read-of-0.6.1-alpha.59-of-2026-12-01-the-removal-and-what-ends-processes.md`),
and this round confirms that reading line by line above.

### The reader's statements that do not hold on this base

Every statement of the gate read's section on issue 6821 was checked against `5e35ea1240`
(`package/git-policy/cli/doc/gate-read-of-2026-12-01-five-low-findings-that-would-change-what-the-forced-removal-refuses-ends-or-destroys.md`,
"Issue 6821:
the weighing skips a task whose namespace link or control-group line it cannot read",
and its second part's section on the same issue):

- `the_tasks_the_act_weighs.rs:283-287` is `:284-287` here (`:283` is the comment's ellipsis line);
  `:315-317` is right;
  the blind record is `:258-275` and the unreadable hold `:297-306`,
  where the reader says `:262-270` and `:296-306`
  (the first names the record's two answer arms and not its `cannot_end` call).
- The trait's doc it quotes at `the_tasks_a_holder_namespace_has.rs:233-240`
  stands at `:225-240` on this base,
  and its words are as quoted.
- `the_live_process_table.rs:158-180` is `:158-182` here (`:167` and `:168` split the two functions,
  and `:182` closes the second).
- The specification passage it cites as `SPEC.md:7216-7235` is `:7234-7266` on this base
  (the reader said the README and SPEC lines of its first section are 16 and 25 less than on `5d467937d5`;
  the base has moved further).
- Everything else it states about these two skips held word for word,
  including that `the_processes_of`,
  `is_locked` and `why_this_task_holds` are untouched by them.

One statement of its first section does not hold as a statement about behaviour,
and the second part already withdrew the verdict that rested on it:
"the removal goes on as today and nothing names the process" is true of the two skips only where
the namespace holds another task the act weighed.
Where the refused task is the only task of its namespace,
the act's post-plan read refuses at the namespace's own empty check
(`the_tasks_the_act_weighs.rs:362-378`,
"no task of that namespace is shown to hold it"),
so a sentence is printed there,
and it names no refused read.
This round keeps that refusal exactly as it is (step 3) and its control states the state it mends,
which is the one the issue names.

## Step 2: what decides the mend

Searched `doc/decision/` and `doc/planning/` for the words of the finding and for the names of the files this round changes,
from the worktree,

```sh
rg -n "<the words>" doc/decision/ doc/planning/
```

with one search I know must hit,
first:

- `cannot enter or read a holder`,
  the acceptance's own words:
  one decision hit,
  `doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:35`,
  plus three planning pages about the same acceptance.
  The search reaches what I know is there.
- `weighs a task`:
  nothing.
- `skips a task`:
  one hit,
  and it is the record that takes this mend,
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5793`.
- `could not be weighed`:
  nothing.
- `namespace link`:
  eight pages.
  The only decision hits are the owner record's `:5585` (the 6820 question's own description of the SPEC,
  about the scan's residual) and its `:5793`.
  The planning hits are the scan's residual (`cli-git-zfs-two-forces-and-the-holders-an-account-cannot-see.md:212`,
  `:483`,
  `:733`,
  `:738`,
  `:843`) and the design's line that a wrapper cannot read another account's namespace link
  (`cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:530`).
  None of them says what the act's weighing does with a task of a namespace it did name.
- `control-group line`:
  six pages,
  25 lines.
  The decision hits are the owner record's `:5585`,
  `:5793` and one more;
  the design's 17 lines are about the command's own line and the never-end set
  (`cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:607`,
  `:978`,
  `:1049`,
  `:2115`,
  `:2207`),
  not about a task's line the act cannot read.
- `the_tasks_the_act_weighs`:
  the rounds plan (9 lines) and its evidence file;
  no decision names it.
- `the_live_process_table`:
  two lines,
  both in the rounds plan (round C1's "must not touch").
- `the_tasks_a_holder_namespace_has`:
  the rounds plan's rounds C1 and C2.

The package's own words on the behaviour,
read whole where they decide:

- `SPEC.md:7164-7172` lists the refusals the read before the unmount makes and
  `:7254-7263` the act's own list,
  and neither lists these two skips.
- `SPEC.md:7252-7253` is the sentence that makes a task a holder only where
  "its control-group line is read,
  because a task whose group is unknown could be one the removal spares",
  which stays true after this mend:
  the task is still not a holder,
  and now the report says so.
- `README.md:2946-2955` and `:2970-2975` say the same in the person's words,
  with the four conditions at `:2982-2991`.
- `README.md:2999-3005` and `SPEC.md:7272-7278` say where an ending's two lines stand:
  in the removal's report where the act stays in the command,
  and in the lines file the detached child files.

The record that decides the mend,
quoted from the file with its heading
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5792-5800`):

<!-- quote-block: doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5792-5800 -->
```text
Issue 6821,
the weighing skips a task whose namespace link or control-group line it cannot read.
Here the reader's second verdict is to ask,
and it recommends stopping the removal.
The session takes the reader's option B instead:
the removal goes on as it does today,
the process it could not weigh is not signalled,
and the report gains a line that names it,
the file the kernel refused and the kernel's answer.
```

and what the reader's page says that option means,
where the record points at it
(`package/git-policy/cli/doc/gate-read-of-2026-12-01-five-low-findings-that-would-change-what-the-forced-removal-refuses-ends-or-destroys.md:1000-1001`,
under "What a round would build after the answer"):

<!-- quote-block: package/git-policy/cli/doc/gate-read-of-2026-12-01-five-low-findings-that-would-change-what-the-forced-removal-refuses-ends-or-destroys.md:1000-1001 -->
```text
- B: the same carrying, then a line in the report instead of the refusal.
  Controls: the skipped process is named in the report, is not signalled, and the removal goes on.
```

## Step 3: what the record leaves undecided, and what this round does not change

The record decides the shape and leaves these to the round,
which chose as follows.
None of them changes what the tool refuses,
ends,
destroys,
deletes or sends.

- **The empty-namespace refusal stays as it is.**
  Where the refused task is the only task of its namespace,
  the act's post-plan read still refuses with
  "no task of that namespace is shown to hold it"
  (`the_tasks_the_act_weighs.rs:362-378`),
  exactly as it does today,
  and no line is printed because a refusal is not a report.
  The way not taken is to let a task that could not be weighed keep its namespace from being called empty,
  which would turn today's refusal into going on and would be a change to what the tool refuses.
- **The sentence's words are the round's**,
  as the reader says they are.
  They follow the report's own style and name the process,
  the file and the kernel's answer.
- **One line per task,
  not a count.**
  The record says "a line that names it,
  the file ... and the kernel's answer",
  so each task the act could not weigh gets its own line;
  the shape the report uses for unfinished scan reads,
  one count,
  is the way not taken,
  and it is named in step 8.
- **A refusal made after the weighing prints no line about a task it could not weigh.**
  Where the act refuses (a protected holder,
  a locked unit,
  the empty namespace),
  the report is not printed at all,
  so there is no line to add and the refusal's own words stay untouched.
- **The read before the unmount prints nothing.**
  It runs the same weighing,
  and it is asked for its refusals alone,
  before the plan exists;
  its answer already drops the list of tasks.
  The line is made once,
  by the act's own read,
  so a person is told once.

## Step 4: the mend

Commit `cef899f746` (`2026-12-01T13:14:34-05:00`,
`git log --format=%cI`),
16 files,
994 lines added and 80 removed.

What it changes:

- `the_tasks_a_holder_namespace_has.rs`:
  a new `WhyTheTaskWasNotRead`,
  whose `TheTaskEnded` is the churn and whose `Refused` carries the file and the
  answer,
  and the trait's `the_namespace_of` and `the_control_group_line_of` answer it
  instead of a bare `String`,
  with their `# Errors` docs rewritten.
- `the_live_process_table.rs`:
  both reads build that answer,
  through the helper `why_the_task_was_not_read`,
  which asks the `is_a_task_that_ended` the file already had,
  so `ENOENT` and `ESRCH` are the churn and every other refusal is the kernel's
  refusal.
  A control-group file that printed no unified line is a refusal of the same
  kind,
  with the file and that sentence as its answer.
- `the_tasks_the_act_weighs.rs`:
  the two `continue`s are now three-armed.
  An ended task is skipped with no line,
  exactly as before;
  a refused read pushes an `ATaskTheActCouldNotWeigh` (the number,
  the namespace,
  the file and the answer) and the task is still not weighed;
  the function answers `TheTasksTheActWeighed`,
  which holds the tasks the act
  may end and the tasks it could not weigh.
  `ATaskTheActCouldNotWeigh::said` builds the line a person reads:
  "two forces were given,
  and task 4321 of mount namespace mnt:[...] could not
  be weighed:
  `/proc/4321/ns/mnt` answered `Permission denied (os error 13)`,
  so this removal did not end it,
  and it may still hold the clone",
  with the file and the answer escaped through
  `shown_so_it_cannot_rewrite_the_line` for the backticks (*source*:
  `the_tasks_the_act_weighs.rs`,
  `said`).
- `the_weighing_the_act_makes.rs`:
  answers `TheWeighingTheActMade`,
  the weighed tasks with the never-end set's half and the tasks it could not
  weigh.
- `the_refusals_before_the_clone_leaves_its_slot.rs`:
  drops the second list on
  purpose,
  in a comment that says why (step 3).
- `the_acts_shapes_and_endings.rs`:
  `end_here` takes the list,
  builds its lines
  and puts them before the endings' lines,
  in both the answer where nothing is
  endable and the answer where holders were ended.
- `the_childs_act.rs`:
  `detach_the_act` and `make_the_childs_answer` carry the
  list into the child,
  and the child files those lines in the same lines file as
  its endings,
  and files them on the refused path too,
  where a refusal would otherwise drop them.

How the line reaches a person on each path,
which the gate read did not check (it says so):

- **The act stayed in the command.**
  `end_here`'s answer is `WhereTheActWasMade::InThisCommand { lines }`,
  and `the_act_the_removal_asks_for.rs` extends `ForcedActs::lines` with it,
  which `removal_report.rs:226` prints for a finished removal
  (`TheRemovalDone::lines`) and `removal_entry_facts.rs:248` carries into the
  same report.
- **The act went to a child of its own session.**
  The child's answer builds its own `lines` from that same `end_here` answer,
  which the child files in the lines file
  (`.forced-act-lines`,
  `forced_act_traces.rs:116-123`),
  and `the_failed_acts_receipt_sentence.rs` is the sentence a later command
  prints,
  which names that file.
  That path is the one round B5 built (merge `d9655a2d51`),
  and this round's child control (`the_childs_act_tests.rs`,
  `the_child_files_the_line_of_a_task_the_act_could_not_weigh`) states it.
- **A refusal after the weighing.**
  The report is never printed,
  so no line of this kind is printed either;
  the refusal's own words stand unchanged (step 3).

What it does not change,
as the record and the gate read require:
no signal,
no unmount,
no destroy,
no refusal;
the three existing refusals' words;
the `Gone` skips;
the scan's handling of a thread whose namespace link it may not read;
the split between the read alone and the set's half.

## Step 5: the controls, red before and green after

Every run below is on the rented machine `ww-r1`
(`c3-16-flex`,
the size the decision fixes),
and each log is kept in the round's `keep/` under the name quoted here
(*run*).

Red,
with today's silent skip put back.
One edit:
the two refused arms of `the_tasks_the_act_weighs`
were each turned into `Err(WhyTheTaskWasNotRead::Refused { .. }) => continue`,
which is exactly what the release did before this round.
The run:

```text
mise run //package/git-policy/cli:native:rented:test -- ww-r1 'the_weighing_the_act_makes::tests'
Summary [   0.039s] 11/12 tests run: 9 passed, 2 failed, 11972 skipped
```

and the two failures are the two new controls,
each on the list that should
have named the task:

```text
FAIL monochromatic-git-policy-cli worktree_clone_forced_removal::the_weighing_the_act_makes::tests::a_task_whose_namespace_link_the_kernel_refuses_is_named_and_the_act_goes_on
  panicked at src/native/worktree_clone_forced_removal/the_weighing_the_act_makes_tests.rs:989:5:
  assertion `left == right` failed: the task it could not weigh is answered beside it
    left: 0
   right: 1
FAIL ...the_weighing_the_act_makes::tests::a_task_whose_control_group_line_the_kernel_refuses_is_named_and_the_act_goes_on
  panicked at src/native/worktree_clone_forced_removal/the_weighing_the_act_makes_tests.rs:1085:5:
  assertion `left == right` failed: the refused one is named
    left: 0
   right: 1
```

The log:
`keep/rented-test-weighing-module-2026-12-01T1355-RED-silent-skip-restored.log` (*run*,
exit 100).
The file was put back from a copy and `md5sum` answered
`d46a011651c00dbfb1e37773e6c5e401` for both the copy and the restored file.

Green,
on the mended tree (*run*):

- `keep/rented-test-weighing-module-2026-12-01T1347-GREEN.log`:
  `Summary [   0.038s] 12 tests run: 12 passed, 11972 skipped`,
  whose names include the three new ones
  (`a_task_whose_namespace_link_the_kernel_refuses_is_named_and_the_act_goes_on`,
  `a_task_whose_control_group_line_the_kernel_refuses_is_named_and_the_act_goes_on`,
  `a_task_that_ended_is_skipped_with_no_line`)
  beside the nine the module had.
- `keep/rented-test-could-not-weigh-2026-12-01T1410-GREEN.log`:
  `Summary [   2.029s] 3 tests run: 3 passed`,
  the act's two report controls and the child's filing control.
- `keep/rented-test-holder-reads-2026-12-01T1415-GREEN.log`:
  `Summary [   0.045s] 12 tests run: 12 passed`,
  the live read's own controls,
  including the two that tell churn from a refusal
  (`ENOENT` and `ESRCH` against `EINVAL` and a file of no unified line).
- `keep/rented-test-merged-could-not-weigh-2026-12-01T1415-GREEN.log`:
  the same three controls after `origin/main` was merged,
  3 of 3.

What the controls state,
and what each would have said before this round:

- the weighing answers a task the act could not weigh,
  with its number,
  its namespace,
  the file and the kernel's answer,
  while the other task of that
  namespace is still weighed;
- the ending holder is still ended and the task could not be weighed is named
  before the endings' lines,
  in the lines the removal's report prints;
- a removal that ends nothing still prints that line;
- a detached act files it in its lines file beside the report its rest left;
- a task whose own reads answer that it ended is named nowhere.

## Step 6: the sentences corrected

- `SPEC.md:7252-7262`:
  the four conditions that make a task a holder gain the
  paragraph on a refused read of the two files,
  what the removal does then,
  and which record decides it,
  and the sentence on the task that ended.
- `SPEC.md:7301-7304`:
  the passage on where an ending's two lines stand gains
  the line a task the act could not weigh leaves in the same two places.
- `README.md:2992-3001` and `:3014-3017`:
  the same two facts in the person's
  words,
  beside the act's own list of refusals and the passage on the two lines.
- `the_tasks_a_holder_namespace_has.rs`:
  the trait's two `# Errors` docs,
  which said the act "skips the task rather than refusing on this answer,
  so a holder it could not read stays where it is and no sentence names it",
  now say which refusal is churn and which is a task the report names,
  and the module doc of the new `WhyTheTaskWasNotRead` says why the two must
  be told apart.
- `the_tasks_the_act_weighs.rs`,
  `the_weighing_the_act_makes.rs`,
  `the_acts_shapes_and_endings.rs`,
  `the_childs_act.rs` and `the_refusals_before_the_clone_leaves_its_slot.rs`:
  each module's own account of what it answers,
  and the comment at the read before the unmount that says why it drops the
  list.

## Step 7: what was run, and the format check

Every command below ran in its own `systemd-run --user --scope
--slice=agent-work.slice` with a memory cap,
a CPU quota,
a task cap,
an I/O weight and a run-time bound,
on the workstation for `cargo fmt` and the linter,
and on the rented machine `ww-r1` for everything that compiles
(`c3-16-flex`,
`MVM_BACKEND=ovh`,
`MVM_OVH_FLAVOR=c3-16-flex`).

On the machine (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"One round's check,
clippy and tests run on a rented machine"):

- `mise run //package/git-policy/cli:native:rented:check -- ww-r1`,
  whose first call failed on one call of `end_here` given its arguments in the
  wrong order (`keep/rented-check-run-1-2026-12-01T1326-FAILED-E0308.log`,
  exit 101),
  and whose runs after the mend answered exit 0:
  `keep/rented-check-run-2-2026-12-01T1330-GREEN.log` (`Finished dev profile in
  48.57s`) and,
  on the tree merged with `origin/main`,
  `keep/rented-check-merged-2026-12-01T1425-GREEN.log` (44.11 s).
- `mise run //package/git-policy/cli:native:rented:clippy -- ww-r1`,
  exit 0 with
  no warning:
  `keep/rented-clippy-2026-12-01T1338-GREEN.log` and,
  on the merged
  tree,
  `keep/rented-clippy-merged-2026-12-01T1430-GREEN.log` (57.72 s).
- `mise run //package/git-policy/cli:native:rented:test` with the filters
  `the_weighing_the_act_makes::tests`,
  `could_not_weigh`,
  `the_tasks_a_holder_namespace_has::tests`,
  `the_childs_act::tests`,
  `the_acts_shapes_and_endings::tests`,
  `the_refusals_before_the_clone_leaves_its_slot::tests` and
  `removal_completion_forced_arm`,
  whose logs are the ones step 5 names plus
  `keep/rented-test-shapes-2026-12-01T1450-GREEN.log` (12 of 12),
  `keep/rented-test-refusals-before-unmount-2026-12-01T1455-GREEN.log` (2 of 2)
  and `keep/rented-test-forced-arm-2026-12-01T1510-GREEN-second-suite-run.log`
  (16 of 16).

After the last edits of this round and the second merge of `origin/main`,
the same three commands ran again on the tree of `324d747c1e`:
`keep/rented-check-final-2026-12-01T1545-GREEN.log` (48.72 s),
`keep/rented-clippy-final-2026-12-01T1450-GREEN.log` (1m 02s) and
`keep/rented-test-could-not-weigh-final-2026-12-01T1555-GREEN.log`
(3 of 3).

After the sixth merge,
`85f2be8b6a`,
the same calls ran once more on the tree
this branch ends on,
with the size's own regions named:
`keep/rented-last-ww-r7-2026-12-01T2000-GREEN-final-tree.log`,
whose check `Finished` in 1m 51s,
clippy in 1m 30s,
and whose three runs are
`Summary [   2.026s] 3 tests run: 3 passed` for this round's controls,
`Summary [   2.269s] 20 tests run: 20 passed` for
`removal_completion_forced_arm` and
`Summary [   0.041s] 12 tests run: 12 passed` for
`the_weighing_the_act_makes::tests`.
The machine `ww-r7` was destroyed after them
(`keep/rented-destroy-ww-r7-2026-12-01T2015.log`).

After the fifth merge,
`main`'s own removal of the `blind` field from
`TheHoldersAForceAsksAbout` (issue 6820's round,
`bdd8f498d2`) had left one of
its own controls passing that field,
and `check` stopped on it
(`keep/rented-final-ww-r6-2026-12-01T1900-FAILED-check.log`,
E0560 at `removal_command_path_tests.rs:207`);
that line and the pseudocode comment over it were brought to the struct as
`main` now has it.
The machine for that run was `ww-r6`,
because the size the decision fixes was
out of stock in the region a create asks first
(`mvm: no flavor named "c3-16-flex" is in stock in region DE1`),
so the calls named the regions that have it
(`MVM_OVH_REGIONS="EU-SOUTH-MIL,EU-WEST-PAR,GRA11"`),
which is the way out the round's own rules name ("another region").

Then,
on the tree this branch ends on
(`keep/rented-final-ww-r6-2026-12-01T1920-GREEN-after-the-sixth-round.log`):
check `Finished` in 1m 16s,
clippy in 1m 32s,
this round's three controls 3 of 3,
`removal_completion_forced_arm` 20 of 20,
and `the_refusals_before_the_clone_leaves_its_slot::tests` 2 of 2.

After the fourth merge,
which brought issue 6836's round and one more harness
of the trait this round changes,
a `check` failed on that file's new
implementation (`keep/rented-last-ww-r4-2026-12-01T1720-FAILED-check.log`,
E0053 twice and E0308 once),
and this round brought that implementation to the
trait's new answer type in one edit.
The three calls then answered green on the tree this branch ends on,
together with the module that gained the harness,
in `keep/rented-last-ww-r4-2026-12-01T1810-GREEN-check-clippy-both-filters.log`:
`Finished` 1m 20s and 1m 30s for the check and the clippy,
`Summary [   2.025s] 3 tests run: 3 passed` for this round's controls and
`Summary [   2.222s] 17 tests run: 17 passed` for
`removal_completion_forced_arm`.

After the third merge,
the same three ran once more on the tree this branch
then held,
one after another in one call:
`keep/rented-final-merged-2026-12-01T1640-GREEN-check-clippy-test.log`,
whose three `Finished` lines are 1m 54s,
1m 29s and 2m 20s and whose
`Summary [   2.024s] 3 tests run: 3 passed, 12059 skipped`.
The machine that ran them is `ww-r3`,
because `ww-r2` could not be made:
its create step's `install --directory /mnt/shared` answered 1 and the
machine stayed active,
`mise run //package/git-policy/cli:native:rented:destroy -- ww-r2`
then destroyed it (`keep/rented-destroy-ww-r2-first-try-2026-12-01T1620.log`),
and the listing answered "no VM begins this round's prefix" before `ww-r3`
was made (*run*,
the failed call's log
`keep/rented-check-final-merged-ww-r2-2026-12-01T1610-FAILED.log`).

The filter word as a filterset (`test(a | b)`) does not reach nextest as one:
the round's first try ran no test at all and ended 4
(`keep/rented-test-filterset-word-2026-12-01T1405-ZERO-TESTS-RUN.log`),
so each module got its own call.

Locally,
in a scope:

- `mise run //package/git-policy/cli:format:rust -- --check` exited 0.
- the repository's linter,
  `/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint`
  over `the_tasks_the_act_weighs.rs`,
  whose whole-package answer is
  `keep/lint-whole-package-2026-12-01T1520.jsonl`;
  after two of this round's own doc breaks were mended,
  `keep/lint-whole-package-2026-12-01T1535.jsonl`;
  and last on the tree this branch ends on,
  `keep/lint-whole-package-final-2026-12-01T2045.jsonl`,
  after the linter's own `--fix` rewrote the line breaks of three of this
  round's doc lines in `the_tasks_the_act_weighs.rs`,
  a whitespace-only fix rechecked with `--fix --stdin`,
  which then found
  nothing to fix.
  Zero findings stand on a line this round wrote:
  every finding left in the files it touched quotes lines that stand verbatim
  in `origin/main`'s copy of the same file,
  which `git show origin/main:<file>` answers for each.
  The linter ends 2 on this package for findings `origin/main` already holds:
  thirteen `rust/folder-uses-links` (one of them the `shell_quote` use issue
  6818 added in `the_acts_shapes_and_endings.rs:507`),
  and `rust/avoidable-closure`,
  which cannot run because `dylint` fails to build
  on the pinned nightly
  (`keep/lint-whole-package-final-2026-12-01T2045.jsonl`,
  the `core/processing-failure` line).
- `pandoc --from=gfm --to=html5` rendered `README.md`,
  `SPEC.md` and this
  record once each,
  and each was read.

Nothing of this crate was compiled on the workstation.

## Step 8: what this round chose that the brief did not decide

- **The line's words and shape.**
  Step 3 names the four choices this round made
  inside what the record leaves open.
  The way not taken for the line's shape is a count instead of one line per
  task,
  which is the shape the report uses for a scan's unfinished reads
  (`removal_report.rs`,
  `holder_reads_unfinished`).
  One line per task costs a longer report where several tasks are refused and
  gives a person the number to look at,
  which a count does not;
  copying the count's shape would have needed a new counter threaded from the
  weighing to the report.
- **The pre-unmount read prints nothing.**
  Step 3 says why;
  the way not taken is to file that read's list in `ForcedActs` as well,
  which would print every unweighable task twice,
  once from before the plan and
  once from the act's own read.
- **A control's stale expectation,
  mended here.**
  `the_childs_act::tests`' control for the hand-over line expected a command without the two words that
  end its options,
  and it is red on `origin/main` since `5d8294f319`
  (step 5,
  commit `ee1531ab4c`).
  This round mended it because the file is one it already changes and the
  branch must hand over green;
  the way not taken is to leave it and report it,
  which would make the branch's own suite red for a reason that is not this
  finding.
- **The machine prefix and size.**
  `ww-r1` to `ww-r7`,
  one at a time,
  on `c3-16-flex`,
  as the brief and the decision name them.
  Where the create's first region was out of stock,
  the calls named the three
  regions that have it,
  which the rules name as the way out.

## Step 9: what is not verified, and what is open

- **How the skipped state arises on a real machine.**
  Both controls state the
  refused read over a fixture process table and a stated namespace read;
  no run made a kernel refuse `/proc/<pid>/ns/mnt` or `/proc/<pid>/cgroup` for a
  task of this account.
  The gate read measured nothing here either.
- **No typed two-force removal against a ZFS pool.**
  The line's way into a
  removal's report is read from the source (`removal_report.rs:226`,
  `removal_entry_facts.rs:248`,
  `forced_act_traces.rs:116-123`) and proved by
  the act's own controls,
  not by a removal of a real clone.
- **The detached path is proved by a control,
  not by a removal.**
  A control files the line in the answer a child builds;
  no child of a real removal was run.
- **One control of `removal_completion_forced_arm` failed once inside its
  module's suite and passed alone and in a second suite run**
  (`keep/rented-test-forced-arm-2026-12-01T1500-RED-one-failure.log`,
  `keep/rented-test-forced-arm-2026-12-01T1505-GREEN-the-control-alone.log`,
  `keep/rented-test-forced-arm-2026-12-01T1510-GREEN-second-suite-run.log`).
  Its refusal named a task whose `/proc/<task>/fd` the weighing could not read
  (`Permission denied (os error 13)`),
  which the weighing of a namespace that is
  the machine's own meets in another test's process;
  the cause was not measured,
  and this round neither mends nor files it.
  It is not this finding:
  the refusal is the hold read's,
  which this round does
  not touch.
- **No independent review by another vendor**,
  and this round's own second pass
  would be the same vendor's.
- **The whole library was not run**,
  on the workstation or on the machine
  (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
  "No round runs the whole library on this host");
  the modules this round changes were each run alone.
- **The binary target was not run**:
  `native:rented:test:binary` starts the
  built executable,
  and no control this round wrote needs it.

## The merges of `origin/main`, and what each brought into these places

- The first,
  `9e423e7a7c` (2026-12-01T14:04:18-05:00),
  met three conflicts,
  all of them "both sides appended a control at the end of the same test file":
  `the_acts_shapes_and_endings_tests.rs` and `the_childs_act_tests.rs` gained
  issue 6818's control that reads the two commands a sentence prints as one
  shell word,
  and `the_tasks_a_holder_namespace_has_tests.rs` gained the
  mappings-bound control of the second-pass read's L5.
  Every one was resolved by keeping both sides.
  The rest of that merge brought the mends of issues 6805,
  6818,
  6822,
  6824,
  6825 and 6829 and the `cargo-shadow` round,
  none of which changes a line this
  round wrote;
  6818's `shell_quote` use in `the_acts_shapes_and_endings.rs` is
  the one `rust/folder-uses-links` finding that file now holds.
- The sixth and last,
  `85f2be8b6a` (2026-12-01T17:33:43-05:00),
  met no conflict
  and brought issue 6809's guard round and `worktree_copying`'s records into
  68 files,
  none of them a file this round changed
  (`git diff HEAD~1 HEAD --name-only` names none of them).
- The fifth,
  `b04484280c` (2026-12-01T16:38:59-05:00),
  met no conflict and
  brought issue 6820's round,
  which removed the `blind` field from
  `TheHoldersAForceAsksAbout` and left one control of its own passing it
  (step 7),
  and the descent round's sentence on a group a control-group
  namespace does not hold.
  Its README and SPEC edits sit in the passage this round also wrote,
  and the merge kept both:
  the refusals `main` removed are gone and this round's
  paragraph on a task it could not weigh stands
  (`grep -n "A read of a task's mount-namespace link or of its control-group line" README.md`
  answers `:2989`,
  and `grep -n "A task the act could not weigh leaves one line of its own" SPEC.md`
  answers `:7343`).
- The fourth,
  `d4469b090d` (2026-12-01T15:53:21-05:00),
  met no conflict and
  brought issue 6836's round,
  whose new `AHolderNamespacesTasks` harness in
  `removal_completion_forced_arm_tests.rs` this round brought to the new answer
  type (one edit,
  and the red that found it is in step 7).
- The third,
  `2d38721972` (2026-12-01T15:26:42-05:00),
  met no conflict.
  It brought issue 6809's wait-guard round,
  the `worktree_copying` record round
  and issue 6837's clone-rung measurement into `README.md` and `SPEC.md`;
  the two passages this round wrote are unchanged
  (`grep -n "A read of a task's mount-namespace link or of its control-group line" README.md`
  answers `:2992`).
  `git diff 324d747c1e HEAD --stat -- package/git-policy/cli/src/native/worktree_clone_forced_removal`
  answers nothing,
  so no code file of this round moved.
- The second,
  `ece3a486ab` (2026-12-01T14:58:29-05:00),
  met no conflict.
  It brought issues 6806,
  6827 and 6320 and the opensnitch record into
  `README.md` and `SPEC.md`,
  and two new modules under `src/native`;
  the passages this round wrote are unchanged by it
  (`rg -n "A read of a task's mount-namespace link" README.md` answers
  `:2992`).

## The machine, and what is left

The round made seven machines one at a time,
`ww-r1` to `ww-r7`,
and destroyed every one of them:
`mise run //package/git-policy/cli:native:rented:destroy -- ww-r1` answered
"'ww-r1' is destroyed and nothing of it is left"
(`keep/rented-destroy-2026-12-01T1600-stderr.log`),
`ww-r2`'s destroy answered the same
(`keep/rented-destroy-ww-r2-first-try-2026-12-01T1620.log`),
`ww-r3`'s (`keep/rented-destroy-ww-r3-2026-12-01T1655.log`),
`ww-r4`'s (`keep/rented-destroy-ww-r4-2026-12-01T1825.log`),
`ww-r6`'s (`keep/rented-destroy-ww-r6-2026-12-01T1935.log`)
and `ww-r7`'s (`keep/rented-destroy-ww-r7-2026-12-01T2015.log`),
and `mise exec -- mvm --backend ovh list --prefix ww-` answered
"no VM begins this round's prefix" after each,
the last of them kept in
`keep/the-prefix-listing-final-2026-12-01T1940.txt` and,
after `ww-r7`,
`keep/the-prefix-listing-final-2026-12-01T2020.txt`.
`ww-r5` was never listed:
its create failed and the create step proved no
machine of that name was left
(`keep/rented-final-ww-r5-2026-12-01T1845-FAILED-stderr.log`).
The provider's listing answered 500 three times while `ww-r4` was being made
(`keep/rented-last-ww-r4-second-2026-12-01T1740-FAILED-stderr.log`,
`keep/rented-last-ww-r4-third-2026-12-01T1750-FAILED-stderr.log`),
which the package's record says to answer by running the same call again
(`package/git-policy/cli/doc/a-provider-500-on-a-rented-machines-push-is-reported-as-a-step-that-exited-1.md`,
"Verified workarounds"),
and the fourth call did.
The branch scan ran before each push and answered
"nothing of a refusing class" (*run*:
`mise run //package/mvm/cli:scan:branch -- --base origin/main --backend ovh`).

No process,
unit,
container or guest of this round is left:
every command it ran ended in its own `systemd-run --user --scope` of
`agent-work.slice`,
and no guest of its own stands.

## The issue's own check, and the closing line

The issue's "What done would look like" says:
"A task the act can neither weigh nor prove gone is named in what a person reads,
or it refuses the act,
as its two neighbouring cases already do.
A control hands the weighing a task whose namespace link is unreadable and one
whose control-group line is unreadable,
and shows what the person is told."

The first sentence offers two ways and this round takes the first,
which is also what the record takes:
the task is named in the removal's report,
and the controls that hand the weighing such tasks are the ones step 5 lists.
The second sentence holds:
the weighing is handed both tasks and the person is
told.
So `Closes #6821` goes in the commit body of the commit that carries this
record,
and the issue's suggestion of a refusal is the way the record declined,
quoted in step 2.

## Step 6: the sentences corrected

(to be written)

## Step 7: what was run, and the format check

Every command below ran in its own `systemd-run --user --scope
--slice=agent-work.slice` with a memory cap,
a CPU quota,
a task cap,
an I/O weight and a run-time bound,
on the workstation for `cargo fmt` and the linter,
and on the rented machine `ww-r1` for everything that compiles
(`c3-16-flex`,
`MVM_BACKEND=ovh`,
`MVM_OVH_FLAVOR=c3-16-flex`).

On the machine (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"One round's check,
clippy and tests run on a rented machine"):

- `mise run //package/git-policy/cli:native:rented:check -- ww-r1`,
  whose first call failed on one call of `end_here` given its arguments in the
  wrong order (`keep/rented-check-run-1-2026-12-01T1326-FAILED-E0308.log`,
  exit 101),
  and whose runs after the mend answered exit 0:
  `keep/rented-check-run-2-2026-12-01T1330-GREEN.log` (`Finished dev profile in
  48.57s`) and,
  on the tree merged with `origin/main`,
  `keep/rented-check-merged-2026-12-01T1425-GREEN.log` (44.11 s).
- `mise run //package/git-policy/cli:native:rented:clippy -- ww-r1`,
  exit 0 with
  no warning:
  `keep/rented-clippy-2026-12-01T1338-GREEN.log` and,
  on the merged
  tree,
  `keep/rented-clippy-merged-2026-12-01T1430-GREEN.log` (57.72 s).
- `mise run //package/git-policy/cli:native:rented:test` with the filters
  `the_weighing_the_act_makes::tests`,
  `could_not_weigh`,
  `the_tasks_a_holder_namespace_has::tests`,
  `the_childs_act::tests`,
  `the_acts_shapes_and_endings::tests`,
  `the_refusals_before_the_clone_leaves_its_slot::tests` and
  `removal_completion_forced_arm`,
  whose logs are the ones step 5 names plus
  `keep/rented-test-shapes-2026-12-01T1450-GREEN.log` (12 of 12),
  `keep/rented-test-refusals-before-unmount-2026-12-01T1455-GREEN.log` (2 of 2)
  and `keep/rented-test-forced-arm-2026-12-01T1510-GREEN-second-suite-run.log`
  (16 of 16).

After the last edits of this round and the second merge of `origin/main`,
the same three commands ran again on the tree of `324d747c1e`:
`keep/rented-check-final-2026-12-01T1545-GREEN.log` (48.72 s),
`keep/rented-clippy-final-2026-12-01T1450-GREEN.log` (1m 02s) and
`keep/rented-test-could-not-weigh-final-2026-12-01T1555-GREEN.log`
(3 of 3).

After the sixth merge,
`85f2be8b6a`,
the same calls ran once more on the tree
this branch ends on,
with the size's own regions named:
`keep/rented-last-ww-r7-2026-12-01T2000-GREEN-final-tree.log`,
whose check `Finished` in 1m 51s,
clippy in 1m 30s,
and whose three runs are
`Summary [   2.026s] 3 tests run: 3 passed` for this round's controls,
`Summary [   2.269s] 20 tests run: 20 passed` for
`removal_completion_forced_arm` and
`Summary [   0.041s] 12 tests run: 12 passed` for
`the_weighing_the_act_makes::tests`.
The machine `ww-r7` was destroyed after them
(`keep/rented-destroy-ww-r7-2026-12-01T2015.log`).

After the fifth merge,
`main`'s own removal of the `blind` field from
`TheHoldersAForceAsksAbout` (issue 6820's round,
`bdd8f498d2`) had left one of
its own controls passing that field,
and `check` stopped on it
(`keep/rented-final-ww-r6-2026-12-01T1900-FAILED-check.log`,
E0560 at `removal_command_path_tests.rs:207`);
that line and the pseudocode comment over it were brought to the struct as
`main` now has it.
The machine for that run was `ww-r6`,
because the size the decision fixes was
out of stock in the region a create asks first
(`mvm: no flavor named "c3-16-flex" is in stock in region DE1`),
so the calls named the regions that have it
(`MVM_OVH_REGIONS="EU-SOUTH-MIL,EU-WEST-PAR,GRA11"`),
which is the way out the round's own rules name ("another region").

Then,
on the tree this branch ends on
(`keep/rented-final-ww-r6-2026-12-01T1920-GREEN-after-the-sixth-round.log`):
check `Finished` in 1m 16s,
clippy in 1m 32s,
this round's three controls 3 of 3,
`removal_completion_forced_arm` 20 of 20,
and `the_refusals_before_the_clone_leaves_its_slot::tests` 2 of 2.

After the fourth merge,
which brought issue 6836's round and one more harness
of the trait this round changes,
a `check` failed on that file's new
implementation (`keep/rented-last-ww-r4-2026-12-01T1720-FAILED-check.log`,
E0053 twice and E0308 once),
and this round brought that implementation to the
trait's new answer type in one edit.
The three calls then answered green on the tree this branch ends on,
together with the module that gained the harness,
in `keep/rented-last-ww-r4-2026-12-01T1810-GREEN-check-clippy-both-filters.log`:
`Finished` 1m 20s and 1m 30s for the check and the clippy,
`Summary [   2.025s] 3 tests run: 3 passed` for this round's controls and
`Summary [   2.222s] 17 tests run: 17 passed` for
`removal_completion_forced_arm`.

After the third merge,
the same three ran once more on the tree this branch
then held,
one after another in one call:
`keep/rented-final-merged-2026-12-01T1640-GREEN-check-clippy-test.log`,
whose three `Finished` lines are 1m 54s,
1m 29s and 2m 20s and whose
`Summary [   2.024s] 3 tests run: 3 passed, 12059 skipped`.
The machine that ran them is `ww-r3`,
because `ww-r2` could not be made:
its create step's `install --directory /mnt/shared` answered 1 and the
machine stayed active,
`mise run //package/git-policy/cli:native:rented:destroy -- ww-r2`
then destroyed it (`keep/rented-destroy-ww-r2-first-try-2026-12-01T1620.log`),
and the listing answered "no VM begins this round's prefix" before `ww-r3`
was made (*run*,
the failed call's log
`keep/rented-check-final-merged-ww-r2-2026-12-01T1610-FAILED.log`).

The filter word as a filterset (`test(a | b)`) does not reach nextest as one:
the round's first try ran no test at all and ended 4
(`keep/rented-test-filterset-word-2026-12-01T1405-ZERO-TESTS-RUN.log`),
so each module got its own call.

Locally,
in a scope:

- `mise run //package/git-policy/cli:format:rust -- --check` exited 0.
- the repository's linter,
  `/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint`
  over `the_tasks_the_act_weighs.rs`,
  whose whole-package answer is
  `keep/lint-whole-package-2026-12-01T1520.jsonl`;
  after two of this round's own doc breaks were mended,
  `keep/lint-whole-package-2026-12-01T1535.jsonl`;
  and last on the tree this branch ends on,
  `keep/lint-whole-package-final-2026-12-01T2045.jsonl`,
  after the linter's own `--fix` rewrote the line breaks of three of this
  round's doc lines in `the_tasks_the_act_weighs.rs`,
  a whitespace-only fix rechecked with `--fix --stdin`,
  which then found
  nothing to fix.
  Zero findings stand on a line this round wrote:
  every finding left in the files it touched quotes lines that stand verbatim
  in `origin/main`'s copy of the same file,
  which `git show origin/main:<file>` answers for each.
  The linter ends 2 on this package for findings `origin/main` already holds:
  thirteen `rust/folder-uses-links` (one of them the `shell_quote` use issue
  6818 added in `the_acts_shapes_and_endings.rs:507`),
  and `rust/avoidable-closure`,
  which cannot run because `dylint` fails to build
  on the pinned nightly
  (`keep/lint-whole-package-final-2026-12-01T2045.jsonl`,
  the `core/processing-failure` line).
- `pandoc --from=gfm --to=html5` rendered `README.md`,
  `SPEC.md` and this
  record once each,
  and each was read.

Nothing of this crate was compiled on the workstation.

## Step 8: what this round chose that the brief did not decide

- **The line's words and shape.**
  Step 3 names the four choices this round made
  inside what the record leaves open.
  The way not taken for the line's shape is a count instead of one line per
  task,
  which is the shape the report uses for a scan's unfinished reads
  (`removal_report.rs`,
  `holder_reads_unfinished`).
  One line per task costs a longer report where several tasks are refused and
  gives a person the number to look at,
  which a count does not;
  copying the count's shape would have needed a new counter threaded from the
  weighing to the report.
- **The pre-unmount read prints nothing.**
  Step 3 says why;
  the way not taken is to file that read's list in `ForcedActs` as well,
  which would print every unweighable task twice,
  once from before the plan and
  once from the act's own read.
- **A control's stale expectation,
  mended here.**
  `the_childs_act::tests`' control for the hand-over line expected a command without the two words that
  end its options,
  and it is red on `origin/main` since `5d8294f319`
  (step 5,
  commit `ee1531ab4c`).
  This round mended it because the file is one it already changes and the
  branch must hand over green;
  the way not taken is to leave it and report it,
  which would make the branch's own suite red for a reason that is not this
  finding.
- **The machine prefix and size.**
  `ww-r1` to `ww-r7`,
  one at a time,
  on `c3-16-flex`,
  as the brief and the decision name them.
  Where the create's first region was out of stock,
  the calls named the three
  regions that have it,
  which the rules name as the way out.

## Step 9: what is not verified, and what is open

- **How the skipped state arises on a real machine.**
  Both controls state the
  refused read over a fixture process table and a stated namespace read;
  no run made a kernel refuse `/proc/<pid>/ns/mnt` or `/proc/<pid>/cgroup` for a
  task of this account.
  The gate read measured nothing here either.
- **No typed two-force removal against a ZFS pool.**
  The line's way into a
  removal's report is read from the source (`removal_report.rs:226`,
  `removal_entry_facts.rs:248`,
  `forced_act_traces.rs:116-123`) and proved by
  the act's own controls,
  not by a removal of a real clone.
- **The detached path is proved by a control,
  not by a removal.**
  A control files the line in the answer a child builds;
  no child of a real removal was run.
- **One control of `removal_completion_forced_arm` failed once inside its
  module's suite and passed alone and in a second suite run**
  (`keep/rented-test-forced-arm-2026-12-01T1500-RED-one-failure.log`,
  `keep/rented-test-forced-arm-2026-12-01T1505-GREEN-the-control-alone.log`,
  `keep/rented-test-forced-arm-2026-12-01T1510-GREEN-second-suite-run.log`).
  Its refusal named a task whose `/proc/<task>/fd` the weighing could not read
  (`Permission denied (os error 13)`),
  which the weighing of a namespace that is
  the machine's own meets in another test's process;
  the cause was not measured,
  and this round neither mends nor files it.
  It is not this finding:
  the refusal is the hold read's,
  which this round does
  not touch.
- **No independent review by another vendor**,
  and this round's own second pass
  would be the same vendor's.
- **The whole library was not run**,
  on the workstation or on the machine
  (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
  "No round runs the whole library on this host");
  the modules this round changes were each run alone.
- **The binary target was not run**:
  `native:rented:test:binary` starts the
  built executable,
  and no control this round wrote needs it.

## The merges of `origin/main`, and what each brought into these places

- The first,
  `9e423e7a7c` (2026-12-01T14:04:18-05:00),
  met three conflicts,
  all of them "both sides appended a control at the end of the same test file":
  `the_acts_shapes_and_endings_tests.rs` and `the_childs_act_tests.rs` gained
  issue 6818's control that reads the two commands a sentence prints as one
  shell word,
  and `the_tasks_a_holder_namespace_has_tests.rs` gained the
  mappings-bound control of the second-pass read's L5.
  Every one was resolved by keeping both sides.
  The rest of that merge brought the mends of issues 6805,
  6818,
  6822,
  6824,
  6825 and 6829 and the `cargo-shadow` round,
  none of which changes a line this
  round wrote;
  6818's `shell_quote` use in `the_acts_shapes_and_endings.rs` is
  the one `rust/folder-uses-links` finding that file now holds.
- The sixth and last,
  `85f2be8b6a` (2026-12-01T17:33:43-05:00),
  met no conflict
  and brought issue 6809's guard round and `worktree_copying`'s records into
  68 files,
  none of them a file this round changed
  (`git diff HEAD~1 HEAD --name-only` names none of them).
- The fifth,
  `b04484280c` (2026-12-01T16:38:59-05:00),
  met no conflict and
  brought issue 6820's round,
  which removed the `blind` field from
  `TheHoldersAForceAsksAbout` and left one control of its own passing it
  (step 7),
  and the descent round's sentence on a group a control-group
  namespace does not hold.
  Its README and SPEC edits sit in the passage this round also wrote,
  and the merge kept both:
  the refusals `main` removed are gone and this round's
  paragraph on a task it could not weigh stands
  (`grep -n "A read of a task's mount-namespace link or of its control-group line" README.md`
  answers `:2989`,
  and `grep -n "A task the act could not weigh leaves one line of its own" SPEC.md`
  answers `:7343`).
- The fourth,
  `d4469b090d` (2026-12-01T15:53:21-05:00),
  met no conflict and
  brought issue 6836's round,
  whose new `AHolderNamespacesTasks` harness in
  `removal_completion_forced_arm_tests.rs` this round brought to the new answer
  type (one edit,
  and the red that found it is in step 7).
- The third,
  `2d38721972` (2026-12-01T15:26:42-05:00),
  met no conflict.
  It brought issue 6809's wait-guard round,
  the `worktree_copying` record round
  and issue 6837's clone-rung measurement into `README.md` and `SPEC.md`;
  the two passages this round wrote are unchanged
  (`grep -n "A read of a task's mount-namespace link or of its control-group line" README.md`
  answers `:2992`).
  `git diff 324d747c1e HEAD --stat -- package/git-policy/cli/src/native/worktree_clone_forced_removal`
  answers nothing,
  so no code file of this round moved.
- The second,
  `ece3a486ab` (2026-12-01T14:58:29-05:00),
  met no conflict.
  It brought issues 6806,
  6827 and 6320 and the opensnitch record into
  `README.md` and `SPEC.md`,
  and two new modules under `src/native`;
  the passages this round wrote are unchanged by it
  (`rg -n "A read of a task's mount-namespace link" README.md` answers
  `:2992`).

## The machine, and what is left

The round made seven machines one at a time,
`ww-r1` to `ww-r7`,
and destroyed every one of them:
`mise run //package/git-policy/cli:native:rented:destroy -- ww-r1` answered
"'ww-r1' is destroyed and nothing of it is left"
(`keep/rented-destroy-2026-12-01T1600-stderr.log`),
`ww-r2`'s destroy answered the same
(`keep/rented-destroy-ww-r2-first-try-2026-12-01T1620.log`),
`ww-r3`'s (`keep/rented-destroy-ww-r3-2026-12-01T1655.log`),
`ww-r4`'s (`keep/rented-destroy-ww-r4-2026-12-01T1825.log`),
`ww-r6`'s (`keep/rented-destroy-ww-r6-2026-12-01T1935.log`)
and `ww-r7`'s (`keep/rented-destroy-ww-r7-2026-12-01T2015.log`),
and `mise exec -- mvm --backend ovh list --prefix ww-` answered
"no VM begins this round's prefix" after each,
the last of them kept in
`keep/the-prefix-listing-final-2026-12-01T1940.txt` and,
after `ww-r7`,
`keep/the-prefix-listing-final-2026-12-01T2020.txt`.
`ww-r5` was never listed:
its create failed and the create step proved no
machine of that name was left
(`keep/rented-final-ww-r5-2026-12-01T1845-FAILED-stderr.log`).
The provider's listing answered 500 three times while `ww-r4` was being made
(`keep/rented-last-ww-r4-second-2026-12-01T1740-FAILED-stderr.log`,
`keep/rented-last-ww-r4-third-2026-12-01T1750-FAILED-stderr.log`),
which the package's record says to answer by running the same call again
(`package/git-policy/cli/doc/a-provider-500-on-a-rented-machines-push-is-reported-as-a-step-that-exited-1.md`,
"Verified workarounds"),
and the fourth call did.
The branch scan ran before each push and answered
"nothing of a refusing class" (*run*:
`mise run //package/mvm/cli:scan:branch -- --base origin/main --backend ovh`).

No process,
unit,
container or guest of this round is left:
every command it ran ended in its own `systemd-run --user --scope` of
`agent-work.slice`,
and no guest of its own stands.

## The issue's own check, and the closing line

The issue's "What done would look like" says:
"A task the act can neither weigh nor prove gone is named in what a person reads,
or it refuses the act,
as its two neighbouring cases already do.
A control hands the weighing a task whose namespace link is unreadable and one
whose control-group line is unreadable,
and shows what the person is told."

The first sentence offers two ways and this round takes the first,
which is also what the record takes:
the task is named in the removal's report,
and the controls that hand the weighing such tasks are the ones step 5 lists.
The second sentence holds:
the weighing is handed both tasks and the person is
told.
So `Closes #6821` goes in the commit body of the commit that carries this
record,
and the issue's suggestion of a refusal is the way the record declined,
quoted in step 2.

## Step 8: what this round chose that the brief did not decide

(to be written)

## Step 9: what is not verified, and what is open

(to be written)
