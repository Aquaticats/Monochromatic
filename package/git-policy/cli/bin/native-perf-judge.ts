/**
 What:
  The two latency requirements `native-perf.ts` enforces, and the verdict on a finished report.
 Why:
  `SPEC.md` ("Forbidden strings") requires that the added latency of a forwarded command stays strictly under two
  seconds, and the owner's measure for commits (2026-11-12) is that a commit through the wrapper may add at most the
  larger of five seconds and twice the time real Git takes for the same commit. Keeping the judging pure lets a unit
  test feed it a recorded or edited sample set, which the benchmark itself cannot do without making the wrapper slower.

 In TS you'd write (pseudocode):
 ```ts
 const violations = judge(report).filter((violation) => violation.value >= violation.limit);
 ```
 */
import type { ScenarioReport } from './native-perf-measure.ts';

/**
 The strict upper bound for wrapper-added latency of a forwarded command, in milliseconds.
 */
export const FORWARDED_BOUND_MILLISECONDS = 2_000;

/**
 The floor of a commit's allowed added latency, in milliseconds: the owner's measure of 2026-11-01
 ("commits vs native git should not take 5s longer"), kept as the floor by the measure of 2026-11-12.
 */
export const COMMIT_DELTA_BOUND_MILLISECONDS = 5_000;

/**
 How many times real Git's own time for a commit may be added to it, which is the second arm of the owner's measure of
 2026-11-12 ("Change the 5s rule to max(5s, double what native git takes)").
 */
export const COMMIT_DELTA_NATIVE_FACTOR = 2;

/**
 What the owner's measure allows one commit's wrapper to add over real Git's time for it, in milliseconds: the larger of
 the five-second floor and {@link COMMIT_DELTA_NATIVE_FACTOR} times that commit's own native time.

 @param nativeMilliseconds - what real Git took for the same commit in the same round

 @returns the allowed added milliseconds for that round

 @example
 ```ts
 commitDeltaBound(3_000);
 // => 6_000: twice the native time beats the five-second floor
 ```
 */
export function commitDeltaBound(nativeMilliseconds: number): number {
  return Math.max(
    COMMIT_DELTA_BOUND_MILLISECONDS,
    COMMIT_DELTA_NATIVE_FACTOR * nativeMilliseconds,
  );
}

/**
 One requirement a scenario failed: which scenario, which statistic reached its bound, and by how much. A commit's bound
 is its own round's, so the violation also names the round and what real Git took in it.
 */
export type BoundViolation = {
  readonly scenario: string;
  readonly statistic: string;
  readonly value: number;
  readonly limit: number;
  /**
   Round of a paired commit sample the violation belongs to; absent for a forwarded command, which has no rounds.
   */
  readonly round?: number;
  /**
   What real Git took in that round, in milliseconds; absent for a forwarded command.
   */
  readonly nativeMilliseconds?: number;
};

/**
 What a forwarded command is judged by: the difference of the p95 of its wrapped and direct samples, which is the bound
 the forwarded requirement has always used.
 */
const FORWARDED_STATISTIC = 'added p95';

/**
 What a commit is judged by: the added milliseconds of one paired round against that round's own bound.
 */
const COMMIT_STATISTIC = 'paired commit delta';

/**
 Requirements that a finished report breaks.

 A forwarded command is judged by the difference of the p95 of its wrapped and direct samples, which is what the
 forwarded bound has always used.

 A commit is judged round by round, because the owner's measure compares every commit with its native twin and lets the
 wrapper add the larger of five seconds and twice that twin's time: the slowest round decides, not the 95th percentile,
 and a round real Git took 30 seconds for may gain a minute while one it made in 50 ms may gain five seconds.

 @param report - every scenario that had a successful sample on both sides

 @returns the scenarios whose judged statistic reached its bound, in report order and, for a commit, in round order;
 empty when every requirement holds

 @example
 ```ts
 judge(report).map((violation) => violation.scenario);
 ```
 */
export function judge(report: readonly ScenarioReport[]): readonly BoundViolation[] {
  /**
   The requirements that were broken, as they are found.
   */
  const violations: BoundViolation[] = [];
  for (const entry of report) {
    if (entry.kind !== 'commit') {
      if (entry.addedP95Milliseconds >= FORWARDED_BOUND_MILLISECONDS) {
        violations.push({
          scenario: entry.scenario,
          statistic: FORWARDED_STATISTIC,
          value: entry.addedP95Milliseconds,
          limit: FORWARDED_BOUND_MILLISECONDS,
        });
      }
      continue;
    }
    for (const round of entry.pairedRounds) {
      /**
       The added milliseconds of this round, which is what the commit requirement bounds.
       */
      const added = round.wrapped - round.direct;
      /**
       What this round's own native time allows the wrapper to add.
       */
      const limit = commitDeltaBound(round.direct);
      if (added >= limit) {
        violations.push({
          scenario: entry.scenario,
          statistic: COMMIT_STATISTIC,
          value: added,
          limit,
          round: round.round,
          nativeMilliseconds: round.direct,
        });
      }
    }
  }
  return violations;
}
