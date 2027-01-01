/**
 The picture type shared by the PNG decoder, encoder and comparator: width, height and RGBA bytes.
 */

/**
 A decoded picture: width, height and RGBA bytes in row order.
 */
export type Picture = {
  /**
   Width in pixels.
   */
  readonly width: number;
  /**
   Height in pixels.
   */
  readonly height: number;
  /**
   RGBA bytes in row order.
   */
  readonly rgba: Buffer;
};
