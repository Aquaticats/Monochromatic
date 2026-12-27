/**
 Tests for `scratchRoot`, which gives module tests a directory for fixtures that
 is never the system temporary directory.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  existsSync,
  statSync,
} from 'node:fs';
import { tmpdir, } from 'node:os';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core';

import {
  scratchRoot,
  usingTempDirectory,
} from '../dist/final/node/scratch-root.mjs';

/**
 Program that says it has started and then adds files to the folder it is given until its time is over or the folder
 is gone, as a background worker of a command does after the command has ended.
 */
const LATE_WRITER = `
const { mkdirSync, writeFileSync } = require('node:fs');
const { join } = require('node:path');
const folder = join(process.argv[1], 'home', 'share');
mkdirSync(folder, { recursive: true });
writeFileSync(join(folder, 'first'), '');
process.stdout.write('started');
const end = Date.now() + Number(process.argv[2]);
let count = 0;
try {
  while (Date.now() < end) {
    count += 1;
    writeFileSync(join(folder, String(count)), '');
  }
}
catch (error) {
  if (error.code !== 'ENOENT') throw error;
}
`;

/**
 Milliseconds the late writer goes on writing: long enough that a removal tried once always meets it.
 */
const LATE_WRITER_MS = 400;

/**
 Restores `MONOCHROMATIC_TEST_SCRATCH` to its value before a test when the
 disposable leaves scope.
 */
function restoreScratchRootVariable(): Disposable {
  /**
   Environment value captured before the test changes it.
   */
  const previous = process.env.MONOCHROMATIC_TEST_SCRATCH;
  return {
    [Symbol.dispose](): void {
      if (previous === undefined) {
        delete process.env.MONOCHROMATIC_TEST_SCRATCH;
      } else {
        process.env.MONOCHROMATIC_TEST_SCRATCH = previous;
      }
    },
  };
}

await describe({
  name: scratchRoot.name,
  children: [
    it({
      name: 'RETURNS AN EXISTING DIRECTORY, so a caller can create a fixture inside it without making the '
        + 'parent first',
      fn: async function returnsAnExistingDirectory() {
        const root = scratchRoot();

        expect(existsSync(root,),).toBe(true,);
        expect(statSync(root,).isDirectory(),).toBe(true,);
      },
    },),

    it({
      name: 'IS NOT INSIDE THE SYSTEM TEMPORARY DIRECTORY, which is the whole point: a fixture there fills a '
        + 'shared tmpfs quota when a test leaks it',
      fn: async function staysOutOfTheSystemTemporaryDirectory() {
        const root = scratchRoot();
        /**
         Whether the scratch root is inside the system temporary directory.
         */
        const insideSystemTemporaryDirectory = root.startsWith(tmpdir(),);

        expect(insideSystemTemporaryDirectory,).toBe(false,);
      },
    },),

    it({
      name: 'LANDS IN THE USER CACHE DIRECTORY without an override, outside every checkout, so a fixture is '
        + 'never found by a tool that walks upward looking for a repository',
      fn: async function landsInTheUserCache() {
        using restore = restoreScratchRootVariable();
        delete process.env.MONOCHROMATIC_TEST_SCRATCH;

        expect(scratchRoot().endsWith('monochromatic-dev/test-scratch',),).toBe(true,);
      },
    },),

    it({
      name: 'FOLLOWS THE OVERRIDE VARIABLE when it names a directory, creating it if it is missing',
      fn: async function followsTheOverride() {
        using restore = restoreScratchRootVariable();
        const base = scratchRoot();
        const overridden = `${base}/override-check`;
        process.env.MONOCHROMATIC_TEST_SCRATCH = overridden;

        expect(scratchRoot(),).toBe(overridden,);
        expect(existsSync(overridden,),).toBe(true,);
      },
    },),
  ],
},);

await describe({
  name: usingTempDirectory.name,
  children: [
    it({
      name: 'IS REMOVED BESIDE A PROGRAM THAT STILL WRITES IN IT, as the background worker of a command a test ran does',
      fn: async function removesBesideALateWriter() {
        const directory = await usingTempDirectory({ prefix: 'late-writer-', },);
        const writer = spawn(
          process.execPath,
          [
            '-e',
            LATE_WRITER,
            directory.path,
            String(LATE_WRITER_MS,),
          ],
          { stdio: ['ignore', 'pipe', 'inherit',], },
        );
        const ended = once(
          writer,
          'exit',
        );
        await once(
          writer.stdout,
          'data',
        );

        await directory[Symbol.asyncDispose]();
        await ended;

        expect(existsSync(directory.path,),).toBe(false,);
      },
    },),
  ],
},);
