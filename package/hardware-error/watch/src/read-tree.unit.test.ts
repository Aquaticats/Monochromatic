import {
  DENIED,
  found,
  isDenied,
  isMissingFile,
  NOT_FOUND,
} from './found.ts';
import { readNumber, } from './read-tree.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 One of the operating system's own refusals, shaped as `node:fs` throws them.
 
 @param code - the error code
 
 @returns the error, carrying that code

 @example
 ```ts
 refusal('EACCES',);
 ```
 */
function refusal(code: string,): Error {
  /**
   The error, with the code `node:fs` would set.
   */
  const error: Error & { code?: string } = new Error(code,);
  error.code = code;
  return error;
}

await describe({
  name: 'the tree reader\'s answers',
  children: [
    it({
      name: 'tells a refusal from an absence, because the start names which of the two a missing source was',
      fn: async function tells() {
        expect(
          isDenied(refusal('EACCES',),),
        ).toBe(true,);
        expect(
          isDenied(refusal('EPERM',),),
        ).toBe(true,);
        expect(
          isDenied(refusal('ENOENT',),),
        ).toBe(false,);
        expect(
          isMissingFile(refusal('ENOENT',),),
        ).toBe(true,);
        expect(DENIED,).toEqual({ found: false, denied: true, },);
        expect(NOT_FOUND,).toEqual({ found: false, },);
      },
    },),
    it({
      name: 'reads a sysfs number in the base the caller names',
      fn: async function bases() {
        expect(readNumber({ text: '300\n', base: 16, },),).toEqual(found(0x3_00,),);
        expect(readNumber({ text: '0\n', base: 10, },),).toEqual(found(0,),);
        // A bank mask is 64 bits set; the nearest double is two to the sixty-fourth, and that is what a
        // mask read as a number holds.
        expect(readNumber({ text: 'ffffffffffffffff\n', base: 16, },),).toEqual(found(2 ** 64,),);
      },
    },),
    it({
      name: 'answers absence for text that is not one number',
      fn: async function notANumber() {
        expect(readNumber({ text: '', base: 10, },),).toEqual(NOT_FOUND,);
        expect(readNumber({ text: 'No such device\n', base: 10, },),).toEqual(NOT_FOUND,);
        expect(readNumber({ text: '0 1\n', base: 10, },),).not.toEqual(found(0,),);
      },
    },),
  ],
},);
