/**
 Comparison of the messages the conversation layer names the owner's against
 the session records in the request's context that say a human wrote them.
 
 @module
 */

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import {
  NO_COMPACTION_BOUNDARY,
  type CompactionBoundary,
  type LineRecord,
} from './api-request-log-reading.ts';
import type { ConversationMessage, } from './conversation-types.ts';
import type {
  DisagreementKind,
  OwnerComparison,
} from './request-log-comparison-types.ts';
import type { KnownSessionRecord, } from './record-types.ts';

/**
 Result of comparing owner provenance.
 */
type ComparedOwnerLabels = Readonly<{
  /**
   Counts for the report.
   */
  readonly report: OwnerComparison;
  /**
   Disagreement kinds met.
   */
  readonly disagreementKinds: readonly DisagreementKind[];
}>;

/**
 Reports whether a record's payload says a human wrote it.

 A `user` record does so through `origin.kind: human`; a rendered
 `queued_command` attachment does so through its origin kind.
 
 @param record - known session record

 @returns whether the record says a human wrote its content

 @example
 ```ts
 recordSaysHumanWrote({ record: { type: 'user', origin: { kind: 'human' } } });
 ```
 */
function recordSaysHumanWrote({ record, }: {
  readonly record: KnownSessionRecord;
},): boolean {
  if (record.type === 'user') {
    return isRecord(record.origin,) && (record.origin
      .kind
      === 'human');
  }
  if (record.type !== 'attachment') return false;
  if (!isRecord(record.attachment,)) return false;
  if (record.attachment
    .type
    !== 'queued_command') return false;
  if (!isRecord(record.attachment
    .origin,)) return false;
  return (record.attachment
    .origin
    .kind
    === 'human') && (record.rendered !== undefined);
}

/**
 Reports whether a record belongs to the request's context after a compaction.

 Records written after the boundary belong to the new context; records before
 it belong only when the boundary's preserved list names them.
 
 @param lineRecord - line record to judge

 @param requestLine - physical line of the compared request

 @param boundary - latest compaction boundary before the request, or its absence sentinel

 @param preservedIds - preserved identifiers of the boundary

 @returns whether the record is in the request's context

 @example
 ```ts
 recordInRequestContext({ lineRecord, requestLine: 40, boundary: NO_COMPACTION_BOUNDARY, preservedIds: new Set() });
 ```
 */
function recordInRequestContext({
  lineRecord,
  requestLine,
  boundary,
  preservedIds,
}: {
  readonly lineRecord: LineRecord;
  readonly requestLine: number;
  readonly boundary: CompactionBoundary | typeof NO_COMPACTION_BOUNDARY;
  readonly preservedIds: ReadonlySet<string>;
}): boolean {
  if (lineRecord.line >= requestLine) return false;
  if (boundary === NO_COMPACTION_BOUNDARY) return true;
  if (lineRecord.line > boundary.line) return true;
  return (((typeof lineRecord.record
    .uuid) === 'string')
    && preservedIds.has(lineRecord.record
      .uuid,));
}

/**
 Reports whether a returned message's provenance names the owner or a human.

 @param message - returned conversation message

 @returns whether any provenance field says owner or human

 @example
 ```ts
 messageNamesOwner({ message: { kind: 'user-message', text: 'x', from: 'human', isMeta: false } });
 ```
 */
function messageNamesOwner({ message, }: {
  readonly message: ConversationMessage;
},): boolean {
  /**
   Message viewed as a record to read optional provenance fields.
   */
  const record: Readonly<Record<string, unknown>> = { ...message, };
  if (record.kind === 'owner-message') return true;
  /**
   Provenance fields the layer might carry for a sender.
   */
  const fields = [
    record.from,
    record.source,
    record.author,
    record.writtenBy,
    record.origin,
    record.sender,
  ];
  for (const field of fields) {
    if ((field === 'owner') || (field === 'human')) return true;
    if (isRecord(field,) && ((field.kind === 'owner') || (field.kind === 'human'))) return true;
  }
  return false;
}

/**
 Compares messages named the owner's with records that say a human wrote.

 @param records - known records in file order

 @param requestLine - physical line of the compared request

 @param boundary - latest compaction boundary before the request, or its absence sentinel

 @param messages - messages the conversation layer returned

 @returns owner counts and disagreement kinds

 @example
 ```ts
 const compared = compareOwnerLabels({ records, requestLine: 40, boundary: NO_COMPACTION_BOUNDARY, messages });
 ```
 */
function compareOwnerLabels({
  records,
  requestLine,
  boundary,
  messages,
}: {
  readonly records: readonly LineRecord[];
  readonly requestLine: number;
  readonly boundary: CompactionBoundary | typeof NO_COMPACTION_BOUNDARY;
  readonly messages: readonly ConversationMessage[];
}): ComparedOwnerLabels {
  /**
   Preserved identifiers of the boundary, empty without one.
   */
  const preservedIds = new Set(
    (boundary === NO_COMPACTION_BOUNDARY) ? [] : boundary.preservedUuids,
  );
  /**
   Context records that say a human wrote their content.
   */
  const counts = { inContext: 0, };
  for (const lineRecord of records) {
    if (!recordInRequestContext({
      lineRecord,
      requestLine,
      boundary,
      preservedIds,
    },)) {
      continue;
    }
    if (recordSaysHumanWrote({ record: lineRecord.record, },)) counts.inContext += 1;
  }
  /**
   Returned messages whose provenance names the owner or human.
   */
  const named = messages.filter(function namesOwner(message,) {
    return messageNamesOwner({ message, },);
  },)
    .length;
  /**
   Disagreement kinds met by owner provenance.
   */
  const disagreementKinds: DisagreementKind[] = [];
  if (named !== counts.inContext) disagreementKinds.push('owner-label-mismatch',);
  return {
    report: {
      inContext: counts.inContext,
      named,
    },
    disagreementKinds,
  };
}

export type { ComparedOwnerLabels, };

export { compareOwnerLabels, };
export { messageNamesOwner, };
export {
  recordInRequestContext,
  recordSaysHumanWrote,
};
