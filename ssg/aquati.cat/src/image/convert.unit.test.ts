/**
 Tests that converting a raster image to AVIF preserves every frame of an
 animated source.

 The fixture is an animated GIF built through sharp itself from two solid
 frames, so the case uses no checked-in binary asset.

 @module
 */

import { mkdtempDisposable, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import sharp from 'sharp';

import { convertToAvif, } from '../../dist/final/node/index.mjs';

/**
 Width and height of each fixture frame, in pixels.
 */
const FRAME_SIZE = 4;

/**
 Number of frames the fixture image holds.
 */
const FRAME_COUNT = 2;

/**
 Delay of each fixture frame, in milliseconds.
 */
const FRAME_DELAY_MS = 100;

/**
 Writes the two-frame animated GIF fixture.

 @param filePath - path to write the GIF to
 */
async function writeAnimatedGif(filePath: string,): Promise<void> {
  /**
   First solid frame, red.
   */
  const first = await sharp({
    create: {
      width: FRAME_SIZE,
      height: FRAME_SIZE,
      channels: 4,
      background: {
        r: 255,
        g: 0,
        b: 0,
        alpha: 1,
      },
    },
  },)
    .png()
    .toBuffer();
  /**
   Second solid frame, blue.
   */
  const second = await sharp({
    create: {
      width: FRAME_SIZE,
      height: FRAME_SIZE,
      channels: 4,
      background: {
        r: 0,
        g: 0,
        b: 255,
        alpha: 1,
      },
    },
  },)
    .png()
    .toBuffer();
  /**
   Two-frame GIF joined by sharp from the two PNG frames.
   */
  const gif = await sharp([first, second,], { join: { animated: true, across: 1, }, },)
    .gif({
      delay: Array.from(
        { length: FRAME_COUNT, },
        function frameDelay(): number {
          return FRAME_DELAY_MS;
        },
      ),
      loop: 0,
    },)
    .toBuffer();
  await writeFile(filePath, gif,);
}

await describe({
  name: convertToAvif.name,
  children: [
    it({
      name: 'keeps both frames of an animated GIF in the AVIF output',
      fn: async function preservesAnimatedFrames(): Promise<void> {
        await using scratch = await mkdtempDisposable(join(scratchRoot(), 'convert-avif-',),);
        /**
         Source animated GIF path.
         */
        const inputPath = join(scratch.path, 'animated.gif',);
        /**
         Converted AVIF path.
         */
        const outputPath = join(scratch.path, 'animated.avif',);
        await writeAnimatedGif(inputPath,);
        /**
         Metadata of the source image, including its stacked frame height.
         */
        const inputMetadata = await sharp(inputPath, { animated: true, },).metadata();
        await convertToAvif({ inputPath, outputPath, },);
        /**
         Metadata of the converted AVIF.
         */
        const outputMetadata = await sharp(outputPath, { animated: true, },).metadata();

        expect(inputMetadata.pages,).toBe(FRAME_COUNT,);
        expect(outputMetadata.width,).toBe(inputMetadata.width,);
        expect(outputMetadata.height,).toBe(inputMetadata.height,);
      },
    },),
  ],
},);
