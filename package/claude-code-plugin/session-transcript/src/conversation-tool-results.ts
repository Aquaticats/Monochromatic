/**
 Resolution and reading of large tool results a session record points at in
 the session's `tool-results` folder.

 The probe records show the session record holding the line
 `Output has been saved to <...>/tool-results/<name>.txt.` in the `tool_result`
 content. Only that probe form is recognized; a result holding another wording
 is kept inline and the README names the open shape.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import {
  hasErrorCode,
  isRecord,
} from '@monochromatic-dev/type-guard-core/ts';
import {
  readFile,
} from 'node:fs/promises';
import {
  isAbsolute,
  relative,
  resolve,
  sep,
} from 'node:path';

import { diagnosticLogger, } from './diagnostic-logger.ts';
import type {
  ConversationSkip,
  MissingToolResultFile,
  ToolResult,
} from './conversation-types.ts';
import { sessionFolderOfTranscript, } from './session-folder.ts';

/**
 Sentinel returned when result text holds no saved-file reference.
 */
const NO_RESULT_FILE_REFERENCE: unique symbol = Symbol('Record content names no saved output file',);

/**
 Sentinel returned when a saved-file reference resolves outside the `tool-results` folder.
 */
const INVALID_RESULT_FILE_PATH: unique symbol = Symbol('Saved result path escapes the tool-results folder',);

/**
 Marker the probe record shows before the saved result file path.
 */
const SAVED_RESULT_MARKER = 'Output has been saved to ' as const;

/**
 Name of the folder that holds large tool result files.
 */
const TOOL_RESULTS_FOLDER_NAME = 'tool-results' as const;

/**
 Trailing punctuation stripped from a path read after {@link SAVED_RESULT_MARKER}.
 */
const TRAILING_PATH_PUNCTUATION = '.,;:)]}`"\'' as const;

/**
 Characters that end a path read after {@link SAVED_RESULT_MARKER}.
 */
const PATH_TERMINATORS = ' \t\r\n"\'`' as const;

/**
 A saved result file path read from result text, or the absence sentinel.
 */
type ResultFileReference = string | typeof NO_RESULT_FILE_REFERENCE;

/**
 A result file path resolved inside the session's `tool-results` folder, or the invalid sentinel.
 */
type ResolvedResultFilePath = string | typeof INVALID_RESULT_FILE_PATH;

/**
 Outcome of resolving and reading a tool result's saved file.
 */
type ToolResultFileRead = Readonly<{
  /**
   Result joined to the tool call message.
   */
  readonly result: ToolResult;
  /**
   Skip the caller must record, present when the file was missing or unreadable.
   */
  readonly skipped?: ConversationSkip;
}>;

/**
 Extracts the saved result file path from a tool result record text.

 @param text - tool result content text of the record

 @returns path substring, or {@link NO_RESULT_FILE_REFERENCE} when the marker is absent

 @example
 ```ts
 extractResultFileReference({ text: 'Output has been saved to /p/s/tool-results/a.txt.' }); // '/p/s/tool-results/a.txt'
 ```
 */
function extractResultFileReference({ text, }: { readonly text: string; },): ResultFileReference {
  /**
   Offset of the saved-result marker inside the text, or -1.
   */
  const markerAt = text.indexOf(SAVED_RESULT_MARKER,);
  if (markerAt === (-1)) return NO_RESULT_FILE_REFERENCE;
  /**
   Text after the marker that begins the path.
   */
  const rest = text.slice(markerAt + SAVED_RESULT_MARKER.length,);
  /**
   Offset where the path ends at whitespace, a quote or the text end.
   */
  const end = { value: rest.length, };
  for (let index = 0; index < rest.length; index += 1) {
    /**
     Character at the scanning offset.
     */
    const character = rest.charAt(index,);
    if (PATH_TERMINATORS.includes(character,)) {
      end.value = index;
      break;
    }
  }
  /**
   Candidate path before trailing punctuation is stripped.
   */
  let candidate = rest.slice(
    0,
    end.value,
  );
  while ((candidate.length > 0)
    && TRAILING_PATH_PUNCTUATION.includes(candidate.slice(-1,),)) {
    candidate = candidate.slice(
      0,
      -1,
    );
  }
  if (candidate.length === 0) return NO_RESULT_FILE_REFERENCE;
  return candidate;
}

/**
 Resolves a saved result file reference inside the session's `tool-results` folder.

 A reference that is relative is taken from the session folder; an absolute
 reference must already sit inside the `tool-results` folder. A reference that
 walks outside the folder is refused.

 @param transcriptPath - root session file or a subagent file

 @param reference - path text read from the result record

 @returns resolved absolute path inside `tool-results`, or {@link INVALID_RESULT_FILE_PATH}

 @example
 ```ts
 resolveResultFilePath({ transcriptPath: '/p/s.jsonl', reference: '/p/s/tool-results/a.txt' }); // '/p/s/tool-results/a.txt'
 ```
 */
function resolveResultFilePath({
  transcriptPath,
  reference,
}: {
  readonly transcriptPath: string;
  readonly reference: string;
},): ResolvedResultFilePath {
  if (reference.includes('\0',)) return INVALID_RESULT_FILE_PATH;
  /**
   Absolute path of the session folder that owns `tool-results`.
   */
  const sessionFolder = sessionFolderOfTranscript({ transcriptPath, },);
  /**
   Absolute path of the `tool-results` folder.
   */
  const toolResultsFolder = resolve(
    sessionFolder,
    TOOL_RESULTS_FOLDER_NAME,
  );
  /**
   Absolute form of the reference path.
   */
  const resolved = isAbsolute(reference,)
    ? resolve(reference,)
    : resolve(
      sessionFolder,
      reference,
    );
  /**
   Path of the candidate relative to the `tool-results` folder.
   */
  const withinFolder = relative(
    toolResultsFolder,
    resolved,
  );
  if ((withinFolder.length === 0)
    || (withinFolder === '..')
    || withinFolder.startsWith(`..${sep}`,)
    || isAbsolute(withinFolder,)) {
    return INVALID_RESULT_FILE_PATH;
  }
  return resolved;
}

/**
 Reports whether a value is a string.

 @param value - value to test

 @returns whether the value is a string

 @example
 ```ts
 isStringValue('x'); // true
 ```
 */
function isStringValue(value: unknown,): value is string {
  return (typeof value) === 'string';
}

/**
 Reads the text a tool result block's content holds, whether string or text blocks.

 @param content - content field of a `tool_result` block

 @returns result text, empty when the content carries none

 @example
 ```ts
 toolResultContentText({ content: 'saved at ...' });
 ```
 */
function toolResultContentText({ content, }: { readonly content: unknown; },): string {
  if ((typeof content) === 'string') return content;
  if (!Array.isArray(content,)) return '';
  /**
   Text pieces collected from text blocks.
   */
  const pieces: string[] = [];
  for (const item of content) {
    if (isRecord(item,) && (isStringValue(item.text,))) pieces.push(item.text,);
  }
  return pieces.join('\n',);
}

/**
 Resolves and reads the saved result file a tool result record points at.

 @param transcriptPath - root session file or a subagent file

 @param reference - saved result file path read from the record

 @param recordText - result text the record itself held, kept when the file is missing

 @param toolUseId - tool call identifier the result block names, when it carried one

 @param logger - logger receiving missing and unreadable file warnings

 @returns joined result and any skip to record

 @example
 ```ts
 await readSavedToolResult({ transcriptPath: '/p/s.jsonl', reference: '/p/s/tool-results/a.txt', recordText: '...' });
 ```
 */
async function readSavedToolResult({
  transcriptPath,
  reference,
  recordText,
  toolUseId,
  logger = diagnosticLogger,
}: {
  readonly transcriptPath: string;
  readonly reference: string;
  readonly recordText: string;
  readonly toolUseId?: string;
  readonly logger?: Logger;
}): Promise<ToolResultFileRead> {
  /**
   Logger tagged for this result read.
   */
  const log = tagged({
    l: logger,
    tag: readSavedToolResult.name,
  },);
  /**
   Resolved path or invalid-path sentinel.
   */
  const resolvedPath = resolveResultFilePath({
    transcriptPath,
    reference,
  },);
  if (resolvedPath === INVALID_RESULT_FILE_PATH) {
    log.warn(`refusing a tool result file reference outside tool-results: ${reference}`,);
    return {
      result: {
        kind: 'missing-file',
        path: reference,
        recordText,
      },
      skipped: {
        reason: 'invalid-tool-result-file-path',
        reference,
        ...(toolUseId === undefined ? {} : { toolUseId, }),
      },
    };
  }
  try {
    /**
     Complete text of the saved result file.
     */
    const text = await readFile(
      resolvedPath,
      'utf8',
    );
    return {
      result: {
        kind: 'file',
        path: resolvedPath,
        text,
      },
    };
  }
  catch (error: unknown) {
    if (hasErrorCode({
      error,
      code: 'ENOENT',
    },)) {
      log.warn(`tool result file is missing: ${resolvedPath}`,);
      return {
        result: {
          kind: 'missing-file',
          path: resolvedPath,
          recordText,
        },
        skipped: {
          reason: 'missing-tool-result-file',
          path: resolvedPath,
          ...(toolUseId === undefined ? {} : { toolUseId, }),
        },
      };
    }
    /**
     Caught failure text of a read that failed for another reason.
     */
    const errorText = caughtValueText(error,);
    log.warn(`tool result file could not be read: ${resolvedPath}: ${errorText}`,);
    /**
     Missing-file result carrying the record text.
     */
    const missingResult: MissingToolResultFile = {
      kind: 'missing-file',
      path: resolvedPath,
      recordText,
    };
    return {
      result: missingResult,
      skipped: {
        reason: 'unreadable-tool-result-file',
        path: resolvedPath,
        errorText,
        ...(toolUseId === undefined ? {} : { toolUseId, }),
      },
    };
  }
}

export type {
  ResolvedResultFilePath,
  ResultFileReference,
  ToolResultFileRead,
};

export {
  INVALID_RESULT_FILE_PATH,
  NO_RESULT_FILE_REFERENCE,
  SAVED_RESULT_MARKER,
  TOOL_RESULTS_FOLDER_NAME,
  extractResultFileReference,
  readSavedToolResult,
  resolveResultFilePath,
  toolResultContentText,
};
