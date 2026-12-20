/**
 Reading of what the worker's context holds now from one Claude Code session
 file: the conversation ending at a named or newest record, walked back to the
 start or the latest compaction boundary, with preserved compaction records,
 record-derived message provenance, messages in conversation order and every
 skip reported with its reason.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import { selectConversationChain, } from './conversation-chain.ts';
import { buildConversationMessages, } from './conversation-messages.ts';
import { loadConversationRecordsFromEnd, } from './read-conversation-records-from-end.ts';
import type {
  ConversationReadResult,
  ReadConversationContextOptions,
} from './conversation-types.ts';
import { diagnosticLogger, } from './diagnostic-logger.ts';

/**
 Options for reading the worker's context, with the logger resolved.
 */
type ResolvedReadConversationContextOptions = Readonly<{
  /**
   Root session JSONL file or a subagent's own JSONL file under `subagents`.
   */
  readonly transcriptPath: string;
  /**
   Identifier of the record the conversation ends at; the newest record with a uuid is used when absent.
   */
  readonly endRecordUuid?: string;
  /**
   Logger receiving warnings about unknown kinds, unreadable lines and missing result files.
   */
  readonly logger: Logger;
}>;

/**
 Reads the conversation a Claude Code session file holds up to one end record.

 The walk starts at `endRecordUuid`, or the newest record carrying a uuid when
 it is absent, and follows parent links back to the start or the latest
 compaction boundary, whichever comes first. At a compaction boundary, the
 records its `compactMetadata.preservedMessages.uuids` list names join the
 context in file order between the summary and the records after it. A tool
 result in the session's `tool-results` folder is read in full. Calls a script
 made and their results are left out. Unknown record kinds, unreadable lines,
 missing preserved records, missing parent records, parent loops, missing
 result files and unsupported content blocks are skipped and reported.

 @param transcriptPath - root session file or a subagent's own file under `subagents`

 @param endRecordUuid - identifier of the record the conversation ends at

 @param logger - logger receiving warnings about unknown kinds, unreadable lines and missing result files

 @returns messages in conversation order with skips and record-layer counts

 @throws ConversationEndRecordNotFoundError when `endRecordUuid` names no record in the file

 @example
 ```ts
 const read = await readConversationContext({
   transcriptPath: '/path/to/session.jsonl',
   endRecordUuid: 'assistant-uuid-1',
 });
 read.messages; // ordered list of messages
 ```
 */
function readConversationContext({
  transcriptPath,
  endRecordUuid,
  logger = diagnosticLogger,
}: ReadConversationContextOptions,): Promise<ConversationReadResult> {
  /**
   Options with the default logger resolved.
   */
  const resolved: ResolvedReadConversationContextOptions = {
    transcriptPath,
    logger,
    ...(endRecordUuid === undefined ? {} : { endRecordUuid, }),
  };
  return readConversationWithResolvedOptions(resolved,);
}

/**
 Reads the conversation with options whose logger is already resolved.

 @param transcriptPath - session file to read

 @param endRecordUuid - optional named end record

 @param logger - logger receiving warnings about skips

 @returns messages in conversation order with skips and record-layer counts

 @example
 ```ts
 await readConversationWithResolvedOptions({ transcriptPath: '/session.jsonl', logger });
 ```
 */
async function readConversationWithResolvedOptions({
  transcriptPath,
  endRecordUuid,
  logger,
}: ResolvedReadConversationContextOptions,): Promise<ConversationReadResult> {
  /**
   Logger tagged for this conversation read.
   */
  const log = tagged({
    l: logger,
    tag: readConversationContext.name,
  },);
  log.debug(`reading conversation context from ${transcriptPath}`,);
  /**
   Known records and record-layer skips of the session file.
   */
  const read = await loadConversationRecordsFromEnd({
    transcriptPath,
    ...(endRecordUuid === undefined ? {} : { endRecordUuid, }),
    logger: log,
  },);
  /**
   Selected conversation records with parent-link skips.
   */
  const chain = selectConversationChain({
    transcriptPath,
    records: read.records,
    ...(endRecordUuid === undefined ? {} : { endRecordUuid, }),
    skipped: read.skipped,
    logger: log,
  },);
  /**
   Messages and message-build skips of the selected chain.
   */
  const built = await buildConversationMessages({
    transcriptPath,
    records: chain.records,
    logger: log,
  },);
  log.debug(`read ${built.messages
    .length} messages and ${chain.skipped
      .length
      + built.skipped
        .length} skips`,);
  return {
    messages: built.messages,
    skipped: [
      ...chain.skipped,
      ...built.skipped,
    ],
    unknownKindCounts: read.unknownKindCounts,
    unreadableLineCount: read.unreadableLineCount,
    nonConversationKindCounts: read.nonConversationKindCounts,
    readByteRange: read.readByteRange,
  };
}

export type { ResolvedReadConversationContextOptions, };

export { readConversationContext, };
