/**
 Reading every valid record of an appended-record cache file, resynchronizing after damage.

 @packageDocumentation
 */

/* oxlint-disable no-restricted-syntax/no-function-root-let -- The record scan advances one offset variable across its sequential frame loop. */

import {
  CHECKSUM_BYTES,
  HEADER_BYTES,
  LENGTH_BYTES,
  MARK_BYTES,
  MAX_ENCODED_PAYLOAD_BYTES,
  RECORD_MARK,
  decodePayload,
  headerOf,
  unstuff,
} from './music-folder-cache-bytes.ts';
import type {
  CacheHeader,
  CachedRecord,
} from './music-folder-cache-types.ts';

/**
 Reads every valid record from an appended-record file's bytes, resynchronizing at the next mark after damage.
 
 @param bytes - whole file content
 
 @returns the header status and the valid records in file order
 
 @example
 ```ts
 readAppendedRecords({ bytes: Buffer.alloc(0), });
 ```
 */
export function readAppendedRecords(
  {
    bytes,
  }: {
    readonly bytes: Buffer;
  },
): {
  readonly header: CacheHeader;
  readonly records: readonly CachedRecord[];
} {
  /**
 Header status of the file.
 */
  const header = headerOf(bytes,);
  if (header !== 'current')
    return {
      header,
      records: [],
    };
  /**
 Valid records found in the file.
 */
  const records: CachedRecord[] = [];
  /**
 Search position of the next record mark.
 */
  let offset = HEADER_BYTES;
  while (offset < bytes.length) {
    /**
 Next occurrence of the record mark at or after the current position.
 */
    const markAt = bytes.indexOf(
      RECORD_MARK,
      offset,
    );
    if (markAt === (-1))
      break;
    /**
 Offset of the length field after the mark.
 */
    const lengthAt = markAt + MARK_BYTES;
    if ((lengthAt + LENGTH_BYTES) > bytes.length)
      break;
    /**
 Length of the encoded payload.
 */
    const encodedLength = bytes.readUInt32LE(lengthAt,);
    /**
 Offset where the encoded payload starts.
 */
    const payloadAt = lengthAt
      + LENGTH_BYTES;
    /**
 Offset where the trailing checksum ends.
 */
    const frameEnd = payloadAt
      + encodedLength
      + CHECKSUM_BYTES;
    if ((encodedLength > MAX_ENCODED_PAYLOAD_BYTES) || (frameEnd > bytes.length)) {
      offset = markAt + 1;
      continue;
    }
    /**
 Payload after reversing byte stuffing, or undefined when damage broke it.
 */
    const payload = unstuff(bytes.subarray(
      payloadAt,
      payloadAt + encodedLength,
    ),);
    /**
 Decoded record of a valid payload.
 */
    const record = payload === undefined ? undefined : decodePayload(payload,);
    if (record === undefined) {
      offset = markAt + 1;
      continue;
    }
    records.push(record,);
    offset = frameEnd;
  }
  return {
    header,
    records,
  };
}
