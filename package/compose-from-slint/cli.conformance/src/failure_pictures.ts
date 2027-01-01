/**
 Keeps both drawings and their difference picture beside a failure: copies both PNGs into the failure folder
 and writes a difference picture, or the Slint PNG when the sizes differ.
 */

import {
  cp,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  comparePictures,
  encodePng,
  type Picture,
} from './png.ts';

/**
 Largest per-channel difference still counted as the same colour in a difference picture.
 */
const PICTURE_CHANNEL_TOLERANCE = 24;

/**
 Writes both pictures and their difference beside one failure.

 @param output - bench output folder

 @param example - example name

 @param variant - variant name

 @param slintPicturePath - path of Slint's drawn PNG

 @param composePicturePath - path of Compose's drawn PNG

 @param slintPng - Slint's raw PNG bytes

 @param slintPicture - decoded Slint picture

 @param composePicture - decoded Compose picture

 @example
 ```ts
 await writeFailurePictures({ output, example, variant, slintPicturePath, composePicturePath, slintPng, slintPicture, composePicture });
 ```
 */
export async function writeFailurePictures({
  output,
  example,
  variant,
  slintPicturePath,
  composePicturePath,
  slintPng,
  slintPicture,
  composePicture,
}: {
  readonly output: string;
  readonly example: string;
  readonly variant: string;
  readonly slintPicturePath: string;
  readonly composePicturePath: string;
  readonly slintPng: Buffer;
  readonly slintPicture: Picture;
  readonly composePicture: Picture;
},): Promise<void> {
  /**
   Folder holding both pictures and their difference beside this failure.
   */
  const failureDir = join(
    output,
    'failures',
    example,
    variant,
  );
  await mkdir(
    failureDir,
    { recursive: true, },
  );
  await cp(
    slintPicturePath,
    join(
      failureDir,
      'slint.png',
    ),
  );
  await cp(
    composePicturePath,
    join(
      failureDir,
      'compose.png',
    ),
  );
  if ((slintPicture.width === composePicture.width) && (slintPicture.height === composePicture.height)) {
    /**
     Difference picture of the two drawings.
     */
    const difference = comparePictures({
      slint: slintPicture,
      compose: composePicture,
      channelTolerance: PICTURE_CHANNEL_TOLERANCE,
    },);
    await writeFile(
      join(
        failureDir,
        'diff.png',
      ),
      await encodePng(difference.picture,),
    );
  } else {
    await writeFile(
      join(
        failureDir,
        'diff.png',
      ),
      slintPng,
    );
  }
}
