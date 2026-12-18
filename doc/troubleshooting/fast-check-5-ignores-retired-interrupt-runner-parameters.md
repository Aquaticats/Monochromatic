# fast-check 5.0.0 ignores the retired interruptAfterTimeLimit runner parameters, so a timed campaign never stops

Status:
unapproved and non-final.
Written on 2026-12-18 by a Pi run.
What was done and checked is in Verification;
the upstream filing decision is open to the project owner.

## Symptom

A fuzz campaign run through `package/logger/core.fuzz:fuzz -- --budget 3000`
or `package/toml-edit/core.fuzz:fuzz -- --budget 3000` did not stop when its
per-property time budget elapsed.

In GitHub Actions run 50276460644,
`logger-fuzz` ran `//package/logger/core.fuzz:fuzz -- --budget 3000` and both
scheduled orchestration properties failed at the harness timeout:

```text
TimeoutError: Timed out after 33000ms
```

The harness failure line at 10:51:59Z named the property
`the real sinks and the model agree on attempts, deliveries, flush deadlines, breadcrumbs, and throws`
and took `(33.0s)`.

The same check failed in the second property at 33.0s,
and the task ended:

```text
[error]//package/logger/core.fuzz:fuzz -- --budget 3000 failed
```

`toml-edit-fuzz` ran `//package/toml-edit/core.fuzz:fuzz -- --budget 3000`,
printed:

```text
Fuzz campaign over 6 property files at 3000ms each
fuzzing src/emit.property.unit.test.ts
```

and then printed nothing until the job's 90-minute execution limit cancelled it:

```text
##[error]The operation was canceled.
```

On a four-processor,
8 GiB Beam machine running the same commands from a pushed checkout of commit
`81d3d942b3cf04048131e6cc235a252f2b30008c`,
the logger campaign failed the same two properties at 33.0s,
and the toml-edit campaign hung at `fuzzing src/emit.property.unit.test.ts`
until an external `timeout 60` ended it with status 124.
After the fix at commit `84bf88f633b44143325c82dac2d4f772cb23190f`,
both campaigns completed on a one-processor,
2 GiB Beam machine:
the logger campaign passed both property files with its last verdict at
`2026-12-18T15:57:03.028Z`,
the toml-edit campaign passed all six property files with its last verdict at
`2026-12-18T15:57:41.495Z`,
and the full task lists of both checks passed in 3 minutes 13 seconds,
from `2026-12-18T15:56:04Z` to `2026-12-18T15:59:17Z`,
against the workflow's 90-minute job limit.

## Root cause

Both sidecars' `src/fuzz-budget.ts` passed the retired fast-check 4 runner
parameters to `assert` in campaign mode:

```ts
// package/toml-edit/core.fuzz/src/fuzz-budget.ts, before the fix
type FuzzRunParams = {
  readonly interruptAfterTimeLimit?: number;
  readonly markInterruptAsFailure?: boolean;
  readonly numRuns: number;
};
return {
  params: {
    numRuns: Number.MAX_SAFE_INTEGER,
    interruptAfterTimeLimit: budget,
    markInterruptAsFailure: false,
  },
  timeout: budget + CAMPAIGN_TIMEOUT_MARGIN_MS,
};
```

The sidecar declared its own structural `FuzzRunParams` type,
so TypeScript accepted those fields without checking them against fast-check's
`Parameters` type.

fast-check 5.0.0 moved both parameters to the
`interruptAfterTimeLimit` plugin and removed them from `Parameters`.
The migration guide states the mapping at
[`from-4.x-to-5.x.md` lines 144 to 158][migration-mapping]:

- previous runner parameter `interruptAfterTimeLimit: timeMs` became plugin
  `fc.interruptAfterTimeLimit(timeMs)`;
- previous runner parameters `interruptAfterTimeLimit: timeMs` and
  `markInterruptAsFailure: true` became plugin
  `fc.interruptAfterTimeLimit(timeMs, { failOnInterrupt: true })`.

The installed `fast-check@5.0.0` `Parameters` interface keeps fields such as
`seed`,
`randomType`,
`maxSkipsPerRun`,
`path`,
`examples`,
`endOnFailure`,
`numRuns`
([`Parameters.ts:37`][parameters-numruns]) and
`plugins` ([`Parameters.ts:119`][parameters-plugins]);
the `interruptAfterTimeLimit` and `markInterruptAsFailure` fields are absent,
so neither name,
including `failOnInterrupt`,
is read from the runner
parameters.
The fast-check runner does not consume those option keys,
so the campaign's `numRuns: Number.MAX_SAFE_INTEGER` was honored with no time
limit at all.

The plugin's own source shows both the timer and the synchronous check it relies on.
`interruptAfterDelay` records the deadline and resolves a
`PreconditionFailure(true)` when the timer fires
([`InterruptAfterTimeLimitPlugin.ts:24` to `:44`][plugin-delay]).
`timeLimitRunner` checks `interrupt.expired()` before each run and returns
`new PreconditionFailure(true)` when expired
([`InterruptAfterTimeLimitPlugin.ts:61` to `:65`][plugin-expired]).
`RunnerIterator.handleResult` sees the failure's `interruptExecution` flag and
calls `runExecution.interrupt()`
([`RunnerIterator.ts:49` to `:68`][runner-interrupt]).
`onAllRunsComplete` throws only when the run did not fail,
was interrupted,
the plugin's probe owned the interrupt,
and either `failOnInterrupt` is set or no run succeeded;
`failOnInterrupt` defaults to `false`
([`InterruptAfterTimeLimitPlugin.ts:89` to `:98`][plugin-options] and
[`:140` to `:168`][plugin-complete]).

The two checks failed in different shapes because of their property bodies:

- The logger orchestration properties await real sink timers,
  so the event loop turns and the harness `it` timeout
  (`budget + 30 s` = 33 s) fires,
  reporting two `TimeoutError` failures.
- The toml-edit emit property's async predicate settles in microtasks alone.
  The old plan installed no plugin timer,
  so only the harness timeout could stop it;
  the continuous microtask loop starves Node's timer phase,
  so that harness timeout never fires either,
  and the process runs unbounded until an external kill.

## Verification

Version under test:
`fast-check` 5.0.0 (installed `package.json`,
release tag [`v5.0.0`](https://github.com/dubzzz/fast-check/releases/tag/v5.0.0),
source commit `59f9c0dcae637e09e132db3415e1060efa8a6a7d`),
Node 26.15.1 on Linux x86-64.

The runnable harness is a property whose async predicate settles in microtasks
alone,
run under a 100 ms campaign budget:

```ts
// probe.ts
import {
  assert,
  integer,
  interruptAfterTimeLimit,
  property,
} from 'fast-check';

let runs = 0;
await assert(
  property(integer(), async function countRun() {
    runs += 1;
  }),
  {
    numRuns: Number.MAX_SAFE_INTEGER,
    plugins: [interruptAfterTimeLimit(100,),],
  },
);
console.log(JSON.stringify({ runs, },),);
```

The repository guards this working shape in
`package/logger/core.fuzz/src/fuzz-budget.unit.test.ts` and
`package/toml-edit/core.fuzz/src/fuzz-budget.unit.test.ts`.
Each test runs the sidecar's plan in a child process with the sidecar's own
budget environment variable,
kills the child after a deadline,
and asserts that campaign mode is active,
that at least one run completed,
and that fewer runs completed than the plan's `numRuns` asked for.

Patterns that work cleanly:

- `plugins: [interruptAfterTimeLimit(100, { failOnInterrupt: false })]`
  with `numRuns: Number.MAX_SAFE_INTEGER` stops the microtask-only property
  after about the budget and returns success,
  because `timeLimitRunner` reaches `interrupt.expired()` on a later run.
- The same `plugins` option with an async predicate that awaits real timers
  stops through the plugin timer's abort signal as well as the expired check.
- The guard tests pass in both sidecars:
  `task-run //package/logger/core.fuzz:test:unit` and
  `task-run //package/toml-edit/core.fuzz:test:unit`.

Patterns that fail:

- The retired runner parameters
  `{ numRuns: Number.MAX_SAFE_INTEGER, interruptAfterTimeLimit: 100, markInterruptAsFailure: false }`
  are ignored;
  a child running the microtask-only property does not return
  within the guard test's 5 s deadline and is killed.
- With the retired parameters,
  the toml-edit campaign stayed at
  `fuzzing src/emit.property.unit.test.ts` until `timeout 60` exited 124,
  and the logger campaign hit the 33 s harness timeout in both orchestration
  properties.

## Verified workaround

Pass the plugin through `params.plugins` and keep the default
`failOnInterrupt: false` behavior that `markInterruptAsFailure: false` asked
for (the returned block at lines 149 to 161 of
`package/logger/core.fuzz/src/fuzz-budget.ts` and lines 144 to 156 of
`package/toml-edit/core.fuzz/src/fuzz-budget.ts` after the fix):

```ts
return {
  params: {
    numRuns: Number.MAX_SAFE_INTEGER,
    // fast-check 5 reads the time limit only as a plugin, never as a runner parameter.
    plugins: [
      interruptAfterTimeLimit(
        budget,
        { failOnInterrupt: false, },
      ),
    ],
  },
  timeout: budget + CAMPAIGN_TIMEOUT_MARGIN_MS,
};
```

Tradeoffs:

- The plugin cannot stop an async predicate already in flight;
  it abandons its outcome and the predicate's own timers keep running.
  The logger sidecar's `settleRuns()` after `assert` already waits for the
  abandoned run,
  and the orchestration properties stay sequential through
  `concurrency: 1`.
- Reaching the budget is not a failure when `failOnInterrupt` is `false`,
  matching the old `markInterruptAsFailure: false`;
  setting `failOnInterrupt: true` restores the old failure-on-interrupt arm.
- fast-check ships a codemod for this migration,
  `npx @fast-check/codemod@latest v5/runnerPlugins <path>`
  ([`from-4.x-to-5.x.md` lines 188 to 192][migration-codemod]).

## What does not work

- Keeping the retired runner parameters and widening the sidecar's own
  `FuzzRunParams` type:
  the properties are silently dropped at runtime.
- Relying on the harness `it` timeout for a microtask-only property:
  Node timers starve behind the microtask loop,
  so a 33 s harness timeout never
  fires and the job hangs until its own limit.
- Raising the CI job's 90-minute limit or the property timeout:
  the campaign still runs unbounded and would spend the whole limit on every
  run.
- Lowering `numRuns` to a bounded number in campaign mode:
  it removes the deep campaign the check exists to run.

## Upstream filing decision

No upstream issue or comment was posted.

1. Is it really upstream's fault?
   No.
   The breaking change is documented in the 5.0.0 migration guide at
   [`from-4.x-to-5.x.md` lines 144 to 158][migration-mapping],
   with a codemod at lines 188 to 192.
2. Can upstream fix it?
   Upstream could warn on unknown runner parameters,
   but the documented behavior is a completed migration,
   not a defect.
   No upstream change is proposed.
3. Are they supporting this use case?
   Yes.
   `InterruptAfterTimeLimitPlugin.ts` documents the plugin example with
   `plugins: [fc.interruptAfterTimeLimit(1000)]`
   ([`InterruptAfterTimeLimitPlugin.ts:110` to `:115`][plugin-example]).
4. Would the repo welcome our contribution?
   Not assessed because no filing is made;
   no upstream contact is needed.
5. Will they likely fix it?
   No bug to fix;
   the migration guide already gives the supported form.
6. Have we prototyped a minimal fix compatible with their architecture?
   The consumer-side fix in both `src/fuzz-budget.ts` files is the documented
   plugin migration and is verified by the guard tests above.

A search of the fast-check issue tracker for `interruptAfterTimeLimit` on
2026-12-18 found no report of this ignored-parameter shape.

[migration-mapping]: https://github.com/dubzzz/fast-check/blob/59f9c0dcae637e09e132db3415e1060efa8a6a7d/website/docs/migration/from-4.x-to-5.x.md?plain=1#L144-L158
[migration-codemod]: https://github.com/dubzzz/fast-check/blob/59f9c0dcae637e09e132db3415e1060efa8a6a7d/website/docs/migration/from-4.x-to-5.x.md?plain=1#L188-L192
[parameters-numruns]: https://github.com/dubzzz/fast-check/blob/59f9c0dcae637e09e132db3415e1060efa8a6a7d/packages/fast-check/src/check/runner/configuration/Parameters.ts#L37
[parameters-plugins]: https://github.com/dubzzz/fast-check/blob/59f9c0dcae637e09e132db3415e1060efa8a6a7d/packages/fast-check/src/check/runner/configuration/Parameters.ts#L119
[plugin-delay]: https://github.com/dubzzz/fast-check/blob/59f9c0dcae637e09e132db3415e1060efa8a6a7d/packages/fast-check/src/check/plugin/InterruptAfterTimeLimitPlugin.ts#L24-L44
[plugin-expired]: https://github.com/dubzzz/fast-check/blob/59f9c0dcae637e09e132db3415e1060efa8a6a7d/packages/fast-check/src/check/plugin/InterruptAfterTimeLimitPlugin.ts#L61-L65
[plugin-options]: https://github.com/dubzzz/fast-check/blob/59f9c0dcae637e09e132db3415e1060efa8a6a7d/packages/fast-check/src/check/plugin/InterruptAfterTimeLimitPlugin.ts#L89-L98
[plugin-complete]: https://github.com/dubzzz/fast-check/blob/59f9c0dcae637e09e132db3415e1060efa8a6a7d/packages/fast-check/src/check/plugin/InterruptAfterTimeLimitPlugin.ts#L140-L168
[plugin-example]: https://github.com/dubzzz/fast-check/blob/59f9c0dcae637e09e132db3415e1060efa8a6a7d/packages/fast-check/src/check/plugin/InterruptAfterTimeLimitPlugin.ts#L110-L115
[runner-interrupt]: https://github.com/dubzzz/fast-check/blob/59f9c0dcae637e09e132db3415e1060efa8a6a7d/packages/fast-check/src/check/runner/RunnerIterator.ts#L49-L68
