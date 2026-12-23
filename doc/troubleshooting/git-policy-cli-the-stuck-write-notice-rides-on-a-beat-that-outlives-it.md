# The stuck-write notice rode on a beat whose read outlived it, and reached its waiting client after the client's ceiling

Unapproved and non-final:
the owner declares completion.

## What this page holds

A commit queued behind a branch write that never returns is told,
while it waits,
what the service is stuck in.
That notice reached the client after the client's ceiling in a capped threaded run of `landing::service_land`,
and the cause was not the client's ceiling:
the writing task dropped a note whose read answered a moment after the beat's own wait for it,
and spent another whole beat before writing words it already had.

The control that failed is
`landing::service_land::hung_write_tests::a_commit_queued_behind_a_branch_write_that_does_not_return_is_withdrawn_at_its_ceiling_naming_the_write`,
at its assertion `the client was told while it waited`
(`src/native/landing/service_land_hung_write_tests.rs`).
The round `bf03b05834` named this cause with file and line and did not mend it;
this page records the measurement,
the cause and the mend.

## Symptom

The clock the failing assertion prints,
from the steps the control's own fixture records
(kept log of the round `bf03b05834`,
`rented-es-r1-attributed-threaded-run-3`):

```text
+    3043.5ms busy                     service/note-asked first
+    3139.9ms busy                     service/note-asked second
+    3171.2ms busy                     service/note-read-began first
+    4158.4ms busy                     service/note-read-began second
+    4158.5ms busy                     service/note-read-ended-with-words
+    4177.6ms busy                     service/note-asked first
+    5143.1ms busy                     service/note-asked second
+    5145.2ms s                        client/ceiling second
```

The second client's beat asked for the note at 3139.9 ms.
Its read got a place of the blocking pool at 4158.4 ms,
1018.5 ms later and 18.5 ms after the beat's own one-beat wait gave up,
and it had the words at 4158.5 ms.
Nothing was written.
The next beat came at 5143.1 ms and the client's ceiling (`SECOND_CEILING`,
`src/native/landing/service_land_hung_write_tests.rs`) at 5145.2 ms,
so the notice arrived after the wait it was for.

## Root cause

Two facts together.

The note's read is a job of the blocking pool
(`src/native/service/service_server_connection_handling_the_note_of_a_stuck_landing.rs`,
`note()`),
and the pool is exactly as wide as the runtime's workers:

```rust
// src/native/foundation/the_build_of_the_process_runtime.rs, in multi_thread
return tokio::runtime::Builder::new_multi_thread()
    .worker_threads(workers)
    .max_blocking_threads(blocking)
    .thread_stack_size(crate::runtime_plan::THREAD_STACK_BYTES)
    .thread_name("git-policy-worker")
    .enable_all()
    .build();
```

On one processor that width is one
(`foundation/parallel_budget.rs`,
`HostResources::read`;
`foundation/runtime_plan.rs`,
`plan_with_workers`,
whose `blocking_threads` the process's own budget repeats in `foundation/blocking_jobs_within_the_budget.rs`,
`decide_the_budget`).
A capped threaded run runs every test of the module as a thread of one process on one processor,
so every other fixture's blocking job stands in front of this note's read,
and the read waits about a second for its place.

The writer,
before the mend,
gave that read exactly one beat and then dropped the answer:

`src/native/service/service_reply.rs` at `936d42cf95`,
inside the `Err(_every_passed)` arm:

```rust
if !write_line(stream, &ServiceMessage::Heartbeat).await {
    return;
}
// A note still unanswered one beat later is left for the next beat, which waits for that same read rather than
//  starting another behind a storage that is already late.
if let Ok(Some(notice)) = tokio::time::timeout(every, note.note()).await
    && !write_line(stream, &notice).await
{
    return;
}
```

`every` is `HEARTBEAT_EVERY`,
one second (`src/native/service/service_protocol_messages_and_name_checks.rs`).
When the read's answer came after that timeout,
the words were written only at the beat after the next one,
because the beat that follows is due only after another whole `every` with nothing queued.
That is one whole beat of the person's wait spent on nothing,
and a client ceiling nearer than two beats then ends the wait before the words come.

## The mend

`src/native/service/service_reply.rs`,
`write_the_interval`:
each interval of a client's wait opens by asking for its note once and holding that read,
ends with its beat,
and watches three things at once while it runs,
with a queued message first:

```rust
let met: WhatTheWaitMet = tokio::select! {
    // A queued message comes first, so an answer is never written behind a notice queued after it,
    //  and the beat comes before the note, as it always did.
    biased;
    heard = messages.recv() => WhatTheWaitMet::Message(heard),
    () = tokio::time::sleep_until(ends_at) => WhatTheWaitMet::BeatDue,
    words = &mut reading, if !answered => WhatTheWaitMet::Note(words),
};
```

Three things follow,
and each is one of the two halves of the cause:

- the ask opens the interval,
  so the read's turn ends inside the interval rather than one interval after the beat
  (in the red above the ask came at the beat's instant,
  3121.3 ms,
  and its turn at 4167.5 ms,
  which is one interval later and past the ceiling);
- the words are written when the read answers,
  and never held for the beat behind it;
- the beat is written at its own instant whatever the read is doing,
  because that instant is one arm of the same wait and never an `await` after the read,
  so a read that outlives many intervals never takes the proof of life away.

Two things a person already reads are kept as they were,
because the first interval of a wait is not yet a wait that has mattered:

- the beat is written before the note's words:
  in that first interval,
  which has no beat behind it,
  the words a read answers with before its beat wait for it,
  so the first line after a request is still its beat;
- the first ask asks only for the words of a write that has already gone past the board's threshold,
  not for the words that say this commit is inside a write
  (`StuckNotice`,
  `asked`).
  It comes before the landing has had a beat to show which write the person waits on,
  and the next interval's ask stands at the first beat,
  where that notice was always asked.
  So a write that begins and ends inside the first interval is never announced,
  and a write that is still running is named by the words its own read then gives,
  once per write a landing goes through and never twice.

That first ask is cheap on purpose:
it reads the board's step file once,
where a whole note reads the journal's records three or four times.
The pool this read waits in is one thread wide in a capped run,
and a first ask that read everything made the notice asked at the first beat wait behind it:
`landing::service_land::hung_write_tests::a_commit_inside_a_write_says_nothing_of_it_before_its_wait_has_mattered`
was red 9 of 22 capped threaded runs with the whole note asked at the connect,
and 0 of 12 with the step file alone.

A message the landing queued is still written before any notice that stands after it in the queue,
and the read is asked once per interval and held until it answers,
which is what keeps a second read from queueing behind a storage that is already late:
`StuckNotice` no longer keeps a read of its own for that
(`src/native/service/service_server_connection_handling_the_note_of_a_stuck_landing.rs`,
`note()`),
because the state it kept (a writer that stopped waiting for a read) no longer exists.

Neither a longer ceiling nor a retry is the mend:
a longer client ceiling spends a person's wait on our lateness,
and a retry of the note's read queues a second read behind the one already out.

What the mend does not do is shorten the read's turn:
the pool is one thread wide in this shape
(`the_build_of_the_process_runtime.rs`,
`max_blocking_threads`),
and a client whose ceiling is nearer than one turn plus the interval it was asked in would still end before its notice.
Two intervals is what the controls ask for,
and one turn is what the read costs.

## Verification

The control is
`service::service_reply::tests::a_notice_whose_read_gets_its_turn_a_beat_late_reaches_the_client_before_its_ceiling`
(`src/native/service/service_reply_tests.rs`).
It stages the state in one process:
a note of the control's own whose read answers one beat and a quarter after it is asked,
which is what the pool's one shared place costs it in the queued control (1046.1 ms for a beat of 1000 ms),
and a client that waits two beats for its notice,
which is the queued control's own ceiling.
The control asserts the notice comes inside those two beats.

- Red by name with the pre-mend writer in place for one run
  (`git show 936d42cf95:package/git-policy/cli/src/native/service/service_reply.rs`),
  on a rented machine of the round's own (prefix `et-`),
  `native:rented:test` filtered `service::service_reply::tests`:
  `10 tests run: 8 passed, 2 failed`,
  the control's own line being
  `panicked at src/native/service/service_reply_tests.rs:567:13: the notice had not come 2s after the wait began, though its read takes 1.25s and a turn of the pool is one beat`.
  A failed assertion,
  not a build.
- Green after the mend in the same module,
  in `service::` and in the capped threaded run of `landing::service_land`.

## What does not work, and why

- **A longer client ceiling.**
  A person's wait is the thing the notice is for;
  lengthening it makes our lateness the client's cost,
  and the same defect comes back the next time the pool is busy.
- **A second read when the first is late.**
  Two reads queue behind each other in the same pool,
  so the second answer is later than the first,
  and each holds a thread every other waiting client needs.
- **A wider blocking pool for this note.**
  The pool's width is the runtime's width
  (`the_build_of_the_process_runtime.rs`),
  and raising it for a capped run raises the blocking work the whole process may run at once,
  which the budget exists to bound.
- **Awaiting the note before writing the beat.**
  A writer that waits for the read before it writes the beat is the shape whose 27 to 32 s silence this service
  already measured
  (`doc/troubleshooting/git-policy-cli-service-answers-a-commit-late-while-a-round-is-busy.md`).

## Upstream filing

Nothing to file:
the writer,
the pool's width and the control are this repository's own code,
and no other project's program is involved.

## How to repeat it

On a machine that holds this worktree's tree and build folder,
with the environment the rented action sets
(`package/git-policy/cli.container-tests/src/remote_machine_script.rs`,
`action_script_of`):

```sh
# package/git-policy/cli: the control alone, one process
cargo nextest run --locked --offline --lib --features test-only-switches --no-fail-fast service::service_reply::tests

# package/git-policy/cli: the module whose control was red, as threads of one process on one processor
taskset --cpu-list 0 cargo test --locked --offline --features test-only-switches --lib --no-fail-fast landing::service_land -- --test-threads=8
```
