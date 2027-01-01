/**
 Reads a qcow2 disk's virtual size from its header bytes alone, so a kept
 template can be compared with the disk size a run asks for without opening the
 image through QEMU.
 
 The qcow2 size field is a big-endian 64-bit number at byte 24 (QEMU's
 `docs/interop/qcow2.txt`).

 @module
 */

import { open, } from 'node:fs/promises';

//region Constants

/**
 The four bytes every qcow2 file starts with.
 */
const QCOW2_MAGIC = Buffer.from(
  'QFI\u00FB',
  'latin1',
);

/**
 Offset of the virtual size field in the header.
 */
const VIRTUAL_SIZE_FIELD = 24;

/**
 Bytes of the header holding the magic and the virtual size.
 */
const HEADER_BYTES = 32;

//endregion Constants

//region Reading

/**
 Reads the virtual size in bytes of one qcow2 disk from its header.

 @param path - the disk's path

 @returns virtual disk size in bytes

 @throws Error when the file cannot be read or is not a qcow2 disk

 @example
 ```ts
 const bytes = await qcow2VirtualSizeBytes('~/.local/share/mvm/run-commit/wt-a.qcow2');
 ```
 */
export async function qcow2VirtualSizeBytes(path: string,): Promise<number> {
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
  if ((bytesRead < HEADER_BYTES)
    || (!header.subarray(
      0,
      QCOW2_MAGIC.length,
    )
      .equals(QCOW2_MAGIC,))) {
    throw new Error(`${path} is not a qcow2 disk`,);
  }
  return Number(header.readBigUInt64BE(VIRTUAL_SIZE_FIELD,),);
}

//endregion Reading
