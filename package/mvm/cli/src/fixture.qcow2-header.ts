/**
 Test helper that writes the start of a qcow2 disk the way QEMU does: the magic,
 version 3, and when asked a backing file name at byte 512 with its offset and
 length in the header. Used by the tests of the header reader and of the removal
 of old ReactOS templates.

 @module
 */

/**
 Where the helper puts the backing file name.
 */
const BACKING_NAME_OFFSET = 512;

/**
 Bytes the helper writes, enough to hold the header and a name.
 */
const DISK_BYTES = 1_024;

/**
 Start of a qcow2 disk naming `backing` as its backing file, or none when it is empty.

 @param backing - the backing file's name as the header holds it

 @returns the bytes

 @example
 ```ts
 await writeFile('disk.qcow2', qcow2Header('/cache/template.qcow2'));
 ```
 */
export function qcow2Header(backing: string,): Buffer {
  /**
   The disk's first bytes, zero where the header says nothing.
   */
  const bytes = Buffer.alloc(DISK_BYTES,);
  bytes.write(
    'QFI\u00FB',
    0,
    'latin1',
  );
  bytes.writeUInt32BE(
    3,
    4,
  );
  if (backing !== '') {
    bytes.writeBigUInt64BE(
      BigInt(BACKING_NAME_OFFSET,),
      8,
    );
    bytes.writeUInt32BE(
      Buffer.byteLength(backing,),
      16,
    );
    bytes.write(
      backing,
      BACKING_NAME_OFFSET,
    );
  }
  return bytes;
}
