/**
 The images each capture command's record holds: the entries an earlier run measured that this run did not shoot, in the
 platform's table order, followed by the images this run shot.

 A run narrowed to one session writes only that session's images, and a reader of the record must still see every frame
 the last full run produced, so both captures build their record through this module rather than from the PNGs they shot
 alone.

 Both records have the same image list shape, so one function holds the merge, typed over the platform's image type. The
 two seams below it exist because each platform binds its own table and its own record reader, and because the desktop
 half is only reachable from a unit test through such a seam: the command around it starts a compositor.

 @example
 ```ts
 import { desktopRecordImages, } from './capture-record-images.ts';

 const images = await desktopRecordImages({ images: shot, path: 'target/gallery/captures.json', },);
 ```

 @packageDocumentation
 */

import { pathExists, } from '@monochromatic-dev/music-player-desktop-e2e/ts/files.ts';

import { expectedAndroidImages, } from './android/sessions.ts';
import { expectedImages, } from './capture-sessions.ts';
import type {
  AndroidCapturesRecord,
  CapturesRecord,
} from './records.ts';
import {
  readAndroidCapturesRecord,
  readCapturesRecord,
} from './records-readers.ts';

/**
 Reads the images a capture record already holds for the frames this run did not shoot.

 An entry the record holds for an image the table no longer names is dropped, and so is the record's own entry for an
 image this run shot again: the new shot describes the file the record names.

 @param expected - the platform's table of expected images, which decides the order of the kept entries

 @param images - the images this run shot

 @param path - the record's file, which may not exist yet

 @param read - the platform's own reader of that record

 @returns the record's images this run did not shoot, in the table's order

 @example
 ```ts
 await keptRecordImages({ expected: expectedImages(), images, path, read: readCapturesRecord, },);
 ```
 */
async function keptRecordImages<Image extends { readonly name: string }>(
  {
    expected,
    images,
    path,
    read,
  }: {
    readonly expected: readonly { readonly name: string }[];
    readonly images: readonly Image[];
    readonly path: string;
    readonly read: (path: string) => Promise<{ readonly images: readonly Image[] }>;
  },
): Promise<readonly Image[]> {
  if (!await pathExists(path,))
    return [];
  /**
   The record as it was before this run.
   */
  const before = await read(path,);
  /**
   The names this run wrote, which the file's copy of them no longer describes.
   */
  const shot = new Set(images.map(function nameOf(image,) {
    return image.name;
  },),);
  /**
   The file's own entries by name, which carry the sizes and crops their runs measured.
   */
  const sized = new Map(before.images
    .map(function byName(image,) {
      return [
        image.name,
        image,
      ] as const;
    },),);
  return expected.flatMap(function keptOf(entry,): readonly Image[] {
    /**
     The file's own entry for this image, absent when no run recorded it.
     */
    const recorded = sized.get(entry.name,);
    if (recorded === undefined)
      return [];
    if (shot.has(entry.name,))
      return [];
    return [recorded,];
  },);
}

/**
 Builds the desktop record's images: the entries an earlier run measured that this run did not shoot, in the table's
 order, followed by the images it shot.

 @param images - the desktop images this run shot

 @param path - the desktop record's file, which may not exist yet

 @returns the record's images

 @example
 ```ts
 const images = await desktopRecordImages({ images: shot, path: paths.capturesRecord, },);
 ```
 */
export async function desktopRecordImages(
  {
    images,
    path,
  }: {
    readonly images: CapturesRecord['images'];
    readonly path: string;
  },
): Promise<CapturesRecord['images']> {
  return [
    ...await keptRecordImages({
      expected: expectedImages(),
      images,
      path,
      read: readCapturesRecord,
    },),
    ...images,
  ];
}

/**
 Builds the Android record's images: the entries an earlier run measured that this run did not shoot, in the table's
 order, followed by the images it shot.

 @param images - the Android images this run shot

 @param path - the Android record's file, which may not exist yet

 @returns the record's images

 @example
 ```ts
 const images = await androidRecordImages({ images: shot, path: paths.androidCapturesRecord, },);
 ```
 */
export async function androidRecordImages(
  {
    images,
    path,
  }: {
    readonly images: AndroidCapturesRecord['images'];
    readonly path: string;
  },
): Promise<AndroidCapturesRecord['images']> {
  return [
    ...await keptRecordImages({
      expected: expectedAndroidImages(),
      images,
      path,
      read: readAndroidCapturesRecord,
    },),
    ...images,
  ];
}
