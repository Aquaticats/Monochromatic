/**
 Record-level matching over one Claude Code session file, and metadata reads
 shared by the finder's bounded tail reader.

 @module
 */

import type {
  AssistantRecord,
  KnownSessionRecord,
} from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import {
  hasErrorCode,
  isRecord,
} from '@monochromatic-dev/type-guard-core/ts';
import { stat, } from 'node:fs/promises';

//region Types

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
 Metadata read from one transcript file when it is present.
 */
type FileMetadataPresent = Readonly<{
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
 Metadata read from one transcript file, or absence when it is gone.
 */
type FileMetadataRead =
  | Readonly<{
    /**
     The file is not present now, such as one removed while polling.
     */
    readonly kind: 'absent';
  }>
    | FileMetadataPresent;

//endregion Types

//region Record matching

/**
 Sentinel returned when a record carries no string `session_id` field.
 */
const NO_SESSION_ID_FIELD: unique symbol = Symbol('record carries no string session_id',);

/**
 Reads the string a record carries as its top-level `session_id` field.

 @param record - parsed record object

 @returns the string value when present, else {@link NO_SESSION_ID_FIELD}

 @example
 ```ts
 sessionIdFieldOf({ session_id: 'old' }); // 'old'
 ```
 */
function sessionIdFieldOf({
  record,
}: {
  readonly record: Readonly<Record<string, unknown>>;
},): string | typeof NO_SESSION_ID_FIELD {
  /**
   Raw field before it is known to be a string.
   */
  const value = record.session_id;
  if ((typeof value) === 'string') return value;
  return NO_SESSION_ID_FIELD;
}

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

//endregion Reading

export type {
  AssistantCallMatch,
  FileMetadataPresent,
  FileMetadataRead,
  NewestStartedCall,
};

export {
  NO_SESSION_ID_FIELD,
  assistantRecordHoldsToolCall,
  findAssistantRecordHoldingToolCall,
  newestCallStartedToolUseId,
  readFileMetadata,
  recordNamesSessionId,
  sessionIdFieldOf,
};
