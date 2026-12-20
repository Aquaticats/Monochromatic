/**
 Retention rules of the backward conversation scan: which record kinds can take
 part in a conversation, how the parent-chain walk advances, how a compaction
 boundary enters the preserved-record phase and how kept records are retained.

 @module
 */

import {
  NO_PARENT_UUID,
  NO_RECORD_UUID,
  compactBoundaryPreservedUuidsOf,
  isCompactBoundaryRecord,
  recordParentUuidOf,
  recordUuidOf,
  toolResultIdsOfUserRecord,
} from './conversation-record-reading.ts';
import type { KnownSessionRecord, } from './record-types.ts';

/**
 Record kinds that can take part in a conversation: messages, attachments and
 the system record carrying a compaction boundary.
 */
const CONVERSATION_RECORD_TYPES: ReadonlySet<string> = new Set([
  'assistant',
  'user',
  'attachment',
  'system',
],);

/**
 Sentinel standing for no end record identifier named by the caller.
 */
const NO_NAMED_END_RECORD: unique symbol = Symbol('No end record identifier was named',);

/**
 Sentinel standing for no parent identifier the chain walk waits to meet.
 */
const NO_PENDING_PARENT_UUID: unique symbol = Symbol('No parent identifier is pending',);

/**
 Phase of the backward scan.
 */
type ScanPhase =
  | 'searching'
    | 'chain'
    | 'preserved'
    | 'done';

/**
 One retained record with the byte offset where its line began.
 */
type RetainedRecord = Readonly<{
  /**
   Byte offset of the line's first byte.
   */
  readonly startByte: number;
  /**
   Retained record object.
   */
  readonly record: KnownSessionRecord;
}>;

/**
 Mutable backward-scan state kept in one object.
 */
type ScanState = {
  /**
   Current phase of the scan.
   */
  phase: ScanPhase;
  /**
   Records retained so far, in reverse file order.
   */
  readonly retained: RetainedRecord[];
  /**
   Parent identifier the chain walk waits to meet next.
   */
  pendingParentUuid: string | typeof NO_PENDING_PARENT_UUID;
  /**
   Chain uuids already visited, for loop detection.
   */
  readonly visitedUuids: Set<string>;
  /**
   Preserved identifiers the latest boundary names.
   */
  preservedUuidSet: ReadonlySet<string>;
  /**
   Preserved identifiers already met while scanning backwards.
   */
  readonly resolvedPreserved: Set<string>;
  /**
   Byte range covered by the complete lines read so far.
   */
  readonly range: {
    startByte: number;
    endByte: number;
    hasLine: boolean;
  };
};

/**
 Reports whether a known record kind can take part in a conversation.

 @param record - known session record

 @returns whether the record kind is kept for conversation selection

 @example
 ```ts
 isConversationRecordKind({ record: { type: 'assistant' } }); // true
 ```
 */
function isConversationRecordKind(record: KnownSessionRecord,): boolean {
  return CONVERSATION_RECORD_TYPES.has(record.type,);
}

/**
 Reports whether a record is a user record carrying at least one tool result.

 @param record - known session record

 @returns whether the record may join a tool result to a call on the chain

 @example
 ```ts
 recordCarriesToolResult({ record: { type: 'user', message: { content: [{ type: 'tool_result', tool_use_id: 't1' }] } } }); // true
 ```
 */
function recordCarriesToolResult(record: KnownSessionRecord,): boolean {
  if (record.type !== 'user') return false;
  return toolResultIdsOfUserRecord(record,)
    .length
    > 0;
}

/**
 Retains one record with its line's start byte.

 @param state - backward-scan state

 @param record - record to retain

 @param startByte - byte offset where the record's line starts

 @example
 ```ts
 retainRecord({ state, record, startByte: 0 });
 ```
 */
function retainRecord({
  state,
  record,
  startByte,
}: {
  readonly state: ScanState;
  readonly record: KnownSessionRecord;
  readonly startByte: number;
}): void {
  state.retained
    .push({
      startByte,
      record,
    },);
}

/**
 Reports whether every preserved identifier the latest boundary names has been met.

 @param preservedUuidSet - preserved identifiers the boundary names

 @param resolvedPreserved - preserved identifiers met so far

 @returns whether no preserved identifier remains to find

 @example
 ```ts
 hasResolvedAllPreserved({ state }); // false while kept records remain to find
 ```
 */
function hasResolvedAllPreserved({
  preservedUuidSet,
  resolvedPreserved,
}: ScanState,): boolean {
  return resolvedPreserved.size === preservedUuidSet.size;
}

/**
 Starts the preserved-record phase at a compaction boundary and stops the scan
 when the boundary names no kept records.

 @param state - backward-scan state

 @param boundaryRecord - compact boundary record that stopped the chain

 @example
 ```ts
 enterBoundaryPhase({ state, boundaryRecord });
 ```
 */
function enterBoundaryPhase({
  state,
  boundaryRecord,
}: {
  readonly state: ScanState;
  readonly boundaryRecord: KnownSessionRecord;
}): void {
  /**
   Preserved identifiers the boundary names.
   */
  const preservedUuids = compactBoundaryPreservedUuidsOf(boundaryRecord,);
  state.preservedUuidSet = new Set(preservedUuids,);
  for (const entry of state.retained) {
    /**
     Uuid of a record already retained from after the boundary.
     */
    const uuid = recordUuidOf({ record: entry.record, },);
    if ((uuid !== NO_RECORD_UUID)
      && state.preservedUuidSet
        .has(uuid,)) {
      state.resolvedPreserved
        .add(uuid,);
    }
  }
  if (!hasResolvedAllPreserved(state,)) {
    state.phase = 'preserved';
    return;
  }
  state.phase = 'done';
}

/**
 Advances the parent-chain walk after a chain record was retained: a compact
 boundary enters the preserved-record phase, a record without a parent or a
 parent already visited ends the scan, and any other parent becomes the next
 record the walk waits to meet.

 @param state - backward-scan state

 @param record - chain record just retained

 @example
 ```ts
 advanceChain({ state, record });
 ```
 */
function advanceChain({
  state,
  record,
}: {
  readonly state: ScanState;
  readonly record: KnownSessionRecord;
}): void {
  if (isCompactBoundaryRecord(record,)) {
    enterBoundaryPhase({
      state,
      boundaryRecord: record,
    },);
    return;
  }
  /**
   Parent link named by the chain record.
   */
  const parentUuid = recordParentUuidOf({ record, },);
  if ((parentUuid === NO_PARENT_UUID)
    || state.visitedUuids
      .has(parentUuid,)) {
    state.phase = 'done';
    return;
  }
  state.pendingParentUuid = parentUuid;
  state.phase = 'chain';
}

/**
 Processes one retained chain record, marking its uuid visited on the chain.

 @param state - backward-scan state

 @param record - chain record met at the cursor

 @param startByte - byte offset where the record's line starts

 @example
 ```ts
 takeChainRecord({ state, record, startByte: 0 });
 ```
 */
function takeChainRecord({
  state,
  record,
  startByte,
}: {
  readonly state: ScanState;
  readonly record: KnownSessionRecord;
  readonly startByte: number;
}): void {
  retainRecord({
    state,
    record,
    startByte,
  },);
  /**
   Uuid of the chain record or the absence sentinel.
   */
  const uuid = recordUuidOf({ record, },);
  if (uuid !== NO_RECORD_UUID) state.visitedUuids
    .add(uuid,);
  advanceChain({
    state,
    record,
  },);
}

/**
 Handles one conversation record during the backward scan, retaining only what
 the selected conversation can need.

 @param state - backward-scan state

 @param record - conversation record met at the cursor

 @param startByte - byte offset where the record's line starts

 @param endRecordUuid - named end record identifier, or {@link NO_NAMED_END_RECORD}

 @example
 ```ts
 handleConversationRecord({ state, record, startByte: 0, endRecordUuid: NO_NAMED_END_RECORD });
 ```
 */
function handleConversationRecord({
  state,
  record,
  startByte,
  endRecordUuid,
}: {
  readonly state: ScanState;
  readonly record: KnownSessionRecord;
  readonly startByte: number;
  readonly endRecordUuid: string | typeof NO_NAMED_END_RECORD;
}): void {
  /**
   Uuid of the record or the absence sentinel.
   */
  const uuid = recordUuidOf({ record, },);
  if (state.phase === 'searching') {
    /**
     Whether this record is the end record: the first with a uuid by default,
     or the first reverse-scanned match of the named uuid, which is the file's
     last occurrence.
     */
    const isEndRecord = (endRecordUuid === NO_NAMED_END_RECORD)
      ? (uuid !== NO_RECORD_UUID)
      : (uuid === endRecordUuid);
    if (isEndRecord) {
      takeChainRecord({
        state,
        record,
        startByte,
      },);
      return;
    }
    if (recordCarriesToolResult(record,)) {
      retainRecord({
        state,
        record,
        startByte,
      },);
    }
    return;
  }
  if (state.phase === 'chain') {
    if ((state.pendingParentUuid !== NO_PENDING_PARENT_UUID)
      && (uuid === state.pendingParentUuid)) {
      takeChainRecord({
        state,
        record,
        startByte,
      },);
      return;
    }
    if (recordCarriesToolResult(record,)) {
      retainRecord({
        state,
        record,
        startByte,
      },);
    }
    return;
  }
  if ((state.phase === 'preserved')
    && (uuid !== NO_RECORD_UUID)
    && state.preservedUuidSet
      .has(uuid,)
    && (!state.resolvedPreserved
      .has(uuid,))) {
    retainRecord({
      state,
      record,
      startByte,
    },);
    state.resolvedPreserved
      .add(uuid,);
    if (hasResolvedAllPreserved(state,)) state.phase = 'done';
  }
}

export type {
  RetainedRecord,
  ScanPhase,
  ScanState,
};

export {
  NO_NAMED_END_RECORD,
  NO_PENDING_PARENT_UUID,
  handleConversationRecord,
  isConversationRecordKind,
};
