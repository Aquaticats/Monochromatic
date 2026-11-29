# `@monochromatic-dev/test-harness-core` test harness: confusing error chains with duplicate describes, skipped tests after first failure, shared-state flakes, assertion-count + sinon-restore pitfalls

This file groups five independent quirks of the in-tree test harness
(`@monochromatic-dev/test-harness-core`).
 Each gets its own canonical
section.

---

## Bug 1: Duplicate `describe` names at the same scope produce ambiguous error chains

### Symptom

Test output reports a failing test under the wrong suite name,
 or
two suites print the same name,
 making it hard to locate the
actual failure:

```text
FAIL  suite-name > test-a   ← which "suite-name"?
FAIL  suite-name > test-b   ← (there are two)
```

### Root cause

`describe` propagates child failures as
`new Error(name, { cause: childError })`.
 When two sibling
describes share the same `name`,
 both errors wrap their causes with
the same message string.
 The runner's output cannot distinguish
them;
 the cause chain is technically correct (the `cause` field
preserves the inner error),
 but the human-readable summary loses
the disambiguation.

The harness does not merge or deduplicate suites with the same name
(unlike bun:
test's reporter),
 so the output prints both with their
shared name verbatim.

### Verification

Version under test:
 `@monochromatic-dev/test-harness-core` at workspace
HEAD.

Reproduce:

```ts
await describe({
  name: 'root',
  children: [
    describe({ name: 'dup', children: [it({ name: 'a', fn: () => {
      throw new Error('boom',);
    }, },),], },),
    describe({ name: 'dup', children: [it({ name: 'b', fn: () => {}, },),], },),
  ],
},);
// Output: both "dup" lines visible; failure attribution requires
// reading the cause chain manually.
```

### Verified workaround

Keep `describe` names unique within a scope:

- Prefer `functionName.name` for imported functions;
   that is
  inherently unique per import.
- Use region markers (`//region X` / `//endregion`) to visually
  separate groups and catch accidental duplication during review.

Tradeoff:
 enforced by convention,
 not by the runner.
 A future
linter rule could detect duplicates but is not in place.

### What does not work

- Renaming nested suites only:
   top-level duplicates still produce
  the ambiguous chain.
- Relying on the cause chain in output:
   present but not surfaced
  by the default reporter.

### Why we do not file this upstream

The runner is in-tree.
 Walking the 5 constraints as if `module-test`
were the upstream:

1.  **Is it really upstream's fault?
    ** Borderline.
     Deduplication
    matching bun:
    test's reporter would help but adds complexity.
2.  **Can upstream fix it?
    ** Yes;
     augment the reporter to mark
    duplicates with a suffix or path.
3.  **Are they supporting this use case?
    ** The runner accepts any
    name;
     duplicates are not rejected.
4.  **Will they likely fix it?
    ** Not at this priority.
5.  **Have we prototyped a minimal fix?
    ** No.

Decision:
 keep the convention rule.

---

## Bug 2: Multiple top-level `await describe(...)` calls; first failure skips the rest

### Symptom

A test file has multiple top-level `await describe({ ... })` calls.
The first one fails;
 the second never runs:

```text
FAIL  suite A > test-1
(no further output for suite B; process exits)
```

### Root cause

`describe` throws on child failure.
 Multiple `await describe(...)`
at the top level means a throw in the first kills the surrounding
module evaluation,
 so subsequent describes never reach the
scheduling step.

### Verification

```ts
await describe({ name: 'A', children: [it({ name: 'fails', fn: () => {
  throw new Error('boom',);
}, },),], },);
await describe({ name: 'B',
  children: [it({ name: 'never runs', fn: () => {}, },),], },);
// Suite B is silently skipped.
```

### Verified workaround

Wrap all suites in a single empty-named parent describe.
 The empty
parent runs children through `Promise.allSettled`,
 so every suite
executes regardless of earlier failures:

```ts
await describe({
  name: '',
  children: [
    describe({ name: 'A', children: [...] }),
    describe({ name: 'B', children: [...] }),
  ],
});
```

Tradeoff:
 every test file has a wrapper at the top.
 Trivial
boilerplate but easy to forget;
 reviewing for two top-level
`await describe(...)` calls is the simplest catch.

### What does not work

- Wrapping each describe in its own try/catch:
   catches the error,
  but the runner does not see the original failure for reporting.
- Using `Promise.all` over `Promise.allSettled`:
   same fail-fast
  behaviour as sequential awaits.

### Why we do not file this upstream

1.  **Is it really upstream's fault?
    ** Borderline.
     The throw-on-fail
    contract is intentional;
     the wrapper pattern is the documented
    shape.
2.  **Can upstream fix it?
    ** Could change top-level behaviour to use
    `allSettled` implicitly,
     but that hides bugs where the file
    forgets to declare a parent.
3.  **Are they supporting this use case?
    ** Yes;
     the wrapper pattern
    is documented.
4.  **Will they likely fix it?
    ** No.
5.  **Have we prototyped a minimal fix?
    ** N/A.

Decision:
 keep the wrapper convention.

---

## Bug 3: Concurrent tests sharing mutable state interfere

### Symptom

Tests pass individually but fail when run together.
 Assertions see
values written by another test.
 Failures depend on execution order
and are flaky on reruns.

### Root cause

Children of a describe run concurrently by default (via
`Promise.allSettled`).
 Tests that mutate module-level state
(counters,
 caches,
 singletons) race with their siblings.

### Verification

```ts
// module under test:
let counter = 0;
export function increment(): number {
  return ++counter;
}

// tests:
describe({
  name: 'counter',
  children: [
    it({ name: 'first call returns 1',
      fn: ({ expect, },) => expect(increment(),).toBe(1,), },),
    it({ name: 'second call returns 2',
      fn: ({ expect, },) => expect(increment(),).toBe(2,), },),
  ],
},);
// Both run concurrently; one of them returns 2 first, the other returns 1,
// the assertion ordering breaks.
```

### Verified workaround

Isolate state per test (preferred):
 create fresh state inside each
`fn`,
 so siblings cannot interfere.

When shared state is unavoidable,
 set `concurrency: 1` on the
describe:

```ts
describe({
  name: 'shared resource',
  concurrency: 1,
  children: [
    it({ name: 'first', fn: async () => {/* ... */}, },),
    it({ name: 'second', fn: async () => {/* ... */}, },),
  ],
},);
```

Children are lazy descriptors and dispatched by the parent,
 so no
thunk wrapping is needed;
 the parent's effective concurrency is
inherited by nested describes.

Tradeoff:
 `concurrency: 1` serialises the whole describe,
 which
slows the suite.
 Use it only when isolation is genuinely
impractical.

### What does not work

- Restructuring tests to "assume execution order":
   the runner does
  not promise order;
   even with `concurrency: 1`,
   relying on order
  outside the explicit sequencing is fragile.
- Wrapping shared state in a `Map` keyed by test name:
   works but
  spreads state-tracking concerns into every test;
   the runner-level
  `concurrency: 1` is cleaner.

### Why we do not file this upstream

The default-concurrent behaviour is intentional.
 Walking the
constraints concludes:
 no upstream report;
 document the convention.

---

## Bug 4: `expect.assertions(n)` only works when destructured from the test context

### Symptom

`expect.assertions(n)` is not available on the imported `expect`:

```ts
import { expect, } from '@monochromatic-dev/test-harness-core';
// `expect.assertions` is undefined.
```

Worse,
 async tests where one branch never reaches its assertion
silently pass,
 because no count is being enforced.

### Root cause

The global `expect` (imported directly from the package) does not
support assertion counting.
 Only the scoped `expect` from the test
context (passed via `fn`'s parameter) tracks counts;
 that is the
instance that has the `assertions` method.

### Verification

```ts
import {
  describe,
  expect as globalExpect,
  it,
} from '@monochromatic-dev/test-harness-core';

await describe({
  name: 'count check',
  children: [
    it({
      name: 'scoped',
      fn: async ({ expect, },) => {
        expect.assertions(2,); // works
        expect(await fetchA(),).toBe('a',);
        expect(await fetchB(),).toBe('b',);
      },
    },),
    it({
      name: 'global',
      fn: async () => {
        globalExpect.assertions(2,); // TypeError or undefined
      },
    },),
  ],
},);
```

### Verified workaround

Always destructure `expect` from the `fn` parameter:

```ts
it({
  name: 'all branches assert',
  fn: async ({ expect, },) => {
    expect.assertions(2,);
    expect(await fetchA(),).toBe('a',);
    expect(await fetchB(),).toBe('b',);
  },
},);
```

Tradeoff:
 every test that needs assertion counting must use the
scoped form.
 The global `expect` is still useful for ad-hoc
assertions,
 but should not be used inside `fn`.

### What does not work

- Patching `expect.assertions` onto the global instance:
   the
  counter state lives in the per-test context,
   so a shimmed global
  cannot find the right counter.
- Relying on the test runner to detect unreached assertions
  heuristically:
   not implemented;
   assertion counting is the only
  guarantee.

### Why we do not file this upstream

In-tree harness.
 The scoped-only design is intentional (state lives
in the context).
 Walking the constraints concludes no upstream
report.

---

## Bug 5: `sinon` imported directly leaks stubs across tests

### Symptom

A stub installed in test A is still installed when test B runs.
Test B fails with "TypeError:
 Attempted to wrap …" because the
already-wrapped method cannot be wrapped a second time.

### Root cause

The directly-imported `sinon` is the singleton;
 stubs installed on
it persist until explicitly restored.
 The per-test `sinon` exposed
via context is wrapped in a sandbox that auto-restores at the end
of the test (via `await using`).

### Verification

```ts
import sinon from 'sinon';

it({
  name: 'stubs leak',
  fn: async () => {
    sinon.stub(obj, 'method',).returns('mocked',);
    // No restore; the stub persists into the next test.
  },
},);
```

### Verified workaround

Use `ctx.sinon` from the test context:

```ts
it({
  name: 'stubs cleanly',
  fn: async ({ sinon, },) => {
    sinon.stub(obj, 'method',).returns('mocked',);
    // Sandbox auto-restores via `await using`.
  },
},);
```

Tradeoff:
 every test that needs stubs must destructure `sinon` from
the context.
 Refactoring legacy tests that import `sinon` directly
is mechanical but tedious.

### What does not work

- Calling `sinon.restore()` manually in a `finally` block:
   works
  but reintroduces the boilerplate the sandbox replaced;
   missing a
  single `finally` re-creates the leak.
- Wrapping every test in `beforeEach`/`afterEach`:
   this runner does
  not have lifecycle hooks;
   the sandbox model is the substitute.

### Why we do not file this upstream

In-tree convention;
 sinon itself is upstream-correct.
 No
upstream report.

---

## Bug 6: A control that passes alone fails in the parallel suite

### Symptom

`mise run //package/pi-shared/subagent-driver:test:unit` fails on a control that starts a real child,
or on one that measures the clock,
while the same file alone passes:

```text
[workOutlivingTheTurnIn] [names a real child a shell started ...] [FAIL] (609ms)
  Error: ENOENT: no such file or directory, open '/proc/3894226/comm'
[drive-pi-subagent] [ends a run at its wall clock while the build it left still runs ...] [FAIL] (18.8s)
  AssertionError: expected +0 to equal 1
```

Two causes,
measured on 2026-11-26 while resolving issue 6504,
a third while resolving issue 6506,
a fourth while resolving issue 6508,
a fifth while resolving issue 6631,
and a sixth on 2026-11-29 while resolving issue 6708.

### Cause 1: a `/proc` read of a process that ended between the listing and the read

A shell started as `sh -lc 'sleep 60; :'` runs this machine's profile scripts first,
and each of those scripts forks a child that ends before the work starts.
A control that takes the first number out of `/proc/<pid>/task/<pid>/children` can take one of those,
and its `comm` is gone by the time the control reads it:

```text
$ bash -lc 'sleep 6; :' &   # then sample the children file every 5 ms
      1 3915398 comm=bash
      1 3915408 comm=bash
      3 3915418 comm=bash
      1 3915439 comm=GONE
    230 3915442 comm=sleep
```

Linux answers `ENOENT` for a record already removed,
and `ESRCH` for one whose task it released;
the driver counts both as a process that is gone
(`package/pi-shared/subagent-driver/src/process-ended-codes.ts`).
The read's own mechanism is in
`package/pi-shared/subagent-driver/doc/troubleshooting/a-process-that-ends-while-its-record-is-read.md`.
The control does the same:
it waits for the child that runs the program it started,
treats a child whose program cannot be read as one of the profile scripts,
and owns that child before it reads any record of it,
because that child outlives the test.

### Cause 2: a wall clock sized below the start-up the suite makes

`--wall-seconds` bounds Pi's start-up as well as the watch,
as `package/pi-shared/subagent-driver/README.md` says under that option.
So a run whose subject is its own clock has to reach that state before the clock ends.
How long the start-up takes is what the other test files leave the machine:
the driver took its first prompt at 473 ms on an idle host,
and the moment each control measures took about 25 s inside the full suite,
so a fixed 8 s ended a run before its prompt was ever sent.
A control sizes its clock from a run it makes first,
of the same driver and stand-in,
which reaches the same feed line and ends of its own accord,
and leaves that figure room to take half again.
The work such a run leaves behind lives longer than the clock,
so the run still ends on its clock rather than after its work.

### Cause 3: the last line a control reads is not on disk yet

`startRecordOfPiRun`'s `note` hands each feed line to a write stream
(`package/pi-shared/subagent-driver/src/feed-of-a-run.ts`),
so it returns before the line reaches the file,
and the record's `close` is what waits for the stream to finish.
A control that read `feed.jsonl` while the record was still open
could therefore read every line but the last,
and the control that asserts on the last line read the run's previous word instead:

```text
AssertionError: expected 'the agent ended its turn while work i…'
  to contain 'waited for the work it left running'
```

That is issue 6506's failure,
in the watch's wall-clock control in `watch-pi-run.unit.test.ts`.
The wait line it asserts on is recorded two looks before the run's clock ends it,
so that line was on disk;
the line the run notes as its clock ends it was not.
The control's clock needed no change:
three of the watch's own `POLL_MILLISECONDS` is what its loop needs
(one look that records the wait,
one after it that sees the clock),
and the failing run's own report shows the look that saw the work,
so the clock never came before the state the control asserts.

A feed whose writing failed shows the same symptom for a second reason:
`note` drops every line after the stream's first error,
and a control reading the file cannot tell that tail from a line not yet written.
Both are answered where the control reads:
it closes the record first and then names a feed that failed to write,
rather than reading a missing tail as the run's last word.

Measured on 2026-11-26 on the host the issue was filed from,
by noting a waiting line through a real record,
waiting a gap,
noting the line the wall clock writes,
reading the file straight back,
then closing the record and reading it again:

```ts
// ${HOME}/temp/agent/probe-feed-flush-race-warmed.ts
record.note({ kind: 'waiting', problem: '…' },);
if (gapMilliseconds > 0) await wait(gapMilliseconds,);
record.note({ kind: 'problem', problem: '…wall clock…' },);
const before = await readFile(feedFile, 'utf8',);
await record.close();
const after = await readFile(feedFile, 'utf8',);
```

- two poll intervals between the two lines,
  thirty runs,
  and the immediate read missed the last line in none of them;
- five milliseconds between them,
  a hundred runs,
  and it missed nine;
- no gap,
  a hundred runs,
  and it missed ninety-nine;
- and after `close` it missed none,
  in all of them.

A stream whose first line is still opening misses the line even more plainly:
three hundred runs of note,
read straight back,
missed it in every one,
and `close` showed the line in every one.
A read taken in that state can even beat the stream's open:
the probe's first run ended on `ENOENT` for the feed file itself.
The two shorter gaps do not separate a stream still opening from one whose write is in flight;
the two-poll-interval gap,
where the stream had opened and finished its first write,
missed none in thirty runs on a quiet process.
So the miss needs a stream still opening,
a write still in flight,
or a read that beats either,
and the suite's load widens all three.

### Cause 4: a control that spends its own bound in real time

A control that arms a bound and then sleeps almost all of it has given the host the decision:
`package/pi-shared/subagent-driver/src/wait-for-an-answer.unit.test.ts`
armed a 100 ms silence bound,
slept 90 ms of it,
and only then paused the silence;
it failed once in a full parallel run on 2026-11-26:

```text
[startWaitingForAnAnswer] [the silence starts afresh when a compaction ends, so a wait that was nearly out gets the whole bound again] [FAIL] (178ms)
  AssertionError: expected true to equal false  @wait-for-an-answer.unit.test.ts:260
```

Issue 6508 read that as a resume more than 10 ms late:
the pause reaches `pauseSilence` after the bound settled,
and `pauseSilence` returns on `state.over` without arming anything.
That reading is not what decides the outcome.
A probe of the control's own sequence,
run against the package's built code,
stalled its own thread at each candidate place with `Atomics.wait`,
a block rather than a spin:

```text
gap between arming the bound and registering the sleep: p99 0.011 ms, max 0.110 ms over 500 passes
control as written, no stall:                                            0 of 100 failed
40 ms stall inside the sleep's continuation, after the sleep came back: 0 of 100 failed
100 ms block across both due times, sleep and bound due together:       0 of 100 failed
 5 ms stall before the sleep is registered:                             0 of 100 failed
11 ms stall before the sleep is registered:                           100 of 100 failed
```

A late continuation cannot lose:
when the sleep and the bound are both due,
Node runs the sleep's continuation,
whose `clearTimeout` retires the bound,
before the bound's own callback.
What loses is a stall greater than the 10 ms the control leaves itself
**between arming the bound and registering the sleep**,
which is one synchronous stretch of a few statements:
a preemption there,
a stop-the-world pause or
a page-fault storm,
any of which delays the sleep's due time past the bound's.
Every failure the probe made that way ended `silence`,
which is the settle the issue quotes.
So the window is 10 ms wide,
and ordinary runs cross it with 0.011 ms to spare,
which is why it failed once in a full suite and never alone.

### What a control does instead: own the clock it reads

The same control now installs a clock of its own
through the harness's context-owned `Date.now` stub,
which `package/test-harness/core/README.md` describes under "Stubs and spies".
A bound is then due at a moment the control decides:

```ts
const clock: { now: number } = { now: Date.now(), };
sinon.stub(Date, 'now',)
  .callsFake(() => clock.now,);
```

That stub follows the reading async context,
so the other controls in the same file keep the real clock
while running concurrently in the same process.
A sibling read the real clock while the stubbing child held the fake,
which is what makes the stub usable in a file whose controls run together.
The control then advances its own clock over the 90 ms of served silence
and over a 300 ms compaction that outlives the bound,
and no timer can be due between arming the bound and pausing the silence,
because that stretch yields nothing.
It asserts what the bound owes:
not settled after `resumeSilence`,
still not settled after 90 ms of the bound is served again,
and `silence` with `no answer in 100 ms` once the whole bound is served.
No shipped code changed;
the behaviour held is the README's own words,
"`compaction_start` stops the count and `compaction_end` starts it again,
which means a compaction Pi is running never spends the silence a prompt is allowed".

A control proves nothing until it is shown to fail:
removing `state.silentSince = Date.now()` from `resumeSilence`
(`package/pi-shared/subagent-driver/src/wait-for-an-answer.ts`)
makes this control fail deterministically in 113 ms,
at the assertion after `resumeSilence`:
`AssertionError: expected true to equal false`.

### Cause 5: a bound counted in polls, and the work a look does between two of them

`watchUntilEnded` waits `POLL_MILLISECONDS` at the top of every look
and then does the look's own work:
reading the limits,
the inbox,
the feed,
delivering a message,
and waiting for Pi's answer to it.
A control that sizes its deadline as `n * POLL_MILLISECONDS` counts the waits
and leaves that work out,
so the last look it needs must arrive before the clock with no room at all.

The watch control
"delivers an inbox message a turn Pi started after the read can take"
did that with two looks and three polls,
and a whole run of the package's unit suite on 2026-11-27
ended it at the wall clock on both attempts (issue 6631).
One whole run of that suite with the case's steps timed inside it on the same day
measured where its 900 ms went:

```text
  2 ms  the deadline is taken, 900 ms ahead
315 ms  look 1 starts: its own 300 ms wait, then the folder read
415 ms  the message goes to Pi, after 100 ms of the look's own work
416 ms  the turn Pi opened has replied and settled
424 ms  the delivery is noted on the feed
725 ms  look 2 starts, asks what work runs, and ends the run idle
```

The case needs 600 ms of waiting and 125 ms of its own steps,
and leaves 177 ms of a 902 ms deadline for a host that is slower than this one.
The run's own heartbeat showed its longest gap at 94 ms,
during which the suite's sibling cases held this process,
so the leftover is what has to hold a blocking that long.
Two runs show the failure without waiting for the load that made it:

- the stand-in that answers the message (`connectionWhosePiStartedItsOwnTurn` in `watch-pi-run.unit.test.ts`)
  waiting one poll before it opened its turn,
  which held the control as it stood on `main`,
  ended it `wall-clock` at 904 ms against its 902 ms deadline,
  the failure the issue records;
- the control this round added,
  `ends idle when the delivery the watch makes takes a whole poll longer`
  with its own stand-in `connectionWhosePiAnswersAPollLate`,
  fails the same way in 912 ms when it is given the bound the file had before the change
  (`AssertionError: expected 'wall-clock' to equal 'idle'`),
  and passes with the bound below.

What a control does instead:
it gives its watch the looks it needs,
each with its own wait and the longest work a look may take.
That work is `COMMAND_ANSWER_MILLISECONDS`,
because every send inside a look is given it,
or what the run has left.
So `patienceOf({ looks })` in `watch-pi-run.unit.test.ts` is
`looks * (POLL_MILLISECONDS + COMMAND_ANSWER_MILLISECONDS)`,
and it is the bound of every control in that file which asserts an event:
an idle end,
a failure the run ends on,
or a prompt Pi refused.
A watch that never reaches its event is still reported,
by the case's own bound,
rather than hung.
That bound is what a watch broken outright costs:
the six-look case's own is 181.8 s,
so such a watch is reported after about three minutes where the bound it replaced ended it after about a second.

The looks each control needs were counted in one run of the file,
with a stand-in record counting its `turnCount` calls,
which is one call per look that reaches the work.

The controls that assert the wall clock keep their bounds,
because the clock is what they assert.
Two of them need a look to happen before that clock,
and the rest only need their last look to arrive after it:

- `bounds a stalled delivery by what the run has left`
  does not need its look's work before the clock:
  cut to a 330 ms bound,
  so that the look's arrival at about 315 ms leaves it a few milliseconds of its own work,
  the case passed in a run of its file on 2026-11-27.
  The code says why a delivery that runs past the clock still passes:
  the stand-in answers `no answer before the deadline`,
  which is the `no answer` the case asserts,
  and the message is kept aside either way (`stallingConnection` in `watch-pi-run.unit.test.ts`);
- `takes what Pi answered off the inbox and goes on watching`
  needs its first look to arrive within the 600 ms it gives the run.
  A look arrives one poll in,
  and that case's own run of the file ended at 614 ms of the 600 ms bound,
  so a timer that fires more than 285 ms late would end the run at its clock before the delivery,
  and no bound in milliseconds can rule that out.
  The strict cure is a clock the case owns,
  as `wait-for-an-answer.unit.test.ts` does for Cause 4.

### Cause 6: a count of retries read off a wall clock the suite makes slow

`package/mvm/cli/src/cli-session-daemon.unit.test.ts`,
case "retries the start inside its deadline and then says the unit name stayed loaded",
counted `systemd-run` starts inside a deadline it shortened to 3000 ms,
the variable `MVM_SESSION_DAEMON_START_TIMEOUT_MS`,
with the stand-in's own claim delay cut to 10 ms,
and asserted that more than one of them was refused.
It passed in both runs of its file alone.
It failed in four of the six whole-suite runs of the round that filed issue 6708,
with `AssertionError: expected 1 to be above 1`.
One refused start is two child processes:
the `systemd-run` that asks for the unit,
then the `virsh list --all` question the loop asks after every attempt,
and a wait of `ANSWER_POLL_INTERVAL_MS` between two rounds of questions.
The loop itself is not what failed:
every attempt the deadline left room for was made.
What the suite took away was the room.

Measured on 2026-11-29 in `systemd-run` scopes capped at `MemoryMax=12G`,
`CPUQuota=500%` and `TasksMax=2048`,
with both stand-ins writing the clock at which each invocation was spawned and answered:

```text
file alone, two runs of node src/cli-session-daemon.unit.test.ts:
  8 refused starts in each, each 10 to 11 ms inside its own process,
  53 to 179 ms from one step answering to the next being spawned
whole suite, mise run //package/mvm/cli:test:unit, two runs:
  4 refused starts in each,
  10 to 89 ms inside each start's own process,
  121 to 707 ms from one step answering to the next being spawned
```

An iteration of the loop is two child processes and a tenth of a second.
In the two whole-suite runs one iteration cost 590 to 1020 ms.
Alone it cost 338 to 367 ms.
The case would see a single attempt only if one iteration cost more than 2750 ms.
That is what the round that filed the issue had,
on a host with twelve other runs and swap it was thrashing.
The suite is what made an iteration dearer.
It starts one test file per `availableParallelism()` worker,
which reported 32 in the same scope where `nproc` printed 5,
so the first seconds of a whole-suite run had 32 of this package's unit test files on the host at once.

Which other file's work delays the retries?
The work of one file is enough on its own.
Every spawn below is five spawns of the loop's own `virsh` child,
each timed from the shell that started it,
with one companion test file running beside them and nothing else:

```text
nothing beside them                            44, 46, 47, 49, 50 ms
cli-file-transfer.unit.test.ts                 329, 368, 383, 499, 506 ms
  the same arm again                           290, 398, 402, 402, 418 ms
guest-exec.unit.test.ts                        50, 51, 52, 53, 54 ms
cli-libvirt.unit.test.ts                       48, 51, 51, 52, 78 ms
backend/ovh/lifecycle.unit.test.ts             48, 49, 50, 50, 51, 59 ms
```

So `cli-file-transfer.unit.test.ts` alone made every spawn of that child six to eleven times dearer.
The other three files the whole-suite run had left beside the case's own,
the ones `ps` showed in the window where the starts were delayed,
changed it not at all.
That file is the longest of the fanout at 16.6 s,
and it dispatches all seventeen of its cases at once.
Each of its guest-agent calls is a `virsh` child whose arguments carry a file as base64,
of up to about 5.5 MiB which is four times `READ_CHUNK` in one case.
Which of those the spawn cost follows is not measured here.
What is measured is that the cost follows this file's work and no other's.

So what the case can rely on is nothing about the host,
and the control below relies on nothing.

### What a control does instead: own the clock and the start it counts

The policy now lives in `package/mvm/cli/src/session-daemon-retry.ts`,
in `retryStartsUntil`,
which takes everything outside it as players:
`now`,
`waitFor`,
`start` and `answers`.
The built `mvm` hands it `Date.now` and `wait`.
It hands it its own `systemd-run` attempt and `daemonAnswers`.
The case hands it a clock of its own,
a start that refuses after a claim delay the case injected,
and a question that never answers.
How long one refusal takes,
and how many of them fit the deadline,
then follow from the case's numbers alone:

```text
one attempted start at once, then one every 400 ms of that clock:
  100 ms of claim, then the three 100 ms waits that carry the clock past the 250 ms retry interval
7 starts fit 3000 ms: the last at 2400 ms, and at 2800 ms only 200 ms are left, below one retry interval
```

The case asserts that exact count,
that the first attempt is handed the whole deadline,
and that no later one is handed less than a retry interval.
That is the shape `17aef95941` fixed,
where a retry handed 1 ms reported its own timeout instead of the deadline.
It asserts that the deadline ended the retry,
not an answer.
The case that drives the built `mvm` keeps what holds at any speed:
that every start it made was refused,
that the exit status is 1,
and that the failure names the loaded unit name and the remedy.
A control proves nothing until it is shown to fail:

- with the retry taken out of `retryStartsUntil`,
  `AssertionError: expected [ 3000 ] to have a length of 7 but got 1`;
- with the loop stopping after its first refusal,
  `AssertionError: expected 100 to be at least 3000`;
- with a later attempt handed whatever is left of the deadline,
  `AssertionError: expected 200 to be at least 250`.

### Cause 7: a race whose order only the host supplied

`package/mvm/cli/src/cli-session-daemon.unit.test.ts`,
case "starts one unit when two processes find no daemon at the same time",
It starts two `mvm` processes at once and asserts that exactly one of them lost the unit name and waited.
It failed in one whole-suite run of the package on 2026-11-29,
while its file passed alone,
with `AssertionError: expected [] to have a length of 1 but got +0`.
Nothing lost the unit name because nothing was refused.
The second process asked whether a daemon answers only after the first one had started it.
Its own command then ran against that daemon and it started nothing.
The case never injected that order.
It relied on the host bringing both processes to their first question together,
and a whole-suite run does not:
measured on 2026-11-29,
one `mvm` process took 6.2 to 7.5 s from its spawn to its first start attempt in a whole-suite run,
against 1.1 to 1.3 s alone,
while the stand-in's claim of the unit name takes a second.

What a case does instead is hold the two starts against each other.
`MVM_FAKE_SYSTEMD_RUN_STARTS_TO_MEET` makes the stand-in `systemd-run`
wait until that many starts have arrived before any of them claims the unit name,
and the case sets it from `PROCESSES_RACING_FOR_THE_UNIT`.
Both processes therefore ask before either starts,
so the loser exists whatever the host does,
and the case reports a host that never brought the second process rather than a lost race.
The waits are blocking waits that add no load while they wait,
and the stand-in gives up after fifteen seconds with the starts that did arrive.

Shown to fail and shown to hold:

- without the meeting and with the second process's start slowed by three seconds
  (`NODE_OPTIONS=--import=data:text/javascript,Atomics.wait(...)`),
  `AssertionError: expected [] to have a length of 1 but got +0`;
- with the meeting and the same three-second skew,
  the case passes,
  and the file's whole suite passes with it.

### Verification

Each control fails in a full run of the package's unit suite when its cause is present,
and passes in it after the change.

```text
$ mise run //package/pi-shared/subagent-driver:test:unit
$ mise run //package/pi-shared/subagent-driver:test:unit -- \
    src/drive-pi-subagent.unit.test.ts src/work-the-run-left-running.unit.test.ts
```

The second run needs both files named:
the harness runs a whole file and has no filter that would run one test alone.

The third cause's control passes in a full run of the package's unit suite
after it reads through the closed record,
which issue 6506 left in `watch-pi-run.unit.test.ts`.
It needs only its own file:
`mise run //package/pi-shared/subagent-driver:test:unit -- src/watch-pi-run.unit.test.ts`.

Its own failure is rarer than the other two:
a full suite run before the change passed on 2026-11-26,
so the cause above rests on the measured read rather than on the run that reported it.

The clock control needs only its own file:
`mise run //package/pi-shared/subagent-driver:test:unit -- src/wait-for-an-answer.unit.test.ts`,
which passes all six controls in it.

The sixth cause's control needs only its own file:

```sh
# from the repository root
mise run //package/mvm/cli:test:unit -- package/mvm/cli/src/cli-session-daemon.unit.test.ts
```

The fifth cause's control needs only its own file too:
`mise run //package/pi-shared/subagent-driver:test:unit -- src/watch-pi-run.unit.test.ts`,
whose whole file passes with it.
Its failure is shown without the suite's load:
the control beside the watch control,
`ends idle when the delivery the watch makes takes a whole poll longer`,
answers one poll late,
and it ended `wall-clock` in the run quoted above while the file gave it
the poll-count bound the file had before the change.
