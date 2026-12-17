# A landed removal's control reads the record its hand-over wrote

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/binary/binary_support_observation.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_observation.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `c1a4756ef4`.
`package/git-policy/cli/src/native/service/wait_ceilings.rs` is now `package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `da6e32300c`.
`package/git-policy/cli/src/native/worktree/worktree_remove_hand_over_queue_and_wake.rs` is now `package/git-policy/cli/src/extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_remove_hand_over_queue_and_wake.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `3bfda14f60`.

UNAPPROVED AND NON-FINAL.
This page records a measurement,
the change and the control of issue 6345,
and it says at its end what it does not show.
The first round of this work made the control hand a standing hand-over over a second time,
which hid a product failure;
a merge owner held that round,
and the section "The change" is the shape that stands:
the wait reads the record,
names it in its failure,
and finishes nothing itself.

A later round's note:
the `src/native/...` paths below are the ones that stood when this page measured them,
and every file of `package/git-policy/cli/src/native/<folder>/...` stands at
`package/git-policy/cli/src/<folder>/...` since `9741d0e94d` (2026-12-08T06:06:18-05:00).

## The failure the gate saw

`worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`
failed the whole gate of `0.6.1-alpha.62` on `main`'s tip `f0d07e1334` on 2026-12-06,
the only failure of 14,006 controls,
and it passed in the runs around that gate.
Its panic is at `src/native/binary/binary_worktree_removal_held_commit_tests.rs:802` on that tip,
with the words "the hand-over the merge made did not finish within 60s".

That tip is where the sentences in section `The failure the gate saw` were read.
The control sits at line 744,
its wait `the_handed_over_removal_finishes` at line 296,
its 60 s bound `HANDOVER_PATIENCE` at line 72,
its 10 ms pause `HANDOVER_STEP` at line 75,
and the failure's sentence at line 325.

## The two waits for one removal

A merge that lands a branch hands the removal of that branch's worktree to the commit service.
`hand_over_worktree_removal`
(`package/git-policy/cli/src/native/worktree/worktree_remove_hand_over_queue_and_wake.rs:393`)
writes the record and then wakes the service (`wake_the_service`,
line 223),
whose greeting bound is `HAND_OVER_GREETING_WAIT`,
2 s (`package/git-policy/cli/src/native/service/wait_ceilings.rs:114`).
A wake that fails prints one warning and leaves a durable record
(`not_woken_warning`,
line 350),
which the next `git commit` of the repository finishes.

Two waits cover that hand-over,
and both are 60 s:

- the wait the control's own `observe` makes before it returns,
  `settle_service_work`
  (`package/git-policy/cli/src/native/binary/binary_support_observation.rs:501`),
  which reads the queue's `pending`,
  `recovering` and `claimed` folders and needs three empty samples;
- the wait this control added for itself,
  which read the worktree and its registration only
  and was changed by this page to read the record as well.

The second wait is the one that panicked.

## The measurement

One whole run of the executable's target on a rented machine,
on the commit that added the trace (`3fb20e2b23`),
ran 1,529 controls,
of which 1,529 passed and 4 were skipped,
in 309.3 seconds of test run.
The trace of this control,
from that run:

```text
[handed-over-removal] the merge took 232 ms and it printed no line saying the removal was not woken:
[handed-over-removal] what the sweep said it did: handed the removal of the worktree .../linked to the commit service ...
[handed-over-removal] +0 ms: worktree=gone registration=gone pending=[] recovering=[] claimed=[] done=["subvolume-delete-..."] failed=[]
[handed-over-removal] the hand-over finished after 0 ms and 1 looks: record left pending at +0 ms, settled at +0 ms, worktree gone at +0 ms, registration gone at +0 ms, and the wake landed, as the merge printed no warning
```

The same control run with its module alone on that machine took 181 ms of merge,
and no control of the whole run printed a line saying a removal was recorded and not woken.

So on a quiet machine and in a whole run alike,
the record is written,
claimed,
settled in `done`,
and the worktree and its registration are gone,
all inside the merge command the control observes.
What is left for the control's own wait is a state that is already decided.

## Why the record cannot have been in flight when that wait began

`settle_service_work` and the control's wait are both 60 s,
and each panics with its own sentence:
"the service never settled the after-commit work in ..." for the first,
"the hand-over the merge made did not finish within 60s" for the second.
The gate's panic is the second,
so the first had returned.
A record that was still in `pending`,
`recovering` or `claimed`,
when the first wait returned,
would have kept that wait reading until its own bound,
so the queue held no removal record in flight at that moment:

- either the record settled in `done`,
  which is a removal that skipped the worktree,
  or in `failed`,
  which is a removal the service kept,
  with its reason in the repository's kept-worktree notices,
- or the sweep wrote no record at all,
  because it kept the candidate itself.

Nothing in the queue moves again in either state,
and a wait that polls the directory alone can only spend its whole bound and fail.
None of this shows that either gate met one of them:
neither gate kept the queue when its wait gave up.
What is shown is that a record in flight would have failed the other 60 s wait first,
and that the gate's panic is this wait's,
so one of those two states is the only reading of that panic the two waits allow.

## The change

The wait reads the record it waits for and names it in its failure.
It reads the queue's five folders in the order a record moves through them,
so a record a claim moves forward during the reading lands in a folder the reading has not read yet,
and it keeps only the records whose reference is `refs/worktree/cli-git-service/worktree-remove`,
which is the whole-worktree removal the sweep hands over and never a trash's record.

A record that settled moves nothing again,
so the wait names that state at once instead of spending its bound on it:
`done` with the worktree standing,
`failed` with the worktree standing,
or no removal's record at all,
which a second reading has to confirm,
because one reading can miss a record moving between two folders.
A record still in flight is waited for to the 60 s bound,
as before.

Both ends fail with one sentence,
and that sentence carries what a reader of a whole run needs to name the step:
the state the record came to,
the queue's five folders,
the repository's kept-worktree notices,
every moment the wait measured (the sweep's own sentence,
the merge's length,
the record leaving `pending`,
the record settling,
the worktree going,
the registration following),
the service's own log,
and the merge's own words.
No second hand-over is made:
the control waits for the product's hand-over and fails when it does not finish,
so a merge that leaves its worktree standing passes nothing.

The 60 s bound and the 10 ms pause are unchanged.

## The controls

One control stages a state the product really can be in and the gate's panic is consistent with,
a removal whose record settled in `failed` while the worktree stands
(a service that kept the removal,
issues 6353,
6354 and 6355):

- `a_removal_that_settled_without_removing_the_worktree_fails_naming_the_record`
  writes the product's own record into the folder a claim settles in,
  calls the same wait the merge's control calls,
  and requires the failure to name the folder the record settled in,
  the moments the wait measured and the service's own log.

It is red on the wait `main` had,
whose failure carries the queue's listing and none of that,
and green with the change.

The two controls of the first run are gone,
because each staged a state whose only way to pass was the second hand-over this change removes.

## What this page does not show

- That either gate that failed before met a settled or empty queue at that moment:
  neither gate kept the queue when its wait gave up.
  What is shown is that the wait can read only the two states the measurement rules out for a quiet run,
  and that a record in flight would have failed the other wait first.
- That the order the reading walks the five folders is pinned by a control:
  no control of this round moves a record between two reads,
  so the order is the one `binary_support_observation_waiting_for_the_after_commit_work.rs` documents
  and no control of this page holds it.
- That a removal which settles is the only state a gate meets:
  the `done` arm (`A removal that skipped the worktree`) is read from the code
  (`remove_the_worktree_of`) and staged by no control.
- The whole gate:
  the library's target and the executable's were not run together for this change,
  and the gate's own container was not built.

## The whole run of 2026-12-08, which kept its own merge output

The page [A landed removal's control reads the line its merge prints][the-kept-line] records what that run met:
a sweep that kept the worktree for a process this account cannot see into,
a wait that searched for a phrase the sweep never prints,
and the change and the control that read the line the merge printed instead.

[the-kept-line]: ../../package/git-policy/cli/doc/a-landed-removals-control-reads-the-line-its-merge-prints-2026-12-08.md
