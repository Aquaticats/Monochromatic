# Latency statistics reference fixtures

Reference corpus for the pure latency statistics,
aggregations and verdicts of the
Git wrapper benchmark at revision `4f99689a7756fec443314b6917628f6f9f565143`.

## Boundary

These fixtures freeze the pure exported behavior of the current TypeScript modules:

- `package/git-policy/cli/bin/native-perf-statistics.ts`:
  `median`,
  `percentile95`,
  `medianAbsoluteDeviation`,
  `summary`,
  `pairedRounds`,
  `pairedDeltas` and `pairedDeltaSummary`.
- `package/git-policy/cli/bin/native-perf-measure.ts`:
  `scenarioReport` and its report shape.
- `package/git-policy/cli/bin/native-perf-judge.ts`:
  bound constants,
  `commitDeltaBound` and `judge`.
- `package/git-policy/cli/bin/native-perf-lines.ts`:
  `reportLine` and `violationLine`.
- `package/git-policy/cli/bin/native-perf-verdict.ts`:
  `assertPerfVerdict` and both verdict errors.
- `package/git-policy/cli/bin/native-perf-record.ts`:
  `record` and `recorded` sequence behavior.

Every JSON file names its repository-relative source path and `capturedAtRevision`.
A case carries a stable `id`,
an `operation`,
its `input`,
and its `expected` result.
A returned value appears under `expected.value`.
A thrown error appears under `expected.error` with the error `name` and `message`.
JSON `null` represents `undefined` where a void function returned it.
Optional keys absent from inputs stay absent,
such as a failed sample without `status`
or a scenario measurement without `entry`.

No fixture field was normalized,
injected or rewritten.
Inputs are fixed numbers,
strings,
sample objects and reports;
outputs were computed by
the TypeScript source at the recorded revision under Node `v26.15.1`.
No clock,
random source,
temporary path,
host name or other machine metadata appears in the corpus.

## Frozen boundaries

- Empty sample sets reject with `SampleSetError` and the message
  `Sample index -1 is outside a set of 0 samples.`.
- Nearest-rank `percentile95` includes the maximum at ten samples and skips it at twenty,
  then takes the next rank at twenty-one samples.
- Paired rounds keep wrapped order and match by `sample`,
  so a failed round on either side
  does not shift later rounds;
  unmatched samples stay in raw arrays but leave paired values out.
- `commitDeltaBound` switches from the 5,000 ms floor to twice native time at a 2,500 ms native sample.
- Forwarded commands fail at an added p95 of 2,000 ms or more;
  commit rounds fail at their own
  `max(5000, 2 * native)` bound or more,
  including a round with native time 50 ms or 3,000 ms.
- A commit arm over the forwarded bound still passes when every round is under its commit bound.
- `judge` preserves report order and `pairedRounds` order,
  and omits round fields for forwarded violations.
- `violationLine` prints the round suffix for round zero and omits it when either optional field is absent.
- `assertPerfVerdict` reports failed samples before bound violations,
  uses singular and plural wording,
  and names the failing arm and round.
- `record` keeps failures and reports in scenario order and ignores a measurement without an entry.

## Limitations

The asynchronous sampling runner in `native-perf-measure.ts` is not frozen here because it starts
Git,
tracing,
timers and fixtures;
only `scenarioReport` is captured.
`native-perf-scenarios.ts`,
evidence parsing,
repository shape,
service startup,
scratch removal and the top-level benchmark program are outside this statistics corpus.
`native-perf-record.ts` keeps module-level state,
so its one sequence case needs a fresh process.
`reportLine` uses JavaScript `Number.prototype.toFixed(1)`;
the rounding cases record that
behavior,
including `1.25` to `1.3` and `1.05` to `1.1`.
A port whose formatter rounds those ties differently changes printed output and needs a decision.
`pairedDeltaSummary` on an empty set,
and `scenarioReport` with no paired round,
reject with `SampleSetError` because `median` is evaluated before the maximum reduction.
