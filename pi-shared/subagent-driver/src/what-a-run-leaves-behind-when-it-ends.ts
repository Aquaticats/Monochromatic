/**
 What a run leaves behind when it ends: the session file it masked at rest, the line a start that ended without a run leaves in its
 own folder, the closed feed, and the summary that is written last.

 The summary is what a caller reads afterwards, so every late failure is known before it is built: the file `summary.json` appears
 only once the driver has finished putting the run away.

 @module
 */

import {
  startWithThrottlingOfItsUnit,
  writeAStartThatEndedWithoutARun,
} from './a-start-that-ended-without-a-run.ts';
import {
  reportedSessionFile,
  sessionFileToMaskAtRest,
} from './a-session-file-this-run-may-rewrite.ts';
import type { ConnectionToPi, } from './connection-to-pi.ts';
import { NO_RUN_FAILURE, } from './driver-constants.ts';
import type {
  DriverOptions,
  RecordOfPiRun,
  RunSummary,
} from './driver-types.ts';
import { endTheUnitsOfARun, } from './ending-the-units-a-run-started.ts';
import { finalEndReason, } from './end-reasons.ts';
import { keepsNoSession, } from './free-form-arguments-of-pi.ts';
import type { RunPutAway, } from './put-the-run-away.ts';
import { maskTheSessionAtRest, } from './session-file-at-rest.ts';
import type { TextMasking, } from './secret-value-masking.ts';
import type { StartsOfARun, } from './starts-of-a-run.ts';
import { writeSummary, } from './write-summary.ts';

/**
 Writes what the caller of a run reads, and leaves behind everything the run owes a reader of its folder.

 The session is masked at rest before the feed is closed and before the summary is written, because a session that still holds a
 value is a run that did not finish clean, and the reader has to be told where that value is.

 @param options - options of this run

 @param record - the run's feed and counts, closed here and asked for the failures that stand

 @param writeMasking - the holder of the masking every file of the run is written through

 @param starts - what the run's starts left: why it ended, how many starts it took, and the start that ended without a run

 @param putAway - what putting the last start away left: Pi's own statistics, and whether its leaving could be confirmed

 @param connection - the Pi of the run's last start, whose ending the summary reads

 @param runStartedAt - the moment this run began, before which no session file of it can have been made

 @param copyOfResumedSession - the copy this run made of the session it was given, the only file of that session it may rewrite

 @returns the summary, which is also in `summary.json`

 @example
 ```ts
 const summary = await whatARunLeavesBehindWhenItEnds({ options, record, writeMasking, starts, putAway, connection, runStartedAt, copyOfResumedSession },);
 ```
 */
export async function whatARunLeavesBehindWhenItEnds(
  {
    options,
    record,
    writeMasking,
    starts,
    putAway,
    connection,
    runStartedAt,
    copyOfResumedSession,
  }: {
    readonly options: DriverOptions;
    readonly record: RecordOfPiRun;
    readonly writeMasking: { masking: TextMasking };
    readonly starts: StartsOfARun;
    readonly putAway: RunPutAway;
    readonly connection: ConnectionToPi;
    readonly runStartedAt: Date;
    readonly copyOfResumedSession: { readonly path: string } | { readonly absent: true };
  },
): Promise<RunSummary> {
  /**
   Every start that ended before its Pi took the prompt, and why none followed the last of them.
   */
  const {
    startFailures,
    startStoppedBy,
    startThatEndedWithoutARun: startNote,
  } = starts;
  /**
   The start's throttling facts when its unit was throttled, which the line and the summary both carry.
   */
  const startThatEndedWithoutARun = (startNote === undefined)
    ? undefined
    : await startWithThrottlingOfItsUnit({ start: startNote, },);
  /**
   The session file the run leaves behind, which Pi reports in its own statistics or its own state, and which is only ever this run's
   own file: the copy it made, or the one its Pi created. The session the run was given to resume belongs to another run and is refused
   by name, so nothing here can rewrite it.
   */
  const sessionFile = await sessionFileToMaskAtRest({
    ...(reportedSessionFile({
      sessionStats: putAway.sessionStats,
      ...(starts.sessionFile === undefined ? {} : { state: starts.sessionFile, }),
    })),
    ...(('path' in copyOfResumedSession) ? { copyThisRunMade: copyOfResumedSession.path, } : {}),
    ...(options.session === undefined ? {} : { sessionTheCallerNamed: options.session, }),
    runStartedAt,
  },);
  /**
   What masking that file found: Pi's own hooks should have kept every value out of it, and this closes what no hook reaches.

   It runs before the feed is closed and before the summary is written, because a session that still holds a value is a run that did
   not finish clean, and the reader has to be told where that value is.
   */
  /**
   What masking the session at rest found.
   */
  /**
   Whether Pi has been reaped, which is what makes this run the last writer of its own session file. What the ending's own
   bounds said is not asked: a process whose leaving was seen cannot write the file, whether the ending saw that inside its stages
   or once they were spent.
   */
  const piIsGone = connection.hasExited();
  /**
   What masking the session at rest found.
   */
  const sessionAtRest = ('refused' in sessionFile)
    // The only file named is another run's, which this run leaves as it is: the summary says so rather than rewriting it.
    ? {
      outcome: 'unmasked' as const,
      problem: sessionFile.refused,
    }
    : ('absent' in sessionFile)
      // A run told to keep no session has none to mask, which is an answer; a run that keeps one and cannot say where is not.
      ? ((keepsNoSession({ words: options.piArguments, },))
        ? { outcome: 'absent' as const, }
        : {
          outcome: 'unmasked' as const,
          problem: 'Pi named no session file and the run keeps one, so a value an entry holds was not masked and this summary cannot say where it stands',
        })
      : await maskTheSessionAtRest({
        sessionFile: sessionFile.file,
        mask: writeMasking.masking,
        writer: piIsGone
          ? { gone: true, }
          : {
            mayExist: `Pi's leaving could not be confirmed, so the session may still be written under ${sessionFile.file
              .path}`,
          },
      },);
  if (sessionAtRest.outcome === 'unmasked') {
    record.note({
      kind: 'session_at_rest',
      problem: sessionAtRest.problem,
    },);
  }
  /**
   The line a start that ended without a run leaves in its own folder, which a launcher prints and a reader of the folder finds
   even when the summary is the record they did not ask for.
   */
  if (startThatEndedWithoutARun !== undefined) {
    await writeAStartThatEndedWithoutARun({
      runFolder: options.runFolder,
      start: startThatEndedWithoutARun,
      mask: writeMasking.masking,
    },);
  }
  /**
   What ending the run's scopes and units left: the units ended and any problem that kept one from ending.
   */
  const {
    ended,
    problems,
  } = await endTheUnitsOfARun({ runFolder: options.runFolder, },);
  if (
    (ended.length > 0)
      || (problems.length > 0)
  ) {
    record.note({
      kind: 'units-ended',
      units: ended,
      ...((problems.length === 0)
        ? {}
        : { problems, }),
    },);
  }
  await record.close();
  /**
   The error Pi settled on, when nothing after it recovered.
   */
  const modelError = record.unrecoveredModelError();
  /**
   Why the feed is incomplete, when writing it failed.
   */
  const feedProblem = record.feedProblem();
  /**
   How Pi ended, which the summary and the reason both read, looked at once more here before the summary is written.
   */
  const piExit = connection.exitDetails();
  /**
   Whether Pi has gone at that same look, which the summary carries as `piExit` when it is true.
   */
  const piHasExited = connection.hasExited();
  /**
   Why the run ended, once every late failure is known.
   */
  const finalReason = finalEndReason({
    endReason: starts.endReason,
    stopped: putAway.stopped || piHasExited,
    modelError,
    feedProblem,
    piExit,
    sessionAtRest: (sessionAtRest.outcome === 'unmasked')
      ? {
        failed: true,
        problem: sessionAtRest.problem,
      }
      : NO_RUN_FAILURE,
  },);
  /**
   What the caller reads.
   */
  const summary = record.summarize({
    endReason: finalReason,
    piExit,
    piHasExited,
    sessionStats: putAway.sessionStats,
    piStartAttempts: starts.startsTaken,
    ...((sessionAtRest.outcome === 'unmasked') ? { sessionAtRest: sessionAtRest.problem, } : {}),
    ...(startFailures.length === 0 ? {} : { piStartFailures: startFailures, }),
    ...(startStoppedBy === undefined ? {} : { piStartStoppedBy: startStoppedBy, }),
    ...(startThatEndedWithoutARun === undefined ? {} : { startThatEndedWithoutARun, }),
    ...((ended.length === 0)
      ? {}
      : { endedUnits: ended, }),
  },);
  await writeSummary({
    runFolder: options.runFolder,
    summary,
    mask: writeMasking.masking,
  },);
  return summary;
}
