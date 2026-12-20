/**
 Record-level reading and matching over one Claude Code session file, built on
 the session-transcript record layer.

 The reader caches a file's known records by size and modification time so a
 bounded poll over a live session file rereads only files that changed.

 @module
 */

import {
  readSessionTranscript,
  type AssistantRecord,
  type KnownSessionRecord,
} from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import {
  hasErrorCode,
  isRecord,
} from '@monochromatic-dev/type-guard-core/ts';
import { stat, } from 'node:fs/promises';

//region Types

/**
 Result of trying to read one transcript file's records.
 */
type TranscriptReadResult =
  | Readonly<{
    /**
     The file is not present now, such as one removed while polling.
     */
    readonly kind: 'absent';
  }>
    | Readonly<{
    /**
     The file was read and its complete records are available.
     */
      readonly kind: 'present';
    /**
     Known records in file order.
     */
      readonly records: readonly KnownSessionRecord[];
    /**
     Whether any complete record carries the environment's session id as `session_id`.
     */
      readonly namesSessionId: boolean;
    }>;

/**
 Result of looking for an assistant record that holds one tool-call id.
 */
type AssistantCallMatch =
  | Readonly<{
    /**
     A complete assistant record holds the tool-call id.
     */
    readonly kind: 'matched';
    /**
     The matching assistant record.
     */
    readonly record: AssistantRecord;
  }>
    | Readonly<{
    /**
     No complete assistant record holds the tool-call id.
     */
      readonly kind: 'absent';
    }>;

/**
 Result of reading the newest `call-started` record's tool-call id.
 */
type NewestStartedCall =
  | Readonly<{
    /**
     The file holds at least one `call-started` record with a tool-call id.
     */
    readonly kind: 'found';
    /**
     Tool-call id of the newest such record.
     */
    readonly toolUseId: string;
  }>
    | Readonly<{
    /**
     The file holds no `call-started` record with a tool-call id.
     */
      readonly kind: 'absent';
    }>;

/**
 One file's cached record read, keyed by size and modification time.
 */
type CachedTranscriptFile = Readonly<{
  /**
   File size in bytes at the read.
   */
  readonly size: number;
  /**
   Modification time in milliseconds at the read.
   */
  readonly mtimeMs: number;
  /**
   Known records read from the file.
   */
  readonly records: readonly KnownSessionRecord[];
  /**
   Whether a record named the environment's session id.
   */
  readonly namesSessionId: boolean;
}>;

/**
 Metadata read from one transcript file, or absence when it is gone.
 */
type FileMetadataRead =
  | Readonly<{
    /**
     The file is not present now, such as one removed while polling.
     */
    readonly kind: 'absent';
  }>
    | Readonly<{
    /**
     The file is present with its current size and modification time.
     */
      readonly kind: 'present';
    /**
     File size in bytes.
     */
      readonly size: number;
    /**
     Modification time in milliseconds.
     */
      readonly mtimeMs: number;
    }>;

/**
 Cache-backed reader for one finder call.
 */
type TranscriptRecordReader = Readonly<{
  /**
   Read one transcript file, reusing its cached records while it is unchanged.

   @param transcriptPath - file to read

   @returns records and whether the file names the session id, or absence
   */
  readonly readRecordFile: (options: { readonly transcriptPath: string; },) => Promise<TranscriptReadResult>;
}>;

//endregion Types

//region Record matching

/**
 Reports whether a record carries the environment's session id as its top-level
 `session_id` field.

 Probe eight measured that after one clear the file names the cleared id in a
 `derived-from` record and as `session_id`, while after two clears only
 `session_id` still names the calling process's id.

 @param record - parsed record object

 @param sessionId - environment's session id

 @returns whether the record's `session_id` equals {@link sessionId}

 @example
 ```ts
 recordNamesSessionId({ record: { session_id: 'old' }, sessionId: 'old' }); // true
 ```
 */
function recordNamesSessionId({
  record,
  sessionId,
}: {
  readonly record: Readonly<Record<string, unknown>>;
  readonly sessionId: string;
},): boolean {
  return record.session_id === sessionId;
}

/**
 Reports whether one assistant record holds a tool-call id in a `tool_use` or
 `server_tool_use` block.

 @param record - assistant record

 @param toolUseId - tool-call id to look for

 @returns whether a call block carries {@link toolUseId}

 @example
 ```ts
 assistantRecordHoldsToolCall({ record: assistant, toolUseId: 'toolu_1' }); // true
 ```
 */
function assistantRecordHoldsToolCall({
  record,
  toolUseId,
}: {
  readonly record: AssistantRecord;
  readonly toolUseId: string;
},): boolean {
  /**
   Message content before its block-array shape is confirmed.
   */
  const content: unknown = record
    .message
    ?.content;
  if (!Array.isArray(content,)) return false;
  for (const block of content) {
    if (!isRecord(block,)) continue;
    /**
     Block kind and tool-call id, read only after the record shape is confirmed.
     */
    const {
      type,
      id,
    } = block;
    if (((type === 'tool_use') || (type === 'server_tool_use')) && (id === toolUseId)) return true;
  }
  return false;
}

/**
 Finds the first complete assistant record holding one tool-call id.

 A partial trailing line never reaches this helper because the session-transcript
 reader yields complete lines only.

 @param records - known records in file order

 @param toolUseId - tool-call id to look for

 @returns matching assistant record, or absence

 @example
 ```ts
 findAssistantRecordHoldingToolCall({ records, toolUseId: 'toolu_1' });
 ```
 */
function findAssistantRecordHoldingToolCall({
  records,
  toolUseId,
}: {
  readonly records: readonly KnownSessionRecord[];
  readonly toolUseId: string;
},): AssistantCallMatch {
  for (const record of records) {
    if ((record.type === 'assistant') && assistantRecordHoldsToolCall({
      record,
      toolUseId,
    },)) {
      return {
        kind: 'matched',
        record,
      };
    }
  }
  return { kind: 'absent', };
}

/**
 Reads the tool-call id of the newest `call-started` record that carries one.

 @param records - known records in file order

 @returns newest started call's tool-call id, or absence

 @example
 ```ts
 newestCallStartedToolUseId({ records });
 ```
 */
function newestCallStartedToolUseId({ records, }: {
  readonly records: readonly KnownSessionRecord[];
},): NewestStartedCall {
  for (let index = records.length - 1; index >= 0; index -= 1) {
    /**
     Candidate record in reverse file order.
     */
    const record = records[index];
    if (record?.type !== 'call-started') continue;
    /**
     Tool-call id field of this call-started record.
     */
    const { toolUseId } = record;
    if (((typeof toolUseId) === 'string') && (toolUseId.length > 0)) {
      return {
        kind: 'found',
        toolUseId,
      };
    }
  }
  return { kind: 'absent', };
}

//endregion Record matching

//region Reading

/**
 Reads the size and modification time of one file, reporting absence separately.

 @param transcriptPath - file to stat

 @param logger - logger receiving the absence or caught failure

 @returns file metadata, or absence when the file is gone

 @throws the stat failure when it is not absence

 @example
 ```ts
 await readFileMetadata({ transcriptPath: '/session.jsonl', logger });
 ```
 */
async function readFileMetadata({
  transcriptPath,
  logger,
}: {
  readonly transcriptPath: string;
  readonly logger: Logger;
},): Promise<FileMetadataRead> {
  try {
    /**
     File metadata read from the filesystem.
     */
    const metadata = await stat(transcriptPath,);
    return {
      kind: 'present',
      size: metadata.size,
      mtimeMs: metadata.mtimeMs,
    };
  }
  catch (error: unknown) {
    if (hasErrorCode({
      error,
      code: 'ENOENT',
    },)) {
      logger.debug(`transcript file is not present: ${transcriptPath}`,);
      return { kind: 'absent', };
    }
    logger.error(`could not stat transcript file ${transcriptPath}: ${caughtValueText(error,)}`,);
    throw error;
  }
}

/**
 Creates a reader that caches transcript records by file size and modification
 time for the life of one finder call.

 @param sessionId - environment's session id to detect in each record's `session_id`

 @param logger - logger receiving read diagnostics

 @returns reader with one method for reading a transcript file

 @example
 ```ts
 const reader = createTranscriptRecordReader({ sessionId, logger });
 await reader.readRecordFile({ transcriptPath: '/session.jsonl' });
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
   Logger tagged for transcript record reads.
   */
  const log = tagged({
    l: logger,
    tag: createTranscriptRecordReader.name,
  },);
  /**
   Cached record reads keyed by transcript path.
   */
  const cache = new Map<string, CachedTranscriptFile>();

  /**
   Reads one transcript file, returning cached records when size and
   modification time are unchanged.

   @param transcriptPath - file to read

   @returns records and session-id naming, or absence

   @throws the filesystem or record-read failure when it is not absence

   @example
   ```ts
   await reader.readRecordFile({ transcriptPath: '/session.jsonl' });
   ```
   */
  async function readRecordFile({ transcriptPath, }: {
    readonly transcriptPath: string;
  },): Promise<TranscriptReadResult> {
    /**
     Current file metadata or absence.
     */
    const metadata = await readFileMetadata({
      transcriptPath,
      logger: log,
    },);
    if (metadata.kind === 'absent') return { kind: 'absent', };
    /**
     Cached read of this file, when one exists.
     */
    const cached = cache.get(transcriptPath,);
    if ((cached !== undefined)
      && (cached.size === metadata.size)
      && (cached.mtimeMs === metadata.mtimeMs)) {
      return {
        kind: 'present',
        records: cached.records,
        namesSessionId: cached.namesSessionId,
      };
    }
    /**
     Known records collected from the complete lines.
     */
    const records: KnownSessionRecord[] = [];
    /**
     Whether any complete record names the session id, kept mutable while lines stream past.
     */
    const naming = { found: false, };
    await readSessionTranscript({
      transcriptPath,
      logger: log,
      onEntry: function collectRecord(entry,) {
        if (entry.kind === 'known') {
          records.push(entry.record,);
          if ((!naming.found)
            && recordNamesSessionId({
              record: entry.record,
              sessionId,
            },)) {
            naming.found = true;
          }
          return;
        }
        if ((entry.kind === 'unknown')
          && (!naming.found)
          && recordNamesSessionId({
            record: entry.record,
            sessionId,
          },)) {
          naming.found = true;
        }
      },
    },);
    cache.set(
      transcriptPath,
      {
        size: metadata.size,
        mtimeMs: metadata.mtimeMs,
        records,
        namesSessionId: naming.found,
      },
    );
    return {
      kind: 'present',
      records,
      namesSessionId: naming.found,
    };
  }

  return { readRecordFile, };
}

//endregion Reading

export type {
  AssistantCallMatch,
  CachedTranscriptFile,
  FileMetadataRead,
  NewestStartedCall,
  TranscriptReadResult,
  TranscriptRecordReader,
};

export {
  assistantRecordHoldsToolCall,
  createTranscriptRecordReader,
  findAssistantRecordHoldingToolCall,
  newestCallStartedToolUseId,
  readFileMetadata,
  recordNamesSessionId,
};
