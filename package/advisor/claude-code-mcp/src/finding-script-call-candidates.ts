/**
 Finds running REPL script candidates for one script tool call across the main
 session files and their direct subagent transcripts.

 @module
 */

import type { AssistantRecord, } from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import type {
  CallingConversationFoundBy,
  CallingConversationFoundIn,
} from './calling-conversation-types.ts';
import { ADVISOR_SCRIPT_TOOL_NAME, } from './running-script-candidates.ts';
import {
  type SessionRootCandidate,
  subagentFilesOfRoot,
} from './session-file-discovery.ts';
import type {
  SearchBoundNote,
  TranscriptRecordReader,
} from './session-file-tail-types.ts';
import { isSubagentTranscriptPath, } from './subagent-conversation.ts';

//region Types

/**
 One located running script candidate: its transcript, script message and
 identifying script details.
 */
type LocatedScriptCandidate = Readonly<{
  /**
   Absolute path of the main or subagent transcript holding the script message.
   */
  readonly transcriptPath: string;
  /**
   Complete assistant record holding the REPL tool_use block.
   */
  readonly endRecord: AssistantRecord;
  /**
   How the candidate was matched.
   */
  readonly foundBy: CallingConversationFoundBy;
  /**
   Which root session file the transcript belongs to.
   */
  readonly foundIn: CallingConversationFoundIn;
  /**
   Tool-call id of the REPL script.
   */
  readonly scriptToolUseId: string;
  /**
   Script text from the REPL tool_use input.
   */
  readonly scriptCode: string;
  /**
   Assistant record timestamp in milliseconds when parseable.
   */
  readonly scriptTimestampMs?: number;
  /**
   Main `call-started` timestamp in milliseconds when parseable.
   */
  readonly callStartedTimestampMs?: number;
}>;

/**
 Outcome of one search pass across all candidate conversations.
 */
type ScriptCandidateSearchOutcome =
  | Readonly<{
    /**
     At least one running script candidate holds the advisor tool name.
     */
    readonly kind: 'found';
    /**
     All candidates found in search order.
     */
    readonly candidates: readonly LocatedScriptCandidate[];
  }>
    | Readonly<{
    /**
     No running script candidate was found yet.
     */
      readonly kind: 'absent';
    /**
     Files whose earlier bytes were not read because the tail search bound was reached.
     */
      readonly boundNotes: readonly SearchBoundNote[];
    }>;

//endregion Types

//region Public API

/**
 Searches all main candidate files and their direct subagent transcripts for
 running REPL scripts whose text names the advisor tool.

 @param candidates - candidate main files, newest modification time first

 @param reader - cached transcript record reader

 @param logger - logger receiving search diagnostics

 @returns located running script candidates or absence with bound notes

 @example
 ```ts
 await findScriptCandidatesAcrossCandidates({ candidates, reader, logger });
 ```
 */
async function findScriptCandidatesAcrossCandidates({
  candidates,
  reader,
  logger,
}: {
  readonly candidates: readonly SessionRootCandidate[];
  readonly reader: TranscriptRecordReader;
  readonly logger: Logger;
},): Promise<ScriptCandidateSearchOutcome> {
  /**
   Located running script candidates in search order.
   */
  const located: LocatedScriptCandidate[] = [];
  /**
   Files whose earlier bytes were not read because the search bound was reached.
   */
  const boundNotes: SearchBoundNote[] = [];
  for (const candidate of candidates) {
    /**
     Subagent files under this root session.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- candidates are searched in order so ambiguous candidates are named deterministically. */
    const subagentFiles = await subagentFilesOfRoot({
      rootPath: candidate.rootPath,
      logger,
    },);
    /**
     Files of this candidate in search order: main first, then subagent files.
     */
    const files = [
      candidate.rootPath,
      ...subagentFiles,
    ];
    for (const transcriptPath of files) {
      /**
       Whether this file is a direct subagent transcript.
       */
      const subagent = isSubagentTranscriptPath({ transcriptPath, },);
      /**
       File scan result for running advisor scripts.
       */
      /* oxlint-disable-next-line eslint/no-await-in-loop -- each file is scanned in order so all candidates are collected. */
      const search = await reader.findScriptCandidates({
        transcriptPath,
        advisorToolName: ADVISOR_SCRIPT_TOOL_NAME,
        requireCallStarted: !subagent,
      },);
      if ((search.kind === 'present') && search.reachedSearchLimit) {
        boundNotes.push({
          transcriptPath,
          searchedBytes: search.searchedBytes,
        },);
      }
      if (search.kind !== 'present') continue;
      for (const scriptCandidate of search.candidates) {
        located.push({
          transcriptPath,
          endRecord: scriptCandidate.scriptRecord,
          foundBy: subagent ? 'running-script' : 'newest-started-call',
          foundIn: candidate.foundIn,
          scriptToolUseId: scriptCandidate.scriptToolUseId,
          scriptCode: scriptCandidate.scriptCode,
          ...(scriptCandidate.scriptTimestampMs === undefined
            ? {}
            : { scriptTimestampMs: scriptCandidate.scriptTimestampMs, }),
          ...(scriptCandidate.callStartedTimestampMs === undefined
            ? {}
            : { callStartedTimestampMs: scriptCandidate.callStartedTimestampMs, }),
        },);
      }
    }
  }
  if (located.length > 0) {
    return {
      kind: 'found',
      candidates: located,
    };
  }
  return {
    kind: 'absent',
    boundNotes,
  };
}

//endregion Public API

export type {
  LocatedScriptCandidate,
  ScriptCandidateSearchOutcome,
};
export { findScriptCandidatesAcrossCandidates, };
