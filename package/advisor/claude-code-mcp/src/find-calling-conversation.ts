/**
 Finds the Claude Code session file and end record of the conversation that
 made one MCP tool call, from the session id in the server's environment, the
 project folder, and the tool-call id in the request metadata.

 @module
 */

import type { AssistantRecord, } from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import { CallingConversationFinderError, } from './calling-conversation-error.ts';
import type {
  CallingConversationFoundBy,
  CallingConversationFoundIn,
  FindCallingConversationOptions,
  FoundCallingConversation,
} from './calling-conversation-types.ts';
import { diagnosticLogger, } from './diagnostic-logger.ts';
import {
  CALLING_CONVERSATION_POLL_INTERVAL_MS,
  CALLING_CONVERSATION_WAIT_LIMIT_MS,
  type LocatedCallRecord,
} from './finding-call-record.ts';
import {
  waitForCallRecord,
  waitForScriptCallRecord,
} from './waiting-for-call-record.ts';
import {
  discoverSessionRootCandidates,
  homeFolderOfOption,
  sessionFolderOfProject,
} from './session-file-discovery.ts';
import { CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES, } from './session-file-tail-bounds.ts';
import { createTranscriptRecordReader, } from './session-file-tail-reading.ts';
import type {
  SearchBoundNote,
  TranscriptRecordReader,
} from './session-file-tail-types.ts';
import {
  isSubagentTranscriptPath,
  readSubagentDescription,
} from './subagent-conversation.ts';

//region Constants

/**
 Prefix of a tool-call id a Code Mode script sends instead of the model, as
 probe six measured (`repl_`).
 */
const SCRIPT_CALL_ID_PREFIX = 'repl_';

//endregion Constants

//region Helpers

/**
 Builds the optional `endRecordUuid` field from an end record's own uuid.

 @param endRecord - end record the conversation stops at

 @returns an object holding `endRecordUuid` when the record carries a non-empty string uuid, else an empty object

 @example
 ```ts
 endRecordUuidField({ endRecord: { type: 'assistant', uuid: 'a1' } }); // { endRecordUuid: 'a1' }
 ```
 */
function endRecordUuidField({
  endRecord,
}: {
  readonly endRecord: AssistantRecord;
},): Readonly<{ readonly endRecordUuid?: string; }> {
  /**
   Raw uuid field of the end record.
   */
  const { uuid, } = endRecord;
  if (((typeof uuid) === 'string') && (uuid.length > 0)) return { endRecordUuid: uuid, };
  return {};
}

/**
 Builds the public result from one located call record, naming whether the
 transcript is the main conversation or a subagent and reading a subagent's
 description from its sibling metadata file.

 @param location - located transcript path, end record and how they were found

 @param logger - logger receiving metadata read diagnostics

 @returns public finder result

 @example
 ```ts
 await foundCallingConversationResult({ location, logger });
 ```
 */
async function foundCallingConversationResult({
  location,
  logger,
}: {
  readonly location: LocatedCallRecord;
  readonly logger: Logger;
},): Promise<FoundCallingConversation> {
  /**
   Whether the located transcript is a subagent file.
   */
  const subagent = isSubagentTranscriptPath({ transcriptPath: location.transcriptPath, },);
  /**
   Description recorded beside a subagent transcript, when any.
   */
  const description = subagent
    ? await readSubagentDescription({
      transcriptPath: location.transcriptPath,
      logger,
    },)
    : undefined;
  return {
    transcriptPath: location.transcriptPath,
    endRecord: location.endRecord,
    ...endRecordUuidField({ endRecord: location.endRecord, },),
    foundBy: location.foundBy,
    foundIn: location.foundIn,
    conversationKind: subagent ? 'subagent-conversation' : 'main-conversation',
    ...(description === undefined ? {} : { conversationDescription: description, }),
  };
}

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
 Renders the refusal sentence for files whose tail search stopped at the bound.

 @param notes - files whose earlier bytes were not read

 @returns a sentence naming the bound and each file, or an empty string

 @example
 ```ts
 boundSearchNotesText({ notes: [] }); // ''
 ```
 */
function boundSearchNotesText({
  notes,
}: {
  readonly notes: readonly SearchBoundNote[];
},): string {
  if (notes.length === 0) return '';
  /**
   Files with the bytes read from each end.
   */
  const filesText = notes
    .map(function describeNote(note,) {
      return `${note.transcriptPath} (last ${note.searchedBytes} bytes)`;
    },)
    .join(', ',);
  return ` The tail search stopped at the ${CALLING_CONVERSATION_TAIL_SEARCH_LIMIT_BYTES}-byte bound before the start of ${filesText}, so records earlier in those files were not read.`;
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
 Script calls, whose request id starts `repl_` and is held by no record while
 the call runs, are matched by the newest `call-started` record in the file
 written last and the complete assistant record holding that started call.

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
    logger.debug(`script call ${resolved.toolUseId}; searching main and subagent transcripts for its exact record`,);
    /**
     Wait outcome for exactly one main or subagent transcript holding the script call's record.
     */
    const outcome = await waitForScriptCallRecord({
      candidates,
      toolUseId: resolved.toolUseId,
      reader,
      waitLimitMs: resolved.waitLimitMs,
      pollIntervalMs: resolved.pollIntervalMs,
      logger,
    },);
    if (outcome.kind === 'found') {
      logger.debug(
        `script call ${resolved.toolUseId} found in ${outcome
          .location
          .transcriptPath}`,
      );
      return await foundCallingConversationResult({
        location: outcome.location,
        logger,
      },);
    }
    if (outcome.kind === 'ambiguous') {
      /**
       Paths of every transcript holding the call record.
       */
      const pathsText = outcome
        .locations
        .map(function pathOf(location,): string {
          return location.transcriptPath;
        },)
        .join(', ',);
      logger.warn(`script call ${resolved.toolUseId} is held by more than one transcript: ${pathsText}`,);
      throw new CallingConversationFinderError({
        kind: 'script-call-ambiguous',
        message: `More than one Claude Code conversation transcript holds the script call ${resolved.toolUseId}: ${pathsText}. The finder cannot tell which conversation made this call and will not choose the newest by guess. Call the advisor tool directly from the conversation that needs the review instead of from a script, then call it again.`,
        sessionId: resolved.sessionId,
        projectFolder: resolved.projectFolder,
        toolUseId: resolved.toolUseId,
      },);
    }
    logger.warn(`no main or subagent transcript held script call ${resolved.toolUseId} within ${resolved.waitLimitMs} ms`,);
    throw new CallingConversationFinderError({
      kind: 'script-call-record-not-found',
      message: `While waiting ${resolved.waitLimitMs} ms for the script call ${resolved.toolUseId} from session ${resolved.sessionId}, no complete assistant record holding that id appeared in the main session files ${candidatesText} or their subagent transcripts. A script call's own assistant record can be written later than the call itself, and the finder will not review another conversation by guess. Call the advisor tool directly from the conversation that needs the review instead of from a script, then call it again.${boundSearchNotesText({ notes: outcome.boundNotes, },)}`,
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
    throw new CallingConversationFinderError({
      kind: 'call-record-not-found',
      message: `While waiting ${resolved.waitLimitMs} ms for tool call ${resolved.toolUseId} from session ${resolved.sessionId}, no complete assistant record holding that id appeared. Candidate session files were ${candidatesText}, together with their subagent files.${boundSearchNotesText({ notes: outcome.boundNotes, },)}`,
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
