# Complete measurement control fixtures

Reference inputs and intermediate results for the latency judge and scratch controls
of the Git wrapper benchmark at revision
`950d8f712f51c6169a13efc4af46a913f14fc39c`.

## Boundary

These fixtures extend the latency statistics corpus with the remaining controls of
`package/git-policy/cli/bin/native-perf-judge.unit.test.ts` and
`package/git-policy/cli/bin/native-perf-scratch.unit.test.ts`:

- `native-latency-2026-10-20.json` is a byte-identical copy of
  `package/git-policy/cli/perf/native-latency-2026-10-20.json`.
  It is the recorded baseline read by the judge replay.
- `baseline-replay.json` stores the scenario reports that
  `scenarioReport` builds from the recorded baseline and the empty judge verdict.
- `derived-judge-cases.json` stores the `scenarioReport`,
  `judge`,
  `reportLine` and `violationLine` results the current TypeScript gives for:
  one baseline commit round lifted to its bound,
  every baseline commit round lifted to its bound,
  the same cases one millisecond under the bound,
  the three-second commit with six seconds and one millisecond added,
  and the short second round that breaks its flat floor.
- `derived-statistics-cases.json` stores the paired-delta case where round one
  failed on the direct side and round two on the wrapped side,
  plus the five
  delta summary from the same TypeScript test file.

Every expected value comes from the pinned TypeScript modules at the recorded
revision under Node `v26.15.1` with `HOME` and `XDG_RUNTIME_DIR` in disposable
directories and a closed inert `PATH`.
No clock,
random source,
path or host name appears in a fixture.
No expected field was normalized.
The baseline file itself is unmodified.
