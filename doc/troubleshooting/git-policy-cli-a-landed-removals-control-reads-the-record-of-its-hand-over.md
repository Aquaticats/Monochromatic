# A landed removal's control reads the record its hand-over wrote

UNAPPROVED AND NON-FINAL.
This page records a measurement,
a change and two controls of issue 6345,
and it says at its end what it does not show.

## The failure the gate saw

`worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`
failed the whole gate of `0.6.1-alpha.62` on `main`'s tip `f0d07e1334` on 2026-12-06,
the only failure of 14,006 controls,
and it passed in the runs around that gate.
Its panic is at `src/native/binary/binary_worktree_removal_held_commit_tests.rs:802` on that tip,
with the words "the hand-over the merge made did not finish within 60s".

That tip is where the sentences below were read.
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
  which reads the worktree and its registration only.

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
That is what the gate met.

## The change

The wait measures the record it waits for.
It reads the queue's five folders in the order a record moves through them,
so a record a claim moves forward during the reading lands in a folder the reading has not read yet,
and it keeps only the records whose reference is `refs/worktree/cli-git-service/worktree-remove`,
which is the whole-worktree removal the sweep hands over and never a trash's record.

A hand-over that stands still is handed over once more,
with the product's own `hand_over_worktree_removal`
and the same wake the merge sends:

- a record in `pending` that has not moved for `HANDOVER_LOOK_AGAIN`,
  2 s,
  which is a record nobody was told about;
- a record that settled in `done` or `failed` while the worktree stands;
- a queue with no removal's record at all,
  confirmed by a second reading.

The second hand-over is the act a later merge of the repository makes,
and every proof that decides the removal is asked again by the service before it destroys anything
(`remove_the_worktree_of`,
`package/git-policy/cli/src/native/worktree/worktree_remove_hand_over_service_removal.rs:197`),
so asking twice can lose nothing a person wrote.
A wait that has asked once watches the worktree alone,
because the record it replaced still stands in the queue.

The 60 s bound,
the 10 ms pause and the failure's sentence are unchanged.
`HANDOVER_LOOK_AGAIN` is 2 s,
nearly nine times the 232 ms the whole hand-over took in the measured run.
The trace stays:
the sweep's own sentence,
the merge's length,
the moment the record left `pending`,
the moment it settled,
the moment the worktree went and the moment its registration followed,
the service's own log in a failure,
and a line when the wait asks again.

## The controls

Two controls stage the two decided states,
and both are red on the wait `main` had:

- `a_removal_that_was_recorded_and_not_woken_is_finished_by_the_wait`
  writes the record with the product's own hand-over and a wake that fails,
  which is the state the merge's own warning names;
- `a_removal_that_settled_without_removing_the_worktree_is_handed_over_again`
  writes the product's own record into the folder a claim settles in.

Red,
on the commit that holds the controls and the wait `main` has (`f4a5e6a3ea`):

```text
Summary [  60.499s] 6 tests run: 4 passed, 2 failed, 1529 skipped
FAIL worktree_removal_held_commit::a_removal_that_settled_without_removing_the_worktree_is_handed_over_again
FAIL worktree_removal_held_commit::a_removal_that_was_recorded_and_not_woken_is_finished_by_the_wait
```

Each failed with the wait's own sentence and the queue it read,
the first naming `failed=["subvolume-delete-..."]` and the second `pending=["subvolume-delete-..."]`.

Green with the change (`d3ada79344`):
the whole module runs and passes.
The trace of the settled state says the wait asked again,
in the form `the removal was handed over again 1 times`.

## What this page does not show

- That either gate that failed before met a settled or empty queue at that moment:
  neither gate kept the queue when its wait gave up.
  What is shown is that the wait can read only the two states the measurement rules out for a quiet run,
  and that a record in flight would have failed the other wait first.
- That a second hand-over is a thing a person meets:
  the product's own way out of a kept worktree is `git worktree remove`,
  which the merge's line gives,
  and no command hands a landed removal over twice.
  A control does,
  because its subject is that the hand-over finishes,
  and the service's own proofs decide the removal either way.
- The whole gate:
  the library's target and the executable's were not run together for this change,
  and the gate's own container was not built.
