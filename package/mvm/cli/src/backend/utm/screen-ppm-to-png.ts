/**
 Reading the PPM picture QEMU's monitor writes for `screendump`, telling a
 blank screen from a drawn one, and encoding it as PNG so a caller gets a PNG
 file without a converter program on the Mac.

 @module
 */

import { deflateSync, } from 'node:zlib';

//region Reading

/**
 One decoded picture: its width, height and row-major RGB bytes.
 */
export type ScreenPicture = {
  readonly height: number;
  readonly pixels: Buffer;
  readonly width: number;
};

/**
 Whether every byte of the picture's pixels is zero, an all-black frame.

 @param picture - decoded picture

 @returns whether nothing was drawn yet

 @example
 ```ts
 isAllBlack({ height: 1, pixels: Buffer.from([0, 0, 0]), width: 1 }); // true
 ```
 */
export function isAllBlack(picture: ScreenPicture,): boolean {
  for (const byte of picture.pixels) {
    if (byte !== 0)
      return false;
  }
  return true;
}

/**
 Splits a PPM header token from the binary body.

 @param data - whole PPM file bytes

 @returns tokens and the offset where the binary pixels start
 */
function readTokens(data: Buffer,): { readonly offset: number; readonly tokens: readonly string[]; } {
  /**
   Header tokens read so far.
   */
  const tokens: string[] = [];
  let index = 0;
  while (tokens.length < 4) {
    while ((index < data.length) && ((data[index] === 0x20) || (data[index] === 0x0A)
      || (data[index] === 0x0D) || (data[index] === 0x09))) {
      index += 1;
    }
    if (data[index] === 0x23) {
      while ((index < data.length) && (data[index] !== 0x0A))
        index += 1;
      continue;
    }
    /**
     Start of the current token.
     */
    const start = index;
    while ((index < data.length) && (data[index] !== 0x20) && (data[index] !== 0x0A)
      && (data[index] !== 0x0D) && (data[index] !== 0x09)) {
      index += 1;
    }
    if (index === start)
      break;
    tokens.push(data.subarray(start, index,)
      .toString('ascii',),);
  }
  // One whitespace byte separates the header from the binary pixels.
  index += 1;
  return {
    offset: index,
    tokens,
  };
}

/**
 Parses a binary PPM (P6) picture as QEMU's `screendump` writes it.

 @param data - file bytes

 @returns width, height and RGB pixels

 @throws Error when the file is not a binary PPM with 8-bit channels

 @example
 ```ts
 const picture = parsePpm(await readFile('screen.ppm'));
 ```
 */
export function parsePpm(data: Buffer,): ScreenPicture {
  /**
   Header tokens of the PPM file.
   */
  const { offset, tokens } = readTokens(data,);
  if ((tokens[0] !== 'P6') || (tokens.length < 4))
    throw new Error('the screen picture is not a binary PPM (P6) file',);
  /**
   Width in pixels.
   */
  const width = Number(tokens[1],);
  /**
   Height in pixels.
   */
  const height = Number(tokens[2],);
  /**
   Largest channel value, which 8-bit channels hold as 255.
   */
  const maxval = Number(tokens[3],);
  if ((!Number.isInteger(width,)) || (!Number.isInteger(height,)) || (width <= 0)
    || (height <= 0) || (maxval !== 255)) {
    throw new Error(`the screen picture has an unusable PPM header (${tokens.join(' ',)})`,);
  }
  /**
   Bytes the pixels must hold.
   */
  const needed = width * height * 3;
  /**
   Pixel bytes after the header.
   */
  const pixels = data.subarray(
    offset,
    offset + needed,
  );
  if (pixels.length < needed)
    throw new Error(`the screen picture is cut short: ${String(pixels.length,)} of ${String(needed,)} pixel bytes`,);
  return {
    height,
    pixels,
    width,
  };
}

//endregion Reading

//region Writing PNG

/**
 CRC-32 table for PNG chunks, built once.
 */
const CRC_TABLE: Uint32Array = (function buildTable(): Uint32Array {
  /**
   Table of 256 entries.
   */
  const table = new Uint32Array(256,);
  for (let n = 0; n < 256; n += 1) {
    let c = n;
    for (let k = 0; k < 8; k += 1)
      c = ((c & 1) === 1) ? (0xEDB88320 ^ (c >>> 1)) : (c >>> 1);
    table[n] = c >>> 0;
  }
  return table;
})();

/**
 CRC-32 of some bytes.

 @param bytes - chunk type and data

 @returns unsigned checksum
 */
function crc32(bytes: Buffer,): number {
  let crc = 0xFFFFFFFF;
  for (const byte of bytes)
    crc = CRC_TABLE[(crc ^ byte) & 0xFF]! ^ (crc >>> 8);
  return (crc ^ 0xFFFFFFFF) >>> 0;
}

/**
 One PNG chunk: length, type, data and checksum.

 @param type - four-character chunk type

 @param data - chunk body

 @returns the chunk bytes
 */
function chunk({
  data,
  type,
}: {
  readonly data: Buffer;
  readonly type: string;
},): Buffer {
  /**
   Type and data together, checksummed as one.
   */
  const typed = Buffer.concat([
    Buffer.from(
      type,
      'ascii',
    ),
    data,
  ],);
  /**
   Length as a big-endian 32-bit word.
   */
  const length = Buffer.alloc(4,);
  length.writeUInt32BE(data.length, 0,);
  /**
   Checksum as a big-endian 32-bit word.
   */
  const sum = Buffer.alloc(4,);
  sum.writeUInt32BE(crc32(typed,), 0,);
  return Buffer.concat([
    length,
    typed,
    sum,
  ],);
}

/**
 Encodes an RGB picture as a PNG file.

 @param picture - width, height and RGB pixels

 @returns PNG file bytes

 @example
 ```ts
 await writeFile('screen.png', encodePng(picture));
 ```
 */
export function encodePng(picture: ScreenPicture,): Buffer {
  /**
   Header chunk carrying width, height, 8-bit RGB and no interlace.
   */
  const header = Buffer.alloc(13,);
  header.writeUInt32BE(picture.width, 0,);
  header.writeUInt32BE(picture.height, 4,);
  header[8] = 8;
  header[9] = 2;
  /**
   Scanlines, each row prefixed with filter type 0 (none).
   */
  const stride = picture.width * 3;
  /**
   Every scanline of the picture.
   */
  const raw = Buffer.alloc((stride + 1) * picture.height,);
  for (let row = 0; row < picture.height; row += 1) {
    raw[row * (stride + 1)] = 0;
    picture.pixels.copy(
      raw,
      (row * (stride + 1)) + 1,
      row * stride,
      (row * stride) + stride,
    );
  }
  return Buffer.concat([
    Buffer.from([
      0x89,
      0x50,
      0x4E,
      0x47,
      0x0D,
      0x0A,
      0x1A,
      0x0A,
    ],),
    chunk({
      data: header,
      type: 'IHDR',
    },),
    chunk({
      data: deflateSync(raw,),
      type: 'IDAT',
    },),
    chunk({
      data: Buffer.alloc(0,),
      type: 'IEND',
    },),
  ],);
}

//endregion Writing PNG
