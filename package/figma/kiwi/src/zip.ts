/**
 Minimal ZIP extraction for Figma export archives.
 
 @example
 ```ts
 const entries = await extractZipEntries(await readFile('design.fig'));
 ```
 */

import { ensureZipRange, } from './zip-archive-reads.ts';
import { readEntryContent, } from './zip-entry-content.ts';
import { fileEntriesOnly, } from './zip-file-entries.ts';
import {
  parseCentralDirectoryLocation,
  resolveCentralEntryValues,
} from './zip64-metadata.ts';

/**
 End of central directory signature.
 */
const EOCD_SIGNATURE = 0x06_05_4B_50;

/**
 Central directory file header signature.
 */
const CENTRAL_DIRECTORY_SIGNATURE = 0x02_01_4B_50;

/**
 Minimum EOCD record byte length.
 */
const EOCD_MIN_LENGTH = 22;

/**
 Central directory fixed header byte length.
 */
const CENTRAL_DIRECTORY_HEADER_LENGTH = 46;

/**
 Central directory general-purpose bit-flag offset.
 */
const CENTRAL_GENERAL_PURPOSE_FLAG_OFFSET = 8;

/**
 Central directory CRC32 field offset.
 */
const CENTRAL_CRC32_OFFSET = 16;

/**
 General-purpose bit flag marking ZIP entry names as UTF-8.
 */
const UTF8_FILE_NAME_FLAG = 0x08_00;

/**
 Central directory compression-method offset.
 */
const CENTRAL_COMPRESSION_METHOD_OFFSET = 10;

/**
 Central directory compressed-size offset.
 */
const CENTRAL_COMPRESSED_SIZE_OFFSET = 20;

/**
 Central directory uncompressed-size offset.
 */
const CENTRAL_UNCOMPRESSED_SIZE_OFFSET = 24;

/**
 Central directory filename-length offset.
 */
const CENTRAL_FILE_NAME_LENGTH_OFFSET = 28;

/**
 Central directory extra-length offset.
 */
const CENTRAL_EXTRA_LENGTH_OFFSET = 30;

/**
 Central directory comment-length offset.
 */
const CENTRAL_COMMENT_LENGTH_OFFSET = 32;

/**
 Central directory local-header-offset field.
 */
const CENTRAL_LOCAL_HEADER_OFFSET = 42;

/**
 ZIP entry pair for output map construction.
 
 @example
 ```ts
 const entry: ZipEntryPair = ['meta.json', new Uint8Array()];
 ```
 */
type ZipEntryPair = readonly [
  string,
  Uint8Array
];

/**
 Parsed central directory entry plus next cursor offset.
 
 @example
 ```ts
 const parsed: ParsedZipEntry = { entry: ['a', new Uint8Array()], nextOffset: 1 };
 ```
 */
type ParsedZipEntry = {
  readonly contentPromise: Promise<Uint8Array>;
  readonly fileName: string;
  readonly nextOffset: number;
};

/**
 Extracts entries from a ZIP buffer.
 
 @param buffer - Raw ZIP file content.
 
 @returns Map from entry name to decompressed content.
 
 @example
 ```ts
 const entries = await extractZipEntries(await readFile('design.fig'));
 ```
 */
export async function extractZipEntries(buffer: Uint8Array,): Promise<Map<string, Uint8Array>> {
  /**
   Structured view over ZIP bytes.
   */
  const view = new DataView(
    buffer.buffer,
    buffer.byteOffset,
    buffer.byteLength,
  );
  /**
   EOCD offset.
   */
  const eocdOffset = findEocdOffset({
    view,
    bufferLength: buffer.length,
  },);
  /**
   Central directory location from EOCD or ZIP64 metadata.
   */
  const location = parseCentralDirectoryLocation({
    bufferLength: buffer.length,
    eocdOffset,
    view,
  },);

  /**
   Parsed central directory entries before directory entries are dropped.
   */
  const entries = await parseCentralDirectory({
    buffer,
    view,
    centralDirectoryOffset: location.centralDirectoryOffset,
    centralDirectoryEntries: location.centralDirectoryEntries,
  },);
  return new Map(fileEntriesOnly(entries,),);
}

/**
 Finds EOCD record offset.
 
 @param view - DataView.
 
 @param bufferLength - Buffer length.
 
 @returns EOCD offset.
 
 @example
 ```ts
 findEocdOffset({ view: new DataView(new ArrayBuffer(0)), bufferLength: 0 });
 ```
 */
function findEocdOffset(
  {
    view,
    bufferLength,
  }: {
    readonly bufferLength: number;
    readonly view: DataView;
  },
): number {
  for (let offset = bufferLength - EOCD_MIN_LENGTH; offset >= 0; offset--) {
    if (view.getUint32(
      offset,
      true,
    ) === EOCD_SIGNATURE)
      return offset;
  }
  throw new Error('Cannot find ZIP end of central directory');
}

/**
 Parses central directory entries.
 
 @param buffer - ZIP bytes.
 
 @param view - ZIP DataView.
 
 @param centralDirectoryOffset - Directory offset.
 
 @param centralDirectoryEntries - Entry count.
 
 @returns {@link ZipEntryPair} entries for map construction.
 
 @example
 ```ts
 parseCentralDirectory({ buffer: new Uint8Array(), view: new DataView(new ArrayBuffer(0)), centralDirectoryOffset: 0, centralDirectoryEntries: 0 });
 // []
 ```
 */
function parseCentralDirectory(
  {
    buffer,
    view,
    centralDirectoryOffset,
    centralDirectoryEntries,
  }: {
    readonly buffer: Uint8Array;
    readonly centralDirectoryEntries: number;
    readonly centralDirectoryOffset: number;
    readonly view: DataView;
  },
): Promise<readonly ZipEntryPair[]> {
  /**
   Parsed entry pair promises.
   */
  const entryPromises: Promise<ZipEntryPair>[] = [];
  for (let entryIndex = 0, offset = centralDirectoryOffset; entryIndex < centralDirectoryEntries; entryIndex++) {
    /**
     Parsed entry metadata and next central directory cursor.
     */
    const parsed = parseCentralEntry({
      buffer,
      view,
      offset,
    },);
    entryPromises.push(zipEntryPair({ parsed, },),);
    offset = parsed.nextOffset;
  }
  return Promise.all(entryPromises,);
}

/**
 Parses one central directory entry.
 
 @param buffer - ZIP bytes.
 
 @param view - ZIP DataView.
 
 @param offset - Central entry offset.
 
 @returns {@link ParsedZipEntry} with next offset.
 
 @example
 ```ts
 parseCentralEntry({ buffer: new Uint8Array(), view: new DataView(new ArrayBuffer(0)), offset: 0 });
 ```
 */
function parseCentralEntry(
  {
    buffer,
    view,
    offset,
  }: {
    readonly buffer: Uint8Array;
    readonly offset: number;
    readonly view: DataView;
  },
): ParsedZipEntry {
  ensureZipRange({
    bufferLength: buffer.length,
    length: CENTRAL_DIRECTORY_HEADER_LENGTH,
    offset,
    what: 'central directory entry',
  },);
  if (view.getUint32(
    offset,
    true,
  ) !== CENTRAL_DIRECTORY_SIGNATURE)
    throw new Error(`Invalid central directory entry signature at offset ${offset}`);

  /**
   Compression method.
   */
  const compressionMethod = view.getUint16(
    offset + CENTRAL_COMPRESSION_METHOD_OFFSET,
    true,
  );
  /**
   Expected CRC32 of the decompressed entry bytes.
   */
  const expectedCrc32 = view.getUint32(
    offset + CENTRAL_CRC32_OFFSET,
    true,
  );
  /**
   Compressed byte length, or a ZIP64 sentinel.
   */
  const compressedSizeField = view.getUint32(
    offset + CENTRAL_COMPRESSED_SIZE_OFFSET,
    true,
  );
  /**
   Expected uncompressed byte length, or a ZIP64 sentinel.
   */
  const uncompressedSizeField = view.getUint32(
    offset + CENTRAL_UNCOMPRESSED_SIZE_OFFSET,
    true,
  );
  /**
   Filename byte length.
   */
  const fileNameLength = view.getUint16(
    offset + CENTRAL_FILE_NAME_LENGTH_OFFSET,
    true,
  );
  /**
   Extra field byte length.
   */
  const extraLength = view.getUint16(
    offset + CENTRAL_EXTRA_LENGTH_OFFSET,
    true,
  );
  /**
   Comment byte length.
   */
  const commentLength = view.getUint16(
    offset + CENTRAL_COMMENT_LENGTH_OFFSET,
    true,
  );
  /**
   Local file header offset, or a ZIP64 sentinel.
   */
  const localHeaderOffsetField = view.getUint32(
    offset + CENTRAL_LOCAL_HEADER_OFFSET,
    true,
  );
  ensureZipRange({
    bufferLength: buffer.length,
    length: CENTRAL_DIRECTORY_HEADER_LENGTH
      + fileNameLength
      + extraLength
      + commentLength,
    offset,
    what: 'central directory entry',
  },);
  /**
   Start offset of the central entry filename.
   */
  const fileNameStart = offset + CENTRAL_DIRECTORY_HEADER_LENGTH;
  /**
   General-purpose bit flag of this central directory entry.
   */
  const generalPurposeFlag = view.getUint16(
    offset + CENTRAL_GENERAL_PURPOSE_FLAG_OFFSET,
    true,
  );
  /**
   Decoded filename, UTF-8 when flag bit 11 is set and windows-1252 otherwise.
   */
  const fileName = new TextDecoder(
    ((generalPurposeFlag & UTF8_FILE_NAME_FLAG) === 0) ? 'windows-1252' : 'utf8',
  ).decode(buffer.subarray(
    fileNameStart,
    fileNameStart + fileNameLength,
  ),);
  /**
   Entry sizes and local header offset after resolving ZIP64 sentinels.
   */
  const {
    compressedSize,
    localHeaderOffset,
    uncompressedSize,
  } = resolveCentralEntryValues({
    centralOffset: offset,
    compressedSize: compressedSizeField,
    extraLength,
    extraOffset: fileNameStart + fileNameLength,
    fileName,
    localHeaderOffset: localHeaderOffsetField,
    uncompressedSize: uncompressedSizeField,
    view,
  },);
  /**
   Decompressed entry content.
   */
  const contentPromise = readEntryContent({
    buffer,
    view,
    fileName,
    compressionMethod,
    compressedSize,
    expectedCrc32,
    uncompressedSize,
    localHeaderOffset,
  },);

  return {
    contentPromise,
    fileName,
    nextOffset: offset + CENTRAL_DIRECTORY_HEADER_LENGTH
      + fileNameLength
      + extraLength
      + commentLength,
  };
}

/**
 Resolves parsed ZIP entry metadata into output pair.
 
 @param parsed - {@link ParsedZipEntry} metadata.
 
 @returns {@link ZipEntryPair} with decompressed content.
 
 @example
 ```ts
 await zipEntryPair({ parsed: { fileName: 'x', contentPromise: Promise.resolve(new Uint8Array()), nextOffset: 0 } });
 ```
 */
async function zipEntryPair({ parsed, }: { readonly parsed: ParsedZipEntry; },): Promise<ZipEntryPair> {
  return [
    parsed.fileName,
    await parsed.contentPromise,
  ];
}
