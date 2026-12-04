/**
 Reading a PNG's size and its chunk names, so a capture can prove the file it wrote is the size the README is told
 about and holds no metadata chunk.

 @example
 ```ts
 import { readPngFacts, } from './png.ts';

 (await readPngFacts('/work/desktop-library-two-pane-light.png',)).width;
 ```

 @packageDocumentation
 */

import { readFile, } from 'node:fs/promises';

/**
 Bytes of a chunk's length field.
 */
const LENGTH_BYTES = 4;

/**
 Bytes of a chunk's type field.
 */
const TYPE_BYTES = 4;

/**
 Bytes of a chunk's CRC field.
 */
const CRC_BYTES = 4;

/**
 Bytes of the PNG signature before the first chunk.
 */
const SIGNATURE_BYTES = 8;

/**
 Bytes of the width and height fields at the start of an `IHDR` chunk's data.
 */
const SIZE_BYTES = 8;

/**
 What a PNG file holds: its size and the type of every chunk, in order.
 */
export type PngFacts = {
  /**
   Chunk type of the first chunk, which must be `IHDR`.
   */
  readonly chunks: readonly string[];
  readonly height: number;
  readonly width: number;
};

/**
 Reads a PNG's size and chunk names from its bytes.

 @param bytes - the whole file

 @returns the width, the height and every chunk type in order

 @throws Error when the file is not a PNG or a chunk runs past the end

 @example
 ```ts
 const facts = parsePng(buffer,);
 facts.chunks; // ['IHDR', 'IDAT', 'IEND']
 ```
 */
export function parsePng(bytes: Buffer,): PngFacts {
  /**
   The PNG signature every file of this type starts with.
   */
  const signature = bytes.subarray(
    0,
    SIGNATURE_BYTES,
  )
    .toString('latin1',);
  if (signature !== '\u0089PNG\r\n\u001A\n')
    throw new Error('the file is not a PNG: its signature does not match',);

  /**
   Chunk types seen so far, in order, and how far the walk has read.

   The walk is a loop rather than a recursion, because a PNG's chunk count grows with its file size (a 3000 by 2400
   capture holds hundreds of `IDAT` chunks) and a stack per chunk is deeper than a bounded structural walk should be.
   The counter lives inside a named function so the module's own body holds only `const`s.
   */
  const chunks = (function chunkTypes(): readonly string[] {
    /**
     Types read so far.
     */
    const types: string[] = [];
    /**
     How far the walk has read.
     */
    let offset = SIGNATURE_BYTES;
    while (offset < bytes.length) {
      if ((offset + LENGTH_BYTES
        + TYPE_BYTES) > bytes.length)
        throw new Error(`a chunk header runs past the end at byte ${String(offset,)}`,);
      /**
       Length of this chunk's data.
       */
      const length = bytes.readUInt32BE(offset,);
      types.push(bytes.subarray(
        offset + LENGTH_BYTES,
        offset + LENGTH_BYTES
          + TYPE_BYTES,
      )
        .toString('latin1',),);
      offset += LENGTH_BYTES + TYPE_BYTES
        + length
        + CRC_BYTES;
    }
    return types;
  })();

  /**
   The `IHDR` chunk, which every PNG starts with.
   */
  const header = bytes.subarray(
    SIGNATURE_BYTES + LENGTH_BYTES
      + TYPE_BYTES,
    SIGNATURE_BYTES + LENGTH_BYTES
      + TYPE_BYTES
      + SIZE_BYTES,
  );
  return {
    chunks,
    height: header.readUInt32BE(LENGTH_BYTES,),
    width: header.readUInt32BE(0,),
  };
}

/**
 Reads a PNG file's size and chunk names.

 @param path - the file

 @returns what the file holds

 @example
 ```ts
 const facts = await readPngFacts('/work/capture.png',);
 ```
 */
export async function readPngFacts(path: string,): Promise<PngFacts> {
  return parsePng(await readFile(path,),);
}
