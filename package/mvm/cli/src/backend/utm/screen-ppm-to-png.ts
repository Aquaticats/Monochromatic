/**
 Reading the PPM picture QEMU's monitor writes for `screendump`, telling a
 blank screen from a drawn one, and encoding it as PNG so a caller gets a PNG
 file without a converter program on the Mac.

 @module
 */

import { promisify, } from 'node:util';
import { deflate, } from 'node:zlib';

//region Values

/**
 Magic word of a binary PPM file.
 */
const PPM_MAGIC = 'P6';

/**
 Number of header tokens a binary PPM carries before its pixels: magic, width,
 height and largest channel value.
 */
const PPM_HEADER_TOKENS = 4;

/**
 Largest channel value of an 8-bit PPM channel.
 */
const PPM_MAX_CHANNEL = 255;

/**
 Header token index of the largest channel value.
 */
const PPM_MAX_CHANNEL_TOKEN = 3;

/**
 Bytes of one RGB pixel.
 */
const RGB_CHANNELS = 3;

/**
 Byte value of a tab character.
 */
const BYTE_TAB = 0x09;

/**
 Byte value of a line feed.
 */
const BYTE_LINE_FEED = 0x0A;

/**
 Byte value of a carriage return.
 */
const BYTE_CARRIAGE_RETURN = 0x0D;

/**
 Byte value of a space.
 */
const BYTE_SPACE = 0x20;

/**
 Byte value of a PPM comment marker.
 */
const BYTE_COMMENT = 0x23;

/**
 Number of entries in the CRC-32 table, one per byte value.
 */
const CRC_TABLE_ENTRIES = 256;

/**
 Number of bits in one byte, which CRC folds one at a time.
 */
const CRC_BITS_PER_BYTE = 8;

/**
 CRC-32 polynomial, reflected.
 */
const CRC_POLYNOMIAL = 0xED_B8_83_20;

/**
 CRC-32 initial value before folding the bytes.
 */
const CRC_INITIAL = 0xFF_FF_FF_FF;

/**
 Low byte mask of a CRC value.
 */
const CRC_LOW_BYTE_MASK = 0xFF;

/**
 Bits shifted off the CRC between two bytes.
 */
const CRC_SHIFT_BITS = 8;

/**
 Bytes of one 32-bit PNG length or checksum word.
 */
const PNG_WORD_BYTES = 4;

/**
 Bytes of the PNG IHDR chunk body: width, height, bit depth, color type,
 compression, filter and interlace.
 */
const PNG_IHDR_BODY_BYTES = 13;

/**
 Offset of the width word in the IHDR body.
 */
const PNG_WIDTH_OFFSET = 0;

/**
 Offset of the height word in the IHDR body.
 */
const PNG_HEIGHT_OFFSET = 4;

/**
 Offset of the bit depth byte in the IHDR body.
 */
const PNG_BIT_DEPTH_OFFSET = 8;

/**
 Offset of the color type byte in the IHDR body.
 */
const PNG_COLOR_TYPE_OFFSET = 9;

/**
 PNG bit depth of one 8-bit channel.
 */
const PNG_BIT_DEPTH_8 = 8;

/**
 PNG color type of an RGB picture.
 */
const PNG_COLOR_TYPE_RGB = 2;

/**
 Filter type byte prefixing each PNG scanline when no filter applies.
 */
const PNG_FILTER_NONE = 0;

/**
 Bytes of the filter type byte before each scanline.
 */
const PNG_FILTER_BYTES = 1;

/**
 Signature at the start of every PNG file, in hexadecimal.
 */
const PNG_SIGNATURE_HEX = '89504e470d0a1a0a';

/**
 Signature at the start of every PNG file.
 */
const PNG_SIGNATURE = Buffer.from(
  PNG_SIGNATURE_HEX,
  'hex',
);

//endregion Values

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
 Whether the byte at one index is PPM header whitespace.

 @param data - PPM file bytes

 @param index - byte index

 @returns whether it separates header tokens
 */
function isHeaderWhitespace({
  data,
  index,
}: {
  readonly data: Buffer;
  readonly index: number;
},): boolean {
  /**
   Byte value at the index.
   */
  const byte = data[index];
  return (byte === BYTE_SPACE) || (byte === BYTE_LINE_FEED)
    || (byte === BYTE_CARRIAGE_RETURN)
    || (byte === BYTE_TAB);
}

/**
 Splits a PPM header token from the binary body.

 @param data - whole PPM file bytes

 @returns tokens and the offset where the binary pixels start
 */
function readTokens(data: Buffer,): {
  readonly offset: number;
  readonly tokens: readonly string[];
} {
  /**
   Scanner state: header tokens read so far and the current byte index.
   */
  const state: {
    index: number;
    readonly tokens: string[];
  } = {
    index: 0,
    tokens: [],
  };
  while (state.tokens
    .length
    < PPM_HEADER_TOKENS) {
    while ((state.index < data.length) && isHeaderWhitespace({
      data,
      index: state.index,
    },))
      state.index += 1;
    if (data[state.index] === BYTE_COMMENT) {
      while ((state.index < data.length) && (data[state.index] !== BYTE_LINE_FEED))
        state.index += 1;
      continue;
    }
    /**
     Start of the current token.
     */
    const start = state.index;
    while ((state.index < data.length) && (!isHeaderWhitespace({
      data,
      index: state.index,
    },)))
      state.index += 1;
    if (state.index === start)
      break;
    /**
     Text of the current token.
     */
    const token = data.subarray(
      start,
      state.index,
    )
      .toString('ascii',);
    state.tokens
      .push(token,);
  }
  // One whitespace byte separates the header from the binary pixels.
  state.index += 1;
  return {
    offset: state.index,
    tokens: state.tokens,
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
  const {
    offset,
    tokens,
  } = readTokens(data,);
  if ((tokens[0] !== PPM_MAGIC) || (tokens.length < PPM_HEADER_TOKENS))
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
  const maxval = Number(tokens[PPM_MAX_CHANNEL_TOKEN],);
  if ((!Number.isInteger(width,)) || (!Number.isInteger(height,))
    || (width <= 0)
    || (height <= 0)
    || (maxval !== PPM_MAX_CHANNEL)) {
    throw new Error(`the screen picture has an unusable PPM header (${tokens.join(' ',)})`,);
  }
  /**
   Bytes the pixels must hold.
   */
  const needed = width * height
    * RGB_CHANNELS;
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
 Folds one bit of a CRC value through the reflected polynomial.

 @param current - CRC value so far

 @returns CRC after this bit
 */
function foldCrcBit(current: number,): number {
  return ((current & 1) === 1)
    ? (CRC_POLYNOMIAL ^ (current >>> 1))
    : (current >>> 1);
}

/**
 CRC-32 table for PNG chunks, built once.
 */
const CRC_TABLE: Uint32Array = (function buildTable(): Uint32Array {
  /**
   Table of one entry per byte value.
   */
  const table = new Uint32Array(CRC_TABLE_ENTRIES,);
  for (let n = 0; n < CRC_TABLE_ENTRIES; n += 1) {
    /**
     CRC value of this byte value folded through its eight bits.
     */
    const folded = Array.from(
      { length: CRC_BITS_PER_BYTE, },
      function bitIndex(
        _element: unknown,
        bit: number,
      ) {
        return bit;
      },
    )
      .reduce<number>(
      function foldBit(current,) {
        return foldCrcBit(current,);
      },
      n,
      );
    table[n] = folded >>> 0;
  }
  return table;
})();

/**
 Folds one byte into a CRC value.

 @param byte - next byte

 @param crc - CRC value so far

 @returns CRC after this byte
 */
function foldCrcByte({
  byte,
  crc,
}: {
  readonly byte: number;
  readonly crc: number;
},): number {
  /**
   Table entry for this CRC and byte.
   */
  const entry = CRC_TABLE[(crc ^ byte) & CRC_LOW_BYTE_MASK];
  if (entry === undefined)
    throw new Error('CRC table index out of range',);
  return entry ^ (crc >>> CRC_SHIFT_BITS);
}

/**
 CRC-32 of some bytes.

 @param bytes - chunk type and data

 @returns unsigned checksum
 */
function crc32(bytes: Buffer,): number {
  /**
   Folded CRC before the final inversion.
   */
  const value = Array.from(bytes,)
    .reduce<number>(
    function foldByte(
      crc,
      byte,
    ) {
      return foldCrcByte({
        byte,
        crc,
      },);
    },
    CRC_INITIAL,
    );
  return (value ^ CRC_INITIAL) >>> 0;
}

/**
 Asynchronous deflate of one buffer.
 */
const deflateToBuffer = promisify(deflate,);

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
  const length = Buffer.alloc(PNG_WORD_BYTES,);
  length.writeUInt32BE(
    data.length,
    0,
  );
  /**
   Checksum as a big-endian 32-bit word.
   */
  const sum = Buffer.alloc(PNG_WORD_BYTES,);
  sum.writeUInt32BE(
    crc32(typed,),
    0,
  );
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
 await writeFile('screen.png', await encodePng(picture));
 ```
 */
export async function encodePng(picture: ScreenPicture,): Promise<Buffer> {
  /**
   Header chunk carrying width, height, 8-bit RGB and no interlace.
   */
  const header = Buffer.alloc(PNG_IHDR_BODY_BYTES,);
  header.writeUInt32BE(
    picture.width,
    PNG_WIDTH_OFFSET,
  );
  header.writeUInt32BE(
    picture.height,
    PNG_HEIGHT_OFFSET,
  );
  header[PNG_BIT_DEPTH_OFFSET] = PNG_BIT_DEPTH_8;
  header[PNG_COLOR_TYPE_OFFSET] = PNG_COLOR_TYPE_RGB;
  /**
   Bytes of one scanline before its filter byte.
   */
  const stride = picture.width * RGB_CHANNELS;
  /**
   Length of one scanline including its filter byte.
   */
  const scanlineBytes = stride + PNG_FILTER_BYTES;
  /**
   Every scanline of the picture.
   */
  const raw = Buffer.alloc(scanlineBytes * picture.height,);
  for (let row = 0; row < picture.height; row += 1) {
    raw[row * scanlineBytes] = PNG_FILTER_NONE;
    /**
     Byte offset of this row's pixels in the raw stream.
     */
    const targetOffset = (row * scanlineBytes) + PNG_FILTER_BYTES;
    /**
     Byte offset of this row's pixels in the picture.
     */
    const sourceOffset = row * stride;
    picture.pixels
      .copy(
      raw,
      targetOffset,
      sourceOffset,
      sourceOffset + stride,
      );
  }
  return Buffer.concat([
    PNG_SIGNATURE,
    chunk({
      data: header,
      type: 'IHDR',
    },),
    chunk({
      data: await deflateToBuffer(raw,),
      type: 'IDAT',
    },),
    chunk({
      data: Buffer.alloc(0,),
      type: 'IEND',
    },),
  ],);
}

//endregion Writing PNG
