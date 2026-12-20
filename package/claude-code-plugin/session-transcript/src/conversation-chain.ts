/**
 Selection of the records that make up the conversation ending at one record.

 The walk follows `parentUuid` links back to the start or to the latest
 compaction boundary, whichever comes first, never follows the boundary's
 `logicalParentUuid`, adds tool results whose calls sit on the selected chain
 (side-by-side calls branch off their call record), and orders the selected
 records by file order with a compaction summary first.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import { diagnosticLogger, } from './diagnostic-logger.ts';
import { ConversationEndRecordNotFoundError, } from './conversation-end-record-not-found-error.ts';
import type { ConversationSkip, } from './conversation-types.ts';
import {
  NO_PARENT_UUID,
  NO_RECORD_UUID,
  isCompactBoundaryRecord,
  isCompactSummaryRecord,
  recordParentUuidOf,
  recordUuidOf,
  toolResultIdsOfUserRecord,
  toolUseIdsOfAssistantRecord,
} from './conversation-record-reading.ts';
import type { KnownSessionRecord, } from './record-types.ts';

/**
 Records selected for one conversation, in conversation order.
 */
type SelectedConversationChain = Readonly<{
  /**
   Selected records in conversation order; a compact boundary record remains among them for its caller to skip.
   */
  readonly records: readonly KnownSessionRecord[];
  /**
   Whether the walk stopped at a compaction boundary.
   */
  readonly stoppedAtCompaction: boolean;
  /**
   Record-layer skips followed by the parent-link skips met on the walk.
   */
  readonly skipped: readonly ConversationSkip[];
}>;

/**
 Options for selecting the conversation chain ending at one record.
 */
type SelectConversationChainOptions = Readonly<{
  /**
   Path of the session file the records came from, named in the missing-end-record error.
   */
  readonly transcriptPath: string;
  /**
   Known records in file order.
   */
  readonly records: readonly KnownSessionRecord[];
  /**
   Identifier of the end record; the newest record carrying a uuid is used when absent.
   */
  readonly endRecordUuid?: string;
  /**
   Skips the record read already reported.
   */
  readonly skipped: readonly ConversationSkip[];
  /**
   Logger receiving missing-parent and loop warnings.
   */
  readonly logger?: Logger;
}>;

/**
 Selects the records on the parent chain from the end record back to the start or the latest compaction.

 A named end record absent from the records raises
 {@link ConversationEndRecordNotFoundError}. A parent link naming an absent
 record and a parent link that revisits a record stop the walk and are recorded
 as skips. A user record whose `tool_result` answers a tool call on the chain is
 selected as a side branch so side-by-side calls keep every result.

 @param transcriptPath - path of the session file, named in the missing-end-record error

 @param records - known records in file order

 @param endRecordUuid - identifier of the end record, newest record with a uuid when absent

 @param skipped - skips the record read already reported

 @param logger - logger receiving missing-parent and loop warnings

 @returns selected records in conversation order with parent-link skips

 @throws ConversationEndRecordNotFoundError when `endRecordUuid` names no record in the file

 @example
 ```ts
 const chain = selectConversationChain({ records, skipped: [], endRecordUuid: 'u3' });
 ```
 */
function selectConversationChain({
  transcriptPath,
  records,
  endRecordUuid,
  skipped,
  logger = diagnosticLogger,
}: SelectConversationChainOptions,): SelectedConversationChain {
  /**
   Logger tagged for this selection step.
   */
  const log = tagged({
    l: logger,
    tag: selectConversationChain.name,
  },);
  /**
   File index of each uuid, last occurrence winning when a uuid repeats.
   */
  const indexByUuid = new Map<string, number>();
  for (const [index, record,] of records.entries()) {
    /**
     Uuid of this record or the absence sentinel.
     */
    const uuid = recordUuidOf({ record, },);
    if (uuid !== NO_RECORD_UUID) indexByUuid.set(
      uuid,
      index,
    );
  }
  /**
   File index of the end record, -1 when the records hold no usable end record.
   */
  const end = { index: -1, };
  if (endRecordUuid === undefined) {
    for (let index = records.length - 1; index >= 0; index -= 1) {
      /**
       Candidate record at this file index.
       */
      const candidate = records[index];
      if ((candidate !== undefined) && (recordUuidOf({ record: candidate, },) !== NO_RECORD_UUID)) {
        end.index = index;
        break;
      }
    }
  }
  else {
    /**
     File index of the named uuid, or undefined when absent.
     */
    const found = indexByUuid.get(endRecordUuid,);
    if (found === undefined) {
      log.warn(`session file holds no record with uuid ${endRecordUuid}`,);
      throw new ConversationEndRecordNotFoundError({
        endRecordUuid,
        transcriptPath,
      },);
    }
    end.index = found;
  }
  if (end.index === (-1)) {
    return {
      records: [],
      stoppedAtCompaction: false,
      skipped,
    };
  }
  /**
   File indexes already on the parent chain.
   */
  const chainIndexes = new Set<number>();
  /**
   Uuids already visited on the parent walk.
   */
  const visitedUuids = new Set<string>();
  /**
   Skips met while walking parent links.
   */
  const walkSkips: ConversationSkip[] = [];
  /**
   Walk cursor, active while a next record remains to visit.
   */
  const walk = {
    active: true,
    index: end.index,
  };
  /**
   Whether the walk reached a compact boundary.
   */
  const compaction = { stopped: false, };
  while (walk.active) {
    /**
     Record at the walk cursor; absent only for an impossible index.
     */
    const record = records[walk.index];
    if (record === undefined) {
      walk.active = false;
      continue;
    }
    chainIndexes.add(walk.index,);
    /**
     Uuid of the cursor record or the absence sentinel.
     */
    const uuid = recordUuidOf({ record, },);
    if (uuid !== NO_RECORD_UUID) visitedUuids.add(uuid,);
    if (isCompactBoundaryRecord(record,)) {
      compaction.stopped = true;
      break;
    }
    /**
     Parent link of the cursor record or the absence sentinel.
     */
    const parentUuid = recordParentUuidOf({ record, },);
    if (parentUuid === NO_PARENT_UUID) break;
    /**
     File index of the parent record, or undefined when the file does not hold it.
     */
    const parentIndex = indexByUuid.get(parentUuid,);
    if (parentIndex === undefined) {
      log.warn(`parent link names a record the file does not hold: ${parentUuid}`,);
      walkSkips.push({
        reason: 'missing-parent-record',
        ...(uuid === NO_RECORD_UUID ? {} : { recordUuid: uuid, }),
        parentUuid,
      },);
      break;
    }
    if (visitedUuids.has(parentUuid,)) {
      log.warn(`parent link revisits a record already walked: ${parentUuid}`,);
      walkSkips.push({
        reason: 'parent-record-loop',
        ...(uuid === NO_RECORD_UUID ? {} : { recordUuid: uuid, }),
        repeatedUuid: parentUuid,
      },);
      break;
    }
    walk.index = parentIndex;
  }
  /**
   File indexes selected for the conversation, starting with the chain.
   */
  const selectedIndexes = new Set<number>(chainIndexes,);
  /**
   Smallest file index on the selected chain, the window where parentless queue records may sit.
   */
  const windowStart = [...chainIndexes,].reduce(
    function smaller(
      left,
      right,
    ) {
      return Math.min(
        left,
        right,
      );
    },
    end.index,
  );
  for (const [index, record,] of records.entries()) {
    if ((index < windowStart) || (index > end.index)) continue;
    if (record.type === 'queue-operation') selectedIndexes.add(index,);
  }
  /**
   Tool use identifiers of every tool call on the selected chain.
   */
  const chainToolUseIds = new Set<string>();
  for (const index of chainIndexes) {
    /**
     Chain record at this file index.
     */
    const record = records[index];
    if (record === undefined) continue;
    for (const id of toolUseIdsOfAssistantRecord(record,)) chainToolUseIds.add(id,);
  }
  for (const [index, record,] of records.entries()) {
    if (selectedIndexes.has(index,)) continue;
    /**
     Tool use identifiers this user record's results answer.
     */
    const resultIds = toolResultIdsOfUserRecord(record,);
    for (const id of resultIds) {
      if (chainToolUseIds.has(id,)) {
        selectedIndexes.add(index,);
        break;
      }
    }
  }
  /**
   Selected file indexes in ascending file order.
   */
  const orderedIndexes = [...selectedIndexes,].toSorted(function ascending(
    left,
    right,
  ) {
    return left - right;
  },);
  /**
   Selected records in file order.
   */
  const orderedRecords: KnownSessionRecord[] = [];
  for (const index of orderedIndexes) {
    /**
     Selected record at this file index.
     */
    const record = records[index];
    if (record !== undefined) orderedRecords.push(record,);
  }
  if (compaction.stopped) {
    /**
     Position of the compact summary record in the ordered records, or -1.
     */
    const summaryAt = orderedRecords.findIndex(function isSummary(record,) {
      return isCompactSummaryRecord(record,);
    },);
    if (summaryAt > 0) {
      /**
       Summary record moved ahead of records written before it.
       */
      const summaryRecord = orderedRecords[summaryAt];
      if (summaryRecord !== undefined) {
        orderedRecords.splice(
          summaryAt,
          1,
        );
        orderedRecords.unshift(summaryRecord,);
      }
    }
  }
  log.debug(`selected ${orderedRecords.length} records, stopped at compaction: ${compaction.stopped}`,);
  return {
    records: orderedRecords,
    stoppedAtCompaction: compaction.stopped,
    skipped: [
      ...skipped,
      ...walkSkips,
    ],
  };
}

export type {
  SelectConversationChainOptions,
  SelectedConversationChain,
};

export { selectConversationChain, };
