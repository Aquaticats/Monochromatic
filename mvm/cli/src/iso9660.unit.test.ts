/**
 Read the cloud-init seed through the descriptors and directory entries a guest uses.
 The field offsets come from the ISO 9660 layout, independently of the writer.
 The image itself tells us where the directory, tables and file contents start.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { createIso, } from '../dist/final/node/index.mjs';

//region ISO 9660 fields for the single-directory cloud-init volume

/** Bytes in a descriptor sector. */
const SECTOR = 2_048;
/** The system area before the first volume descriptor. */
const SYSTEM_AREA_SECTORS = 16;
/** Byte offset of the primary volume descriptor. */
const PRIMARY = SYSTEM_AREA_SECTORS * SECTOR;
/** Volume descriptor fields and values. */
const VOLUME = {
  type: 0,
  primary: 1,
  terminator: 255,
  signature: 1,
  version: 6,
  id: 40,
  idSize: 32,
  blocks: 80,
  blockSize: 128,
  tableSize: 132,
  littleTable: 140,
  bigTable: 148,
  root: 156,
} as const;
/** A root-only path table has one identifier byte and one padding byte. */
const TABLE = {
  length: 0,
  extent: 2,
  parentNumber: 6,
  name: 8,
  size: 10,
  rootNumber: 1,
} as const;
/** Directory record fields and flags. */
const RECORD = {
  length: 0,
  extent: 2,
  bytes: 10,
  flags: 25,
  directory: 0x02,
  file: 0,
  idLength: 32,
  id: 33,
  self: 0,
  parent: 1,
} as const;
/** Every regular file in this seed has a versioned identifier. */
const SUFFIX = ';1';
/** Label used by cloud-init to find its seed volume. */
const LABEL = 'cidata';

//endregion ISO 9660 fields for the single-directory cloud-init volume

//region Follow the on-disk pointers

/**
 Read a sector number or byte count and check its second encoding.
 */
function both32(field: Buffer,): number {
  /** Little-endian half of a duplicated integer. */
  const value = field.readUInt32LE();
  expect(field.readUInt32BE(Uint32Array.BYTES_PER_ELEMENT,),).toBe(value,);
  return value;
}

/**
 Follow the directory record length and check padding for either identifier parity.
 */
function recordAt(rest: Buffer,): Buffer {
  /** Bytes occupied by the identifier and fixed fields, before alignment. */
  const unpadded = RECORD.id + rest.readUInt8(RECORD.idLength,);
  /** Directory records must have an even length. */
  const length = rest.readUInt8(RECORD.length,);
  expect(length,).toBe(unpadded + (unpadded % Uint16Array.BYTES_PER_ELEMENT),);
  expect(length,).toBeLessThanOrEqual(rest.length,);
  if (length > unpadded)
    expect(rest.readUInt8(unpadded,),).toBe(0,);
  return rest.subarray(0, length,);
}

/**
 Read the address and exact byte length of a directory or file.
 */
function location(record: Buffer,) {
  return {
    block: both32(record.subarray(RECORD.extent,),),
    bytes: both32(record.subarray(RECORD.bytes,),),
  };
}

/**
 Read a root path table in the byte order specified by its volume descriptor field.
 */
function pathTable({
  image,
  little,
}: {
  readonly image: Buffer;
  readonly little: boolean;
},) {
  /** Path tables point to the same directory in opposite byte orders. */
  const block = little
    ? image.readUInt32LE(PRIMARY + VOLUME.littleTable,)
    : image.readUInt32BE(PRIMARY + VOLUME.bigTable,);
  /** Limit the read to the byte count in the descriptor. */
  const size = both32(image.subarray(PRIMARY + VOLUME.tableSize,),);
  expect(size,).toBe(TABLE.size,);
  /** Only the root entry fits this volume. */
  const entry = image.subarray(block * SECTOR, (block * SECTOR) + size,);
  expect(entry.readUInt8(TABLE.length,),).toBe(1,);
  expect(entry.readUInt8(TABLE.name,),).toBe(RECORD.self,);
  expect(entry.readUInt8(TABLE.name + 1,),).toBe(0,);
  return {
    block: little ? entry.readUInt32LE(TABLE.extent,) : entry.readUInt32BE(TABLE.extent,),
    parent: little ? entry.readUInt16LE(TABLE.parentNumber,) : entry.readUInt16BE(TABLE.parentNumber,),
    entry,
  };
}

/**
 Walk the root by each record's length and read the file bytes from the extent it names.
 */
function readSeed(image: Buffer,) {
  /** The descriptor's embedded root record is the starting point. */
  const root = recordAt(image.subarray(PRIMARY + VOLUME.root,),);
  /** Root location and byte count agreed by both byte orders. */
  const directory = location(root,);
  expect(root.readUInt8(RECORD.flags,),).toBe(RECORD.directory,);
  expect(root.readUInt8(RECORD.id,),).toBe(RECORD.self,);
  expect(directory.bytes,).toBe(SECTOR,);
  for (const little of [true, false,]) {
    /** Either path table must lead to the descriptor's root. */
    const table = pathTable({ image, little, },);
    expect(table.parent,).toBe(TABLE.rootNumber,);
    if (table.block !== directory.block)
      throw new Error('path table and descriptor disagree on the root extent',);
  }
  /** The seed writer allocates a single block to its root directory. */
  const start = directory.block * SECTOR;
  /** Unconsumed part of the directory, including any zero padding at the end. */
  let remaining = image.subarray(start, start + directory.bytes,);
  for (const id of [RECORD.self, RECORD.parent,]) {
    /** Both special records lead back to this same root. */
    const special = recordAt(remaining,);
    expect(special.readUInt8(RECORD.flags,),).toBe(RECORD.directory,);
    expect(special.readUInt8(RECORD.idLength,),).toBe(1,);
    expect(special.readUInt8(RECORD.id,),).toBe(id,);
    expect(location(special,),).toEqual(directory,);
    remaining = remaining.subarray(special.length,);
  }
  /** Views into the image let corruption tests change the actual on-disk records. */
  const files: { readonly name: string; readonly data: Buffer; readonly record: Buffer }[] = [];
  while ((remaining.length > 0) && (remaining.readUInt8(RECORD.length,) !== 0)) {
    /** A record must advance the cursor and stay within the directory. */
    const record = recordAt(remaining,);
    expect(record.readUInt8(RECORD.flags,),).toBe(RECORD.file,);
    /** Exclude the version and any alignment byte from the filename. */
    const identifier = record.toString('ascii', RECORD.id, RECORD.id + record.readUInt8(RECORD.idLength,),);
    if (!identifier.endsWith(SUFFIX,))
      throw new Error('file identifier lacks version suffix',);
    /** File extent measured in blocks, length measured in bytes. */
    const { block, bytes, } = location(record,);
    /** File byte offset derived solely from the record. */
    const offset = block * SECTOR;
    expect(offset + bytes,).toBeLessThanOrEqual(image.length,);
    files.push({
      name: identifier.slice(0, -SUFFIX.length,),
      data: image.subarray(offset, offset + bytes,),
      record,
    },);
    remaining = remaining.subarray(record.length,);
  }
  /** The end marker and every remaining byte are zero. */
  const padding = Buffer.alloc(remaining.length,);
  expect(remaining.equals(padding,),).toBe(true,);
  return files;
}

//endregion Follow the on-disk pointers

//region Seed fixtures and corruption controls

/** Include both identifier parities and a file spanning a block boundary. */
const FILES = [
  { name: 'user-data', data: Buffer.from('#cloud-config\nhostname: seed\n',), },
  { name: 'meta-data', data: Buffer.from('instance-id: example\n',), },
  { name: 'network-config', data: Buffer.from(`${'x'.repeat(SECTOR,)}y`,), },
] as const;

/** Each case owns a fresh image because corruption tests edit its bytes. */
function seed(): Buffer {
  return Buffer.from(createIso({ files: FILES, volumeId: LABEL, },),);
}

/** Read the first record of a known nonempty seed for editing. */
function firstFile(image: Buffer,): Buffer {
  /** First file after the two special directory entries. */
  const [first,] = readSeed(image,);
  if (first === undefined)
    throw new Error('the seed directory lists no files',);
  return first.record;
}

/** Compare the extracted payloads and names with what the caller supplied. */
function checkSeed(image: Buffer,): void {
  /** All file records in disk order. */
  const files = readSeed(image,);
  expect(files.map(function name(file,) {
    return file.name;
  },),).toEqual(FILES.map(function expectedName(file,) {
    return file.name;
  },),);
  for (const [index, file,] of files.entries()) {
    /** Matching caller payload whose size must also agree. */
    const expected = FILES[index];
    if ((expected === undefined) || (!file.data.equals(expected.data,)))
      throw new Error(`content differs for ${file.name}`,);
  }
}

await describe({
  name: createIso.name,
  children: [
    it({
      name: 'writes the primary and terminal descriptors with the seed label and image size',
      fn: async () => {
        const image = seed();
        for (const [offset, type,] of [[PRIMARY, VOLUME.primary,], [PRIMARY + SECTOR, VOLUME.terminator,],] as const) {
          const descriptor = image.subarray(offset, offset + SECTOR,);
          expect(descriptor.readUInt8(VOLUME.type,),).toBe(type,);
          expect(descriptor.toString('ascii', VOLUME.signature, VOLUME.version,),).toBe('CD001',);
          expect(descriptor.readUInt8(VOLUME.version,),).toBe(1,);
        }
        const primary = image.subarray(PRIMARY, PRIMARY + SECTOR,);
        const label = primary.toString('ascii', VOLUME.id, VOLUME.id + VOLUME.idSize,);
        expect(label.trimEnd(),).toBe(LABEL,);
        expect(primary.readUInt16LE(VOLUME.blockSize,),).toBe(SECTOR,);
        expect(primary.readUInt16BE(VOLUME.blockSize + Uint16Array.BYTES_PER_ELEMENT,),).toBe(SECTOR,);
        expect(both32(primary.subarray(VOLUME.blocks,),) * SECTOR,).toBe(image.length,);
      },
    },),
    it({
      name: 'finds versioned cloud-init files through both root tables and the directory, including multi-block data',
      fn: async () => {
        checkSeed(seed(),);
      },
    },),
    it({
      name: 'detects an extent redirected to a different file',
      fn: async () => {
        const image = seed();
        const first = firstFile(image,);
        const [, second,] = readSeed(image,);
        if (second === undefined)
          throw new Error('the control needs a second file',);
        const wrong = location(second.record,).block;
        first.writeUInt32LE(wrong, RECORD.extent,);
        first.writeUInt32BE(wrong, RECORD.extent + Uint32Array.BYTES_PER_ELEMENT,);
        expect(() => checkSeed(image,)).toThrow('content differs for user-data',);
      },
    },),
    it({
      name: 'detects a missing identifier version',
      fn: async () => {
        const image = seed();
        const record = firstFile(image,);
        const version = (RECORD.id + record.readUInt8(RECORD.idLength,)) - SUFFIX.length;
        record.write('X', version, 'ascii',);
        expect(() => checkSeed(image,)).toThrow('lacks version suffix',);
      },
    },),
    it({
      name: 'detects a root extent changed in only the big-endian path table',
      fn: async () => {
        const image = seed();
        const { block, entry, } = pathTable({ image, little: false, },);
        entry.writeUInt32BE(block + 1, TABLE.extent,);
        expect(() => checkSeed(image,)).toThrow('path table and descriptor disagree',);
      },
    },),
  ],
},);

//endregion Seed fixtures and corruption controls
