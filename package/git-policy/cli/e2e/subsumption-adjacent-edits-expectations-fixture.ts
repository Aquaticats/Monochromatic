/**
 Expectations of the adjacent-edit subsumption scenario:
 both edits land,
 and the tip holds the second agent's captured bytes.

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
} from './scenario-model-fixture.ts';
import {
  type AdjacentEditContent,
  type AdjacentPlacement,
  FIRST_AGENT_LABEL,
  SECOND_AGENT_LABEL,
  SHARED_PATH,
} from './subsumption-adjacent-edits-fixture.ts';

//region Types

/**
 Outcomes of one adjacent-edit run.
 */
export type AdjacentRun = Readonly<{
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
  content: AdjacentEditContent;
  /**
   Line the first agent edited.
   */
  at: number;
  /**
   Placement of the second agent's edit.
   */
  placement: AdjacentPlacement;
}>;

//endregion Types

//region Expectations

/**
 The intended captured text of each agent.

 @param content - intended prepared content

 @returns intended text by agent label
 */
function intendedByAgent(content: AdjacentEditContent,): ReadonlyMap<string, string> {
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
 Expectation that each attempt captured the content its agent prepared.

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
  content: AdjacentEditContent;
}>,): Expectations[number] {
  return capturedTextExpectation({
    name: 'prepared-content-matches-intended',
    path: SHARED_PATH,
    attempts,
    intendedByLabel: intendedByAgent(content,),
  },);
}

/**
 Expectations for adjacent edits in one shared file.

 @param run - finished adjacent run

 @returns expectation records

 @example
 ```ts
 adjacentExpectations(run);
 ```
 */
export function adjacentExpectations(run: AdjacentRun,): Expectations {
  /**
   Bytes the second agent captured.
   */
  const { second: captured, } = run.content;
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
      name: 'second-landed-as-captured',
      holds: run.tip === captured,
      detail: `the tip's ${SHARED_PATH} is not the bytes the second agent captured (${run.placement} line ${String(run.at,)})`,
    },
  ];
}

//endregion Expectations
