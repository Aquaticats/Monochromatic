/**
 Checks the CachyOS Server Edition download path through the built package:
 the release's SHA256SUMS names the exact requested qcow2, a missing, ambiguous
 or malformed entry stops before the image is requested, the bytes must match
 the list before they reach the cache, a verified copy works offline, and a new
 release under the same file name replaces the cached bytes only when whole.

 Every response comes from this test and every record lives in a disposable
 home; no network request exists in any case.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  mkdir,
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';

//region Disposable home

/**
 Home directory for this test process; the package under test is loaded after it
 is set, so its images folder lives inside this directory.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-cachyos-download-check-home-',
),);
process.env.HOME = home;
process.env.XDG_CACHE_HOME = join(
  home,
  'cache',
);

const mvm = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home,
  mvmFolders: mvm,
},);
const { downloadIfMissing, } = mvm;

/**
 Folder the downloaded image and its verification record are cached in.
 */
const images = join(
  home,
  'cache',
  'mvm',
  'images',
);
await mkdir(
  images,
  {
    recursive: true,
  },
);

//endregion Disposable home

//region Fixtures

/**
 Lower-case SHA-256 of one piece of test text.

 @param text - bytes to hash

 @returns the hexadecimal digest
 */
function digest(text: string,): string {
  return createHash('sha256',)
    .update(text,)
    .digest('hex',);
}

/**
 The download request for one Server Edition qcow2 under its release address.

 @param file - qcow2 file name under the release assets folder

 @returns arguments for {@link downloadIfMissing}
 */
function serverEdition(file: string,) {
  return {
    destPath: join(
      images,
      file,
    ),
    integrity: 'cachyos-sha256sums',
    refresh: false,
    tag: 'cachyos',
    url: `https://github.com/CachyOS/Server-Edition/releases/latest/download/${file}`,
  } as const;
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'the cachyos-sha256sums download check',
      children: [
        it({
          name: 'matches the exact qcow2 in SHA256SUMS, caches it, reuses it offline and replaces it when the publisher updates',
          fn: async ctx => {
            const file = 'cachyos-server-x86-64-v4.qcow2';
            const request = serverEdition(file,);
            const initial = 'first release image bytes';
            const latest = 'second release image bytes';
            const fetch = ctx.sinon.stub(globalThis, 'fetch',);
            fetch.onFirstCall()
              .resolves(new Response(`${digest(initial,)}  ${file}\n`,),);
            fetch.onSecondCall()
              .resolves(new Response(initial,),);
            fetch.onThirdCall()
              .resolves(new Response(`${digest(latest,)}  ${file}\n`,),);
            fetch.onCall(3,)
              .resolves(new Response(latest,),);
            fetch.rejects(new Error('offline',),);
            await downloadIfMissing(request,);
            expect(fetch.firstCall.calledWithExactly(
              'https://github.com/CachyOS/Server-Edition/releases/latest/download/SHA256SUMS',
            ),).toBe(true,);
            expect(await readFile(request.destPath, 'utf8',),).toBe(initial,);
            await downloadIfMissing(request,);
            expect(fetch.calledTwice,).toBe(true,);
            await downloadIfMissing({
              ...request,
              refresh: true,
            },);
            expect(await readFile(request.destPath, 'utf8',),).toBe(latest,);
            expect(fetch.callCount,).toBe(4,);
            // The verified replacement stays usable when the publisher cannot be reached.
            fetch.onCall(4,)
              .resolves(new Response(`${digest(latest,)}  ${file}\n`,),);
            fetch.onCall(5,)
              .resolves(new Response(latest,),);
            await downloadIfMissing({
              ...request,
              refresh: true,
            },);
            fetch.rejects(new Error('offline',),);
            await downloadIfMissing(request,);
            expect(await readFile(request.destPath, 'utf8',),).toBe(latest,);
          },
        },),
        it({
          name: 'refuses unrelated names, duplicate entries and malformed publisher data without requesting the image',
          fn: async ctx => {
            const file = 'cachyos-server-x86-64.qcow2';
            const request = serverEdition(file,);
            const sha = digest('candidate',);
            const entry = `${sha}  ${file}`;
            const fetch = ctx.sinon.stub(globalThis, 'fetch',);
            fetch.onFirstCall()
              .resolves(new Response(`${sha}  cachyos-server-x86-64.raw.zst\n`,),);
            fetch.onSecondCall()
              .resolves(new Response(`${entry}\n${entry}\n`,),);
            fetch.onThirdCall()
              .resolves(new Response(`${'z'.repeat(sha.length,)}  ${file}\n`,),);
            await expect(downloadIfMissing(request,),).rejects.toThrow('Found 0',);
            await expect(downloadIfMissing(request,),).rejects.toThrow('Found 2',);
            await expect(downloadIfMissing(request,),).rejects.toThrow('invalid SHA-256',);
            expect(fetch.alwaysCalledWithExactly(
              'https://github.com/CachyOS/Server-Edition/releases/latest/download/SHA256SUMS',
            ),).toBe(true,);
          },
        },),
        it({
          name: 'keeps the previous cache entry when the downloaded bytes disagree with the release list',
          fn: async ctx => {
            const file = 'cachyos-server-x86-64-v3.qcow2';
            const request = serverEdition(file,);
            const previous = 'previous release image bytes';
            await writeFile(request.destPath, previous,);
            const fetch = ctx.sinon.stub(globalThis, 'fetch',);
            fetch.withArgs(
              'https://github.com/CachyOS/Server-Edition/releases/latest/download/SHA256SUMS',
            )
              .resolves(new Response(`${digest('published bytes',)}  ${file}\n`,),);
            fetch.withArgs(request.url,)
              .resolves(new Response('tampered bytes',),);
            await expect(downloadIfMissing(request,),).rejects.toThrow('digest mismatch',);
            expect(await readFile(request.destPath, 'utf8',),).toBe(previous,);
          },
        },),
      ],
    },),
  ],
},);
