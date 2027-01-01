/**
 canvas.fig header and payload parsing.
 
 @example
 ```ts
 parseCanvasHeader(new Uint8Array([102, 105, 103, 45, 107, 105, 119, 105, 101, 0, 0, 0, 0, 0, 0, 0])).fileType;
 // 'fig'
 ```
 */

import { promisify, } from 'node:util';
import {
  inflateRaw,
  zstdDecompress,
} from 'node:zlib';

import { caughtValueText as caughtErrorMessage, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { FigmaFileType, } from './types.ts';

//region Logging

/**
 Logger for this module, re-tagged with the enclosing function name at each
 site.
 */
const canvasLogger = tagged({ tag: 'figma-kiwi-canvas', },);

//endregion Logging

/**
 Eight-byte ASCII prelude at the start of canvas.fig for each Figma file type.
 
 The prelude is followed by a little-endian uint32 format version (see {@link CanvasHeader.version}),
 so it never includes a version letter: version 101 is the ASCII byte `e` and version 106 is `j`,
 which made the first nine bytes look like the nine-character magic `fig-kiwie` or `fig-kiwij`.
 
 @example
 ```ts
 CANVAS_FIG_MAGIC.fig;
 // 'fig-kiwi'
 ```
 */
export const CANVAS_FIG_MAGIC = {
  deck: 'fig-deck',
  fig: 'fig-kiwi',
  jam: 'fig-jam.',
} as const;

/**
 Byte offset where deflate-compressed schema starts in canvas.fig.
 
 @example
 ```ts
 CANVAS_HEADER_SIZE;
 // 16
 ```
 */
export const CANVAS_HEADER_SIZE = 16;

/**
 Byte length of the ASCII prelude that identifies the file type.
 */
const PRELUDE_LENGTH = 8;

/**
 Byte length of the little-endian uint32 format version that follows the prelude.
 */
const VERSION_LENGTH = 4;

/**
 Byte length of the little-endian uint32 schema chunk length that follows the version.
 */
const SCHEMA_CHUNK_LENGTH_LENGTH = 4;

/**
 Byte offset of the little-endian uint32 schema chunk length in the header.
 */
const SCHEMA_CHUNK_LENGTH_OFFSET = PRELUDE_LENGTH + VERSION_LENGTH;

/**
 Byte length of zstd size prefix before frame data.
 */
const ZSTD_SIZE_PREFIX_LENGTH = 4;

/**
 First byte of Zstandard frame magic.
 */
const ZSTD_MAGIC_BYTE_ONE = 0x28;

/**
 Second byte of Zstandard frame magic.
 */
const ZSTD_MAGIC_BYTE_TWO = 0xB5;

/**
 Third byte of Zstandard frame magic.
 */
const ZSTD_MAGIC_BYTE_THREE = 0x2F;

/**
 Fourth byte of Zstandard frame magic.
 */
const ZSTD_MAGIC_BYTE_FOUR = 0xFD;

/**
 Async raw-deflate decompressor.
 */
const inflateRawAsync = promisify(inflateRaw,);

/**
 Async Zstandard decompressor.
 */
const zstdDecompressAsync = promisify(zstdDecompress,);

/**
 Zstandard frame magic bytes.
 */
const ZSTD_MAGIC = new Uint8Array([
  ZSTD_MAGIC_BYTE_ONE,
  ZSTD_MAGIC_BYTE_TWO,
  ZSTD_MAGIC_BYTE_THREE,
  ZSTD_MAGIC_BYTE_FOUR,
],);

/**
 Parsed canvas.fig header.
 
 @example
 ```ts
 const header: CanvasHeader = { fileType: 'fig', schemaChunkLength: 0, version: 101 };
 ```
 */
export type CanvasHeader = {
  readonly fileType: FigmaFileType;
  /**
   Little-endian uint32 byte length of the deflate-compressed schema chunk that follows the header.
   */
  readonly schemaChunkLength: number;
  /**
   Little-endian uint32 format version stored right after the prelude.
   
   Figma raises it over time (101 in older exports, 106 in October 2026 exports), and every value is accepted.
   */
  readonly version: number;
};

/**
 Parsed canvas.fig payload sections.
 
 @example
 ```ts
 const parsed: CanvasFigSections = { fileType: 'fig', version: 101, schemaBytes: new Uint8Array(), documentBytes: new Uint8Array() };
 ```
 */
export type CanvasFigSections = {
  readonly documentBytes: Uint8Array;
  readonly fileType: FigmaFileType;
  readonly schemaBytes: Uint8Array;
  readonly version: number;
};

/**
 Parses 16-byte header of a canvas.fig binary blob.
 
 The header is an 8-byte ASCII prelude naming the file type, a little-endian uint32 format version,
 and a 4-byte length of the schema chunk that follows.
 
 @param data - Raw canvas.fig bytes.
 
 @returns {@link CanvasHeader} file type, format version, and schema chunk length.
 
 @throws When data is shorter than the header, or the prelude is none of {@link CANVAS_FIG_MAGIC}.
 
 @example
 ```ts
 parseCanvasHeader(new Uint8Array([102, 105, 103, 45, 107, 105, 119, 105, 106, 0, 0, 0, 0, 0, 0, 0])).version;
 // 106
 ```
 */
export function parseCanvasHeader(data: Uint8Array,): CanvasHeader {
  if (data.length < CANVAS_HEADER_SIZE)
    throw new Error(`canvas.fig header too short: ${data.length} bytes (need ${CANVAS_HEADER_SIZE})`);

  /**
   ASCII-decoded prelude.
   */
  const magic = new TextDecoder('ascii',).decode(data.subarray(
    0,
    PRELUDE_LENGTH,
  ),);
  /**
   File type resolved from prelude.
   */
  const fileType = fileTypeFromMagic({ magic, },);
  /**
   Format version stored after the prelude.
   */
  const version = new DataView(
    data.buffer,
    data.byteOffset + PRELUDE_LENGTH,
    VERSION_LENGTH,
  ).getUint32(
    0,
    true,
  );
  /**
   Byte length of the deflate-compressed schema chunk stored after the version.
   */
  const schemaChunkLength = new DataView(
    data.buffer,
    data.byteOffset + SCHEMA_CHUNK_LENGTH_OFFSET,
    SCHEMA_CHUNK_LENGTH_LENGTH,
  ).getUint32(
    0,
    true,
  );
  return {
    fileType,
    schemaChunkLength,
    version,
  };
}

/**
 Parses canvas.fig binary blob into schema and document bytes.
 
 @param canvasData - Raw canvas.fig bytes.
 
 @returns parsed {@link CanvasFigSections} (file type, format version, schema bytes, and document bytes).
 
 @example
 ```ts
 const sections = await parseCanvasFig(await readFile('canvas.fig'));
 ```
 */
export async function parseCanvasFig(canvasData: Uint8Array,): Promise<CanvasFigSections> {
  /**
   File type, format version, and schema chunk length pulled from header.
   */
  const {
    fileType,
    schemaChunkLength,
    version,
  } = parseCanvasHeader(canvasData,);
  /**
   End offset of the deflate-compressed schema chunk the header declares.
   */
  const schemaEnd = CANVAS_HEADER_SIZE + schemaChunkLength;
  if (schemaEnd > canvasData.length) {
    throw new Error(
      `canvas.fig header declares a ${String(schemaChunkLength)}-byte schema chunk, `
        + `but only ${String(canvasData.length - CANVAS_HEADER_SIZE)} bytes follow the header`,
    );
  }
  /**
   Deflate-compressed schema slice bounded by the header's schema chunk length.
   */
  const compressedSchema = canvasData.subarray(
    CANVAS_HEADER_SIZE,
    schemaEnd,
  );
  /**
   Bytes after the schema chunk: an optional 4-byte size prefix and zstd frame.
   */
  const remainingBytes = canvasData.length - schemaEnd;
  /**
   Start offset of the zstd document frame, after the 4-byte size prefix.
   */
  const zstdOffset = schemaEnd + ZSTD_SIZE_PREFIX_LENGTH;
  if ((remainingBytes > 0) && (remainingBytes <= ZSTD_SIZE_PREFIX_LENGTH)) {
    throw new Error(
      `canvas.fig document size prefix at offset ${String(schemaEnd)} is truncated: `
        + `${String(remainingBytes)} of ${String(ZSTD_SIZE_PREFIX_LENGTH)} bytes follow the schema chunk`,
    );
  }
  /**
   Whether a size-prefixed zstd document follows the schema chunk.
   */
  const hasDocument = remainingBytes > ZSTD_SIZE_PREFIX_LENGTH;
  if (hasDocument && (!zstdMagicMatches({
    canvasData,
    offset: zstdOffset,
  },))) {
    throw new Error(
      `canvas.fig document section at offset ${String(zstdOffset)} does not start with the zstd frame magic `
        + `(schema chunk length ${String(schemaChunkLength)})`,
    );
  }
  /**
   Decompressed schema bytes.
   */
  const schemaBytes = await inflateSchema({ compressedSchema, },);
  /**
   Decompressed document bytes.
   */
  const documentBytes = hasDocument
    ? await decompressZstd(zstdPayload({
      canvasData,
      zstdOffset,
    },),)
    : new Uint8Array();

  return {
    documentBytes,
    fileType,
    schemaBytes,
    version,
  };
}

/**
 Decompresses a single zstd frame with Node's built-in zlib.
 
 @param data - Zstd-compressed frame bytes.
 
 @returns Decompressed document bytes.
 
 @example
 ```ts
 await decompressZstd(new Uint8Array());
 ```
 */
export async function decompressZstd(data: Uint8Array,): Promise<Uint8Array> {
  /**
   Decompressed Zstandard frame.
   */
  const decompressed = await zstdDecompressAsync(Buffer.from(data,),);
  return new Uint8Array(decompressed,);
}

/**
 Resolves file type from magic string.
 
 @param magic - Eight-byte prelude decoded as text.
 
 @returns {@link FigmaFileType}.
 
 @throws When the prelude is none of {@link CANVAS_FIG_MAGIC}; the message quotes the prelude and lists the accepted ones.
 
 @example
 ```ts
 fileTypeFromMagic({ magic: 'fig-kiwi' });
 // 'fig'
 ```
 */
function fileTypeFromMagic({ magic, }: { readonly magic: string; },): FigmaFileType {
  if (magic === CANVAS_FIG_MAGIC.fig)
    return 'fig';
  if (magic === CANVAS_FIG_MAGIC.deck)
    return 'deck';
  if (magic === CANVAS_FIG_MAGIC.jam)
    return 'jam';
  throw new Error(
    `Unknown canvas.fig magic: ${JSON.stringify(magic,)} in the first ${PRELUDE_LENGTH} bytes of canvas.fig; `
      + `accepted: ${JSON.stringify(CANVAS_FIG_MAGIC.fig,)} (fig), ${JSON.stringify(CANVAS_FIG_MAGIC.deck,)} (deck), `
      + `${JSON.stringify(CANVAS_FIG_MAGIC.jam,)} (jam), each followed by a little-endian uint32 version of any value`,
  );
}

/**
 Returns whether zstd magic bytes match at offset.
 
 @param canvasData - Canvas bytes.
 
 @param offset - Candidate offset.
 
 @returns Whether magic matches.
 
 @example
 ```ts
 zstdMagicMatches({ canvasData: new Uint8Array([0x28, 0xB5, 0x2F, 0xFD]), offset: 0 });
 // true
 ```
 */
function zstdMagicMatches(
  {
    canvasData,
    offset,
  }: {
    readonly canvasData: Uint8Array;
    readonly offset: number;
  },
): boolean {
  return ZSTD_MAGIC.every(function byteMatches(
    byte,
    index,
  ): boolean {
    return canvasData[offset + index] === byte;
  },);
}

/**
 Inflates schema bytes and logs failures before rethrowing.
 
 @param compressedSchema - Compressed schema bytes.
 
 @returns Decompressed schema bytes.
 
 @example
 ```ts
 inflateSchema({ compressedSchema: new Uint8Array() });
 ```
 */
async function inflateSchema({ compressedSchema, }: { readonly compressedSchema: Uint8Array; },): Promise<Uint8Array> {
  try {
    /**
     Inflated schema bytes.
     */
    const inflatedSchema = await inflateRawAsync(Buffer.from(compressedSchema,),);
    return new Uint8Array(inflatedSchema,);
  }
  catch (error) {
    tagged({
      tag: inflateSchema.name,
      l: canvasLogger,
    },)
      .warn(`schema inflate failed: ${caughtErrorMessage(error,)}`,);
    throw error;
  }
}

/**
 Extracts zstd payload slice from canvas data.
 
 @param canvasData - Canvas bytes.
 
 @param zstdOffset - Zstandard frame offset.
 
 @returns Bounded zstd frame bytes.
 
 @example
 ```ts
 zstdPayload({ canvasData: new Uint8Array(20), zstdOffset: 4 });
 ```
 */
function zstdPayload(
  {
    canvasData,
    zstdOffset,
  }: {
    readonly canvasData: Uint8Array;
    readonly zstdOffset: number;
  },
): Uint8Array {
  /**
   Offset of little-endian zstd size prefix.
   */
  const sizePrefixOffset = zstdOffset - ZSTD_SIZE_PREFIX_LENGTH;
  /**
   Declared compressed zstd size.
   */
  const zstdSize = new DataView(
    canvasData.buffer,
    canvasData.byteOffset + sizePrefixOffset,
    ZSTD_SIZE_PREFIX_LENGTH,
  ).getUint32(
    0,
    true,
  );
  return canvasData.subarray(
    zstdOffset,
    zstdOffset + zstdSize,
  );
}
