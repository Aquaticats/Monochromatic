/**
 Reads which file a qcow2 disk names as its backing file, from the disk's header
 bytes alone.

 `qemu-img info` cannot be used for this: it opens the disk and is refused with
 `Failed to get shared "write" lock` while a guest runs on it, and reading that
 refusal as "names nothing" would let a template go while a running guest uses it.
 The header is read straight from the file instead, which no lock refuses.

 The qcow2 header holds the backing file's offset as a big-endian 64-bit number at
 byte 8 and its length as a big-endian 32-bit number at byte 16 (QEMU's
 `docs/interop/qcow2.txt`).

 @module
 */

import { open, } from 'node:fs/promises';

/**
 The four bytes every qcow2 file starts with.
 */
const QCOW2_MAGIC = Buffer.from(
  'QFI\u00FB',
  'latin1',
);

/**
 Offset of the backing file name's own offset in the header.
 */
const BACKING_OFFSET_FIELD = 8;

/**
 Offset of the backing file name's length in the header.
 */
const BACKING_LENGTH_FIELD = 16;

/**
 Bytes of the header that hold both fields.
 */
const HEADER_BYTES = 20;

/**
 Longest backing file name QEMU writes (`PATH_MAX` on Linux, 4096); a header
 claiming more is not read.
 */
const LONGEST_BACKING_NAME = 4_096;

/**
 Returned when the disk names no backing file.
 */
export const NO_BACKING_FILE: unique symbol = Symbol('returned when a qcow2 disk names no backing file',);

/**
 The backing file a qcow2 disk names, as its header holds it.

 @param path - the disk's path

 @returns the backing file name, or {@link NO_BACKING_FILE}

 @throws Error when the file cannot be read or is not a qcow2 disk; a caller
 deciding whether a template may go treats that as "keep it"

 @example
 ```ts
 const backing = await qcow2BackingFileName('/home/user/.local/share/mvm/vms/dev/disk.qcow2');
 ```
 */
export async function qcow2BackingFileName(path: string,): Promise<string | typeof NO_BACKING_FILE> {
  /**
   The disk, open for reading; closed however the read ends.
   */
  await using handle = await open(
    path,
    'r',
  );
  /**
   The header's first bytes.
   */
  const header = Buffer.alloc(HEADER_BYTES,);
  /**
   How many bytes the header read gave.
   */
  const { bytesRead, } = await handle.read(
    header,
    0,
    HEADER_BYTES,
    0,
  );
  if ((bytesRead < HEADER_BYTES) || (!header.subarray(
    0,
    QCOW2_MAGIC.length,
  )
    .equals(QCOW2_MAGIC,))) {
    throw new Error(`${path} is not a qcow2 disk`,);
  }
  /**
   Where the name starts.
   */
  const offset = header.readBigUInt64BE(BACKING_OFFSET_FIELD,);
  /**
   How long the name is.
   */
  const length = header.readUInt32BE(BACKING_LENGTH_FIELD,);
  if ((offset === 0n) || (length === 0))
    return NO_BACKING_FILE;
  if (length > LONGEST_BACKING_NAME)
    throw new Error(`${path} claims a backing file name of ${String(length,)} bytes, more than any QEMU writes`,);
  /**
   The name's bytes.
   */
  const name = Buffer.alloc(length,);
  /**
   How many of them the read gave.
   */
  const nameRead = await handle.read(
    name,
    0,
    length,
    Number(offset,),
  );
  if (nameRead.bytesRead < length)
    throw new Error(`${path} ends before the backing file name its header points at`,);
  return name.toString('utf8',);
}
