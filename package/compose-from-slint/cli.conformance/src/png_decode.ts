/**
 Decodes the 8-bit RGB and RGBA PNG files Slint and Robolectric write with Node's own zlib, so the bench
 needs no image program besides Node.
 */

import {
  promisify,
} from 'node:util';
import {
  inflate,
} from 'node:zlib';

import type {
  Picture,
} from './png_picture.ts';

/**
 Bytes of a PNG's eight-byte signature.
 */
const PNG_SIGNATURE_BYTES = 8;

/**
 Bytes of a 32-bit chunk length or CRC field.
 */
const UINT32_BYTES = 4;

/**
 Offset of the chunk type after the chunk length.
 */
const CHUNK_TYPE_OFFSET = 4;

/**
 Offset of the chunk data after the chunk length and type.
 */
const CHUNK_DATA_OFFSET = 8;

/**
 Bytes of a chunk's length, type and CRC fields together.
 */
const CHUNK_OVERHEAD_BYTES = 12;

/**
 Number of channels in RGB.
 */
const RGB_CHANNELS = 3;

/**
 Number of channels in RGBA.
 */
const RGBA_CHANNELS = 4;

/**
 Index of the alpha channel inside one RGBA pixel.
 */
const ALPHA_CHANNEL_OFFSET = 3;

/**
 Bit depth of every PNG this decoder reads.
 */
const PNG_BIT_DEPTH_8 = 8;

/**
 Colour type of an RGB PNG.
 */
const PNG_COLOR_TYPE_RGB = 2;

/**
 Colour type of an RGBA PNG.
 */
const PNG_COLOR_TYPE_RGBA = 6;

/**
 Offset of the bit-depth byte inside IHDR data.
 */
const IHDR_BIT_DEPTH_OFFSET = 8;

/**
 Offset of the colour-type byte inside IHDR data.
 */
const IHDR_COLOR_TYPE_OFFSET = 9;

/**
 Bits in one byte.
 */
const BITS_PER_BYTE = 8;

/**
 One byte's mask.
 */
const BYTE_MASK = 0xFF;

/**
 Entry count of the CRC32 lookup table.
 */
const CRC32_TABLE_SIZE = 256;

/**
 Initial and final running value of CRC32.
 */
const CRC32_INITIAL = 0xFF_FF_FF_FF;

/**
 Filter type of the PNG average filter.
 */
const FILTER_AVERAGE = 3;

/**
 Filter type of the PNG Paeth filter.
 */
const FILTER_PAETH = 4;

/**
 Maximum value of one colour channel.
 */
const CHANNEL_MAX = 255;

/**
 Zig-zag order for the 16-bit cyclic redundancy check table.
 */
const CRC32_POLYNOMIAL = 0xED_B8_83_20;

/**
 Table for the cyclic redundancy check PNG chunks carry.
 */
export const CRC32_TABLE: Uint32Array = (function makeTable(): Uint32Array {
  /**
   The table being filled.
   */
  const table = new Uint32Array(CRC32_TABLE_SIZE,);
  for (let index = 0; index < CRC32_TABLE_SIZE; index += 1) {
    /**
     Current table value while its eight bits fold in.
     */
    let value = index;
    for (let bit = 0; bit < BITS_PER_BYTE; bit += 1) {
      value = (value & 1) === 1 ? (value >>> 1) ^ CRC32_POLYNOMIAL : value >>> 1;
    }
    table[index] = value >>> 0;
  }
  return table;
})();

/**
 Asynchronous zlib inflate for one PNG's compressed image data.
 */
const inflateAsync = promisify(inflate,);

/**
 Computes the cyclic redundancy check of one chunk's type and data.

 @param typeAndData - the chunk type's four bytes followed by its data

 @returns the 32-bit check value

 @example
 ```ts
 crc32(Buffer.from('IEND', 'latin1')); // 0xAE426082
 ```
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
 Decodes one PNG file written by Slint or Robolectric: 8-bit RGB or RGBA with all five scanline filters.

 @param bytes - the whole PNG file

 @returns width, height and RGBA pixels

 @throws Error when the file is not a PNG this decoder reads

 @example
 ```ts
 (await decodePng(await readFile('slint.png'))).width;
 ```
 */
export async function decodePng(bytes: Buffer,): Promise<Picture> {
  if (bytes.subarray(
    0,
    PNG_SIGNATURE_BYTES,
  )
    .toString('latin1',)
    !== '\u0089PNG\r\n\u001A\n') {
    throw new Error('not a PNG: its signature does not match',);
  }
  /**
   Header values read from IHDR and the byte offset walking the chunks.
   */
  const state = {
    width: 0,
    height: 0,
    colorType: 0,
    bitDepth: 0,
    offset: PNG_SIGNATURE_BYTES,
  };
  /**
   Compressed image data of every IDAT chunk, joined.
   */
  const idatParts: Buffer[] = [];
  while ((state.offset + CHUNK_OVERHEAD_BYTES) <= bytes.length) {
    /**
     Chunk data length.
     */
    const length = bytes.readUInt32BE(state.offset,);
    /**
     Four-character chunk type.
     */
    const type = bytes.subarray(
      state.offset + CHUNK_TYPE_OFFSET,
      state.offset + CHUNK_DATA_OFFSET,
    )
      .toString('latin1',);
    /**
     Chunk payload bytes.
     */
    const data = bytes.subarray(
      state.offset + CHUNK_DATA_OFFSET,
      state.offset + CHUNK_DATA_OFFSET
        + length,
    );
    if (type === 'IHDR') {
      state.width = data.readUInt32BE(0,);
      state.height = data.readUInt32BE(UINT32_BYTES,);
      state.bitDepth = data[IHDR_BIT_DEPTH_OFFSET] ?? 0;
      state.colorType = data[IHDR_COLOR_TYPE_OFFSET] ?? 0;
    } else if (type === 'IDAT') {
      idatParts.push(data,);
    }
    state.offset += CHUNK_OVERHEAD_BYTES + length;
  }
  if ((state.bitDepth !== PNG_BIT_DEPTH_8)
    || ((state.colorType !== PNG_COLOR_TYPE_RGB) && (state.colorType !== PNG_COLOR_TYPE_RGBA))) {
    throw new Error(`unsupported PNG: bit depth ${String(state.bitDepth)} colour type ${String(state.colorType)}`,);
  }
  /**
   Channels per pixel in the file: 3 for RGB, 4 for RGBA.
   */
  const channels = state.colorType === PNG_COLOR_TYPE_RGBA ? RGBA_CHANNELS : RGB_CHANNELS;
  /**
   Decompressed scanlines, each prefixed by its filter byte.
   */
  const raw = await inflateAsync(Buffer.concat(idatParts,),) as Buffer;
  /**
   Bytes in one unfiltered scanline.
   */
  const stride = state.width * channels;
  /**
   Unfiltered pixel bytes in the file's channel count.
   */
  const pixels = Buffer.alloc(stride * state.height,);
  for (let row = 0; row < state.height; row += 1) {
    /**
     Filter type of this scanline.
     */
    const filter = raw[row * (stride + 1)] ?? 0;
    /**
     Offset of this scanline's first pixel in `pixels`.
     */
    const rowStart = row * stride;
    for (let column = 0; column < stride; column += 1) {
      /**
       Filtered byte at this column.
       */
      const value = raw[(row * (stride + 1)) + 1
        + column] ?? 0;
      /**
       Reconstructed pixel to the left.
       */
      const left = column >= channels ? (pixels[(rowStart + column) - channels] ?? 0) : 0;
      /**
       Reconstructed pixel above.
       */
      const up = row > 0 ? (pixels[(rowStart - stride) + column] ?? 0) : 0;
      /**
       Reconstructed pixel above and to the left.
       */
      const upLeft = (row > 0) && (column >= channels) ? (pixels[((rowStart - stride) + column) - channels] ?? 0) : 0;
      /**
       Predicted value for this byte.
       */
      let predictor = 0;
      if (filter === 1) {
        predictor = left;
      } else if (filter === 2) {
        predictor = up;
      } else if (filter === FILTER_AVERAGE) {
        predictor = (left + up) >> 1;
      } else if (filter === FILTER_PAETH) {
        /**
         Paeth estimate before picking the nearest neighbour.
         */
        const estimate = (left + up) - upLeft;
        /**
         Distances from the estimate to left, up and up-left.
         */
        const distances = [
          Math.abs(estimate - left,),
          Math.abs(estimate - up,),
          Math.abs(estimate - upLeft,),
        ];
        /**
         Smallest neighbour distance.
         */
        const least = Math.min(...distances,);
        predictor = [
          left,
          up,
          upLeft,
        ][distances.indexOf(least,)] ?? 0;
      }
      pixels[rowStart + column] = (value + predictor) & CHANNEL_MAX;
    }
  }
  /**
   Decoded RGBA bytes for every pixel.
   */
  const rgba = Buffer.alloc(state.width * state.height
    * RGBA_CHANNELS,);
  for (let pixel = 0; pixel < (state.width
    * state.height); pixel += 1) {
    /**
     Offset of this pixel in the file's channel count.
     */
    const source = pixel * channels;
    /**
     Offset of this pixel in RGBA output.
     */
    const target = pixel * RGBA_CHANNELS;
    rgba[target] = pixels[source] ?? 0;
    rgba[target + 1] = pixels[source + 1] ?? 0;
    rgba[target + 2] = pixels[source + 2] ?? 0;
    rgba[target + ALPHA_CHANNEL_OFFSET] = channels === RGBA_CHANNELS
      ? (pixels[source + ALPHA_CHANNEL_OFFSET] ?? CHANNEL_MAX)
      : CHANNEL_MAX;
  }
  return {
    width: state.width,
    height: state.height,
    rgba,
  };
}
