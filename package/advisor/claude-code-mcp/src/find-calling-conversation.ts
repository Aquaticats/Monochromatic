/**
 Finds the Claude Code session file and end record of the conversation that
 made one MCP tool call, from the session id in the server's environment, the
 project folder, and the tool-call id in the request metadata.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';

import { CallingConversationFinderError, } from './calling-conversation-error.ts';
import type {
  CallingConversationFoundBy,
  CallingConversationFoundIn,
  FindCallingConversationOptions,
  FoundCallingConversation,
} from './calling-conversation-types.ts';
import { boundSearchNotesText, } from './find-script-call-conversation.ts';
import { foundCallingConversationResult, } from './found-calling-conversation-result.ts';
import { diagnosticLogger, } from './diagnostic-logger.ts';
import {
  CALLING_CONVERSATION_POLL_INTERVAL_MS,
  CALLING_CONVERSATION_WAIT_LIMIT_MS,
} from './finding-call-record.ts';
import {
  activeCandidateOf,
  waitForCallRecord,
  waitForStartedCallRecord,
} from './waiting-for-call-record.ts';
import {
  discoverSessionRootCandidates,
  homeFolderOfOption,
  sessionFolderOfProject,
} from './session-file-discovery.ts';
import { CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES, } from './session-file-tail-bounds.ts';
import { createTranscriptRecordReader, } from './session-file-tail-reading.ts';
import type {
  TranscriptRecordReader,
} from './session-file-tail-types.ts';

//region Constants

/**
 Prefix of a tool-call id a Code Mode script sends instead of the model, as
 probe six measured (`repl_`).
 */
const SCRIPT_CALL_ID_PREFIX = 'repl_';

//endregion Constants

//region Helpers

/**
 Joins candidate root file paths for a refusal message.

 @param candidates - candidate root files in selection order

 @returns comma-separated root file paths

 @example
 ```ts
 candidateFilesText({ candidates }); // '/projects/p/a.jsonl, /projects/p/b.jsonl'
 ```
 */
function candidateFilesText({
  candidates,
}: {
  readonly candidates: readonly Readonly<{ readonly rootPath: string; }>[];
},): string {
  return candidates
    .map(function rootPathOf(candidate,) {
      return candidate.rootPath;
    },)
    .join(', ',);
}

/**
 Reports whether one finder input string is blank.

 @param value - input string to check

 @returns whether the string holds no non-whitespace character

 @example
 ```ts
 isBlankInput('   '); // true
 ```
 */
function isBlankInput(value: string,): boolean {
  /**
   Input without leading and trailing whitespace.
   */
  const trimmed = value.trim();
  return trimmed.length === 0;
}

/**
 Refuses blank inputs before touching the filesystem.

 @param sessionId - session id from CLAUDE_CODE_SESSION_ID

 @param projectFolder - project folder searched

 @param toolUseId - tool-call id from the request metadata

 @throws CallingConversationFinderError when any required input is blank

 @example
 ```ts
 assertFinderInputs({ sessionId: 's', projectFolder: '/p', toolUseId: 'toolu_1' });
 ```
 */
function assertFinderInputs({
  sessionId,
  projectFolder,
  toolUseId,
}: {
  readonly sessionId: string;
  readonly projectFolder: string;
  readonly toolUseId: string;
},): void {
  if (isBlankInput(sessionId,)) {
    throw new CallingConversationFinderError({
      kind: 'invalid-input',
      message: 'The calling conversation finder needs a non-empty session id from CLAUDE_CODE_SESSION_ID.',
      sessionId,
      projectFolder,
      toolUseId,
    },);
  }
  if (isBlankInput(projectFolder,)) {
    throw new CallingConversationFinderError({
      kind: 'invalid-input',
      message: 'The calling conversation finder needs a non-empty project folder from CLAUDE_PROJECT_DIR or the server working folder.',
      sessionId,
      projectFolder,
      toolUseId,
    },);
  }
  if (isBlankInput(toolUseId,)) {
    throw new CallingConversationFinderError({
      kind: 'invalid-input',
      message: 'The calling conversation finder needs a non-empty tool-call id from the request metadata field claudecode/toolUseId.',
      sessionId,
      projectFolder,
      toolUseId,
    },);
  }
}

//endregion Helpers

//region Public API

/**
 Finds the session file and end record of the conversation that made one tool
 call.

 Direct calls are matched by a complete assistant record holding the request's
 tool-call id, waiting up to the bound for the live session file to receive it.
 Script calls, whose request id starts `repl_`, are matched only by exactly one
 complete assistant record holding that id across the main session files and
 their direct subagent transcripts; ambiguity and absence are refused with the
 reason and the alternative instead of choosing the newest.

 Candidate root files are the file the environment's id names and every file
 in the project's session folder whose records carry that id as `session_id`,
 newest modification time first. A subagent call is found in the subagent file
 under the selected root session's `subagents` folder.

 @param options - session id, project folder, tool-call id and optional home, logger, wait and poll overrides

 @returns the transcript file, its end record and how the finder traced them

 @throws CallingConversationFinderError with a distinct kind for missing session folder, unreadable folder, missing session file, missing call record, missing started call or missing started call record

 @example
 ```ts
 const found = await findCallingConversation({
   sessionId: 'session-fixture',
   projectFolder: '/project',
   toolUseId: 'toolu_fixture',
 });
 console.log(found.transcriptPath, found.endRecord.uuid);
 ```
 */
async function findCallingConversation(
  options: FindCallingConversationOptions,
): Promise<FoundCallingConversation> {
  /**
   Logger tagged for this finder call.
   */
  const logger = tagged({
    l: options.logger ?? diagnosticLogger,
    tag: findCallingConversation.name,
  },);
  /**
   Finder inputs with defaults resolved.
   */
  const resolved = {
    sessionId: options.sessionId,
    projectFolder: options.projectFolder,
    toolUseId: options.toolUseId,
    ...(options.question === undefined ? {} : { question: options.question, }),
    homeFolder: homeFolderOfOption(options.homeFolder === undefined ? {} : { homeFolder: options.homeFolder, },),
    waitLimitMs: options.waitLimitMs ?? CALLING_CONVERSATION_WAIT_LIMIT_MS,
    pollIntervalMs: options.pollIntervalMs ?? CALLING_CONVERSATION_POLL_INTERVAL_MS,
  };
  assertFinderInputs({
    sessionId: resolved.sessionId,
    projectFolder: resolved.projectFolder,
    toolUseId: resolved.toolUseId,
  },);
  /**
   Session folder paths derived from the project folder and home folder.
   */
  const folder = sessionFolderOfProject({
    homeFolder: resolved.homeFolder,
    projectFolder: resolved.projectFolder,
  },);
  logger.debug(
    `looking for session ${resolved.sessionId} in ${folder.sessionFolder} for tool call ${resolved.toolUseId}`,
  );
  /**
   Cache-backed reader for the transcript files this call reads.
   */
  const reader: TranscriptRecordReader = createTranscriptRecordReader({
    sessionId: resolved.sessionId,
    logger,
  },);
  /**
   Discovery result for the project's session folder.
   */
  const discovery = await discoverSessionRootCandidates({
    sessionFolder: folder.sessionFolder,
    sessionId: resolved.sessionId,
    reader,
    logger,
  },);
  if (discovery.kind === 'session-folder-absent') {
    logger.warn(`no session folder at ${discovery.sessionFolder}`,);
    throw new CallingConversationFinderError({
      kind: 'session-folder-not-found',
      message: `No Claude Code session folder was found for project folder ${resolved.projectFolder}. Looked for ${discovery.sessionFolder}, where every character of the project folder that is not a letter or digit becomes a hyphen.`,
      sessionId: resolved.sessionId,
      projectFolder: resolved.projectFolder,
      toolUseId: resolved.toolUseId,
    },);
  }
  if (discovery.kind === 'session-folder-unreadable') {
    logger.warn(`session folder at ${discovery.sessionFolder} could not be listed`,);
    throw new CallingConversationFinderError({
      kind: 'session-folder-unreadable',
      message: `The Claude Code session folder ${discovery.sessionFolder} for project folder ${resolved.projectFolder} could not be read: ${discovery.reason}`,
      sessionId: resolved.sessionId,
      projectFolder: resolved.projectFolder,
      toolUseId: resolved.toolUseId,
    },);
  }
  if (discovery.kind === 'no-session-file') {
    logger.warn(`no session file for session ${resolved.sessionId} in ${discovery.sessionFolder}`,);
    throw new CallingConversationFinderError({
      kind: 'session-file-not-found',
      message: `The session folder ${discovery.sessionFolder} holds no session file named ${resolved.sessionId}.jsonl and no session file whose records carry that id as session_id.`,
      sessionId: resolved.sessionId,
      projectFolder: resolved.projectFolder,
      toolUseId: resolved.toolUseId,
    },);
  }
  if (discovery.kind === 'session-file-search-bound-reached') {
    logger.warn(`session file ${discovery.transcriptPath} reached the tail search bound before its session_id could be decided`,);
    throw new CallingConversationFinderError({
      kind: 'session-file-search-bound-reached',
      message: `The recent Claude Code session file ${discovery.transcriptPath} is larger than the ${CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES}-byte tail search bound: its last ${discovery.searchedBytes} bytes carried no session_id, so the finder could not tell whether it belongs to session ${resolved.sessionId} without reading further back.`,
      sessionId: resolved.sessionId,
      projectFolder: resolved.projectFolder,
      toolUseId: resolved.toolUseId,
    },);
  }
  /**
   Candidate root session files, newest modification time first.
   */
  const { candidates, } = discovery;
  /**
   Candidate root paths named in refusal messages.
   */
  const candidatesText = candidateFilesText({ candidates, },);
  if (resolved
    .toolUseId
    .startsWith(SCRIPT_CALL_ID_PREFIX,)) {
    /**
     Active root session file for a script call: the candidate written last.
     */
    const active = activeCandidateOf({ candidates, },);
    /**
     Wait outcome for the newest started call's assistant record.
     */
    const outcome = await waitForStartedCallRecord({
      candidate: active,
      sessionId: resolved.sessionId,
      reader,
      waitLimitMs: resolved.waitLimitMs,
      pollIntervalMs: resolved.pollIntervalMs,
      logger,
    },);
    if (outcome.kind === 'found') {
      return await foundCallingConversationResult({
        location: outcome.location,
        logger,
      },);
    }
    throw new CallingConversationFinderError({
      kind: 'started-call-not-found',
      message: `While waiting ${String(resolved.waitLimitMs,)} ms for the script call ${resolved.toolUseId} in ${active.rootPath}, no call-started record with a tool-call id appeared. Candidate session files were ${candidatesText}.`,
      sessionId: resolved.sessionId,
      projectFolder: resolved.projectFolder,
      toolUseId: resolved.toolUseId,
    },);
  }
  /**
   Wait outcome for a direct call's own assistant record.
   */
  const outcome = await waitForCallRecord({
    candidates,
    toolUseId: resolved.toolUseId,
    reader,
    waitLimitMs: resolved.waitLimitMs,
    pollIntervalMs: resolved.pollIntervalMs,
    logger,
  },);
  if (outcome.kind === 'timed-out') {
    logger.warn(`no assistant record held tool call ${resolved.toolUseId} within ${resolved.waitLimitMs} ms`,);
    /**
     Sentence naming files whose earlier bytes the tail search bound skipped.
     */
    const boundNotesText = boundSearchNotesText({
      notes: outcome.boundNotes,
      searchLimitBytes: CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES,
    },);
    throw new CallingConversationFinderError({
      kind: 'call-record-not-found',
      message: `While waiting ${String(resolved.waitLimitMs,)} ms for tool call ${resolved.toolUseId} from session ${resolved.sessionId}, no complete assistant record holding that id appeared. Candidate session files were ${candidatesText}, together with their subagent files.${boundNotesText}`,
      sessionId: resolved.sessionId,
      projectFolder: resolved.projectFolder,
      toolUseId: resolved.toolUseId,
    },);
  }
  logger.debug(
    `tool call ${resolved.toolUseId} found in ${outcome
      .location
      .transcriptPath}`,
  );
  return await foundCallingConversationResult({
    location: outcome.location,
    logger,
  },);
}

//endregion Public API

export type {
  CallingConversationFinderErrorKind,
  CallingConversationFoundBy,
  CallingConversationFoundIn,
  CallingConversationKind,
  FindCallingConversationOptions,
  FoundCallingConversation,
} from './calling-conversation-types.ts';
export {
  CallingConversationFinderError,
} from './calling-conversation-error.ts';
export {
  CALLING_CONVERSATION_POLL_INTERVAL_MS,
  CALLING_CONVERSATION_WAIT_LIMIT_MS,
} from './finding-call-record.ts';
export {
  CALLING_CONVERSATION_RECENT_FILE_WINDOW_MS,
  CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES,
  CALLING_CONVERSATION_TAIL_WINDOW_BYTES,
} from './session-file-tail-bounds.ts';
export { findCallingConversation, };
