// Sampled pixel colors of an RGBA PNG, as the drawn-window checks ask for them.
// What: decodes each scanline's PNG filter, then counts distinct colors among every 61st pixel of every row, starting at
// the row's own offset within 61 columns.
// Why: a window not yet drawn is one flat color, so a frame counts as drawn when the sampled colors exceed eight.
// Reading the filtered scanline bytes without undoing the filter counts deltas instead of pixels, and a flat or nearly
// flat picture can pass as drawn when its per-row filters vary. Tested in png-sampled-colors.test.ts.
import { inflate } from 'node:zlib';
import { promisify } from 'node:util';

/**
 The asynchronous inflate function.
 */
const inflateAsync = promisify(inflate);

/**
 The columns sampled are every 61st pixel of a row, shifted by the row number.
 */
export const SAMPLE_COLUMN_SPACING = 61;

/**
 The number of distinct sampled colors a drawn window has; eight or fewer is an undrawn window.
 */
export const MINIMUM_DRAWN_SAMPLED_COLORS = 9;

/**
 The eight bytes every PNG starts with.
 */
const pngSignature = Buffer.from(
  '89504e470d0a1a0a',
  'hex'
);

/**
 The bytes of the chunk length and type before the data.
 */
const CHUNK_HEADER_BYTES = 8;

/**
 The offset of the chunk type within a chunk.
 */
const CHUNK_TYPE_OFFSET_BYTES = 4;

/**
 The bytes of the CRC after the chunk data.
 */
const CHUNK_CRC_BYTES = 4;

/**
 The byte offset of the image height within the IHDR data.
 */
const IHDR_HEIGHT_OFFSET_BYTES = 4;

/**
 The byte offset of the bit depth within the IHDR data.
 */
const IHDR_BIT_DEPTH_OFFSET_BYTES = 8;

/**
 The byte offset of the color type within the IHDR data.
 */
const IHDR_COLOR_TYPE_OFFSET_BYTES = 9;

/**
 The PNG scanline average filter type.
 */
const FILTER_AVERAGE = 3;

/**
 The PNG scanline Paeth filter type.
 */
const FILTER_PAETH = 4;

/**
 The right shift that halves the sum for the average filter.
 */
const AVERAGE_SHIFT = 1;

/**
 The bytes per pixel of the 8-bit RGBA images the compositor writes.
 */
const rgbaChannels = 4;

/**
 The PNG bit depth of the compositor's screenshots.
 */
const supportedBitDepth = 8;

/**
 The PNG color type of 8-bit RGBA (truecolor with alpha).
 */
const rgbaColorType = 6;

/**
 The highest valid PNG scanline filter type.
 */
const highestFilterType = 4;

/**
 The length of the IHDR data, which holds the image width and height.
 */
const ihdrLength = 13;

/**
 The minimum PNG layout that carries the signature and one chunk header.
 */
const minimumPngLength = pngSignature.length + CHUNK_HEADER_BYTES;

/**
 The Paeth predictor byte, chosen by the smallest distance from the estimate to the three neighboring bytes.

 @param left - reconstructed byte to the left of this pixel
 
 @param up - reconstructed byte above this pixel
 
 @param upLeft - reconstructed byte above and to the left
 
 @returns the byte the Paeth filter predicts
 */
function paethPredictor({
  left,
  up,
  upLeft
}: {
  readonly left: number;
  readonly up: number;
  readonly upLeft: number
}): number {
  /**
   The Paeth estimate from the left, up, and upper-left bytes.
   */
  const estimate = (left + up) - upLeft;
  /**
   The distance of the estimate from the left byte.
   */
  const leftDistance = Math.abs(estimate - left);
  /**
   The distance of the estimate from the up byte.
   */
  const upDistance = Math.abs(estimate - up);
  /**
   The distance of the estimate from the upper-left byte.
   */
  const upLeftDistance = Math.abs(estimate - upLeft);
  if ((leftDistance <= upDistance) && (leftDistance <= upLeftDistance)) return left;
  if (upDistance <= upLeftDistance) return up;
  return upLeft;
}

/**
 The number of distinct 32-bit RGBA colors among every 61st pixel of every row of an RGBA PNG.

 @param png - the encoded screenshot
 
 @returns the count of distinct sampled pixel colors after undoing each scanline's filter

 @throws when the bytes are not an 8-bit RGBA PNG or a scanline filter is unknown

 @internal
 */
export async function sampledColors(png: Buffer): Promise<number> {
  if ((png.length < minimumPngLength) || (!png.subarray(
    0,
    pngSignature.length
  )
    .equals(pngSignature))) {
    throw new Error('the screenshot is not a PNG');
  }
  /**
   The image chunks parsed from the PNG.
   */
  const parsedImage = (function readChunks(): {
    readonly width: number;
    readonly height: number;
    readonly bitDepth: number;
    readonly colorType: number;
    readonly compressed: readonly Buffer[];
  } {
  /**
   The image width in pixels.
   */
    let width = 0;
  /**
   The image height in rows.
   */
    let height = 0;
  /**
   The PNG header bit depth.
   */
    let bitDepth = 0;
  /**
   The PNG header color type.
   */
    let colorType = 0;
  /**
   The compressed image data chunks.
   */
    const compressed: Buffer[] = [];
    for (let offset = pngSignature.length; (offset + CHUNK_HEADER_BYTES) <= png.length;) {
    /**
     The length of the current chunk data.
     */
      const length = png.readUInt32BE(offset);
    /**
     The current chunk type.
     */
      const type = png.toString(
        'latin1',
        offset + CHUNK_TYPE_OFFSET_BYTES,
        offset + CHUNK_HEADER_BYTES
      );
    /**
     The start of the current chunk data.
     */
      const dataStart = offset + CHUNK_HEADER_BYTES;
    /**
     The end of the current chunk and its CRC.
     */
      const chunkEnd = dataStart + length
        + CHUNK_CRC_BYTES;
      if (chunkEnd > png.length) throw new Error('a PNG chunk extends past the end of the screenshot');
      if (type === 'IHDR') {
        if (length < ihdrLength) throw new Error('the PNG IHDR chunk is too short');
      /**
       The IHDR header bytes.
       */
        const header = png.subarray(
          dataStart,
          dataStart + length
        );
        width = header.readUInt32BE(0);
        height = header.readUInt32BE(IHDR_HEIGHT_OFFSET_BYTES);
        bitDepth = header[IHDR_BIT_DEPTH_OFFSET_BYTES] ?? 0;
        colorType = header[IHDR_COLOR_TYPE_OFFSET_BYTES] ?? 0;
      } else if (type === 'IDAT') {
        compressed.push(png.subarray(
          dataStart,
          dataStart + length
        ));
      }
      offset = chunkEnd;
    }
    return {
      width,
      height,
      bitDepth,
      colorType,
      compressed
    };
  })();
  /**
   The image header fields.
   */
  const {
    width,
    height,
    bitDepth,
    colorType,
    compressed
  } = parsedImage;
  if ((bitDepth !== supportedBitDepth) || (colorType !== rgbaColorType)) {
    throw new Error('the screenshot is not an 8-bit RGBA PNG');
  }
  if ((width === 0) || (height === 0)) throw new Error('the PNG holds no pixels');
  /**
   The decompressed scanline bytes.
   */
  const inflated = await inflateAsync(Buffer.concat(compressed));
  /**
   The byte length of one unfiltered pixel row.
   */
  const stride = width * rgbaChannels;
  /**
   The encoded length of one scanline with its filter byte.
   */
  const rowBytes = stride + 1;
  if (inflated.length < (height
    * rowBytes)) throw new Error('the PNG pixel data is shorter than its dimensions');
  /**
   The unfiltered RGBA pixel bytes.
   */
  const pixels = Buffer.alloc(stride * height);
  for (let row = 0; row < height; row++) {
    /**
     The current scanline's PNG filter type.
     */
    const filter = inflated[row * rowBytes] ?? 0;
    if (filter > highestFilterType) throw new Error(`unknown PNG scanline filter type ${  String(filter)}`);
    /**
     The start of the current unfiltered row.
     */
    const rowStart = row * stride;
    /**
     The start of the current encoded scanline.
     */
    const rawStart = (row * rowBytes) + 1;
    for (let index = 0; index < stride; index++) {
      /**
       The filtered byte at this pixel channel.
       */
      const value = inflated[rawStart + index] ?? 0;
      /**
       The reconstructed byte to the left.
       */
      const left = index >= rgbaChannels ? pixels[(rowStart + index) - rgbaChannels] ?? 0 : 0;
      /**
       The reconstructed byte above.
       */
      const up = row > 0 ? pixels[(rowStart - stride) + index] ?? 0 : 0;
      /**
       The reconstructed byte above and to the left.
       */
      const upLeft = (row > 0) && (index >= rgbaChannels) ? pixels[((rowStart - stride) + index) - rgbaChannels] ?? 0 : 0;
      /**
       The byte predicted by the scanline filter.
       */
      let predicted = 0;
      if (filter === 1) predicted = left;
      else if (filter === 2) predicted = up;
      else if (filter === FILTER_AVERAGE) predicted = (left + up) >> AVERAGE_SHIFT;
      else if (filter === FILTER_PAETH) predicted = paethPredictor({
        left,
        up,
        upLeft
      });
      pixels[rowStart + index] = (value + predicted) & 0xFF;
    }
  }
  /**
   The distinct sampled 32-bit RGBA colors.
   */
  const colors = new Set<number>();
  for (let row = 0; row < height; row++) {
    for (let column = row % SAMPLE_COLUMN_SPACING; column < width; column += SAMPLE_COLUMN_SPACING) {
      colors.add(pixels.readUInt32BE((row * stride) + (column * rgbaChannels)));
    }
  }
  return colors.size;
}
