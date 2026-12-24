/**
 Byte layout and decoding of the hidden folder's appended-record cache files, following
 package/music-player/truepeak-core/src/appended_records/encoding.rs.

 @packageDocumentation
 */

/* oxlint-disable eslint/no-magic-numbers -- Fixed byte widths and format offsets come from the appended-record format, beside the named header constants. */
/* oxlint-disable eslint/prefer-named-capture-group -- The capture positions are the fixed fields of one short app-written name or trace line. */
/* oxlint-disable eslint/require-unicode-regexp -- The pattern matches one ASCII app-written name. */
/* oxlint-disable unicorn/prefer-math-trunc -- The division yields a whole non-negative byte offset. */


/* oxlint-disable no-restricted-syntax/no-nullish-union -- The cache-file decoder and probes mirror external file formats and Node APIs whose field readers return T or undefined for a shorter input. */


import type {
  CachedFact,
  CachedListening,
  CachedRecord,
  CacheHeader,
  CacheFileName,
  PayloadCursor,
} from './music-folder-cache-types.ts';

export type {
  CacheHeader,
  CacheFileName,
} from './music-folder-cache-types.ts';

/**
 The eight magic bytes at the start of every cache file.
 */
const FORMAT_MAGIC: Buffer = Buffer.from(
  'MONOAPND',
  'ascii',
);

/**
 Width of the magic and the little-endian format version together.
 */
export const HEADER_BYTES: number = 12;

/**
 The version this reader understands; a higher version is left alone by the app.
 */
const CURRENT_VERSION = 1;

/**
 The fixed mark that starts every record: `0xFF` followed by `MONOARC`.
 */
export const RECORD_MARK: Buffer = Buffer.from([
  0xFF,
  0x4D,
  0x4F,
  0x4E,
  0x4F,
  0x41,
  0x52,
  0x43,
],);

/**
 Width of the mark.
 */
export const MARK_BYTES: number = 8;

/**
 Width of the encoded payload length after the mark.
 */
export const LENGTH_BYTES: number = 4;

/**
 Width of the checksum after the payload.
 */
export const CHECKSUM_BYTES: number = 8;

/**
 Greatest encoded payload length accepted by the format (128 KiB decoded, at most doubled by byte stuffing).
 */
export const MAX_ENCODED_PAYLOAD_BYTES: number = (128 * 1_024)
  * 2;

/**
 Width of the four-part cache identity.
 */
const IDENTITY_BYTES = 28;

/**
 Width of a content ID.
 */
const CONTENT_ID_BYTES = 16;

/**
 The byte that escapes `0xFF` and itself.
 */
const ESCAPE_BYTE = 0xFE;

/**
 Escape second byte standing for `0xFF`.
 */
const ESCAPE_FF = 0x01;

/**
 Escape second byte standing for `0xFE`.
 */
const ESCAPE_FE = 0x00;

/**
 Fact flag bits, as `encoding.rs` defines them.
 */
/**
 Duration field presence bit.
 */
const FLAG_DURATION = 1 << 0;
/**
 Gain field presence bit.
 */
const FLAG_GAIN = 1 << 1;
/**
 Measured peak field presence bit.
 */
const FLAG_PEAK = 1 << 2;
/**
 Decision kind field presence bit.
 */
const FLAG_KIND = 1 << 3;
/**
 Measuring identity field presence bit.
 */
const FLAG_IDENTITY = 1 << 4;
/**
 Content ID field presence bit.
 */
const FLAG_CONTENT_ID = 1 << 5;
/**
 Gone-day field presence bit.
 */
const FLAG_GONE = 1 << 6;
/**
 All valid presence bits together.
 */
const ALL_FLAGS = FLAG_DURATION | FLAG_GAIN
  | FLAG_PEAK
  | FLAG_KIND
  | FLAG_IDENTITY
  | FLAG_CONTENT_ID
  | FLAG_GONE;

/**
 Exact form of a cache file's name: kind, sixteen lowercase hex installation digits, sixteen lowercase hex file digits.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- Fixed exact cache-file name grammar over one short file name; three anchored groups, no backtracking.
const CACHE_FILE_NAME = /^(facts|listening)-([0-9a-f]{16})-([0-9a-f]{16})$/;

/**
 Name of the file that holds the library's mark, by which a drive is recognized again.
 */
export const LIBRARY_MARK_NAME = 'library-mark';

/**
 Exact form of the mark a first opening writes: thirty-two lowercase hex digits and one line end.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- Fixed exact grammar over one short file; one anchored repetition, no backtracking.
const LIBRARY_MARK = /^[0-9a-f]{32}\n$/;

/**
 Tells whether the content of the library's mark file is the app's exact form.

 @param text - whole content of the file

 @returns whether it is one mark and its line end

 @example
 ```ts
 isLibraryMark('000102030405060708090a0b0c0d0e0f\n',); // true
 ```
 */
export function isLibraryMark(text: string,): boolean {
  return LIBRARY_MARK.test(text,);
}

/**
 Reads the header's magic and version.
 
 @param bytes - first twelve bytes of a cache file
 
 @returns whether the header is current, newer or unrecognized
 
 @example
 ```ts
 headerOf(Buffer.from('MONOAPND\x01\x00\x00\x00', 'binary')); // 'current'
 ```
 */
export function headerOf(bytes: Buffer,): CacheHeader {
  if ((bytes.length < HEADER_BYTES) || (!bytes.subarray(
    0,
    8,
  )
    .equals(FORMAT_MAGIC,)))
    return 'unrecognized';
  /**
 Format version field after the magic.
 */
  const version = bytes.readUInt32LE(8,);
  if (version > CURRENT_VERSION)
    return 'newer';
  return version === CURRENT_VERSION ? 'current' : 'unrecognized';
}

/**
 Parses one exact cache file name, refusing sync conflict copies and temporary names.
 
 @param name - file name inside the hidden folder
 
 @returns the parsed name, or undefined when the name is not the app's exact form
 
 @example
 ```ts
 parseCacheFileName('facts-0000000000000001-0000000000000001'); // { kind: 'facts', ... }
 ```
 */
export function parseCacheFileName(name: string,): CacheFileName | undefined {
  /**
 Name fields from the exact-form match.
 */
  const matched = CACHE_FILE_NAME.exec(name,);
  if (matched === null)
    return undefined;
  return {
    kind: matched[1] === 'facts' ? 'facts' : 'listening',
    installation: matched[2] ?? '',
    fileNumber: matched[3] ?? '',
  };
}

/**
 Takes the next bytes from a payload cursor.
 
 @param cursor - payload cursor
 
 @param length - byte count to take
 
 @returns the bytes, or undefined when the payload ends first
 
 @example
 ```ts
 takeBytes({ bytes: Buffer.from('ab'), offset: 0 }, 1);
 ```
 */
function takeBytes(
  {
    cursor,
    length,
  }: {
    readonly cursor: PayloadCursor;
    readonly length: number;
  },
): Buffer | undefined {
  /**
 End offset of the wanted slice.
 */
  const end = cursor.offset + length;
  if (end
    > cursor.bytes
      .length)
    return undefined;
  /**
 Slice read before advancing.
 */
  const slice = cursor.bytes
    .subarray(
    cursor.offset,
    end,
    );
  cursor.offset = end;
  return slice;
}

/**
 Takes one unsigned byte.
 
 @param cursor - payload cursor
 
 @returns the byte, or undefined when the payload ends first
 */
function takeU8(cursor: PayloadCursor,): number | undefined {
  return takeBytes({
    cursor,
    length: 1,
  },)?.[0];
}

/**
 Takes one little-endian unsigned 32-bit number.
 
 @param cursor - payload cursor
 
 @returns the number, or undefined when the payload ends first
 */
function takeU32(cursor: PayloadCursor,): number | undefined {
  /**
 Four bytes of the field.
 */
  const bytes = takeBytes({
    cursor,
    length: 4,
  },);
  return bytes === undefined ? undefined : bytes.readUInt32LE(0,);
}

/**
 Takes one little-endian unsigned 64-bit number.
 
 @param cursor - payload cursor
 
 @returns the number, or undefined when the payload ends first
 */
function takeU64(cursor: PayloadCursor,): bigint | undefined {
  /**
 Eight bytes of the field.
 */
  const bytes = takeBytes({
    cursor,
    length: 8,
  },);
  return bytes === undefined ? undefined : bytes.readBigUInt64LE(0,);
}

/**
 Takes one little-endian signed 128-bit number.
 
 @param cursor - payload cursor
 
 @returns the number, or undefined when the payload ends first
 */
function takeI128(cursor: PayloadCursor,): bigint | undefined {
  /**
 Sixteen bytes of the field.
 */
  const bytes = takeBytes({
    cursor,
    length: 16,
  },);
  if (bytes === undefined)
    return undefined;
  /**
 Low unsigned 64 bits and high signed 64 bits of the little-endian value.
 */
  const low = bytes.readBigUInt64LE(0,);
  /**
 High signed 64 bits of the value.
 */
  const high = bytes.readBigInt64LE(8,);
  return (high << 64n) + low;
}

/**
 Takes one little-endian 64-bit float.
 
 @param cursor - payload cursor
 
 @returns the number, or undefined when the payload ends first
 */
function takeF64(cursor: PayloadCursor,): number | undefined {
  /**
 Eight bytes of the field.
 */
  const bytes = takeBytes({
    cursor,
    length: 8,
  },);
  return bytes === undefined ? undefined : bytes.readDoubleLE(0,);
}

/**
 Takes one little-endian 32-bit float.
 
 @param cursor - payload cursor
 
 @returns the number, or undefined when the payload ends first
 */
function takeF32(cursor: PayloadCursor,): number | undefined {
  /**
 Four bytes of the field.
 */
  const bytes = takeBytes({
    cursor,
    length: 4,
  },);
  return bytes === undefined ? undefined : bytes.readFloatLE(0,);
}

/**
 Takes a length-prefixed path and decodes its bytes as UTF-8.
 
 @param cursor - payload cursor
 
 @returns the path text, or undefined when the field is cut short
 
 @example
 ```ts
 takePath({ bytes: Buffer.from([1, 0, 0, 0, 0x61]), offset: 0 }); // 'a'
 ```
 */
function takePath(cursor: PayloadCursor,): string | undefined {
  /**
 Byte length of the path that follows.
 */
  const length = takeU32(cursor,);
  if (length === undefined)
    return undefined;
  return takeBytes({
    cursor,
    length,
  },)
    ?.toString('utf8',);
}

/**
 Decodes one verified-layout payload into a fact or listening-state record.
 
 @param payload - unstuffed record payload
 
 @returns the record, or undefined when the payload is malformed or has trailing bytes
 
 @example
 ```ts
 decodePayload(Buffer.alloc(0)); // undefined
 ```
 */
export function decodePayload(payload: Buffer,): CachedRecord | undefined {
  /**
 Cursor over this record's payload bytes.
 */
  const cursor: PayloadCursor = {
    bytes: payload,
    offset: 0,
  };
  /**
 The record's first byte selects its kind.
 */
  const tag = takeU8(cursor,);
  if (tag === 1) {
    /**
 Relative path below the library root.
 */
    const path = takePath(cursor,);
    /**
 Saved playback position in seconds.
 */
    const positionSecs = takeF64(cursor,);
    /**
 Time the record was written.
 */
    const writtenAtNanos = takeI128(cursor,);
    if ((path === undefined) || (positionSecs === undefined)
      || (writtenAtNanos === undefined)
      || (cursor.offset !== payload.length))
      return undefined;
    return {
      kind: 'listening',
      state: {
        path,
        positionSecs,
        writtenAtNanos,
      },
    };
  }
  if (tag !== 0)
    return undefined;
  /**
 Relative path below the library root.
 */
  const path = takePath(cursor,);
  /**
 File size in bytes.
 */
  const size = takeU64(cursor,);
  /**
 File modification time in nanoseconds.
 */
  const timeNanos = takeI128(cursor,);
  /**
 Presence bits of the optional measurement fields.
 */
  const flags = takeU8(cursor,);
  if ((path === undefined) || (size === undefined)
    || (timeNanos === undefined)
    || (flags === undefined)
    || ((flags & (~ALL_FLAGS)) !== 0))
    return undefined;
  /**
 Optional decoded fields in their fixed on-disk order.
 */
  /**
 Decoded duration when its flag is set.
 */
  const durationSecs = (flags & FLAG_DURATION) !== 0 ? takeF64(cursor,) : undefined;
  /**
 Decoded gain when its flag is set.
 */
  const gain = (flags & FLAG_GAIN) !== 0 ? takeF32(cursor,) : undefined;
  /**
 Decoded measured peak when its flag is set.
 */
  const measuredPeak = (flags & FLAG_PEAK) !== 0 ? takeF32(cursor,) : undefined;
  /**
 Decoded decision kind when its flag is set.
 */
  const decisionKind = (flags & FLAG_KIND) !== 0 ? takeU8(cursor,) : undefined;
  /**
 Decoded identity bytes when their flag is set.
 */
  const identityBytes = (flags & FLAG_IDENTITY) !== 0 ? takeBytes({
    cursor,
    length: IDENTITY_BYTES,
  },) : undefined;
  /**
 Decoded content ID bytes when their flag is set.
 */
  const contentIdBytes = (flags & FLAG_CONTENT_ID) !== 0 ? takeBytes({
    cursor,
    length: CONTENT_ID_BYTES,
  },) : undefined;
  /**
 Decoded gone day when its flag is set.
 */
  const goneSinceDay = (flags & FLAG_GONE) !== 0 ? takeU32(cursor,) : undefined;
  if (cursor.offset !== payload.length)
    return undefined;
  if (((flags & FLAG_DURATION) !== 0) && (durationSecs === undefined))
    return undefined;
  if (((flags & FLAG_GAIN) !== 0) && (gain === undefined))
    return undefined;
  if (((flags & FLAG_PEAK) !== 0) && (measuredPeak === undefined))
    return undefined;
  if (((flags & FLAG_KIND) !== 0) && (decisionKind === undefined))
    return undefined;
  if (((flags & FLAG_IDENTITY) !== 0) && (identityBytes === undefined))
    return undefined;
  if (((flags & FLAG_CONTENT_ID) !== 0) && (contentIdBytes === undefined))
    return undefined;
  if (((flags & FLAG_GONE) !== 0) && (goneSinceDay === undefined))
    return undefined;
  return {
    kind: 'fact',
    fact: {
      path,
      size,
      timeNanos,
      ...durationSecs === undefined ? {} : { durationSecs, },
      ...gain === undefined ? {} : { gain, },
      ...measuredPeak === undefined ? {} : { measuredPeak, },
      ...decisionKind === undefined ? {} : { decisionKind, },
      ...identityBytes === undefined ? {} : { measuredByIdentity: identityBytes.toString('hex',), },
      ...contentIdBytes === undefined ? {} : { contentId: contentIdBytes.toString('hex',), },
      ...goneSinceDay === undefined ? {} : { goneSinceDay, },
    },
  };
}

/**
 Reverses the format's byte stuffing; a raw mark byte or a dangling escape makes the payload invalid.
 
 @param encoded - byte-stuffed payload
 
 @returns the payload bytes, or undefined when the stuffing is malformed
 
 @example
 ```ts
 unstuff(Buffer.from([ESCAPE_BYTE, ESCAPE_FF])); // <Buffer ff>
 ```
 */
export function unstuff(encoded: Buffer,): Buffer | undefined {
  /**
 Output bytes, built one stuffed byte or pair at a time.
 */
  const output: number[] = [];
  /**
 Read position in the encoded payload.
 */
  const cursor = { offset: 0, };
  while (cursor.offset < encoded.length) {
    /**
 Next encoded byte.
 */
    const byte = encoded[cursor.offset];
    if ((byte === undefined) || (byte === 0xFF))
      return undefined;
    if (byte === ESCAPE_BYTE) {
      /**
 Second byte of an escape pair.
 */
      const second = encoded[cursor.offset + 1];
      if (second === ESCAPE_FF)
        output.push(0xFF,);
      else if (second === ESCAPE_FE)
        output.push(ESCAPE_BYTE,);
      else
        return undefined;
      cursor.offset += 2;
      continue;
    }
    output.push(byte,);
    cursor.offset += 1;
  }
  return Buffer.from(output,);
}
