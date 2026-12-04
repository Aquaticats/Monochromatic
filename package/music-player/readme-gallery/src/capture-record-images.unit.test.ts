/**
 Tests for the images each capture's record holds: a run narrowed to one session keeps the record's own entries for the
 images it did not shoot, in the table's order, ahead of the images it shot, and the Android capture keeps its own the
 same way.

 Neither case starts a compositor or an emulator: each writes a record file and calls the function its capture command
 builds the record through. The PNG sizes and crops these cases write are stand-ins for what a run measured, since the
 merge carries a record's entry whole and computes nothing from it.

 @module
 */

import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { cropGeometry, } from './android/insets.ts';
import {
  expectedAndroidImages,
  type AndroidImage,
} from './android/sessions.ts';
import type {
  ListedAndroidImage,
  ListedImage,
} from './capture-list.ts';
import {
  androidRecordImages,
  desktopRecordImages,
} from './capture-record-images.ts';
import {
  expectedImages,
  type ExpectedImage,
} from './capture-sessions.ts';
import { SHORT_COMMIT_LENGTH, } from './records.ts';

/**
 The commit an earlier run recorded, at the length the records name it.

 Nothing of it carries over: only the record's images do.
 */
const EARLIER_COMMIT = '0'.repeat(SHORT_COMMIT_LENGTH,);

/**
 The host line an earlier run recorded, which the merge never reads.
 */
const EARLIER_HOST = 'an earlier run';

/**
 Writes a capture record holding the images a case gives it, as an earlier run left it in its file.

 @param images - the record's images

 @param path - the record file to write

 @example
 ```ts
 await writeRecord({ images: [keptEntry,], path: join(scratch.path, 'captures.json',), },);
 ```
 */
async function writeRecord<Image extends { readonly name: string }>(
  {
    images,
    path,
  }: {
    readonly images: readonly Image[];
    readonly path: string;
  },
): Promise<void> {
  await writeFile(
    path,
    JSON.stringify({
      commit: EARLIER_COMMIT,
      host: EARLIER_HOST,
      images,
    },),
  );
}

/**
 Takes a table's next images, which a case keeps some of from the record and shoots another.

 @param count - how many the case takes

 @param table - the platform's table of expected images

 @returns the images, in the order the table holds them

 @throws Error when the table is shorter than the case asked for

 @example
 ```ts
 const [keptBefore, shot, keptAfter,] = takeFromTable({ count: 3, table: expectedImages(), },);
 ```
 */
function takeFromTable<Image extends { readonly name: string }>(
  {
    count,
    table,
  }: {
    readonly count: number;
    readonly table: readonly Image[];
  },
): readonly Image[] {
  return Array.from(
    { length: count, },
    function at(index,): Image {
      return nonNullishOrThrow(table[index],);
    },
  );
}

/**
 One desktop image as a record holds it.

 @param image - the table's entry for it

 @param pngBytes - the size the run that measured it recorded

 @returns the record's entry

 @example
 ```ts
 listedDesktop({ image, pngBytes: 1_024, },);
 ```
 */
function listedDesktop(
  {
    image,
    pngBytes,
  }: {
    readonly image: ExpectedImage;
    readonly pngBytes: number;
  },
): ListedImage {
  return {
    ...image,
    pngBytes,
  };
}

/**
 One Android image as a record holds it.

 The width, the height and the crop are the display's own figures, since only the record's entry as a whole is under
 test.

 @param image - the table's entry for it

 @param pngBytes - the size the run that measured it recorded

 @returns the record's entry

 @example
 ```ts
 listedAndroid({ image, pngBytes: 1_024, },);
 ```
 */
function listedAndroid(
  {
    image,
    pngBytes,
  }: {
    readonly image: AndroidImage;
    readonly pngBytes: number;
  },
): ListedAndroidImage {
  return {
    ...image,
    crop: cropGeometry({
      bottom: image.displayHeightPx,
      left: 0,
      right: image.displayWidthPx,
      top: 0,
    },),
    displayWidthCss: image.displayWidthPx,
    pngBytes,
    pixelHeight: image.displayHeightPx,
    pixelWidth: image.displayWidthPx,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: desktopRecordImages.name,
      children: [
        it({
          name: 'keeps the record\'s other images, in the table\'s order, ahead of the one it shot',
          fn: async () => {
            await using scratch = await mkdtempDisposable(join(scratchRoot(), 'desktop-record-',),);
            /**
             The record file this case writes and the function under test reads.
             */
            const path = join(
              scratch.path,
              'captures.json',
            );
            const [
              keptBefore,
              shot,
              keptAfter,
            ] = takeFromTable({
              count: 3,
              table: expectedImages(),
            },);
            /**
             The entries an earlier run recorded, written in an order the table does not hold them.
             */
            const keptAfterEntry = listedDesktop({
              image: keptAfter,
              pngBytes: 3,
            },);
            const keptEntry = listedDesktop({
              image: keptBefore,
              pngBytes: 1,
            },);
            await writeRecord({
              images: [
                keptAfterEntry,
                keptEntry,
              ],
              path,
            },);
            /**
             The entry this run wrote for the one image it shot.
             */
            const shotEntry = listedDesktop({
              image: shot,
              pngBytes: 2,
            },);
            const images = await desktopRecordImages({
              images: [shotEntry,],
              path,
            },);
            expect(images,).toEqual([
              keptEntry,
              keptAfterEntry,
              shotEntry,
            ],);
          },
        },),
        it({
          name: 'replaces the record\'s own entry for an image it shot',
          fn: async () => {
            await using scratch = await mkdtempDisposable(join(scratchRoot(), 'desktop-record-',),);
            const path = join(
              scratch.path,
              'captures.json',
            );
            const [
              shot,
              kept,
            ] = takeFromTable({
              count: 2,
              table: expectedImages(),
            },);
            /**
             What an earlier run measured for the image this run shoots again.
             */
            const earlierEntry = listedDesktop({
              image: shot,
              pngBytes: 1,
            },);
            /**
             The record's entry for the image this run leaves alone.
             */
            const keptEntry = listedDesktop({
              image: kept,
              pngBytes: 2,
            },);
            await writeRecord({
              images: [
                earlierEntry,
                keptEntry,
              ],
              path,
            },);
            /**
             What this run measured for the image it shot.
             */
            const shotEntry = listedDesktop({
              image: shot,
              pngBytes: 3,
            },);
            const images = await desktopRecordImages({
              images: [shotEntry,],
              path,
            },);
            expect(images,).toEqual([
              keptEntry,
              shotEntry,
            ],);
          },
        },),
        it({
          name: 'writes every image it shot when no record is there',
          fn: async () => {
            await using scratch = await mkdtempDisposable(join(scratchRoot(), 'desktop-record-',),);
            const path = join(
              scratch.path,
              'captures.json',
            );
            const [
              first,
              second,
              third,
            ] = takeFromTable({
              count: 3,
              table: expectedImages(),
            },);
            /**
             Every image of a full run, in the order the run shot them.
             */
            const shot = [
              listedDesktop({
                image: third,
                pngBytes: 3,
              },),
              listedDesktop({
                image: first,
                pngBytes: 1,
              },),
              listedDesktop({
                image: second,
                pngBytes: 2,
              },),
            ];
            const images = await desktopRecordImages({
              images: shot,
              path,
            },);
            expect(images,).toEqual(shot,);
          },
        },),
      ],
    },),
    describe({
      name: androidRecordImages.name,
      children: [
        it({
          name: 'keeps the record\'s other images, in the table\'s order, ahead of the one it shot',
          fn: async () => {
            await using scratch = await mkdtempDisposable(join(scratchRoot(), 'android-record-',),);
            /**
             The record file this case writes and the function under test reads.
             */
            const path = join(
              scratch.path,
              'android-captures.json',
            );
            const [
              keptBefore,
              shot,
              keptAfter,
            ] = takeFromTable({
              count: 3,
              table: expectedAndroidImages(),
            },);
            /**
             The entries an earlier run recorded, written in an order the table does not hold them.
             */
            const keptAfterEntry = listedAndroid({
              image: keptAfter,
              pngBytes: 3,
            },);
            const keptEntry = listedAndroid({
              image: keptBefore,
              pngBytes: 1,
            },);
            await writeRecord({
              images: [
                keptAfterEntry,
                keptEntry,
              ],
              path,
            },);
            /**
             The entry this run wrote for the one image it shot.
             */
            const shotEntry = listedAndroid({
              image: shot,
              pngBytes: 2,
            },);
            const images = await androidRecordImages({
              images: [shotEntry,],
              path,
            },);
            expect(images,).toEqual([
              keptEntry,
              keptAfterEntry,
              shotEntry,
            ],);
          },
        },),
      ],
    },),
  ],
},);
