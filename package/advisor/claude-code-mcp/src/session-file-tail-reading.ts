/**
 Bounded reading of a Claude Code session file from its end: membership in the
 calling process, a direct call's assistant record, and a script call's newest
 started call.

 A file changed longer ago than the recent-file window is never opened. A read
 starts with one tail window, grows only while the answer is still absent, and
 stops at the stated search bound rather than reading a multi-gigabyte file.

 @module
 */

import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import { runningScriptCandidatesOfRecords, } from './running-script-candidates.ts';
import {
  findAssistantRecordHoldingToolCall,
  newestCallStartedToolUseId,
  type FileMetadataPresent,
} from './session-file-records.ts';
import {
  CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES,
  CALLING_CONVERSATION_TAIL_WINDOW_BYTES,
  isRecentlyModified,
  nextTailWindowBytes,
} from './session-file-tail-bounds.ts';
import type {
  AssistantCallFileSearch,
  ScriptCandidatesFileSearch,
  SessionIdMembership,
  StartedCallFileSearch,
  TranscriptRecordReader,
} from './session-file-tail-types.ts';
import { createTailWindowReader, } from './session-file-tail-window-reading.ts';

//region Public API

/**
 Reports whether a file's metadata falls inside the recent-file window.

 @param metadata - current file metadata

 @returns whether the file changed no longer ago than the recent-file window

 @example
 ```ts
 isFileRecent({ metadata: { kind: 'present', size: 0, mtimeMs: Date.now() } }); // true
 ```
 */
function isFileRecent({
  metadata,
}: {
  readonly metadata: FileMetadataPresent;
},): boolean {
  return isRecentlyModified({
    mtimeMs: metadata.mtimeMs,
    nowMs: Date.now(),
  },);
}

/**
 Creates a bounded tail reader whose cache reuses each file's window while its
 size and modification time stay unchanged.

 @param sessionId - environment's session id to detect in each record's `session_id`

 @param logger - logger receiving read diagnostics

 @returns reader with membership, direct-call and started-call searches

 @example
 ```ts
 const reader = createTranscriptRecordReader({ sessionId, logger });
 await reader.findAssistantCall({ transcriptPath: '/session.jsonl', toolUseId: 'toolu_1' });
 ```
 */
function createTranscriptRecordReader({
  sessionId,
  logger,
}: {
  readonly sessionId: string;
  readonly logger: Logger;
},): TranscriptRecordReader {
  /**
   Cached tail-window reader for this finder call.
   */
  const tailReader = createTailWindowReader({
    sessionId,
    logger,
  },);

  /**
   Checks whether a recent file belongs to the calling process.

   A record whose `session_id` equals the environment's id decides membership.
   A record whose `session_id` is a different string decides that the file
   belongs to another process when no matching id is in the same read suffix.
   A window with neither goes further back until the whole file or the search
   bound is reached.

   @param transcriptPath - file to check

   @param metadata - current metadata when discovery already read it

   @returns membership decision, stale skip, absence or reached search bound

   @throws the filesystem failure when it is not absence

   @example
   ```ts
   await reader.sessionIdMembership({ transcriptPath: '/session.jsonl' });
   ```
   */
  async function sessionIdMembership({
    transcriptPath,
    metadata,
  }: {
    readonly transcriptPath: string;
    readonly metadata?: FileMetadataPresent;
  },): Promise<SessionIdMembership> {
    /**
     Current file metadata, read when discovery did not supply it.
     */
    const current = metadata ?? await tailReader.presentMetadataOf({ transcriptPath, },);
    if (current.kind === 'absent') return { kind: 'absent', };
    if (!isFileRecent({ metadata: current, },)) return { kind: 'stale', };
    /**
     Tail size requested for the next expansion step.
     */
    const state = { requestedBytes: CALLING_CONVERSATION_TAIL_WINDOW_BYTES, };
    for (;;) {
      /**
       Window read for this expansion step.
       */
      /* oxlint-disable-next-line eslint/no-await-in-loop -- each window grows only after the previous suffix lacked a deciding record. */
      const tail = await tailReader.readTailWindow({
        transcriptPath,
        metadata: current,
        requestedBytes: state.requestedBytes,
      },);
      if (tail.kind === 'absent') return { kind: 'absent', };
      if (tail.namesSessionId) {
        return {
          kind: 'present',
          names: true,
          coveredWholeFile: tail.coveredWholeFile,
          reachedSearchLimit: false,
          searchedBytes: tail.windowBytes,
        };
      }
      if (tail.namesOtherSessionId) {
        return {
          kind: 'present',
          names: false,
          coveredWholeFile: tail.coveredWholeFile,
          reachedSearchLimit: false,
          searchedBytes: tail.windowBytes,
        };
      }
      if (tail.coveredWholeFile) {
        return {
          kind: 'present',
          names: false,
          coveredWholeFile: true,
          reachedSearchLimit: false,
          searchedBytes: tail.windowBytes,
        };
      }
      if (tail.windowBytes >= CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES) {
        return {
          kind: 'present',
          names: false,
          coveredWholeFile: false,
          reachedSearchLimit: true,
          searchedBytes: tail.windowBytes,
        };
      }
      state.requestedBytes = nextTailWindowBytes({
        size: current.size,
        currentBytes: tail.windowBytes,
      },);
    }
  }

  /**
   Searches a recent file from its end for a complete assistant record holding
   one tool-call id, growing the window only while the record is absent.

   @param transcriptPath - file to search

   @param toolUseId - tool-call id to look for

   @returns matching record, absence, stale skip, or a bounded miss

   @throws the filesystem failure when it is not absence

   @example
   ```ts
   await reader.findAssistantCall({ transcriptPath: '/session.jsonl', toolUseId: 'toolu_1' });
   ```
   */
  async function findAssistantCall({
    transcriptPath,
    toolUseId,
  }: {
    readonly transcriptPath: string;
    readonly toolUseId: string;
  },): Promise<AssistantCallFileSearch> {
    /**
     Current file metadata or absence.
     */
    const current = await tailReader.presentMetadataOf({ transcriptPath, },);
    if (current.kind === 'absent') return { kind: 'absent', };
    if (!isFileRecent({ metadata: current, },)) return { kind: 'stale', };
    /**
     Tail size requested for the next expansion step.
     */
    const state = { requestedBytes: CALLING_CONVERSATION_TAIL_WINDOW_BYTES, };
    for (;;) {
      /**
       Window read for this expansion step.
       */
      /* oxlint-disable-next-line eslint/no-await-in-loop -- each window grows only after the previous suffix lacked the call record. */
      const tail = await tailReader.readTailWindow({
        transcriptPath,
        metadata: current,
        requestedBytes: state.requestedBytes,
      },);
      if (tail.kind === 'absent') return { kind: 'absent', };
      /**
       Matching assistant record in this window, or absence.
       */
      const match = findAssistantRecordHoldingToolCall({
        records: tail.records,
        toolUseId,
      },);
      if (match.kind === 'matched') {
        return {
          kind: 'found',
          record: match.record,
          searchedBytes: tail.windowBytes,
        };
      }
      if (tail.coveredWholeFile) {
        return {
          kind: 'not-found',
          coveredWholeFile: true,
          reachedSearchLimit: false,
          searchedBytes: tail.windowBytes,
        };
      }
      if (tail.windowBytes >= CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES) {
        return {
          kind: 'not-found',
          coveredWholeFile: false,
          reachedSearchLimit: true,
          searchedBytes: tail.windowBytes,
        };
      }
      state.requestedBytes = nextTailWindowBytes({
        size: current.size,
        currentBytes: tail.windowBytes,
      },);
    }
  }

  /**
   Searches a recent file from its end for its newest `call-started` record and
   the complete assistant record holding that started call's id.

   @param transcriptPath - file to search

   @returns both records, absence, stale skip, or a bounded miss

   @throws the filesystem failure when it is not absence

   @example
   ```ts
   await reader.findStartedCall({ transcriptPath: '/session.jsonl' });
   ```
   */
  async function findStartedCall({
    transcriptPath,
  }: {
    readonly transcriptPath: string;
  },): Promise<StartedCallFileSearch> {
    /**
     Current file metadata or absence.
     */
    const current = await tailReader.presentMetadataOf({ transcriptPath, },);
    if (current.kind === 'absent') return { kind: 'absent', };
    if (!isFileRecent({ metadata: current, },)) return { kind: 'stale', };
    /**
     Expansion state: newest started call id seen and tail size to request next.
     */
    const state: {
      startedToolUseId?: string;
      requestedBytes: number;
    } = { requestedBytes: CALLING_CONVERSATION_TAIL_WINDOW_BYTES, };
    for (;;) {
      /**
       Window read for this expansion step.
       */
      /* oxlint-disable-next-line eslint/no-await-in-loop -- each window grows only after the previous suffix lacked the started call or its record. */
      const tail = await tailReader.readTailWindow({
        transcriptPath,
        metadata: current,
        requestedBytes: state.requestedBytes,
      },);
      if (tail.kind === 'absent') return { kind: 'absent', };
      if (state.startedToolUseId === undefined) {
        /**
         Newest started call in this window, or absence.
         */
        const newest = newestCallStartedToolUseId({ records: tail.records, },);
        if (newest.kind === 'found') state.startedToolUseId = newest.toolUseId;
      }
      if (state.startedToolUseId !== undefined) {
        /**
         Assistant record holding the newest started call, or absence.
         */
        const match = findAssistantRecordHoldingToolCall({
          records: tail.records,
          toolUseId: state.startedToolUseId,
        },);
        if (match.kind === 'matched') {
          return {
            kind: 'found',
            record: match.record,
            startedToolUseId: state.startedToolUseId,
            searchedBytes: tail.windowBytes,
          };
        }
      }
      if (tail.coveredWholeFile) {
        return (state.startedToolUseId === undefined)
          ? {
            kind: 'no-call-started',
            coveredWholeFile: true,
            reachedSearchLimit: false,
            searchedBytes: tail.windowBytes,
          }
          : {
            kind: 'started-record-absent',
            startedToolUseId: state.startedToolUseId,
            coveredWholeFile: true,
            reachedSearchLimit: false,
            searchedBytes: tail.windowBytes,
          };
      }
      if (tail.windowBytes >= CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES) {
        return (state.startedToolUseId === undefined)
          ? {
            kind: 'no-call-started',
            coveredWholeFile: false,
            reachedSearchLimit: true,
            searchedBytes: tail.windowBytes,
          }
          : {
            kind: 'started-record-absent',
            startedToolUseId: state.startedToolUseId,
            coveredWholeFile: false,
            reachedSearchLimit: true,
            searchedBytes: tail.windowBytes,
          };
      }
      state.requestedBytes = nextTailWindowBytes({
        size: current.size,
        currentBytes: tail.windowBytes,
      },);
    }
  }

  /**
   Scans a recent file from its end for running REPL scripts whose text names
   the advisor tool, growing the window only while none is found.

   @param transcriptPath - file to search

   @param advisorToolName - MCP tool name the script text must contain

   @param requireCallStarted - whether a matching `call-started` record is required

   @returns running candidates, absence, stale skip, or a bounded miss

   @example
   ```ts
   await reader.findScriptCandidates({ transcriptPath: '/session.jsonl', advisorToolName: 'mcp__advisor__advisor', requireCallStarted: false });
   ```
   */
  async function findScriptCandidates({
    transcriptPath,
    advisorToolName,
    requireCallStarted,
  }: {
    readonly transcriptPath: string;
    readonly advisorToolName: string;
    readonly requireCallStarted: boolean;
  },): Promise<ScriptCandidatesFileSearch> {
    /**
     Current file metadata or absence.
     */
    const current = await tailReader.presentMetadataOf({ transcriptPath, },);
    if (current.kind === 'absent') return { kind: 'absent', };
    if (!isFileRecent({ metadata: current, },)) return { kind: 'stale', };
    /**
     Tail size requested for the next expansion step.
     */
    const state = { requestedBytes: CALLING_CONVERSATION_TAIL_WINDOW_BYTES, };
    for (;;) {
      /**
       Window read for this expansion step.
       */
      /* oxlint-disable-next-line eslint/no-await-in-loop -- each window grows only after the previous suffix lacked a running script. */
      const tail = await tailReader.readTailWindow({
        transcriptPath,
        metadata: current,
        requestedBytes: state.requestedBytes,
      },);
      if (tail.kind === 'absent') return { kind: 'absent', };
      /**
       Running script candidates found in this window.
       */
      const scan = runningScriptCandidatesOfRecords({
        records: tail.records,
        advisorToolName,
        requireCallStarted,
      },);
      /**
       Candidates found in this window.
       */
      const { candidates, } = scan;
      if (candidates.length > 0) {
        return {
          kind: 'present',
          candidates,
          coveredWholeFile: tail.coveredWholeFile,
          reachedSearchLimit: false,
          searchedBytes: tail.windowBytes,
        };
      }
      if (tail.coveredWholeFile) {
        return {
          kind: 'present',
          candidates: [],
          coveredWholeFile: true,
          reachedSearchLimit: false,
          searchedBytes: tail.windowBytes,
        };
      }
      if (tail.windowBytes >= CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES) {
        return {
          kind: 'present',
          candidates: [],
          coveredWholeFile: false,
          reachedSearchLimit: true,
          searchedBytes: tail.windowBytes,
        };
      }
      state.requestedBytes = nextTailWindowBytes({
        size: current.size,
        currentBytes: tail.windowBytes,
      },);
    }
  }

  return {
    sessionIdMembership,
    findAssistantCall,
    findStartedCall,
    findScriptCandidates,
  };
}

//endregion Public API

export { createTranscriptRecordReader, };
