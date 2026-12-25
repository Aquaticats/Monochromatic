/**
 A valid PNG built in memory, for tests that hand jsPDF an image to embed.

 The package's own PNG assets cannot serve: the repository keeps every `*.png` in Git LFS, so a checkout that fetched
 no LFS object holds a short text file under each asset's name, and jsPDF refuses it with `wrong PNG signature`.

 @module
 */

import { promisify, } from 'node:util';
import {
  crc32,
  deflate,
} from 'node:zlib';

//region The parts of a PNG, as its specification names them

/**
 Compresses bytes into a zlib stream, the form a PNG's image data takes.
 */
const deflateBytes = promisify(deflate,);

/**
 The bytes every PNG begins with: a byte with its high bit set, the letters `PNG`, then line endings and an end-of-file
 mark that show a transfer which rewrote text.
 */
const SIGNATURE = Buffer.from(
  '\u0089PNG\r\n\u001A\n',
  'latin1',
);

/**
 Bytes of each length, size and checksum field.
 */
const FIELD_BYTES = Uint32Array.BYTES_PER_ELEMENT;

/**
 Columns and rows of the image.
 */
const SIDE_PIXELS = 1;

/**
 Bits of each color sample.
 */
const BITS_PER_SAMPLE = 8;

/**
 The color type of pixels that hold red, green, blue and alpha samples.
 */
const TRUE_COLOR_WITH_ALPHA = 6;

/**
 The one opaque black pixel's samples: red, green, blue, alpha.
 */
const PIXEL = [
  0,
  0,
  0,
  255,
] as const;

/**
 The filter type before a row whose bytes are stored as they are.
 */
const UNFILTERED_ROW = 0;

//endregion The parts of a PNG, as its specification names them

/**
 One field of a PNG as four bytes, the highest first.

 @param value - number to store

 @returns its bytes

 @example
 ```ts
 const width = fieldOf(1,);
 ```
 */
function fieldOf(value: number,): Buffer {
  /**
   Bytes the number is written into.
   */
  const field = Buffer.alloc(FIELD_BYTES,);
  field.writeUInt32BE(value,);
  return field;
}

/**
 One chunk: the length of its data, its type, the data, and the checksum of type and data.

 @param type - four letters naming the chunk

 @param data - bytes the chunk carries

 @returns the chunk's bytes

 @example
 ```ts
 const end = chunkOf({ type: 'IEND', data: Buffer.alloc(0,), },);
 ```
 */
function chunkOf({
  type,
  data,
}: {
  readonly type: string;
  readonly data: Buffer;
},): Buffer {
  /**
   Type and data, which the checksum covers.
   */
  const checked = Buffer.concat([
    Buffer.from(
      type,
      'latin1',
    ),
    data,
  ],);
  return Buffer.concat([
    fieldOf(data.length,),
    checked,
    fieldOf(crc32(checked,),),
  ],);
}

/**
 A PNG of one opaque black pixel.
 */
export const ONE_PIXEL_PNG_BYTES: Uint8Array<ArrayBuffer> = new Uint8Array(Buffer.concat([
  SIGNATURE,
  chunkOf({
    type: 'IHDR',
    data: Buffer.concat([
      fieldOf(SIDE_PIXELS,),
      fieldOf(SIDE_PIXELS,),
      Buffer.from([
        BITS_PER_SAMPLE,
        TRUE_COLOR_WITH_ALPHA,
        // Compression, filter and interlace methods, each the specification's only or plain one.
        0,
        0,
        0,
      ],),
    ],),
  },),
  chunkOf({
    type: 'IDAT',
    data: await deflateBytes(Buffer.from([
      UNFILTERED_ROW,
      ...PIXEL,
    ],),),
  },),
  chunkOf({
    type: 'IEND',
    data: Buffer.alloc(0,),
  },),
],),);
