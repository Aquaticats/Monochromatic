# `@monochromatic-dev/test-harness-core` test harness: confusing error chains with duplicate describes, skipped tests after first failure, shared-state flakes, assertion-count + sinon-restore pitfalls

This file groups five independent quirks of the in-tree test harness
(`@monochromatic-dev/test-harness-core`).
Each gets its own canonical section.

---

## Bug 1: Duplicate `describe` names at the same scope produce ambiguous error chains

### Symptom

Test output reports a failing test under the wrong suite name,
or two suites print the same name,
making it hard to locate the actual failure:

```text
FAIL  suite-name > test-a   ← which "suite-name"?
FAIL  suite-name > test-b   ← (there are two)
```

### Root cause

`describe` propagates child failures as `new Error(name, { cause: childError })`.
When two sibling describes share the same `name`,
both errors wrap their causes with the same message string.
The runner's output cannot distinguish them;
the cause chain is technically correct (the `cause` field preserves the inner error),
but the human-readable summary loses the disambiguation.

The harness does not merge or deduplicate suites with the same name
(unlike bun:
test's reporter),
so the output prints both with their shared name verbatim.

### Verification

Version under test:
`@monochromatic-dev/test-harness-core` at workspace HEAD.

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
   that is inherently unique per import.
- Use region markers (`//region X` / `//endregion`) to visually
  separate groups and catch accidental duplication during review.

Tradeoff:
enforced by convention,
not by the runner.
A future linter rule could detect duplicates but is not in place.

### What does not work

- Renaming nested suites only:
   top-level duplicates still produce the ambiguous chain.
- Relying on the cause chain in output:
   present but not surfaced by the default reporter.

### Why we do not file this upstream

The runner is in-tree.
Walking the 5 constraints as if `module-test` were the upstream:

1.  **Is it really upstream's fault?**
    Borderline.
     Deduplication matching bun:
    test's reporter would help but adds complexity.
2.  **Can upstream fix it?**
    Yes;
     augment the reporter to mark duplicates with a suffix or path.
3.  **Are they supporting this use case?**
    The runner accepts any name;
     duplicates are not rejected.
4.  **Will they likely fix it?**
    Not at this priority.
5.  **Have we prototyped a minimal fix?**
    No.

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
Multiple `await describe(...)` at the top level means a throw in the first kills the surrounding module evaluation,
so subsequent describes never reach the scheduling step.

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
The empty parent runs children through `Promise.allSettled`,
so every suite executes regardless of earlier failures:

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
Trivial boilerplate but easy to forget;
reviewing for two top-level `await describe(...)` calls is the simplest catch.

### What does not work

- Wrapping each describe in its own try/catch:
   catches the error,
  but the runner does not see the original failure for reporting.
- Using `Promise.all` over `Promise.allSettled`:
   same fail-fast behaviour as sequential awaits.

### Why we do not file this upstream

1.  **Is it really upstream's fault?**
    Borderline.
     The throw-on-fail contract is intentional;
     the wrapper pattern is the documented shape.
2.  **Can upstream fix it?**
    Could change top-level behaviour to use `allSettled` implicitly,
     but that hides bugs where the file forgets to declare a parent.
3.  **Are they supporting this use case?**
    Yes;
     the wrapper pattern is documented.
4.  **Will they likely fix it?**
    No.
5.  **Have we prototyped a minimal fix?**
    N/A.

Decision:
keep the wrapper convention.

---

## Bug 3: Concurrent tests sharing mutable state interfere

### Symptom

Tests pass individually but fail when run together.
Assertions see values written by another test.
Failures depend on execution order
and are flaky on reruns.

### Root cause

Children of a describe run concurrently by default (via `Promise.allSettled`).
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
create fresh state inside each `fn`,
so siblings cannot interfere.

When shared state is unavoidable,
set `concurrency: 1` on the describe:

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
so no thunk wrapping is needed;
the parent's effective concurrency is inherited by nested describes.

Tradeoff:
`concurrency: 1` serialises the whole describe,
which slows the suite.
Use it only when isolation is genuinely impractical.

### What does not work

- Restructuring tests to "assume execution order":
   the runner does not promise order;
   even with `concurrency: 1`,
   relying on order outside the explicit sequencing is fragile.
- Wrapping shared state in a `Map` keyed by test name:
   works but spreads state-tracking concerns into every test;
   the runner-level `concurrency: 1` is cleaner.

### Why we do not file this upstream

The default-concurrent behaviour is intentional.
Walking the constraints concludes:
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
async tests where one branch never reaches its assertion silently pass,
because no count is being enforced.

### Root cause

The global `expect` (imported directly from the package) does not support assertion counting.
Only the scoped `expect` from the test context (passed via `fn`'s parameter) tracks counts;
that is the instance that has the `assertions` method.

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
every test that needs assertion counting must use the scoped form.
The global `expect` is still useful for ad-hoc assertions,
but should not be used inside `fn`.

### What does not work

- Patching `expect.assertions` onto the global instance:
   the counter state lives in the per-test context,
   so a shimmed global cannot find the right counter.
- Relying on the test runner to detect unreached assertions heuristically:
   not implemented;
   assertion counting is the only guarantee.

### Why we do not file this upstream

In-tree harness.
The scoped-only design is intentional (state lives in the context).
Walking the constraints concludes no upstream report.

---

## Bug 5: `sinon` imported directly leaks stubs across tests

### Symptom

A stub installed in test A is still installed when test B runs.
Test B fails with "TypeError:
Attempted to wrap …" because the already-wrapped method cannot be wrapped a second time.

### Root cause

The directly-imported `sinon` is the singleton;
stubs installed on it persist until explicitly restored.
The per-test `sinon` exposed
via context is wrapped in a sandbox that auto-restores at the end of the test (via `await using`).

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
every test that needs stubs must destructure `sinon` from the context.
Refactoring legacy tests that import `sinon` directly is mechanical but tedious.

### What does not work

- Calling `sinon.restore()` manually in a `finally` block:
   works
  but reintroduces the boilerplate the sandbox replaced;
   missing a single `finally` re-creates the leak.
- Wrapping every test in `beforeEach`/`afterEach`:
   this runner does not have lifecycle hooks;
   the sandbox model is the substitute.

### Why we do not file this upstream

In-tree convention;
sinon itself is upstream-correct.
No upstream report.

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
A control that read `feed.jsonl` while the record was still open could therefore read every line but the last,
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
`package/pi-shared/subagent-driver/src/wait-for-an-answer.unit.test.ts` armed a 100 ms silence bound,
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
a stop-the-world pause or a page-fault storm,
any of which delays the sleep's due time past the bound's.
Every failure the probe made that way ended `silence`,
which is the settle the issue quotes.
So the window is 10 ms wide,
and ordinary runs cross it with 0.011 ms to spare,
which is why it failed once in a full suite and never alone.

### What a control does instead: own the clock it reads

The same control now installs a clock of its own through the harness's context-owned `Date.now` stub,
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
(`package/pi-shared/subagent-driver/src/wait-for-an-answer.ts`) makes this control fail deterministically in 113 ms,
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

The watch control "delivers an inbox message a turn Pi started after the read can take"
did that with two looks and three polls,
and a whole run of the package's unit suite on 2026-11-27 ended it at the wall clock on both attempts (issue 6631).
One whole run of that suite with the case's steps timed inside it on the same day measured where its 900 ms went:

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

- `bounds a stalled delivery by what the run has left` does not need its look's work before the clock:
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
and the control in section `Cause 6: a count of retries read off a wall clock the suite makes slow` relies on nothing.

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
and it ended `wall-clock` in the run quoted in section `Verification` while the file gave it
the poll-count bound the file had before the change.
## The spawn cost beside `cli-file-transfer.unit.test.ts`: what it follows, and the part that is ours

Recorded 2026-11-30T10:46:52-05:00.
This covers what made a process started beside `package/mvm/cli/src/cli-file-transfer.unit.test.ts`
want six to eleven times as long to start,
which of that file's properties the cost follows,
and the part of it that is this repository's,
which is gone.

### Symptom

Issue 6708's round measured a process started beside this file against one started beside nothing,
five spawns of a small `node` child each time:

```text
nothing beside them                            44, 46, 47, 49, 50 ms
cli-file-transfer.unit.test.ts                 329, 368, 383, 499, 506 ms
  the same arm again                           290, 398, 402, 402, 418 ms
guest-exec.unit.test.ts                        50, 51, 52, 53, 54 ms
cli-libvirt.unit.test.ts                       48, 51, 51, 52, 78 ms
backend/ovh/lifecycle.unit.test.ts             48, 49, 50, 50, 51, 59 ms
```

Those numbers were taken on a host other rounds were loading,
so two arms taken minutes apart could differ by the host's load rather than by the file.
This round measured the cost as a ratio inside one arm:
five spawns while the file ran,
then five right after it ended,
and only the ratio of the two is read.
The five spawns after the end are the control that the same round supplies for its own moment,
and it is what makes the numbers below comparable on a host at load average 170.

The third file beside the neighbour is the harness's positive control.
It has to show far less than the file under test,
or the harness cannot tell a cost from noise.
It did:
`guest-exec.unit.test.ts` cost a neighbour 1.06 to 1.73 times its own quiet five,
where this file cost 4.07 times in the same rounds.

### The arms

Measured on 2026-11-30 between 10:07:26-05:00 and 10:32:31-05:00,
in `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax=8G`,
`CPUQuota=380%` (four processors,
which `nproc` also reported inside it),
`TasksMax=2048` and `IOWeight=1`.
The host's load average was 166 to 177 in that window (other rounds),
and 20 to 90 in the window around 09:00.
Every companion was `node src/<file>` in `package/mvm/cli`.
The neighbour was five spawns of `node -e ''`,
each timed by the process that started it.
`during` is the median of the five while the companion ran,
`after` the median of five more started the moment it ended,
and `ratio` is `during / after`.

```text
quiet (nothing beside it)      ratio 1.03 1.08 0.94 0.88         median 0.98, range 0.88 to 1.08
all cases at once              ratio 4.46 4.11 1.18 4.03         median 4.07
  during / after, ms          91.8/20.6, 107.2/26.1, 28.4/24.1, 99.6/24.7
four cases at once             ratio 3.43 1.97 1.70 0.24         median 1.83
  during / after, ms          69.0/20.1, 37.2/18.9, 40.2/23.6, 26.2/107.2
two cases at once              ratio 1.18 1.47 1.35 2.31         median 1.41
  during / after, ms          31.8/27.0, 28.6/19.4, 25.8/19.2, 54.8/23.7
guest-exec.unit.test.ts        ratio 1.14 1.30 1.20 2.65         median 1.25
```

One arm of each shape gave a number the others did not,
and both are visible above:
`concurrency-4`'s round 4 read `after` 107.2 ms,
higher than any `during` of that arm,
and `all-at-once`'s round 3 read 28.4 ms,
which is what a neighbour costs when its five spawns land in a lull of the file's own work.
That is the width of this harness on a loaded host:
a single arm's ratio can be off by a factor of two,
which is why the median of four arms is what is read and the ranges are printed with it.

The one-case-at-a-time arm was measured in the earlier window,
without the paired control,
against the same quiet arm interleaved with it,
and its numbers are in the probe in section `The arms`.

### The probes

Each probe could come out either way,
and each is named with what it answered.

**The cases at once.**
Probe copies of the file,
byte-identical except for one `concurrency` line on the top-level suite,
run beside the neighbour:

```text
dispatch          peak processes   peak runnable   neighbour ratio (median)
every case at once      32 to 38        18 to 23          4.07
four at once            12 to 14         8                1.83
two at once              7 to 8          4 to 5           1.41
one at once              3              2                no more than its quiet arm in three of four rounds

one at once, unpaired runs   during 19.9 28.5 20.3 33.0 ms   quiet 24.3 26.6 35.8 24.6 ms
```

The cost falls with the number of cases dispatched at once.
At one case at a time it is no longer measurable:
the file's four arms there cost a neighbour no more than the four quiet arms interleaved with them.
The file's own CPU work did not change across those arms:
`34.5` to `39.5` CPU-seconds in every arm,
read from this cgroup's `cpu.stat`.
So the cost is not how much work the file has,
but how much of it is runnable at one moment.

**The payload.**
Probe copies of the file with its two mirrored chunk sizes changed,
so the same 23 cases ask for files of different sizes.
The built `mvm` keeps its own chunk sizes,
so a larger file is more commands and more bytes in them:

```text
8000 / 32768     cgroup CPU 33 to 36 s   stand-in invocations 104 to 116
96000 / 1048576  cgroup CPU 33 to 45 s   stand-in invocations 157 to 174
384000 / 4194304 cgroup CPU 60 to 70 s   stand-in invocations 306 to 314
```

and one stand-in invocation timed on its own with a 128000-character base64 argument
(a 96000-byte write) against the same invocation with a 30-byte one:

```text
guest-file-write, 128000 characters of base64 in one argument   100, 120, 120 ms CPU
guest-ping, a 30-byte argument                                  110, 130, 130 ms CPU
```

The bytes follow the number of commands,
and one command's argument size changes nothing.
The bytes are not what a neighbour pays for.

**The child's own work.**
A probe copy of the file that keeps its dispatch at once and replaces the stand-in `virsh`
with `/bin/sh` running `sleep 0.05` and printing nothing,
so every case fails fast but holds its children anyway:

```text
the stand-in virsh          cgroup CPU 37.6 to 38.2 s   neighbour ratio 3.82, 3.85, 4.92
/bin/sh sleeping 50 ms     cgroup CPU 11.8 to 12.7 s   neighbour ratio 1.22, 4.35, 5.24
```

The file's own CPU fell by two thirds and the neighbour's cost did not fall.
So what the neighbour pays is not the work inside the stand-in,
it is that the processes are there
and want a processor.
The same conclusion comes from timing one child on its own:

```text
/bin/sh sleeping 50 ms                                  6, 9, 6, 8, 6 ms CPU
node -e ''                                             10, 20, 20 ms CPU
the stand-in virsh, bundled to one JavaScript file     20, 20, 30, 30 ms CPU
the stand-in virsh, from its TypeScript source          80, 110, 90, 90 ms CPU (110 to 130 in another run)
the built mvm, --help                                  200, 230, 220 ms CPU
```

Both children are node start-ups,
and both are this repository's stand-ins rather than the host's.

**The process's memory.**
The test file's own resident high-water mark,
read from `/proc/<pid>/status` every 20 ms:

```text
every case at once   110 to 130 MB    peak processes 32 to 38
two at once          100 to 105 MB    peak processes 7 to 8
```

and this cgroup's `memory.pressure` grew by 0 to 90 ms across arms that lasted 6 to 80 s,
`memory.stat`'s `pgscan_direct` by 0 to 65 pages,
and `memory.max` held no cap that was reached.
Memory is not what the neighbour waits on.

**What the measurements pointed at.**
`cpu.pressure` grew by 2.0 to 3.1 s in the arms that dispatched every case at once and by
0.3 to 1.1 s in the arms that dispatched four,
and this cgroup's `cpu.stat` `throttled_usec` grew by 47 to 68 s in the at-once arms,
by 3.2 to 6.6 s at four,
and by 0 to 0.9 s at two.
So the file's own processes were waiting for processors,
and the run's four-processor quota was holding them back.
That is what a neighbour then waits in,
and the stand-in's start-up is what fills it.

### The cause

`package/mvm/cli/src/cli-file-transfer.unit.test.ts` dispatched its cases at once,
and each case runs the built `mvm` in a child process,
which runs the stand-in `virsh` in a child process for every guest agent command.
At the harness's default width the file held 32 to 38 processes,
18 to 23 of them wanting a processor,
on the four processors a run of this size is allowed.
Each of those processes is a node start-up that costs 0.2 s of CPU (`mvm`) or 0.11 s
(the stand-in),
and the stand-in's 0.11 s is five times a bare node start because node strips and
compiles three TypeScript modules on every invocation.
A neighbour's own `node` start then waited behind 18 to 23 CPU-hungry processes,
which is the four times measured here and the six to eleven times the earlier round measured.

### What was changed

`package/mvm/cli/src/cli-file-transfer.unit.test.ts` now names `CASES_AT_ONCE = 2` and passes it
as the top-level suite's `concurrency`,
so its cases run side by side two at a time instead of all at once.
The constant's own doc carries the measurement and the cost.
No case,
name or assertion changed:
the diff is the constant,
one `concurrency` line,
and the sentence in the module doc that says the cases run side by side.
The file had 23 cases before the change and 23 after it,
counted as the per-test `[PASS]` lines of a verbose run
(`MONOCHROMATIC_VERBOSE=true node src/cli-file-transfer.unit.test.ts`).

### After the change

The same arms,
interleaved with the same controls,
on 2026-11-30 between 10:36:38-05:00 and 10:44:15-05:00,
at load average 166 to 170:

```text
quiet (nothing beside it)      ratio 0.96 0.93 1.27 1.00      median 0.98, range 0.93 to 1.27
the changed file               ratio 2.71 0.81 1.83 1.24      median 1.54
  during / after, ms          58.5/21.6, 24.7/30.5, 34.1/18.6, 30.0/24.2
the same file, old shape       ratio 3.75 1.36 2.73 2.11      median 2.42
  during / after, ms          119.5/31.9, 38.2/28.2, 144.1/52.7, 96.4/45.6
guest-exec.unit.test.ts        ratio 1.26 1.06 1.47 1.73      median 1.37
```

The run-to-run spread of unchanged input is the quiet arm's own,
0.93 to 1.27,
and the changed file's median sits 0.17 above the small sibling file's.
So the null is not one this harness could refuse:
the file's own added cost is inside what a companion of any size costs on a host at this load,
and the old shape is still 0.9 to 1.8 times the changed file's in the same rounds.

What the file costs a person.
Two more rounds of the same two shapes,
run at 11:30 against a host at load average 160 to 222:

```text
the changed file   ratio 1.07, 1.09   wall 84.5, 84.3 s   peak processes 7, 8   peak runnable 4
the old shape      ratio 1.83, 0.92   wall 32.6, 48.9 s   peak processes 39, 38 peak runnable 20, 21
quiet              ratio 0.99, 0.83
```

and the same comparison in the earlier windows:

```text
wall clock, load average 166 to 177   changed 40.0 to 62.7 s (median 49.9)   old shape 17.4 to 76.7 s (median 48.4)
wall clock, load average 20 to 90     changed 15.3 s (one run)               old shape 12.2 s (one run)
peak processes                        changed 7 to 8                        old shape 32 to 38
peak runnable                         changed 4 to 5                        old shape 21 to 23
cases                                 23                                    23
```

So the file takes 1.0 to 2.1 times its old wall clock,
by how loaded the host was,
and holds four processes wanting a processor instead of 21.
The required run of the changed file reports a worse number than any of those:
`mise run //package/mvm/cli:test:unit -- src/cli-file-transfer.unit.test.ts` finished its suite in 486.72 s at 11:24,
while the host's load average rose from 124 to 179.
A direct run of the same file twenty minutes later,
at load average 160 to 222,
took 84.3 to 84.5 s,
and this round did not isolate what made the `mise` run five times that.
The run was not repeated,
because a loop of this file is the load this record forbids.

### What is left, and is not this repository's

The file still runs 23 cases,
each holding a node process that costs 0.2 s of CPU to start,
so its 35 to 40 CPU-seconds are what a neighbour can still meet while it runs.
Bounding the file any tighter was measured and not taken:
one case at once brought the neighbour's cost to the quiet arm's own (19.9 to 33.0 ms against
24.3 to 38.0 ms) and cost the file 34.0 s of wall clock where every case at once took 12.2 s at load average 20 to 90,
and 100 to 271 s where the same file took 17 to 21 s at load average 175.
The other alternative,
four at once,
was measured at 1.83 for the neighbour and 22.3 to 33.9 s of wall clock.
The remaining cost that is this repository's and is not scheduled away is the stand-in's start-up itself:
the same stand-in bundled to one JavaScript file starts in 20 to 30 ms of CPU where the
TypeScript source it is started from costs 80 to 110 ms,
paid once per guest agent command,
about 170 times per run of this file and by every test file
that drives `mvm`.
That change is not made here:
it moves the stand-in into the package's build output,
where a stale copy would test an old stand-in,
and that is a decision about the build.

### Verification

```sh
# from the worktree root
mise run //package/mvm/cli:test:unit -- src/cli-file-transfer.unit.test.ts
mise run //package/mvm/cli:lint
```

## A stand-in `virsh` that answers only the definitions it holds: eight cases that read a machine libvirt did not hold

Recorded `2026-11-30T20:00:13-05:00`.
This covers the whole-package unit run of `package/mvm/cli` being red in two files on 2026-11-30,
which is issue 6797,
and a third case that went red in the same run for a reason of its own.
A time in this record stands inside a code span because the repository's Markdown fixer
reads each colon as a break point and broke a prose `19:37 -05:00` into three lines when it
ran over this text (`markdown/semantic-line-breaks` in `package/linter/monochromatic-lint`);
that defect is not mended here.

### Symptom

`mise run //package/mvm/cli:test:unit`,
in a scope of 500% CPU and 10 GiB,
exited 1 on `main` at `42cce17a64`,
at `2026-11-30T19:37:09-05:00`,
with 13 error lines from three files:

- `src/guest-exec.unit.test.ts`,
  cases "returns the command result when one status poll times out while the command still runs",
  "stops when the domain shut off while the command ran" and "gives up with the process ID once status requests stay unanswered past the limit";
- `src/cli-file-transfer.unit.test.ts`,
  the five "without virtiofsd" cases whose guest agent goes unanswered:
  "push repeats a write that got no answer although the guest applied it,
  without shifting the data",
  "pull repeats a read that got no answer although the guest advanced,
  without skipping data",
  "push keeps asking while the guest agent stays silent for several commands,
  then finishes without shifting the data",
  "push stops at once when the domain shut off while the guest agent was silent",
  and "push gives up when the guest agent stays silent for the limit,
  and says for how long";
- `src/scan-a-branch.unit.test.ts`,
  case "finds an added line,
  a new file named after a live machine,
  and a commit message line,
  with each place named",
  which expected status 1 and read 2.

### What each failing line read

Every one of the eight cases reached a branch of the source that the stand-in had put there.
The source asks libvirt for the machine's state after a guest-agent request goes unanswered:
`domainPresence` in `package/mvm/cli/src/guest-exec-status.ts:321`,
called from the status loop at `:415` and from the file-transfer retry at `package/mvm/cli/src/guest-file-retry.ts:179`.
That answer becomes the message the case asserts on.
A state of `shut off` gives `the domain is now shut off` (`src/guest-exec.ts:273`) or `The domain mvm-dev is now shut off` (`src/guest-file-retry.ts:292`).
Libvirt not answering the state query at all gives `unknown to libvirt` (`src/guest-exec-status.ts:269`),
and `STATE_UNKNOWN_TO_LIBVIRT` counts as gone (`:330`),
so the loop stops at once with the machine named as unknown:

```text
AssertionError: expected 'The command started in mvm-powered-of…' to include 'the domain is now shut off'
AssertionError: expected 'Pushing /home/user/.cache/monochromat…' to include 'has not answered a file command for 0…'
```

The stand-in answers `domstate` only for a domain its scenario declares in `domains`,
or for one a `define` wrote,
and fails for any other name the way libvirt answers for a definition it does not hold.
That arrived with `eb54fdd6f4` (`2026-11-30T10:08:10-05:00`),
whose old dispatch answered the state without asking whether libvirt held the domain.
None of the eight cases declared the machine it talks about,
so all eight read a machine that had gone away.
Read from the source diff of that commit and of the eight cases,
not from a run at its parent.

### Both files failed alone too

The two files alone,
each in a scope of 500% CPU and 6 GiB,
produced the same failures as the whole run:

```text
mise run //package/mvm/cli:test:unit -- package/mvm/cli/src/guest-exec.unit.test.ts        exit 1, 3 cases
mise run //package/mvm/cli:test:unit -- package/mvm/cli/src/cli-file-transfer.unit.test.ts exit 1, 5 cases
```

Each case also ran alone,
outside the harness,
through a probe that replays its body from the built `dist` against the same stand-in:
all three `exec` cases and all five file-transfer cases failed with the same message,
each in under a second.
So no neighbour's load,
no order between cases and no wall-clock bound was involved:
the eight read a value the case should have injected and did not.

### What was changed

The eight cases now declare the machine they act on.
`src/guest-exec.unit.test.ts` derives the domain name from the name the case already gives it (`mvm-` and that name),
and its `installFakeVirsh` doc says why the declaration is needed.
`src/cli-file-transfer.unit.test.ts` holds two constants,
`A_DOMAIN_LIBVIRT_HOLDS` and `A_STOPPED_DOMAIN_LIBVIRT_HOLDS`,
which the five cases pass as their scenario's `domains`.
The state a case wants is now the one its `domains` entry carries,
so the stand-in's `domstate` answers the machine's declared state and no longer takes a second key beside the list:
`scenario.domstate` keeps only its documented failure form,
and the `Scenario` doc says where a state comes from.
No case name,
assertion or source line changed.

### Shown to fail and shown to hold

The probes take the declaration back out with `PROBE_WITHOUT_THE_DECLARED_MACHINE=1`,
which empties every scenario's `domains`,
and put it back by leaving the variable unset.
Both arms ran once over all eight cases on 2026-11-30.
With the declaration taken out,
all eight printed `FAIL`;
the three `exec` ones read:

```text
CASE slow-poll: FAIL -- threw GuestExecStatusUnavailableError: The command started in mvm-slow-poll as guest process 1000, but the domain is now unknown to libvirt.
CASE powered-off: FAIL -- The command started in mvm-powered-off as guest process 1000, but the domain is now unknown to libvirt.
CASE silent: FAIL -- The command started in mvm-silent as guest process 77, but the domain is now unknown to libvirt.
```

and the five file-transfer ones read the same refusal or the exit status it produces.
With the declaration in place the same eight printed `PASS`,
and their messages became the ones their cases assert on:
the probe prints `the domain is now shut off`,
`has not answered a status request for 0 seconds` and `has not answered a file command for 0 seconds, while the domain is running`,
and its `push-stops-shut-off` verdict asks the push's own standard error for `The domain mvm-dev is now shut off`,
which is why that arm passes.
Both files then pass alone with the change:
`guest-exec.unit.test.ts` exited 0 with its 16 cases named,
and `cli-file-transfer.unit.test.ts` exited 0 with its 23 cases named,
counted as the per-test `[PASS]` lines of a verbose run of each file.

### The whole run after

`mise run //package/mvm/cli:test:unit` over the package,
on this branch with `origin/main` merged at `d3e792c8c4` (`2026-11-30T19:53:51-05:00`),
in a scope of 500% CPU and 12 GiB,
exited 0,
its last line written at `2026-11-30T19:55:15-05:00`,
and printed 116 `[PASS]` records with no `FAIL` line.
Each of the eight cases is named in one of those records.
The run's own tree differs from the tree this record was committed on by one later commit of `main`,
`aab12aaf6d` (`2026-11-30T19:54:51-05:00`),
which changes `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` and nothing under `package/`;
the two files the eight cases live in and the scan file were run again on the merged tree and exited 0.

### The ninth case: two cases that shared one listing path

`src/scan-a-branch.unit.test.ts` writes the listing a case hands the scan with `writeListing`,
and that function put the file in the folder above the throwaway repository,
which is the harness's scratch root,
named for the live label alone.
Three cases of the file use the same live label,
so all three wrote and removed one path:
whichever case ended first removed the file another case's scan was still to read.
The scan then refused,
and the refusal is status 2,
which the case read as a scan that found something (`expect(started.status).toBe(1)`).
The window opens only when the cases are far apart in time,
which is why the file passes alone in 0.9 s and the case took 14.3 s in the whole run.
Shown with the scan started by hand in a throwaway repository,
once alone and once with the file removed before the start.
The two arms printed,
with the round's scratch folder standing in for its own path:

```text
arm one-case-alone status=1
arm-sharing-one-path status=2
arm-sharing-one-path stderr: mvm-scan-a-branch: no listing could be read at <the round's scratch folder>/zz-live-one-listing.txt: ENOENT: no such file or directory, open '<the round's scratch folder>/zz-live-one-listing.txt'
```

`writeListing` now writes into a folder of its own,
made with `mkdtemp` beside the repository,
and removes that folder when the case ends,
so no two cases of the file can name one path.

### Issue 6720's part in this

None,
for these eight.
Its premise is measured here:
in a scope of `CPUQuota=100%`,
`nproc` printed 1 while `node -e 'console.log(require("node:os").availableParallelism())'` printed 32,
so the runner starts 32 test files at once whatever quota it runs under.
What 6720 predicts is a case that passes alone and fails beside its neighbours.
These eight failed alone,
and `src/cli-file-transfer.unit.test.ts` already runs two cases at once on `main` (`6a5edaa706`,
`2026-11-30T11:04:51-05:00`),
so its measured spawn cost was not what these eight read either.
The ninth case is the shape 6720 describes,
a case that passes alone and fails in the suite,
and its cause is the shared path and not the fanout:
the reveal is that its two cases name one file,
and the fix removes the sharing.

### What is left open

Issue 6720's fanout is mended in the shared task runner and root `mise.toml`:
`package/monorepo-task/cli/src/processor-allowance.ts` reads the smallest finite
`cpu.max` quota at or above the process's cgroup,
and the root `task.ts`,
the shared prelude,
`task-dispatch.ts`,
`task-execution.ts`,
the root `mise.toml`
unit runner and package fanout all call it.
The file-transfer cases still run two at a time (`6a5edaa706e`).
A case that fails once in a whole run and passes alone is what a reader should keep suspecting other test files of,
and the shape to look for is one fixture path two cases name.

### Verification

```sh
# from the worktree root
mise run //package/mvm/cli:test:unit
mise run //package/mvm/cli:test:unit -- package/mvm/cli/src/guest-exec.unit.test.ts
mise run //package/mvm/cli:test:unit -- package/mvm/cli/src/cli-file-transfer.unit.test.ts
mise run //package/mvm/cli:test:unit -- package/mvm/cli/src/scan-a-branch.unit.test.ts
mise run //package/mvm/cli:lint
```

A case alone cannot be asked of the harness,
which runs a whole file and has no filter,
so one case alone is replayed by a probe against the built `dist` and the same stand-in.

## A bound case that counted the reads a real 25 ms allowed: the case of issue 6799 that failed in the whole run and passed alone

Recorded `2026-11-30T20:55:31-05:00`.
This covers the case of issue 6799 in `package/mvm/cli/src/backend/ovh/instances.unit.test.ts`,
"waitUntilRunning ends at its bound keeping the last status an answering read gave,
and saying what failed",
which failed in the whole-package unit run of `package/mvm/cli`
and passed when its file ran alone.

### Symptom

`mise run //package/mvm/cli:test:unit` on `main` at `92b6a6fed3`,
in a scope of 350% CPU and 14 GiB,
exited 1 at `2026-11-30T20:35:36-05:00`
and named one file,
`src/backend/ovh/instances.unit.test.ts`,
with one case red:

```text
[error] [2026-12-01T01:35:18.330Z] [ovh instances] [waitUntilRunning ends at its bound keeping the last status an answering read gave, and saying what failed] [FAIL] (107ms) AssertionError: expected 'instance dev did not reach ACTIVE wit…' to include '0 reads of the instance failed, each …'  @instances.unit.test.ts:853 expect(message,).toContain( at fn (file://package/mvm/cli/src/backend/ovh/instances.unit.test.ts:853:26)
```

Line 853 of the file at `92b6a6fed3` asks the message for the sentence of `instanceReads(...) - 1` failed reads.
So the case itself expected the words `0 reads of the instance failed, each with ...`.

### What the failing line read

The wait the case drives reads the instance until its own bound passes,
and it checks that bound once at the top of each read:

```ts
const deadline = Date.now() + timeoutMs;
while (Date.now() < deadline) { ... }
```

The case gives it `timeoutMs: 25` and `pollIntervalMs: 1` on this machine's clock,
and its stand-in answers the first read with a status and every later one with `500`.
So everything the case asserts about failed reads follows from how much real time the first read was given:
with the whole package's 32 test files running at once on four cores,
the process holding this file can be off the processor for longer than 25 ms,
the first read then returns after the deadline has already passed,
the loop exits before it reads a second time,
and the message carries the status and no sentence about failed reads at all.

The fixture then answered that with a sentence no message writes,
`0 reads of the instance failed, each with ...`,
and the case failed comparing two strings that had nothing to do with the wait.
What it read was its own arithmetic,
not the wait.

### Measured

The body of the case was replayed against the built `dist` and the same stand-in,
in a scope at a quarter of one CPU,
so that one read can be descheduled the way the whole run deschedules it.
Five runs of that body are what the replay printed,
and the first of them is the one that failed:
it read the instance once,
its one read took 104 ms of wall clock,
and line 853 then asked the message for the sentence of zero failed reads.
The four runs after it read the instance more than twenty times each,
spent 24 or 25 ms on the whole wait,
and passed:

```text
arm 1: reads=1 wait=104ms gaps=[] line853=FAIL
arm 2: reads=21 wait=25ms gaps=[1,2,1,1,1,2,1,1,1,2,1,1,1,1,1,2,1,1,1,1] line853=PASS
```

The same file at two CPUs passed in all five runs of the same replay:
the first read can be slow,
and every later read cannot be,
because each one is awaited inside a loop iteration whose pause is one millisecond.

The mechanism was then isolated in the same replay.
Holding the first read of the instance 40 ms,
past the case's 25 ms bound,
leaves one read,
a message with the status and no sentence about failed reads,
and line 853 red;
the same body with no delay reads the instance five times and passes.

The whole-package run itself was red once in four runs on the same tree,
its four runs ending at `2026-11-30T20:35:36-05:00`,
`2026-11-30T20:43:04-05:00`,
`2026-11-30T20:44:28-05:00`
and `2026-11-30T20:45:24-05:00`.
The failure is rare enough that one red run is what a reader gets,
and the replay above is what says why.
The file alone,
`mise run //package/mvm/cli:test:unit -- package/mvm/cli/src/backend/ovh/instances.unit.test.ts`
at `2026-11-30T20:45:43-05:00`,
exited 0 in 10.33 s with one `[PASS]` record naming all of its cases.
A single case cannot be asked of the harness,
which runs a whole file and has no filter,
so the case alone is what the probe replays.

### What was changed

The three waits of this backend that end at a bound now take the two players a wait over a deadline needs,
`now` and `waitFor`,
`Date.now` and `wait` by default,
the way `src/session-daemon-retry.ts` already takes its own:
`waitUntilRunning` and `waitForSnapshotReady` in `src/backend/ovh/instances.ts`,
and `waitUntilDeleted` in `src/backend/ovh/delete-wait.ts`.
Nothing changes for a caller that passes neither.

Two sibling cases of this file counted their failed reads the same way,
and are mended with it:
"waitForSnapshotReady ends at its bound keeping the last status an answering read gave,
and saying what failed",
and "waitUntilDeleted ends at its bound keeping the status the last read that answered gave,
and the reads that failed after it".
The three cases now hand the wait a clock that reports the few values the case wrote,
and a pause that resolves at once,
so the number of reads each bound holds is the case's own statement about the wait
rather than this machine's behaviour.
None of them spends 25 ms on the bound any more.

The file's own `failedReadsSentence` now throws for a count of 0
instead of writing a sentence the message never carries,
so a case that lands on zero reads says which count it could not write for.

A case was added for the branch the failure sat in:
"waitUntilRunning ends at its bound saying nothing about a read that failed when every read answered"
holds the message to the sentence it writes when no read failed,
as a whole string,
because two claims about that clause had come from the same builder in the same case.

### Shown to fail and shown to hold

The added case was shown red by taking the source's guard out,
which is the line that writes the clause only when a read failed:

```diff
-  if (readFailures.length > 0) {
-    known.push(failedReadsSentence({ readFailures, subject: 'the instance' }));
-  }
+  known.push(failedReadsSentence({ readFailures, subject: 'the instance' }));
```

With it out,
the file alone exited 1 at `2026-11-30T20:51:44-05:00`:

```text
[error] [2026-12-01T01:51:44.228Z] [ovh instances] [waitUntilRunning ends at its bound saying nothing about a read that failed when every read answered] [FAIL] (1.0ms) AssertionError: expected 'instance dev did not reach ACTIVE wit…' to equal 'instance dev did not reach ACTIVE wit…'  @instances.unit.test.ts:984 expect(message,).toBe(
```

and with it back the same file exited 0 in 12 s.

### The whole run after

`mise run //package/mvm/cli:test:unit` over the package,
on this branch with `origin/main` at `92b6a6fed3` (`2026-11-30T20:29:05-05:00`) as its base,
in a scope of 350% CPU and 14 GiB,
exited 0,
its last line written at `2026-11-30T20:54:56-05:00`,
and printed 118 `[PASS]` records with no `[FAIL]` line.
Both cases are named in the suite's record.
The first is `waitUntilRunning ends at its bound keeping the last status an answering read gave, and saying what failed`,
and the second is `waitUntilRunning ends at its bound saying nothing about a read that failed when every read answered`.

### What is left open

A bound a case gives a wait is not the only place where a test file of this package counts what a real clock allowed.
What is mended here is the three cases that count failed reads as `reads - 1`;
a case that counts something else after a real bound is still worth reading for this shape.

### Verification

```sh
# from the worktree root
mise run //package/mvm/cli:test:unit
mise run //package/mvm/cli:test:unit -- package/mvm/cli/src/backend/ovh/instances.unit.test.ts
mise run //package/mvm/cli:lint
```

## A fixture that looked for a line starting `unit ` while the runner glues the helper's output onto its own status line

Recorded `2026-11-30T20:53:34-05:00`,
mended `2026-11-30T21:23:06-05:00` in `46c0157bcf`.
This covers one red test of `package/cargo-shadow/cli` on `main`,
found while a round read the crate's own suite:

`bounded_run_end::retire_tests::a_run_whose_retire_is_refused_prints_the_warning_on_its_own_standard_error`.

### Symptom

The crate's own test task,
`mise run //package/cargo-shadow/cli:test`,
exited 1 twice in a row on this host's clock (`2026-12-01T01:25:31-05:00` and `2026-12-01T01:52:48-05:00`,
the day after this record's own date because the runs crossed midnight),
with 1,260 of 1,261 tests passed and that one failed.
The same test failed alone in three of three runs,
so it is not the shared-path or load shape of the record in section `Symptom`:

```sh
# from `package/cargo-shadow/cli`
cargo nextest run --release -E "test(a_run_whose_retire_is_refused_prints_the_warning_on_its_own_standard_error)"
```

### What the failing line read

```text
refused: the helper printed no unit:
running 1 test
test bounded_run_end::retire_tests::retire_warning_fixture ... unit cargo-shadow-2919647732c3f653e44e936fb8de607f.scope
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1219 filtered out; finished in 0.20s
```

The `unit <name>` text the test wanted is in that output.
`retire_warning_fixture` (`src/bounded_run_retire_tests.rs`) starts an inner `cargo nextest run`
of one test of the same binary,
and read the unit's name with `line.strip_prefix("unit ")`,
which found nothing here because the runner writes its own status words on the same line
(`test <name> ... ` before the test's output and `ok` after it),
so the helper's line did not begin with `unit `.

### What the runner does, measured

The runner is libtest,
and it decides where a test's name goes by one number:
`let is_multithreaded = opts.test_threads.unwrap_or_else(get_concurrency) > 1;`
(`library/test/src/console.rs:290`),
where `get_concurrency` answers `RUST_TEST_THREADS` or `thread::available_parallelism()`
(`library/test/src/helpers/concurrency.rs:7` to `17`).
With two or more,
the name is written together with the result
(`write_result`,
`library/test/src/formatters/pretty.rs:239`);
with one,
it is written before the test runs
(`write_test_start`,
`library/test/src/formatters/pretty.rs:224`),
so the test's own output continues that line.
Those line numbers are the `rust-src` copy of `nightly-2026-11-16`,
the only installed toolchain that carries one;
the measurement in section `What the runner does, measured` was taken with the active `nightly-2026-11-29`.

`available_parallelism()` follows the cgroup CPU quota,
and a probe of this round printed it under four scopes of its own
(`systemd-run --user --scope --slice=agent-work.slice`,
one process each):

```text
## CPUQuota=100%
cpu.max=100000 100000 available_parallelism=1
## CPUQuota=150%
cpu.max=150000 100000 available_parallelism=1
## CPUQuota=200%
cpu.max=200000 100000 available_parallelism=2
## CPUQuota=400%
cpu.max=400000 100000 available_parallelism=4
```

So the same binary,
and this control,
are red inside a scope of one CPU and green inside a scope of two:

```sh
# from the worktree root, the red arm (kept in the round's log)
systemd-run --user --scope --slice=agent-work.slice --property=CPUQuota=100% \
  --property=Delegate=yes -- bash -c 'cd package/cargo-shadow/cli && \
  cargo nextest run --release -E "test(=bounded_run_end::retire_tests::a_run_whose_retire_is_refused_prints_the_warning_on_its_own_standard_error)"'
```

The failing arm printed the same glued line the earlier round read,
with the helper's own `unit ` text inside the runner's status line.
Which of the two arms the round that first recorded this ran in is not in its log:
that log names the unit of its scope (`run-p982372-i26098551.scope`) and no property of it.

### The mend

The defect was the fixture's reading and not the crate's wording:
a line the runner also writes is not a line the fixture may match at its start.
The helper now prints `WARNING_UNIT_MARKER`,
a constant defined once in `src/bounded_run_retire_tests.rs`,
and the control looks for that marker anywhere in a line and takes the token after it,
so the two cannot drift apart and no other writer of that stream can be taken for it.

The words the control judges come from the code that prints them,
in the same commit:
`WARNING_LEAD` in `src/bounded_run_end.rs` is what `retire_and_warn` writes in front of a warning;
`warning_about_the_unit` in `src/control_group_retire.rs` is the beginning all four of the step's answers share;
and the three answers and two tails are constants beside `retire`.
The control builds the head of the line it looks for from the unit it read,
so it cannot match another warning the same run prints,
such as the sweep's of an earlier run's scopes,
which carries the same lead.

### What is left open

Nothing here needs another round:
the control is green in both arms,
and the crate's own suite is green.
The lesson worth keeping is the general one:
a fixture that reads its child's output through the child's own test runner has to look for a marker of its own,
and never for the shape of a line the runner writes.
The crate's other warnings still type `cargo-shadow: warning: ` where they print it;
`WARNING_LEAD` is the one the retirement's warning reads,
and a later change could give the rest that source.

### Verification

```sh
# from the worktree root
mise run //package/cargo-shadow/cli:test
# the one test, in both arms
systemd-run --user --scope --slice=agent-work.slice --property=CPUQuota=100% --property=Delegate=yes \
  -- bash -c 'cd package/cargo-shadow/cli && \
  cargo nextest run --release -E "test(=bounded_run_end::retire_tests::a_run_whose_retire_is_refused_prints_the_warning_on_its_own_standard_error)"'
systemd-run --user --scope --slice=agent-work.slice --property=CPUQuota=200% --property=Delegate=yes \
  -- bash -c 'cd package/cargo-shadow/cli && \
  cargo nextest run --release -E "test(=bounded_run_end::retire_tests::a_run_whose_retire_is_refused_prints_the_warning_on_its_own_standard_error)"'
```

## The shared task fanouts read the smallest cgroup `cpu.max` quota above them

Recorded 2026-12-17T02:45:00-05:00,
unapproved and non-final.
This answers issue 6720's runner part.

### Symptom and the reader

Node's `availableParallelism()` answers the CPU affinity mask and ignores the cgroup v2 quota.
In a scope of `CPUQuota=300%` under this run's own `CPUQuota=400%` scope,
`nproc` printed 3 and `availableParallelism()` printed 32,
while `cpu.max` of the scope read `300000 100000` and the parent read `400000 100000`.
The task runner used `availableParallelism()` in the root `task.ts`,
the shared prelude,
`task-dispatch.ts` and `task-execution.ts`,
and the root `mise.toml` fans out package tasks and runs unit files with it too.
So a task with a 3-CPU quota could start 32 children.

`package/monorepo-task/cli/src/processor-allowance.ts` is now the single reader:
it reads the `0::` line of `/proc/self/cgroup`,
walks `cpu.max` from the process's
cgroup up to `/sys/fs/cgroup` taking the smallest finite quota,
reads `max` as
no limit,
floors a fractional quota to whole processors with one as the floor,
caps the result at `availableParallelism()`,
and returns `availableParallelism()`
when no cgroup v2 hierarchy or quota is readable.

### Controls

`src/processor-allowance.unit.test.ts` covers the hierarchy,
`max`,
fractional and below-one quotas,
malformed files,
a v1-only `/proc/self/cgroup`,
and the affinity cap.
The task-graph controls run a template child fanout and the shared prelude
test-file runner in the capped scope with one more child than the allowance:
against the old `availableParallelism()` bound both failed with
`expected 4 to be at most 3` (source and built consumers),
and with `availableProcessors()` restored both passed.

### Measurement

`package/logger/core`'s nine unit test files ran in a fresh scope at
`CPUQuota=300%`,
`MemoryMax=4G`,
`TasksMax=2048` and `IOWeight=1`,
old and new arms alternating,
each arm given the width returned by
`availableParallelism()` (32) or `availableProcessors()` (3) in that scope.
All runs exited 0 with no failing file.

Measured on the final asynchronous reader:

- Old arm 1:
  wall 5988.1 ms,
  processor time 3.423 s,
  throttled 10.211 s,
  peak processes 12,
  peak threads 98,
  peak memory current 450,768,896 bytes.
- Old arm 2:
  wall 5863.1 ms,
  processor time 3.247 s,
  throttled 9.113 s,
  peak processes 10,
  peak threads 92,
  peak memory current 453,931,008 bytes.
- New arm 1:
  wall 5268.4 ms,
  processor time 2.849 s,
  throttled 0.967 s,
  peak processes 6,
  peak threads 60,
  peak memory current 236,060,672 bytes.
- New arm 2:
  wall 5902.0 ms,
  processor time 2.837 s,
  throttled 0.235 s,
  peak processes 6,
  peak threads 52,
  peak memory current 241,795,072 bytes.

The new arm's wall time against the old arm beside it was 0.88 and 1.01 times,
inside the old arm's own 2 percent spread,
so no wall-time difference is
claimed;
the new bound was not slower.
It throttled for 0.24 to 0.97 s where
the old arms throttled for 9.1 to 10.2 s,
held 6 processes and 52 to 60 threads
where the old arms held 10 to 12 processes and 92 to 98 threads,
and held 236
to 242 MB where the old arms held 451 to 454 MB.

### What this does not prove

The two arms measured one package on this host in one window;
a package whose files mostly wait on external processes may gain less wall time.
`package/ssg/aquati.cat` and `package/ide/app` still call
`availableParallelism()` for their own worker and container defaults,
outside the shared task runner this change bounds.
