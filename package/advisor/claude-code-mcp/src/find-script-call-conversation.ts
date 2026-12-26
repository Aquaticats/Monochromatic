/**
 Finds and names the conversation that made one script tool call, refusing when
 no transcript or more than one transcript holds its exact record.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import { CallingConversationFinderError, } from './calling-conversation-error.ts';
import type { FoundCallingConversation, } from './calling-conversation-types.ts';
import { foundCallingConversationResult, } from './found-calling-conversation-result.ts';
import type { SessionRootCandidate, } from './session-file-discovery.ts';
import type { TranscriptRecordReader, } from './session-file-tail-types.ts';
import { waitForScriptCallRecord, } from './waiting-for-call-record.ts';

//region Helpers

/**
 Builds the sentence naming files whose earlier bytes were not read.

 @param notes - files whose earlier bytes were not read

 @returns a sentence naming the bound and each file, or an empty string

 @example
 ```ts
 boundSearchNotesText({ notes: [] }); // ''
 ```
 */
function boundSearchNotesText({
  notes,
  searchLimitBytes,
}: {
  readonly notes: readonly Readonly<{
    readonly transcriptPath: string;
    readonly searchedBytes: number;
  }>[];
  readonly searchLimitBytes: number;
},): string {
  if (notes.length === 0) return '';
  /**
   Files with the bytes read from each end.
   */
  const filesText = notes
    .map(function describeNote(note,) {
      return `${note.transcriptPath} (last ${String(note.searchedBytes,)} bytes)`;
    },)
    .join(', ',);
  return ` The tail search stopped at the ${String(searchLimitBytes,)}-byte bound before the start of ${filesText}, so records earlier in those files were not read.`;
}

//endregion Helpers

//region Public API

/**
 Finds the conversation for one script call by its exact assistant record, or
 refuses with the reason and the alternative.

 @param candidates - candidate main session files, newest modification time first

 @param toolUseId - script call id from request metadata

 @param sessionId - environment session id named in refusals

 @param projectFolder - caller project folder named in refusals

 @param waitLimitMs - maximum milliseconds to wait for a late record

 @param pollIntervalMs - milliseconds between polls

 @param reader - cached transcript record reader

 @param logger - logger receiving wait and refusal diagnostics

 @param candidatesText - candidate root paths already rendered for refusals

 @param searchLimitBytes - tail search bound named beside bound notes

 @returns the public finder result naming the conversation read

 @throws CallingConversationFinderError with `script-call-ambiguous` or `script-call-record-not-found`

 @example
 ```ts
 await findScriptCallingConversation(options);
 ```
 */
async function findScriptCallingConversation({
  candidates,
  toolUseId,
  sessionId,
  projectFolder,
  waitLimitMs,
  pollIntervalMs,
  reader,
  logger,
  candidatesText,
  searchLimitBytes,
}: {
  readonly candidates: readonly SessionRootCandidate[];
  readonly toolUseId: string;
  readonly sessionId: string;
  readonly projectFolder: string;
  readonly waitLimitMs: number;
  readonly pollIntervalMs: number;
  readonly reader: TranscriptRecordReader;
  readonly logger: Logger;
  readonly candidatesText: string;
  readonly searchLimitBytes: number;
},): Promise<FoundCallingConversation> {
  /**
   Logger tagged for the script call lookup.
   */
  const log = tagged({
    l: logger,
    tag: findScriptCallingConversation.name,
  },);
  log.debug(`script call ${toolUseId}; searching main and subagent transcripts for its exact record`,);
  /**
   Wait outcome for exactly one transcript holding the script call's record.
   */
  const outcome = await waitForScriptCallRecord({
    candidates,
    toolUseId,
    reader,
    waitLimitMs,
    pollIntervalMs,
    logger: log,
  },);
  if (outcome.kind === 'found') {
    /**
     Located transcript and end record of the script call.
     */
    const { location, } = outcome;
    log.debug(`script call ${toolUseId} found in ${location.transcriptPath}`,);
    return await foundCallingConversationResult({
      location,
      logger: log,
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
    log.warn(`script call ${toolUseId} is held by more than one transcript: ${pathsText}`,);
    throw new CallingConversationFinderError({
      kind: 'script-call-ambiguous',
      message: `More than one Claude Code conversation transcript holds the script call ${toolUseId}: ${pathsText}. The finder cannot tell which conversation made this call and will not choose the newest by guess. Call the advisor tool directly from the conversation that needs the review instead of from a script, then call it again.`,
      sessionId,
      projectFolder,
      toolUseId,
    },);
  }
  log.warn(`no main or subagent transcript held script call ${toolUseId} within ${waitLimitMs} ms`,);
  /**
   Sentence naming files whose earlier bytes the tail search bound skipped.
   */
  const boundNotesText = boundSearchNotesText({
    notes: outcome.boundNotes,
    searchLimitBytes,
  },);
  throw new CallingConversationFinderError({
    kind: 'script-call-record-not-found',
    message: `While waiting ${String(waitLimitMs,)} ms for the script call ${toolUseId} from session ${sessionId}, no complete assistant record holding that id appeared in the main session files ${candidatesText} or their subagent transcripts. A script call's own assistant record can be written later than the call itself, and the finder will not review another conversation by guess. Call the advisor tool directly from the conversation that needs the review instead of from a script, then call it again.${boundNotesText}`,
    sessionId,
    projectFolder,
    toolUseId,
  },);
}

//endregion Public API

export {
  boundSearchNotesText,
  findScriptCallingConversation,
};
