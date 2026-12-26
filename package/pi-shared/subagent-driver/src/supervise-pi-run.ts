/**
 One whole run, in the order its steps happen: what it settles before it starts Pi, the record of it, what Pi is handed, the starts it
 makes, putting the last start away, and what it leaves behind.

 The steps either side of the starts live in `what-a-run-settles-before-it-starts-pi.ts`, `what-pi-is-handed-for-a-run.ts` and
 `what-a-run-leaves-behind-when-it-ends.ts`, and every name this module exported before they were split out of it is still exported
 from here.

 @module
 */

import { join, } from 'node:path';
import type {
  DriverOptions,
  RunSummary,
} from './driver-types.ts';
import { CLEAN_END_REASONS, } from './end-reasons.ts';
import {
  type RunPutAway,
  putTheRunAway,
} from './put-the-run-away.ts';
import { startRecordOfPiRun, } from './record-of-pi-run.ts';
import {
  MASKING_NOTHING,
  type TextMasking,
} from './secret-value-masking.ts';
import { startsOfARun, } from './starts-of-a-run.ts';
import { endingLineOf, } from './the-line-a-driver-ends-with.ts';
import { whatARunLeavesBehindWhenItEnds, } from './what-a-run-leaves-behind-when-it-ends.ts';
import { whatARunSettlesBeforeItStartsPi, } from './what-a-run-settles-before-it-starts-pi.ts';
import { whatPiIsHandedForARun, } from './what-pi-is-handed-for-a-run.ts';

// The refusal of a run that a driver already runs is thrown by the first step, and it stays exported from here because
// `index-of-a-driver-run.ts` names it beside the other errors of a run.
export { NestedDriverError, } from './what-a-run-settles-before-it-starts-pi.ts';

/**
 A run that did not end on its own terms. The summary is already written.
 */
export class PiRunEndedEarlyError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'PiRunEndedEarlyError';
}

/**
 Runs Pi once and writes everything the caller reads afterwards. `summary.json` appears last, so its presence means the driver
 has finished putting the run away. `piExit` is there only when Pi's exit was seen, and `piHasExited` says whether the driver
 could confirm Pi had gone.

 A start whose Pi exits before it takes the prompt is started again, within the number of starts and the pause the constants name,
 because nothing of the run's work can have happened. When they are used up the run ends as `pi-exited-before-prompt`, naming what
 Pi printed, and `piStartFailures` holds every start that failed so a reader counts them.

 @param options - options of this run

 @param environment - environment Pi inherits

 @returns the summary, which is also in `summary.json`

 @throws NestedDriverError when started by a Pi that a driver runs

 @throws RunFolderHoldsAnEarlierAttemptError when the folder this run was given holds what an earlier attempt left there, which is kept

 @throws TemporaryFolderNotMadeError when the folder this run's Pi writes its temporary files in cannot be made, which is named
 with what the operating system answered

 @throws PiRunEndedEarlyError when the run did not end on its own terms, after the summary is written

 @example
 ```ts
 const summary = await supervisePiRun({ options, environment: process.env, },);
 ```
 */
export async function supervisePiRun(
  {
    options,
    environment,
  }: {
    readonly options: DriverOptions;
    readonly environment: NodeJS.ProcessEnv
  },
): Promise<RunSummary> {
  /**
   What this run may do, where its temporary files and its messages live, and when it must be over: every refusal of it happens
   there, before anything of the run is made.
   */
  const settled = await whatARunSettlesBeforeItStartsPi({
    options,
    environment,
  },);
  /**
   The masking this run's own files are written through, which is the pass-through until `what-pi-is-handed-for-a-run.ts` arms it:
   the refusal of a store that cannot be read is noted while nothing is masked yet, and every line after that goes through the values.
   */
  const writeMasking: { masking: TextMasking } = { masking: MASKING_NOTHING, };
  /**
   The run's feed and counts, which every start of it writes to, so the run's record covers all of them.
   */
  const record = startRecordOfPiRun({
    feedFile: join(
      options.runFolder,
      'feed.jsonl',
    ),
    mask: {
      /**
       The longest form of any armed value, which is what a writer of Pi's standard error holds back between two writes.

       @returns the length the masking has at this moment
       */
      get longestFormLength(): number {
        return writeMasking.masking
          .longestFormLength;
      },
      maskText: function maskTextOfAFeedLine(text,) {
        return writeMasking.masking
          .maskText(text,);
      },
      maskData: function maskDataInAFeedLine(value,) {
        return writeMasking.masking
          .maskData(value,);
      },
      heldBackSuffixLength: function heldBackForAFeedLine(text,) {
        return writeMasking.masking
          .heldBackSuffixLength(text,);
      },
    },
  },);
  // The folder a launcher made for this run is said on the feed before anything of the run is started, because it is where every
  // file the run writes outside its worktree goes: a reader of a run that left a build or a checkout behind reads from the feed which
  // folder the launcher will clear, rather than from a brief the run's own text may name wrongly.
  if (options.scratchFolder !== undefined) {
    record.note({
      kind: 'scratch-folder',
      folder: options.scratchFolder,
    },);
  }
  /**
   What Pi is handed: the environment it inherits with the words that load the guard's extension, the values every file of the run is
   written through, the words that mask them, and the session it resumes. The feed says what was taken away, what the store held, and
   which session was copied.
   */
  const {
    started: {
      environment: environmentOfPi,
      piArguments: guardArguments,
    },
    values: secretValues,
    maskingArguments,
    sessionForPi,
    copyOfResumedSession,
    sessionWorkedIn,
  } = await whatPiIsHandedForARun({
    options,
    environment,
    record,
    temporary: settled.temporary,
    writeMasking,
  },);
  /**
   Where Pi's standard error is kept for every start of this run: a start that will not go on says why there and nowhere else, and
   one file holds what each start printed.
   */
  const standardErrorFile = join(
    options.runFolder,
    'stderr.log',
  );
  /**
   The run's starts: Pi until one of them takes the prompt, or until the starts or their time run out.
   */
  const starts = await startsOfARun({
    options: (sessionWorkedIn === undefined) ? options : {
      ...options,
      sessionWorkedIn,
    },
    record,
    inbox: settled.inbox,
    deadline: settled.deadline,
    environment: environmentOfPi,
    secretValues,
    maskingArguments,
    mainCheckoutGuardArguments: guardArguments,
    standardErrorFile,
    ...(sessionForPi === undefined ? {} : { sessionFile: sessionForPi, }),
    mask: writeMasking.masking,
  },);
  /**
   The Pi of the run's last start, whose ending the summary reads.
   */
  const { connection: lastConnection, } = starts;
  /**
   What putting the last start away left: Pi's own statistics, and whether its leaving could be confirmed. A start that failed
   before its Pi took the prompt is already put away, so its own answer stands.
   */
  const putAway: RunPutAway = starts.putAway ?? await putTheRunAway({
    connection: lastConnection,
    record,
  },);
  /**
   What the caller reads, written once the session at rest is masked and the feed is closed.
   */
  const summary = await whatARunLeavesBehindWhenItEnds({
    options,
    record,
    writeMasking,
    starts,
    putAway,
    connection: lastConnection,
    runStartedAt: settled.runStartedAt,
    copyOfResumedSession,
  },);
  if (!CLEAN_END_REASONS.has(summary.endReason,)) {
    throw new PiRunEndedEarlyError(endingLineOf({
      summary,
      runFolder: options.runFolder,
    },),);
  }
  return summary;
}
