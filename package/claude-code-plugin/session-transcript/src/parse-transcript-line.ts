/**
 Parsing of one complete session line into a typed known record, an unknown-kind
 record, or an unreadable line.
 
 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { diagnosticLogger, } from './diagnostic-logger.ts';
import {
  KNOWN_SESSION_RECORD_TYPES,
  type KnownSessionRecord,
  type KnownSessionRecordType,
} from './record-types.ts';

/**
 Set of record kind names this record layer knows, built once for constant-time lookup.
 */
const KNOWN_SESSION_RECORD_TYPE_SET: ReadonlySet<string> = new Set(KNOWN_SESSION_RECORD_TYPES,);

/**
 Why a complete line did not become a record.
 */
type UnreadableLineReason =
  | 'invalid-json'
    | 'not-a-json-object'
    | 'record-type-is-not-a-string';

/**
 Entry for a line whose record kind this layer knows.
 */
type KnownTranscriptEntry = Readonly<{
  /**
   Entry kind.
   */
  readonly kind: 'known';
  /**
   Typed record.
   */
  readonly record: KnownSessionRecord;
}>;

/**
 Entry for a JSON object record whose kind this layer does not know.
 */
type UnknownTranscriptEntry = Readonly<{
  /**
   Entry kind.
   */
  readonly kind: 'unknown';
  /**
   Raw `type` string the record carries.
   */
  readonly type: string;
  /**
   Parsed record object, kept for the caller that must name or inspect it.
   */
  readonly record: Readonly<Record<string, unknown>>;
}>;

/**
 Entry for a complete line that is not a session record.
 */
type UnreadableTranscriptEntry = Readonly<{
  /**
   Entry kind.
   */
  readonly kind: 'unreadable';
  /**
   Why the line was unreadable.
   */
  readonly reason: UnreadableLineReason;
  /**
   Line text exactly as read, without its newline.
   */
  readonly line: string;
}>;

/**
 One complete session line classified into its record entry.
 */
type TranscriptEntry =
  | KnownTranscriptEntry
    | UnknownTranscriptEntry
    | UnreadableTranscriptEntry;

/**
 Options for parsing one session line.
 */
type ParseTranscriptLineOptions = Readonly<{
  /**
   Complete line text without its newline.
   */
  readonly line: string;
  /**
   Logger that receives skipped-line and unknown-kind warnings.
   */
  readonly logger?: Logger;
  /**
   Whether an unknown record kind warns for this line; a file reader turns it
   off and warns once per kind with its count.
   */
  readonly warnOnUnknownRecordKind?: boolean;
}>;

/**
 Reports whether a record kind name is one this record layer knows.
 
 @param type - record kind name from a parsed line
 
 @returns whether the name is a known kind
 
 @example
 ```ts
 isKnownSessionRecordType('assistant'); // true
 isKnownSessionRecordType('mystery'); // false
 ```
 */
function isKnownSessionRecordType(type: string,): type is KnownSessionRecordType {
  return KNOWN_SESSION_RECORD_TYPE_SET.has(type,);
}

/**
 Narrows a parsed object to a known session record when its `type` names a known kind.
 
 @param record - parsed JSON object whose type field was or was not a string
 
 @returns whether the record carries a known kind name
 
 @example
 ```ts
 isKnownSessionRecord({ type: 'assistant' }); // true
 ```
 */
function isKnownSessionRecord(record: Readonly<Record<string, unknown>>,): record is KnownSessionRecord {
  /**
   Record kind field before its string shape is confirmed.
   */
  const { type, } = record;
  return ((typeof type) === 'string') && isKnownSessionRecordType(type,);
}

/**
 Parses one complete session line into a typed record entry.

 Invalid JSON, a non-object value and an object without a string `type` become
 unreadable entries; an object with a string `type` outside the known kinds
 becomes an unknown entry carrying that raw string; every other object becomes
 a typed record of its known kind.
 
 @param line - complete line text without its newline
 
 @param logger - logger that receives skipped-line and unknown-kind warnings
 
 @param warnOnUnknownRecordKind - whether an unknown kind warns for this line
 
 @returns classified entry for the line
 
 @example
 ```ts
 const entry = parseTranscriptLine({ line: '{"type":"assistant"}' });
 if (entry.kind === 'known') entry.record.type; // 'assistant'
 ```
 */
function parseTranscriptLine({
  line,
  logger = diagnosticLogger,
  warnOnUnknownRecordKind = true,
}: ParseTranscriptLineOptions,): TranscriptEntry {
  /**
   Logger tagged for this parser step.
   */
  const log = tagged({
    l: logger,
    tag: parseTranscriptLine.name,
  },);
  try {
    /**
     Parsed JSON value before its record shape is confirmed.
     */
    const parsed: unknown = JSON.parse(line,);
    if (!isRecord(parsed,)) {
      log.warn('skipping a transcript line that is not a JSON object',);
      return {
        kind: 'unreadable',
        reason: 'not-a-json-object',
        line,
      };
    }
    /**
     Record kind field before its string shape is confirmed.
     */
    const { type, } = parsed;
    if (!isKnownSessionRecord(parsed,)) {
      if ((typeof type) !== 'string') {
        log.warn('skipping a transcript line whose type is not a string',);
        return {
          kind: 'unreadable',
          reason: 'record-type-is-not-a-string',
          line,
        };
      }
      if (warnOnUnknownRecordKind) log.warn(`transcript record kind is unknown: ${type}`,);
      return {
        kind: 'unknown',
        type,
        record: parsed,
      };
    }
    return {
      kind: 'known',
      record: parsed,
    };
  }
  catch (error: unknown) {
    log.warn(`skipping an unreadable transcript line: ${caughtValueText(error,)}`,);
    return {
      kind: 'unreadable',
      reason: 'invalid-json',
      line,
    };
  }
}

export type {
  KnownTranscriptEntry,
  ParseTranscriptLineOptions,
  TranscriptEntry,
  UnreadableLineReason,
  UnreadableTranscriptEntry,
  UnknownTranscriptEntry,
};

export {
  isKnownSessionRecordType,
  parseTranscriptLine,
};
