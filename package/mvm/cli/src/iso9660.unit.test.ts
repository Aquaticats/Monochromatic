/**
 Cases for the cloud-init seed ISO writer, read back through the ISO 9660
 structures a mount walks: the volume descriptor set, both endian path tables,
 the root directory records and the file extents those records name.

 The reader below uses only the ISO 9660 field layout, in a local set of
 constants, so a change to the writer's layout module or to the sectors it picks
 cannot move what the cases check with it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { createIso, } from '../dist/final/node/index.mjs';

//region ISO 9660 format constants used by the test reader

/**
 Logical sector size every ISO 9660 volume descriptor set uses for its sectors.
 */
const ISO_SECTOR_SIZE = 2_048;
/**
 First sector of the volume descriptor set, after the sixteen-sector system area.
 */
const FIRST_VOLUME_DESCRIPTOR_SECTOR = 16;
/**
 Signature each volume descriptor carries after its type byte.
 */
const VOLUME_DESCRIPTOR_SIGNATURE = 'CD001';
/**
 Offset of the signature within a volume descriptor.
 */
const VOLUME_DESCRIPTOR_SIGNATURE_OFFSET = 1;
/**
 Offset of the descriptor version within a volume descriptor.
 */
const VOLUME_DESCRIPTOR_VERSION_OFFSET = 6;
/**
 Type byte of the primary volume descriptor.
 */
const VOLUME_DESCRIPTOR_TYPE_PRIMARY = 1;
/**
 Type byte of the volume descriptor set terminator.
 */
const VOLUME_DESCRIPTOR_TYPE_TERMINATOR = 255;
/**
 Version every descriptor in this writer's set declares.
 */
const VOLUME_DESCRIPTOR_VERSION = 1;

/**
 Offset of the volume identifier field within the primary volume descriptor.
 */
const PVD_VOLUME_ID_OFFSET = 40;
/**
 Fixed width of the volume identifier field, space padded.
 */
const PVD_VOLUME_ID_LENGTH = 32;
/**
 Offset of the dual-endian volume space size within the primary volume descriptor.
 */
const PVD_VOLUME_SPACE_SIZE_OFFSET = 80;
/**
 Offset of the dual-endian logical block size within the primary volume descriptor.
 */
const PVD_BLOCK_SIZE_OFFSET = 128;
/**
 Offset of the dual-endian path table size within the primary volume descriptor.
 */
const PVD_PATH_TABLE_SIZE_OFFSET = 132;
/**
 Offset of the little-endian path table location within the primary volume descriptor.
 */
const PVD_PATH_TABLE_L_OFFSET = 140;
/**
 Offset of the big-endian path table location within the primary volume descriptor.
 */
const PVD_PATH_TABLE_M_OFFSET = 148;
/**
 Offset of the root directory record within the primary volume descriptor.
 */
const PVD_ROOT_DIRECTORY_RECORD_OFFSET = 156;

/**
 Size of one half of a dual-endian 16-bit field.
 */
const DUAL_16_HALF_SIZE = 2;
/**
 Size of both halves of a dual-endian 16-bit field.
 */
const DUAL_16_SIZE = DUAL_16_HALF_SIZE * 2;
/**
 Size of one half of a dual-endian 32-bit field.
 */
const DUAL_32_HALF_SIZE = 4;
/**
 Size of both halves of a dual-endian 32-bit field.
 */
const DUAL_32_SIZE = DUAL_32_HALF_SIZE * 2;
/**
 Size of a single-endian 16-bit field.
 */
const UINT16_SIZE = 2;
/**
 Size of a single-endian 32-bit field.
 */
const UINT32_SIZE = 4;

/**
 Offset of the record length byte within a directory record.
 */
const DIR_RECORD_LENGTH_OFFSET = 0;
/**
 Offset of the dual-endian extent location within a directory record.
 */
const DIR_RECORD_EXTENT_OFFSET = 2;
/**
 Offset of the dual-endian data length within a directory record.
 */
const DIR_RECORD_DATA_LENGTH_OFFSET = 10;
/**
 Offset of the file flags byte within a directory record.
 */
const DIR_RECORD_FLAGS_OFFSET = 25;
/**
 Offset of the file identifier length byte within a directory record.
 */
const DIR_RECORD_ID_LENGTH_OFFSET = 32;
/**
 Offset of the file identifier bytes within a directory record.
 */
const DIR_RECORD_ID_OFFSET = 33;
/**
 Bytes a directory record holds before its file identifier.
 */
const DIR_RECORD_FIXED_HEADER_SIZE = DIR_RECORD_ID_OFFSET;
/**
 Directory flag bit in a directory record's flags byte.
 */
const DIR_RECORD_DIRECTORY_FLAG = 0x02;
/**
 Identifier byte of the self entry.
 */
const DIR_RECORD_SELF_BYTE = 0;
/**
 Identifier byte of the parent entry.
 */
const DIR_RECORD_PARENT_BYTE = 1;
/**
 Identifier of the self entry.
 */
const SELF_IDENTIFIER = '\u0000';
/**
 Identifier of the parent entry.
 */
const PARENT_IDENTIFIER = '\u0001';
/**
 Bytes added to a directory record when its identifier length is even.
 */
const DIR_RECORD_EVEN_PADDING = 1;
/**
 Modulus that decides whether an identifier needs padding.
 */
const EVEN_MODULUS = 2;
/**
 Remainder of an odd length under the even modulus.
 */
const ODD_REMAINDER = 1;
/**
 Number of special self and parent records at the start of a root directory.
 */
const SPECIAL_DIRECTORY_RECORD_COUNT = 2;
/**
 Extra byte that makes a file span a second sector.
 */
const BYTES_PAST_FIRST_SECTOR = 1;
/**
 Sector step a negative case uses to move an extent to another sector.
 */
const WRONG_SECTOR_STEP = 1;

/**
 Offset of the identifier length byte within a path table entry.
 */
const PATH_TABLE_ENTRY_ID_LENGTH_OFFSET = 0;
/**
 Offset of the extent location within a path table entry.
 */
const PATH_TABLE_ENTRY_EXTENT_OFFSET = 2;
/**
 Offset of the parent directory number within a path table entry.
 */
const PATH_TABLE_ENTRY_PARENT_OFFSET = 6;
/**
 Offset of the directory identifier bytes within a path table entry.
 */
const PATH_TABLE_ENTRY_ID_OFFSET = 8;
/**
 Bytes a path table entry holds before its directory identifier.
 */
const PATH_TABLE_ENTRY_FIXED_SIZE = PATH_TABLE_ENTRY_ID_OFFSET;
/**
 Identifier byte of the root directory in a path table.
 */
const PATH_TABLE_ROOT_ID_BYTE = 0;
/**
 Parent directory number of the root directory in a path table.
 */
const ROOT_PARENT_DIRECTORY_NUMBER = 1;
/**
 Bytes added to a path table entry when its identifier length is odd.
 */
const PATH_TABLE_ODD_PADDING = 1;

/**
 Version suffix the writer appends to every file identifier.
 */
const FILE_VERSION_SUFFIX = ';1';
/**
 Byte a negative case writes over part of a file identifier, the ASCII letter X.
 */
const BROKEN_IDENTIFIER_BYTE = 0x58;

/**
 Decoder for the ASCII fields this writer emits.
 */
const TEXT_DECODER = new TextDecoder();

//endregion

//region Test-side ISO 9660 reader

/**
 Volume descriptor header found while walking the descriptor set.

 @param type - descriptor type byte

 @param offset - absolute byte offset of the descriptor
 */
type VolumeDescriptor = {
  readonly offset: number;
  readonly type: number;
};

/**
 Parsed ISO 9660 directory record.

 @param dataLength - extent length in bytes

 @param extentSector - starting logical block of the extent

 @param flags - file flags byte

 @param identifier - decoded file identifier or self/parent marker

 @param recordLength - length byte of the record

 @param recordOffset - absolute byte offset of the record
 */
type DirectoryRecord = {
  readonly dataLength: number;
  readonly extentSector: number;
  readonly flags: number;
  readonly identifier: string;
  readonly recordLength: number;
  readonly recordOffset: number;
};

/**
 Parsed ISO 9660 path table entry.

 @param extentSector - starting logical block of the directory extent

 @param identifier - decoded directory identifier

 @param parentDirectoryNumber - parent entry number
 */
type PathTableEntry = {
  readonly extentSector: number;
  readonly identifier: string;
  readonly parentDirectoryNumber: number;
};

/**
 A root directory file record with the bytes its extent holds.

 @param data - bytes read from the record's extent
 */
type SeedFile = DirectoryRecord & {
  readonly data: Uint8Array;
};

/**
 Read back image structures through the ISO 9660 layout.

 @param blockSize - logical block size the descriptors declare

 @param descriptors - volume descriptors in image order

 @param directoryRecords - root directory records in image order

 @param files - root directory files with their extent bytes

 @param pathTableBigEndian - entries of the type M path table

 @param pathTableLittleEndian - entries of the type L path table

 @param pathTableSize - declared path table size in bytes

 @param pvd - primary volume descriptor fields

 @param volumeId - volume identifier without field padding
 */
type ParsedIso = {
  readonly blockSize: number;
  readonly descriptors: readonly VolumeDescriptor[];
  readonly directoryRecords: readonly DirectoryRecord[];
  readonly files: readonly SeedFile[];
  readonly pathTableBigEndian: readonly PathTableEntry[];
  readonly pathTableLittleEndian: readonly PathTableEntry[];
  readonly pathTableSize: number;
  readonly pvd: {
    readonly offset: number;
    readonly rootRecord: DirectoryRecord;
    readonly volumeSpaceSize: number;
  };
  readonly volumeId: string;
};

/**
 Expected seed file a case passes to the full image check.

 @param data - expected file bytes

 @param name - file name before the version suffix
 */
type ExpectedSeedFile = {
  readonly data: Uint8Array;
  readonly name: string;
};

/**
 Read one byte, refusing a read past the image.

 @param iso - image bytes

 @param offset - absolute byte offset

 @returns the byte value
 */
function byteAt(iso: Uint8Array, offset: number,): number {
  if ((offset < 0) || (offset >= iso.length))
    throw new Error(`offset ${offset} lies outside the ${iso.length}-byte image`,);
  const value = iso[offset];
  if (value === undefined)
    throw new Error(`offset ${offset} has no byte`,);
  return value;
}

/**
 Decode an ASCII field from the image.

 @param iso - image bytes

 @param offset - absolute byte offset

 @param length - field width in bytes

 @returns the decoded text
 */
function decodeAscii(
  iso: Uint8Array,
  offset: number,
  length: number,
): string {
  if ((offset + length) > iso.length)
    throw new Error(`text field at offset ${offset} of length ${length} runs past the image`,);
  return TEXT_DECODER.decode(iso.subarray(offset, offset + length,),);
}

/**
 Read a dual-endian 16-bit field and refuse halves that disagree.

 @param iso - image bytes

 @param offset - absolute byte offset of the little-endian half

 @returns the shared value
 */
function readBothEndian16(iso: Uint8Array, offset: number,): number {
  if ((offset + DUAL_16_SIZE) > iso.length)
    throw new Error(`16-bit dual-endian field at offset ${offset} runs past the image`,);
  const view = new DataView(iso.buffer, iso.byteOffset, iso.byteLength,);
  const little = view.getUint16(offset, true,);
  const big = view.getUint16(offset + DUAL_16_HALF_SIZE, false,);
  if (little !== big)
    throw new Error(`16-bit dual-endian field at offset ${offset} disagrees: ${little} vs ${big}`,);
  return little;
}

/**
 Read a dual-endian 32-bit field and refuse halves that disagree.

 @param iso - image bytes

 @param offset - absolute byte offset of the little-endian half

 @returns the shared value
 */
function readBothEndian32(iso: Uint8Array, offset: number,): number {
  if ((offset + DUAL_32_SIZE) > iso.length)
    throw new Error(`32-bit dual-endian field at offset ${offset} runs past the image`,);
  const view = new DataView(iso.buffer, iso.byteOffset, iso.byteLength,);
  const little = view.getUint32(offset, true,);
  const big = view.getUint32(offset + DUAL_32_HALF_SIZE, false,);
  if (little !== big)
    throw new Error(`32-bit dual-endian field at offset ${offset} disagrees: ${little} vs ${big}`,);
  return little;
}

/**
 Overwrite both halves of a dual-endian 32-bit field in a corrupted fixture.

 @param iso - image bytes to mutate

 @param offset - absolute byte offset of the little-endian half

 @param value - replacement value
 */
function writeBothEndian32(
  iso: Uint8Array,
  offset: number,
  value: number,
): void {
  const view = new DataView(iso.buffer, iso.byteOffset, iso.byteLength,);
  view.setUint32(offset, value, true,);
  view.setUint32(offset + DUAL_32_HALF_SIZE, value, false,);
}

/**
 Read a single-endian 16-bit field.

 @param iso - image bytes

 @param offset - absolute byte offset

 @param littleEndian - whether the field is little endian

 @returns the value
 */
function readUint16(
  iso: Uint8Array,
  offset: number,
  littleEndian: boolean,
): number {
  if ((offset + UINT16_SIZE) > iso.length)
    throw new Error(`16-bit field at offset ${offset} runs past the image`,);
  const view = new DataView(iso.buffer, iso.byteOffset, iso.byteLength,);
  return view.getUint16(offset, littleEndian,);
}

/**
 Read a single-endian 32-bit field.

 @param iso - image bytes

 @param offset - absolute byte offset

 @param littleEndian - whether the field is little endian

 @returns the value
 */
function readUint32(
  iso: Uint8Array,
  offset: number,
  littleEndian: boolean,
): number {
  if ((offset + UINT32_SIZE) > iso.length)
    throw new Error(`32-bit field at offset ${offset} runs past the image`,);
  const view = new DataView(iso.buffer, iso.byteOffset, iso.byteLength,);
  return view.getUint32(offset, littleEndian,);
}

/**
 Read a directory record and check its declared length fits its identifier.

 @param iso - image bytes

 @param offset - absolute byte offset of the record

 @returns the parsed record
 */
function readDirectoryRecord(iso: Uint8Array, offset: number,): DirectoryRecord {
  const recordLength = byteAt(iso, offset + DIR_RECORD_LENGTH_OFFSET,);
  if (recordLength === 0)
    throw new Error(`directory record at offset ${offset} has zero length`,);
  if ((offset + recordLength) > iso.length)
    throw new Error(`directory record at offset ${offset} length ${recordLength} runs past the image`,);

  const identifierLength = byteAt(
    iso,
    offset + DIR_RECORD_ID_LENGTH_OFFSET,
  );
  if (identifierLength === 0)
    throw new Error(`directory record at offset ${offset} has an empty identifier`,);
  const expectedLength = DIR_RECORD_FIXED_HEADER_SIZE
    + identifierLength
    + ((identifierLength % EVEN_MODULUS) === 0 ? DIR_RECORD_EVEN_PADDING : 0);
  if (recordLength !== expectedLength)
    throw new Error(
      `directory record at offset ${offset} length ${recordLength} does not match identifier length ${identifierLength}`,
    );

  const identifierOffset = offset + DIR_RECORD_ID_OFFSET;
  const firstIdentifierByte = byteAt(iso, identifierOffset,);
  const identifier = (identifierLength === 1)
    ? (firstIdentifierByte === DIR_RECORD_SELF_BYTE
      ? SELF_IDENTIFIER
      : firstIdentifierByte === DIR_RECORD_PARENT_BYTE
        ? PARENT_IDENTIFIER
        : decodeAscii(iso, identifierOffset, identifierLength,))
    : decodeAscii(iso, identifierOffset, identifierLength,);

  return {
    dataLength: readBothEndian32(iso, offset + DIR_RECORD_DATA_LENGTH_OFFSET,),
    extentSector: readBothEndian32(iso, offset + DIR_RECORD_EXTENT_OFFSET,),
    flags: byteAt(iso, offset + DIR_RECORD_FLAGS_OFFSET,),
    identifier,
    recordLength,
    recordOffset: offset,
  };
}

/**
 Walk the volume descriptor set from its first sector until the terminator.

 @param iso - image bytes

 @returns descriptors in image order, ending with the terminator
 */
function readVolumeDescriptors(iso: Uint8Array,): readonly VolumeDescriptor[] {
  const descriptors: VolumeDescriptor[] = [];
  for (
    let sector = FIRST_VOLUME_DESCRIPTOR_SECTOR;
    ;
    sector += 1
  ) {
    const offset = sector * ISO_SECTOR_SIZE;
    if ((offset + ISO_SECTOR_SIZE) > iso.length)
      throw new Error(`image ends before a volume descriptor terminator at sector ${sector}`,);

    const type = byteAt(iso, offset,);
    const signature = decodeAscii(
      iso,
      offset + VOLUME_DESCRIPTOR_SIGNATURE_OFFSET,
      VOLUME_DESCRIPTOR_SIGNATURE.length,
    );
    if (signature !== VOLUME_DESCRIPTOR_SIGNATURE)
      throw new Error(
        `volume descriptor at sector ${sector} has signature ${JSON.stringify(signature,)} instead of ${JSON.stringify(VOLUME_DESCRIPTOR_SIGNATURE,)}`,
      );
    const version = byteAt(
      iso,
      offset + VOLUME_DESCRIPTOR_VERSION_OFFSET,
    );
    if (version !== VOLUME_DESCRIPTOR_VERSION)
      throw new Error(
        `volume descriptor at sector ${sector} has version ${version} instead of ${VOLUME_DESCRIPTOR_VERSION}`,
      );

    descriptors.push({
      offset,
      type,
    },);
    if (type === VOLUME_DESCRIPTOR_TYPE_TERMINATOR)
      return descriptors;
  }
}

/**
 Read one path table whose entries are stored in one byte order.

 @param blockSize - sector size in bytes

 @param iso - image bytes

 @param littleEndian - whether this is the type L table

 @param pathTableSize - declared path table size in bytes

 @param sector - starting sector of the path table

 @returns the path table entries
 */
function readPathTable({
  blockSize,
  iso,
  littleEndian,
  pathTableSize,
  sector,
}: {
  readonly blockSize: number;
  readonly iso: Uint8Array;
  readonly littleEndian: boolean;
  readonly pathTableSize: number;
  readonly sector: number;
},): readonly PathTableEntry[] {
  const start = sector * blockSize;
  const end = start + pathTableSize;
  if (end > iso.length)
    throw new Error(`path table at sector ${sector} size ${pathTableSize} runs past the image`,);

  const entries: PathTableEntry[] = [];
  let cursor = start;
  while (cursor < end) {
    const identifierLength = byteAt(
      iso,
      cursor + PATH_TABLE_ENTRY_ID_LENGTH_OFFSET,
    );
    if (identifierLength === 0)
      throw new Error(`path table entry at offset ${cursor} has an empty identifier`,);
    const identifierOffset = cursor + PATH_TABLE_ENTRY_ID_OFFSET;
    const identifier = (identifierLength === 1)
      && (byteAt(iso, identifierOffset,) === PATH_TABLE_ROOT_ID_BYTE)
      ? SELF_IDENTIFIER
      : decodeAscii(iso, identifierOffset, identifierLength,);

    entries.push({
      extentSector: readUint32(
        iso,
        cursor + PATH_TABLE_ENTRY_EXTENT_OFFSET,
        littleEndian,
      ),
      identifier,
      parentDirectoryNumber: readUint16(
        iso,
        cursor + PATH_TABLE_ENTRY_PARENT_OFFSET,
        littleEndian,
      ),
    },);

    cursor += PATH_TABLE_ENTRY_FIXED_SIZE
      + identifierLength
      + ((identifierLength % EVEN_MODULUS) === ODD_REMAINDER ? PATH_TABLE_ODD_PADDING : 0);
  }
  if (cursor !== end)
    throw new Error(`path table at sector ${sector} entries end at ${cursor} instead of ${end}`,);
  return entries;
}

/**
 Read a root directory extent record by record and attach each file's bytes.

 @param blockSize - sector size in bytes

 @param iso - image bytes

 @param rootRecord - root directory record from the primary volume descriptor

 @returns the root directory records and files
 */
function readRootDirectory({
  blockSize,
  iso,
  rootRecord,
}: {
  readonly blockSize: number;
  readonly iso: Uint8Array;
  readonly rootRecord: DirectoryRecord;
},): {
  readonly directoryRecords: readonly DirectoryRecord[];
  readonly files: readonly SeedFile[];
} {
  if ((rootRecord.flags & DIR_RECORD_DIRECTORY_FLAG) === 0)
    throw new Error(`root directory record flags ${rootRecord.flags} do not mark a directory`,);
  if (rootRecord.identifier !== SELF_IDENTIFIER)
    throw new Error(`root directory record identifier ${JSON.stringify(rootRecord.identifier,)} is not the self entry`,);

  const start = rootRecord.extentSector * blockSize;
  const end = start + rootRecord.dataLength;
  if (end > iso.length)
    throw new Error(`root directory extent at sector ${rootRecord.extentSector} runs past the image`,);

  const directoryRecords: DirectoryRecord[] = [];
  for (let cursor = start; cursor < end;) {
    if (byteAt(iso, cursor + DIR_RECORD_LENGTH_OFFSET,) === 0)
      break;
    const record = readDirectoryRecord(iso, cursor,);
    if ((cursor + record.recordLength) > end)
      throw new Error(`root directory record at offset ${cursor} runs past its extent`,);
    directoryRecords.push(record,);
    cursor += record.recordLength;
  }
  if (directoryRecords.length === 0)
    throw new Error('root directory extent holds no records',);

  const [selfRecord, parentRecord,] = directoryRecords;
  if ((selfRecord === undefined) || (selfRecord.identifier !== SELF_IDENTIFIER)
    || ((selfRecord.flags & DIR_RECORD_DIRECTORY_FLAG) === 0))
    throw new Error('root directory does not start with its self entry',);
  if ((parentRecord === undefined) || (parentRecord.identifier !== PARENT_IDENTIFIER)
    || ((parentRecord.flags & DIR_RECORD_DIRECTORY_FLAG) === 0))
    throw new Error('root directory self entry is not followed by its parent entry',);
  if ((selfRecord.extentSector !== rootRecord.extentSector)
    || (selfRecord.dataLength !== rootRecord.dataLength))
    throw new Error('root directory self entry extent disagrees with the primary volume descriptor',);
  if ((parentRecord.extentSector !== rootRecord.extentSector)
    || (parentRecord.dataLength !== rootRecord.dataLength))
    throw new Error('root directory parent entry extent disagrees with the primary volume descriptor',);

  const files: SeedFile[] = [];
  for (const record of directoryRecords.slice(EVEN_MODULUS,)) {
    if ((record.flags & DIR_RECORD_DIRECTORY_FLAG) !== 0)
      throw new Error(`root directory entry ${JSON.stringify(record.identifier,)} is a directory`,);
    if (!record.identifier.endsWith(FILE_VERSION_SUFFIX,))
      throw new Error(
        `file identifier ${JSON.stringify(record.identifier,)} lacks version suffix ${JSON.stringify(FILE_VERSION_SUFFIX,)}`,
      );
    const fileStart = record.extentSector * blockSize;
    const fileEnd = fileStart + record.dataLength;
    if (fileEnd > iso.length)
      throw new Error(
        `file ${JSON.stringify(record.identifier,)} extent at sector ${record.extentSector} length ${record.dataLength} runs past the image`,
      );
    files.push({
      ...record,
      data: iso.slice(fileStart, fileEnd,),
    },);
  }
  return {
    directoryRecords,
    files,
  };
}

/**
 Parse an image through its volume descriptors, path tables, root directory
 records and file extents.

 @param iso - image bytes

 @returns the parsed image, after checking its structures agree
 */
function parseIso(iso: Uint8Array,): ParsedIso {
  const descriptors = readVolumeDescriptors(iso,);
  const pvd = descriptors.find(function isPrimary(descriptor,) {
    return descriptor.type === VOLUME_DESCRIPTOR_TYPE_PRIMARY;
  },);
  if (pvd === undefined)
    throw new Error('volume descriptor set has no primary volume descriptor',);
  const terminator = descriptors.find(function isTerminator(descriptor,) {
    return descriptor.type === VOLUME_DESCRIPTOR_TYPE_TERMINATOR;
  },);
  if (terminator === undefined)
    throw new Error('volume descriptor set has no terminator',);

  const volumeId = decodeAscii(
    iso,
    pvd.offset + PVD_VOLUME_ID_OFFSET,
    PVD_VOLUME_ID_LENGTH,
  ).trimEnd();
  const volumeSpaceSize = readBothEndian32(
    iso,
    pvd.offset + PVD_VOLUME_SPACE_SIZE_OFFSET,
  );
  const blockSize = readBothEndian16(
    iso,
    pvd.offset + PVD_BLOCK_SIZE_OFFSET,
  );
  if (blockSize !== ISO_SECTOR_SIZE)
    throw new Error(`logical block size ${blockSize} is not ${ISO_SECTOR_SIZE}`,);
  const pathTableSize = readBothEndian32(
    iso,
    pvd.offset + PVD_PATH_TABLE_SIZE_OFFSET,
  );
  const pathTableLSector = readUint32(
    iso,
    pvd.offset + PVD_PATH_TABLE_L_OFFSET,
    true,
  );
  const pathTableMSector = readUint32(
    iso,
    pvd.offset + PVD_PATH_TABLE_M_OFFSET,
    false,
  );
  const rootRecord = readDirectoryRecord(
    iso,
    pvd.offset + PVD_ROOT_DIRECTORY_RECORD_OFFSET,
  );

  const pathTableLittleEndian = readPathTable({
    blockSize,
    iso,
    littleEndian: true,
    pathTableSize,
    sector: pathTableLSector,
  },);
  const pathTableBigEndian = readPathTable({
    blockSize,
    iso,
    littleEndian: false,
    pathTableSize,
    sector: pathTableMSector,
  },);
  for (const [tableName, entries,] of [
    [
      'type L',
      pathTableLittleEndian,
    ],
    [
      'type M',
      pathTableBigEndian,
    ],
  ] as const) {
    const [rootEntry,] = entries;
    if ((entries.length !== 1) || (rootEntry === undefined))
      throw new Error(`${tableName} path table has ${entries.length} entries instead of one root entry`,);
    if ((rootEntry.identifier !== SELF_IDENTIFIER)
      || (rootEntry.parentDirectoryNumber !== ROOT_PARENT_DIRECTORY_NUMBER))
      throw new Error(`${tableName} path table root entry is not the root directory`,);
    if (rootEntry.extentSector !== rootRecord.extentSector)
      throw new Error(
        `${tableName} path table root extent ${rootEntry.extentSector} disagrees with the primary volume descriptor root extent ${rootRecord.extentSector}`,
      );
  }

  const { directoryRecords, files, } = readRootDirectory({
    blockSize,
    iso,
    rootRecord,
  },);

  return {
    blockSize,
    descriptors,
    directoryRecords,
    files,
    pathTableBigEndian,
    pathTableLittleEndian,
    pathTableSize,
    pvd: {
      offset: pvd.offset,
      rootRecord,
      volumeSpaceSize,
    },
    volumeId,
  };
}

/**
 Check an image's volume identity and seed files against what a case expects.

 @param files - expected files with their exact bytes

 @param iso - image bytes

 @param volumeId - expected volume identifier

 @returns the parsed image
 */
function checkIsoMatchesSeedFiles({
  files,
  iso,
  volumeId,
}: {
  readonly files: readonly ExpectedSeedFile[];
  readonly iso: Uint8Array;
  readonly volumeId: string;
},): ParsedIso {
  const parsed = parseIso(iso,);
  if (parsed.volumeId !== volumeId)
    throw new Error(
      `volume identifier ${JSON.stringify(parsed.volumeId,)} does not match ${JSON.stringify(volumeId,)}`,
    );

  const expectedIdentifiers = files
    .map(function expectedIdentifier(file,) {
      return `${file.name}${FILE_VERSION_SUFFIX}`;
    },)
    .toSorted();
  const actualIdentifiers = parsed.files
    .map(function actualIdentifier(file,) {
      return file.identifier;
    },)
    .toSorted();
  if ((actualIdentifiers.length !== expectedIdentifiers.length)
    || actualIdentifiers.some(function differs(identifier, index,) {
      return identifier !== expectedIdentifiers[index];
    },))
    throw new Error(
      `file identifiers ${JSON.stringify(actualIdentifiers,)} do not match ${JSON.stringify(expectedIdentifiers,)}`,
    );

  for (const expected of files) {
    const identifier = `${expected.name}${FILE_VERSION_SUFFIX}`;
    const actual = parsed.files.find(function isExpected(file,) {
      return file.identifier === identifier;
    },);
    if (actual === undefined)
      throw new Error(`file ${JSON.stringify(identifier,)} is missing`,);
    if (actual.data.length !== expected.data.length)
      throw new Error(
        `file ${JSON.stringify(identifier,)} length ${actual.data.length} does not match ${expected.data.length}`,
      );
    for (
      let index = 0;
      index < expected.data.length;
      index += 1
    ) {
      if (actual.data[index] !== expected.data[index])
        throw new Error(`file ${JSON.stringify(identifier,)} content differs from the expected bytes`,);
    }
  }
  return parsed;
}

//endregion

await describe({
  name: createIso.name,
  children: [
    //region Volume descriptor sequence

    it({
      name: 'writes a primary volume descriptor and ends the set with a terminator at the same signature',
      fn: async () => {
        const encoder = new TextEncoder();
        const iso = createIso({
          files: [
            { data: encoder.encode('hello',), name: 'test-file', },
          ],
          volumeId: 'TESTLABEL',
        },);

        const parsed = parseIso(iso,);
        const descriptorTypes = parsed.descriptors
          .map(function descriptorType(descriptor,) {
            return descriptor.type;
          },);
        expect(descriptorTypes,).toEqual([
          VOLUME_DESCRIPTOR_TYPE_PRIMARY,
          VOLUME_DESCRIPTOR_TYPE_TERMINATOR,
        ],);
      },
    },),

    it({
      name: 'sets the volume identifier and the volume size from the image length',
      fn: async () => {
        const encoder = new TextEncoder();
        const iso = createIso({
          files: [
            { data: encoder.encode('data',), name: 'file', },
          ],
          volumeId: 'cidata',
        },);

        const parsed = parseIso(iso,);
        expect(parsed.volumeId,).toBe('cidata',);
        expect(parsed.blockSize,).toBe(ISO_SECTOR_SIZE,);
        expect(parsed.pvd.volumeSpaceSize * parsed.blockSize,).toBe(iso.length,);
      },
    },),

    //endregion

    //region Path tables

    it({
      name: 'writes both endian path tables with the root extent named by the primary volume descriptor',
      fn: async () => {
        const encoder = new TextEncoder();
        const iso = createIso({
          files: [
            { data: encoder.encode('instance-id: test\n',), name: 'meta-data', },
          ],
          volumeId: 'cidata',
        },);

        const parsed = parseIso(iso,);
        const rootEntry = {
          extentSector: parsed.pvd.rootRecord.extentSector,
          identifier: SELF_IDENTIFIER,
          parentDirectoryNumber: ROOT_PARENT_DIRECTORY_NUMBER,
        };
        expect(parsed.pathTableLittleEndian,).toEqual([rootEntry,],);
        expect(parsed.pathTableBigEndian,).toEqual([rootEntry,],);
      },
    },),

    //endregion

    //region Root directory records and files

    it({
      name: 'lists the self, parent and versioned file records in the root directory',
      fn: async () => {
        const encoder = new TextEncoder();
        const iso = createIso({
          files: [
            { data: encoder.encode('#cloud-config\n',), name: 'user-data', },
            { data: encoder.encode('instance-id: test\n',), name: 'meta-data', },
          ],
          volumeId: 'cidata',
        },);

        const parsed = parseIso(iso,);
        const recordIdentifiers = parsed.directoryRecords
          .map(function recordIdentifier(record,) {
            return record.identifier;
          },);
        expect(recordIdentifiers,).toEqual([
          SELF_IDENTIFIER,
          PARENT_IDENTIFIER,
          'user-data;1',
          'meta-data;1',
        ],);
        expect(parsed.directoryRecords.slice(SPECIAL_DIRECTORY_RECORD_COUNT,)
          .every(function isFile(record,) {
            return (record.flags & DIR_RECORD_DIRECTORY_FLAG) === 0;
          },),).toBe(true,);
      },
    },),

    it({
      name: 'reads every file through the extent and length in its root directory record',
      fn: async () => {
        const encoder = new TextEncoder();
        const userData = encoder.encode('#cloud-config\nhostname: test\n',);
        const metaData = encoder.encode('instance-id: test\n',);
        const iso = createIso({
          files: [
            { data: userData, name: 'user-data', },
            { data: metaData, name: 'meta-data', },
          ],
          volumeId: 'cidata',
        },);

        const parsed = checkIsoMatchesSeedFiles({
          files: [
            { data: userData, name: 'user-data', },
            { data: metaData, name: 'meta-data', },
          ],
          iso,
          volumeId: 'cidata',
        },);
        const fileTexts = parsed.files
          .map(function fileText(file,) {
            return TEXT_DECODER.decode(file.data,);
          },);
        expect(fileTexts,).toEqual([
          '#cloud-config\nhostname: test\n',
          'instance-id: test\n',
        ],);
      },
    },),

    it({
      name: 'reads a file larger than one sector through its directory record',
      fn: async () => {
        const encoder = new TextEncoder();
        const content = encoder.encode(
          'x'.repeat(ISO_SECTOR_SIZE + BYTES_PAST_FIRST_SECTOR,),
        );
        const iso = createIso({
          files: [
            { data: content, name: 'user-data', },
          ],
          volumeId: 'cidata',
        },);

        const parsed = checkIsoMatchesSeedFiles({
          files: [
            { data: content, name: 'user-data', },
          ],
          iso,
          volumeId: 'cidata',
        },);
        const [file,] = parsed.files;
        expect(file?.data.length,).toBe(content.length,);
      },
    },),

    //endregion

    //region Broken structures are detected

    it({
      name: 'detects a file directory record whose extent points at the wrong sector',
      fn: async () => {
        const encoder = new TextEncoder();
        const content = encoder.encode('cloud-init-test-data',);
        const iso = createIso({
          files: [
            { data: content, name: 'user-data', },
          ],
          volumeId: 'cidata',
        },);
        const parsed = parseIso(iso,);
        const [fileRecord,] = parsed.files;
        if (fileRecord === undefined)
          throw new Error('fixture image does not hold the file record',);

        const corrupted = iso.slice();
        writeBothEndian32(
          corrupted,
          fileRecord.recordOffset + DIR_RECORD_EXTENT_OFFSET,
          parsed.pvd.rootRecord.extentSector,
        );

        expect(
          function checkCorrupted() {
            return checkIsoMatchesSeedFiles({
              files: [
                { data: content, name: 'user-data', },
              ],
              iso: corrupted,
              volumeId: 'cidata',
            },);
          },
        ).toThrow('content differs',);
      },
    },),

    it({
      name: 'detects a file identifier whose version suffix is missing',
      fn: async () => {
        const encoder = new TextEncoder();
        const iso = createIso({
          files: [
            { data: encoder.encode('cloud-init-test-data',), name: 'user-data', },
          ],
          volumeId: 'cidata',
        },);
        const parsed = parseIso(iso,);
        const [fileRecord,] = parsed.files;
        if (fileRecord === undefined)
          throw new Error('fixture image does not hold the file record',);

        const corrupted = iso.slice();
        const identifierStart = fileRecord.recordOffset + DIR_RECORD_ID_OFFSET;
        const suffixOffset = (identifierStart + fileRecord.identifier.length)
          - FILE_VERSION_SUFFIX.length;
        corrupted[suffixOffset] = BROKEN_IDENTIFIER_BYTE;

        expect(
          function checkCorrupted() {
            return parseIso(corrupted,);
          },
        ).toThrow('lacks version suffix',);
      },
    },),

    it({
      name: 'detects a path table root extent that disagrees with the primary volume descriptor',
      fn: async () => {
        const encoder = new TextEncoder();
        const iso = createIso({
          files: [
            { data: encoder.encode('cloud-init-test-data',), name: 'user-data', },
          ],
          volumeId: 'cidata',
        },);
        const parsed = parseIso(iso,);

        const corrupted = iso.slice();
        const pathTableOffset = readUint32(
          corrupted,
          parsed.pvd.offset + PVD_PATH_TABLE_L_OFFSET,
          true,
        ) * parsed.blockSize;
        const view = new DataView(
          corrupted.buffer,
          corrupted.byteOffset,
          corrupted.byteLength,
        );
        view.setUint32(
          pathTableOffset + PATH_TABLE_ENTRY_EXTENT_OFFSET,
          parsed.pvd.rootRecord.extentSector + WRONG_SECTOR_STEP,
          true,
        );

        expect(
          function checkCorrupted() {
            return parseIso(corrupted,);
          },
        ).toThrow('type L path table root extent',);
      },
    },),

    //endregion
  ],
},);
