/**
 Finds and names the conversation running the REPL script that made one script
 tool call, refusing when no running script or more than one could be its
 caller.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import { CallingConversationFinderError, } from './calling-conversation-error.ts';
import type { FoundCallingConversation, } from './calling-conversation-types.ts';
import type { LocatedScriptCandidate, } from './finding-script-call-candidates.ts';
import { foundCallingConversationResult, } from './found-calling-conversation-result.ts';
import type { SessionRootCandidate, } from './session-file-discovery.ts';
import type { TranscriptRecordReader, } from './session-file-tail-types.ts';
import { waitForScriptCallCandidates, } from './waiting-for-call-record.ts';

//region Helpers

/**
 Builds the sentence naming files whose earlier bytes were not read.

 @param notes - files whose earlier bytes were not read

 @param searchLimitBytes - tail search bound named beside bound notes

 @returns a sentence naming the bound and each file, or an empty string

 @example
 ```ts
 boundSearchNotesText({ notes: [], searchLimitBytes: 4194304 }); // ''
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

/**
 Reports whether a script's text literally contains a focus question.

 @param code - script text from the REPL tool input

 @param question - focus question from the tool arguments

 @returns whether the script text contains the question text or its JSON-escaped content

 @example
 ```ts
 scriptContainsQuestion({ code: 'ask("why")', question: 'why' }); // true
 ```
 */
function scriptContainsQuestion({
  code,
  question,
}: {
  readonly code: string;
  readonly question: string;
},): boolean {
  if (code.includes(question,)) return true;
  /**
   JSON encoded question text.
   */
  const jsonText = JSON.stringify(question,);
  /**
   JSON string content without its surrounding quotes.
   */
  const jsonContent = jsonText.slice(
    1,
    -1,
  );
  /**
   Whether escaped content exists.
   */
  const hasJsonContent = jsonContent.length > 0;
  return hasJsonContent && code.includes(jsonContent,);
}

/**
 Renders one candidate in an ambiguity refusal without quoting its script text.

 @param candidate - located running script candidate

 @returns path, script tool-call id and timestamp when known

 @example
 ```ts
 candidateText({ candidate });
 ```
 */
function candidateText({ candidate, }: {
  readonly candidate: LocatedScriptCandidate;
},): string {
  /**
   Timestamp suffix when the script message carries a parseable timestamp.
   */
  const timestampText = candidate.scriptTimestampMs === undefined
    ? ''
    : ` at ${new Date(candidate.scriptTimestampMs,).toISOString()}`;
  return `${candidate.transcriptPath} (script ${candidate.scriptToolUseId}${timestampText})`;
}

//endregion Helpers

//region Public API

/**
 Finds the conversation for one script call from its running REPL script
 candidates, disambiguating by focus question when one stands in exactly one
 script, or refuses with the reason and the alternative.

 @param candidates - candidate main session files, newest modification time first

 @param sessionId - environment session id named in refusals

 @param projectFolder - caller project folder named in refusals

 @param toolUseId - script request id from request metadata

 @param question - optional focus question from tool arguments

 @param serverStartedAtMs - wall-clock milliseconds when the MCP server started

 @param waitLimitMs - maximum milliseconds to wait for a late script message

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
  sessionId,
  projectFolder,
  toolUseId,
  question,
  serverStartedAtMs,
  waitLimitMs,
  pollIntervalMs,
  reader,
  logger,
  candidatesText,
  searchLimitBytes,
}: {
  readonly candidates: readonly SessionRootCandidate[];
  readonly sessionId: string;
  readonly projectFolder: string;
  readonly toolUseId: string;
  readonly question?: string;
  readonly serverStartedAtMs: number;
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
  log.debug(`script call ${toolUseId}; looking for running REPL scripts naming the advisor tool`,);
  /**
   Wait outcome for running script candidates.
   */
  const outcome = await waitForScriptCallCandidates({
    candidates,
    reader,
    waitLimitMs,
    pollIntervalMs,
    logger: log,
  },);
  if (outcome.kind === 'found') {
    /**
     Candidates still possible after applying the focus question when it helps.
     */
    let possible = [...outcome.candidates,];
    if (question !== undefined) {
      /**
       Focus question with outer whitespace removed.
       */
      const trimmedQuestion = question.trim();
      if (trimmedQuestion.length > 0) {
        /**
         Candidates whose script text contains the focus question.
         */
        const matching = possible.filter(function containsQuestion(candidate,) {
          return scriptContainsQuestion({
            code: candidate.scriptCode,
            question,
          },);
        },);
        if (matching.length > 0) possible = matching;
      }
    }
    if (possible.length > 1) {
      /**
       Candidates whose REPL message is not older than the server start, or has no
       parseable timestamp.
       */
      const current = possible.filter(function startedAfterServer(candidate,) {
        return (candidate.scriptTimestampMs === undefined)
          || (candidate.scriptTimestampMs >= serverStartedAtMs);
      },);
      if (current.length > 0) possible = current;
    }
    if (possible.length === 1) {
      /**
       The single chosen running script candidate.
       */
      const [candidate,] = possible;
      if (candidate !== undefined) {
        log.debug(`script call ${toolUseId} chosen from ${candidate.transcriptPath}`,);
        return await foundCallingConversationResult({
          location: {
            transcriptPath: candidate.transcriptPath,
            endRecord: candidate.endRecord,
            foundBy: candidate.foundBy,
            foundIn: candidate.foundIn,
          },
          logger: log,
        },);
      }
    }
    /**
     Candidate descriptions in ambiguity refusal order.
     */
    const candidatesListText = possible
      .map(function describeCandidate(candidate,) {
        return candidateText({ candidate, },);
      },)
      .join('; ',);
    log.warn(`script call ${toolUseId} has ${String(possible.length,)} running script candidates: ${candidatesListText}`,);
    /**
     Server start rendered in the ambiguity refusal.
     */
    const serverStartText = new Date(serverStartedAtMs,).toISOString();
    throw new CallingConversationFinderError({
      kind: 'script-call-ambiguous',
      message: `More than one Claude Code conversation could have made the script call ${toolUseId}: ${candidatesListText}. The finder cannot tell which conversation made this call and will not choose the newest by guess. Scripts whose REPL message started before this server (${serverStartText}) are left out when a newer running script remains, because a script running before the server started is usually not the one calling it now. Pass a focus question that appears in only one running script, or call the advisor tool directly from the conversation that needs the review instead of from a script, then call it again.`,
      sessionId,
      projectFolder,
      toolUseId,
    },);
  }
  log.warn(`no running advisor script candidate appeared within ${waitLimitMs} ms for script call ${toolUseId}`,);
  /**
   Sentence naming files whose earlier bytes the tail search bound skipped.
   */
  const boundNotesText = boundSearchNotesText({
    notes: outcome.boundNotes,
    searchLimitBytes,
  },);
  throw new CallingConversationFinderError({
    kind: 'script-call-record-not-found',
    message: `While waiting ${String(waitLimitMs,)} ms for the script call ${toolUseId} from session ${sessionId}, no complete REPL tool_use assistant message whose script text names the advisor tool appeared in the main session files ${candidatesText} or their subagent transcripts. A running script's message is written before its first tool call starts, and the finder will not review another conversation by guess. Call the advisor tool directly from the conversation that needs the review instead of from a script, then call it again.${boundNotesText}`,
    sessionId,
    projectFolder,
    toolUseId,
  },);
}

//endregion Public API

export {
  boundSearchNotesText,
  findScriptCallingConversation,
  scriptContainsQuestion,
};
