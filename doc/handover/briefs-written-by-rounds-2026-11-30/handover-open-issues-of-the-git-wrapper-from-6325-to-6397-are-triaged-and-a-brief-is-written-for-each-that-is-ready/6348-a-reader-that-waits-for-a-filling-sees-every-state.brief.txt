<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-a-reader-that-waits-for-a-filling-sees-every-state-it-moves-through
KIND: test
ISSUES: 6348
TITLE: The wait a filling's reader uses never answers that the record stands in no state while the queue does hold it.
CPU: 400
MEMORY: 24G
QUOTE: AGENTS.md :: A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise; report the measured cause, never host load.
QUOTE: AGENTS.md :: A guard test proves nothing until shown to fail: commit it, remove the guard, rebuild, run, restore; restoring discards uncommitted work on that file.
REPORT: whether the failure held and what showed it; the plant that produces the message on demand and its red run; the order the reader now uses and each state it names the record in; the tree's own count of schedules or samples, if you take one; what you did not verify, and why.
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`.
Commits,
merges and pushes it cannot finish itself are handed to a long-lived commit service as work items,
each a file that moves between state folders of a work directory:
`pending`,
`recovering`,
`claimed`,
`held`,
`done` and `failed`.
A test that wants to know how one of those items ended has to wait,
because the service moves the item while the test reads.

One such wait is `a_filling_that_did_not_run_to_its_end`,
at `package/git-policy/cli/src/native/binary/binary_support_package_filling.rs:103`,
and its control is `a_filling_the_queue_holds_is_waited_for_rather_than_called_a_failure`,
at `package/git-policy/cli/src/native/binary/binary_support_package_filling_tests.rs:291`.
The reader reads the state folders one after another through `where_the_filling_stands` (`:180`) and `stands_in` (`:205`):
`done` first,
then `failed`,
then `held`,
`pending`,
`recovering` and `claimed`,
and it answers `Standing::Nowhere` when none of them holds the record,
which the message prints as `no state of the work directory`.

The control queues one record,
moves it from `pending` into `held`,
starts a thread that sleeps 200 ms and then renames it into `done`,
and calls the reader once.
It failed in one whole container gate on 2026-11-22,
in the gate of another branch,
at test 9342 of 9908,
after 5.581 s,
with

```text
a filling the queue held while it ran and settled in done did not fail: Some("the filling of /work/package/git-policy/cli/target/gate-fixtures/native-binary-269931-filling-held-then-done/deeper/stale did not run to its end, so no byte was ever displaced for this control to read: its record stands in no state of the work directory of /work/package/git-policy/cli/target/gate-fixtures/native-bina
```

which is the issue's kept text,
cut where its own record cut it (issue 6348).
The control passed in every other gate run of that day.
The integration pass for issue 6345 had shown,
with widened windows only,
that the test support's other wait reads `pending`,
then `claimed`,
then `recovering`,
while a record moves `pending` to `recovering` to `claimed`.

A record standing in one folder and then in another is a rename,
and a rename is atomic,
so a reader that reads every state of the queue and finds the record in none of them has read one folder before the move and another after it.
The project's rule for a control that passes alone and fails in its suite is `AGENTS.md` `SUF`:
"A test that passes alone but fails in its suite is a contention or ordering defect until measured otherwise;
report the measured cause,
never host load."

## Your task

One thing:
the wait a filling's reader uses must never answer that the record stands in no state while the queue does hold it.
Find,
first,
which orders of the reader's reads and the record's moves produce that answer,
and show one of them;
then make the read answer from something the record cannot pass without the read seeing it.
Nothing outside this wait is your change,
unless the product's own code makes a record temporarily exist in no state.

## What the build has to meet

1. **The cause first,
   planted and shown.**
   A plant that produces this message on demand,
   with no host load and no timing luck:
   the package's guide has the seams such a control uses.
   Quote the plant's red run in your report,
   and say which orders the plant covers and which it does not.
2. **The rule the reader has to keep.**
   A record is in exactly one state at every moment,
   so the wait's answer has to be a state it has named,
   or the settled state;
   and a wait that ends at its patience bound has to say the record is still open rather than give a verdict it did not see.
   Where a plant cannot reach an order that a thread's stall can,
   say so,
   and say what the read now does there.
3. **What a person sees afterwards.**
   This control prints nothing a person reads,
   so what changes for a person is the message a real failure gives:
   it must name the state the record stands in,
   and it must say the record is still open where the wait ran out.
   Show both messages,
   before and after.
4. **The other wait of the same shape.**
   `settle_service_work` at
   `package/git-policy/cli/src/native/binary/binary_support_observation_waiting_for_the_after_commit_work.rs:204` reads its folders in its own order and carries its own note about the schedules three samples close and the ones they miss.
   Read it,
   and say in your report whether the order you chose for the filling's reader would change what that wait misses,
   without changing it in this task.

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both before your first change.
`AGENTS.md` `GFP`:
"A guard test proves nothing until shown to fail:
commit it,
remove the guard,
rebuild,
run,
restore;
restoring discards uncommitted work on that file."

**The tasks to run once,
after the last change**:
`mise run //package/git-policy/cli:native:clippy`,
and `mise run //package/git-policy/cli:native:clippy:test-only-switches` where a line you wrote is behind that switch,
and `mise run //package/git-policy/cli:native:test:binary:host -- binary_support_package_filling` and
`mise run //package/git-policy/cli:native:test:binary:host -- binary_support_observation`.
A round runs no whole container gate (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"A round runs no whole container gate").

## What the report must say

How the failure was found and what it was;
the plant,
quoted red;
the order the reader now uses,
and which state it names the record in at each move a plant can force;
how the wait's patience bound is reported;
the two messages a person reads,
before and after;
what `settle_service_work` would gain or lose from the same order;
each task you ran and what it answered;
what you did not run,
and why.
Every claim about behaviour says what it rests on:
a real invocation,
the producer's source,
or a stand-in.
