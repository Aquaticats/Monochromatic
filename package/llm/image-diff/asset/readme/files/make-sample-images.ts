/**
 Writes the three small invented PNG images the recordings use.

 @module
 */

import {
  writeFile,
} from 'node:fs/promises';
import {
  promisify,
} from 'node:util';
import {
  crc32,
  deflate,
} from 'node:zlib';

/**
 Image layout and numeric format fields.
 */
const IMAGE = {
  size: 8,
  barRows: 2,
  fieldBytes: 4,
  headerBytes: 13,
  bitDepth: 8,
  colorType: 6,
} as const;

/**
 RGB hex colors of the invented images.
 */
const PALETTE = {
  paleBlue: 'c8dcf0',
  redBar: 'c83c3c',
  paleGreen: 'd2ebd2',
} as const;

/**
 Compresses PNG scanlines with the asynchronous zlib entry.
 */
const compress: (input: Buffer,) => Promise<Buffer> = promisify(deflate,);

/**
 Builds one PNG chunk with its length and checksum.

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
   Chunk type bytes.
   */
  const typed = Buffer.from(
    type,
    'ascii',
  );
  /**
   Big-endian payload length.
   */
  const length = Buffer.alloc(IMAGE.fieldBytes,);
  length.writeUInt32BE(
    data.length,
    0,
  );
  /**
   Big-endian CRC-32 of type and payload.
   */
  const checksum = Buffer.alloc(IMAGE.fieldBytes,);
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
 Builds one 8 by 8 RGBA PNG image.

 @param color - RGB hex color of the image rows

 @param topColor - RGB hex color of the red bar rows, when present

 @returns PNG file bytes
 */
async function png({
  color,
  topColor,
}: {
  readonly color: string;
  readonly topColor?: string;
},): Promise<Buffer> {
  /**
   IHDR payload holding size and pixel format.
   */
  const header = Buffer.alloc(IMAGE.headerBytes,);
  header.writeUInt32BE(
    IMAGE.size,
    0,
  );
  header.writeUInt32BE(
    IMAGE.size,
    IMAGE.fieldBytes,
  );
  header[2 * IMAGE.fieldBytes] = IMAGE.bitDepth;
  header[(2 * IMAGE.fieldBytes) + 1] = IMAGE.colorType;
  /**
   Filter byte and RGBA pixels of every scanline.
   */
  const scanlines: number[] = [];
  for (let y = 0; y < IMAGE.size; y += 1) {
    scanlines.push(0,);
    for (let x = 0; x < IMAGE.size; x += 1) {
      scanlines.push(
        ...Buffer.from(
          (y < IMAGE.barRows) && (topColor !== undefined) ? topColor : color,
          'hex',
        ),
        255,
      );
    }
  }
  /**
   Compressed scanline payload.
   */
  const compressed = await compress(Buffer.from(scanlines,),);
  /**
   PNG file signature bytes.
   */
  const signature = Buffer.from(
    '\u0089PNG\r\n\u001A\n',
    'binary',
  );
  return Buffer.concat([
    signature,
    chunk({
      type: 'IHDR',
      data: header,
    },),
    chunk({
      type: 'IDAT',
      data: compressed,
    },),
    chunk({
      type: 'IEND',
      data: Buffer.alloc(0,),
    },),
  ],);
}

/**
 Directory receiving the generated images.
 */
const directory = process.argv[2] ?? '.';

await writeFile(
  `${directory}/before.png`,
  await png({ color: PALETTE.paleBlue, },),
);
await writeFile(
  `${directory}/after.png`,
  await png({
    color: PALETTE.paleBlue,
    topColor: PALETTE.redBar,
  },),
);
await writeFile(
  `${directory}/photo.png`,
  await png({ color: PALETTE.paleGreen, },),
);
