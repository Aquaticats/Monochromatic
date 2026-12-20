/**
 Selection of the records that make up the conversation ending at one record.

 The walk follows `parentUuid` links back to the start or to the latest
 compaction boundary, whichever comes first, never follows the boundary's
 `logicalParentUuid`, adds tool results whose calls sit on the selected chain
 (side-by-side calls branch off their call record), and keeps the preserved
 records a compaction boundary names in file order between the summary and the
 records written after it.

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
  compactBoundaryPreservedUuidsOf,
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
   Record-layer skips followed by the selection skips met on the walk.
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
   Logger receiving missing-parent, loop and missing-preserved-record warnings.
   */
  readonly logger?: Logger;
}>;

/**
 Sorts file indexes in ascending order.

 @param indexes - file indexes to sort

 @returns sorted copy

 @example
 ```ts
 ascendingIndexes([3, 1, 2]); // [1, 2, 3]
 ```
 */
function ascendingIndexes(indexes: Iterable<number>,): number[] {
  return [...indexes,].toSorted(function compare(
    left,
    right,
  ) {
    return left - right;
  },);
}

/**
 Collects the file indexes of tool results whose tool calls sit on one index set.

 @param records - known records in file order

 @param callIndexes - file indexes of assistant records whose calls count

 @returns indexes of user records answering a call in {@link callIndexes}

 @example
 ```ts
 toolResultIndexesForCalls({ records, callIndexes: new Set([1]) });
 ```
 */
function toolResultIndexesForCalls({
  records,
  callIndexes,
}: {
  readonly records: readonly KnownSessionRecord[];
  readonly callIndexes: ReadonlySet<number>;
}): ReadonlySet<number> {
  /**
   Tool use identifiers of calls made by the model on this index set.
   */
  const callIds = new Set<string>();
  for (const index of callIndexes) {
    /**
     Record at this file index.
     */
    const record = records[index];
    if (record === undefined) continue;
    if ((record.type === 'assistant') && (record.madeBy === 'other')) continue;
    for (const id of toolUseIdsOfAssistantRecord(record,)) callIds.add(id,);
  }
  /**
   User record indexes whose tool results answer one of those calls.
   */
  const resultIndexes = new Set<number>();
  for (const [index, record,] of records.entries()) {
    if (callIndexes.has(index)) continue;
    if (toolResultIdsOfUserRecord(record,)
      .some(function answersCall(id,) {
        return callIds.has(id,);
      },)) {
      resultIndexes.add(index,);
    }
  }
  return resultIndexes;
}

/**
 Selects the records on the parent chain from the end record back to the start or the latest compaction.

 A named end record absent from the records raises
 {@link ConversationEndRecordNotFoundError}. A parent link naming an absent
 record and a parent link that revisits a record stop the walk and are recorded
 as skips. A user record whose `tool_result` answers a tool call on the chain is
 selected as a side branch so side-by-side calls keep every result. At a
 compaction boundary, the preserved records its metadata names join the context
 between the summary and the records written after the summary.

 @param transcriptPath - path of the session file, named in the missing-end-record error

 @param records - known records in file order

 @param endRecordUuid - identifier of the end record, newest record with a uuid when absent

 @param skipped - skips the record read already reported

 @param logger - logger receiving missing-parent, loop and missing-preserved-record warnings

 @returns selected records in conversation order with selection skips

 @throws ConversationEndRecordNotFoundError when `endRecordUuid` names no record in the file

 @example
 ```ts
 const chain = selectConversationChain({ transcriptPath: '/session.jsonl', records, skipped: [], endRecordUuid: 'u3' });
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
   Skips met while walking parent links and reading preserved identifiers.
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
   File index of the compact boundary that stopped the walk, when one did.
   */
  const boundary: { index?: number; } = {};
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
      boundary.index = walk.index;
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
   Tool results branching off calls on the selected chain.
   */
  const sideResultIndexes = toolResultIndexesForCalls({
    records,
    callIndexes: chainIndexes,
  },);
  /**
   File indexes selected for the conversation, in conversation order.
   */
  const orderedIndexes: number[] = [];
  if (boundary.index === undefined) {
    orderedIndexes.push(...ascendingIndexes([
      ...chainIndexes,
      ...sideResultIndexes,
    ],),);
  }
  else {
    /**
     Boundary record that stopped the walk.
     */
    const boundaryRecord = records[boundary.index];
    /**
     File indexes of records the boundary's preserved list names.
     */
    const keptIndexes = new Set<number>();
    /**
     Preserved identifiers already reported missing.
     */
    const missingPreserved = new Set<string>();
    /**
     Preserved identifiers the boundary names, in list order.
     */
    const preservedUuids = boundaryRecord === undefined
      ? []
      : compactBoundaryPreservedUuidsOf(boundaryRecord,);
    for (const preservedUuid of preservedUuids) {
      /**
       File index of the preserved record, or undefined when the file does not hold it.
       */
      const keptIndex = indexByUuid.get(preservedUuid,);
      if (keptIndex === undefined) {
        if (!missingPreserved.has(preservedUuid,)) {
          log.warn(`compact boundary names a preserved record the file does not hold: ${preservedUuid}`,);
          walkSkips.push({
            reason: 'missing-preserved-record',
            preservedUuid,
          },);
          missingPreserved.add(preservedUuid,);
        }
        continue;
      }
      keptIndexes.add(keptIndex,);
    }
    /**
     File index of the compaction summary record on the chain, when present.
     */
    const summary: { index?: number; } = {};
    for (const index of ascendingIndexes(chainIndexes,)) {
      /**
       Chain record at this file index.
       */
      const record = records[index];
      if ((record !== undefined) && isCompactSummaryRecord(record,)) {
        summary.index = index;
        break;
      }
    }
    /**
     Chain records between the boundary and the summary, in file order.
     */
    const beforeSummary: number[] = [];
    /**
     Chain and side-result records after the summary, in file order.
     */
    const afterSummary: number[] = [];
    for (const index of ascendingIndexes(chainIndexes,)) {
      if (index <= boundary.index) continue;
      if ((summary.index !== undefined) && (index === summary.index)) continue;
      if ((summary.index === undefined) || (index < summary.index)) beforeSummary.push(index,);
      else afterSummary.push(index,);
    }
    for (const index of sideResultIndexes) {
      if ((summary.index !== undefined) && (index < summary.index)) beforeSummary.push(index,);
      else afterSummary.push(index,);
    }
    orderedIndexes.push(...ascendingIndexes(beforeSummary,),);
    if (summary.index !== undefined) orderedIndexes.push(summary.index,);
    orderedIndexes.push(
      ...ascendingIndexes(keptIndexes,),
      ...ascendingIndexes(afterSummary,),
    );
  }
  /**
   Ordered file indexes with duplicates removed while keeping their first position.
   */
  const uniqueIndexes = [...new Set(orderedIndexes),];
  /**
   Selected records in conversation order.
   */
  const orderedRecords: KnownSessionRecord[] = [];
  for (const index of uniqueIndexes) {
    /**
     Selected record at this file index.
     */
    const record = records[index];
    if (record !== undefined) orderedRecords.push(record,);
  }
  /**
   Whether the walk reached a compact boundary.
   */
  const stoppedAtCompaction = boundary.index !== undefined;
  log.debug(`selected ${orderedRecords.length} records, stopped at compaction: ${stoppedAtCompaction}`,);
  return {
    records: orderedRecords,
    stoppedAtCompaction,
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
