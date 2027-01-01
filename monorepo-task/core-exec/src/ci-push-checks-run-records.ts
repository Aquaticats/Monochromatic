/**
 What the record store answers one run of the plan: which events' records it reads, for which checks.

 A push to `main` reads what pushes recorded, for every check that runs on a push. The daily run reads what daily runs
 recorded, for the checks that run at night alone. Every other run reads none.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import type { RunKind, } from './ci-push-checks-decision.ts';
import {
  ancestryOf,
  deepenHistoryTo,
  type HistoryDeepening,
} from './ci-push-checks-history.ts';
import type { RecordingEvent, } from './ci-push-checks-records-run-list.ts';
import {
  readRecordsOf,
  type RecordTable,
} from './ci-push-checks-records.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  type Ancestry,
  type ProgramRunner,
  type PushCheck,
  type RecordState,
} from './ci-push-checks-types.ts';

/**
 What a run that reads no records answers for every check, after whatever it read the checkout's history for.

 @param history - the line the deepening left, or an empty string when this run deepened nothing

 @returns no record for any check, and one line saying so

 @example
 ```ts
 recordsReadNowhere({ history: '' });
 ```
 */
function recordsReadNowhere({
  history,
}: {
  readonly history: string;
},): RecordTable {
  return {
    stateOf: new Map<string, RecordState>(),
    detail: history === ''
      ? 'this run reads no record'
      : `this run reads no record; ${history}`,
  };
}

/**
 What the record store answers this run.

 @param kind - the kind of run

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param workflowFile - reads the name of the workflow file whose past runs are listed, which only a run that reads
 records asks

 @param headCommit - the commit this run validates

 @param ownRunId - this run's own identifier, which is never read as an earlier run

 @param runsLimit - reads how many runs the store may read, which only a run that reads records asks

 @param compared - what the run compared against says of the history it read, or an empty string

 @returns each check's state, with the line of the run's log that says what was read

 @example
 ```ts
 await recordsOfRun({ kind: 'push-main', runner, repository, workflowFile: workflowFileOf, headCommit, ownRunId, runsLimit: runsLimitOf, compared: '' });
 ```
 */
export async function recordsOfRun({
  kind,
  runner,
  repository,
  workflowFile,
  headCommit,
  ownRunId,
  runsLimit,
  compared,
}: {
  readonly kind: RunKind;
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly workflowFile: () => string;
  readonly headCommit: string;
  readonly ownRunId: number;
  readonly runsLimit: () => number;
  readonly compared: string;
},): Promise<RecordTable> {
  if ((kind !== 'push-main') && (kind !== 'schedule')) return recordsReadNowhere({ history: compared, },);
  /**
   What the deepening the store asks for left.

   One field on one object rather than a `let` of its own: the store takes both callbacks and settles the deepening before
   it asks what any run's head is to this head, and this field is the one place those answers read.
   */
  const history: { deepening: Absence<HistoryDeepening>; } = { deepening: NOTHING_FOUND, };
  /**
   The event whose runs wrote the records this run reads.
   */
  const event: RecordingEvent = kind === 'push-main' ? 'push' : 'schedule';
  /**
   The store's answer.
   */
  const records = await readRecordsOf({
    runner,
    repository,
    workflowFile: workflowFile(),
    headCommit,
    ownRunId,
    checks: CHECK_CATALOGUE.filter(function isReadByThisRun(check: PushCheck,): boolean {
      return (check.nightly === true) === (kind === 'schedule');
    },),
    event,
    ancestryOf: async function descentOf(candidate: string,): Promise<Ancestry> {
      return await ancestryOf({
        runner,
        head: headCommit,
        candidate,
        deepening: history.deepening,
      },);
    },
    deepenHistoryTo: async function deepen(moment: Date,): Promise<string> {
      /**
       What this deepening left, which every ancestry answer below reads.
       */
      const deepened = await deepenHistoryTo({
        runner,
        moment,
      },);
      history.deepening = present(deepened,);
      return deepened.detail;
    },
    runsLimit: runsLimit(),
  },);
  // The daily run compared against the daily run before it, which its records' line does not say.
  return (kind === 'schedule') && (compared !== '')
    ? {
      stateOf: records.stateOf,
      detail: `${records.detail}; ${compared}`,
    }
    : records;
}
