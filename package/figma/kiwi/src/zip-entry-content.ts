/**
 Reads, decompresses, and verifies one ZIP entry's content.
 
 @example
 ```ts
 await readEntryContent({ buffer: new Uint8Array(), view: new DataView(new ArrayBuffer(0)), fileName: 'x', compressionMethod: 0, compressedSize: 0, expectedCrc32: 0, uncompressedSize: 0, localHeaderOffset: 0 });
 ```
 */

import { promisify, } from 'node:util';
import {
  crc32,
  inflateRaw,
} from 'node:zlib';

import { ensureZipRange, } from './zip-archive-reads.ts';

/**
 Local file header signature.
 */
const LOCAL_FILE_SIGNATURE = 0x04_03_4B_50;

/**
 Local header fixed byte length.
 */
const LOCAL_HEADER_LENGTH = 30;

/**
 Local header filename-length offset.
 */
const LOCAL_FILE_NAME_LENGTH_OFFSET = 26;

/**
 Local header extra-length offset.
 */
const LOCAL_EXTRA_LENGTH_OFFSET = 28;

/**
 Stored ZIP compression method.
 */
const ZIP_METHOD_STORED = 0;

/**
 Deflate ZIP compression method.
 */
const ZIP_METHOD_DEFLATE = 8;

/**
 Async raw-deflate decompressor.
 */
const inflateRawAsync = promisify(inflateRaw,);

/**
 Reads and decompresses one entry content.
 
 @param buffer - ZIP bytes.
 
 @param view - ZIP DataView.
 
 @param fileName - Entry filename.
 
 @param compressionMethod - Compression method.
 
 @param compressedSize - Compressed byte length.
 
 @param expectedCrc32 - CRC32 recorded in the central directory.
 
 @param uncompressedSize - Uncompressed byte length.
 
 @param localHeaderOffset - Local header offset.
 
 @returns Decompressed entry content.
 
 @example
 ```ts
 readEntryContent({ buffer: new Uint8Array(), view: new DataView(new ArrayBuffer(0)), fileName: 'x', compressionMethod: 0, compressedSize: 0, expectedCrc32: 0, uncompressedSize: 0, localHeaderOffset: 0 });
 ```
 */
export async function readEntryContent(
  {
    buffer,
    view,
    fileName,
    compressionMethod,
    compressedSize,
    expectedCrc32,
    uncompressedSize,
    localHeaderOffset,
  }: {
    readonly buffer: Uint8Array;
    readonly compressedSize: number;
    readonly compressionMethod: number;
    readonly expectedCrc32: number;
    readonly fileName: string;
    readonly localHeaderOffset: number;
    readonly uncompressedSize: number;
    readonly view: DataView;
  },
): Promise<Uint8Array> {
  ensureZipRange({
    bufferLength: buffer.length,
    length: LOCAL_HEADER_LENGTH,
    offset: localHeaderOffset,
    what: 'local file header',
  },);
  if (view.getUint32(
    localHeaderOffset,
    true,
  ) !== LOCAL_FILE_SIGNATURE)
    throw new Error(`Invalid local file header at offset ${localHeaderOffset}`);

  /**
   Local filename byte length.
   */
  const localFileNameLength = view.getUint16(
    localHeaderOffset + LOCAL_FILE_NAME_LENGTH_OFFSET,
    true,
  );
  /**
   Local extra field byte length.
   */
  const localExtraLength = view.getUint16(
    localHeaderOffset + LOCAL_EXTRA_LENGTH_OFFSET,
    true,
  );
  ensureZipRange({
    bufferLength: buffer.length,
    length: LOCAL_HEADER_LENGTH
      + localFileNameLength
      + localExtraLength,
    offset: localHeaderOffset,
    what: 'local file header',
  },);
  /**
   Entry compressed data offset.
   */
  const dataOffset = localHeaderOffset
    + LOCAL_HEADER_LENGTH
    + localFileNameLength
    + localExtraLength;
  ensureZipRange({
    bufferLength: buffer.length,
    length: compressedSize,
    offset: dataOffset,
    what: `compressed data for "${fileName}"`,
  },);
  /**
   Compressed entry data.
   */
  const compressedData = buffer.subarray(
    dataOffset,
    dataOffset + compressedSize,
  );
  /**
   Decompressed entry content.
   */
  const content = await decompressEntry({
    compressionMethod,
    compressedData,
    fileName,
  },);

  if (content.length !== uncompressedSize)
    throw new Error(`Size mismatch for "${fileName}": expected ${uncompressedSize}, got ${content.length}`);
  /**
   Actual CRC32 of the decompressed entry bytes.
   */
  const actualCrc32 = crc32(content,);
  if (actualCrc32 !== expectedCrc32)
    throw new Error(`CRC32 mismatch for "${fileName}": expected ${expectedCrc32}, got ${actualCrc32}`);
  return content;
}

/**
 Decompresses entry data for supported ZIP methods.
 
 @param compressionMethod - Compression method.
 
 @param compressedData - Compressed data.
 
 @param fileName - Entry filename.
 
 @returns Decompressed data.
 
 @example
 ```ts
 decompressEntry({ compressionMethod: 0, compressedData: new Uint8Array(), fileName: 'x' });
 // Uint8Array []
 ```
 */
async function decompressEntry(
  {
    compressionMethod,
    compressedData,
    fileName,
  }: {
    readonly compressedData: Uint8Array;
    readonly compressionMethod: number;
    readonly fileName: string;
  },
): Promise<Uint8Array> {
  if (compressionMethod === ZIP_METHOD_STORED)
    return new Uint8Array(compressedData,);
  if (compressionMethod === ZIP_METHOD_DEFLATE) {
    /**
     Inflated entry data.
     */
    const inflatedEntry = await inflateRawAsync(Buffer.from(compressedData,),);
    return new Uint8Array(inflatedEntry,);
  }
  throw new Error(`Unsupported ZIP compression method ${compressionMethod} for "${fileName}"`);
}
