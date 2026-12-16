# A bounded listing read ends its process before its bound fires, on Node v26.14.0

Recorded 2026-12-06T11:51:45-05:00.
Unapproved and non-final:
the change is committed on branch
`fix/pi-shared-subagent-driver-a-bounded-listing-read-holds-the-process-until-its-bound-fires`
and no owner has declared it done.
What is recorded here was read from the tree or run on this workstation,
and each item says which.

## Symptom

A process whose only pending work is one bounded NeuralWatt listing read ends
before that read's bound fires.
When the read is a module's top-level await,
the process ends on Node's own warning and exit status instead of on the read:

```text
Warning: Detected unsettled top-level await at <the fixture>:245
  const listing = await fetchNeuralWattListing({
                  ^
```

and the exit status is 13.
No line naming the bound is printed,
and no timeout fallback happens,
because nothing settled the read.

The state was met once by a real run.
On 2026-12-06 a merge owner ran this package's whole `test:unit`
while another of its own commands built the plugin beside it,
and the file `registration.unit.test.ts` failed once in that run.
That log is not in this branch (nothing under `~/temp` outlives a day,
`AGENTS.md` rule `SXD`),
so its three lines are copied here:

```text
[warn] [2026-12-06T15:51:56.864Z] [pi-plugin-neuralwatt] [readStartCatalog] the live listing read did not answer at this start (failed): NeuralWatt listing GET https://api.neuralwatt.com/v1/models failed at the transport step: connection refused
Warning: Detected unsettled top-level await at file:///home/user/Monochromatic/.claude/worktrees/lane-d-check-of-round-952-neuralwatt-qwen-merged-2026-12-06/package/pi-plugin/neuralwatt/src/registration.unit.test.ts:259
Error: test files failed: /home/user/Monochromatic/.claude/worktrees/lane-d-check-of-round-952-neuralwatt-qwen-merged-2026-12-06/package/pi-plugin/neuralwatt/src/registration.unit.test.ts
```

Those were line 27,
line 28 and line 38 of `neuralwatt.test-unit.log` in the merge owner's `round-952/lane-d-verify` folder,
and `rg -c '\[PASS\]'` over that file answered 12 against the 15 the same file printed when run alone on the same tree.
The merge went ahead with the red recorded as a contention defect
(merge commit `e2078e70f3`,
item (a) of its message).

Two things that log settles:
the built entry the file imports loaded,
since two of its cases ran and one registered a provider,
so neither an import failure nor a module-evaluation failure is the state;
and the failure before the warning is a refused connection from another case's stand-in fetcher,
not a torn read.
What it does not settle is which moment of the drain the broken await landed on.

The case that met the state is `falls back to the generated recording when the bound expires, naming the bound`,
the third child of the file's first suite.
On the tree this round started from (`main` at `cb5b3f0f11`)
it stands at `package/pi-plugin/neuralwatt/src/registration.unit.test.ts:307` to `:332`,
its suite's `await describe({` at `:259`,
and it hands the extension factory `timeoutMs: 5` at `:313`
with a fetcher (at `:314` to `:322`) that settles only when the signal it is given aborts.
`timeoutMs` appears nowhere else in that file,
so no other case of it rests on a timer firing.

## Root cause

`AbortSignal.timeout` owns a timer Node does not count as work.
A process whose only pending work is that timer has nothing keeping its event loop alive,
so Node ends the process while the timer is still pending,
and `process.getActiveResourcesInfo()`,
which lists the resources keeping the loop alive,
never names that timer.

The call chain,
on the tree this round started from:

- `package/pi-plugin/neuralwatt/src/index.ts:166` awaits the catalog before it registers anything:
  `const start: StartCatalog = await readStartCatalog({`.
- `package/pi-plugin/neuralwatt/src/start-catalog.ts:232` reads the live listing:
  `const listing = await fetchNeuralWattListing({`.
- `package/agent-harness-shared/neuralwatt-listing/src/fetch-listing.ts:106` defaults the bound
  to `timeoutMs = NEURALWATT_LISTING_TIMEOUT_MS,`.
- `package/agent-harness-shared/neuralwatt-listing/src/constants.ts:46` is that figure:
  `export const NEURALWATT_LISTING_TIMEOUT_MS = 10_000;`.
- `package/agent-harness-shared/neuralwatt-listing/src/fetch-listing.ts:117` at that tree produced the unref'd timer:

```ts
// package/agent-harness-shared/neuralwatt-listing/src/fetch-listing.ts, before the change
    const response = await fetcher({
      url: NEURALWATT_LISTING_URL,
      signal: AbortSignal.timeout(timeoutMs),
    });
```

`git log -S'AbortSignal.timeout' --format='%h %cI %s' -- package/agent-harness-shared/neuralwatt-listing/src`
names one commit,
`6d998b589a 2026-11-07T22:52:44-05:00`,
and the file had not been touched since.

The bound's rejection has to satisfy `package/pi-plugin/neuralwatt/src/start-catalog.ts:81` to `:89`,
which reads a `DOMException` named `TimeoutError` in the failure's cause,
so the timeout fallback and its one line are chosen by the reason the bound aborts with,
not by the endpoint's own failure.

### The two halves, measured

Both arms of the abort-signal probe,
on Node v26.14.0,
quoted whole from its log
(`arm alone` is the process holding `AbortSignal.timeout(5)` and a listener on its abort and nothing else;
`arm held` is the same with a 50 ms `setTimeout` holding the loop):

```text
arm alone: timers listed as keeping the loop alive: 0
exit 0: the abort listener ran: false
arm alone exit status: 0

arm held: timers listed as keeping the loop alive: 0
the listener ran
the holder ran
exit 0: the abort listener ran: true
arm held exit status: 0
```

Arm `alone` ends 0 with the listener never run.
Arm `held` runs it,
which is the positive control:
a null result from the first arm is a real one.

Arm `unsettled` of the unsettled-await and active-timer probe is a top-level await nothing settles:

```text
Warning: Detected unsettled top-level await at file:///home/user/temp/agent/pi-shared-subagent-driver-a-bounded-listing-read-holds-the-process-until-its-bound-fires-scratch/probes/unsettled-await-probe.ts:4
  await new Promise(function neverSettles() {});
  ^
```

```text
arm unsettled exit status: 13
```

Arm `timer` of the same probe is `process.getActiveResourcesInfo()` at three moments:

```text
with a timer set: ["Timeout"]
after clearTimeout: []
with AbortSignal.timeout pending: []
```

One `Timeout` while a `setTimeout` is set,
none after `clearTimeout`,
and none while an `AbortSignal.timeout` is pending,
which is why that timer cannot hold a process open.

A third probe ran the same shape without being written for it:
it awaited `once(signal, 'abort')` on an `AbortSignal.timeout(5)` with nothing else pending,
and it ended with the same warning and exit status 13.
Its held arm,
with a 50 ms holder,
printed the reason that timer carries:

```text
name=TimeoutError message=The operation was aborted due to timeout constructor=DOMException
```

## Verification

### The environment

- Node:
  `node --version` answered `v26.14.0`.
- The tree:
  branch `fix/pi-shared-subagent-driver-a-bounded-listing-read-holds-the-process-until-its-bound-fires`,
  made from `main` at `cb5b3f0f11`.
- The change:
  commit `611d0b8db6`,
  `2026-12-06T11:50:16-05:00`.
- Every run in section `The environment` is its own `systemd-run --user --scope --slice=agent-work.slice` with `CPUQuota`,
  `MemoryMax`,
  `TasksMax`,
  `IOWeight` and `RuntimeMaxSec` set,
  and every log named in section `The environment` was written once,
  under its own name,
  outside the branch.

### The control, by name

`package/agent-harness-shared/neuralwatt-listing/src/a-bounded-read-with-nothing-else-pending.fixture.ts`
is a module whose only top-level await is one `fetchNeuralWattListing`,
taken from `../dist/final/node/index.mjs` as this package's tests take it.
It plays two arms,
named by its first argument:

- `bound`:
  the fetcher settles only when the signal the read handed it aborts,
  so the read ends at its bound.
- `answers`:
  the fetcher answers at once,
  so the read ends with a listing.

Its bound is `BOUND_MS`,
the 5 ms the two neighbour cases pass to the same read.
It prints the failure it caught and the class name its cause carries on standard error,
or the listing on standard output when the read answered,
and in both arms the `Timeout` resources still keeping its process alive once the read settled.

The case is `ends its process at the bound, and not on an await nothing settles`,
in `package/agent-harness-shared/neuralwatt-listing/src/fetch-listing.unit.test.ts`.
It runs one arm of the fixture in a process of its own through `process.execPath`,
keeps standard output and standard error apart,
writes the child's own words into the run's log,
and asserts of the child:

- the exit status is 0;
- standard output is empty,
  since the read answered nothing;
- standard error holds `the read threw NeuralWattListingError:`,
  which is the failure class `fetchNeuralWattListing` wraps every transport failure in;
- standard error holds `its cause is named: TimeoutError`,
  which is the classification `readStartCatalog` reads;
- standard error holds `timers keeping this process alive once the read settled: 0`,
  which is the bound cleared rather than leaked,
  counted without a clock;
- standard error does not hold `Detected unsettled top-level await`.

Its second case,
`answers its process with the listing and leaves no timer behind`,
plays the `answers` arm and asserts the exit status,
the listing line `the read answered, and its entries are: answered-model`,
and that standard error holds only the timers line with 0.
A child that overruns 30,000 ms is killed with `SIGKILL` by `execFile`'s own `timeout`,
so a red is never a child left running.

### The red

Run alone on the red commit `64c8b1b594`,
with the read still bounded by `AbortSignal.timeout`,
quoted whole from the log:

```text
[the bound arm of the bounded-read fixture] exit 13
[its standard output]
[its standard error]
Warning: Detected unsettled top-level await at file:///home/user/Monochromatic/.claude/worktrees/pi-pi-shared-subagent-driver-a-bounded-listing-read-holds-the-process-until-its-bound-fires/package/agent-harness-shared/neuralwatt-listing/src/a-bounded-read-with-nothing-else-pending.fixture.ts:245
  const listing = await fetchNeuralWattListing({
                  ^



[error] [2026-12-06T16:45:57.697Z] [fetchNeuralWattListing] [ends its process at the bound, and not on an await nothing settles] [FAIL] (67ms) AssertionError: expected 13 to equal +0  @fetch-listing.unit.test.ts:313 expect(outcome.status,).toBe(0,); at fn (file://package/agent-harness-shared/neuralwatt-listing/src/fetch-listing.unit.test.ts:313:33)
```

There is no `TypeError` in that red and no line about a missing method:
the child ended 13 on the warning,
which is the missing bound itself.
The `answers` arm passed in the same run,
so the red is one arm of a working read and not a broken fixture.

### The green

Run alone on the change,
`fetch-listing.unit.test.ts` whole,
quoted whole from the log:

```text
[the answers arm of the bounded-read fixture] exit 0
[its standard output]
the read answered, and its entries are: answered-model
[its standard error]
timers keeping this process alive once the read settled: 0
[the bound arm of the bounded-read fixture] exit 0
[its standard output]
[its standard error]
the read threw NeuralWattListingError: NeuralWatt listing GET https://api.neuralwatt.com/v1/models failed at the transport step
its cause is named: TimeoutError
timers keeping this process alive once the read settled: 0
[info] [2026-12-06T16:50:08.006Z] [fetchNeuralWattListing] [PASS] returns the listing entries the endpoint sent, dropping non-record members, reads the listing endpoint through the default fetcher, throws a listing error naming the HTTP status when the endpoint answers non-OK, throws a listing error when the body is not a record, throws a listing error when the body carries no model list, wraps a transport rejection with its cause, wraps a body parse rejection with its cause, aborts and wraps the fetch when the bound expires, ends its process at the bound, and not on an await nothing settles, answers its process with the listing and leaves no timer behind (69ms)
exit status: 0
```

### The three cases that share this bound, and the two whole suites

Each case run alone,
and then each package's whole `test:unit`,
which builds first:

- `package/pi-plugin/neuralwatt/src/registration.unit.test.ts` alone:
  exit status 0,
  and its first suite's line names `falls back to the generated recording when the bound expires, naming the bound`
  among its passing children.
- `package/pi-plugin/neuralwatt/src/start-catalog.unit.test.ts` alone:
  exit status 0,
  and the suite line `[fallback to the generated recording]` names `names the bound when the read times out`.
- `package/agent-harness-shared/neuralwatt-listing/src/fetch-listing.unit.test.ts` alone:
  exit status 0,
  the line quoted under "The green".
- `mise run //package/agent-harness-shared/neuralwatt-listing:test:unit`:
  exit status 0,
  11 suite lines,
  and the `[fetchNeuralWattListing]` line names both new cases.
- `mise run //package/pi-plugin/neuralwatt:test:unit`:
  exit status 0,
  15 suite lines,
  and no `Warning: Detected unsettled top-level await` and no `[FAIL]` anywhere in that log.
  `rg -c '\[info\].*\[PASS\]'` over each log counts those suite lines:
  11 for the first,
  15 for the second.

`lint:types` and `lint:oxlint` were run after every edit:

- `//package/agent-harness-shared/neuralwatt-listing:lint:types`:
  exit status 0.
- `//package/agent-harness-shared/neuralwatt-listing:lint:oxlint`:
  exit status 0,
  0 warnings and 0 errors.
- `//package/pi-plugin/neuralwatt:lint:types`:
  exit status 0.
- `//package/pi-plugin/neuralwatt:lint:oxlint`:
  exit status 1,
  4 warnings and 1 error,
  on the state `main` already held (merge commit `e2078e70f3`,
  item (b)),
  and none of them on a line this round wrote:
  the whole change in that package is three comment lines in `start-catalog.ts`,
  replaced by three.

## The change this repository landed

```ts
// package/agent-harness-shared/neuralwatt-listing/src/fetch-listing.ts:132 to :161, after the change
    const bound = new AbortController();
    /**
     The bound's timer, which Node counts as work, so this process stays until the bound answers.
     */
    const timer = setTimeout(
      function abortTheReadAtItsBound(): void {
        bound.abort(
          new DOMException(
            TIMEOUT_ABORT_TEXT,
            'TimeoutError',
          ),
        );
      },
      timeoutMs,
    );
    /**
     Clears the bound when this read settles either way, so a read that answers leaves no timer
     behind and a bound that fired leaves none either.
     */
    using _boundClearedWhenTheReadSettles = {
      [Symbol.dispose](): void {
        clearTimeout(timer,);
      },
    };
    /**
     Endpoint response the status gate inspects before any body read.
     */
    const response = await fetcher({
      url: NEURALWATT_LISTING_URL,
      signal: bound.signal,
```

`TIMEOUT_ABORT_TEXT` is `The operation was aborted due to timeout`,
the text `AbortSignal.timeout` puts in its own `DOMException`,
so a failure read through the logging of this repository still says the same thing.
The signal a transport is handed still cancels a real request,
and `isTimeoutFailure` still reads the bound and not the endpoint.

The shape taken was the controller plus a timer this process keeps,
not a race against the timer's own rejection.
Every transport in this repository hands the signal to `globalThis.fetch`
(`fetch-listing.ts`'s `defaultListingFetch`,
`listing-recording-writer.ts`'s `credentialedListingFetch`,
and the DSH plugin,
which re-exports the same read),
`globalThis.fetch` rejects with the abort reason itself
(measured against a local server that never answers:
`the rejection is the abort reason itself: true`),
so no transport here ignores its signal and a race has nothing extra to settle.
A race would also add a way to reject a read that answered in the same millisecond as its bound,
which the controller alone cannot do.

The bound covers the fetch and the body read,
as the `AbortSignal.timeout` signal did,
and the disposer clears the timer when the read settles either way,
so a read that answers leaves no timer behind
(the case's `timers keeping this process alive once the read settled: 0` is that assertion,
and it holds for the reading arm as well as the bound arm).

`NEURALWATT_LISTING_TIMEOUT_MS`,
the `timeoutMs` parameter and its default,
the three cases' assertions and every message they assert are unchanged.

## The surfaces the same read serves

One bound,
four surfaces,
so a process whose only pending work is the read could end
before its bound at any of them:

- `package/pi-plugin/neuralwatt/src/start-catalog.ts:232`:
  the pi plugin's start,
  and through it the factory at `index.ts:166`.
- `package/dsh-plugin/neuralwatt/src/fetch-listing.ts:6` to `:11` re-exports this fetch,
  and the change there is nothing.
- `package/agent-harness-shared/neuralwatt-listing/src/listing-recording-writer.ts:542` to `:546`,
  the recorder the build runs,
  whose `timeoutMs = NEURALWATT_LISTING_TIMEOUT_MS,` is the same default.
- `package/pi-plugin/neuralwatt/README.md:42` states the bound as `NEURALWATT_LISTING_TIMEOUT_MS`,
  which is 10,000 ms,
  and `:48` to `:50` states that the recording serves only when the read fails,
  times out or maps to no serviceable model,
  and that one line names which.
  Neither the figure nor the reasons are this round's to move:
  the owner's answer of 2026-11-30 chose them,
  and its words are:

```text
  and the plugin reads the live list before Pi resolves a model,
  serving the generated recording only when that read fails,
  times out or maps to no models."
```

## Other unref'd bounds this round met

Each is the same mechanism and none is changed here;
none was measured in the state this file records,
and each line says what awaits it.

- `package/pi-plugin/neuralwatt/src/credential-memory.ts:107`:
  `const budget = AbortSignal.timeout(budgetMs,);`,
  one attempt's budget,
  awaited through `AbortSignal.any` inside a read that Pi's own process is running,
  so that process holds other work.
- `package/agent-harness-shared/qwen-token-plan-individual-listing/src/fetch-listing.ts:169`
  and `:172`:
  `AbortSignal.timeout(QWEN_TOKEN_PLAN_INDIVIDUAL_LISTING_TIMEOUT_MS),`,
  composed with the caller's own signal the same way,
  and awaited by that plugin's start.
- `package/agent-harness-shared/advisor/src/advisor-deadline.ts:99`:
  `const timeoutSignal = AbortSignal.timeout(initialRemainingMs,);`,
  a deadline's own signal rather than a wait for it.
- `package/agent-harness-shared/qwen-token-plan-individual-listing/mise.toml:91`:
  a task script
  awaits `const modelsDevResponse = await fetch(MODELS_DEV_V2_URL, { signal: AbortSignal.timeout(60_000) })`,
  where the task's own process holds the work either way.

## What the repository already knew

The same shape was met twice in this repository before this round,
and each place answered it in its own code:

```ts
// package/pi-shared/subagent-driver/src/flex-floor-of-a-lane.ts:219, :220
 The timer is one Node keeps, not the unref'd timer `AbortSignal.timeout` owns: a start whose only pending work was that one would
 end with an unsettled await instead of closing the lane, which is the wrong answer for a lane nothing was read for.
```

```ts
// package/pi-shared/model-review/src/attempt.unit.test.ts:355, :356
 `AbortSignal` timers are unref'd, so the wait holds a ref'd timer: without it
 an empty event loop ends the run before the deadline can fire.
```

The first is a bound in shipped code,
the second a test that waits on somebody else's bound.
A third was measured inside this package on 2026-12-06:

```ts
// package/pi-plugin/neuralwatt/src/mise.verify-extension.ts:73 to :79
 The runner calls the extension's factory itself, so the bound races the runner's
 promise against the same `FACTORY_BOUND_MS` expiry this file built when it drove
 the factory. The wait is a timer that holds this process open until it is
 cleared, and it is cleared when the race settles either way: an unref'd wait of
 2026-12-06 was measured not to fire at all when nothing else kept the loop alive,
 and the task then ended on Node's unsettled top-level await with no line naming
 the bound.
```

## The two records this round corrected

`doc/planning/neuralwatt-pi-plugin.md:259` stated the mechanism as it was written on 2026-11-07,
twenty minutes before the module existed,
and said:

```text
- Native `fetch` with `AbortSignal.timeout` for the listing request.
```

It now names what the code does:

```text
- Native `fetch` under a bound this repository owns:
  an `AbortController` aborted by a `setTimeout` that holds the process until the bound answers,
  whose abort reason is a `DOMException` named `TimeoutError`.
```

The classification's own doc comment at `package/pi-plugin/neuralwatt/src/start-catalog.ts:73`
to `:75` named the same timer,
and said:

```ts
// package/pi-plugin/neuralwatt/src/start-catalog.ts, before the change
 Whether a caught listing failure is the fetch bound expiring:
 `AbortSignal.timeout` rejects with a `DOMException` named `TimeoutError`, which
 the listing transport preserves as the failure's cause.
```

It now says:

```ts
// package/pi-plugin/neuralwatt/src/start-catalog.ts, after the change
 Whether a caught listing failure is the fetch bound expiring: the bound aborts
 with a `DOMException` named `TimeoutError`, which the listing transport
 preserves as the failure's cause.
```

Neither change moves the classification itself:
`isTimeoutFailure` still reads a cause named `TimeoutError`,
which is what both timers produce.

## What does not work

- Awaiting the read in a process with nothing else pending,
  which is the state this file records:
  the timer never fires (arm `alone`).
- A ref'd timer that only holds the loop,
  beside `AbortSignal.timeout`:
  it works,
  and it leaves two timers where the bound is one,
  so the thing that decides when the read ends is still the unref'd one,
  and a reader has to know that to know when the fallback line is written.
- A holder kept only in the tests,
  which is what the second quotation under "What the repository already knew" does for a wait on a signal:
  it is the right shape for a test that waits on somebody else's bound,
  and it leaves the product's own bound unref'd,
  so the process that ships still ends before its bound.
- Racing without aborting:
  `Promise.race` against a timer settles the read but leaves the request running,
  so a stalled endpoint's socket outlives the bound.

## What this does not prove

- The rate.
  One run met the red,
  on 2026-12-06,
  and no other run recorded here did;
  this file does not say how often a drain falls on that await,
  and the fixture makes it certain rather than common.
- The moment the drain fell on in that run.
  The kept log names the await and the exit status,
  not which other work of the process ended first,
  so the mechanism is settled for the fixture and only inferred for that run's shape.
- Any torn read of the built entry.
  Every test file of the plugin loads the built entry a build beside the run replaces
  (`credential.unit.test.ts:39`,
  `dispatch-payload.unit.test.ts:33`,
  `projection.unit.test.ts:31`,
  `provider.unit.test.ts:27`,
  `start-catalog.unit.test.ts:28`,
  and `registration.unit.test.ts:48`),
  which is the package's design:
  its README states that `test:unit` builds first and then runs
  every `src/*.unit.test.ts` against the built entry (`README.md:181` to `:183`).
  The kept log shows the entry loaded,
  and no run recorded here met a torn read.

## The built entry these cases load, which this round does not own

The cases in section `The built entry these cases load, which this round does not own` load the built entry that a build beside the run replaces,
and this round changes nothing about that loading,
its ordering or its risk.

## Upstream filing decision

Nothing to file.

1.  Is it upstream's fault:
    no.
    An unref'd timer is documented Node behaviour,
    and `process.getActiveResourcesInfo()` lists only the resources keeping the loop alive,
    which is why the timer is absent from it (arm `timer`).
    The defect was this repository's assumption that a bound would fire inside a process with nothing else to do.
2.  Can upstream fix it:
    not applicable,
    since there is no defect to fix.
3.  Is upstream supporting the use case:
    yes,
    and it says so:
    `AbortSignal.timeout` is documented as a timeout that does not keep the event loop alive.
4.  Would the repository welcome a contribution:
    not applicable,
    since nothing is proposed.
5.  Will upstream fix it:
    nothing to fix.
6.  A minimal prototype:
    the fix this repository needed is the change recorded in section `Upstream filing decision`,
    inside our own code.

No issue is filed,
and none is drafted.
The state was searched for first and holds no issue:
`gh issue list --state all --search` answered `[]` on 2026-12-06 for "neuralwatt registration test",
for "AbortSignal.timeout bound event loop exits" and for "listing read bound timeout pi-plugin".
Its only record is item (a) of merge commit `e2078e70f3`'s message.
