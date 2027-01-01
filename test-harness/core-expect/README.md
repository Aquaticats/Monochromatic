# @monochromatic-dev/test-harness-core-expect

Runtime assertions and type assertions extracted from the test harness.
The runner in [module-test](../core/README.md) still re-exports the existing interface.

## Responsibilities

- Jest-style `expect` matchers,
  including negation,
  asynchronous matchers,
  asymmetric matchers,
  and Sinon-spy assertions.
- `createScopedExpect`,
  which supplies a fresh assertion tracker for the runner to validate.
- `expectTypeOf`,
  re-exported from `expect-type`.
- `measureTwoSizeRatio` and `expectLinearTimeGrowth`,
  the two-size timing measurement and its linear-growth bound,
  so a test separates linear from quadratic growth on an exposing shape instead of trusting a complexity comment
  (`RG2`).
  Two finite sizes estimate growth and prove nothing asymptotic;
  the caller owns the exposing shape,
  since an input whose early exit avoids the suspected path passes a quadratic function,
  so land the shape with a test that shows the path runs.
  Measurements read the calling thread's processor time (`process.threadCpuUsage()`) by default,
  so other processes sharing the machine cannot stretch one arm of the ratio.
  A runtime without that clock refuses with `TwoSizeRatioInputError`;
  pass `clock: 'wall'` to time the wall clock openly,
  and the returned measurement names its clock in `clock`.
  The thread CPU clock is accounted in steps of about a millisecond on this host,
  so pick a base size whose best round clears the clock's floor:
  1 ms for thread CPU time and 0.01 ms for wall time.
  Rounds alternate between the two sizes,
  each doubled round is paired with the base round just before it,
  and the ratio trims the fastest and slowest pair before averaging the rest.
  Measured on 2026-12-17 with Node 26.15.0 on this busy host,
  twenty measurements at nine rounds each gave:
  one-pass work at size 1,000,000 had a trimmed paired thread-CPU ratio of 1.80 to 2.31,
  and quadratic work at size 2,000 had 3.31 to 4.62,
  while the wall clock let the quadratic arm fall as low as 1.98 and pass the default 2.5 bound
  and let the one-pass arm rise above 3.
  At five rounds the trimmed paired ratio still separated them more narrowly,
  1.75 to 2.45 for one-pass and 3.03 to 4.96 for quadratic,
  so nine rounds is the default.
  A base below the clock floor cannot be read:
  linear work at size 50,000 read zero thread-CPU time in many rounds,
  so raise the size until the base clears the floor.
  The assertion measures at most two series:
  a busy computer can push one sound series above the bound,
  so a series above it is measured again,
  from the larger size it ended at.
  A pass needs more time for each item once the items no longer fit into fast memory,
  and a series with one size on either side of that point can land above the bound for work of one pass.
  From the larger size on that step is behind,
  and work for every pair of items lands above the bound in both.
  A first series within the bound passes at once,
  so a passing test takes no longer than before,
  and the test fails only when every measured series exceeds the bound.
  The failure names the ratio of every series,
  keeps every series' measurement in `measurements`,
  and keeps the last series in `measurement` for callers that read it.

- `measureTwoSizeRatioAsync` and `expectLinearTimeGrowthAsync`,
  the same measurement and bound for work that answers with a promise,
  such as reading a file and parsing what it holds.
  The clock is read again when the promise has settled,
  so run one measurement at a time:
  whatever else this thread does meanwhile is counted too.
  The assertion judges and retries the same way as the synchronous one,
  with the same series count and failure message.
  Work on other threads,
  such as the reading of a file itself,
  is not counted by the thread CPU clock.
- `expectWithinTimesOfControl`,
  which times a subject in turns with a control and fails when the subject's fastest turn
  takes more than the caller's multiple of the control's fastest turn.
  A bound in milliseconds follows the computer and its load;
  a control timed between the subject's own turns follows them too.
  Which side goes first alternates,
  one turn of each is discarded first,
  and a comparison over its bound goes on to `roundsAtMost` turns before it fails.
  The caller takes each side's time itself and cites,
  beside the bound,
  the ratios it measured on unchanged code and the date.
  A side whose turn is a process start of a few milliseconds needs many turns:
  what a busy computer adds to a start is the same size as the start.

- `expectDiskWorkWithin`,
  which fails when a run did more to a file than its job needs or started a program the job does not need.
  A fast drive hides disk work,
  so the work is counted and never timed.
  The counts come from elsewhere
  (`countDiskWork` of `@monochromatic-dev/test-harness-core`);
  the caller says the most each path may see,
  from the input it gave the program or from the count of a control run,
  and names at least one path the job cannot be done without opening,
  so a count that saw nothing fails.

Chai and Sinon remain implementation dependencies.
Importing this package does not execute a test or install the runner's rejection observer.

## Use

```ts
// consumer.ts
import { expect, expectTypeOf, } from '@monochromatic-dev/test-harness-core-expect/ts';

expect([1, 1,],).toAllBe();
expectTypeOf<string>().toEqualTypeOf<string>();
```

```ts
// linear-growth-proof.ts
import { expectLinearTimeGrowth, } from '@monochromatic-dev/test-harness-core-expect/ts';

expectLinearTimeGrowth({
  grow: (n,) => `z${'  a b'.repeat(n,)}`,
  run: (row,) => parseBinList(row,),
},);
```

Workspace consumers use `/ts`.
The root package entry resolves to the built neutral artifact.
For matcher semantics,
see the [harness assertion reference](../core/README.md#expectactual).

## Verification

```bash
# From the repository root.
pants --no-pantsd export-codegen //package/test-harness/core-expect:buildAndTest
pants --no-pantsd export-codegen //package/test-harness/core-expect:lint
```

Unit tests exercise this package's built artifact.
Runner integration retains assertion-count verdict checks in `module-test`.
