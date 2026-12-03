/**
 Tests for reading a PNG's own bytes: the size the capture promises and the chunk names a stripped file holds.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  parsePng,
} from './png.ts';

/**
 Bytes of a chunk's length and type fields.
 */
const HEADER_BYTES = 8;

/**
 A synthetic PNG chunk: length, type, data and a placeholder CRC. Written by hand as a boundary input, not as a copy of
 any program's output: the checks below only need the length and type fields to be read correctly.

 @param type - four-character chunk type

 @param data - chunk data

 @returns the chunk's bytes

 @example
 ```ts
 chunk('IEND', Buffer.alloc(0,),);
 ```
 */
function chunk(type: string, data: Buffer,): Buffer {
  /**
   The length field.
   */
  const length = Buffer.alloc(4,);
  length.writeUInt32BE(data.length,);
  return Buffer.concat([
    length,
    Buffer.from(
      type,
      'latin1',
    ),
    data,
    Buffer.alloc(4,),
  ],);
}

/**
 A synthetic PNG of one size and three chunks, shaped the way a stripped capture is.

 @param width - width in pixels

 @param height - height in pixels

 @returns the file's bytes

 @example
 ```ts
 const bytes = png(3036, 2400,);
 ```
 */
function png(width: number, height: number,): Buffer {
  /**
   The size fields of the `IHDR` chunk.
   */
  const header = Buffer.alloc(8,);
  header.writeUInt32BE(width, 0,);
  header.writeUInt32BE(height, 4,);
  return Buffer.concat([
    Buffer.from(
      '\u0089PNG\r\n\u001A\n',
      'latin1',
    ),
    chunk('IHDR', Buffer.concat([header, Buffer.alloc(5,),]),),
    chunk('IDAT', Buffer.alloc(16,),),
    chunk('IEND', Buffer.alloc(0,),),
  ],);
}

await describe({
  name: parsePng.name,
  children: [
    it({
      name: 'reads the width and height from the IHDR chunk',
      fn: async () => {
        const facts = parsePng(png(3_036, 2_400,),);
        expect(facts.width,).toBe(3_036,);
        expect(facts.height,).toBe(2_400,);
      },
    },),
    it({
      name: 'lists the chunk types in order, which the strip check reads',
      fn: async () => {
        expect(parsePng(png(1, 1,),).chunks,).toEqual(['IHDR', 'IDAT', 'IEND',],);
      },
    },),
    it({
      name: 'reports a metadata chunk when a file still holds one',
      fn: async () => {
        const withText = Buffer.concat([
          Buffer.from(
            '\u0089PNG\r\n\u001A\n',
            'latin1',
          ),
          chunk('IHDR', Buffer.alloc(13,),),
          chunk('tEXt', Buffer.from('date',),),
          chunk('IEND', Buffer.alloc(0,),),
        ],);
        expect(parsePng(withText,).chunks,).toContain('tEXt',);
      },
    },),
    it({
      name: 'refuses a file that is not a PNG',
      fn: async () => {
        let caught: unknown;
        try {
          parsePng(Buffer.from('not a png at all',),);
        }
        catch (error) {
          caught = error;
        }
        expect((caught as Error).message,).toContain('not a PNG',);
      },
    },),
    it({
      name: 'refuses a file whose chunk header runs past its end',
      fn: async () => {
        const truncated = Buffer.concat([
          Buffer.from(
            '\u0089PNG\r\n\u001A\n',
            'latin1',
          ),
          Buffer.alloc(HEADER_BYTES - 3,),
        ],);
        let caught: unknown;
        try {
          parsePng(truncated,);
        }
        catch (error) {
          caught = error;
        }
        expect((caught as Error).message,).toContain('past the end',);
      },
    },),
  ],
},);
