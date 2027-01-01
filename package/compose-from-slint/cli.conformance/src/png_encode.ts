/**
 Encodes RGBA pixels as an 8-bit PNG file with Node's own zlib, and builds the chunk framing.
 */

import {
  promisify,
} from 'node:util';
import {
  deflate,
} from 'node:zlib';

import {
  CRC32_TABLE,
} from './png_decode.ts';
import type {
  Picture,
} from './png_picture.ts';

/**
 Number of channels in RGBA.
 */
const RGBA_CHANNELS = 4;

/**
 Bytes of a 32-bit chunk field.
 */
const UINT32_BYTES = 4;

/**
 Bytes of a chunk's length and check fields together.
 */
const CHUNK_FRAME_BYTES = 8;

/**
 Bits in one byte.
 */
const BITS_PER_BYTE = 8;

/**
 One byte's mask.
 */
const BYTE_MASK = 0xFF;

/**
 Initial running value of CRC32.
 */
const CRC32_INITIAL = 0xFF_FF_FF_FF;

/**
 Bytes of the IHDR payload: width, height, bit depth, colour type, compression, filter, interlace.
 */
const PNG_HEADER_BYTES = 13;

/**
 Offset of the bit-depth byte inside IHDR data.
 */
const IHDR_BIT_DEPTH_OFFSET = 8;

/**
 Offset of the colour-type byte inside IHDR data.
 */
const IHDR_COLOR_TYPE_OFFSET = 9;

/**
 Bit depth of every PNG this encoder writes.
 */
const PNG_BIT_DEPTH_8 = 8;

/**
 Colour type of an RGBA PNG.
 */
const PNG_COLOR_TYPE_RGBA = 6;

/**
 Signature bytes every PNG file starts with.
 */
const PNG_SIGNATURE = Buffer.from(
  '89504E470D0A1A0A',
  'hex',
);

/**
 Asynchronous zlib deflate for one PNG's compressed image data.
 */
const deflateAsync = promisify(deflate,);

/**
 Computes the cyclic redundancy check of one chunk's type and data.

 @param typeAndData - the chunk type's four bytes followed by its data

 @returns the 32-bit check value
 */
function crc32(typeAndData: Buffer,): number {
  /**
   Running check value over every byte.
   */
  const value = typeAndData.reduce(
    function updateCrc(
      current: number,
      byte: number,
    ): number {
      return (current >>> BITS_PER_BYTE) ^ (CRC32_TABLE[(current ^ byte) & BYTE_MASK] ?? 0);
    },
    CRC32_INITIAL,
  );
  return (value ^ CRC32_INITIAL) >>> 0;
}

/**
 Makes one PNG chunk with its length, type, data and check.

 @param type - four-character chunk type

 @param data - chunk payload

 @returns the framed chunk bytes
 */
function makeChunk({
  type,
  data,
}: {
  readonly type: string;
  readonly data: Buffer;
},): Buffer {
  /**
   Chunk type bytes followed by payload bytes.
   */
  const body = Buffer.concat([
    Buffer.from(
      type,
      'latin1',
    ),
    data,
  ],);
  /**
   Framed chunk with length and check.
   */
  const out = Buffer.alloc(body.length + CHUNK_FRAME_BYTES,);
  out.writeUInt32BE(
    data.length,
    0,
  );
  body.copy(
    out,
    UINT32_BYTES,
  );
  out.writeUInt32BE(
    crc32(body,),
    body.length + UINT32_BYTES,
  );
  return out;
}

/**
 Writes a PNG file of RGBA pixels.

 @param picture - the picture to write

 @returns the PNG file's bytes

 @example
 ```ts
 await encodePng(diffPicture);
 ```
 */
export async function encodePng(picture: Picture,): Promise<Buffer> {
  /**
   IHDR data: size, bit depth 8, colour type 6 (RGBA), no interlacing.
   */
  const header = Buffer.alloc(PNG_HEADER_BYTES,);
  header.writeUInt32BE(
    picture.width,
    0,
  );
  header.writeUInt32BE(
    picture.height,
    UINT32_BYTES,
  );
  header[IHDR_BIT_DEPTH_OFFSET] = PNG_BIT_DEPTH_8;
  header[IHDR_COLOR_TYPE_OFFSET] = PNG_COLOR_TYPE_RGBA;
  /**
   Bytes in one unfiltered scanline.
   */
  const rowLength = picture.width * RGBA_CHANNELS;
  /**
   Unfiltered scanlines, each led by filter 0.
   */
  const raw = Buffer.alloc((rowLength + 1) * picture.height,);
  for (let row = 0; row < picture.height; row += 1) {
    raw[row * (rowLength + 1)] = 0;
    picture.rgba
      .copy(
      raw,
      (row * (rowLength + 1)) + 1,
      row * rowLength,
      (row + 1) * rowLength,
      );
  }
  return Buffer.concat([
    PNG_SIGNATURE,
    makeChunk({
      type: 'IHDR',
      data: header,
    },),
    makeChunk({
      type: 'IDAT',
      data: await deflateAsync(raw,) as Buffer,
    },),
    makeChunk({
      type: 'IEND',
      data: Buffer.alloc(0,),
    },),
  ],);
}
