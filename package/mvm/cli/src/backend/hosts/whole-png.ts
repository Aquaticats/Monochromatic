/**
 Telling a whole PNG from one that was cut off on its way from a host computer.

 @module
 */

/**
 Signature at the start of every PNG file.
 */
const PNG_SIGNATURE = Buffer.from(
  '89504e470d0a1a0a',
  'hex',
);

/**
 Empty IEND chunk at the end of every whole PNG file: zero length, type IEND
 and its CRC.
 */
const PNG_IEND_CHUNK = Buffer.from(
  '0000000049454e44ae426082',
  'hex',
);

/**
 Whether bytes begin with the PNG signature and end with the PNG end chunk.

 @param bytes - file bytes brought over from the host

 @returns whether the file has both the signature and the end chunk

 @example
 ```ts
 isWholePng(Buffer.from('89504e470d0a1a0a0000000049454e44ae426082', 'hex')); // true
 ```
 */
export function isWholePng(bytes: Buffer,): boolean {
  if (bytes.length < (PNG_SIGNATURE.length + PNG_IEND_CHUNK.length))
    return false;
  return bytes.subarray(
    0,
    PNG_SIGNATURE.length,
  )
    .equals(PNG_SIGNATURE,)
    && bytes.subarray(bytes.length - PNG_IEND_CHUNK.length,)
      .equals(PNG_IEND_CHUNK,);
}
