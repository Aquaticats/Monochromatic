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
"Four Low findings of the forced removal: what the session takes after a gate read, with the owner's veto open",
commit `8dfd4134b0`),
and step 3 of this record quotes it.

How to read a claim about behaviour here:
"run" means a command of this round printed it and the command is named beside it,
"source" means the file and line named beside it,
and a stand-in is named where it stands in for a program's output.

## Step 0: the base

- `origin/main` at `d6b04d692670efb396c3e1eae8c94af280231c1c` (`2026-12-01T12:16:00-05:00`),
  fetched and merged into the branch at 2026-12-01T12:24:14-05:00.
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

It holds, read from the source and shown red by a control (step 5 keeps the log).

The two skips, on the tree this round started from
(`package/git-policy/cli/src/native/worktree_clone_forced_removal/the_tasks_the_act_weighs.rs`):

- lines 284-287: the act's own read of the task's namespace link,
  `let now: String = match namespaces.the_namespace_of(task.as_path()) { Ok(now) => now, Err(_ended) => continue };`
  - the error is bound to `_ended`, so every refusal is read as a task that ended;
- lines 315-317: the same for the control-group line,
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
(`is_a_task_that_ended`, `:223-235`, which `why_this_task_holds` uses at `:109`, `:123`, `:137`).

Its two neighbours in the same function refuse, which is what makes the two skips a hole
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
"Issue 6821: the weighing skips a task whose namespace link or control-group line it cannot read",
and its second part's section on the same issue):

- `the_tasks_the_act_weighs.rs:283-287` is `:284-287` here (`:283` is the comment's ellipsis line);
  `:315-317` is right;
  the blind record is `:258-275` and the unreadable hold `:297-306`, where the reader says `:262-270` and `:296-306`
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
  including that `the_processes_of`, `is_locked` and `why_this_task_holds` are untouched by them.

One statement of its first section does not hold as a statement about behaviour,
and the second part already withdrew the verdict that rested on it:
"the removal goes on as today and nothing names the process" is true of the two skips only where
the namespace holds another task the act weighed.
Where the refused task is the only task of its namespace,
the act's post-plan read refuses at the namespace's own empty check
(`the_tasks_the_act_weighs.rs:362-378`,
"no task of that namespace is shown to hold it"),
so a sentence is printed there, and it names no refused read.
This round keeps that refusal exactly as it is (step 3) and its control states the state it mends,
which is the one the issue names.

## Step 2: what decides the mend

Searched `doc/decision/` and `doc/planning/` for the words of the finding and for the names of the files this round changes,
from the worktree,

```sh
rg -n "<the words>" doc/decision/ doc/planning/
```

with one search I know must hit, first:

- `cannot enter or read a holder`, the acceptance's own words:
  one decision hit,
  `doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md:35`,
  plus three planning pages about the same acceptance.
  The search reaches what I know is there.
- `weighs a task`: nothing.
- `skips a task`: one hit, and it is the record that takes this mend,
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5793`.
- `could not be weighed`: nothing.
- `namespace link`: eight pages.
  The only decision hits are the owner record's `:5585` (the 6820 question's own description of the SPEC,
  about the scan's residual) and its `:5793`.
  The planning hits are the scan's residual (`cli-git-zfs-two-forces-and-the-holders-an-account-cannot-see.md:212`,
  `:483`, `:733`, `:738`, `:843`) and the design's line that a wrapper cannot read another account's namespace link
  (`cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md:530`).
  None of them says what the act's weighing does with a task of a namespace it did name.
- `control-group line`: six pages, 25 lines.
  The decision hits are the owner record's `:5585`, `:5793` and one more;
  the design's 17 lines are about the command's own line and the never-end set
  (`cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md:607`, `:978`, `:1049`, `:2115`, `:2207`),
  not about a task's line the act cannot read.
- `the_tasks_the_act_weighs`: the rounds plan (9 lines) and its evidence file;
  no decision names it.
- `the_live_process_table`: two lines, both in the rounds plan (round C1's "must not touch").
- `the_tasks_a_holder_namespace_has`: the rounds plan's rounds C1 and C2.

The package's own words on the behaviour, read whole where they decide:

- `SPEC.md:7164-7172` lists the refusals the read before the unmount makes and
  `:7254-7263` the act's own list, and neither lists these two skips.
- `SPEC.md:7252-7253` is the sentence that makes a task a holder only where
  "its control-group line is read,
  because a task whose group is unknown could be one the removal spares",
  which stays true after this mend: the task is still not a holder, and now the report says so.
- `README.md:2946-2955` and `:2970-2975` say the same in the person's words,
  with the four conditions at `:2982-2991`.
- `README.md:2999-3005` and `SPEC.md:7272-7278` say where an ending's two lines stand:
  in the removal's report where the act stays in the command, and in the lines file the detached child files.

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

and what the reader's page says that option means, where the record points at it
(`package/git-policy/cli/doc/gate-read-of-2026-12-01-five-low-findings-that-would-change-what-the-forced-removal-refuses-ends-or-destroys.md:1000-1001`,
under "What a round would build after the answer"):

<!-- quote-block: package/git-policy/cli/doc/gate-read-of-2026-12-01-five-low-findings-that-would-change-what-the-forced-removal-refuses-ends-or-destroys.md:1000-1001 -->
```text
- B: the same carrying, then a line in the report instead of the refusal.
  Controls: the skipped process is named in the report, is not signalled, and the removal goes on.
```

## Step 3: what the record leaves undecided, and what this round does not change

The record decides the shape and leaves these to the round, which chose as follows.
None of them changes what the tool refuses, ends, destroys, deletes or sends.

- **The empty-namespace refusal stays as it is.**
  Where the refused task is the only task of its namespace, the act's post-plan read still refuses with
  "no task of that namespace is shown to hold it"
  (`the_tasks_the_act_weighs.rs:362-378`),
  exactly as it does today, and no line is printed because a refusal is not a report.
  The way not taken is to let a task that could not be weighed keep its namespace from being called empty,
  which would turn today's refusal into going on and would be a change to what the tool refuses.
- **The sentence's words are the round's**, as the reader says they are.
  They follow the report's own style and name the process, the file and the kernel's answer.
- **One line per task, not a count.**
  The record says "a line that names it, the file ... and the kernel's answer",
  so each task the act could not weigh gets its own line;
  the shape the report uses for unfinished scan reads, one count,
  is the way not taken, and it is named in step 8.
- **A refusal made after the weighing prints no line about a task it could not weigh.**
  Where the act refuses (a protected holder, a locked unit, the empty namespace),
  the report is not printed at all,
  so there is no line to add and the refusal's own words stay untouched.
- **The read before the unmount prints nothing.**
  It runs the same weighing, and it is asked for its refusals alone, before the plan exists;
  its answer already drops the list of tasks. The line is made once, by the act's own read,
  so a person is told once.

## Step 4: the mend

Commit `cef899f746` (`2026-12-01T13:14:34-05:00`, `git log --format=%cI`),
16 files,
994 lines added and 80 removed.

What it changes:

- `the_tasks_a_holder_namespace_has.rs`: a new `WhyTheTaskWasNotRead`,
  whose `TheTaskEnded` is the churn and whose `Refused` carries the file and the
  answer,
  and the trait's `the_namespace_of` and `the_control_group_line_of` answer it
  instead of a bare `String`,
  with their `# Errors` docs rewritten.
- `the_live_process_table.rs`: both reads build that answer,
  through the helper `why_the_task_was_not_read`,
  which asks the `is_a_task_that_ended` the file already had,
  so `ENOENT` and `ESRCH` are the churn and every other refusal is the kernel's
  refusal.
  A control-group file that printed no unified line is a refusal of the same
  kind, with the file and that sentence as its answer.
- `the_tasks_the_act_weighs.rs`: the two `continue`s are now three-armed.
  An ended task is skipped with no line, exactly as before;
  a refused read pushes an `ATaskTheActCouldNotWeigh` (the number, the
  namespace, the file and the answer) and the task is still not weighed;
  the function answers `TheTasksTheActWeighed`, which holds the tasks the act
  may end and the tasks it could not weigh.
  `ATaskTheActCouldNotWeigh::said` builds the line a person reads:
  "two forces were given, and task 4321 of mount namespace mnt:[...] could not
  be weighed: `/proc/4321/ns/mnt` answered `Permission denied (os error 13)`, so
  this removal did not end it, and it may still hold the clone",
  with the file and the answer escaped through
  `shown_so_it_cannot_rewrite_the_line` for the backticks (*source*:
  `the_tasks_the_act_weighs.rs`, `said`).
- `the_weighing_the_act_makes.rs`: answers `TheWeighingTheActMade`,
  the weighed tasks with the never-end set's half and the tasks it could not
  weigh.
- `the_refusals_before_the_clone_leaves_its_slot.rs`: drops the second list on
  purpose, in a comment that says why (step 3).
- `the_acts_shapes_and_endings.rs`: `end_here` takes the list, builds its lines
  and puts them before the endings' lines, in both the answer where nothing is
  endable and the answer where holders were ended.
- `the_childs_act.rs`: `detach_the_act` and `make_the_childs_answer` carry the
  list into the child, and the child files those lines in the same lines file as
  its endings, and files them on the refused path too,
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
  (`.forced-act-lines`, `forced_act_traces.rs:116-123`),
  and `the_failed_acts_receipt_sentence.rs` is the sentence a later command
  prints, which names that file.
  That path is the one round B5 built (merge `d9655a2d51`),
  and this round's child control (`the_childs_act_tests.rs`,
  `the_child_files_the_line_of_a_task_the_act_could_not_weigh`) states it.
- **A refusal after the weighing.**
  The report is never printed, so no line of this kind is printed either;
  the refusal's own words stand unchanged (step 3).

What it does not change, as the record and the gate read require:
no signal, no unmount, no destroy, no refusal;
the three existing refusals' words;
the `Gone` skips;
the scan's handling of a thread whose namespace link it may not read;
the split between the read alone and the set's half.

## Step 5: the control, red before and green after

(to be written)

## Step 6: the sentences corrected

(to be written)

## Step 7: what was run, and the format check

(to be written)

## Step 8: what this round chose that the brief did not decide

(to be written)

## Step 9: what is not verified, and what is open

(to be written)
