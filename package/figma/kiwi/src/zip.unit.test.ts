import {
  crc32,
  deflateRawSync,
  zstdCompressSync,
} from 'node:zlib';
import { existsSync, } from 'node:fs';
import { mkdtempDisposable, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  KiwiDecodeError,
  extractZipEntries,
  parseFigmaFile,
} from '../dist/final/node/index.mjs';

/**
 ZIP local file header signature.
 */
const LOCAL_SIGNATURE = 0x04_03_4B_50;

/**
 ZIP central directory header signature.
 */
const CENTRAL_SIGNATURE = 0x02_01_4B_50;

/**
 ZIP end of central directory signature.
 */
const EOCD_SIGNATURE = 0x06_05_4B_50;

/**
 ZIP64 end of central directory signature.
 */
const ZIP64_EOCD_SIGNATURE = 0x06_06_4B_50;

/**
 ZIP64 end of central directory locator signature.
 */
const ZIP64_LOCATOR_SIGNATURE = 0x07_06_4B_50;

/**
 Extra field identifier carrying ZIP64 sizes and offsets.
 */
const ZIP64_EXTRA_FIELD_ID = 0x00_01;

/**
 Extra field identifier for an unrelated field a writer may place first.
 */
const UNRELATED_EXTRA_FIELD_ID = 0xCA_FE;

/**
 Sentinel a 16-bit ZIP field uses when its value lives in ZIP64 metadata.
 */
const ZIP64_SENTINEL_16 = 0xFF_FF;

/**
 Sentinel a 32-bit ZIP field uses when its value lives in ZIP64 metadata.
 */
const ZIP64_SENTINEL_32 = 0xFF_FF_FF_FF;

/**
 Byte length of an extra field header before its data.
 */
const EXTRA_FIELD_HEADER_LENGTH = 4;

/**
 Byte length of an unsigned 64-bit field.
 */
const UINT64_BYTE_LENGTH = 8;

/**
 Number of values a small 2^32 step adds to the high word of a uint64.
 */
const UINT32_RANGE = 2 ** 32;

/**
 Byte length of one uint32.
 */
const UINT32_BYTE_LENGTH = 4;

/**
 Version needed for ZIP64 features.
 */
const ZIP64_VERSION = 45;

/**
 Byte length of the fixed ZIP64 end of central directory record.
 */
const ZIP64_EOCD_LENGTH = 56;

/**
 Declared byte length after the first 12 bytes of the ZIP64 end of central directory record.
 */
const ZIP64_EOCD_REMAINDER_LENGTH = 44;

/**
 Byte length of the ZIP64 end of central directory locator.
 */
const ZIP64_LOCATOR_LENGTH = 20;

/**
 Byte length of the unrelated extra field placed before the ZIP64 field.
 */
const UNRELATED_EXTRA_FIELD_DATA_LENGTH = 2;

/**
 Byte length of a ZIP local file header before the entry name.
 */
const LOCAL_HEADER_LENGTH = 30;

/**
 Byte length of a ZIP central directory header before the entry name.
 */
const CENTRAL_HEADER_LENGTH = 46;

/**
 Byte length of a ZIP end of central directory record.
 */
const EOCD_LENGTH = 22;

/**
 Compression method of stored ZIP entries.
 */
const METHOD_STORED = 0;

/**
 Compression method of deflated ZIP entries.
 */
const METHOD_DEFLATE = 8;

/**
 Compression method this extractor does not implement.
 */
const METHOD_UNSUPPORTED = 99;

/**
 Byte offset of the little-endian format version in a canvas.fig header.
 */
const CANVAS_VERSION_OFFSET = 8;

/**
 Byte offset of the little-endian schema chunk length in a canvas.fig header.
 */
const CANVAS_SCHEMA_LENGTH_OFFSET = 12;

/**
 Byte offset of the general-purpose bit flag in a ZIP local file header.
 */
const LOCAL_GENERAL_PURPOSE_FLAG_OFFSET = 6;

/**
 Byte offset of the CRC32 field in a ZIP local file header.
 */
const LOCAL_CRC_OFFSET = 14;

/**
 Byte offset of the CRC32 field in a ZIP central directory header.
 */
const CENTRAL_CRC_OFFSET = 16;

/**
 Byte offset of the general-purpose bit flag in a ZIP central directory header.
 */
const CENTRAL_GENERAL_PURPOSE_FLAG_OFFSET = 8;

/**
 General-purpose flag bit 11, marking entry names as UTF-8.
 */
const UTF8_FILE_NAME_FLAG = 0x08_00;

/**
 Entry name the UTF-8 flag test expects to round-trip.
 */
const NON_ASCII_ENTRY_NAME = 'café.txt';

/**
 Repeated-field item count the crafted document declares without payload bytes.
 */
const DECLARED_ITEMS_WITHOUT_PAYLOAD = 5;

/**
 Eight-byte ASCII prelude of a canvas.fig blob.
 */
const CANVAS_PRELUDE = 'fig-kiwi';

/**
 Four-byte little-endian format version written into the fixture canvas.fig header.
 */
const CANVAS_VERSION = 101;

/**
 Deflate-compressed empty Kiwi schema: a definition count of zero.
 */
const EMPTY_SCHEMA_BYTES = new Uint8Array([0,],);

/**
 One entry of a fixture ZIP archive.
 */
type ZipEntryFixture = {
  readonly compressedSizeOverride?: number;
  readonly content: Uint8Array;
  readonly generalPurposeFlag?: number;
  readonly method?: number;
  readonly name: string;
  readonly uncompressedSizeOverride?: number;
  readonly zip64?: boolean;
};

/**
 Byte offsets a fixture archive used, so a test can corrupt one field.
 */
type ZipLayout = {
  readonly archive: Uint8Array;
  readonly centralOffsets: readonly number[];
  readonly localOffsets: readonly number[];
  readonly zip64EocdOffset?: number;
};

/**
 Writes an unsigned 64-bit little-endian value into a view.
 
 @param view - Destination view.
 
 @param offset - Byte offset of the field.
 
 @param value - Value the fixture stores.
 */
function writeUint64LE(view: DataView, offset: number, value: number,): void {
  view.setUint32(offset, value % UINT32_RANGE, true,);
  view.setUint32(offset + UINT32_BYTE_LENGTH, Math.floor(value / UINT32_RANGE,), true,);
}

/**
 Builds a central-directory ZIP64 extra field carrying all three values.
 
 @param uncompressedSize - Entry uncompressed byte length.
 
 @param compressedSize - Entry compressed byte length.
 
 @param localOffset - Byte offset of the local header.
 
 @returns Extra field bytes, preceded by an unrelated field.
 */
function zip64ExtraField(
  {
    compressedSize,
    localOffset,
    uncompressedSize,
  }: {
    readonly compressedSize: number;
    readonly localOffset: number;
    readonly uncompressedSize: number;
  },
): Uint8Array {
  const dataLength = 3 * UINT64_BYTE_LENGTH;
  const unrelatedLength = EXTRA_FIELD_HEADER_LENGTH + UNRELATED_EXTRA_FIELD_DATA_LENGTH;
  const field = new Uint8Array(unrelatedLength + EXTRA_FIELD_HEADER_LENGTH + dataLength,);
  const view = new DataView(field.buffer,);
  view.setUint16(0, UNRELATED_EXTRA_FIELD_ID, true,);
  view.setUint16(2, UNRELATED_EXTRA_FIELD_DATA_LENGTH, true,);
  view.setUint16(unrelatedLength, ZIP64_EXTRA_FIELD_ID, true,);
  view.setUint16(unrelatedLength + 2, dataLength, true,);
  const valuesOffset = unrelatedLength + EXTRA_FIELD_HEADER_LENGTH;
  writeUint64LE(view, valuesOffset, uncompressedSize,);
  writeUint64LE(view, valuesOffset + UINT64_BYTE_LENGTH, compressedSize,);
  writeUint64LE(view, valuesOffset + (2 * UINT64_BYTE_LENGTH), localOffset,);
  return field;
}

/**
 Builds one ZIP local file record.
 
 @param entry - Entry descriptor.
 
 @param nameBytes - Encoded entry name.
 
 @param compressed - Compressed entry payload.
 
 @returns Local record bytes.
 */
function localRecord(
  {
    entry,
    nameBytes,
    compressed,
  }: {
    readonly compressed: Uint8Array;
    readonly entry: ZipEntryFixture;
    readonly nameBytes: Uint8Array;
  },
): Uint8Array {
  const record = new Uint8Array(LOCAL_HEADER_LENGTH + nameBytes.length + compressed.length,);
  const view = new DataView(record.buffer,);
  view.setUint32(0, LOCAL_SIGNATURE, true,);
  view.setUint16(LOCAL_GENERAL_PURPOSE_FLAG_OFFSET, entry.generalPurposeFlag ?? 0, true,);
  view.setUint32(LOCAL_CRC_OFFSET, crc32(entry.content,), true,);
  view.setUint32(18, compressed.length, true,);
  view.setUint32(22, entry.content.length, true,);
  view.setUint16(26, nameBytes.length, true,);
  record.set(nameBytes, LOCAL_HEADER_LENGTH,);
  record.set(compressed, LOCAL_HEADER_LENGTH + nameBytes.length,);
  return record;
}

/**
 Builds one ZIP central directory record.
 
 @param entry - Entry descriptor.
 
 @param nameBytes - Encoded entry name.
 
 @param compressedSize - Compressed payload length.
 
 @param localOffset - Byte offset of the matching local record.
 
 @returns Central record bytes.
 */
function centralRecord(
  {
    entry,
    nameBytes,
    compressedSize,
    localOffset,
  }: {
    readonly compressedSize: number;
    readonly entry: ZipEntryFixture;
    readonly localOffset: number;
    readonly nameBytes: Uint8Array;
  },
): Uint8Array {
  const uncompressedSize = entry.uncompressedSizeOverride ?? entry.content.length;
  const zip64Extra = entry.zip64 === true
    ? zip64ExtraField({ compressedSize, localOffset, uncompressedSize, },)
    : new Uint8Array();
  const record = new Uint8Array(CENTRAL_HEADER_LENGTH + nameBytes.length + zip64Extra.length,);
  const view = new DataView(record.buffer,);
  view.setUint32(0, CENTRAL_SIGNATURE, true,);
  view.setUint16(CENTRAL_GENERAL_PURPOSE_FLAG_OFFSET, entry.generalPurposeFlag ?? 0, true,);
  view.setUint16(10, entry.method ?? METHOD_STORED, true,);
  view.setUint32(CENTRAL_CRC_OFFSET, crc32(entry.content,), true,);
  if (entry.zip64 === true) {
    view.setUint32(20, ZIP64_SENTINEL_32, true,);
    view.setUint32(24, ZIP64_SENTINEL_32, true,);
    view.setUint32(42, ZIP64_SENTINEL_32, true,);
  }
  else {
    view.setUint32(20, compressedSize, true,);
    view.setUint32(24, uncompressedSize, true,);
    view.setUint32(42, localOffset, true,);
  }
  view.setUint16(28, nameBytes.length, true,);
  view.setUint16(30, zip64Extra.length, true,);
  record.set(nameBytes, CENTRAL_HEADER_LENGTH,);
  record.set(zip64Extra, CENTRAL_HEADER_LENGTH + nameBytes.length,);
  return record;
}

/**
 Builds a ZIP archive readable by the package's extractor.
 
 @param entries - Entry descriptors in archive order.
 
 @returns Archive bytes and the offsets of the records a test may corrupt.
 */
function zipArchive(
  {
    entries,
    zip64 = false,
  }: {
    readonly entries: readonly ZipEntryFixture[];
    readonly zip64?: boolean;
  },
): ZipLayout {
  const nameBytes = entries.map(entry => new TextEncoder().encode(entry.name,),);
  const compressed = entries.map((entry,) => entry.method === METHOD_DEFLATE
    ? new Uint8Array(deflateRawSync(entry.content,),)
    : entry.content);
  const locals = entries.map((entry, index,) => localRecord({
    compressed: compressed[index] as Uint8Array,
    entry,
    nameBytes: nameBytes[index] as Uint8Array,
  },),);
  const localOffsets = recordOffsets(locals, 0,);
  const centrals = entries.map((entry, index,) => centralRecord({
    compressedSize: (compressed[index] as Uint8Array).length,
    entry,
    localOffset: localOffsets[index] as number,
    nameBytes: nameBytes[index] as Uint8Array,
  },),);
  const localBytes = concat(locals,);
  const centralBytes = concat(centrals,);
  const centralOffsets = recordOffsets(centrals, localBytes.length,);
  const eocd = new Uint8Array(EOCD_LENGTH,);
  const eocdView = new DataView(eocd.buffer,);
  eocdView.setUint32(0, EOCD_SIGNATURE, true,);
  if (!zip64) {
    eocdView.setUint16(10, entries.length, true,);
    eocdView.setUint32(12, centralBytes.length, true,);
    eocdView.setUint32(16, localBytes.length, true,);
    return {
      archive: concat([localBytes, centralBytes, eocd,],),
      centralOffsets,
      localOffsets,
    };
  }

  const zip64EocdOffset = localBytes.length + centralBytes.length;
  const zip64Eocd = new Uint8Array(ZIP64_EOCD_LENGTH,);
  const zip64View = new DataView(zip64Eocd.buffer,);
  zip64View.setUint32(0, ZIP64_EOCD_SIGNATURE, true,);
  writeUint64LE(zip64View, 4, ZIP64_EOCD_REMAINDER_LENGTH,);
  zip64View.setUint16(12, ZIP64_VERSION, true,);
  zip64View.setUint16(14, ZIP64_VERSION, true,);
  writeUint64LE(zip64View, 24, entries.length,);
  writeUint64LE(zip64View, 32, entries.length,);
  writeUint64LE(zip64View, 40, centralBytes.length,);
  writeUint64LE(zip64View, 48, localBytes.length,);
  const locator = new Uint8Array(ZIP64_LOCATOR_LENGTH,);
  const locatorView = new DataView(locator.buffer,);
  locatorView.setUint32(0, ZIP64_LOCATOR_SIGNATURE, true,);
  writeUint64LE(locatorView, 8, zip64EocdOffset,);
  locatorView.setUint32(16, 1, true,);
  eocdView.setUint16(10, ZIP64_SENTINEL_16, true,);
  eocdView.setUint32(12, ZIP64_SENTINEL_32, true,);
  eocdView.setUint32(16, ZIP64_SENTINEL_32, true,);
  return {
    archive: concat([localBytes, centralBytes, zip64Eocd, locator, eocd,],),
    centralOffsets,
    localOffsets,
    zip64EocdOffset,
  };
}

/**
 Computes the byte offset of each record in a sequence, starting at a given offset.
 
 @param records - Record bytes in order.
 
 @param start - Offset of the first record.
 
 @returns Offset of each record, in the same order.
 */
function recordOffsets(records: readonly Uint8Array[], start: number,): number[] {
  return (function offsets(): number[] {
    const result: number[] = [];
    let cursor = start;
    for (const record of records) {
      result.push(cursor,);
      cursor += record.length;
    }
    return result;
  })();
}

/**
 Concatenates byte arrays.
 
 @param chunks - Byte arrays in order.
 
 @returns Single array holding every byte.
 */
function concat(chunks: readonly Uint8Array[],): Uint8Array {
  const total = chunks.reduce((sum, chunk,) => sum + chunk.length, 0,);
  const result = new Uint8Array(total,);
  let offset = 0;
  for (const chunk of chunks) {
    result.set(chunk, offset,);
    offset += chunk.length;
  }
  return result;
}

/**
 Builds the 16-byte canvas.fig header plus a deflate-compressed empty schema.
 
 @returns canvas.fig bytes the parser accepts.
 */
function canvasFigBytes(): Uint8Array {
  const header = new Uint8Array(16,);
  header.set(new TextEncoder().encode(CANVAS_PRELUDE,), 0,);
  new DataView(header.buffer,).setUint32(CANVAS_VERSION_OFFSET, CANVAS_VERSION, true,);
  const compressedSchema = new Uint8Array(deflateRawSync(EMPTY_SCHEMA_BYTES,),);
  new DataView(header.buffer,).setUint32(CANVAS_SCHEMA_LENGTH_OFFSET, compressedSchema.length, true,);
  return concat([
    header,
    compressedSchema,
  ],);
}

/**
 Builds a canvas.fig blob carrying the given schema and zstd document bytes.
 
 @param schemaBytes - Uncompressed Kiwi schema bytes.
 
 @param documentBytes - Uncompressed Kiwi document bytes.
 
 @returns Complete canvas.fig bytes.
 */
function canvasFigWithDocument(
  {
    documentBytes,
    schemaBytes,
  }: {
    readonly documentBytes: Uint8Array;
    readonly schemaBytes: Uint8Array;
  },
): Uint8Array {
  const header = new Uint8Array(16,);
  header.set(new TextEncoder().encode(CANVAS_PRELUDE,), 0,);
  new DataView(header.buffer,).setUint32(CANVAS_VERSION_OFFSET, CANVAS_VERSION, true,);
  const compressedSchema = new Uint8Array(deflateRawSync(schemaBytes,),);
  new DataView(header.buffer,).setUint32(CANVAS_SCHEMA_LENGTH_OFFSET, compressedSchema.length, true,);
  const compressedDocument = new Uint8Array(zstdCompressSync(documentBytes,),);
  const sizePrefix = new Uint8Array(UINT32_BYTE_LENGTH,);
  new DataView(sizePrefix.buffer,).setUint32(0, compressedDocument.length, true,);
  return concat([
    header,
    compressedSchema,
    sizePrefix,
    compressedDocument,
  ],);
}

/**
 Builds a schema whose Message holds one repeated Item message field.
 
 @returns Kiwi schema bytes with Message and Item definitions.
 */
function repeatedItemSchemaBytes(): Uint8Array {
  return concat([
    new Uint8Array([2,],),
    utf8('Message\0',),
    new Uint8Array([2, 1,],),
    utf8('nodeChanges\0',),
    new Uint8Array([2, 1, 1,],),
    utf8('Item\0',),
    new Uint8Array([2, 1,],),
    utf8('label\0',),
    new Uint8Array([11, 0, 1,],),
  ],);
}

/**
 Encodes text as UTF-8 bytes.
 
 @param text - Source text.
 
 @returns Encoded bytes.
 */
function utf8(text: string,): Uint8Array {
  return new TextEncoder().encode(text,);
}

/**
 Awaits a ZIP extraction refusal and asserts it is a domain error rather than a
 native DataView RangeError.
 
 @param act - Extraction expected to refuse the archive.
 
 @returns Thrown error.
 */
async function zipRefusal(act: () => Promise<unknown>,): Promise<Error> {
  try {
    await act();
  }
  catch (error) {
    expect(error,).toBeInstanceOf(Error,);
    expect(error,).not.toBeInstanceOf(RangeError,);
    return error as Error;
  }
  throw new Error('Expected the archive to be refused',);
}

await describe({
  name: 'figma export archive',
  children: [
    describe({
      name: extractZipEntries.name,
      children: [
        it({
          name: 'decodes a UTF-8 entry name when the general-purpose flag is set',
          fn: async () => {
            const { archive, } = zipArchive({
              entries: [{
                content: utf8('x',),
                generalPurposeFlag: UTF8_FILE_NAME_FLAG,
                name: NON_ASCII_ENTRY_NAME,
              },],
            },);
            const entries = await extractZipEntries(archive,);
            expect([...entries.keys(),],).toEqual([NON_ASCII_ENTRY_NAME,],);
            expect([...await entries.get(NON_ASCII_ENTRY_NAME,) as Uint8Array,],).toEqual([0x78,],);
          },
        },),
        it({
          name: 'extracts stored entries with their bytes',
          fn: async () => {
            const { archive, } = zipArchive({
              entries: [
                { content: utf8('{}',), name: 'meta.json', },
                { content: new Uint8Array(), name: 'thumbnail.png', },
              ],
            },);
            const entries = await extractZipEntries(archive,);
            expect([...entries.keys(),],).toEqual(['meta.json', 'thumbnail.png',],);
            expect([...entries.get('meta.json',) as Uint8Array,],).toEqual([0x7B, 0x7D,],);
            expect(entries.get('thumbnail.png',),).toHaveLength(0,);
          },
        },),
        it({
          name: 'omits directory entries whose names end with a slash',
          fn: async () => {
            const { archive, } = zipArchive({
              entries: [
                { content: new Uint8Array(), name: 'images/', },
                { content: utf8('image',), name: 'images/one.png', },
              ],
            },);
            const entries = await extractZipEntries(archive,);
            expect([...entries.keys(),],).toEqual(['images/one.png',],);
          },
        },),
        it({
          name: 'inflates deflated entries',
          fn: async () => {
            const { archive, } = zipArchive({
              entries: [{ content: utf8('compressed payload',), method: METHOD_DEFLATE, name: 'canvas.fig', },],
            },);
            const entries = await extractZipEntries(archive,);
            const decoded = new TextDecoder().decode(entries.get('canvas.fig',),);
            expect(decoded,).toBe('compressed payload',);
          },
        },),
        it({
          name: 'reads archives whose bytes start inside a larger buffer',
          fn: async () => {
            const { archive, } = zipArchive({ entries: [{ content: utf8('x',), name: 'a.txt', },], },);
            const padded = concat([new Uint8Array([9, 9, 9,],), archive,],);
            const entries = await extractZipEntries(padded.subarray(3,),);
            expect([...entries.get('a.txt',) as Uint8Array,],).toEqual([0x78,],);
          },
        },),
        it({
          name: 'throws for an unsupported compression method',
          fn: async () => {
            const { archive, } = zipArchive({
              entries: [{ content: utf8('x',), method: METHOD_UNSUPPORTED, name: 'a.txt', },],
            },);
            await expect(extractZipEntries(archive,),).rejects.toThrow(
              `Unsupported ZIP compression method ${METHOD_UNSUPPORTED} for "a.txt"`,
            );
          },
        },),
        it({
          name: 'throws when the decompressed size disagrees with the central directory',
          fn: async () => {
            const { archive, } = zipArchive({
              entries: [{ content: utf8('ab',), name: 'a.txt', uncompressedSizeOverride: 5, },],
            },);
            await expect(extractZipEntries(archive,),).rejects.toThrow('Size mismatch for "a.txt": expected 5, got 2',);
          },
        },),
        it({
          name: 'refuses a stored entry whose content does not match its CRC32',
          fn: async () => {
            const entryName = 'a.txt';
            const { archive, localOffsets, } = zipArchive({
              entries: [{ content: utf8('payload',), name: entryName, },],
            },);
            const corrupted = new Uint8Array(archive,);
            const dataOffset = (localOffsets[0] as number)
              + LOCAL_HEADER_LENGTH
              + entryName.length;
            const originalByte = corrupted[dataOffset] as number;
            corrupted[dataOffset] = originalByte ^ 0xFF;
            const refusal = await zipRefusal(() => extractZipEntries(corrupted,),);
            expect(refusal.message,).toContain(`CRC32 mismatch for "${entryName}"`,);
          },
        },),
        it({
          name: 'refuses a deflated entry whose central directory CRC32 does not match',
          fn: async () => {
            const entryName = 'canvas.fig';
            const { archive, centralOffsets, } = zipArchive({
              entries: [{ content: utf8('compressed payload',), method: METHOD_DEFLATE, name: entryName, },],
            },);
            const corrupted = new Uint8Array(archive,);
            const centralCrcOffset = (centralOffsets[0] as number) + CENTRAL_CRC_OFFSET;
            const corruptedCrc = new DataView(corrupted.buffer,).getUint32(
              centralCrcOffset,
              true,
            ) ^ 1;
            new DataView(corrupted.buffer,).setUint32(centralCrcOffset, corruptedCrc, true,);
            const refusal = await zipRefusal(() => extractZipEntries(corrupted,),);
            expect(refusal.message,).toContain(`CRC32 mismatch for "${entryName}"`,);
          },
        },),
        it({
          name: 'throws when the archive carries no end of central directory record',
          fn: async () => {
            const empty = new Uint8Array(EOCD_LENGTH,);
            await expect(extractZipEntries(empty,),).rejects.toThrow('Cannot find ZIP end of central directory',);
          },
        },),
        it({
          name: 'throws when a central directory entry has the wrong signature',
          fn: async () => {
            const { archive, centralOffsets, } = zipArchive({
              entries: [{ content: utf8('x',), name: 'a.txt', },],
            },);
            const corrupted = new Uint8Array(archive,);
            new DataView(corrupted.buffer,).setUint32(centralOffsets[0] as number, LOCAL_SIGNATURE, true,);
            await expect(extractZipEntries(corrupted,),).rejects.toThrow(
              `Invalid central directory entry signature at offset ${centralOffsets[0]}`,
            );
          },
        },),
        it({
          name: 'throws when a local file header has the wrong signature',
          fn: async () => {
            const { archive, localOffsets, } = zipArchive({
              entries: [{ content: utf8('x',), name: 'a.txt', },],
            },);
            const corrupted = new Uint8Array(archive,);
            new DataView(corrupted.buffer,).setUint32(localOffsets[0] as number, CENTRAL_SIGNATURE, true,);
            await expect(extractZipEntries(corrupted,),).rejects.toThrow(
              `Invalid local file header at offset ${localOffsets[0]}`,
            );
          },
        },),
        it({
          name: 'throws a domain error when the central directory offset lies past the archive',
          fn: async () => {
            const malformed = new Uint8Array(EOCD_LENGTH,);
            const view = new DataView(malformed.buffer,);
            view.setUint32(0, EOCD_SIGNATURE, true,);
            view.setUint16(10, 1, true,);
            view.setUint32(16, ZIP64_SENTINEL_32, true,);
            const refusal = await zipRefusal(() => extractZipEntries(malformed,),);
            expect(refusal.message,).toContain('Malformed ZIP archive',);
            expect(refusal.message,).toContain(
              `central directory entry at offset ${ZIP64_SENTINEL_32}`,
            );
          },
        },),
        it({
          name: 'throws a domain error when a local header offset lies past the archive',
          fn: async () => {
            const { archive, centralOffsets, } = zipArchive({
              entries: [{ content: utf8('x',), name: 'a.txt', },],
            },);
            const corrupted = new Uint8Array(archive,);
            const badOffset = archive.length + 100;
            new DataView(corrupted.buffer,).setUint32((centralOffsets[0] as number) + 42, badOffset, true,);
            const refusal = await zipRefusal(() => extractZipEntries(corrupted,),);
            expect(refusal.message,).toContain(`local file header at offset ${badOffset}`,);
          },
        },),
        it({
          name: 'throws a domain error when a ZIP64 sentinel has no matching extra field',
          fn: async () => {
            const { archive, centralOffsets, } = zipArchive({
              entries: [{ content: utf8('x',), name: 'a.txt', },],
            },);
            const corrupted = new Uint8Array(archive,);
            const centralOffset = centralOffsets[0] as number;
            new DataView(corrupted.buffer,).setUint32(centralOffset + 42, ZIP64_SENTINEL_32, true,);
            const refusal = await zipRefusal(() => extractZipEntries(corrupted,),);
            expect(refusal.message,).toContain(`central directory entry "a.txt" at offset ${centralOffset}`,);
            expect(refusal.message,).toContain('no ZIP64 extra field',);
          },
        },),
        it({
          name: 'throws a domain error when a central directory filename runs past the archive',
          fn: async () => {
            const { archive, centralOffsets, } = zipArchive({
              entries: [{ content: utf8('x',), name: 'a.txt', },],
            },);
            const corrupted = new Uint8Array(archive,);
            const centralOffset = centralOffsets[0] as number;
            new DataView(corrupted.buffer,).setUint16(centralOffset + 28, ZIP64_SENTINEL_16, true,);
            const refusal = await zipRefusal(() => extractZipEntries(corrupted,),);
            expect(refusal.message,).toContain(`central directory entry at offset ${centralOffset}`,);
            expect(refusal.message,).toContain(`needs ${CENTRAL_HEADER_LENGTH + ZIP64_SENTINEL_16}`,);
          },
        },),
        it({
          name: 'extracts an entry whose ZIP64 extra field carries its sizes and local offset',
          fn: async () => {
            const { archive, } = zipArchive({
              entries: [{ content: utf8('zip64 payload',), name: 'a.txt', zip64: true, },],
            },);
            const entries = await extractZipEntries(archive,);
            expect(
              new TextDecoder().decode(entries.get('a.txt',),),
            ).toBe('zip64 payload',);
          },
        },),
        it({
          name: 'extracts an archive whose directory location is in the ZIP64 end of central directory record',
          fn: async () => {
            const { archive, } = zipArchive({
              entries: [
                { content: utf8('first',), name: 'a.txt', },
                { content: utf8('second',), name: 'b.txt', },
              ],
              zip64: true,
            },);
            const entries = await extractZipEntries(archive,);
            expect(
              new TextDecoder().decode(entries.get('a.txt',),),
            ).toBe('first',);
            expect(
              new TextDecoder().decode(entries.get('b.txt',),),
            ).toBe('second',);
          },
        },),
        it({
          name: 'throws a domain error for an invalid ZIP64 end of central directory signature',
          fn: async () => {
            const { archive, zip64EocdOffset, } = zipArchive({
              entries: [{ content: utf8('x',), name: 'a.txt', },],
              zip64: true,
            },);
            const corrupted = new Uint8Array(archive,);
            new DataView(corrupted.buffer,).setUint32(zip64EocdOffset as number, LOCAL_SIGNATURE, true,);
            const refusal = await zipRefusal(() => extractZipEntries(corrupted,),);
            expect(refusal.message,).toContain(
              `invalid ZIP64 end of central directory signature at offset ${zip64EocdOffset}`,
            );
          },
        },),
        it({
          name: 'throws a domain error when a ZIP64 end of central directory offset exceeds exact integers',
          fn: async () => {
            const { archive, } = zipArchive({
              entries: [{ content: utf8('x',), name: 'a.txt', },],
              zip64: true,
            },);
            const corrupted = new Uint8Array(archive,);
            const locatorOffset = archive.length - EOCD_LENGTH - ZIP64_LOCATOR_LENGTH;
            const view = new DataView(corrupted.buffer,);
            view.setUint32(locatorOffset + 8, 0, true,);
            view.setUint32(locatorOffset + 12, ZIP64_SENTINEL_32, true,);
            const refusal = await zipRefusal(() => extractZipEntries(corrupted,),);
            expect(refusal.message,).toContain('ZIP64 end of central directory offset',);
            expect(refusal.message,).toContain('exceeds the largest exact JavaScript integer',);
          },
        },),
        it({
          name: 'throws a domain error when a ZIP64 extra field is missing a sentinel value',
          fn: async () => {
            const { archive, centralOffsets, } = zipArchive({
              entries: [{ content: utf8('x',), name: 'a.txt', zip64: true, },],
            },);
            const corrupted = new Uint8Array(archive,);
            const centralOffset = centralOffsets[0] as number;
            const zip64ExtraOffset = centralOffset + CENTRAL_HEADER_LENGTH + 'a.txt'.length
              + EXTRA_FIELD_HEADER_LENGTH + UNRELATED_EXTRA_FIELD_DATA_LENGTH;
            new DataView(corrupted.buffer,).setUint16(zip64ExtraOffset + 2, UINT64_BYTE_LENGTH, true,);
            const refusal = await zipRefusal(() => extractZipEntries(corrupted,),);
            expect(refusal.message,).toContain('is missing compressed size',);
          },
        },),
        it({
          name: 'throws a domain error when an extra field claims more bytes than remain',
          fn: async () => {
            const { archive, centralOffsets, } = zipArchive({
              entries: [{ content: utf8('x',), name: 'a.txt', zip64: true, },],
            },);
            const corrupted = new Uint8Array(archive,);
            const centralOffset = centralOffsets[0] as number;
            const zip64ExtraOffset = centralOffset + CENTRAL_HEADER_LENGTH + 'a.txt'.length
              + EXTRA_FIELD_HEADER_LENGTH + UNRELATED_EXTRA_FIELD_DATA_LENGTH;
            new DataView(corrupted.buffer,).setUint16(zip64ExtraOffset + 2, ZIP64_SENTINEL_16, true,);
            const refusal = await zipRefusal(() => extractZipEntries(corrupted,),);
            expect(refusal.message,).toContain('extra field for "a.txt"',);
            expect(refusal.message,).toContain(`needs ${ZIP64_SENTINEL_16} bytes`,);
          },
        },),
      ],
    },),

    describe({
      name: parseFigmaFile.name,
      children: [
        it({
          name: 'collects the document, metadata, thumbnail, and image entries',
          fn: async () => {
            const { archive, } = zipArchive({
              entries: [
                { content: canvasFigBytes(), name: 'canvas.fig', },
                {
                  content: utf8(JSON.stringify({ file_name: 'demo', },),),
                  name: 'meta.json',
                },
                { content: new Uint8Array([0x89, 0x50,],), name: 'thumbnail.png', },
                { content: new Uint8Array([1,],), name: 'images/one.png', },
                { content: new Uint8Array([2,],), name: 'images/two.png', },
              ],
            },);
            const file = await parseFigmaFile(archive,);
            expect(file.fileType,).toBe('fig',);
            expect(file.meta.fileName,).toBe('demo',);
            expect([...file.images.keys(),],).toEqual(['one.png', 'two.png',],);
            expect([...file.thumbnail,],).toEqual([0x89, 0x50,],);
          },
        },),
        it({
          name: 'ignores a directory entry under images instead of making an empty image name',
          fn: async () => {
            const { archive, } = zipArchive({
              entries: [
                { content: canvasFigBytes(), name: 'canvas.fig', },
                { content: utf8('{}',), name: 'meta.json', },
                { content: new Uint8Array(), name: 'images/', },
                { content: new Uint8Array([1,],), name: 'images/one.png', },
              ],
            },);
            const file = await parseFigmaFile(archive,);
            expect([...file.images.keys(),],).toEqual(['one.png',],);
          },
        },),
        it({
          name: 'returns empty thumbnail bytes when the archive carries none',
          fn: async () => {
            const { archive, } = zipArchive({
              entries: [
                { content: canvasFigBytes(), name: 'canvas.fig', },
                { content: utf8('{}',), name: 'meta.json', },
              ],
            },);
            const file = await parseFigmaFile(archive,);
            expect(file.thumbnail,).toHaveLength(0,);
          },
        },),
        it({
          name: 'refuses a document whose repeated field declares more items than bytes remain',
          fn: async () => {
            const { archive, } = zipArchive({
              entries: [
                {
                  content: canvasFigWithDocument({
                    documentBytes: new Uint8Array([0x01, DECLARED_ITEMS_WITHOUT_PAYLOAD,],),
                    schemaBytes: repeatedItemSchemaBytes(),
                  },),
                  name: 'canvas.fig',
                },
                { content: utf8('{}',), name: 'meta.json', },
              ],
            },);
            let caught: unknown;
            try {
              await parseFigmaFile(archive,);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(KiwiDecodeError,);
            const refusedMessage = (caught as Error).message;
            expect(refusedMessage,).toContain(`declares ${String(DECLARED_ITEMS_WITHOUT_PAYLOAD,)} items`,);
            expect(refusedMessage,).toContain('0 bytes remain',);
          },
        },),
        it({
          name: 'throws when canvas.fig is missing',
          fn: async () => {
            const { archive, } = zipArchive({ entries: [{ content: utf8('{}',), name: 'meta.json', },], },);
            await expect(parseFigmaFile(archive,),).rejects.toThrow('Missing canvas.fig in Figma export file',);
          },
        },),
        it({
          name: 'throws when meta.json is missing',
          fn: async () => {
            const { archive, } = zipArchive({ entries: [{ content: canvasFigBytes(), name: 'canvas.fig', },], },);
            await expect(parseFigmaFile(archive,),).rejects.toThrow('Missing meta.json in Figma export file',);
          },
        },),
        it({
          name: 'reads an export archive from a file path',
          fn: async () => {
            const { archive, } = zipArchive({
              entries: [
                { content: canvasFigBytes(), name: 'canvas.fig', },
                { content: utf8('{}',), name: 'meta.json', },
              ],
            },);
            // The fixture directory removes itself when this test's scope exits, even on a throw, so a failing run
            // leaves no `figma-kiwi-parse-*` folder behind in the shared scratch root.
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'figma-kiwi-parse-',),);
            const path = join(directory.path, 'fixture.fig',);
            await writeFile(path, archive,);
            const file = await parseFigmaFile(path,);
            expect(file.fileType,).toBe('fig',);
            expect(file.canvasVersion,).toBe(CANVAS_VERSION,);
            expect(file.document,).toBeTypeOf('symbol',);
          },
        },),
        it({
          name: 'removes the fixture directory when the test body throws',
          fn: async () => {
            let directoryPath = '';
            await expect(
              (async function createAndThrow(): Promise<void> {
                await using directory = await mkdtempDisposable(join(scratchRoot(), 'figma-kiwi-parse-',),);
                directoryPath = directory.path;
                throw new Error('fixture probe',);
              })(),
            ).rejects.toThrow('fixture probe',);
            expect(existsSync(directoryPath),).toBe(false);
          },
        },),
      ],
    },),
  ],
},);
