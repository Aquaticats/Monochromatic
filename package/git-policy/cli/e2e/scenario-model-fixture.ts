/**
 Scenario contract and runner:
 fresh repositories per scenario,
 the scenario's workload,
 observation,
 and the invariant check.

 @module
 */

import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as sleep, } from 'node:timers/promises';

import { caughtValueStack, } from '@monochromatic-dev/caught-value-core/ts';

import type { CommitShapeTrace, } from './commit-shape-trace-fixture.ts';

import { checkInvariants, } from './invariant-fixture.ts';
import {
  createLedger,
  workloadDigest,
} from './ledger-fixture.ts';
import { observeRun, } from './observation-fixture.ts';
import { startScenarioService, } from './service-fixture.ts';
import { killActiveGroups, } from './process-fixture.ts';
import { createScenarioRepository, } from './repository-fixture.ts';
import {
  createSeededRandom,
  deriveSeed,
} from './seeded-random-fixture.ts';

import {
  compareVersions,
  REPLAY_PLUMBING_FITS,
  replayPlumbingSkip,
} from './git-version-fixture.ts';
import {
  type Expectations,
  type ScenarioDefinition,
  type ScenarioResult,
  NOTE_LENGTH,
  SCENARIO_TIMEOUT_MS,
  judge,
} from './scenario-model-fixture-the-scenario-types.ts';

export {
  type ScenarioGroup,
  type ScenarioContext,
  type Expectations,
  type ScenarioDefinition,
  type ScenarioResult,
  SCENARIO_TIMEOUT_MS,
  judge,
} from './scenario-model-fixture-the-scenario-types.ts';

export {
  compareVersions,
  REPLAY_PLUMBING_GIT,
} from './git-version-fixture.ts';

export {
  allSucceeded,
  isAlreadyCommitted,
  isReportedConflict,
  landedOrConflicted,
} from './scenario-expectation-fixture.ts';

/**
 Runs one scenario on one Git version.

 @param definition - catalog entry

 @param gitVersion - release of the installed Git

 @param seed - run seed

 @param workRoot - container work directory

 @param trace - commit-shape trace

 @returns scenario result

 @example
 ```ts
 await runScenario({ definition, gitVersion: '2.56.0', seed: 42, workRoot: '/work', trace });
 ```
 */
export async function runScenario({
  definition,
  gitVersion,
  seed,
  workRoot,
  trace,
}: Readonly<{
  definition: ScenarioDefinition;
  gitVersion: string;
  seed: number;
  workRoot: string;
  trace: CommitShapeTrace;
}>,): Promise<ScenarioResult> {
  /**
   Start time.
   */
  const startedAt = performance.now();
  /**
   Result fields shared by every outcome.
   */
  const base = {
    name: definition.name,
    group: definition.group,
    gitVersion,
  };
  if ((definition.minimumGit !== undefined) && (compareVersions({
    left: gitVersion,
    right: definition.minimumGit,
  },) < 0))
    return {
      ...base,
      status: 'skip',
      violations: [],
      durationMs: 0,
      detail: `requires Git ${definition.minimumGit}`,
      attempts: [],
    };
  /**
   Why this Git's replay plumbing does not fit the scenario, if it does not.
   */
  const replaySkip = replayPlumbingSkip({
    replayPlumbing: definition.replayPlumbing ?? 'required',
    gitVersion,
  },);
  if (replaySkip !== REPLAY_PLUMBING_FITS)
    return {
      ...base,
      status: 'skip',
      violations: [],
      durationMs: 0,
      detail: replaySkip,
      attempts: [],
    };
  /**
   Scenario-local seeded source, independent of filters.
   */
  const random = createSeededRandom(deriveSeed({
    seed,
    label: `${definition.name}@${gitVersion}`,
  },),);
  /**
   Scenario root.
   */
  const root = join(
    workRoot,
    gitVersion,
    definition.name,
  );
  await mkdir(
    root,
    { recursive: true, },
  );
  /**
   Ledger shared by workload and observation.
   */
  const ledger = createLedger();
  try {
    /**
     Repository options.
     */
    const options = definition.repository(random.fork('repository',),);
    /**
     The scenario's own commit service, stopped when the scenario ends.
     */
    await using service = await startScenarioService({ root, },);
    /**
     Fresh repositories.
     */
    const repository = await createScenarioRepository({
      root,
      options,
      service,
    },);
    /**
     Cancels the timeout once the workload settles.
     */
    const controller = new AbortController();
    /**
     Workload settlement captured as a value, so a late rejection after a timeout is never unhandled.
     */
    const workload = (async function settleWorkload(): Promise<Readonly<{ expectations: Expectations; }> | Readonly<{ error: unknown; }>> {
      try {
        return { expectations: await definition.run({
          repository,
          ledger,
          random: random.fork('workload',),
          trace,
          gitVersion,
        },), };
      }
      catch (error: unknown) {
        return { error, };
      }
    })();
    /**
     Timeout that resolves only when the workload overruns.
     */
    const timeout = (async function scenarioTimeout(): Promise<'timeout' | 'cancelled'> {
      try {
        await sleep(
          SCENARIO_TIMEOUT_MS,
          undefined,
          { signal: controller.signal, },
        );
        return 'timeout';
      }
      catch (error: unknown) {
        if (Error.isError(error,) && (error.name === 'AbortError'))
          return 'cancelled';
        throw error;
      }
    })();
    /**
     First settlement.
     */
    const first = await Promise.race([
      workload,
      timeout,
    ],);
    controller.abort();
    if ((typeof first) === 'string') {
      killActiveGroups();
      throw new Error(`scenario exceeded ${String(SCENARIO_TIMEOUT_MS,)} ms; killed its process groups`,);
    }
    if (((typeof first) === 'object') && ('error' in first))
      throw first.error;
    /**
     Scenario-specific expectations.
     */
    const { expectations, } = first;
    // A scenario that killed the service leaves it for the observation, which waits for the after-commit work.
    await service.ensureRunning();
    /**
     Repository and ledger facts.
     */
    const observation = await observeRun({
      repository,
      ledger,
      checks: {
        editorTrailer: options.editorTrailer === true,
        afterCommitRecords: options.afterCommitRecords === true,
        signature: options.signing,
      },
      expectations,
    },);
    /**
     Violated invariants.
     */
    const violations = checkInvariants(observation,);
    /**
     Pass decision, inverted for positive controls.
     */
    const verdict = judge({
      definition,
      violations,
    },);
    return {
      ...base,
      status: verdict.passed ? 'pass' : 'fail',
      violations: verdict.violations,
      ...(verdict.detail === undefined ? {} : { detail: verdict.detail, }),
      durationMs: Math.round(performance.now() - startedAt,),
      workload: workloadDigest(ledger.snapshot()
        .attempts,),
      attempts: observation.attempts
        .map(function summarize(attempt,) {
          /**
           Keep the first diagnostic even when Git adds a generic last line.
           Bound the single-line report with the same limit as other failed attempts.
           */
          const failure = (attempt.exitCode === 0) || attempt.killed ? undefined : ledger.snapshot()
            .attempts
            .find(function sameLabel(recorded,) {
              return recorded.label === attempt.label;
            },)
            ?.outcome
            .stderr
            .trim()
            .replaceAll(
            '\n',
            ' | ',
            );
          return {
            label: attempt.label,
            exitCode: attempt.exitCode,
            killed: attempt.killed,
            ...(failure === undefined
              ? {}
              : {
                note: failure.slice(
                  0,
                  NOTE_LENGTH,
                ),
              }),
          };
        },),
    };
  }
  catch (error: unknown) {
    killActiveGroups();
    return {
      ...base,
      status: 'error',
      violations: [],
      durationMs: Math.round(performance.now() - startedAt,),
      detail: caughtValueStack(error,),
      workload: workloadDigest(ledger.snapshot()
        .attempts,),
      attempts: ledger.snapshot()
        .attempts
        .map(function summarize(attempt,) {
          return {
            label: attempt.label,
            exitCode: attempt.outcome
              .exitCode,
            killed: attempt.killed,
          };
        },),
    };
  }
}

//endregion Runner
