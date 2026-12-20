/**
 Reading of one session file into known records and the record helpers the
 conversation layer shares: uuid and parent lookup, compact-boundary detection
 and tool call and result identifiers from content blocks.

 @module
 */

import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { diagnosticLogger, } from './diagnostic-logger.ts';
import type { ConversationSkip, } from './conversation-types.ts';
import type {
  KnownSessionRecord,
  SessionContentBlock,
  SessionMessage,
} from './record-types.ts';
import { readSessionTranscript, } from './read-session-transcript.ts';

/**
 Sentinel returned when a record carries no usable uuid.
 */
const NO_RECORD_UUID: unique symbol = Symbol('Session record carries no uuid field',);

/**
 Sentinel returned when a record carries no parent link.
 */
const NO_PARENT_UUID: unique symbol = Symbol('Session record carries no parent link',);

/**
 Sentinel returned when a record kind carries no message body.
 */
const NO_MESSAGE: unique symbol = Symbol('Record kind carries no message body',);

/**
 A record's uuid, or {@link NO_RECORD_UUID} when it has none.
 */
type RecordUuid = string | typeof NO_RECORD_UUID;

/**
 A record's parent link, or {@link NO_PARENT_UUID} when it has none.
 */
type RecordParentUuid = string | typeof NO_PARENT_UUID;

/**
 Known records read from one file with the skips the record layer reported.
 */
type SessionRecordsRead = Readonly<{
  /**
   Records in file order.
   */
  readonly records: readonly KnownSessionRecord[];
  /**
   Counts of unknown record kinds by raw type string.
   */
  readonly unknownKindCounts: ReadonlyMap<string, number>;
  /**
   Count of complete lines that were not session records.
   */
  readonly unreadableLineCount: number;
  /**
   Skips the record layer reported, in summary order.
   */
  readonly skipped: readonly ConversationSkip[];
}>;

/**
 Reads one session file's known records and carries the record layer's counts and skips.

 @param transcriptPath - root session JSONL file or a subagent's own JSONL file

 @param logger - logger receiving warnings about unknown kinds and unreadable lines

 @returns known records in file order with unknown-kind and unreadable-line counts

 @example
 ```ts
 const read = await loadSessionRecords({ transcriptPath: '/session.jsonl' });
 ```
 */
async function loadSessionRecords({
  transcriptPath,
  logger = diagnosticLogger,
}: {
  readonly transcriptPath: string;
  readonly logger?: Logger;
}): Promise<SessionRecordsRead> {
  /**
   Known records collected in file order.
   */
  const records: KnownSessionRecord[] = [];
  /**
   Summary of the record-layer read.
   */
  const summary = await readSessionTranscript({
    transcriptPath,
    logger,
    onEntry: function collect(entry,) {
      if (entry.kind === 'known') records.push(entry.record,);
    },
  },);
  /**
   Skips the record layer reported.
   */
  const skipped: ConversationSkip[] = [];
  for (const [recordType, count,] of summary.unknownKindCounts) {
    skipped.push({
      reason: 'unknown-record-kind',
      recordType,
      count,
    },);
  }
  if (summary.unreadableLineCount > 0) {
    skipped.push({
      reason: 'unreadable-line',
      count: summary.unreadableLineCount,
    },);
  }
  return {
    records,
    unknownKindCounts: summary.unknownKindCounts,
    unreadableLineCount: summary.unreadableLineCount,
    skipped,
  };
}

/**
 Reads the uuid field of a record, refusing empty and non-string values.

 @param record - known session record

 @returns uuid string, or {@link NO_RECORD_UUID}

 @example
 ```ts
 recordUuidOf({ record: { type: 'user', uuid: 'u1' } }); // 'u1'
 ```
 */
function recordUuidOf({ record, }: { readonly record: KnownSessionRecord; },): RecordUuid {
  /**
   Raw uuid field, unknown until its string shape is checked.
   */
  const value: unknown = (record as Readonly<Record<string, unknown>>).uuid;
  if (((typeof value) === 'string') && (value.length > 0)) return value;
  return NO_RECORD_UUID;
}

/**
 Reads the parent link of a record, refusing empty and non-string values.

 @param record - known session record

 @returns parent uuid string, or {@link NO_PARENT_UUID}

 @example
 ```ts
 recordParentUuidOf({ record: { type: 'user', parentUuid: 'u0' } }); // 'u0'
 ```
 */
function recordParentUuidOf({ record, }: { readonly record: KnownSessionRecord; },): RecordParentUuid {
  /**
   Raw parentUuid field, unknown until its string shape is checked.
   */
  const value: unknown = (record as Readonly<Record<string, unknown>>).parentUuid;
  if (((typeof value) === 'string') && (value.length > 0)) return value;
  return NO_PARENT_UUID;
}

/**
 Reports whether a record is the system marker of a compaction boundary.

 @param record - known session record

 @returns whether the record is a `compact_boundary` system record

 @example
 ```ts
 isCompactBoundaryRecord({ type: 'system', subtype: 'compact_boundary' }); // true
 ```
 */
function isCompactBoundaryRecord(record: KnownSessionRecord,): boolean {
  return (record.type === 'system') && (record.subtype === 'compact_boundary');
}

/**
 Reads the preserved message identifiers a compact boundary record names.

 Only the `uuids` list of `compactMetadata.preservedMessages` is read; a
 boundary without that list names none.

 @param record - known session record

 @returns preserved record identifiers in list order

 @example
 ```ts
 compactBoundaryPreservedUuidsOf({ type: 'system', subtype: 'compact_boundary', compactMetadata: { preservedMessages: { uuids: ['u1'] } } }); // ['u1']
 ```
 */
function compactBoundaryPreservedUuidsOf(record: KnownSessionRecord,): readonly string[] {
  if (!isCompactBoundaryRecord(record,)) return [];
  /**
   Compaction metadata of the boundary record, unknown until checked.
   */
  const metadata: unknown = (record as Readonly<Record<string, unknown>>).compactMetadata;
  if (!isRecord(metadata,)) return [];
  /**
   Preserved message descriptor, unknown until checked.
   */
  const preserved: unknown = metadata.preservedMessages;
  if (!isRecord(preserved,)) return [];
  /**
   Preserved identifier list, unknown until checked.
   */
  const { uuids, } = preserved;
  if (!Array.isArray(uuids,)) return [];
  /**
   Usable preserved identifiers in list order.
   */
  const ids: string[] = [];
  for (const value of uuids) {
    if (((typeof value) === 'string') && (value.length > 0)) ids.push(value,);
  }
  return ids;
}

/**
 Reports whether a user record carries the compaction summary flag.

 @param record - known session record

 @returns whether the record is a compact summary user record

 @example
 ```ts
 isCompactSummaryRecord({ type: 'user', isCompactSummary: true }); // true
 ```
 */
function isCompactSummaryRecord(record: KnownSessionRecord,): boolean {
  return (record.type === 'user') && (record.isCompactSummary === true);
}

/**
 Reads the message body of a record when it carries one.

 @param record - known session record

 @returns message object, or {@link NO_MESSAGE} when the record kind carries none

 @example
 ```ts
 messageOfRecord({ record: { type: 'user', message: { content: 'hi' } } });
 ```
 */
function messageOfRecord(record: KnownSessionRecord,): SessionMessage | typeof NO_MESSAGE {
  if ((record.type === 'user') || (record.type === 'assistant')) {
    return record.message ?? NO_MESSAGE;
  }
  return NO_MESSAGE;
}

/**
 Reads the content blocks of a message when its content is an array.

 @param message - message body of a record

 @returns content blocks, empty when content is a string or absent

 @example
 ```ts
 blocksOfMessage({ content: [{ type: 'text', text: 'hi' }] });
 ```
 */
function blocksOfMessage(message: SessionMessage,): readonly SessionContentBlock[] {
  /**
   Content of the message, unknown until its array shape is checked.
   */
  const { content, } = message;
  if (!Array.isArray(content,)) return [];
  return content as readonly SessionContentBlock[];
}

/**
 Collects the tool use identifiers an assistant record's `tool_use` blocks carry.

 @param record - known session record

 @returns tool use identifiers in block order

 @example
 ```ts
 toolUseIdsOfAssistantRecord({ type: 'assistant', message: { content: [{ type: 'tool_use', id: 'toolu_1' }] } });
 ```
 */
function toolUseIdsOfAssistantRecord(record: KnownSessionRecord,): readonly string[] {
  if (record.type !== 'assistant') return [];
  /**
   Message body of the assistant record.
   */
  const message = messageOfRecord(record,);
  if (message === NO_MESSAGE) return [];
  /**
   Tool use identifiers collected from `tool_use` and `server_tool_use` blocks.
   */
  const ids: string[] = [];
  for (const block of blocksOfMessage(message,)) {
    if (((block.type === 'tool_use') || (block.type === 'server_tool_use')) && ((typeof block.id) === 'string')
      && (block.id
        .length
        > 0)) {
      ids.push(block.id,);
    }
  }
  return ids;
}

/**
 Collects the tool use identifiers a user record's `tool_result` blocks answer.

 @param record - known session record

 @returns answered tool use identifiers in block order

 @example
 ```ts
 toolResultIdsOfUserRecord({ type: 'user', message: { content: [{ type: 'tool_result', tool_use_id: 'toolu_1' }] } });
 ```
 */
function toolResultIdsOfUserRecord(record: KnownSessionRecord,): readonly string[] {
  if (record.type !== 'user') return [];
  /**
   Message body of the user record.
   */
  const message = messageOfRecord(record,);
  if (message === NO_MESSAGE) return [];
  /**
   Tool use identifiers collected from `tool_result` blocks.
   */
  const ids: string[] = [];
  for (const block of blocksOfMessage(message,)) {
    if ((block.type === 'tool_result')
      && ((typeof block.tool_use_id) === 'string')
      && (block.tool_use_id
        .length
        > 0)) {
      ids.push(block.tool_use_id,);
    }
  }
  return ids;
}

export type {
  RecordParentUuid,
  RecordUuid,
  SessionRecordsRead,
};

export {
  NO_MESSAGE,
  NO_PARENT_UUID,
  NO_RECORD_UUID,
  blocksOfMessage,
  compactBoundaryPreservedUuidsOf,
  isCompactBoundaryRecord,
  isCompactSummaryRecord,
  loadSessionRecords,
  messageOfRecord,
  recordParentUuidOf,
  recordUuidOf,
  toolResultIdsOfUserRecord,
  toolUseIdsOfAssistantRecord,
};
