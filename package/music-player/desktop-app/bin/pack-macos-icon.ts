#!/usr/bin/env node
/**
 Packs PNG pictures into a macOS icon file (`.icns`).

 `png2icns` writes the pictures of 256 pixels and more as JPEG 2000, and macOS 27 shows an app with such a file as an
 empty square. An icon file is a list of blocks, each a four-letter type, its length and a picture, so PNG needs no
 tool: the types and their pixel sizes are Apple's.

 @example
 ```sh
 node bin/pack-macos-icon.ts dist/icons/music-player.icns dist/icons
 ```

 @packageDocumentation
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

/**
 The block types of an icon file that hold a PNG, with the pixels of their square picture. A size stands twice where
 macOS asks for it both plainly and as the double resolution of half the size.
 */
export const ICON_BLOCKS = [
  ['icp4', 16,],
  ['icp5', 32,],
  ['ic11', 32,],
  ['ic12', 64,],
  ['ic07', 128,],
  ['ic13', 256,],
  ['ic08', 256,],
  ['ic14', 512,],
  ['ic09', 512,],
  ['ic10', 1024,],
] as const;

/**
 Bytes of a block before its picture: the type and the length, four each.
 */
const BLOCK_HEAD_BYTES = 8;

/**
 Puts one block or the whole file together: the type, the length with this head, and the content.

 @param type - four letters that name the content

 @param content - bytes behind the head

 @returns the bytes of the block

 @example
 ```ts
 blockOf({ type: 'ic07', content: png, },);
 ```
 */
function blockOf(
  {
    type,
    content,
  }: {
    readonly type: string;
    readonly content: Buffer;
  },
): Buffer {
  /**
   The type and the length.
   */
  const head = Buffer.alloc(BLOCK_HEAD_BYTES,);
  head.write(
    type,
    0,
    'latin1',
  );
  head.writeUInt32BE(
    BLOCK_HEAD_BYTES + content.length,
    type.length,
  );
  return Buffer.concat([
    head,
    content,
  ],);
}

/**
 Packs the pictures of every size into the bytes of an icon file.

 @param pictures - PNG bytes by pixel size

 @returns the bytes of the icon file

 @throws Error when a size is missing

 @example
 ```ts
 packIcon(new Map([[16, png16,],],),);
 ```
 */
export function packIcon(pictures: ReadonlyMap<number, Buffer>,): Buffer {
  return blockOf({
    type: 'icns',
    content: Buffer.concat(ICON_BLOCKS.map(function toBlock([type, pixels,],): Buffer {
      /**
       The picture of this block's size.
       */
      const content = pictures.get(pixels,);
      if (content === undefined)
        throw new Error(`no picture of ${pixels} pixels for the icon block ${type}`,);
      return blockOf({
        type,
        content,
      },);
    },),),
  },);
}

if (import.meta.main) {
  /**
   The icon file to write and the folder with `icon-<pixels>.png`.
   */
  const [target, folder,] = process.argv.slice(2,);
  if (target === undefined || folder === undefined)
    throw new Error('usage: pack-macos-icon.ts <icon file> <folder with icon-<pixels>.png>',);
  /**
   Every size a block asks for, once.
   */
  const sizes = [...new Set(ICON_BLOCKS.map(function pixelsOf([, pixels,],): number {
    return pixels;
  },),),];
  await writeFile(
    target,
    packIcon(
      new Map(await Promise.all(sizes.map(async function readPicture(pixels,): Promise<[number, Buffer,]> {
        return [
          pixels,
          await readFile(join(
            folder,
            `icon-${pixels}.png`,
          ),),
        ];
      },),),),
    ),
  );
}
