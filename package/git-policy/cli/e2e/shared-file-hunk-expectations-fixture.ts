/**
 Expectations of the shared-file scenario pair:
 far-apart independent hunks merge without losing either edit,
 and overlapping independent hunks leave the first edit in place while the second reports a replay conflict.

 @module
 */

import type { AttemptRecord, } from './ledger-fixture.ts';
import {
  type PreparedArrivalEntry,
  capturedTextExpectation,
  preparedAttemptsExpectation,
} from './prepared-commit-barrier-fixture.ts';
import {
  allSucceeded,
  type Expectations,
  isReportedConflict,
} from './scenario-model-fixture.ts';
import {
  FIRST_AGENT_LABEL,
  SECOND_AGENT_LABEL,
  SHARED_PATH,
  type SharedHunkContent,
} from './shared-file-hunk-fixture.ts';

//region Types

/**
 Outcomes of one shared-file pair run.
 */
export type SharedHunkRun = Readonly<{
  /**
   First agent's finished attempt, then second agent's.
   */
  attempts: readonly [
    AttemptRecord,
    AttemptRecord
  ];
  /**
   Preparation marker waits in agent order.
   */
  arrivals: readonly PreparedArrivalEntry[];
  /**
   `shared.txt` bytes at the branch tip after both agents finished.
   */
  tip: string;
  /**
   Intended content of both preparations.
   */
  content: SharedHunkContent;
}>;

//endregion Types

//region Expectations

/**
 The intended captured text of each agent.

 @param content - intended prepared content

 @returns intended text by agent label
 */
function intendedByAgent(content: SharedHunkContent,): ReadonlyMap<string, string> {
  return new Map([
    [
      FIRST_AGENT_LABEL,
      content.first,
    ],
    [
      SECOND_AGENT_LABEL,
      content.second,
    ],
  ],);
}

/**
 Expectation that each attempt captured the bytes its agent independently prepared.

 @param attempts - finished attempts in agent order

 @param content - intended prepared content

 @returns expectation record

 @example
 ```ts
 preparedContentExpectation({ attempts, content });
 ```
 */
export function preparedContentExpectation({
  attempts,
  content,
}: Readonly<{
  attempts: readonly AttemptRecord[];
  content: SharedHunkContent;
}>,): Expectations[number] {
  return capturedTextExpectation({
    name: 'prepared-content-matches-intended',
    path: SHARED_PATH,
    attempts,
    intendedByLabel: intendedByAgent(content,),
  },);
}

/**
 Expectations for far-apart hunks in one shared file.

 @param run - finished pair run

 @returns expectation records

 @example
 ```ts
 sharedNonOverlappingExpectations(run);
 ```
 */
export function sharedNonOverlappingExpectations(run: SharedHunkRun,): Expectations {
  /**
   Text the branch holds when both independently prepared hunks merge.
   */
  const { combined: combinedText, } = run.content;
  return [
    preparedAttemptsExpectation(run.arrivals,),
    preparedContentExpectation({
      attempts: run.attempts,
      content: run.content,
    },),
    allSucceeded({
      name: 'all-commits-succeed',
      attempts: run.attempts,
    },),
    {
      name: 'tip-holds-both-hunks',
      holds: run.tip === combinedText,
      detail: `the tip's ${SHARED_PATH} is not the base with both agents' hunks`,
    },
  ];
}

/**
 Describes an attempt that failed without a replay-conflict finding naming its path.

 @param attempt - failed attempt

 @returns diagnostic line
 */
function describedConflictFailure(attempt: AttemptRecord,): string {
  return `${attempt.label} exited ${String(attempt.outcome
    .exitCode,)} without a replay-conflict finding naming its path: ${attempt.outcome
      .stderr
      .trim()
      .split('\n',)
      .at(-1,)
      ?? ''}`;
}

/**
 Expectations for overlapping independent hunks in one shared file.

 @param run - finished pair run

 @returns expectation records

 @example
 ```ts
 sharedOverlapExpectations(run);
 ```
 */
export function sharedOverlapExpectations(run: SharedHunkRun,): Expectations {
  /**
   Attempts in the pair.
   */
  const { attempts, } = run;
  /**
   First and second finished attempts.
   */
  const [firstAttempt, secondAttempt,] = attempts;
  /**
   Attempts that failed.
   */
  const failed = attempts
    .filter(function nonZero(attempt,) {
      return attempt.outcome
        .exitCode
        !== 0;
    },);
  /**
   Number of attempts in the pair.
   */
  const { length: attemptCount, } = attempts;
  /**
   Exit code of the first attempt.
   */
  const firstExit: number = firstAttempt.outcome
    .exitCode;
  /**
   Exit code of the second attempt.
   */
  const secondExit: number = secondAttempt.outcome
    .exitCode;
  /**
   Text the branch holds when the first attempt alone landed.
   */
  const { first: firstText, } = run.content;
  return [
    preparedAttemptsExpectation(run.arrivals,),
    preparedContentExpectation({
      attempts: run.attempts,
      content: run.content,
    },),
    {
      name: 'first-lands',
      holds: (firstExit === 0) && (secondExit !== 0),
      detail: `first exited ${String(firstExit,)} and second exited ${String(secondExit,)}; expected first to land and second to report a conflict`,
    },
    {
      name: 'one-lands',
      holds: failed.length === 1,
      detail: `${String(failed.length,)} of ${String(attemptCount,)} attempts failed; expected exactly one landing and one reported conflict`,
    },
    {
      name: 'conflict-reported',
      holds: (failed.length === 1) && failed.every(function reportsConflict(attempt,) {
        return isReportedConflict(attempt,);
      },),
      detail: failed.length === 0 ? 'no attempt failed' : failed.map(describedConflictFailure,)
        .join('; ',),
    },
    {
      name: 'tip-holds-first-hunk',
      holds: run.tip === firstText,
      detail: `the tip's ${SHARED_PATH} is not the bytes the first agent captured`,
    },
  ];
}

//endregion Expectations
