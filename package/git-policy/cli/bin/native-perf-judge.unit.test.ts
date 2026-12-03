import { readFile } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  COMMIT_DELTA_BOUND_MILLISECONDS,
  FORWARDED_BOUND_MILLISECONDS,
  judge,
} from './native-perf-judge.ts';
import {
  reportLine,
  violationLine,
} from './native-perf-lines.ts';
import {
  scenarioReport,
  type ScenarioKind,
  type ScenarioReport,
} from './native-perf-measure.ts';
import {
  pairedDeltas,
  pairedDeltaSummary,
} from './native-perf-statistics.ts';

/**
 The scenarios of the recorded baseline that are commits, by the names `native-perf.ts` gives its commit arms.
 */
const COMMIT_SCENARIO_PREFIX = 'commit';

/**
 A scenario of a recorded run, as `perf/native-latency-*.json` stores it: its name and the raw samples of both sides.
 */
type RecordedScenario = {
  readonly scenario: string;
  readonly rawDirect: readonly number[];
  readonly rawWrapped: readonly number[];
};

/**
 Scenarios of the recorded baseline, which `native:perf` wrote with 30 samples per side and no failed sample.
 */
const recorded = (JSON.parse(await readFile(
  new URL(
    '../perf/native-latency-2026-10-20.json',
    import.meta.url,
  ),
  'utf8',
)) as { readonly report: readonly RecordedScenario[]; }).report;

/**
 Report of a recorded scenario after `edit` changed its wrapped samples, judged as the kind `native:perf` gives it.

 @param scenario - recorded scenario

 @param edit - change to one wrapped sample, given the direct sample of the same round

 @returns the scenario report built from the edited samples
 */
function rebuilt({
  scenario,
  edit,
}: {
  readonly scenario: RecordedScenario;
  readonly edit: (request: {
    readonly wrapped: number;
    readonly direct: number;
    readonly sample: number;
  }) => number;
}): ScenarioReport {
  /**
   Requirement the scenario is held to.
   */
  const kind: ScenarioKind = scenario.scenario.startsWith(COMMIT_SCENARIO_PREFIX) ? 'commit' : 'forwarded';
  /**
   The rebuilt report, absent only when the recorded samples are empty.
   */
  const entry = scenarioReport({
    scenario: scenario.scenario,
    kind,
    direct: scenario.rawDirect.map(function round(
      elapsed,
      sample,
    ) {
      return {
        sample,
        elapsed,
      };
    }),
    wrapped: scenario.rawWrapped.map(function round(
      elapsed,
      sample,
    ) {
      return {
        sample,
        elapsed: edit({
          wrapped: elapsed,
          direct: scenario.rawDirect[sample] ?? 0,
          sample,
        }),
      };
    }),
  });
  if (entry === undefined)
    throw new Error(`recorded scenario ${scenario.scenario} has no samples`);
  return entry;
}

/**
 The recorded baseline as the judge reads it, with no edit.
 */
function asRecorded(): readonly ScenarioReport[] {
  return recorded.map(function unedited(scenario) {
    return rebuilt({
      scenario,
      edit: ({ wrapped, }) => wrapped,
    });
  });
}

/**
 The scenario name the made-up commit arms are reported under.
 */
const commitArmPlaceholder = 'commit-service';

/**
 A commit arm of made-up samples: what real Git took in each round, and what the wrapper added in it.
 Why:
  The commit requirement's bound depends on the native time of the round it judges,
  so a control needs to state both sides rather than edit a recorded arm whose direct times vary.

 @param native - what real Git took in each round, in milliseconds

 @param added - what the wrapper added in each round, in milliseconds

 @returns the scenario report the judge reads
 */
function commitArmOf({
  native,
  added,
}: {
  readonly native: readonly number[];
  readonly added: readonly number[];
}): ScenarioReport {
  return scenarioReport({
    scenario: commitArmPlaceholder,
    kind: 'commit',
    direct: native.map(function round(
      elapsed,
      sample,
    ) {
      return {
        sample,
        elapsed,
      };
    }),
    wrapped: native.map(function round(
      elapsed,
      sample,
    ) {
      return {
        sample,
        elapsed: elapsed + (added[sample] ?? 0),
      };
    }),
  });
}

/**
 First recorded commit arm, whose samples the controls edit.
 */
const commitArm = recorded.find(function isCommit(scenario) {
  return scenario.scenario.startsWith(COMMIT_SCENARIO_PREFIX);
});
/**
 First recorded forwarded command.
 */
const forwardedArm = recorded.find(function isForwarded(scenario) {
  return !scenario.scenario.startsWith(COMMIT_SCENARIO_PREFIX);
});
if ((commitArm === undefined) || (forwardedArm === undefined))
  throw new Error('the recorded baseline needs a commit arm and a forwarded command');

await describe({
  name: judge.name,
  children: [
    it({
      name: 'the recorded baseline breaks neither requirement',
      fn: async () => {
        /**
         Every scenario of the baseline, rebuilt from its raw samples.
         */
        const unedited = asRecorded();
        expect(judge(unedited)).toEqual([]);
      },
    }),
    it({
      name: 'every round of a commit arm whose paired delta equals the bound is named',
      fn: async () => {
        /**
         The baseline with each wrapped commit sample set to its direct twin plus the bound.
         */
        const violations = judge([
          rebuilt({
            scenario: commitArm,
            edit: ({ direct, }) => direct + COMMIT_DELTA_BOUND_MILLISECONDS,
          }),
        ]);
        // The requirement holds for each commit, so a round over the bound is named once for each round over it.
        expect(violations.length).toBe(commitArm.rawDirect.length);
        /**
         The scenarios the requirements belong to, which is the one arm in each.
         */
        const scenarios = violations.map(function named(violation) {
          return violation.scenario;
        });
        expect(new Set(scenarios)).toEqual(new Set([commitArm.scenario]));
        expect(violations.map((violation) => violation.round))
          .toEqual(violations.map((_, position) => position));
        // Each round's own bound is the larger of the floor and twice what real Git took in that round.
        expect(violations.map((violation) => violation.limit))
          .toEqual(commitArm.rawDirect.map((native) => Math.max(COMMIT_DELTA_BOUND_MILLISECONDS, native + native)));
      },
    }),
    it({
      name: 'a commit arm whose every paired delta is one millisecond under the bound is not named',
      fn: async () => {
        expect(judge([
          rebuilt({
            scenario: commitArm,
            edit: ({ direct, }) => (direct + COMMIT_DELTA_BOUND_MILLISECONDS) - 1,
          }),
        ])).toEqual([]);
      },
    }),
    it({
      name: 'a commit real Git took three seconds for may gain five and a half seconds, which the flat five-second bound refuses',
      fn: async () => {
        /**
         What real Git took in every round: long enough that twice it beats the five-second floor.
         */
        const nativeMilliseconds = 3_000;
        /**
         What the wrapper adds in every round: over the five-second floor and under twice the native time.
         */
        const addedMilliseconds = 5_500;
        expect(nativeMilliseconds + nativeMilliseconds).toBeGreaterThan(COMMIT_DELTA_BOUND_MILLISECONDS);
        expect(addedMilliseconds).toBeGreaterThan(COMMIT_DELTA_BOUND_MILLISECONDS);
        expect(addedMilliseconds).toBeLessThan(nativeMilliseconds + nativeMilliseconds);
        expect(judge([
          commitArmOf({
            native: [nativeMilliseconds],
            added: [addedMilliseconds],
          }),
        ])).toEqual([]);
      },
    }),
    it({
      name: 'a commit real Git took three seconds for and the wrapper added six seconds to is named',
      fn: async () => {
        /**
         What real Git took in every round.
         */
        const nativeMilliseconds = 3_000;
        /**
         One millisecond past twice that, where the rule ends.
         */
        const addedMilliseconds = (nativeMilliseconds + nativeMilliseconds) + 1;
        /**
         The requirement the arm broke, which the rule reads with the round's own native time.
         */
        const violations = judge([
          commitArmOf({
            native: [nativeMilliseconds],
            added: [addedMilliseconds],
          }),
        ]);
        expect(violations.map((violation) => violation.scenario)).toEqual([commitArmPlaceholder]);
        expect(violations.map((violation) => violation.value)).toEqual([addedMilliseconds]);
        expect(violations.map((violation) => violation.limit))
          .toEqual([nativeMilliseconds + nativeMilliseconds]);
        expect(violations.map((violation) => violation.nativeMilliseconds)).toEqual([nativeMilliseconds]);
      },
    }),
    it({
      name: 'a commit real Git made in fifty milliseconds and the wrapper added five seconds to is named by the floor',
      fn: async () => {
        /**
         What real Git took in every round, far under the time twice which would beat the floor.
         */
        const nativeMilliseconds = 50;
        /**
         The floor itself, which the rule reaches and does not pass.
         */
        const addedMilliseconds = COMMIT_DELTA_BOUND_MILLISECONDS;
        /**
         The requirement the arm broke, whose bound is the floor rather than twice the native time.
         */
        const violations = judge([
          commitArmOf({
            native: [nativeMilliseconds],
            added: [addedMilliseconds],
          }),
        ]);
        expect(violations.map((violation) => violation.limit)).toEqual([COMMIT_DELTA_BOUND_MILLISECONDS]);
        expect(violations.map((violation) => violation.round)).toEqual([0]);
      },
    }),
    it({
      name: 'the printed line of a broken commit requirement names the round and what real Git took in it',
      fn: async () => {
        /**
         What real Git took in every round.
         */
        const nativeMilliseconds = 3_000;
        /**
         The added time past twice that.
         */
        const addedMilliseconds = (nativeMilliseconds + nativeMilliseconds) + 1;
        /**
         The one line of the requirement the arm broke.
         */
        const lines = judge([
          commitArmOf({
            native: [nativeMilliseconds],
            added: [addedMilliseconds],
          }),
        ]).map(function line(violation) {
          return violationLine(violation);
        });
        expect(lines.length).toBe(1);
        expect(lines[0]).toContain('round 0');
        expect(lines[0]).toContain(nativeMilliseconds.toFixed(1));
      },
    }),
    it({
      name: 'a short second round that broke its own floor is named beside a long first round that did not',
      fn: async () => {
        /**
         What real Git took in the two rounds: the first long enough to win the wrapper a minute, the second short.
         */
        const native: readonly number[] = [30_000, 50];
        /**
         What the wrapper added: 20 seconds over the long round, five seconds over the short one.
         */
        const added: readonly number[] = [20_000, COMMIT_DELTA_BOUND_MILLISECONDS];
        /**
         The one requirement the second round broke.
         */
        const violations = judge([
          commitArmOf({
            native,
            added,
          }),
        ]);
        expect(violations.map((violation) => violation.round)).toEqual([1]);
        expect(violations.map((violation) => violation.limit)).toEqual([COMMIT_DELTA_BOUND_MILLISECONDS]);
      },
    }),
    it({
      name: 'one commit round whose paired delta equals the bound is named although the p95 stays under it',
      fn: async () => {
        /**
         Round that is lifted; every other round stays as recorded.
         */
        const liftedRound = 0;
        /**
         Wrapped commit samples where only one round is lifted to the bound.
         */
        const single = rebuilt({
          scenario: commitArm,
          edit: ({
            wrapped,
            direct,
            sample,
          }) => (sample === liftedRound
            ? direct + COMMIT_DELTA_BOUND_MILLISECONDS
            : wrapped),
        });
        expect(single.pairedDelta.p95).toBeLessThan(COMMIT_DELTA_BOUND_MILLISECONDS);
        expect(single.pairedDelta.maximum).toBe(COMMIT_DELTA_BOUND_MILLISECONDS);
        expect(judge([single]).map((violation) => violation.scenario)).toEqual([commitArm.scenario]);
      },
    }),
    it({
      name: 'one commit round one millisecond under the bound is not named',
      fn: async () => {
        /**
         Wrapped commit samples where only the first round is lifted to just under the bound.
         */
        const almost = rebuilt({
          scenario: commitArm,
          edit: ({
            wrapped,
            direct,
            sample,
          }) => (sample === 0
            ? (direct + COMMIT_DELTA_BOUND_MILLISECONDS) - 1
            : wrapped),
        });
        expect(judge([almost])).toEqual([]);
      },
    }),
    it({
      name: 'a forwarded command whose added p95 reaches the forwarded bound is named, and not by the commit bound',
      fn: async () => {
        /**
         The forwarded command with each wrapped sample lifted by the forwarded bound.
         */
        const violations = judge([
          rebuilt({
            scenario: forwardedArm,
            edit: ({ wrapped, }) => wrapped + FORWARDED_BOUND_MILLISECONDS,
          }),
        ]);
        expect(violations.map((violation) => violation.scenario)).toEqual([forwardedArm.scenario]);
        expect(violations.map((violation) => violation.limit)).toEqual([FORWARDED_BOUND_MILLISECONDS]);
      },
    }),
    it({
      name: 'a commit that is slower than a forwarded command may be is judged by the commit bound alone',
      fn: async () => {
        /**
         A commit arm lifted by the forwarded bound, which would fail a forwarded command but not a commit.
         */
        const lifted = rebuilt({
          scenario: commitArm,
          edit: ({ wrapped, }) => wrapped + FORWARDED_BOUND_MILLISECONDS,
        });
        expect(lifted.addedP95Milliseconds).toBeGreaterThanOrEqual(FORWARDED_BOUND_MILLISECONDS);
        expect(judge([lifted])).toEqual([]);
      },
    }),
    it({
      name: 'the printed lines carry the paired figures of a commit and every round whose added time broke its bound, and not for a forwarded command',
      fn: async () => {
        /**
         A commit arm whose every paired delta equals the bound.
         */
        const broken = rebuilt({
          scenario: commitArm,
          edit: ({ direct, }) => direct + COMMIT_DELTA_BOUND_MILLISECONDS,
        });
        /**
         The printed lines of the requirement the broken arm failed.
         */
        const lines = judge([broken]).map(function line(violation) {
          return violationLine(violation);
        });
        expect(reportLine(broken)).toContain('max');
        // The requirement holds for each commit, so every round whose added time reaches its bound is named.
        expect(lines.length).toBe(broken.pairedRounds.length);
        expect(lines.join('\n')).toContain(COMMIT_DELTA_BOUND_MILLISECONDS.toFixed(1));
        expect(lines[0]).toContain('round ');
        /**
         The printed figures of a forwarded command.
         */
        const forwardedLine = reportLine(rebuilt({
          scenario: forwardedArm,
          edit: ({ wrapped, }) => wrapped,
        }));
        expect(forwardedLine).not.toContain('paired delta');
      },
    }),
  ],
});

await describe({
  name: pairedDeltas.name,
  children: [
    it({
      name: 'a round that failed on one side leaves the later rounds paired with their own twins',
      fn: async () => {
        /**
         Milliseconds the wrapped side adds in every round.
         */
        const added = 7;
        /**
         Direct samples where round 1 failed.
         */
        const direct = [0, 2, 3].map(function round(sample) {
          return {
            sample,
            elapsed: 10 * (sample + 1),
          };
        });
        /**
         Wrapped samples where round 2 failed.
         */
        const wrapped = [0, 1, 3].map(function round(sample) {
          return {
            sample,
            elapsed: (10 * (sample + 1)) + added,
          };
        });
        expect(pairedDeltas({
          direct,
          wrapped,
        })).toEqual([added, added]);
      },
    }),
    it({
      name: 'the summary reports the median, p95 and maximum of the deltas',
      fn: async () => {
        /**
         Deltas in ascending order, so the maximum is the last.
         */
        const deltas = [1, 2, 3, 4, 100];
        expect(pairedDeltaSummary(deltas)).toEqual({
          median: 3,
          p95: 100,
          maximum: 100,
        });
      },
    }),
  ],
});
