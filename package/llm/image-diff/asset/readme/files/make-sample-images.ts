/**
 Writes the three small invented PNG images the recordings use.

 @module
 */

import {
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  promisify,
} from 'node:util';
import {
  deflate,
} from 'node:zlib';

/**
 Width and height of every invented image.
 */
const SIZE = 8;

/**
 Rows of the red bar in `after.png`.
 */
const RED_BAR_ROWS = 2;

/**
 PNG bit depth of one 8-bit RGBA image.
 */
const BIT_DEPTH = 8;

/**
 PNG color type of an RGBA image.
 */
const RGBA_COLOR_TYPE = 6;

/**
 Byte width of one PNG chunk field or checksum.
 */
const UINT32_BYTES = 4;

/**
 PNG filter byte that starts each scanline, meaning no filter.
 */
const FILTER_NONE = 0;

/**
 Opaque alpha channel value.
 */
const OPAQUE_ALPHA = 255;

/**
 Red channel of the pale blue pixels.
 */
const PALE_BLUE_RED = 200;

/**
 Green channel of the pale blue pixels.
 */
const PALE_BLUE_GREEN = 220;

/**
 Blue channel of the pale blue pixels.
 */
const PALE_BLUE_BLUE = 240;

/**
 Red channel of the red bar pixels.
 */
const RED_BAR_RED = 200;

/**
 Green channel of the red bar pixels.
 */
const RED_BAR_GREEN = 60;

/**
 Blue channel of the red bar pixels.
 */
const RED_BAR_BLUE = 60;

/**
 Red channel of the pale green pixels.
 */
const PALE_GREEN_RED = 210;

/**
 Green channel of the pale green pixels.
 */
const PALE_GREEN_GREEN = 235;

/**
 Blue channel of the pale green pixels.
 */
const PALE_GREEN_BLUE = 210;

/**
 CRC-32 polynomial.
 */
const CRC_POLYNOMIAL = 0xED_B8_83_20;

/**
 CRC-32 initial value.
 */
const CRC_INITIAL = 0xFF_FF_FF_FF;

/**
 CRC-32 final XOR value.
 */
const CRC_FINAL_XOR = 0xFF_FF_FF_FF;

/**
 Bits processed in one CRC-32 byte step.
 */
const CRC_BITS_PER_BYTE = 8;

/**
 Mask of the CRC-32 low bit.
 */
const CRC_LOW_BIT = 1;

/**
 Shift of one CRC-32 bit step.
 */
const CRC_SHIFT = 1;

/**
 Length in bytes of the IHDR chunk payload.
 */
const IHDR_LENGTH = 13;

/**
 Four-character chunk type of the image header.
 */
const IHDR_TYPE = 'IHDR';

/**
 Four-character chunk type of the compressed pixel data.
 */
const IDAT_TYPE = 'IDAT';

/**
 Four-character chunk type of the image end marker.
 */
const IEND_TYPE = 'IEND';

/**
 Text encoding used for PNG chunk type names.
 */
const CHUNK_ENCODING = 'ascii';

/**
 Byte offset of the width field inside IHDR.
 */
const IHDR_WIDTH_OFFSET = 0;

/**
 Byte offset of the height field inside IHDR.
 */
const IHDR_HEIGHT_OFFSET = 4;

/**
 Byte offset of the bit depth field inside IHDR.
 */
const IHDR_BIT_DEPTH_OFFSET = 8;

/**
 Byte offset of the color type field inside IHDR.
 */
const IHDR_COLOR_TYPE_OFFSET = 9;

/**
 One RGBA pixel value.
 */
type RgbaPixel = readonly [
  number,
  number,
  number,
  number,
];

/**
 PNG file signature bytes as raw characters.
 */
const PNG_SIGNATURE_TEXT = '\u0089PNG\r\n\u001A\n';

/**
 Byte encoding used for the PNG signature bytes.
 */
const SIGNATURE_ENCODING = 'binary';

/**
 Pale blue fill of `before.png`.
 */
const PALE_BLUE: RgbaPixel = [
  PALE_BLUE_RED,
  PALE_BLUE_GREEN,
  PALE_BLUE_BLUE,
  OPAQUE_ALPHA,
];

/**
 Red bar color of `after.png`.
 */
const RED_BAR: RgbaPixel = [
  RED_BAR_RED,
  RED_BAR_GREEN,
  RED_BAR_BLUE,
  OPAQUE_ALPHA,
];

/**
 Pale green fill of `photo.png`.
 */
const PALE_GREEN: RgbaPixel = [
  PALE_GREEN_RED,
  PALE_GREEN_GREEN,
  PALE_GREEN_BLUE,
  OPAQUE_ALPHA,
];

/**
 Computes CRC-32 over one byte buffer.

 @param bytes - bytes to checksum

 @returns unsigned checksum
 */
function crc32(bytes: Buffer,): number {
  /**
   CRC value before the final XOR.
   */
  const checksum = Array
    .from(bytes,)
    .reduce(
    function crcByte(
      crc: number,
      byte: number,
    ): number {
        /**
         CRC value with the byte folded in before the bit steps.
         */
      const seeded = crc ^ byte;
      return Array
        .from({ length: CRC_BITS_PER_BYTE, },)
        .reduce(
        function crcBit(current: number,): number {
          return (current & CRC_LOW_BIT) === CRC_LOW_BIT
            ? (CRC_POLYNOMIAL ^ (current >>> CRC_SHIFT))
            : (current >>> CRC_SHIFT);
        },
        seeded,
        );
    },
    CRC_INITIAL,
    );
  return (checksum ^ CRC_FINAL_XOR) >>> 0;
}

/**
 Builds one PNG chunk with length, type, data and checksum.

 @param type - four-character chunk type

 @param data - chunk payload

 @returns complete chunk bytes
 */
function chunk({
  type,
  data,
}: {
  readonly type: string;
  readonly data: Buffer;
},): Buffer {
  /**
   ASCII bytes of the chunk type.
   */
  const typed = Buffer.from(
    type,
    CHUNK_ENCODING,
  );
  /**
   Big-endian payload length.
   */
  const length = Buffer.alloc(UINT32_BYTES,);
  length.writeUInt32BE(
    data.length,
    0,
  );
  /**
   Big-endian CRC-32 of type and payload.
   */
  const checksum = Buffer.alloc(UINT32_BYTES,);
  checksum.writeUInt32BE(
    crc32(Buffer.concat([
      typed,
      data,
    ],),),
    0,
  );
  return Buffer.concat([
    length,
    typed,
    data,
    checksum,
  ],);
}

/**
 Compresses PNG scanline bytes with the asynchronous zlib entry.
 */
const deflateBytes: (input: Buffer,) => Promise<Buffer> = promisify(deflate,);

/**
 Builds one 8 by 8 RGBA PNG image.

 @param pixelAt - RGBA color for one column and row

 @returns PNG file bytes
 */
async function png(
  pixelAt: (
    x: number,
    y: number,
  ) => RgbaPixel,
): Promise<Buffer> {
  /**
   IHDR payload holding size and pixel format.
   */
  const header = Buffer.alloc(
    IHDR_LENGTH,
    0,
  );
  header.writeUInt32BE(
    SIZE,
    IHDR_WIDTH_OFFSET,
  );
  header.writeUInt32BE(
    SIZE,
    IHDR_HEIGHT_OFFSET,
  );
  header[IHDR_BIT_DEPTH_OFFSET] = BIT_DEPTH;
  header[IHDR_COLOR_TYPE_OFFSET] = RGBA_COLOR_TYPE;
  /**
   One filtered scanline per image row.
   */
  const rows: Buffer[] = [];
  for (let y = 0; y < SIZE; y += 1) {
    /**
     Filter byte and RGBA pixels of one row.
     */
    const row: number[] = [FILTER_NONE,];
    for (let x = 0; x < SIZE; x += 1)
      row.push(...pixelAt(
        x,
        y,
      ),);
    rows.push(Buffer.from(row,),);
  }
  /**
   Compressed scanline bytes.
   */
  const compressed = await deflateBytes(Buffer.concat(rows,),);
  /**
   PNG signature bytes.
   */
  const signature = Buffer.from(
    PNG_SIGNATURE_TEXT,
    SIGNATURE_ENCODING,
  );
  return Buffer.concat([
    signature,
    chunk({
      type: IHDR_TYPE,
      data: header,
    },),
    chunk({
      type: IDAT_TYPE,
      data: compressed,
    },),
    chunk({
      type: IEND_TYPE,
      data: Buffer.alloc(0,),
    },),
  ],);
}

/**
 Directory receiving the generated images.
 */
const target = process.argv[2] ?? '.';

await writeFile(
  join(
    target,
    'before.png',
  ),
  await png(function paleBlue(): RgbaPixel {
    return PALE_BLUE;
  },),
);
await writeFile(
  join(
    target,
    'after.png',
  ),
  await png(function topRedBar(
    _,
    y,
  ): RgbaPixel {
    return y < RED_BAR_ROWS ? RED_BAR : PALE_BLUE;
  },),
);
await writeFile(
  join(
    target,
    'photo.png',
  ),
  await png(function paleGreen(): RgbaPixel {
    return PALE_GREEN;
  },),
);
