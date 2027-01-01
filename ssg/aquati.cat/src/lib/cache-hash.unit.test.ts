/**
 Tests that the pipeline fingerprint follows file contents, not only mtimes.

 A content change that preserves the modification time, or that sits behind a
 future-dated file whose mtime wins the maximum, must still move the
 fingerprint; otherwise the build serves cached HTML for old pipeline code.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  stat,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { computePipelineFingerprint, } from '../../dist/final/node/index.mjs';

/**
 Glob matching the fixture's source files under a fixture root.
 */
const FIXTURE_GLOB = 'src/**/*.ts';

/**
 Ignored directory the loader fixtures are created under; they sit inside the
 package root because `tiny-readdir-glob` resolves relative globs from the
 build's working directory.
 */
const FIXTURE_ROOT = join('.cache', 'test-fixtures',);

/**
 Modification time the fixture's editable file starts with.
 */
const FIXED_MTIME = new Date('2026-01-01T00:00:00.000Z',);

/**
 Modification time of the future-dated file, far ahead of any later edit.
 */
const FUTURE_MTIME = new Date('2099-01-01T00:00:00.000Z',);

/**
 Creates a scratch directory holding one pipeline source file.

 @param contents - initial contents of the file

 @returns the fixture root and its one source file path
 */
async function createFixture(contents: string,): Promise<{
  readonly root: string;
  readonly filePath: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  await mkdir(FIXTURE_ROOT, { recursive: true, },);
  /**
   Unique scratch directory for this fixture.
   */
  const root = await mkdtemp(join(FIXTURE_ROOT, 'cache-hash-',),);
  /**
   Directory the fixture glob names.
   */
  const source = join(root, 'src',);
  await mkdir(source,);
  /**
   Editable pipeline source file.
   */
  const filePath = join(source, 'pipeline.ts',);
  await writeFile(filePath, contents,);
  await utimes(
    filePath,
    FIXED_MTIME,
    FIXED_MTIME,
  );
  return {
    root,
    filePath,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        root,
        { recursive: true, force: true, },
      );
    },
  };
}

await describe({
  name: computePipelineFingerprint.name,
  children: [
    it({
      name: 'moves when a file changes while its mtime stays the same',
      fn: async function sameMtimeDifferentContents(): Promise<void> {
        /**
         Fixture whose file is rewritten with equal length at the same mtime.
         */
        await using fixture = await createFixture('one\n',);
        /**
         Fingerprint before the content change.
         */
        const before = await computePipelineFingerprint(join(
          fixture.root,
          FIXTURE_GLOB,
        ),);
        /**
         Modification time before the rewrite, restored after it.
         */
        const original = await stat(fixture.filePath,);
        await writeFile(fixture.filePath, 'two\n',);
        await utimes(
          fixture.filePath,
          original.atime,
          original.mtime,
        );
        /**
         Fingerprint after the content change.
         */
        const after = await computePipelineFingerprint(join(
          fixture.root,
          FIXTURE_GLOB,
        ),);

        expect(after,).not.toBe(before,);
      },
    },),
    it({
      name: 'moves when an edit sits behind a future-dated file',
      fn: async function futureDatedFileCannotHideEdit(): Promise<void> {
        /**
         Fixture with one editable file and one file dated far in the future.
         */
        await using fixture = await createFixture('one\n',);
        /**
         Future-dated sibling in the same matched source tree.
         */
        const futurePath = join(
          fixture.root,
          'src',
          'future.ts',
        );
        await writeFile(futurePath, 'future\n',);
        await utimes(
          futurePath,
          FUTURE_MTIME,
          FUTURE_MTIME,
        );
        /**
         Fingerprint before the edit.
         */
        const before = await computePipelineFingerprint(join(
          fixture.root,
          FIXTURE_GLOB,
        ),);
        await writeFile(fixture.filePath, 'two\n',);
        await utimes(
          fixture.filePath,
          FIXED_MTIME,
          FIXED_MTIME,
        );
        /**
         Fingerprint after the edit.
         */
        const after = await computePipelineFingerprint(join(
          fixture.root,
          FIXTURE_GLOB,
        ),);

        expect(after,).not.toBe(before,);
      },
    },),
  ],
},);
