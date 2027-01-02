Unapproved and non-final.
The cause below rests on the source lines named,
and on one rented run of the control,
shown in its own words.

# Why a pass that ran no times kept the old copy

## The seen line

- GitHub run 53217003543 (2027-01-01) failed `a_writer_saving_during_a_pass_loses_no_copy`,
  at `discarded_prune_tests.rs:489` (before this round):
  "the positive control:
  the old directory went",
  after 0.091 s.
- Runs 53216027768 and 53215874579 of the same evening were green for the same test.
- The branch that run tested changes nothing the test uses.

## Every way the seen line can come about

The test (before this round) spawned a writer thread,
then looped `while !writer.is_finished() { prune(...) }`,
discarded each outcome as `let _removed`,
and asserted the ancient directory was gone.
Every way that assertion can fail,
with the place that decides it:

- The loop polls zero times:
  the writer finishes all four saves before the pass thread's first look at `writer.is_finished()`.
  The writer's work is four `fresh_saved_directory` calls (`fresh_saved_directory.rs`)
  and four renames (the writer closure in `discarded_prune_tests.rs`).
  A thread descheduled between `scope.spawn` returning and that first look loses the race
  while the writer runs on another core.
- A pass runs but the store cannot open:
  `Store::open` fails or the folder is absent,
  so `prune` returns with a `StoreUnusable` problem and removes nothing
  (`discarded_prune.rs`,
  `prune_with`).
  The outcome was discarded,
  so the log holds no word of it.
- A pass runs but the listing cannot read the folder or the ancient entry:
  `list_in` turns a failed `names()` or a replaced entry into a problem and no entry
  (`discarded_prune_listing.rs`,
  `list_in_with` and `survey_entry`).
  Nothing acts on the ancient directory but the pass itself,
  so a replacement has no actor in this control.
- The plan does not choose the ancient directory:
  `plan` in `discarded_prune_plan.rs` chooses by age over one day and past the age limit.
  The ancient name stands ninety days before the captured `now` by construction
  (`make_save` with `90 * DAY - now_offset()`),
  so this way fails only with a clock mistake,
  which no line suggests.
- A pass runs but the audit file cannot be appended to:
  `check_appendable` fails and `prune_with` returns before the first removal
  with an `AuditUnwritable` problem (`discarded_prune.rs`).
  The folder chain exists from `make_save`,
  and no other actor touches the audit file.
- A pass runs but the removal of the ancient directory is skipped or fails:
  identity mismatch,
  a file gained after listing,
  or an interrupted emptying,
  each recorded as a problem and returned in the outcome
  (`discarded_prune_removal.rs`,
  `remove_entry`).
  No actor adds a file to the ancient directory,
  and an interrupted emptying leaves an empty directory that the next pass removes,
  so this way needs every pass the loop runs to fail the same way
  and the writer to finish right after.
- The old directory went but `exists()` still answers:
  no line supports it,
  and the passes in green runs remove the same path.

## What the log excludes

- The log shows the panic at the positive control only,
  finished in 0.03 s inside the test,
  with no debug line.
- A partly removed directory writes a `partial` audit line and a problem
  (`discarded_prune_removal.rs`,
  `write_audit`),
  and a failed audit write debugs on standard error;
  the log holds neither,
  which weighs against the interrupted-removal way but cannot exclude it.
- The outcome of every pass was discarded,
  so the log cannot tell zero passes from passes that each returned a problem.
  That is why the mended control counts passes
  and keeps their problems for the assertion message.

## The cause, shown on purpose

Commit 948551b35a4 arranged the zero-pass order in the control itself:
the writer lands every save,
the control waits on a channel for that,
waits until the thread record says the writer has finished,
and only then takes the loop's first look.
On a rented machine (`native.rented.try`,
name `sp-once`) that control failed at the same assertion:

```text
the positive control: the old directory went (passes: 0, problems: [], ancient: /home/ubuntu/git-tests/process-9016/native-command-9016-0-prune-concurrent/.git/monochromatic-git-policy-cli/discarded/2026-10-04T00-23-22)
```

Zero passes at a real folder,
with no problem from any pass,
is the seen line's shape.
The program promised no pass at all in that order:
it removes what its own listing and plan choose in a pass it is asked to run (`discarded_prune.rs`),
and the control asked for none.
So the mend is in the control,
not in the program.

## The mend

- The writer signals after each save over one channel
  and waits on a second channel until a pass has run,
  and the control runs one pass per save in signal order
  (`discarded_prune_tests.rs`,
  `a_writer_saving_during_a_pass_loses_no_copy`).
  Both waits carry `WRITER_WAIT`,
  thirty seconds,
  stated as a wait the control gives itself.
- Each pass's outcome is counted and its problems kept,
  and the positive control's message states the count,
  the problems and the ancient path,
  so a next red run names its own cause.
- No program line changed.

## The neighbours

- The four `while !thread.is_finished()` waits in the service server tests
  (`service_server_own_worktree_tests.rs`,
  `service_server_greets_before_the_journal_is_restored_tests.rs`,
  `service_server_leaving_tests.rs`,
  `service_server_beats_while_recovering_tests.rs`) only wait for a thread to end,
  each bounded by its own patience and then joining.
  None asserts an effect of the loop body,
  so a zero-iteration look changes nothing they claim.
- The guard controls of the same folder (`discarded_prune_guard_tests.rs`)
  arrange their meetings with the `prune_with` and `list_in_with` steps at the exact moment,
  and the shared-directory control waits until every pass has arrived before any pass runs,
  so none of them polls for an effect.
- The store controls (`discarded_store_tests.rs`) join every spawned thread.
