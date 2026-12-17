/**
 The scenario types, timeouts and verdict of the scenario runner.
 */

import type { CommitShapeTrace, } from './commit-shape-trace-fixture.ts';
import type {
  RunObservation,
  Violation,
} from './invariant-model-fixture.ts';
import type { RepositoryOptions, } from './repository-fixture.ts';
import type { SeededRandom, } from './seeded-random-fixture.ts';
import type { ScenarioActors, } from './worker-fixture.ts';
import type { ReplayPlumbingDependency, } from './git-version-fixture.ts';

//region Types

/**
 Scenario family:
 single-commit baselines prove the harness,
 concurrency scenarios exercise the accepted design.
 */
export type ScenarioGroup = 'baseline' | 'concurrency';

/**
 Handles a scenario workload receives.
 */
export type ScenarioContext = ScenarioActors & Readonly<{
  /**
   Scenario-local seeded source.
   */
  random: SeededRandom;
  /**
   Committed commit-shape trace.
   */
  trace: CommitShapeTrace;
  /**
   Git version under test.
   */
  gitVersion: string;
}>;

/**
 Scenario-specific expectations of the accepted design.
 */
export type Expectations = RunObservation['expectations'];

/**
 One catalog entry.
 */
export type ScenarioDefinition = Readonly<{
  /**
   Unique name,
   usable as a filter.
   */
  name: string;
  /**
   Family.
   */
  group: ScenarioGroup;
  /**
   One-line description for the report.
   */
  summary: string;
  /**
   Oldest Git version the scenario needs,
   when newer than the suite minimum.
   */
  minimumGit?: string;
  /**
   How the scenario depends on replay plumbing,
   `git merge-tree --merge-base` from Git {@link REPLAY_PLUMBING_GIT} on:
   `required`,
   the default,
   skips it on an older Git,
   where a commit that loses a landing race fails fast instead of replaying;
   `unused` runs it on every Git,
   because no commit in it can lose a landing race;
   `absent` runs it only on an older Git,
   to prove that degradation.
   */
  replayPlumbing?: ReplayPlumbingDependency;
  /**
   Invariants a positive-control scenario must violate, exactly;
   the scenario passes only when the checker reports this set.
   */
  expectedViolations?: readonly string[];
  /**
   Repository setup derived from the scenario's seeded source.
   */
  repository: (random: SeededRandom,) => RepositoryOptions;
  /**
   Workload;
   resolves with scenario-specific expectations.
   */
  run: (context: ScenarioContext,) => Promise<Expectations>;
}>;

/**
 Result of one scenario on one Git version.
 */
export type ScenarioResult = Readonly<{
  /**
   Scenario name.
   */
  name: string;
  /**
   Family.
   */
  group: ScenarioGroup;
  /**
   Git version.
   */
  gitVersion: string;
  /**
   Outcome:
   invariants held,
   invariants violated,
   not applicable to this Git,
   or the harness itself failed.
   */
  status: 'error' | 'fail' | 'pass' | 'skip';
  /**
   Violated invariants.
   */
  violations: readonly Violation[];
  /**
   Wall-clock duration.
   */
  durationMs: number;
  /**
   Skip reason or harness error.
   */
  detail?: string;
  /**
   Workload digest from {@link workloadDigest};
   absent for skipped scenarios.
   */
  workload?: string;
  /**
   Attempt outcomes for the report.
   */
  attempts: readonly Readonly<{
    label: string;
    exitCode: number;
    killed: boolean;
    note?: string;
  }>[];
}>;

//endregion Types

//region Runner

/**
 Longest note the report prints for an attempt that failed.
 */
export const NOTE_LENGTH = 400;

/**
 Upper bound for one scenario's workload, in milliseconds.
 */
export const SCENARIO_TIMEOUT_MS = 180_000;

/**
 Decides a scenario's verdict.
 Ordinary scenarios pass with no violations;
 positive controls pass when the violated invariant names equal `expectedViolations`.

 @param definition - catalog entry

 @param violations - checker output

 @returns verdict, reported violations, and detail

 @example
 ```ts
 judge({ definition, violations: [] }).passed; // => true for ordinary scenarios
 ```
 */
export function judge({
  definition,
  violations,
}: Readonly<{
  definition: Pick<ScenarioDefinition, 'expectedViolations'>;
  violations: readonly Violation[];
}>,): Readonly<{
  passed: boolean;
  violations: readonly Violation[];
  detail?: string
}> {
  if (definition.expectedViolations === undefined)
    return {
      passed: violations.length === 0,
      violations,
    };
  /**
   Distinct violated invariant names.
   */
  const found = [...new Set(violations.map(function invariantName(violation,) {
    return violation.invariant;
  },),),].toSorted();
  /**
   Required names, sorted for comparison.
   */
  const expected = definition.expectedViolations
    .toSorted();
  /**
   Whether the checker detected exactly the planted violations.
   */
  const passed = JSON.stringify(found,) === JSON.stringify(expected,);
  return passed
    ? {
      passed,
      violations: [],
      detail: `detected planted violations: ${found.join(', ',)}`,
    }
    : {
      passed,
      violations: [
        {
          invariant: 'positive-control',
          subject: 'checker',
          detail: `expected ${expected.join(', ',)}; found ${found.join(', ',)}`,
        },
        ...violations,
      ],
    };
}
