/**
 Bounded polling for the call record the live Claude Code session is still
 writing.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';

import type { SessionRootCandidate, } from './session-file-discovery.ts';
import {
  findCallRecordAcrossCandidates,
  findScriptCallAcrossCandidates,
  findStartedCallInCandidate,
  type LocatedCallRecord,
} from './finding-call-record.ts';
import type {
  SearchBoundNote,
  TranscriptRecordReader,
} from './session-file-tail-types.ts';

//region Types

/**
 Outcome of waiting for a direct call's own record.
 */
type DirectWaitOutcome =
  | Readonly<{
    /**
     The call record appeared within the wait bound.
     */
    readonly kind: 'found';
    /**
     The located file and end record.
     */
    readonly location: LocatedCallRecord;
  }>
    | Readonly<{
    /**
     The wait bound elapsed without a matching record.
     */
      readonly kind: 'timed-out';
    /**
     Files whose earlier bytes were not read because the tail search bound was reached.
     */
      readonly boundNotes: readonly SearchBoundNote[];
    }>;

/**
 Outcome of waiting for a script call's exact assistant record across main and subagent transcripts.
 */
type ScriptExactWaitOutcome =
  | Readonly<{
    /**
     Exactly one transcript held the call record within the wait bound.
     */
    readonly kind: 'found';
    /**
     The located file and end record.
     */
    readonly location: LocatedCallRecord;
  }>
    | Readonly<{
    /**
     More than one transcript held the call record.
     */
      readonly kind: 'ambiguous';
    /**
     Every matching transcript in search order.
     */
      readonly locations: readonly LocatedCallRecord[];
    }>
    | Readonly<{
    /**
     The wait bound elapsed without a matching record.
     */
      readonly kind: 'timed-out';
    /**
     Files whose earlier bytes were not read because the tail search bound was reached.
     */
      readonly boundNotes: readonly SearchBoundNote[];
    }>;

/**
 Outcome of waiting for a script call's newest started call record.
 */
type ScriptWaitOutcome =
  | Readonly<{
    /**
     The started call's assistant record appeared within the wait bound.
     */
    readonly kind: 'found';
    /**
     The located file and end record.
     */
    readonly location: LocatedCallRecord;
  }>
    | Readonly<{
    /**
     The wait bound elapsed with no call-started record seen.
     */
      readonly kind: 'timed-out';
    /**
     No call-started record with a tool-call id appeared.
     */
      readonly reason: 'no-started-call';
    /**
     Files whose earlier bytes were not read because the tail search bound was reached.
     */
      readonly boundNotes: readonly SearchBoundNote[];
    }>
    | Readonly<{
    /**
     The wait bound elapsed before the newest started call's assistant record appeared.
     */
      readonly kind: 'timed-out';
    /**
     A call-started record appeared but no assistant record held its id.
     */
      readonly reason: 'started-record-absent';
    /**
     Tool-call id of the newest started call seen.
     */
      readonly startedToolUseId: string;
    /**
     Files whose earlier bytes were not read because the tail search bound was reached.
     */
      readonly boundNotes: readonly SearchBoundNote[];
    }>;

//endregion Types

//region Bounded wait

/**
 Computes how long to sleep before the next poll, bounded by the remaining wait.

 @param pollIntervalMs - configured poll cadence

 @param remainingMs - milliseconds left before the wait bound

 @returns positive sleep duration not exceeding {@link remainingMs}

 @example
 ```ts
 sleepBeforeNextPoll({ pollIntervalMs: 25, remainingMs: 100 }); // 25
 ```
 */
function sleepBeforeNextPoll({
  pollIntervalMs,
  remainingMs,
}: {
  readonly pollIntervalMs: number;
  readonly remainingMs: number;
},): number {
  /**
   Poll cadence with a floor of one millisecond so a zero interval cannot spin.
   */
  const cadence = Math.max(
    1,
    pollIntervalMs,
  );
  return Math.min(
    cadence,
    remainingMs,
  );
}

/**
 Polls the candidate sessions until a complete assistant record holds the direct
 call's own tool-call id, or until the wait bound elapses.

 @param candidates - candidate root files, newest modification time first

 @param toolUseId - tool-call id from the request metadata

 @param reader - cached transcript record reader

 @param waitLimitMs - maximum milliseconds to wait

 @param pollIntervalMs - milliseconds between polls

 @param logger - logger receiving wait diagnostics

 @returns located record or timeout

 @example
 ```ts
 await waitForCallRecord({ candidates, toolUseId: 'toolu_1', reader, waitLimitMs: 5000, pollIntervalMs: 25, logger });
 ```
 */
async function waitForCallRecord({
  candidates,
  toolUseId,
  reader,
  waitLimitMs,
  pollIntervalMs,
  logger,
}: {
  readonly candidates: readonly SessionRootCandidate[];
  readonly toolUseId: string;
  readonly reader: TranscriptRecordReader;
  readonly waitLimitMs: number;
  readonly pollIntervalMs: number;
  readonly logger: Logger;
},): Promise<DirectWaitOutcome> {
  /**
   Logger tagged for this bounded wait.
   */
  const log = tagged({
    l: logger,
    tag: waitForCallRecord.name,
  },);
  /**
   Time the wait must not pass without a match.
   */
  const deadlineAtMs = Date.now() + waitLimitMs;
  /**
   Files whose earlier bytes were not read because the tail search bound was reached.
   */
  const boundNotes = new Map<string, SearchBoundNote>();
  for (;;) {
    /**
     Search result for this poll.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- each poll must finish before the next so a found record returns at once. */
    const outcome = await findCallRecordAcrossCandidates({
      candidates,
      toolUseId,
      reader,
      logger: log,
    },);
    if (outcome.kind === 'found') return {
      kind: 'found',
      location: outcome.location,
    };
    for (const note of outcome.boundNotes) {
      boundNotes.set(
        note.transcriptPath,
        note,
      );
    }
    /**
     Milliseconds left before the wait bound.
     */
    const remainingMs = deadlineAtMs - Date.now();
    if (remainingMs <= 0) break;
    log.debug(`waiting up to ${remainingMs} ms more for a record holding tool call ${toolUseId}`,);
    /* oxlint-disable-next-line eslint/no-await-in-loop -- one sleep between two polls keeps the wait bounded and non-spinning. */
    await wait(sleepBeforeNextPoll({
      pollIntervalMs,
      remainingMs,
    },),);
  }
  return {
    kind: 'timed-out',
    boundNotes: [...boundNotes.values(),],
  };
}

/**
 Polls the main session files and every direct subagent transcript until exactly
 one holds a complete assistant record with the script call's exact id, or until
 the wait bound elapses or more than one holds it.

 @param candidates - candidate root files, newest modification time first

 @param toolUseId - script call id from the request metadata

 @param reader - cached transcript record reader

 @param waitLimitMs - maximum milliseconds to wait

 @param pollIntervalMs - milliseconds between polls

 @param logger - logger receiving wait diagnostics

 @returns located record, ambiguity, or timeout

 @example
 ```ts
 await waitForScriptCallRecord({ candidates, toolUseId: 'repl_1', reader, waitLimitMs: 5000, pollIntervalMs: 25, logger });
 ```
 */
async function waitForScriptCallRecord({
  candidates,
  toolUseId,
  reader,
  waitLimitMs,
  pollIntervalMs,
  logger,
}: {
  readonly candidates: readonly SessionRootCandidate[];
  readonly toolUseId: string;
  readonly reader: TranscriptRecordReader;
  readonly waitLimitMs: number;
  readonly pollIntervalMs: number;
  readonly logger: Logger;
},): Promise<ScriptExactWaitOutcome> {
  /**
   Logger tagged for this bounded script-call wait.
   */
  const log = tagged({
    l: logger,
    tag: waitForScriptCallRecord.name,
  },);
  /**
   Time the wait must not pass without a match.
   */
  const deadlineAtMs = Date.now() + waitLimitMs;
  /**
   Files whose earlier bytes were not read because the tail search bound was reached.
   */
  const boundNotes = new Map<string, SearchBoundNote>();
  for (;;) {
    /**
     Search result for this poll.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- each poll must finish before the next so a found record returns at once. */
    const outcome = await findScriptCallAcrossCandidates({
      candidates,
      toolUseId,
      reader,
      logger: log,
    },);
    if (outcome.kind === 'found') {
      return {
        kind: 'found',
        location: outcome.location,
      };
    }
    if (outcome.kind === 'ambiguous') {
      return {
        kind: 'ambiguous',
        locations: outcome.locations,
      };
    }
    for (const note of outcome.boundNotes) {
      boundNotes.set(
        note.transcriptPath,
        note,
      );
    }
    /**
     Milliseconds left before the wait bound.
     */
    const remainingMs = deadlineAtMs - Date.now();
    if (remainingMs <= 0) break;
    log.debug(`waiting up to ${remainingMs} ms more for a script record holding tool call ${toolUseId}`,);
    /* oxlint-disable-next-line eslint/no-await-in-loop -- one sleep between two polls keeps the wait bounded and non-spinning. */
    await wait(sleepBeforeNextPoll({
      pollIntervalMs,
      remainingMs,
    },),);
  }
  return {
    kind: 'timed-out',
    boundNotes: [...boundNotes.values(),],
  };
}

/**
 Polls the active root session file until the newest `call-started` record has
 its complete assistant record, or until the wait bound elapses.

 @param candidate - active root session candidate (the file written last)

 @param sessionId - environment's session id, named in diagnostics

 @param reader - cached transcript record reader

 @param waitLimitMs - maximum milliseconds to wait

 @param pollIntervalMs - milliseconds between polls

 @param logger - logger receiving wait diagnostics

 @returns located record or timeout with the reason

 @example
 ```ts
 await waitForStartedCallRecord({ candidate, sessionId: 'session-fixture', reader, waitLimitMs: 5000, pollIntervalMs: 25, logger });
 ```
 */
async function waitForStartedCallRecord({
  candidate,
  sessionId,
  reader,
  waitLimitMs,
  pollIntervalMs,
  logger,
}: {
  readonly candidate: SessionRootCandidate;
  readonly sessionId: string;
  readonly reader: TranscriptRecordReader;
  readonly waitLimitMs: number;
  readonly pollIntervalMs: number;
  readonly logger: Logger;
},): Promise<ScriptWaitOutcome> {
  /**
   Logger tagged for this bounded started-call wait.
   */
  const log = tagged({
    l: logger,
    tag: waitForStartedCallRecord.name,
  },);
  /**
   Time the wait must not pass without a match.
   */
  const deadlineAtMs = Date.now() + waitLimitMs;
  /**
   Latest started call's tool-call id and bound notes seen while polling, mutable across polls.
   */
  const seen: {
    startedToolUseId?: string;
    boundNotes: readonly SearchBoundNote[];
  } = { boundNotes: [], };
  for (;;) {
    /**
     Search result for this poll.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- each poll must finish before the next so a found record returns at once. */
    const outcome = await findStartedCallInCandidate({
      candidate,
      sessionId,
      reader,
      logger: log,
    },);
    if (outcome.kind === 'found') return {
      kind: 'found',
      location: outcome.location,
    };
    seen.boundNotes = outcome.boundNotes;
    if (outcome.kind === 'started-record-absent') seen.startedToolUseId = outcome.startedToolUseId;
    /**
     Milliseconds left before the wait bound.
     */
    const remainingMs = deadlineAtMs - Date.now();
    if (remainingMs <= 0) break;
    log.debug(`waiting up to ${remainingMs} ms more for the started call's assistant record in ${candidate.rootPath}`,);
    /* oxlint-disable-next-line eslint/no-await-in-loop -- one sleep between two polls keeps the wait bounded and non-spinning. */
    await wait(sleepBeforeNextPoll({
      pollIntervalMs,
      remainingMs,
    },),);
  }
  if (seen.startedToolUseId === undefined) {
    return {
      kind: 'timed-out',
      reason: 'no-started-call',
      boundNotes: seen.boundNotes,
    };
  }
  return {
    kind: 'timed-out',
    reason: 'started-record-absent',
    startedToolUseId: seen.startedToolUseId,
    boundNotes: seen.boundNotes,
  };
}

/**
 Returns the active candidate root session for a script call, which is the file
 written last among the candidates.

 @param candidates - candidate root files, newest modification time first

 @returns the newest candidate

 @throws Error when the candidate list is empty, which discovery never returns

 @example
 ```ts
 activeCandidateOf({ candidates });
 ```
 */
function activeCandidateOf({ candidates, }: {
  readonly candidates: readonly SessionRootCandidate[];
},): SessionRootCandidate {
  return nonNullishOrThrow(candidates[0],);
}

//endregion Bounded wait

export type {
  DirectWaitOutcome,
  ScriptExactWaitOutcome,
  ScriptWaitOutcome,
};

export {
  activeCandidateOf,
  sleepBeforeNextPoll,
  waitForCallRecord,
  waitForScriptCallRecord,
  waitForStartedCallRecord,
};
