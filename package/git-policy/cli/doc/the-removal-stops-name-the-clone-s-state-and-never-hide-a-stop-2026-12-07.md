# The removal's stops name the clone's state and never hide the stop they interrupted

Round of 2026-12-07.
Unapproved and non-final.
Only the owner declares work complete,
and every claim below rests on the source it quotes,
on a control whose log the round kept,
or on a command whose output is quoted.

This page answers findings L1,
L2 and L3 of the second-pass read of `0.6.1-alpha.67`
(`doc/second-pass-read-of-0.6.1-alpha.67-of-2026-12-07-the-removal-and-what-ends-processes.md`),
and the unmended comment its case 3 names.
It is the branch's own record of the change:
the round's report and its logs live in the round's scratch folder,
which expires,
so every fact a reader needs is here.
The page it stands beside,
`doc/the-removal-stop-sentences-name-the-unmount-and-quote-the-slot-2026-12-07.md`,
mended the resumed entry's publish stop and left three things open:
this round answers two of them and the third stands,
and its last item,
the clause about a later release's grammar,
is what step 2 below answers.

## Step 1: the plan-write stop takes the state of the site it stands at

At `0.6.1-alpha.67` one sentence stood at every site of `RemovalStop::ThePlanCouldNotHoldTheAnswer`:

```console
# git:287ba7dd4d:package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_stop_sentences.rs
the destruction plan at {} could not hold an answer the kernel gave ({said}), so the plan now says less about this clone's own snapshots than the pool does. No further request was sent, the clone stands, and the intent and the plan are kept.
```

"the clone stands" was false at the two sites where the pool had proved the clone gone,
unproved where the destroy was asked and its effect was not read,
and silent about the slot at all of them.
Every site is after the clone left its slot,
because the entry unmounts the clone before it writes a plan at all.

The stop now carries what became of the clone,
and the sentence says the unmount in every case,
then the state,
then the way back that state has with the slot quoted:

```console
# package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/the_sentences_of_a_plan_write_and_the_unmount.rs
the destruction plan at {} could not hold what this removal had to record ({said}). This removal had already unmounted the clone from its slot{the_slot} before it wrote, so the slot's own folder holds no clone any more. {the_state} No further request was sent, and the intent and the plan are kept. Ways forward: repair what refused the write, then {the_way_back} Read the plan's file in the wrapper's plan folder and the clone's own snapshots too; a name the plan calls `planned` may already be gone, and a later attempt settles such a name by a fresh read before anything is sent for it.
```

The sentence of each state is:

```console
# package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/the_sentences_of_a_plan_write_and_the_unmount.rs
The pool has proved the clone destroyed, so nothing of it stands.
This removal asked the pool to destroy the clone and the pool has not proved whether it took it, so whether the clone stands is unproved.
The clone still stands on the pool.
```

The way back each state has:

- `WhatBecameOfTheClone::Destroyed`:
  the removal again,
  because `cancel-worktree-removal` refuses a clone that is gone
  (`src/native/worktree_clone_removal_cancel/cancel_refusal.rs`,
  `TheHeadIsGone`).
- `WhatBecameOfTheClone::Unproved`:
  the removal again,
  which proves the absence first,
  or the cancellation command where the pool still answers the clone.
- `WhatBecameOfTheClone::Standing`:
  the cancellation command while the plan records nothing destroyed,
  or the removal again.

The state each site hands in,
by the function that writes the plan:

- `removal_head_destroy.rs`,
  `destroy_the_head`:
  the `requested` line before the destroy is asked is `Standing`,
  the three `unknown` words are `Unproved`,
  and the head's own word after its proof is `Destroyed` when the pool proved the clone gone
  and `Standing` when the pool still answers it.
- `removal_completion_head_present.rs`,
  `publish_the_plan` and `send_the_remaining`:
  `Standing`,
  because the clone answers the pool until the head destroy runs.
- `removal_completion_head_gone.rs`:
  `Destroyed`,
  because the plan's head word was already `gone` and the absence proof was read again.
- `removal_destruction.rs` and `removal_entry_unmount_and_plan.rs`:
  `Standing`.
- `removal_snapshot_settlement.rs`,
  `push_a_line` and `amend_the_plan`:
  the state the caller names,
  and a slot of `None`,
  because these two builders stand before a destroy is asked and carry no slot.
  The sentence names `cancel-worktree-removal -- <slot>` for them rather than quoting a name it has not got.

## Step 2: a refused write is worded as a refused write

`PlanRefusalCause::Unreadable` answered both a record this build could not read and a write the filesystem refused,
so a refused write printed "could not be read" and ended
"a later release that knows a newer grammar reads it without changing anything".
The two causes are read apart now:

- `PlanRefusalCause::Unreadable` keeps its clause and that ending,
  which is a read's.
- `PlanRefusalCause::Unwritable` is "could not be written",
  and its sentence ends:

  ```console
  # package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/plan_refusal.rs
  Ways forward: mend what the operating system named, whether that is the space, the mode or the permission of the folder the plan is filed in, and run the removal again, which writes the plan afresh; a later release's grammar does not decide a write the filesystem refused.
  ```

  The operating system's own error stands in the backticked words the sentence already carried.

`plan_publication.rs` files the folder's creation and the plan's write under `Unwritable`,
and the read paths of `plan_reading.rs` keep `Unreadable`.

## Step 3: a plan write never hides the stop it interrupted

Two arms of `destroy_the_head` published an `unknown` word and then returned the plan's stop with a `?`,
so the stop the arm was about to take,
`TheCloneNameWasReused` or the absence probe's `DidNotAnswer`,
was replaced by the plan's refusal:

```console
# git:287ba7dd4d:package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_head_destroy.rs
request.plan.head = HeadWord::Unknown;
publish(request)?;
return Err(RemovalStop::TheCloneNameWasReused {
```

The arm's stop is read first now,
and the refused write follows it as a second sentence,
which is `RemovalStop::TheStopAndThePlanWriteThatFailed`:

```console
# package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/the_sentences_of_a_plan_write_and_the_unmount.rs
    return format!("{the_stop_sentence}\n{the_plan_write_sentence}");
```

The arm hands that builder the two sentences,
each read through its own stop's `message`.

The head's own step cannot build the stop a refused head leaves to its caller,
so `HeadDestroyed` carries the write that refused (`the_write_that_failed`),
and `removal_completion_head_present.rs` adds it to the stop its own word took,
`TheDestroyStillMetAHolder`,
`TheHeadDestroyWasRefused`,
or the cancellation the arm's stop point makes.
A head the pool proved gone keeps its own stop:
the destroy this run made is the fault to read first,
and the plan's refusal follows it as that stop's own sentence.

## Step 4: the stops after the unmount say the clone left its slot

Five stops are raised both before and after the unmount,
so their own sentences cannot carry the clause:
`DoesNotAnswer`,
`IdentityDiffers`,
`NoRunNonce`,
`NoOwnerIdentity`
and `ASnapshotIsNotTheRecordedOne`.
`RemovalStop::after_the_unmount` wraps one of them,
and only one of them,
in `RemovalStop::TheCloneIsUnmountedBeforeThisStop`,
whose sentence is the stop's own followed by:

```console
# package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/the_sentences_of_a_plan_write_and_the_unmount.rs
This removal had already unmounted the clone from its slot `{slot}` before this stop, so the folder the slot names holds no clone any more. Ways forward: `git monochromatic-git-policy-cli cancel-worktree-removal -- {quoted_slot}` puts the clone back at its slot where the plan records no destroy, and refuses where one stands recorded, or run the removal again once what this stop names is repaired.
```

It is added at the points where the removal knows the clone left its slot:
the registration's second proof and the plan's own facts,
in both entries of `removal_entry_unmount_and_plan.rs`,
the settlement of the recorded names there,
and every step of the two completion paths after the entry,
which are `removal_completion_head_present.rs` and `removal_completion_head_gone.rs`.
A stop of the same five kinds raised before the unmount keeps the words it had,
and a stop wrapped twice says the clause once.

## Step 5: the comment the read's case 3 names

The comment at `worktree_clone_forced_removal/the_stops_the_act_makes_tests.rs` read,
in its own words,
"The gate of 2026-12-04 met exactly that:",
and "that" pointed at the sentence before it,

a neighbour's end reported by a reader that walked the whole tree,
while its continuation described another incident:
the control named this machine's first process and the runner took the `SIGTERM`
(`doc/troubleshooting/a-gate-test-that-signalled-the-first-process-of-its-container.md`).
It reads,
in its own words,
"The gate of 2026-12-04 met the second of those two shapes rather than that neighbour:"
now.

## The control

`worktree_clone_removal_proof_and_plan::removal_head_destroy::tests::a_plan_write_that_refuses_after_the_pool_proved_the_clone_gone_says_the_clone_is_gone`
drives one head destroy over a healthy fixture with a device that takes the destroy and hides the
clone from the absence proof,
and arms `private_storage`'s `AFTER_THE_STAGING_FILE_IS_WRITTEN` to refuse every plan write after the first,
which is the `requested` line the step must land before it asks.
It reads the stop's sentence and asserts that it names the unmount and the slot,
that the pool proved the clone destroyed,
that it is worded as a write and not as a read,
and that it never says the clone stands.
It also asserts that the plan's file still holds `requested`,
because the write that refused changed nothing.

Two controls beside it were written with the change:
`removal_stop::tests::every_state_of_a_refused_plan_write_says_where_the_clone_is_and_the_way_back`
reads all three states' sentences,
and and `removal_stop::tests::a_stop_after_the_unmount_says_the_clone_left_its_slot_and_the_way_back` reads the clause,
its quoted slot and its once-only addition.

## What the existing controls read now

One control's expectation moved with the change and no assertion was dropped:
`removal_entry::tests::a_registration_swapped_during_the_unmount_stops_the_plan`
reads the identity refusal inside the clause that says the clone left its slot,
and asserts the slot the clause names and the field the inner refusal names.

## Where the words live

The sentences this round writes sit in files of their own beside the ones they left,
because three files the round touched reached the repository's code-line bound:

- `the_sentences_of_a_plan_write_and_the_unmount.rs`:
  the sentence of a refused plan write,
  the clause a stop after the unmount carries,
  and the builder that reads an arm's sentence before the plan write's.
- `the_plan_writes_of_the_head.rs`:
  the head destroy's plan writes,
  the value a refused one answers,
  and the stop that carries it beside the stop an arm took.
- `the_snapshot_requests_of_the_head_present_path.rs`:
  the pass that settles the plan's names and sends its remaining snapshots,
  and the plan write each answer leaves.
- `the_settling_command_sentences.rs`:
  the two sentences that name the settling command of a slot whose clone is gone.
- `the_slot_claim_sentences.rs`:
  the two sentences about who holds a slot's claim.
- `the_head_destroy_stop_sentences.rs`:
  the two sentences a head destroy's own refusal prints.
- `the_lineage_refusal_sentences.rs`:
  the eight sentences of the refusals the proof makes before the first delete,
  which the walk over every stop asks before its own arms
  (the shape `removal_force_refusal_sentences.rs` already has).

The source guard that reads every printed command keeps a ledger of the places that print a value
with no end-of-options mark.
Its entry for the settling command's four placeholders moved with those sentences,
from `removal_stop_sentences.rs` to `the_settling_command_sentences.rs`,
and it keeps the count and the class it had,
because the settling grammar refuses the mark.
The list only shrinks,
so no entry was added.

## The tree these sentences were checked on

`main` took step 6 of the wrapper's source layout plan (`882ec1ab4a`),
which gave every `use` and every qualified path the folder its module lives in
and deleted the crate root's re-exports.
This branch is merged onto it:
the three places where the two changes met are in the round's report,
and the thousands of paths this page does not quote are step 6's own.
Nothing on this page changed meaning,
and the branch's four checks were run again on the merged tree.

## What is open

- No real run has met any of these stops.
  The controls above build the sentence a stop prints;
  none of them is a removal a person ran.
- The two builders of `removal_snapshot_settlement.rs` hand in no slot,
  so their sentence names `cancel-worktree-removal -- <slot>` rather than a quoted one.
  The read's case 2 reasons that neither is reached as a refusal:
  the parser refuses the plans they would refuse on,
  and `push_a_line` takes the highest attempt plus one.
- The `DoesNotAnswer` a head destroy's absence probe answers stands after the unmount too,
  and this round leaves it as it was:
  the clause is added at the points the read's L3 names,
  and that stop is the arm of the `unknown` word whose own sentence says the absence is unproved.
