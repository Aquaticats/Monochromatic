/* oxlint-disable eslint/no-await-in-loop -- Cases share one disposable source copy and one result record order, so each case and phase runs after the previous one. */
// Runs every selected guard case, continues after a red case, restores every changed file, and ends with one verdict line per case.
import {
  BASELINE_PASS_REASON,
  BASELINE_RED_REASON,
  expectedTextsOf,
  judgePass,
  judgeRemoved,
  PASSED_REASON,
  passedVerdict,
  redVerdict,
  verdictForPass
} from './run-guard-cases.judge.ts';
import { runRemovedCase } from './run-guard-cases.mutate.ts';
import { restoreGuardCase } from './run-guard-cases.restore.ts';
import { logUnexpectedAnswer } from './run-guard-cases.unexpected-report.ts';
import type {
  BaselineJudgement,
  GuardCasePhase,
  GuardCaseRunResult,
  GuardCaseVerdict,
  GuardTestCase,
  GuardTestObservation,
  RunGuardCasesOptions
} from './run-guard-cases.types.ts';

export { cargoTestObservation } from './run-guard-cases.cargo.ts';
export { nextestObservation } from './run-guard-cases.nextest.ts';
export type {
  GuardBaselineOrder,
  GuardCasePhase,
  GuardCaseRunRecord,
  GuardCaseRunResult,
  GuardCaseVerdict,
  GuardTestCase,
  GuardTestEdit,
  GuardTestMatch,
  GuardTestObservation,
  GuardTestRunRequest,
  GuardRestoredOrder,
  RunGuardCasesOptions
} from './run-guard-cases.types.ts';

/**
 One case while its verdict is still being judged.
 */
type CaseState<T extends GuardTestCase> = {
  readonly item: T;
  verdict?: GuardCaseVerdict;
  waitingForRestored: boolean;
};

/**
 Runs every selected case, restoring each changed file before moving on, and prints one verdict line per case.
 
 @returns the verdicts, exit status, and number of test runs
 
 @throws when a run reports an infrastructure error or a case names no file to mutate
 
 @param options - selected cases, disposable source copy, test runner, recorder, ordering, and summary
 
 @internal
 */
export async function runGuardCases<T extends GuardTestCase>(options: RunGuardCasesOptions<T>): Promise<GuardCaseRunResult> {
  /**
   When baselines run relative to the cases.
   */
  const baselineOrder = options.baselineOrder ?? 'lazy';
  /**
   When restored runs happen relative to the cases.
   */
  const restoredOrder = options.restoredOrder ?? 'per-case';
  /**
   Whether every or only one expected failure text must print.
   */
  const failureMode = options.failureMode ?? 'some';
  /**
   The test key used to share one baseline run.
   */
  const baselineKeyOf = options.baselineKeyOf ?? function defaultBaselineKey(item: T): string {
    return item.test;
  };
  /**
   The run name used for logs and result records.
   */
  const runNameOf = options.runNameOf ?? function defaultRunName(request: {
    readonly item: T;
  }): string {
    return request.item
      .name;
  };
  /**
   One state per selected case, in case-list order.
   */
  const states: CaseState<T>[] = options.cases
    .map(function stateOf(item: T): CaseState<T> {
      return {
        item,
        waitingForRestored: false
      };
    });
  /**
   The baseline outcome remembered for each test key.
   */
  const baselines = new Map<string, BaselineJudgement>();
  /**
   The number of recorded test runs.
   */
  const counter = {
    runs: 0
  };
  /**
   Records one run, invokes the script's recorder for both accepted and unexpected outcomes, and logs what an unexpected run's test said.
   
   @param input - run details and its accepted flag
   */
  async function recordRun(input: {
    readonly item: T;
    readonly phase: GuardCasePhase;
    readonly runName: string;
    readonly observation: GuardTestObservation;
    readonly accepted: boolean;
  }): Promise< void > {
    counter.runs++;
    /**
     What the removed phase expected to see, for scripts that record it.
     */
    const expectedFailure = input.phase === 'removed' ? expectedTextsOf(input.item) : 'pass';
    if (options.onRun !== undefined) {
      await options.onRun({
        item: input.item,
        runName: input.runName,
        phase: input.phase,
        test: input.item
          .test,
        observation: input.observation,
        accepted: input.accepted,
        expectedFailure
      });
    }
    if (!input.accepted) logUnexpectedAnswer(input);
  }
  /**
   Runs one unmodified test and judges its pass expectation.
   
   @param item - selected case whose test runs
 
   @returns whether the baseline passed and, when red, why
   */
  async function runBaseline(item: T): Promise<BaselineJudgement> {
    /**
     The run name for the baseline log and result record.
     */
    const runName = runNameOf({
      item,
      phase: 'baseline',
      test: item.test
    });
    /**
     The baseline run observation.
     */
    const observation = await options.runTest({
      item,
      phase: 'baseline',
      runName
    });
    /**
     The baseline pass judgement.
     */
    const judgement = judgePass({
      observation,
      redReason: BASELINE_RED_REASON
    });
    await recordRun({
      item,
      phase: 'baseline',
      runName,
      observation,
      accepted: judgement.accepted
    });
    if (!judgement.accepted) return {
      passed: false,
      reason: judgement.reason
    };
    return {
      passed: true
    };
  }
  /**
   Resolves the baseline outcome for one case, running it when this order requires it.
   
   @param input - case and its baseline key
 
   @returns whether the baseline passed and, when red, why
   */
  async function baselineFor(input: {
    readonly item: T;
    readonly key: string;
  }): Promise<BaselineJudgement> {
    if (baselineOrder === 'per-case') return runBaseline(input.item);
    if (baselineOrder === 'lazy') {
      /**
       The baseline outcome already known for this test key.
       */
      const known = baselines.get(input.key);
      if (known !== undefined) return known;
      /**
       The baseline outcome just measured for this test key.
       */
      const fresh = await runBaseline(input.item);
      baselines.set(
        input.key,
        fresh
      );
      return fresh;
    }
    /**
     The all-first baseline outcome already measured for this test key.
     */
    const all = baselines.get(input.key);
    if (all === undefined) throw new Error(`Guard case ${input.item
      .name} has no baseline`);
    return all;
  }
  /**
   Runs one restored test and records the verdict of its case.
   
   @param state - case whose restored run is judged
   */
  async function restoreCase(state: CaseState<T>): Promise< void > {
    /**
     The restored run name for the log and result record.
     */
    const runName = runNameOf({
      item: state.item,
      phase: 'restored',
      test: state.item
        .test
    });
    /**
     The restored pass judgement.
     */
    const judgement = await restoreGuardCase({
      item: state.item,
      runName,
      runTest: options.runTest,
      record: recordRun
    });
    state.waitingForRestored = false;
    state.verdict = verdictForPass({
      name: state.item
        .name,
      judgement
    });
  }

  if (baselineOrder === 'all-first') {
    /**
     The first selected case for each test key, in case order.
     */
    const firstByKey = new Map<string, T>();
    for (const item of options.cases) {
      /**
       The baseline key of this case.
       */
      const key = baselineKeyOf(item);
      if (!firstByKey.has(key)) firstByKey.set(
        key,
        item
      );
    }
    for (const [key, item] of firstByKey) {
      baselines.set(
        key,
        await runBaseline(item)
      );
    }
  }

  for (const state of states) {
    /**
     The case this state judges.
     */
    const { item } = state;
    /**
     The baseline key of this case.
     */
    const key = baselineKeyOf(item);
    /**
     The baseline outcome for this case.
     */
    const baseline = await baselineFor({
      item,
      key
    });
    if (!baseline.passed) {
      state.verdict = redVerdict({
        name: item.name,
        reason: baseline.reason
      });
      continue;
    }
    if (item.control === true) {
      state.verdict = passedVerdict({
        name: item.name,
        reason: BASELINE_PASS_REASON
      });
      continue;
    }
    /**
     The run name for the removed phase log and result record.
     */
    const removedRunName = runNameOf({
      item,
      phase: 'removed',
      test: item.test
    });
    /**
     The removed phase result after its edits were restored.
     */
    const removal = await runRemovedCase({
      item,
      source: options.source,
      runName: removedRunName,
      runTest: options.runTest
    });
    if (removal.outcome === 'mutation-failed') {
      state.verdict = redVerdict({
        name: item.name,
        reason: removal.reason
      });
      continue;
    }
    /**
     The removed run observation.
     */
    const {observation} = removal;
    /**
     The removed pass judgement.
     */
    const judgement = judgeRemoved({
      item,
      observation,
      failureMode
    });
    await recordRun({
      item,
      phase: 'removed',
      runName: removedRunName,
      observation,
      accepted: judgement.accepted
    });
    if (!judgement.accepted) {
      state.verdict = redVerdict({
        name: item.name,
        reason: judgement.reason
      });
      continue;
    }
    if (restoredOrder === 'all-last') {
      state.waitingForRestored = true;
      continue;
    }
    await restoreCase(state);
  }

  if (restoredOrder === 'all-last') {
    /**
     One waiting case for each test key that needs a restored run.
     */
    const restoredKeys = new Map<string, CaseState<T>>();
    for (const state of states) {
      if (!state.waitingForRestored) continue;
      /**
       The baseline key of this waiting case.
       */
      const key = baselineKeyOf(state.item);
      if (!restoredKeys.has(key)) restoredKeys.set(
        key,
        state
      );
    }
    for (const [key, representative] of restoredKeys) {
      /**
       The case whose test the restored run executes.
       */
      const { item } = representative;
      /**
       The restored run name for the log and result record.
       */
      const runName = runNameOf({
        item,
        phase: 'restored',
        test: item.test
      });
      /**
       The restored pass judgement.
       */
      const judgement = await restoreGuardCase({
        item,
        runName,
        runTest: options.runTest,
        record: recordRun
      });
      for (const state of states) {
        if (!state.waitingForRestored) continue;
        if (baselineKeyOf(state.item) !== key) continue;
        state.waitingForRestored = false;
        state.verdict = verdictForPass({
          name: state.item
            .name,
          judgement
        });
      }
    }
  }

  /**
   The verdicts in case-list order.
   */
  const verdicts: GuardCaseVerdict[] = [];
  for (const state of states) {
    if (state.verdict === undefined) throw new Error(`Guard case ${state.item
      .name} ended without a verdict`);
    verdicts.push(state.verdict);
  }
  /**
   Whether any case was red.
   */
  const exitStatus: 0 | 1 = verdicts.some(function isRed(verdict: GuardCaseVerdict): boolean {
    return verdict.verdict === 'red';
  })
    ? 1
    : 0;
  /**
   The complete run summary returned to the caller.
   */
  const result: GuardCaseRunResult = {
    verdicts,
    exitStatus,
    runs: counter.runs
  };
  if ((exitStatus === 0) && (options.summary !== undefined)) {
    console.log(options.summary(result));
  }
  for (const verdict of verdicts) console.log(JSON.stringify(verdict));
  return result;
}
