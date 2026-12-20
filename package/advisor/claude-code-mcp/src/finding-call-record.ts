/**
 Searching session files for the end record of the calling conversation, in one
 poll over candidate session files.

 @module
 */

import type { AssistantRecord, } from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import type {
  CallingConversationFoundBy,
  CallingConversationFoundIn,
} from './calling-conversation-types.ts';
import {
  type SessionRootCandidate,
  subagentFilesOfRoot,
} from './session-file-discovery.ts';
import {
  findAssistantRecordHoldingToolCall,
  newestCallStartedToolUseId,
  type TranscriptRecordReader,
} from './session-file-records.ts';

//region Constants

/**
 Default milliseconds the finder waits for a call record to appear.

 Shipped limit sized from the probe measurements, as rule `LQM` requires:
 probe two saw the direct call's assistant record absent at 1 ms and present at
 51 ms; probe four saw it absent at 201 ms and present at 1005 ms; probe one
 saw a subagent call's assistant record absent at 54 ms and present at 202 ms;
 probe six saw a script's assistant record already present at 11 ms.
 Five seconds is about five times the largest measured wait of 1005 ms.
 */
export const CALLING_CONVERSATION_WAIT_LIMIT_MS = 5_000;

/**
 Default milliseconds between polls while waiting for a call record, sized from
 the same probe measurements cited beside {@link CALLING_CONVERSATION_WAIT_LIMIT_MS}:
 the earliest measured appearance was 11 ms and the latest was 1005 ms.
 Unchanged files are not reread, so each poll costs directory listings and stats.
 */
export const CALLING_CONVERSATION_POLL_INTERVAL_MS = 25;

//endregion Constants

//region Types

/**
 The file and end record the finder located for the calling conversation.
 */
type LocatedCallRecord = Readonly<{
  /**
   Absolute path of the session or subagent JSONL file holding the call.
   */
  readonly transcriptPath: string;
  /**
   Complete assistant record the conversation ends at.
   */
  readonly endRecord: AssistantRecord;
  /**
   How the call was matched to the end record.
   */
  readonly foundBy: CallingConversationFoundBy;
  /**
   Which root session file was selected.
   */
  readonly foundIn: CallingConversationFoundIn;
}>;

/**
 Outcome of searching one candidate session or all candidates in one poll.
 */
type CallSearchOutcome =
  | Readonly<{
    /**
     A complete assistant record holding the call id was found.
     */
    readonly kind: 'found';
    /**
     The located file and end record.
     */
    readonly location: LocatedCallRecord;
  }>
    | Readonly<{
    /**
     No complete assistant record holding the call id is present yet.
     */
      readonly kind: 'absent';
    }>;

/**
 Outcome of searching one session root file for a script call's newest started call.
 */
type StartedCallOutcome =
  | Readonly<{
    /**
     The newest started call's complete assistant record was found.
     */
    readonly kind: 'found';
    /**
     The located file and end record.
     */
    readonly location: LocatedCallRecord;
  }>
    | Readonly<{
    /**
     No `call-started` record with a tool-call id is present yet.
     */
      readonly kind: 'no-call-started';
    }>
    | Readonly<{
    /**
     The newest started call has no complete assistant record yet.
     */
      readonly kind: 'started-record-absent';
    /**
     Tool-call id of the newest started call.
     */
      readonly startedToolUseId: string;
    }>;

//endregion Types

//region Search in one poll

/**
 Searches one candidate root session file and its subagent files for a complete
 assistant record holding one tool-call id.

 Root file is searched first, then subagent files in name order, matching the
 session-transcript finder's layout.

 @param candidate - root session candidate to search

 @param toolUseId - tool-call id from the request metadata

 @param reader - cached transcript record reader

 @param logger - logger receiving search diagnostics

 @returns located record or absence

 @example
 ```ts
 await findCallRecordInCandidate({ candidate, toolUseId: 'toolu_1', reader, logger });
 ```
 */
async function findCallRecordInCandidate({
  candidate,
  toolUseId,
  reader,
  logger,
}: {
  readonly candidate: SessionRootCandidate;
  readonly toolUseId: string;
  readonly reader: TranscriptRecordReader;
  readonly logger: Logger;
},): Promise<CallSearchOutcome> {
  /**
   Logger tagged for one candidate session search.
   */
  const log = tagged({
    l: logger,
    tag: findCallRecordInCandidate.name,
  },);
  /**
   Subagent files under the candidate's session folder.
   */
  const subagentFiles = await subagentFilesOfRoot({
    rootPath: candidate.rootPath,
    logger: log,
  },);
  /**
   Files in search order: root first, then subagent transcripts.
   */
  const files = [
    candidate.rootPath,
    ...subagentFiles,
  ];
  for (const transcriptPath of files) {
    /**
     Records read from this candidate file.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- candidate files are searched in order so the root file wins over subagent files deterministically. */
    const read = await reader.readRecordFile({ transcriptPath, },);
    if (read.kind === 'absent') continue;
    /**
     Matching assistant record in this file, or absence.
     */
    const match = findAssistantRecordHoldingToolCall({
      records: read.records,
      toolUseId,
    },);
    if (match.kind === 'matched') {
      return {
        kind: 'found',
        location: {
          transcriptPath,
          endRecord: match.record,
          foundBy: 'call-record',
          foundIn: candidate.foundIn,
        },
      };
    }
  }
  return { kind: 'absent', };
}

/**
 Searches candidates in selection order for the first complete assistant record
 holding one tool-call id.

 @param candidates - candidate root files, newest modification time first

 @param toolUseId - tool-call id from the request metadata

 @param reader - cached transcript record reader

 @param logger - logger receiving search diagnostics

 @returns located record or absence after every candidate was searched

 @example
 ```ts
 await findCallRecordAcrossCandidates({ candidates, toolUseId: 'toolu_1', reader, logger });
 ```
 */
async function findCallRecordAcrossCandidates({
  candidates,
  toolUseId,
  reader,
  logger,
}: {
  readonly candidates: readonly SessionRootCandidate[];
  readonly toolUseId: string;
  readonly reader: TranscriptRecordReader;
  readonly logger: Logger;
},): Promise<CallSearchOutcome> {
  for (const candidate of candidates) {
    /**
     Search result for this candidate session.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- candidates are searched newest first so the file written last wins deterministically. */
    const outcome = await findCallRecordInCandidate({
      candidate,
      toolUseId,
      reader,
      logger,
    },);
    if (outcome.kind === 'found') return outcome;
  }
  return { kind: 'absent', };
}

/**
 Searches one root session file for a script call's newest started call and its
 complete assistant record.

 @param candidate - active root session candidate (the file written last)

 @param sessionId - environment's session id, named in diagnostics

 @param reader - cached transcript record reader

 @param logger - logger receiving search diagnostics

 @returns located record, absent started call or absent started record

 @example
 ```ts
 await findStartedCallInCandidate({ candidate, sessionId: 'session-fixture', reader, logger });
 ```
 */
async function findStartedCallInCandidate({
  candidate,
  sessionId,
  reader,
  logger,
}: {
  readonly candidate: SessionRootCandidate;
  readonly sessionId: string;
  readonly reader: TranscriptRecordReader;
  readonly logger: Logger;
},): Promise<StartedCallOutcome> {
  /**
   Logger tagged for one started-call search.
   */
  const log = tagged({
    l: logger,
    tag: findStartedCallInCandidate.name,
  },);
  /**
   Records read from the active root session file.
   */
  const read = await reader.readRecordFile({ transcriptPath: candidate.rootPath, },);
  if (read.kind === 'absent') {
    log.debug(`active session file ${candidate.rootPath} for session ${sessionId} is absent`,);
    return { kind: 'no-call-started', };
  }
  /**
   Newest `call-started` record's tool-call id, or absence.
   */
  const newest = newestCallStartedToolUseId({ records: read.records, },);
  if (newest.kind === 'absent') return { kind: 'no-call-started', };
  /**
   Assistant record holding that started call's id, or absence.
   */
  const match = findAssistantRecordHoldingToolCall({
    records: read.records,
    toolUseId: newest.toolUseId,
  },);
  if (match.kind === 'matched') {
    return {
      kind: 'found',
      location: {
        transcriptPath: candidate.rootPath,
        endRecord: match.record,
        foundBy: 'newest-started-call',
        foundIn: candidate.foundIn,
      },
    };
  }
  return {
    kind: 'started-record-absent',
    startedToolUseId: newest.toolUseId,
  };
}

//endregion Search in one poll

export type {
  CallSearchOutcome,
  LocatedCallRecord,
  StartedCallOutcome,
};

export {
  findCallRecordAcrossCandidates,
  findCallRecordInCandidate,
  findStartedCallInCandidate,
};
