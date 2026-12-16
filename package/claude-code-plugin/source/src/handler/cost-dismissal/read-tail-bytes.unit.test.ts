import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  readTailWindow,
  type TailReadHandle,
} from './read-tail-bytes.ts';

/**
 Builds a handle over fixed content that returns at most a fixed chunk per read.

 @param options - delivered content and largest chunk one read returns

 @returns handle whose read behaves like a short-reading file

 @example
 ```ts
 const handle = shortReadingHandle({ content: Buffer.from('abc'), chunk: 1 });
 ```
 */
function shortReadingHandle(
  {
    content,
    chunk,
  }: {
    readonly content: Buffer;
    readonly chunk: number;
  },
): TailReadHandle {
  return {
    read: async function read(
      buffer,
      offset,
      length,
      position,
    ) {
      const remaining = Math.max(
        0,
        content.length - position,
      );
      const delivered = Math.min(
        remaining,
        length,
        chunk,
      );
      content.copy(
        buffer,
        offset,
        position,
        position + delivered,
      );
      return { bytesRead: delivered, };
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: readTailWindow.name,
      children: [
        it({
          name: 'fills the window across short reads and returns every delivered byte',
          fn: async () => {
            const content = Buffer.from('abcdefghij',);
            const handle = shortReadingHandle({
              content,
              chunk: 3,
            },);
            const read = await readTailWindow({
              handle,
              start: 0,
              length: content.length,
            },);
            expect(read.toString('utf8',),)
              .toBe('abcdefghij',);
          },
        },),
        it({
          name: 'returns no zero-filled bytes when the file ends before the requested window',
          fn: async () => {
            const content = Buffer.from('{"type":',);
            const handle = shortReadingHandle({
              content,
              chunk: 4,
            },);
            const read = await readTailWindow({
              handle,
              start: 0,
              length: content.length + 5,
            },);
            expect(read.length,)
              .toBe(content.length,);
            expect(read.toString('utf8',),)
              .toBe('{"type":',);
            expect(read.includes(0,),)
              .toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
