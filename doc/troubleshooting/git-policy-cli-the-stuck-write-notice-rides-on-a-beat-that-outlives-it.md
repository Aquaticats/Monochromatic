# The stuck-write notice rode on a beat whose read outlived it, and reached its waiting client after the client's ceiling

Unapproved and non-final:
the owner declares completion.

## What this page holds

A commit queued behind a branch write that never returns is told,
while it waits,
what the service is stuck in.
That notice reached the client after the client's ceiling in a capped threaded run of
`landing::service_land`,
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
1018.5 ms later and 18.5 ms after the beat's own
one-beat wait gave up,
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
// src/native/foundation/the_build_of_the_process_runtime.rs
return tokio::runtime::Builder::new_multi_thread()
    .worker_threads(workers)
    .max_blocking_threads(blocking)
```

On one processor that width is one
(`foundation/parallel_budget.rs`,
`HostResources::read`;
`foundation/runtime_plan.rs`,
`plan_with_workers`,
whose `blocking_threads` the process's own budget repeats in
`foundation/blocking_jobs_within_the_budget.rs`,
`decide_the_budget`).
A capped threaded run runs every test of the module as a thread of one process on one processor,
so every other fixture's blocking job stands in front of this note's read,
and the read waits about a second for its place.

The writer,
before the mend,
gave that read exactly one beat and then dropped the answer:

```rust
// src/native/service/service_reply.rs, before this round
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
`write_a_beat_and_its_note`:
the beat is written,
then its note's read is asked once and held,
and the wait inside that beat watches three things at once,
with a queued message first:

```rust
let met: WhatTheWaitMet = tokio::select! {
    // A queued message comes first, so an answer is never written behind a notice queued after it.
    biased;
    heard = messages.recv() => WhatTheWaitMet::Message(heard),
    words = &mut reading => WhatTheWaitMet::Note(words),
    () = tokio::time::sleep(every) => WhatTheWaitMet::BeatDue,
};
```

So the words go the moment the read answers,
a read that outlives many beats keeps the beats going (each `BeatDue` writes another heartbeat),
and a message the landing queued is still written before any notice that stands after it in the queue.
The read is asked once per beat and held until it answers,
which is what keeps a second read from queueing behind a storage that is already late:
`StuckNotice` no longer keeps a read of its own for that
(`src/native/service/service_server_connection_handling_the_note_of_a_stuck_landing.rs`,
`note()`),
because the state it kept (a writer that stopped waiting for a read) no longer exists.

Neither a longer ceiling nor a retry is the mend:
a longer client ceiling spends a person's wait on our lateness,
and a retry of the note's read queues a second read behind the one already out.

## Verification

The control is
`service::service_reply::tests::a_note_that_answers_after_its_beat_reaches_the_client_before_the_beat_behind_it`
(`src/native/service/service_reply_tests.rs`),
which stages exactly that state with a note of the control's own:
its read answers a quarter of a beat after the beat's wait gave up,
and the control asserts the words reach the
client within a beat and a half of that beat.

- Red by name before the mend,
  on a rented machine of one round's own (prefix `et-`),
  `native:rented:test` with the filter `service::service_reply::tests`:
  `10 tests run: 9 passed, 1 failed`,
  a panicked assertion at `service_reply_tests.rs:534`:
  `the note's read answered 1.25s after the beat that asked for it, and its words had not come 1.5s after that beat`.
  The log is the round's own kept page,
  not this repository's.
- Green after the mend in the same module and in the capped threaded run of `landing::service_land`.

## What does not work, and why

- **A longer client ceiling.**
  A person's wait is the thing the notice is for;
  lengthening it makes our lateness the client's cost,
  and the same defect comes back the next time the pool is
  busy.
- **A second read when the first is late.**
  Two reads queue behind each other in the same pool,
  so the second answer is later than the first,
  and each holds a thread every other waiting client needs.
- **A wider blocking pool for this note.**
  The pool's width is the runtime's width
  (`the_build_of_the_process_runtime.rs`),
  and raising it for a capped run raises the blocking work the whole process may run at once,
  which the budget exists to bound.
- **Writing the note before its beat.**
  That is the shape whose 27 to 32 s silence this service already measured
  (`doc/troubleshooting/git-policy-cli-service-answers-a-commit-late-while-a-round-is-busy.md`).

## Upstream filing

Nothing to file:
the writer,
the pool's width and the control are this repository's own code,
and no other project's program is involved.

## How to repeat it

On a machine that holds this worktree's tree and build folder,
with the environment the rented action sets
(`bin/native-rented-machine-command.ts`,
`actionScriptOf`):

```sh
# package/git-policy/cli: the control alone, one process
cargo nextest run --locked --offline --lib --features test-only-switches --no-fail-fast service::service_reply::tests

# package/git-policy/cli: the module whose control was red, as threads of one process on one processor
taskset --cpu-list 0 cargo test --locked --offline --features test-only-switches --lib --no-fail-fast landing::service_land -- --test-threads=8
```
