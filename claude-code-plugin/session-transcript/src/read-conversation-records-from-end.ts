/**
 Reading the records a conversation needs by walking a session file backwards
 from its end: the chain ending at the newest or named record, the latest
 compaction boundary that closes the chain, the records that boundary names as
 kept and the tool result records that may join a call on the chain. Records
 that cannot take part in a conversation are counted and dropped as read.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import type {
  ConversationReadByteRange,
  ConversationSkip,
} from './conversation-types.ts';
import { diagnosticLogger, } from './diagnostic-logger.ts';
import { parseTranscriptLine, } from './parse-transcript-line.ts';
import {
  NO_NAMED_END_RECORD,
  NO_PENDING_PARENT_UUID,
  handleConversationRecord,
  isConversationRecordKind,
  type ScanState,
} from './conversation-backward-scan.ts';
import { readCompleteTranscriptLinesFromEnd, } from './read-complete-lines-from-end.ts';
import type { KnownSessionRecord, } from './record-types.ts';

/**
 Records a backward read returned for the conversation layer.
 */
type ConversationRecordsFromEndRead = Readonly<{
  /**
   Retained records in file order.
   */
  readonly records: readonly KnownSessionRecord[];
  /**
   Counts of unknown record kinds by raw type string.
   */
  readonly unknownKindCounts: ReadonlyMap<string, number>;
  /**
   Counts of known record kinds that cannot take part in a conversation and were dropped.
   */
  readonly nonConversationKindCounts: ReadonlyMap<string, number>;
  /**
   Count of complete lines that were not session records.
   */
  readonly unreadableLineCount: number;
  /**
   Skips the record read reported, in summary order.
   */
  readonly skipped: readonly ConversationSkip[];
  /**
   Byte range of the complete lines the read parsed.
   */
  readonly readByteRange: ConversationReadByteRange;
}>;

/**
 Reads backwards from a session file's end and retains only the records the
 conversation ending at one record can need.

 @param transcriptPath - root session JSONL file or a subagent's own JSONL file

 @param endRecordUuid - named end record identifier, absent for the newest record with a uuid

 @param logger - logger receiving warnings about unknown kinds and unreadable lines

 @returns retained records in file order with counts, skips and the read byte range

 @example
 ```ts
 const read = await loadConversationRecordsFromEnd({ transcriptPath: '/session.jsonl' });
 ```
 */
async function loadConversationRecordsFromEnd({
  transcriptPath,
  endRecordUuid,
  logger = diagnosticLogger,
}: {
  readonly transcriptPath: string;
  readonly endRecordUuid?: string;
  readonly logger?: Logger;
},): Promise<ConversationRecordsFromEndRead> {
  /**
   Logger tagged for this backward read step.
   */
  const log = tagged({
    l: logger,
    tag: loadConversationRecordsFromEnd.name,
  },);
  /**
   Counts of unknown record kinds by raw type string.
   */
  const unknownKindCounts = new Map<string, number>();
  /**
   Counts of known non-conversation record kinds dropped as read.
   */
  const nonConversationKindCounts = new Map<string, number>();
  /**
   Count of complete lines that were not session records.
   */
  const totals = { unreadableLineCount: 0, };
  /**
   Mutable backward-scan state.
   */
  const state: ScanState = {
    phase: 'searching',
    retained: [],
    pendingParentUuid: NO_PENDING_PARENT_UUID,
    visitedUuids: new Set<string>(),
    preservedUuidSet: new Set<string>(),
    resolvedPreserved: new Set<string>(),
    range: {
      startByte: 0,
      endByte: 0,
      hasLine: false,
    },
  };
  /**
   Named end record identifier or the absence sentinel.
   */
  const endRecordSelection = endRecordUuid ?? NO_NAMED_END_RECORD;

  for await (const lineEntry of readCompleteTranscriptLinesFromEnd({ transcriptPath, },)) {
    if (state.range
      .hasLine) {
      state.range
        .startByte = Math.min(
          state.range
            .startByte,
          lineEntry.startByte,
        );
    }
    else {
      state.range
        .startByte = lineEntry.startByte;
      state.range
        .hasLine = true;
    }
    state.range
      .endByte = Math.max(
        state.range
          .endByte,
        lineEntry.endByte + 1,
      );
    if (lineEntry.line
      .length
      === 0) continue;
    /**
     Classified entry of this complete line.
     */
    const entry = parseTranscriptLine({
      line: lineEntry.line,
      logger: log,
      warnOnUnknownRecordKind: false,
    },);
    if (entry.kind === 'unreadable') {
      totals.unreadableLineCount += 1;
    }
    else if (entry.kind === 'unknown') {
      unknownKindCounts.set(
        entry.type,
        (unknownKindCounts.get(entry.type,) ?? 0) + 1,
      );
    }
    else if (isConversationRecordKind(entry.record,)) {
      handleConversationRecord({
        state,
        record: entry.record,
        startByte: lineEntry.startByte,
        endRecordUuid: endRecordSelection,
      },);
    }
    else {
      nonConversationKindCounts.set(
        entry.record
          .type,
        (nonConversationKindCounts.get(entry.record
          .type,) ?? 0) + 1,
      );
    }
    if (state.phase === 'done') break;
  }

  for (const [recordType, count,] of unknownKindCounts) {
    log.warn(`transcript record kind is unknown: ${recordType} (${count} ${count === 1 ? 'record' : 'records'})`,);
  }

  /**
   Skips the record read reports.
   */
  const skipped: ConversationSkip[] = [];
  for (const [recordType, count,] of unknownKindCounts) {
    skipped.push({
      reason: 'unknown-record-kind',
      recordType,
      count,
    },);
  }
  if (totals.unreadableLineCount > 0) {
    skipped.push({
      reason: 'unreadable-line',
      count: totals.unreadableLineCount,
    },);
  }

  /**
   Retained records in file order.
   */
  const records = state.retained
    .toSorted(function byStartByte(
      left,
      right,
    ) {
      return left.startByte - right.startByte;
    },)
    .map(function recordOf(entry,) {
      return entry.record;
    },);
  /**
   Byte range the read parsed.
   */
  const readByteRange = {
    startByte: 0,
    endByte: 0,
  };
  if (state.range
    .hasLine) {
    readByteRange.startByte = state.range
      .startByte;
    readByteRange.endByte = state.range
      .endByte;
  }

  return {
    records,
    unknownKindCounts,
    nonConversationKindCounts,
    unreadableLineCount: totals.unreadableLineCount,
    skipped,
    readByteRange,
  };
}

export type {
  ConversationRecordsFromEndRead,
};

export { loadConversationRecordsFromEnd, };
