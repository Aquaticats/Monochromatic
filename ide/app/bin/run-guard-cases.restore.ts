// Runs one restored guard test and records its pass judgement.
import {
  judgePass,
  RESTORED_RED_REASON
} from './run-guard-cases.judge.ts';
import type {
  GuardTestCase,
  GuardTestObservation,
  GuardTestRunRequest,
  PassJudgement
} from './run-guard-cases.types.ts';

/**
 Restores one guard test and records its pass judgement.
 
 @returns whether the restored test passed and, when red, why
 
 @param input - case, run name, test runner, and run recorder
 
 @internal
 */
export async function restoreGuardCase<T extends GuardTestCase>(input: {
  readonly item: T;
  readonly runName: string;
  readonly runTest: (request: GuardTestRunRequest<T>) => Promise<GuardTestObservation>;
  readonly record: (record: {
    readonly item: T;
    readonly phase: 'restored';
    readonly runName: string;
    readonly observation: GuardTestObservation;
    readonly accepted: boolean;
  }) => Promise<void>;
}): Promise<PassJudgement> {
  /**
   The restored run observation.
   */
  const observation = await input.runTest({
    item: input.item,
    phase: 'restored',
    runName: input.runName
  });
  /**
   The restored pass judgement.
   */
  const judgement = judgePass({
    observation,
    redReason: RESTORED_RED_REASON
  });
  await input.record({
    item: input.item,
    phase: 'restored',
    runName: input.runName,
    observation,
    accepted: judgement.accepted
  });
  return judgement;
}
