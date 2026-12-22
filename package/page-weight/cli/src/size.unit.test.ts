/**
 Tests for `wireSize`: the raw file size, a `.zst` companion preferred over it,
 an unavailable file reported through `WIRE_SIZE_UNAVAILABLE`, and a file that
 disappears between the readability probe and the size read no longer
 rejecting the call.
 
 @module
 */

import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  createRequire,
  syncBuiltinESMExports,
} from 'node:module';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  WIRE_SIZE_UNAVAILABLE,
  wireSize,
} from '../dist/final/node/size.mjs';

/** Body written to the fixture files; its byte length is the expected raw size. */
const FILE_BODY = 'hello';

/** Body written to the `.zst` companion; distinct from `FILE_BODY` so the two sizes cannot be confused. */
const COMPANION_BODY = 'zz';

/**
 Creates a throwaway directory under the shared test scratch root holding the
 given files, removed when the returned scope disposes.
 
 @param files - file names and their bodies, relative to the new directory
 
 @returns disposable directory root
 */
async function makeFixture(
  files: Readonly<Record<string, string>>,
): Promise<AsyncDisposable & { readonly root: string; }> {
  /**
   Fresh directory under the test scratch root.
   */
  const root = await mkdtemp(join(scratchRoot(), 'page-weight-size-',),);
  await Promise.all(
    Object.entries(files,)
      .map(function writeEntry([name, body,]: readonly [string, string,]): Promise<void> {
        return writeFile(join(root, name,), body,);
      },),
  );
  return {
    root,
    [Symbol.asyncDispose]: async function removeRoot(): Promise<void> {
      await rm(root, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: wireSize.name,
      children: [
        it({
          name: 'returns the raw size when no zst companion exists',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            await using fixture = await makeFixture({ 'asset.bin': FILE_BODY, },);
            expect(
              await wireSize(join(fixture.root, 'asset.bin',),),
            ).toBe(FILE_BODY.length,);
          },
        },),

        it({
          name: 'prefers the zst companion size when one exists',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            await using fixture = await makeFixture({
              'asset.bin': FILE_BODY,
              'asset.bin.zst': COMPANION_BODY,
            },);
            expect(
              await wireSize(join(fixture.root, 'asset.bin',),),
            ).toBe(COMPANION_BODY.length,);
          },
        },),

        it({
          name: 'returns WIRE_SIZE_UNAVAILABLE when the file is missing',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            await using fixture = await makeFixture({},);
            expect(
              await wireSize(join(fixture.root, 'missing.bin',),),
            ).toBe(WIRE_SIZE_UNAVAILABLE,);
          },
        },),

        it({
          name: 'reads the size from the readability probe instead of a second stat',
          fn: async ctx => {
            ctx.sinon.stub(console, 'warn',);
            await using fixture = await makeFixture({ 'asset.bin': FILE_BODY, },);
            /**
             CommonJS view of `node:fs/promises`, whose `stat` property is writable.
             */
            const fsPromises = createRequire(import.meta.url,)('node:fs/promises',) as {
              stat: (path: string,) => Promise<unknown>;
            };
            /**
             Original `stat` restored in the finally block.
             */
            const originalStat = fsPromises.stat;
            /**
             Number of `stat` calls made since the stub was installed; the third call stands for a file removed after the probe.
             */
            let statCalls = 0;
            fsPromises.stat = async function failThirdStat(path: string,): Promise<unknown> {
              statCalls += 1;
              if (statCalls === 3)
                throw new Error(`ENOENT: no such file or directory, stat '${path}'`,);
              return originalStat(path,);
            };
            syncBuiltinESMExports();
            await using restore = {
              [Symbol.asyncDispose]: async function restoreStat(): Promise<void> {
                fsPromises.stat = originalStat;
                syncBuiltinESMExports();
              },
            };
            expect(
              await wireSize(join(fixture.root, 'asset.bin',),),
            ).toBe(FILE_BODY.length,);
          },
        },),
      ],
    },),
  ],
},);
