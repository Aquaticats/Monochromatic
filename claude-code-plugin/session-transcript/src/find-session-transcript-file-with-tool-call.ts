/**
 Finding which file of a session holds a given tool-call identifier: the root
 session file first, then every subagent JSONL file under the session's
 `subagents` folder, as the probe records show the layout.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import {
  hasErrorCode,
  isRecord,
} from '@monochromatic-dev/type-guard-core/ts';
import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import { diagnosticLogger, } from './diagnostic-logger.ts';
import { toolUseIdsOfAssistantRecord, } from './conversation-record-reading.ts';
import type { FindSessionTranscriptFileWithToolCallOptions, } from './conversation-types.ts';
import { parseTranscriptLine, } from './parse-transcript-line.ts';
import { readCompleteTranscriptLinesFromEnd, } from './read-complete-lines-from-end.ts';
import type { KnownSessionRecord, } from './record-types.ts';
import {
  SUBAGENTS_FOLDER_NAME,
  TRANSCRIPT_EXTENSION,
  sessionFolderOfTranscript,
} from './session-folder.ts';
import { ToolCallTranscriptFileNotFoundError, } from './tool-call-transcript-file-not-found-error.ts';

/**
 Options with the logger resolved.
 */
type ResolvedFindOptions = Readonly<{
  /**
   Root session JSONL file of the session whose files are searched.
   */
  readonly sessionTranscriptPath: string;
  /**
   Tool call identifier to find.
   */
  readonly toolUseId: string;
  /**
   Logger receiving warnings about unknown kinds and unreadable lines while searching.
   */
  readonly logger: Logger;
}>;

/**
 Reports whether one known record holds a tool-call identifier in a complete
 assistant record's `tool_use` block.

 @param record - known session record

 @param toolUseId - tool call identifier to look for

 @returns whether the record is an assistant record holding the identifier in a call block

 @example
 ```ts
 recordHoldsToolCallId({ record: { type: 'assistant', message: { content: [{ type: 'tool_use', id: 'toolu_1' }] } }, toolUseId: 'toolu_1' }); // true
 ```
 */
function recordHoldsToolCallId({
  record,
  toolUseId,
}: {
  readonly record: KnownSessionRecord;
  readonly toolUseId: string;
},): boolean {
  return toolUseIdsOfAssistantRecord(record,)
    .includes(toolUseId,);
}

/**
 Checks whether one transcript file holds a tool-call identifier.

 @param transcriptPath - file to scan

 @param toolUseId - tool call identifier to look for

 @param logger - logger receiving warnings about unknown kinds and unreadable lines

 @returns whether the file holds the identifier in a complete record

 @example
 ```ts
 await transcriptFileHoldsToolCall({ transcriptPath: '/session.jsonl', toolUseId: 'toolu_1', logger });
 ```
 */
async function transcriptFileHoldsToolCall({
  transcriptPath,
  toolUseId,
  logger,
}: {
  readonly transcriptPath: string;
  readonly toolUseId: string;
  readonly logger: Logger;
},): Promise<boolean> {
  /**
   Mutable match flag set while the file's records stream backwards from its end.
   */
  const match = { found: false, };
  /**
   Counts of unknown record kinds met before the search ended.
   */
  const unknownKindCounts = new Map<string, number>();
  for await (const { line, } of readCompleteTranscriptLinesFromEnd({ transcriptPath, },)) {
    if (line.length === 0) continue;
    /**
     Classified entry of this complete line.
     */
    const entry = parseTranscriptLine({
      line,
      logger,
      warnOnUnknownRecordKind: false,
    },);
    if (entry.kind === 'unknown') {
      unknownKindCounts.set(
        entry.type,
        (unknownKindCounts.get(entry.type,) ?? 0) + 1,
      );
      continue;
    }
    if (entry.kind !== 'known') continue;
    if (recordHoldsToolCallId({
      record: entry.record,
      toolUseId,
    },)) {
      match.found = true;
      break;
    }
  }
  for (const [recordType, count,] of unknownKindCounts) {
    logger.warn(`transcript record kind is unknown: ${recordType} (${count} ${count === 1 ? 'record' : 'records'})`,);
  }
  return match.found;
}

/**
 Lists the subagent JSONL files under a session's `subagents` folder in path order.

 @param sessionTranscriptPath - root session file of the session

 @param logger - logger receiving a caught failure of the folder listing

 @returns subagent file paths, empty when the folder is absent

 @throws the listing failure when it is not absence

 @example
 ```ts
 const files = await subagentTranscriptFiles({ sessionTranscriptPath: '/projects/p/abc.jsonl', logger });
 ```
 */
async function subagentTranscriptFiles({
  sessionTranscriptPath,
  logger,
}: {
  readonly sessionTranscriptPath: string;
  readonly logger: Logger;
},): Promise<readonly string[]> {
  /**
   Folder holding the session's subagent files.
   */
  const subagentsFolder = join(
    sessionFolderOfTranscript({ transcriptPath: sessionTranscriptPath, },),
    SUBAGENTS_FOLDER_NAME,
  );
  try {
    /**
     Entries of the subagents folder.
     */
    const entries = await readdir(
      subagentsFolder,
      { withFileTypes: true, },
    );
    /**
     Subagent JSONL file paths.
     */
    const files: string[] = [];
    for (const entry of entries) {
      if (entry.isFile()
        && entry.name
          .endsWith(TRANSCRIPT_EXTENSION,)) {
        files.push(join(
          subagentsFolder,
          entry.name,
        ),);
      }
    }
    return files.toSorted(function ascending(
      left,
      right,
    ) {
      return left.localeCompare(right,);
    },);
  }
  catch (error: unknown) {
    if (hasErrorCode({
      error,
      code: 'ENOENT',
    },)) {
      logger.debug(`no subagents folder under this session: ${caughtValueText(error,)}`,);
      return [];
    }
    logger.error(`could not list subagent transcripts: ${caughtValueText(error,)}`,);
    throw error;
  }
}

/**
 Finds which file of a session holds a given tool-call identifier.

 It searches the root session file first and then every subagent JSONL file
 under the session's `subagents` folder, returning the first file with a
 complete assistant record whose `tool_use` block holds the identifier. A
 partial trailing line is not read, so it cannot confirm a match.

 @param sessionTranscriptPath - root session JSONL file of the session

 @param toolUseId - tool call identifier to find

 @param logger - logger receiving warnings about unknown kinds and unreadable lines while searching

 @returns path of the first file holding the identifier

 @throws ToolCallTranscriptFileNotFoundError when no searched file holds the identifier

 @example
 ```ts
 const file = await findSessionTranscriptFileWithToolCall({
   sessionTranscriptPath: '/projects/p/abc.jsonl',
   toolUseId: 'toolu_1',
 });
 ```
 */
async function findSessionTranscriptFileWithToolCall({
  sessionTranscriptPath,
  toolUseId,
  logger = diagnosticLogger,
}: FindSessionTranscriptFileWithToolCallOptions,): Promise<string> {
  /**
   Options with the default logger resolved.
   */
  const resolved: ResolvedFindOptions = {
    sessionTranscriptPath,
    toolUseId,
    logger,
  };
  /**
   Logger tagged for this search.
   */
  const log = tagged({
    l: resolved.logger,
    tag: findSessionTranscriptFileWithToolCall.name,
  },);
  /**
   Subagent files of the same session.
   */
  const subagentFiles = await subagentTranscriptFiles({
    sessionTranscriptPath: resolved.sessionTranscriptPath,
    logger: log,
  },);
  /**
   Candidate files in search order: root first, then subagent files.
   */
  const candidates = [
    resolved.sessionTranscriptPath,
    ...subagentFiles,
  ];
  for (const candidate of candidates) {
    /* oxlint-disable-next-line eslint/no-await-in-loop -- candidate files are searched in order so the first match is deterministic. */
    if (await transcriptFileHoldsToolCall({
      transcriptPath: candidate,
      toolUseId: resolved.toolUseId,
      logger: log,
    },)) {
      log.debug(`tool call ${resolved.toolUseId} found in ${candidate}`,);
      return candidate;
    }
  }
  log.warn(`no session or subagent file holds tool call ${resolved.toolUseId}`,);
  throw new ToolCallTranscriptFileNotFoundError({
    toolUseId: resolved.toolUseId,
    sessionTranscriptPath: resolved.sessionTranscriptPath,
  },);
}

export type { ResolvedFindOptions, };

export { findSessionTranscriptFileWithToolCall, };
