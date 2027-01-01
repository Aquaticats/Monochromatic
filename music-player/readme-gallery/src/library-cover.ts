/* oxlint-disable eslint/no-magic-numbers -- PNG format bytes, colours and chunk constants are the format's own. */
/**
 The plain invented PNG cover embedded in the featured gallery song.

 @example
 ```ts
 import { coverPngBytes, } from './library-cover.ts';

 await coverPngBytes();
 ```

 @packageDocumentation
 */

import { promisify, } from 'node:util';
import { deflate, } from 'node:zlib';

/**
 Promise form of node:zlib's deflate.
 */
const deflateAsync = promisify(deflate,);

/**
 Width and height in pixels of the plain invented cover picture.
 */
export const COVER_SIZE_PX = 256;

/**
 The plain invented cover's background colour, the gallery's own default accent.
 */
const COVER_BACKGROUND = [
  0x4E,
  0x5E,
  0x8B,
] as const;

/**
 The plain invented cover's inner square colour, a pale lantern-like paper tone.
 */
const COVER_PAPER = [
  0xF4,
  0xE8,
  0xCC,
] as const;

/**
 One lantern square's inset from the cover edge, in pixels.
 */
const COVER_PAPER_INSET = 64;

/**
 How many bits one byte holds.
 */
const BYTE_BITS = 8;

/**
 Largest value of one byte.
 */
const BYTE_MASK = 0xFF;

/**
 The reflected CRC-32 polynomial used by PNG chunks.
 */
const CRC_POLYNOMIAL = 0xED_B8_83_20;

/**
 The starting value of a CRC-32 checksum.
 */
const CRC_INITIAL = 0xFF_FF_FF_FF;

/**
 Length in bytes of a PNG chunk's length, type and CRC fields outside its data.
 */
const PNG_CHUNK_OVERHEAD = 12;

/**
 Number of bytes in one RGB pixel.
 */
const RGB_CHANNELS = 3;

/**
 Filter byte at the start of each PNG scanline.
 */
const PNG_FILTER_NONE = 0;

/**
 Byte width of a PNG length or CRC field, big-endian.
 */
const PNG_LENGTH_BYTES = 4;

/**
 Bytes of the PNG signature.
 */
const PNG_SIGNATURE = [
  0x89,
  0x50,
  0x4E,
  0x47,
  0x0D,
  0x0A,
  0x1A,
  0x0A,
] as const;

/**
 One CRC-32 table value after all bits of a byte are folded.

 @param index - byte value from zero to 255

 @returns the reflected CRC-32 value for the byte
 */
function crcForIndex(index: number,): number {
  /**
   Empty bit slots to fold.
   */
  const slots = Array.from(
    { length: BYTE_BITS, },
    function zero(): number {
      return 0;
    },
  );
  return slots.reduce(
    function foldBit(value: number,): number {
      return (value & 1) !== 0 ? (CRC_POLYNOMIAL ^ (value >>> 1)) : (value >>> 1);
    },
    index,
  );
}

/**
 Builds the CRC-32 lookup table for PNG chunks.

 @returns table of 256 reflected CRC-32 values
 */
function buildCrcTable(): Uint32Array {
  /**
   Table of 256 reflected CRC-32 values.
   */
  const table = new Uint32Array(256,);
  for (let index = 0; index <= BYTE_MASK; index += 1)
    table[index] = crcForIndex(index,) >>> 0;
  return table;
}

/**
 The CRC-32 lookup table for PNG chunks.
 */
const CRC_TABLE = buildCrcTable();

/**
 CRC-32 of a byte string, as PNG chunks store.

 @param bytes - bytes to checksum

 @returns the checksum
 */
function crc32(bytes: Uint8Array,): number {
  /**
   Running reflected CRC-32 value.
   */
  const crc = bytes.reduce(
    function update(
      current,
      byte,
    ) {
    /**
     The table entry the current byte selects.
     */
      const entry = CRC_TABLE[(current ^ byte) & BYTE_MASK] ?? 0;
      return entry ^ (current >>> BYTE_BITS);
    },
    CRC_INITIAL,
  );
  return (crc ^ CRC_INITIAL) >>> 0;
}

/**
 Writes one PNG chunk: length, type, data and CRC.

 @param type - four-character chunk type

 @param data - chunk payload

 @returns the encoded chunk
 */
function pngChunk(
  {
    data,
    type,
  }: {
    readonly data: Uint8Array;
    readonly type: string;
  },
): Uint8Array {
  /**
   Four-byte type tag.
   */
  const typeBytes = new TextEncoder()
    .encode(type,);
  /**
   The finished chunk.
   */
  const out = new Uint8Array(PNG_CHUNK_OVERHEAD + data.length,);
  /**
   Big-endian writer for length and CRC.
   */
  const view = new DataView(out.buffer,);
  view.setUint32(
    0,
    data.length,
  );
  out.set(
    typeBytes,
    PNG_LENGTH_BYTES,
  );
  out.set(
    data,
    PNG_LENGTH_BYTES + PNG_LENGTH_BYTES,
  );
  view.setUint32(
    PNG_LENGTH_BYTES + PNG_LENGTH_BYTES
      + data.length,
    crc32(out.subarray(
      PNG_LENGTH_BYTES,
      PNG_LENGTH_BYTES + PNG_LENGTH_BYTES
        + data.length,
    ),),
  );
  return out;
}

/**
 Concatenates byte arrays in order.

 @param pieces - byte arrays to join

 @returns one byte array holding each piece in turn
 */
function joinBytes(pieces: readonly Uint8Array[],): Uint8Array {
  /**
   Total byte count of the joined array.
   */
  const total = pieces.reduce(
    function sumOf(
      length,
      piece,
    ) {
      return length + piece.length;
    },
    0,
  );
  return (function fillBytes(): Uint8Array {
    /**
     The joined array.
     */
    const out = new Uint8Array(total,);
    /**
     Write position in the joined array.
     */
    let offset = 0;
    for (const piece of pieces) {
      out.set(
        piece,
        offset,
      );
      offset += piece.length;
    }
    return out;
  })();
}

/**
 Compresses raw scanlines with the zlib deflate stream later wrapped in an IDAT chunk.

 @param raw - unfiltered scanlines

 @returns compressed bytes
 */
async function deflateBytes(raw: Uint8Array,): Promise<Uint8Array> {
  /**
   Compressed bytes returned by node:zlib's deflate.
   */
  const compressed = await deflateAsync(raw,);
  return new Uint8Array(compressed,);
}

/**
 A plain invented PNG cover picture: a pale square on the gallery's indigo background.

 @returns the PNG file bytes

 @example
 ```ts
 await coverPngBytes();
 ```
 */
export async function coverPngBytes(): Promise<Uint8Array> {
  /**
   Bytes in one unfiltered RGB scanline: the filter byte and the pixels.
   */
  const scanlineLength = 1 + (COVER_SIZE_PX * RGB_CHANNELS);
  /**
   Raw unfiltered scanlines of the picture.
   */
  const raw = new Uint8Array(scanlineLength * COVER_SIZE_PX,);
  for (let y = 0; y < COVER_SIZE_PX; y += 1) {
    /**
     Offset of this scanline's filter byte.
     */
    const row = y * scanlineLength;
    raw[row] = PNG_FILTER_NONE;
    for (let x = 0; x < COVER_SIZE_PX; x += 1) {
      /**
       Whether the pixel falls inside the inset paper square.
       */
      const inside = (x >= COVER_PAPER_INSET) && (x < (COVER_SIZE_PX
        - COVER_PAPER_INSET))
        && (y >= COVER_PAPER_INSET)
        && (y < (COVER_SIZE_PX
          - COVER_PAPER_INSET));
      /**
       RGB channels of the pixel.
       */
      const colour = inside ? COVER_PAPER : COVER_BACKGROUND;
      /**
       Offset of the pixel's red channel.
       */
      const pixel = row + 1
        + (x * RGB_CHANNELS);
      raw[pixel] = colour[0] ?? 0;
      raw[pixel + 1] = colour[1] ?? 0;
      raw[pixel + 2] = colour[2] ?? 0;
    }
  }
  /**
   Big-endian PNG header: width, height, bit depth 8, RGB colour type 2, and no interlace.
   */
  const header = new Uint8Array(13,);
  /**
   Big-endian writer for the header fields.
   */
  const headerView = new DataView(header.buffer,);
  headerView.setUint32(
    0,
    COVER_SIZE_PX,
  );
  headerView.setUint32(
    4,
    COVER_SIZE_PX,
  );
  header[8] = 8;
  header[9] = 2;
  header[10] = 0;
  header[11] = 0;
  header[12] = 0;
  return joinBytes([
    new Uint8Array(PNG_SIGNATURE,),
    pngChunk({
      data: header,
      type: 'IHDR',
    },),
    pngChunk({
      data: await deflateBytes(raw,),
      type: 'IDAT',
    },),
    pngChunk({
      data: new Uint8Array(),
      type: 'IEND',
    },),
  ],);
}
