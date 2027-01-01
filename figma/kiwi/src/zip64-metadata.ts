/**
 ZIP64 metadata parsing and archive range checks for the minimal ZIP extractor.
 
 @example
 ```ts
 ensureZipRange({ bufferLength: 22, length: 4, offset: 18, what: 'field' });
 ```
 */

import {
  ensureZipRange,
  malformedZip,
  readUint64LE,
  UINT64_BYTE_LENGTH,
} from './zip-archive-reads.ts';

/**
 ZIP64 end of central directory record signature.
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
 Sentinel a 16-bit ZIP field uses when its value lives in ZIP64 metadata.
 */
const ZIP64_SENTINEL_16 = 0xFF_FF;

/**
 Sentinel a 32-bit ZIP field uses when its value lives in ZIP64 metadata.
 */
const ZIP64_SENTINEL_32 = 0xFF_FF_FF_FF;

/**
 EOCD offset for the entry count on the current disk.
 */
const EOCD_ENTRY_COUNT_ON_DISK_OFFSET = 8;

/**
 EOCD offset for the central directory entry count.
 */
const EOCD_ENTRY_COUNT_OFFSET = 10;

/**
 EOCD offset for the central directory byte length.
 */
const EOCD_CENTRAL_DIRECTORY_SIZE_OFFSET = 12;

/**
 EOCD offset for the central directory start.
 */
const EOCD_CENTRAL_DIRECTORY_OFFSET = 16;

/**
 ZIP64 locator offset for the ZIP64 EOCD record offset.
 */
const ZIP64_LOCATOR_EOCD_OFFSET = 8;

/**
 Byte length of the ZIP64 end of central directory locator.
 */
const ZIP64_LOCATOR_LENGTH = 20;

/**
 Minimum byte length of the fixed ZIP64 end of central directory record.
 */
const ZIP64_EOCD_LENGTH = 56;

/**
 ZIP64 EOCD offset for the total entry count.
 */
const ZIP64_EOCD_ENTRY_COUNT_OFFSET = 32;

/**
 ZIP64 EOCD offset for the central directory offset.
 */
const ZIP64_EOCD_CENTRAL_DIRECTORY_OFFSET = 48;

/**
 Byte length of an extra field header before its data.
 */
const EXTRA_FIELD_HEADER_LENGTH = 4;

/**
 Extra field offset for its data byte length.
 */
const EXTRA_FIELD_DATA_LENGTH_OFFSET = 2;

/**
 Central directory location resolved from EOCD or ZIP64 EOCD metadata.
 
 @example
 ```ts
 const location: ZipDirectoryLocation = { centralDirectoryEntries: 1, centralDirectoryOffset: 0 };
 ```
 */
export type ZipDirectoryLocation = {
  readonly centralDirectoryEntries: number;
  readonly centralDirectoryOffset: number;
};

/**
 Central entry fields after resolving ZIP64 sentinels.
 
 @example
 ```ts
 const values: ResolvedCentralEntryValues = { compressedSize: 1, localHeaderOffset: 0, uncompressedSize: 1 };
 ```
 */
export type ResolvedCentralEntryValues = {
  readonly compressedSize: number;
  readonly localHeaderOffset: number;
  readonly uncompressedSize: number;
};

/**
 ZIP64 extra field data position and length.
 
 @example
 ```ts
 const location: Zip64ExtraFieldLocation = { dataLength: 24, dataOffset: 4 };
 ```
 */
type Zip64ExtraFieldLocation = {
  readonly dataLength: number;
  readonly dataOffset: number;
};

/**
 Finds the ZIP64 extra field in an entry's extra bytes.
 
 @param centralOffset - Central directory entry offset for diagnostics.
 
 @param extraLength - Extra field byte length.
 
 @param extraOffset - Offset of the extra field bytes.
 
 @param fileName - Entry filename for diagnostics.
 
 @param view - ZIP DataView.
 
 @returns ZIP64 extra field data position and length.
 
 @throws When no ZIP64 extra field exists or an extra field overruns its bytes.
 */
function findZip64ExtraField(
  {
    centralOffset,
    extraLength,
    extraOffset,
    fileName,
    view,
  }: {
    readonly centralOffset: number;
    readonly extraLength: number;
    readonly extraOffset: number;
    readonly fileName: string;
    readonly view: DataView;
  },
): Zip64ExtraFieldLocation {
  for (let extraCursor = 0; (extraCursor + EXTRA_FIELD_HEADER_LENGTH) <= extraLength;) {
    /**
     Offset of the current extra field header.
     */
    const headerOffset = extraOffset + extraCursor;
    /**
     Identifier of the current extra field.
     */
    const headerId = view.getUint16(
      headerOffset,
      true,
    );
    /**
     Declared byte length of the current extra field data.
     */
    const dataLength = view.getUint16(
      headerOffset + EXTRA_FIELD_DATA_LENGTH_OFFSET,
      true,
    );
    /**
     Extra bytes left after the current field header.
     */
    const remainingExtraBytes = extraLength
      - extraCursor
      - EXTRA_FIELD_HEADER_LENGTH;
    if (dataLength > remainingExtraBytes) {
      throw malformedZip({
        detail: `extra field for "${fileName}" at central entry offset ${centralOffset} needs ${dataLength} bytes, ${remainingExtraBytes} remain`,
      },);
    }
    if (headerId === ZIP64_EXTRA_FIELD_ID) {
      return {
        dataLength,
        dataOffset: headerOffset + EXTRA_FIELD_HEADER_LENGTH,
      };
    }
    extraCursor += EXTRA_FIELD_HEADER_LENGTH + dataLength;
  }
  throw malformedZip({
    detail: `central directory entry "${fileName}" at offset ${centralOffset} uses a ZIP64 sentinel but has no ZIP64 extra field`,
  },);
}

/**
 Reads one 64-bit value from the ZIP64 extra field.
 
 @param dataEnd - End offset of the ZIP64 extra field data.
 
 @param dataOffset - Start offset of the ZIP64 extra field data.
 
 @param entryOffset - Central directory entry offset for diagnostics.
 
 @param fileName - Entry filename for diagnostics.
 
 @param relativeOffset - Value offset inside the ZIP64 extra field data.
 
 @param view - ZIP DataView.
 
 @param what - Field name for diagnostics.
 
 @returns Field value.
 
 @throws When the field does not fit in the ZIP64 extra data.
 */
function readZip64ExtraField(
  {
    dataEnd,
    dataOffset,
    entryOffset,
    fileName,
    relativeOffset,
    view,
    what,
  }: {
    readonly dataEnd: number;
    readonly dataOffset: number;
    readonly entryOffset: number;
    readonly fileName: string;
    readonly relativeOffset: number;
    readonly view: DataView;
    readonly what: string;
  },
): number {
  /**
   Offset of the requested value inside the ZIP64 extra data.
   */
  const valueOffset = dataOffset + relativeOffset;
  if ((valueOffset + UINT64_BYTE_LENGTH) > dataEnd) {
    throw malformedZip({
      detail: `ZIP64 extra field for "${fileName}" at central entry offset ${entryOffset} is missing ${what}`,
    },);
  }
  return readUint64LE({
    offset: valueOffset,
    view,
    what: `ZIP64 ${what} for "${fileName}"`,
  },);
}

/**
 Resolves a central entry's sizes and local header offset from its ZIP64 extra
 field when any of the fixed fields carries the ZIP64 sentinel.
 
 @param centralOffset - Offset of the central directory entry.
 
 @param compressedSize - Fixed compressed size field, possibly a sentinel.
 
 @param extraLength - Extra field byte length.
 
 @param extraOffset - Offset of the extra field bytes.
 
 @param fileName - Decoded entry filename.
 
 @param localHeaderOffset - Fixed local header offset field, possibly a sentinel.
 
 @param uncompressedSize - Fixed uncompressed size field, possibly a sentinel.
 
 @param view - ZIP DataView.
 
 @returns Resolved entry fields.
 
 @throws When a sentinel has no complete ZIP64 extra field value.
 
 @example
 ```ts
 resolveCentralEntryValues({ centralOffset: 0, compressedSize: 1, extraLength: 0, extraOffset: 0, fileName: 'a', localHeaderOffset: 0, uncompressedSize: 1, view: new DataView(new ArrayBuffer(0)) });
 ```
 */
export function resolveCentralEntryValues(
  {
    centralOffset,
    compressedSize,
    extraLength,
    extraOffset,
    fileName,
    localHeaderOffset,
    uncompressedSize,
    view,
  }: {
    readonly centralOffset: number;
    readonly compressedSize: number;
    readonly extraLength: number;
    readonly extraOffset: number;
    readonly fileName: string;
    readonly localHeaderOffset: number;
    readonly uncompressedSize: number;
    readonly view: DataView;
  },
): ResolvedCentralEntryValues {
  /**
   Whether any fixed field carries the ZIP64 sentinel.
   */
  const needsZip64 = (compressedSize === ZIP64_SENTINEL_32)
    || (uncompressedSize === ZIP64_SENTINEL_32)
    || (localHeaderOffset === ZIP64_SENTINEL_32);
  if (!needsZip64) {
    return {
      compressedSize,
      localHeaderOffset,
      uncompressedSize,
    };
  }

  /**
   ZIP64 extra field location.
   */
  const {
    dataLength,
    dataOffset,
  } = findZip64ExtraField({
    centralOffset,
    extraLength,
    extraOffset,
    fileName,
    view,
  },);
  /**
   End offset of the ZIP64 extra field data.
   */
  const dataEnd = dataOffset + dataLength;
  /**
   Whether the fixed uncompressed size is a sentinel.
   */
  const hasUncompressedSize = uncompressedSize === ZIP64_SENTINEL_32;
  /**
   Whether the fixed compressed size is a sentinel.
   */
  const hasCompressedSize = compressedSize === ZIP64_SENTINEL_32;
  /**
   Offset of the compressed size in the ZIP64 extra data.
   */
  const compressedOffset = hasUncompressedSize ? UINT64_BYTE_LENGTH : 0;
  /**
   Offset of the local header offset in the ZIP64 extra data.
   */
  const localHeaderOffsetPosition = compressedOffset + (hasCompressedSize ? UINT64_BYTE_LENGTH : 0);
  /**
   Resolved uncompressed byte length.
   */
  const resolvedUncompressedSize = hasUncompressedSize
    ? readZip64ExtraField({
      dataEnd,
      dataOffset,
      entryOffset: centralOffset,
      fileName,
      relativeOffset: 0,
      view,
      what: 'uncompressed size',
    },)
    : uncompressedSize;
  /**
   Resolved compressed byte length.
   */
  const resolvedCompressedSize = hasCompressedSize
    ? readZip64ExtraField({
      dataEnd,
      dataOffset,
      entryOffset: centralOffset,
      fileName,
      relativeOffset: compressedOffset,
      view,
      what: 'compressed size',
    },)
    : compressedSize;
  /**
   Resolved local file header offset.
   */
  const resolvedLocalHeaderOffset = (localHeaderOffset === ZIP64_SENTINEL_32)
    ? readZip64ExtraField({
      dataEnd,
      dataOffset,
      entryOffset: centralOffset,
      fileName,
      relativeOffset: localHeaderOffsetPosition,
      view,
      what: 'local header offset',
    },)
    : localHeaderOffset;
  return {
    compressedSize: resolvedCompressedSize,
    localHeaderOffset: resolvedLocalHeaderOffset,
    uncompressedSize: resolvedUncompressedSize,
  };
}

/**
 Reads the ZIP64 end of central directory record named by its locator.
 
 @param bufferLength - Archive byte length.
 
 @param eocdOffset - EOCD record offset, after the locator.
 
 @param view - ZIP DataView.
 
 @returns Central directory entry count and offset.
 
 @throws When the locator target or record is outside the archive or malformed.
 */
function parseZip64EndOfCentralDirectory(
  {
    bufferLength,
    eocdOffset,
    view,
  }: {
    readonly bufferLength: number;
    readonly eocdOffset: number;
    readonly view: DataView;
  },
): ZipDirectoryLocation {
  /**
   Offset of the ZIP64 locator before the EOCD.
   */
  const locatorOffset = eocdOffset - ZIP64_LOCATOR_LENGTH;
  /**
   Offset of the ZIP64 EOCD record named by the locator.
   */
  const zip64EocdOffset = readUint64LE({
    offset: locatorOffset + ZIP64_LOCATOR_EOCD_OFFSET,
    view,
    what: 'ZIP64 end of central directory offset',
  },);
  ensureZipRange({
    bufferLength,
    length: ZIP64_EOCD_LENGTH,
    offset: zip64EocdOffset,
    what: 'ZIP64 end of central directory record',
  },);
  if (view.getUint32(
    zip64EocdOffset,
    true,
  ) !== ZIP64_EOCD_SIGNATURE) {
    throw malformedZip({
      detail: `invalid ZIP64 end of central directory signature at offset ${zip64EocdOffset}`,
    },);
  }

  return {
    centralDirectoryEntries: readUint64LE({
      offset: zip64EocdOffset + ZIP64_EOCD_ENTRY_COUNT_OFFSET,
      view,
      what: 'ZIP64 central directory entry count',
    },),
    centralDirectoryOffset: readUint64LE({
      offset: zip64EocdOffset + ZIP64_EOCD_CENTRAL_DIRECTORY_OFFSET,
      view,
      what: 'ZIP64 central directory offset',
    },),
  };
}

/**
 Resolves the central directory location from EOCD, using ZIP64 metadata when
 the EOCD fields carry sentinels and a ZIP64 locator sits before it.
 
 @param bufferLength - Archive byte length.
 
 @param eocdOffset - EOCD record offset.
 
 @param view - ZIP DataView.
 
 @returns Central directory entry count and offset.
 
 @example
 ```ts
 parseCentralDirectoryLocation({ bufferLength: 22, eocdOffset: 0, view: new DataView(new ArrayBuffer(22)) });
 ```
 */
export function parseCentralDirectoryLocation(
  {
    bufferLength,
    eocdOffset,
    view,
  }: {
    readonly bufferLength: number;
    readonly eocdOffset: number;
    readonly view: DataView;
  },
): ZipDirectoryLocation {
  /**
   Entry count on the current disk from the EOCD.
   */
  const entryCountOnDisk = view.getUint16(
    eocdOffset + EOCD_ENTRY_COUNT_ON_DISK_OFFSET,
    true,
  );
  /**
   Total entry count from the EOCD.
   */
  const entryCount = view.getUint16(
    eocdOffset + EOCD_ENTRY_COUNT_OFFSET,
    true,
  );
  /**
   Central directory byte length from the EOCD.
   */
  const centralDirectorySize = view.getUint32(
    eocdOffset + EOCD_CENTRAL_DIRECTORY_SIZE_OFFSET,
    true,
  );
  /**
   Central directory offset from the EOCD.
   */
  const centralDirectoryOffset = view.getUint32(
    eocdOffset + EOCD_CENTRAL_DIRECTORY_OFFSET,
    true,
  );
  /**
   Whether any EOCD field carries a ZIP64 sentinel.
   */
  const usesZip64Sentinels = (entryCountOnDisk === ZIP64_SENTINEL_16)
    || (entryCount === ZIP64_SENTINEL_16)
    || (centralDirectorySize === ZIP64_SENTINEL_32)
    || (centralDirectoryOffset === ZIP64_SENTINEL_32);
  /**
   Whether a ZIP64 locator signature sits immediately before the EOCD.
   */
  const hasZip64Locator = (eocdOffset >= ZIP64_LOCATOR_LENGTH)
    && (view.getUint32(
      eocdOffset - ZIP64_LOCATOR_LENGTH,
      true,
    ) === ZIP64_LOCATOR_SIGNATURE);

  if (usesZip64Sentinels && hasZip64Locator) {
    return parseZip64EndOfCentralDirectory({
      bufferLength,
      eocdOffset,
      view,
    },);
  }

  return {
    centralDirectoryEntries: entryCount,
    centralDirectoryOffset,
  };
}
