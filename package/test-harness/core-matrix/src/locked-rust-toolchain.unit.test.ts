/**
 Tests for reading the locked Rust toolchain from a `chromapm.lock.json`, and from the `toolchain.lock.json` an install
 older than the rename left.
 Lock files are written into disposable directories, so no test reads the repository's own lock.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  LOCK_FILE_NAMES,
  LockedRustToolchainError,
  lockedRustToolchainFromText,
  readLockedRustToolchain,
} from '../dist/final/node/index.mjs';

/**
 Toolchain name the fixture locks carry under the current file name.
 */
const FIXTURE_TOOLCHAIN = 'nightly-2000-01-02';

/**
 Toolchain name the fixture lock carries under the file name an install older than the rename left, so a read of the two
 names can say which one answered.
 */
const FIXTURE_OLDER_TOOLCHAIN = 'nightly-1999-01-01';

/**
 Lock text with a Rust entry.
 */
const FIXTURE_LOCK = JSON.stringify({ tools: { rust: { version: FIXTURE_TOOLCHAIN, }, }, },);

/**
 Lock text with a Rust entry of the older file name.
 */
const FIXTURE_OLDER_LOCK = JSON.stringify({ tools: { rust: { version: FIXTURE_OLDER_TOOLCHAIN, }, }, },);

/**
 Creates a disposable directory that is removed when the `await using` binding ends.

 @returns the directory path and its disposer
 */
async function createScratchDirectory(): Promise<{ readonly path: string; [Symbol.asyncDispose]: () => Promise<void>; }> {
  /**
   Disposable directory under the repository's scratch root.
   */
  const path = await mkdtemp(join(scratchRoot(), 'locked-rust-toolchain-',),);
  return {
    path,
    [Symbol.asyncDispose]: async function cleanup() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: 'locked rust toolchain',
  children: [
    describe({
      name: lockedRustToolchainFromText.name,
      children: [
        it({
          name: 'returns the version of the rust tool',
          fn: async () => {
            expect(lockedRustToolchainFromText(FIXTURE_LOCK,),).toBe(FIXTURE_TOOLCHAIN,);
          },
        },),
        it({
          name: 'rejects text that is not JSON',
          fn: async () => {
            expect(() => lockedRustToolchainFromText('{',),).toThrow(LockedRustToolchainError,);
          },
        },),
        it({
          name: 'rejects a lock without a rust entry, with an empty version, and with a null document',
          fn: async () => {
            expect(() => lockedRustToolchainFromText('{"tools":{}}',),).toThrow(LockedRustToolchainError,);
            expect(() => lockedRustToolchainFromText('{"tools":{"rust":{"version":""}}}',),).toThrow(
              LockedRustToolchainError,
            );
            expect(() => lockedRustToolchainFromText('null',),).toThrow(LockedRustToolchainError,);
          },
        },),
      ],
    },),
    describe({
      name: readLockedRustToolchain.name,
      children: [
        it({
          name: 'finds the lock under the current file name in an ancestor directory',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await writeFile(join(directory.path, LOCK_FILE_NAMES[0],), FIXTURE_LOCK,);
            /**
             Directory two levels below the lock.
             */
            const nested = join(directory.path, 'one', 'two',);
            await mkdir(nested, { recursive: true, },);
            expect(await readLockedRustToolchain(nested,),).toBe(FIXTURE_TOOLCHAIN,);
          },
        },),
        it({
          name: 'finds the lock under the file name an install older than the rename left',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await writeFile(join(directory.path, LOCK_FILE_NAMES[1],), FIXTURE_OLDER_LOCK,);
            expect(await readLockedRustToolchain(directory.path,),).toBe(FIXTURE_OLDER_TOOLCHAIN,);
          },
        },),
        it({
          name: 'answers from the current file name when a directory holds both names',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await writeFile(join(directory.path, LOCK_FILE_NAMES[0],), FIXTURE_LOCK,);
            await writeFile(join(directory.path, LOCK_FILE_NAMES[1],), FIXTURE_OLDER_LOCK,);
            expect(await readLockedRustToolchain(directory.path,),).toBe(FIXTURE_TOOLCHAIN,);
          },
        },),
        it({
          name: 'reports a lock without a rust entry instead of looking further up',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await writeFile(join(directory.path, LOCK_FILE_NAMES[0],), '{"tools":{}}',);
            await expect(readLockedRustToolchain(directory.path,),)
              .rejects
              .toBeInstanceOf(LockedRustToolchainError,);
          },
        },),
        it({
          name: 'names the file it read when that lock is not JSON',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await writeFile(join(directory.path, LOCK_FILE_NAMES[1],), '{',);
            /**
             The refusal the older file answers with, which names that file rather than the current name.
             */
            const refusal = readLockedRustToolchain(directory.path,);
            await expect(refusal,).rejects.toBeInstanceOf(LockedRustToolchainError,);
            await expect(refusal,).rejects.toThrow(LOCK_FILE_NAMES[1],);
          },
        },),
        it({
          name: 'reports no lock above the directory, naming both file names',
          fn: async () => {
            /**
             A directory whose every ancestor holds no lock: the scratch root lives in the user cache directory, outside
             every checkout (`@monochromatic-dev/test-harness-core/ts/scratch-root.ts`), so only a host that keeps a lock
             file above that cache directory fails this case.
             */
            await using directory = await createScratchDirectory();
            /**
             The refusal a directory holding neither name answers with.
             */
            const refusal = readLockedRustToolchain(directory.path,);
            await expect(refusal,).rejects.toBeInstanceOf(LockedRustToolchainError,);
            await expect(refusal,).rejects.toThrow(LOCK_FILE_NAMES[0],);
            await expect(refusal,).rejects.toThrow(LOCK_FILE_NAMES[1],);
          },
        },),
      ],
    },),
  ],
},);
