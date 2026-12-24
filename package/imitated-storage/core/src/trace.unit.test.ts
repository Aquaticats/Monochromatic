/**
 Tests for reading an `strace` log. The lines are copied from the shape `strace -f -tt -T -y -Y` 6.8 wrote in the
 guest, with the paths shortened.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  bytesReadTwice,
  storageCalls,
} from './trace.ts';

/**
 A trace with a call of the main thread, one another thread interrupted, and one outside the storage.
 */
const TRACE = [
  '10<app> 10:00:00.000000 openat(AT_FDCWD</>, "/mnt/d/a.wav", O_RDONLY) = 3</mnt/d/a.wav> <0.002000>',
  '11<worker> 10:00:00.100000 read(3</mnt/d/a.wav>, ""..., 100) = 100 <0.001000>',
  '12<audio> 10:00:00.200000 read(3</mnt/d/a.wav>, ""..., 60) = 60 <unfinished ...>',
  '10<app> 10:00:00.300000 openat(AT_FDCWD</>, "/etc/ld.so.cache", O_RDONLY) = 4</etc/ld.so.cache> <0.000100>',
  '12<audio> 10:00:00.700000 <... read resumed>) = 60 <0.500000>',
].join('\n',);

await describe({
  name: storageCalls.name,
  children: [
    it({
      name: 'keeps calls on the storage, names the main thread and joins interrupted calls',
      fn: async ({ expect, }) => {
        /**
         Calls found.
         */
        const calls = storageCalls({ trace: TRACE, roots: ['/mnt/d',], },);
        expect(calls.map(function who(call,): string {
          return `${call.thread} ${call.name} ${String(call.bytes,)}`;
        },),).toEqual(['main openat 0', 'worker read 100', 'audio read 60',],);
        expect(calls[2]?.tookMs,).toBe(500,);
      },
    },),
    it({
      name: 'counts the bytes two threads both read',
      fn: async ({ expect, }) => {
        expect(
          bytesReadTwice(storageCalls({ trace: TRACE, roots: ['/mnt/d',], },),),
        ).toBe(60,);
      },
    },),
  ],
},);
