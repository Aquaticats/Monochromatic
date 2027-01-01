/**
 Tests for reading `ldd`'s output, captured from `ldd /usr/bin/true` on the development machine.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { libraryPaths, } from './ldd-output.ts';

/**
 What `ldd /usr/bin/true` printed.
 */
const PRINTED = [
  '\tlinux-vdso.so.1 (0x00007fce2b6de000)',
  '\tlibc.so.6 => /usr/lib/libc.so.6 (0x00007fce2b43d000)',
  '\t/lib64/ld-linux-x86-64.so.2 => /usr/lib64/ld-linux-x86-64.so.2 (0x00007fce2b6e0000)',
  '',
].join('\n',);

await describe({
  name: libraryPaths.name,
  children: [
    it({
      name: 'gives the paths, the loader included, and nothing for the kernel\'s own library',
      fn: async ({ expect, }) => {
        expect(libraryPaths(PRINTED,),).toEqual([
          '/usr/lib/libc.so.6',
          '/usr/lib64/ld-linux-x86-64.so.2',
        ],);
      },
    },),
  ],
},);
