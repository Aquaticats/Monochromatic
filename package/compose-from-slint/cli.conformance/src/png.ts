/**
 Reading, writing and comparing the two sides' PNG pictures with Node's own zlib, so the bench needs no image
 program besides Node. Decodes the 8-bit RGB and RGBA images Slint and Robolectric write, and writes the
 difference image beside a failure.
 */

import {
  deflateSync,
  inflateSync,
} from 'node:zlib';

/** A decoded picture: width, height and RGBA bytes in row order. */
export type Picture = {
  readonly width: number;
  readonly height: number;
  readonly rgba: Buffer;
};

/** Bytes of a PNG's eight-byte signature. */
const PNG_SIGNATURE_BYTES = 8;

/** Bytes of a chunk's length, type and CRC fields together. */
const CHUNK_OVERHEAD_BYTES = 12;

/** Number of channels in RGBA. */
const RGBA_CHANNELS = 4;

/** Maximum value of one colour channel. */
const CHANNEL_MAX = 255;

/** Paeth predictor constant, as the PNG specification names it. */
const PAETH_MID = 128;

/** Zig-zag order for the 16-bit cyclic redundancy check table. */
const CRC32_POLYNOMIAL = 0xEDB88320;

/** Table for the cyclic redundancy check PNG chunks carry. */
const CRC32_TABLE: Uint32Array = (function makeTable(): Uint32Array {
  /** The table being filled. */
  const table = new Uint32Array(256,);
  for (let index = 0; index < 256; index += 1) {
    let value = index;
    for (let bit = 0; bit < 8; bit += 1) {
      value = (value & 1) === 1 ? (value >>> 1) ^ CRC32_POLYNOMIAL : value >>> 1;
    }
    table[index] = value >>> 0;
  }
  return table;
})();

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
  let value = 0xFFFFFFFF;
  for (const byte of typeAndData) {
    value = (value >>> 8) ^ (CRC32_TABLE[(value ^ byte) & 0xFF] ?? 0);
  }
  return (value ^ 0xFFFFFFFF) >>> 0;
}

/**
 Decodes one PNG file written by Slint or Robolectric: 8-bit RGB or RGBA with all five scanline filters.

 @param bytes - the whole PNG file

 @returns width, height and RGBA pixels

 @throws Error when the file is not a PNG this decoder reads

 @example
 ```ts
 decodePng(await readFile('slint.png')).width;
 ```
 */
export function decodePng(bytes: Buffer,): Picture {
  if (bytes.subarray(0, PNG_SIGNATURE_BYTES,).toString('latin1',) !== '\u0089PNG\r\n\u001a\n') {
    throw new Error('not a PNG: its signature does not match',);
  }
  let width = 0;
  let height = 0;
  let colorType = 0;
  let bitDepth = 0;
  /** Compressed image data of every IDAT chunk, joined. */
  const idatParts: Buffer[] = [];
  let offset = PNG_SIGNATURE_BYTES;
  while (offset + CHUNK_OVERHEAD_BYTES <= bytes.length) {
    const length = bytes.readUInt32BE(offset,);
    const type = bytes.subarray(offset + 4, offset + 8,).toString('latin1',);
    const data = bytes.subarray(offset + 8, offset + 8 + length,);
    if (type === 'IHDR') {
      width = data.readUInt32BE(0,);
      height = data.readUInt32BE(4,);
      bitDepth = data[8] ?? 0;
      colorType = data[9] ?? 0;
    } else if (type === 'IDAT') {
      idatParts.push(data,);
    }
    offset += CHUNK_OVERHEAD_BYTES + length;
  }
  if (bitDepth !== 8 || (colorType !== 2 && colorType !== 6)) {
    throw new Error(`unsupported PNG: bit depth ${String(bitDepth)} colour type ${String(colorType)}`,);
  }
  const channels = colorType === 6 ? RGBA_CHANNELS : 3;
  const raw = inflateSync(Buffer.concat(idatParts,),);
  const stride = width * channels;
  const pixels = Buffer.alloc(stride * height,);
  for (let row = 0; row < height; row += 1) {
    const filter = raw[row * (stride + 1)] ?? 0;
    const rowStart = row * stride;
    for (let column = 0; column < stride; column += 1) {
      const value = raw[row * (stride + 1) + 1 + column] ?? 0;
      const left = column >= channels ? (pixels[rowStart + column - channels] ?? 0) : 0;
      const up = row > 0 ? (pixels[rowStart - stride + column] ?? 0) : 0;
      const upLeft = row > 0 && column >= channels ? (pixels[rowStart - stride + column - channels] ?? 0) : 0;
      let predictor = 0;
      if (filter === 1) {
        predictor = left;
      } else if (filter === 2) {
        predictor = up;
      } else if (filter === 3) {
        predictor = (left + up) >> 1;
      } else if (filter === 4) {
        const estimate = left + up - upLeft;
        const distances = [Math.abs(estimate - left,), Math.abs(estimate - up,), Math.abs(estimate - upLeft,),];
        const least = Math.min(...distances,);
        predictor = [left, up, upLeft,][distances.indexOf(least,)] ?? 0;
      }
      pixels[rowStart + column] = (value + predictor) & CHANNEL_MAX;
    }
  }
  const rgba = Buffer.alloc(width * height * RGBA_CHANNELS,);
  for (let pixel = 0; pixel < width * height; pixel += 1) {
    const source = pixel * channels;
    const target = pixel * RGBA_CHANNELS;
    rgba[target] = pixels[source] ?? 0;
    rgba[target + 1] = pixels[source + 1] ?? 0;
    rgba[target + 2] = pixels[source + 2] ?? 0;
    rgba[target + 3] = channels === RGBA_CHANNELS ? (pixels[source + 3] ?? CHANNEL_MAX) : CHANNEL_MAX;
  }
  return { width, height, rgba, };
}

/**
 Writes a PNG file of RGBA pixels.

 @param picture - the picture to write

 @returns the PNG file's bytes

 @example
 ```ts
 writePng(diffPicture);
 ```
 */
export function encodePng(picture: Picture,): Buffer {
  /** IHDR data: size, bit depth 8, colour type 6 (RGBA), no interlacing. */
  const header = Buffer.alloc(13,);
  header.writeUInt32BE(picture.width, 0,);
  header.writeUInt32BE(picture.height, 4,);
  header[8] = 8;
  header[9] = 6;
  /** Unfiltered scanlines, each led by filter 0. */
  const rowLength = picture.width * RGBA_CHANNELS;
  const raw = Buffer.alloc((rowLength + 1) * picture.height,);
  for (let row = 0; row < picture.height; row += 1) {
    raw[row * (rowLength + 1)] = 0;
    picture.rgba.copy(raw, row * (rowLength + 1) + 1, row * rowLength, (row + 1) * rowLength,);
  }
  /**
   * Makes one chunk with its length, type, data and check.
   */
  const chunk = function chunkOf(type: string, data: Buffer,): Buffer {
    const body = Buffer.concat([Buffer.from(type, 'latin1',), data,],);
    const out = Buffer.alloc(body.length + 8,);
    out.writeUInt32BE(data.length, 0,);
    body.copy(out, 4,);
    out.writeUInt32BE(crc32(body,), body.length + 4,);
    return out;
  };
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A,],),
    chunk('IHDR', header,),
    chunk('IDAT', deflateSync(raw,),),
    chunk('IEND', Buffer.alloc(0,),),
  ],);
}

/**
 What comparing two pictures found: how many pixels differ beyond the channel tolerance, and a picture the same
 size that colours changed pixels red and leaves equal pixels dimmed.
 */
export type PictureDifference = {
  /** Count of pixels whose largest channel difference exceeds the tolerance. */
  readonly differingPixels: number;
  /** Total pixel count of the picture. */
  readonly totalPixels: number;
  /** The difference picture, same width and height. */
  readonly picture: Picture;
};

/**
 Compares two pictures of one size and builds the difference picture.

 @param slint - the Slint picture

 @param compose - the Compose picture

 @param channelTolerance - largest channel difference still called equal

 @returns the differing pixel count and the difference picture

 @throws Error when the pictures have different sizes

 @example
 ```ts
 comparePictures(a, b, 24).differingPixels;
 ```
 */
export function comparePictures({
  slint,
  compose,
  channelTolerance,
}: {
  readonly slint: Picture;
  readonly compose: Picture;
  readonly channelTolerance: number;
},): PictureDifference {
  if (slint.width !== compose.width || slint.height !== compose.height) {
    throw new Error(
      `picture sizes differ: Slint is ${String(slint.width)}x${String(slint.height)}, Compose is ${String(compose.width)}x${String(compose.height)}`,
    );
  }
  const totalPixels = slint.width * slint.height;
  const diff = Buffer.alloc(totalPixels * RGBA_CHANNELS,);
  let differingPixels = 0;
  for (let pixel = 0; pixel < totalPixels; pixel += 1) {
    const at = pixel * RGBA_CHANNELS;
    const largest = Math.max(
      Math.abs((slint.rgba[at] ?? 0) - (compose.rgba[at] ?? 0),),
      Math.abs((slint.rgba[at + 1] ?? 0) - (compose.rgba[at + 1] ?? 0),),
      Math.abs((slint.rgba[at + 2] ?? 0) - (compose.rgba[at + 2] ?? 0),),
    );
    if (largest > channelTolerance) {
      differingPixels += 1;
      diff[at] = CHANNEL_MAX;
      diff[at + 1] = 0;
      diff[at + 2] = 0;
      diff[at + 3] = CHANNEL_MAX;
    } else {
      const grey = Math.round(((slint.rgba[at] ?? 0) + (slint.rgba[at + 1] ?? 0) + (slint.rgba[at + 2] ?? 0)) / 3,);
      diff[at] = grey;
      diff[at + 1] = grey;
      diff[at + 2] = grey;
      diff[at + 3] = PAETH_MID;
    }
  }
  return {
    differingPixels,
    totalPixels,
    picture: { width: slint.width, height: slint.height, rgba: diff, },
  };
}
