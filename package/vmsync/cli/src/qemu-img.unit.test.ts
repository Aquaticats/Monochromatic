/**
 Equivalence tests for `firstWhitespaceIndex`.
 
 Captures the pre-refactor behavior of the sha256sum hash-token scanner
 (formerly the nested recursive `findFirstWhitespace` inside `checksum`)
 so the linear-pass rewrite stays behavior-identical: empty input, no
 whitespace at all, each whitespace kind (space, tab, newline, carriage
 return), leading and all-whitespace input, the real "<hash>  file"
 shape, and a long no-whitespace run the old recursion would overflow on.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import spawn from 'nano-spawn';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  createOverlay,
  firstWhitespaceIndex,
} from '../dist/final/node/index.mjs';

/** Iteration count for the long-run stack-safety case; far exceeds the V8 recursion depth the old walker would have overflowed at, yet computes instantly. */
const LONG_RUN = 100_000;

//region firstWhitespaceIndex: locates the first whitespace char, or string end

await describe({
  name: firstWhitespaceIndex.name,
  children: [
    it({
      name: 'returns 0 for empty input',
      fn: async () => {
        expect(firstWhitespaceIndex('',),).toBe(0,);
      },
    },),

    it({
      name: 'returns length when no whitespace is present',
      fn: async () => {
        const input = 'nowhitespacehere';
        expect(firstWhitespaceIndex(input,),).toBe(input.length,);
      },
    },),

    it({
      name: 'stops at an interior space',
      fn: async () => {
        expect(firstWhitespaceIndex('abc def',),).toBe(3,);
      },
    },),

    it({
      name: 'stops at a tab',
      fn: async () => {
        expect(firstWhitespaceIndex('ab\tcd',),).toBe(2,);
      },
    },),

    it({
      name: 'stops at a newline',
      fn: async () => {
        expect(firstWhitespaceIndex('ab\ncd',),).toBe(2,);
      },
    },),

    it({
      name: 'stops at a carriage return',
      fn: async () => {
        expect(firstWhitespaceIndex('ab\rcd',),).toBe(2,);
      },
    },),

    it({
      name: 'returns 0 for leading whitespace',
      fn: async () => {
        expect(firstWhitespaceIndex('  abc',),).toBe(0,);
      },
    },),

    it({
      name: 'returns 0 for all-whitespace input',
      fn: async () => {
        expect(firstWhitespaceIndex('   ',),).toBe(0,);
      },
    },),

    it({
      name: 'extracts the hash token from sha256sum output',
      fn: async () => {
        const hash = 'a'.repeat(64,);
        expect(firstWhitespaceIndex(`${hash}  /path/to/disk.qcow2`,),).toBe(hash.length,);
      },
    },),

    it({
      name: 'handles a long no-whitespace run without stack overflow',
      fn: async () => {
        expect(
          firstWhitespaceIndex('a'.repeat(LONG_RUN,),),
        ).toBe(LONG_RUN,);
      },
    },),
  ],
},);

//endregion firstWhitespaceIndex

//region createOverlay: refuses an existing overlay and creates a fresh one

await describe({
  name: createOverlay.name,
  children: [
    it({
      name: 'refuses an existing overlay and leaves its bytes untouched',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'vmsync-create-overlay-existing-',),);
        const basePath = join(fixture.path, 'base.qcow2',);
        const overlayPath = join(fixture.path, 'overlay.qcow2',);
        await spawn('qemu-img', ['create', '-f', 'qcow2', basePath, '1M',],);
        const marker = Buffer.from('unsynced guest writes',);
        await writeFile(overlayPath, marker,);

        let caught: unknown;
        try {
          await createOverlay({
            overlayPath,
            backingPath: basePath,
          },);
        }
        catch (error) {
          caught = error;
        }

        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('refusing to overwrite existing overlay',);
        const after = await readFile(overlayPath,);
        expect(after.equals(marker,),).toBe(true,);
      },
    },),

    it({
      name: 'creates a fresh overlay backed by the base image',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'vmsync-create-overlay-fresh-',),);
        const basePath = join(fixture.path, 'base.qcow2',);
        const overlayPath = join(fixture.path, 'overlay.qcow2',);
        await spawn('qemu-img', ['create', '-f', 'qcow2', basePath, '1M',],);

        await createOverlay({
          overlayPath,
          backingPath: basePath,
        },);

        const info = await spawn('qemu-img', ['info', '--output=json', overlayPath,],);
        const parsed = JSON.parse(info.stdout,) as { readonly 'backing-filename'?: string; };
        expect(parsed['backing-filename'],).toBe(basePath,);
      },
    },),
  ],
},);

//endregion createOverlay
