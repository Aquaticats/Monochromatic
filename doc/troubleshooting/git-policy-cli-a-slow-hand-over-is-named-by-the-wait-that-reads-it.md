# A landed removal's hand-over is read by its own wait, never by the general after-commit wait

UNAPPROVED AND NON-FINAL.
The owner declares a cause final.
This page records what a measure of issue 6345 showed,
read and mended at 2026-12-07T19:14:12-05:00 (`date --iso-8601=seconds`),
in the branch
`fix/git-policy-cli-issue-6345-the-slow-step-of-a-landed-removal-s-hand-over-is-made-common-and-its-cause-is-found`,
and what the change that answers it does and does not show.

## The symptom a gate read, and the shape of it

The control
`worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`
failed three whole container gates and passes alone (issue 6345;
cause N of `git-policy-cli-container-gate-on-a-zfs-host.md`).
Its last failure,
in the gate after `0.6.1-alpha.62` on `main`'s tip `f0d07e1334`,
was the only failure of 14,006 controls,
with the words "the hand-over the merge made did not finish within 60s".

Since `f4b0a34ea6` the control waits for the product's own hand-over in `the_handed_over_removal_finishes`
(`src/native/binary/binary_worktree_removal_held_commit_tests.rs`),
under the bound `HANDOVER_PATIENCE`,
60 s,
and fails naming the removal queue's state,
the moments of the hand-over's steps,
the service's own log and the merge's own line.
Five whole gates have been green since,
and no green log holds a trace,
because the trace is printed for a failing control only.

## What the measure made common

The removal of a handed-over worktree is slow when the service that performs it is slow,
and the state a slow removal leaves is the same one every time:
the record is claimed,
nothing of the worktree is deleted,
and the worktree and its registration stand where the merge left them.
Two switches were added beside the service's fault points to hold that state still
(`service_fault.rs`,
`STALL_VARIABLE` and `STALL_MILLISECONDS_VARIABLE`,
armed at `service_fault::WORKTREE_REMOVAL_CLAIMED`,
which `remove_the_worktree_of` reaches at the instant a claimed record is read),
and a build without the `test-only-switches` feature answers nothing for them,
as it answers nothing for a fault point.

Held at 5,000 ms while the waking commit was observed the ordinary way,
the run failed like this,
the failure being the control's own assertion `the failure names the bound the record outlasted`:

```text
the hand-over the merge made did not finish within 3s: the record of the removal settled in `failed`, so the
service kept the worktree; the worktree .../linked is still there, its registration still stands, and the queue
says the record of the removal stands as pending=[] claimed=[] recovering=[] done=["maintenance-...",
"push-..."] failed=[...]
```

The general after-commit wait had absorbed the hold and had returned once the record settled,
so the wait that reads the hand-over named a settled record and printed no step of the hand-over at all.
Held at 65,000 ms instead,
the same measure failed the named control in 61.554 s with the general wait's own sentence,
from `binary_support_observation_waiting_for_the_after_commit_work.rs:235`,
whose panic line is the assert at line 233:

```text
the service never settled the after-commit work in .../work: pending=[] claimed=["subvolume-delete-..."]
recovering=[] done=[] failed=[]
```

and the service's log held the step it was held in:

```text
monochromatic-git-policy-cli-service: test stall at worktree-removal-before-git for 65000 ms at_ms=...
```

The log that holds that line is `run1-red-the-named-control-with-the-service-held-65000ms-before-git.log`.
That run armed the point where it then stood:
the instant before Git's own removal of the worktree,
which is the place the round's first commit gave it.
The place was moved to the claimed instant by the round's second commit,
because a live program of the account that hides its working folder can keep the worktree before that instant,
so a machine state could decide whether a control ever reached the point.
The 5,000 ms run above armed the point where it stands now,
and `red-the-new-control-on-the-general-wait-observe-one-line-taken-out.log` holds its line,
`test stall at worktree-removal-claimed for 5000 ms`.

## The cause

Every command the harness observes waits for the after-commit work of its repository,
`settle_service_work`
(`binary_support_observation_waiting_for_the_after_commit_work.rs:204`),
under `SERVICE_WORK_PATIENCE`,
60 s (line 31),
and it reads the same three folders the hand-over's wait reads:
`pending`,
`recovering` and `claimed`
(`A_RECORD_IN_FLIGHT_FOLDERS`,
line 54;
the assert and its sentence at lines 233 to 235).
The control's own wait is 60 s as well,
and it started only after that one returned,
so a removal that is slow spends the general wait's bound first and is reported in the general wait's words,
which name no record and print no step of the hand-over.

From that,
the arms of the hand-over's wait that a whole gate can reach are the ones a settled or empty queue gives,
and a merely slow removal is not among them.
Those arms,
each by the line that decides it in the file the named control lives in:

- a record claimed or waiting,
  waited for to the bound (`TheHandover::InFlight`,
  line 665):
  reachable only if the general wait returned while the record was in flight,
  which its own doc names as the one schedule it does not close
  (a chain of four or more moves of one record stretched across its samples,
  lines 224 to 231);
  no run has met it;
- a record settled in `done` (line 678):
  named at that reading,
  without the worktree being read again,
  which is the window the issue's comment of 2026-12-06 names;
- a record settled in `failed` (line 681):
  the service kept the worktree,
  and the merge's own line has said so;
- no record of a removal at all (line 671),
  confirmed by a second reading 10 ms later:
  the sweep kept the candidate,
  and its own line and the service's log say why.

So a gate's red in this control's own words is a state of the queue and not a duration,
and the round's change makes that the only thing it can be.

## The change

The merge of the named control is observed through
`observe_without_waiting_for_the_after_commit_work` (`the_landing_merge`),
so the wait that names the record,
prints the steps and carries the service's log is what reads the removal.
Every later command of the control still waits for the after-commit work,
so nothing the control reads afterwards is read early.
The wait takes the bound it waits as an argument
(`the_handed_over_removal_finishes(scene, said, command_took, patience)`),
and the failure's sentence quotes that bound,
so a control that stages a slow hand-over reads the state in seconds instead of a minute.
The named control passes `HANDOVER_PATIENCE` and arms nothing.

The control `a_slow_hand_over_is_named_by_the_wait_that_reads_the_record` stages the state above:
it writes the product's own record of a removal into `pending`,
wakes the service with a commit,
holds the service at the claimed instant for 5,000 ms,
gives the wait 3,000 ms,
and requires the failure to name the claimed record,
the steps of the hand-over,
and the service's line naming the point the removal was held at.
It is red on the tree before the change,
by its own assertion,
and green after it.

## A run whose failure named its own cause

The six controls of the module,
run on the merged tip `6720e07c1a` on a rented machine,
failed one of them,
the named control,
in 1.494 s,
and the words it failed with are the product's own:

```text
the hand-over the merge made did not finish within 60s: no record of a removal was ever written; the worktree
.../linked is still there, its registration still stands, and the queue says no record of a removal was ever written
(pending=[] claimed=[] recovering=[] done=[] failed=[])
...
monochromatic-git-policy-cli: left the worktree .../linked in place, though its branch refs/heads/feature is now on
main: process 645990 (sshd) belongs to this account, and hides its working folder, ...
```

The sweep kept the candidate for a process of the account that hides its working folder,
which is issue 6321's class,
so nothing was handed over,
the wait found no record of a removal,
and the failure quoted the product's reason for keeping it.
The same control passed in the next run of the module on the same machine,
and in the whole binary target of the round's previous tip.
So a whole run of this control has a second way to go red,
and it is the product's own answer and not a slow hand-over:
the sentence the wait now carries is what tells the two apart.

## What this does not show

- Which state the three gates met.
  No gate kept the queue when its wait gave up,
  and the measure here stages a state;
  it does not find the gate's.
- That a slow removal is what a gate met.
  The contrary is what the measure suggests:
  a slow removal would have failed the general wait first,
  and the gate's words are the hand-over's.
- That the order the wait reads the worktree and the queue in is safe.
  A removal that finishes between those two readings is named as a settled record with the worktree standing
  (line 678);
  no run has met it,
  and the one-line mend the issue names is not taken here,
  because no trace pointed there.
- The whole gate:
  the round ran the crate's two targets on a rented machine,
  never the gate's container.
