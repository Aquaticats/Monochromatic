/**
 Comparing two pictures of one size and building their difference picture, with changed pixels red and
 equal pixels dimmed.
 */

import type {
  Picture,
} from './png_picture.ts';

/**
 Number of channels in RGBA.
 */
const RGBA_CHANNELS = 4;

/**
 Maximum value of one colour channel.
 */
const CHANNEL_MAX = 255;

/**
 Paeth predictor constant, as the PNG specification names it.
 */
const PAETH_MID = 128;

/**
 Index of the alpha channel inside one RGBA pixel.
 */
const ALPHA_CHANNEL_OFFSET = 3;

/**
 Divisor that averages three colour channels into a grey value.
 */
const COLOUR_CHANNEL_COUNT = 3;

/**
 What comparing two pictures found: how many pixels differ beyond the channel tolerance, and a picture the same
 size that colours changed pixels red and leaves equal pixels dimmed.
 */
export type PictureDifference = {
  /**
   Count of pixels whose largest channel difference exceeds the tolerance.
   */
  readonly differingPixels: number;
  /**
   Total pixel count of the picture.
   */
  readonly totalPixels: number;
  /**
   The difference picture, same width and height.
   */
  readonly picture: Picture;
};


/**
 Tells whether a picture is one solid colour, which is an empty drawing.

 @param picture - decoded picture

 @returns whether every pixel has the same colour

 @example
 ```ts
 pictureIsOneColour(picture);
 ```
 */
export function pictureIsOneColour(picture: { readonly rgba: Buffer; }): boolean {
  /**
   Channels in one RGBA pixel.
   */
  const channels = 4;
  /**
   Bytes of the picture's pixel buffer.
   */
  const total = picture.rgba
    .length;
  if (total === 0) return true;
  /**
   First pixel's channel values, the colour every other pixel is compared with.
   */
  const first = picture.rgba
    .subarray(
    0,
    channels,
    );
  for (
    let offset = channels;
    offset < total;
    offset += channels
  ) {
    for (let channel = 0; channel < channels; channel += 1) {
      if (picture.rgba[offset + channel] !== first[channel]) return false;
    }
  }
  return true;
}

/**
 Compares two pictures of one size and builds the difference picture.

 @param slint - the Slint picture

 @param compose - the Compose picture

 @param channelTolerance - largest channel difference still called equal

 @returns the differing pixel count and the difference picture

 @throws Error when the pictures have different sizes

 @example
 ```ts
 comparePictures({ slint: a, compose: b, channelTolerance: 24 }).differingPixels;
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
  if ((slint.width !== compose.width) || (slint.height !== compose.height)) {
    throw new Error(
      `picture sizes differ: Slint is ${String(slint.width)}x${String(slint.height)}, Compose is ${String(compose.width)}x${String(compose.height)}`,
    );
  }
  /**
   Total pixel count of the picture.
   */
  const totalPixels = slint.width * slint.height;
  /**
   Difference picture bytes, filled while pixels are walked.
   */
  const diff = Buffer.alloc(totalPixels * RGBA_CHANNELS,);
  /**
   Count of pixels beyond the channel tolerance.
   */
  const counts = { differingPixels: 0, };
  for (let pixel = 0; pixel < totalPixels; pixel += 1) {
    /**
     Offset of this pixel's red channel.
     */
    const at = pixel * RGBA_CHANNELS;
    /**
     Largest channel difference between the two pictures at this pixel.
     */
    const largest = Math.max(
      Math.abs((slint.rgba[at] ?? 0) - (compose.rgba[at] ?? 0),),
      Math.abs((slint.rgba[at + 1] ?? 0) - (compose.rgba[at + 1] ?? 0),),
      Math.abs((slint.rgba[at + 2] ?? 0) - (compose.rgba[at + 2] ?? 0),),
    );
    if (largest > channelTolerance) {
      counts.differingPixels += 1;
      diff[at] = CHANNEL_MAX;
      diff[at + 1] = 0;
      diff[at + 2] = 0;
      diff[at + ALPHA_CHANNEL_OFFSET] = CHANNEL_MAX;
    } else {
      /**
       Dimmed grey of the equal pixel.
       */
      const grey = Math.round(((slint.rgba[at] ?? 0) + (slint.rgba[at + 1] ?? 0)
        + (slint.rgba[at + 2] ?? 0)) / COLOUR_CHANNEL_COUNT,);
      diff[at] = grey;
      diff[at + 1] = grey;
      diff[at + 2] = grey;
      diff[at + ALPHA_CHANNEL_OFFSET] = PAETH_MID;
    }
  }
  return {
    differingPixels: counts.differingPixels,
    totalPixels,
    picture: {
      width: slint.width,
      height: slint.height,
      rgba: diff,
    },
  };
}
