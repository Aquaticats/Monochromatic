# The three bounds of the forced act, and what each rests on, 2026-12-01

Unapproved and non-final:
written by an agent round of 2026-12-01,
and the owner declares completion.
It answers issue 6819,
which is finding L5 of the second-pass read of `0.6.1-alpha.59`
(`package/git-policy/cli/doc/second-pass-read-of-0.6.1-alpha.59-of-2026-12-01-the-removal-and-what-ends-processes.md`,
"**L5.
Bounds.**"),
and it does not answer the same finding's sentinel,
`the_scan_fell_short`,
which is issue 6820 and another round's.

What this page holds:
what each of the three bounds measures or decides,
the searches that found no record deciding one,
and the questions no measurement answers.
It changes no bound:
a bound's value decides what the tool refuses,
and no record decides these three,
so the values stand as they were and the questions are the owner's.

## The three bounds, and where they stand

- `MAPPINGS_LIMIT` is 1 MiB
  (`src/native/worktree_clone_forced_removal/the_tasks_a_holder_namespace_has.rs`),
  the most bytes of one task's `/proc/<pid>/maps` the act reads.
  A table past it is a read the act could not make,
  so the whole act refuses before any signal.
- `LINES_LIMIT` is 256 KiB
  (`src/native/worktree_clone_removal_proof_and_plan/forced_act_traces.rs`),
  the most bytes of a forced act's own lines file the next command reads back.
  A file past it is not read,
  and the command that would count its lines says the act filed none.
- `MOST_BLOCKERS_ONE_ACT_HOLDS` is 1,024
  (`src/native/worktree_clone_forced_removal/blocker_end.rs`),
  one number for four counts:
  the list the signal stage is handed,
  the holders one request names,
  the processes one namespace holds,
  and the tasks a stopped unit's fallback ends.

## The searches for a deciding record, and what each returned

Every search was run from the repository root over `doc/decision/`,
`doc/planning/`,
`package/git-policy/cli/SPEC.md` and `package/git-policy/cli/README.md`,
with `rg --fixed-strings`,
on 2026-12-01.
The one that must hit is the fourth,
which is the search every later one is checked against:
a search that answers nothing has to be shown able to answer something.

- `MAPPINGS_LIMIT`:
  nothing in any of the four places.
- `LINES_LIMIT`:
  nothing in any of the four places.
- `MOST_BLOCKERS_ONE_ACT_HOLDS`:
  nothing in any of the four places.
- `forced-act-lines`,
  which must hit:
  one hit,
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  a passage that names the file a person reads and decides nothing about its size.
- `the_tasks_a_holder_namespace_has`:
  nine hits,
  all of them `SPEC.md`'s or the rounds plan's list of files a round changes,
  and one of them the rounds plan's rule that round C2 changes that file's words.
- `blocker_end`:
  112 hits,
  every one a file list or a control of the round that built the stage,
  and none a size decision.
- `forced_act_traces`:
  nothing.
- `256 KiB`:
  three hits,
  all of them another part of the monorepo,
  none of this crate.
- `1 MiB`:
  136 hits,
  every one of another bound of this crate or of another package.

A second group of searches names the files the finding's own sentences stand in,
to find whether a round or a decision claims one of them:

- `the_failed_acts_receipt_line`:
  nine hits in the rounds plan,
- `the_failed_acts_receipt_sentence`:
  five,
- `the_tasks_the_act_weighs`:
  nine,
- `the_acts_shapes_and_endings`:
  25,
- `the_acts_journal_lines`:
  three,
- `the_live_process_table`:
  two.

Every one of those is a round's file list or a quotation of a line a round changes,
and none of them decides a bound.

Two more records were read whole because they name the machinery:

- `package/git-policy/cli/doc/holder-scan-across-mount-namespaces-2026-11-22.md`,
  "The bounds the scan ships,
  against these numbers",
  which gives the scan's two 1,024s and says of them:
  "These numbers are context for the three bounds and not their derivation:
  the bounds are adopted with the project's veto open,
  and the owner may change them."
- `package/git-policy/cli/doc/the-size-of-a-two-force-removals-holders-read-2026-12-01.md`,
  which measured this account's holders read and says of itself:
  "nothing on this page decides what a bound is,
  whether the read ships as it stands,
  or how big a read a removal may pay."
  It measured 0 of 629 mapping tables past `MAPPINGS_LIMIT`,
  the largest process's table at 40 mapping paths,
  and this account's fullest namespace at 765 processes.

## The measurement of one task's mappings, and of a namespace's processes

Taken on this workstation on 2026-12-01T15:41:20Z and 2026-12-01T15:41:32Z,
two runs twelve seconds apart,
read only from the kernel's own process records,
by `measure-the-mappings-and-the-namespace.ts.txt`,
which stands beside this page in its `-evidence/` folder,
with both runs' output beside it,
`measure-the-mappings-and-the-namespace-output-run-2.txt` and `-run-3.txt`.
It writes nothing and stops no process.
Every figure is given for the two runs,
the earlier and then the later:

- entries in the process table:
  1,373 and 1,385,
- tables read:
  1,324 and 1,336,
  and 49 refused in both,
  which are the processes of a user namespace this account does not own,
- bytes a table:
  8,447 and 8,423,
  in 107 mapping lines each,
- the largest table:
  724,448 bytes in 7,599 lines,
  and 724,600 in 7,601,
  which is 0.69 of `MAPPINGS_LIMIT`,
- tables past `MAPPINGS_LIMIT`:
  none in either run,
- mount namespaces:
  4 in both,
  the fullest holding 695 processes and 5,217 threads,
  then 708 and 5,275,
  which is 0.69 of `MOST_BLOCKERS_ONE_ACT_HOLDS`,
- thread links refused:
  999 and 998.

The run-to-run spread on unchanged input is under 2 per cent of every figure,
the process count alone moving by more,
and the largest table is the same process in both runs,
so the two runs describe one state of the machine and not two.

What this measurement does not cover:
a browser,
a virtual machine or any program whose jar files or shared objects make a longer table than
the largest one this account ran that afternoon.
Nothing of this account ran one.

## The measurement of the lines one ending files

Taken on this workstation on 2026-12-01T15:22:23Z,
by `the-lines-of-a-full-act.ts.txt`,
which stands beside this page with its output,
and which builds the two lines word for word as the crate builds them:

- `the_acts_shapes_and_endings.rs`,
  `the_line_of_one_ending`,
  which is the sentence a person reads about one ending,
- `the_acts_journal_lines.rs`,
  `a_blocker_ended`,
  which is the `blocker-ended` line beside it.

The lengths are taken at a slot path of 163 bytes,
which is this worktree's own,
a dataset name and a request nonce of the shapes the crate states.

- one ending's sentence:
  341 bytes,
- its `blocker-ended` line:
  256 bytes,
- the two together:
  597 bytes,
- 1,024 endings,
  which is `MOST_BLOCKERS_ONE_ACT_HOLDS`:
  611,328 bytes,
  or 2.33 times `LINES_LIMIT`,
- endings `LINES_LIMIT` holds at that size:
  439.

The count is the endings alone.
Two more kinds of line reach the same file,
and neither is in that figure:
the one a step that stopped the rest files,
which one act files at most a few of,
and the report of what a finished removal destroyed,
which `the_childs_act.rs:545` appends one line per thing the plan records.
Nothing measured those,
so a real act's file is larger than the figure above,
and it reaches the bound sooner.

So the reason `LINES_LIMIT` carried until this page,
that "a bound of a few thousand holders is far above any act",
was wrong twice over,
and it was wrong before the round that gave the file a removal's report:
the number of endings one act may end is 1,024 and not a few thousand,
and the file holds 439 of them and not thousands.
A full act's own record is one this reader refuses,
and the refusal is dropped where the sentence is built
(`the_failed_acts_receipt_line.rs`),
so a person is told the act filed no lines while 611,328 bytes of them stand.

## What each value rests on

- `MAPPINGS_LIMIT`,
  1 MiB:
  a measurement of this account,
  0 of 2,660 tables past it over two runs and the largest at 0.69 of it,
  written beside the value in its own doc.
  It rests on a measurement of one account's afternoon and not of a worst case,
  which the doc says where the value stands.
- `LINES_LIMIT`,
  256 KiB:
  nothing.
  The endings alone of a full act file 2.33 times it,
  as measured above,
  and a removal's report adds to that,
  so the value is neither what a measurement gives nor what a record decides.
- `MOST_BLOCKERS_ONE_ACT_HOLDS`,
  1,024:
  the holder scan's own bound,
  adopted with the project's veto open,
  where a guest's results held at most four findings
  (`holder-scan-across-mount-namespaces-2026-11-22.md`).
  It is a decision of the project's with a measurement's context beside it,
  and the count of holders one removal names has never been measured.

## What this page does not measure

- A mapping table past 1 MiB.
  No process of this account ran one,
  and the act's refusal on one is the crate's own path.
- How many holders one removal of a clone names,
  which is what would decide whether 1,024 is above or below it.
- How many tasks a stopped unit's fallback ends.
  That is the manager's population and nothing here reads one.
- What a forced act's own lines file really holds.
  The lengths here are the formats' and this account's slot path;
  a slot path longer than 163 bytes makes the file larger,
  a step sentence longer than the ones measured makes it larger again,
  and a finished removal's report makes it larger still,
  which no figure here counts.

## For the owner

Three questions,
and what each way does to a person using the tool,
stand in the round's report under the heading "Heading for the owner":
the mappings bound's worst case,
the lines bound's value,
and whether a record file that could not be read should be told apart from one
that was never filed.
