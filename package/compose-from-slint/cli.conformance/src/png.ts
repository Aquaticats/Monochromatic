/**
 Reading, writing and comparing the two sides' PNG pictures through the codec and comparator modules, so the
 bench needs no image program besides Node.
 */

export {
  decodePng,
} from './png_decode.ts';
export {
  encodePng,
} from './png_encode.ts';
export {
  comparePictures,
  pictureIsOneColour,
  type PictureDifference,
} from './png_compare.ts';
export type {
  Picture,
} from './png_picture.ts';
