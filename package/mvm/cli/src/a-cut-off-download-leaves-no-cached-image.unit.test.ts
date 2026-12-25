/**
 A download the connection cut off leaves no file at the cached image path, so the
 next run downloads it again instead of building a guest from a truncated image.

 The source is a local HTTP server this file starts on 127.0.0.1, so no request
 leaves this machine. HOME and XDG_CACHE_HOME point at a disposable directory,
 because the images folder is derived from them when the package loads.

 The control case serves the same bytes whole and calls `ensureImage` twice: the
 first call downloads and caches the file, the second takes the cache early exit
 without asking the server again.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from 'node:http';
import type { AddressInfo, } from 'node:net';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';
import {
  LAST_RESORT_MS,
} from './fixture.test-limits.ts';

//region Disposable home and cache

/**
 Home directory for this test process; the package under test is loaded after it
 is set, so its cache folder lives inside this directory.
 */
const home = await mkdtemp(join(
  scratchRoot(),
  'mvm-cut-off-download-home-',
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
const { ensureImage, } = mvm;

/**
 Folder mvm caches downloaded images in, derived from the two variables above.
 */
const IMAGES = join(
  home,
  'cache',
  'mvm',
  'images',
);

/**
 File name the cache is asked for in this file.
 */
const IMAGE_FILE_NAME = 'cut-off-probe.qcow2';

/**
 Bytes the whole image holds; a boundary value made up for this test, not a
 capture of any image.
 */
const WHOLE_BODY = 'the bytes a whole image holds\n'.repeat(64,);

/**
 Milliseconds between two looks for the part file.
 */
const PART_LOOK_MS = 10;

//endregion Disposable home and cache

//region A local source

/**
 One listening local HTTP server and how to stop it.
 */
type LocalSource = AsyncDisposable & {
  readonly requests: () => number;
  readonly url: string;
};

/**
 Starts a local HTTP server on 127.0.0.1 that answers every request with one
 handler.

 @param respond - handler that writes the response

 @returns the server's base URL, its request count, and its disposal

 @example
 ```ts
 await using source = await startSource((_request, response) => { response.end(WHOLE_BODY); });
 ```
 */
async function startSource(
  respond: (request: IncomingMessage, response: ServerResponse,) => void,
): Promise<LocalSource> {
  /**
   Request count, held on an object so the handler can change it without a
   function-root `let`.
   */
  const answered = { count: 0, };
  /**
   The listening server.
   */
  const server = createServer(function handle(request, response,) {
    answered.count += 1;
    respond(request, response,);
  },);
  await new Promise<void>(function listen(resolve,) {
    server.listen(
      0,
      '127.0.0.1',
      resolve,
    );
  },);
  /**
   Port the kernel assigned.
   */
  const address = server.address() as AddressInfo;
  return {
    requests: function count(): number {
      return answered.count;
    },
    url: `http://127.0.0.1:${String(address.port,)}`,
    async [Symbol.asyncDispose](): Promise<void> {
      await new Promise<void>(function close(resolve,) {
        server.close(function closed() {
          resolve();
        },);
        // A keep-alive connection the client still holds would keep close()
        // waiting forever, so every open connection is ended here.
        server.closeAllConnections();
      },);
    },
  };
}

/**
 Sentinel returned for a path that holds nothing.
 */
const NOTHING_AT_PATH: unique symbol = Symbol('nothing stands at the probed path',);

/**
 The text at a path, or {@link NOTHING_AT_PATH} when nothing stands there.

 @param path - file path to read

 @returns the file's text, or the absence sentinel
 */
async function textIfPresent(path: string,): Promise<string | typeof NOTHING_AT_PATH> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
      return NOTHING_AT_PATH;
    throw error;
  }
}

/**
 The entry names inside a folder, or none when the folder is absent.

 @param folder - folder path to list

 @returns entry names, or an empty list when the folder is absent
 */
async function namesIfPresent(folder: string,): Promise<readonly string[]> {
  try {
    return await readdir(folder,);
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

/**
 A registry-like image spec whose download URL is the local source.
 */
function probeSpec({ url, }: { readonly url: string; },): {
  readonly defaultUser: string;
  readonly fileName: string;
  readonly integrity: { readonly algorithm: 'sha256'; readonly hex: string };
  readonly initSystem: 'systemd';
  readonly osFamily: 'linux';
  readonly shell: string;
  readonly templateFileName: string;
  readonly url: string;
} {
  return {
    defaultUser: 'ubuntu',
    fileName: IMAGE_FILE_NAME,
    integrity: {
      algorithm: 'sha256',
      hex: createHash('sha256',)
        .update(WHOLE_BODY,)
        .digest('hex',),
    },
    initSystem: 'systemd',
    osFamily: 'linux',
    shell: '/bin/bash',
    templateFileName: 'template-cut-off-probe.qcow2',
    url,
  };
}

//endregion A local source

/**
 Waits until a download's part file in the images folder holds some bytes.

 @param bytes - bytes the part file must hold

 @returns whether one did before the last-resort bound
 */
async function partFileHolds({ bytes, }: { readonly bytes: number; },): Promise<boolean> {
  /**
   When this wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one look at a time
    const names = await namesIfPresent(IMAGES,);
    /**
     Sizes of the part files standing.
     */
    // oxlint-disable-next-line no-await-in-loop -- the sizes of this look's names
    const sizes = await Promise.all(names
      .filter(function isPart(name,) {
        return name.includes('.part-',);
      },)
      .map(async function sizeOf(name,) {
        return (await stat(join(
          IMAGES,
          name,
        ),)).size;
      },),);
    if (sizes.some(function holdsAll(size,) {
      return size >= bytes;
    },))
      return true;
    // oxlint-disable-next-line no-await-in-loop -- one pause between looks
    await delay(PART_LOOK_MS,);
  }
  return false;
}

await describe({
  name: 'a download that was cut off leaves no cached image',
  concurrency: 1,
  children: [
    it({
      name: 'refuses an intact response with the wrong digest before publication and preserves an old file',
      fn: async () => {
        await rm(IMAGES, { force: true, recursive: true, },);
        await mkdir(IMAGES, { recursive: true, },);
        const old = 'previous cached image';
        const path = join(IMAGES, IMAGE_FILE_NAME,);
        await writeFile(path, old,);
        await using source = await startSource(function otherFile(_request, response,) {
          response.end('wrong bytes from the right address',);
        },);
        const spec = probeSpec({ url: `${source.url}/image.qcow2`, },);
        await expect(ensureImage(spec,),).rejects.toThrow('digest mismatch',);
        expect(source.requests(),).toBe(1,);
        expect(await readFile(path, 'utf8',),).toBe(old,);
        expect(await readdir(IMAGES,),).toEqual([IMAGE_FILE_NAME,],);
      },
    },),
    it({
      name: 'replaces a corrupt cache entry with a checked download and recognizes an intact offline copy',
      fn: async () => {
        await rm(IMAGES, { force: true, recursive: true, },);
        await mkdir(IMAGES, { recursive: true, },);
        const path = join(IMAGES, IMAGE_FILE_NAME,);
        await writeFile(path, 'truncated',);
        await using source = await startSource(function whole(_request, response,) {
          response.end(WHOLE_BODY,);
        },);
        const spec = probeSpec({ url: `${source.url}/image.qcow2`, },);
        await ensureImage(spec,);
        expect(await readFile(path, 'utf8',),).toBe(WHOLE_BODY,);
        await ensureImage(spec,);
        expect(source.requests(),).toBe(1,);
      },
    },),
    it({
      name: 'leaves the cached path absent when the connection ends after some bytes',
      fn: async () => {
        await rm(
          IMAGES,
          {
            force: true,
            recursive: true,
          },
        );
        /**
         The local server that cuts the response off partway.
         */
        /**
         Whether the bytes sent were on disk when the connection was cut.
         */
        const cutAfter = { partWritten: false, };
        await using source = await startSource(function cutOff(_request, response,) {
          response.writeHead(
            200,
            { 'content-length': String(WHOLE_BODY.length,), },
          );
          response.write(WHOLE_BODY.slice(
            0,
            WHOLE_BODY.length / 2,
          ),);
          // Cut only once those bytes are in the client's part file, so the case
          // reproduces a download interrupted mid-write at any speed.
          void (async function cutOnceWritten(): Promise<void> {
            cutAfter.partWritten = await partFileHolds({ bytes: WHOLE_BODY.length / 2, },);
            response.destroy();
          })();
        },);
        /**
         What the cut-off download threw.
         */
        let caught: unknown;
        try {
          await ensureImage(probeSpec({ url: `${source.url}/image.qcow2`, },),);
        }
        catch (error) {
          caught = error;
        }
        expect(Error.isError(caught,),).toBe(true,);
        expect(cutAfter.partWritten,).toBe(true,);
        /**
         The path a later run would take for a complete cached image.
         */
        const cachedPath = join(
          IMAGES,
          IMAGE_FILE_NAME,
        );
        expect(await textIfPresent(cachedPath,),).toBe(NOTHING_AT_PATH,);
        /**
         Every name inside the images folder, which holds no incomplete part file
         either.
         */
        const entries = await namesIfPresent(IMAGES,);
        expect(entries,).toStrictEqual([],);
      },
    },),

    it({
      name: 'caches a whole download and reuses it on the next call without asking the server again',
      fn: async () => {
        await rm(
          IMAGES,
          {
            force: true,
            recursive: true,
          },
        );
        /**
         The local server that answers the whole body.
         */
        await using source = await startSource(function whole(_request, response,) {
          response.writeHead(
            200,
            { 'content-length': String(WHOLE_BODY.length,), },
          );
          response.end(WHOLE_BODY,);
        },);
        /**
         The spec pointing at the local source.
         */
        const spec = probeSpec({ url: `${source.url}/image.qcow2`, },);
        /**
         Path the first call answered.
         */
        const first = await ensureImage(spec,);
        /**
         Path the second call answered.
         */
        const second = await ensureImage(spec,);
        expect(first,).toBe(join(
          IMAGES,
          IMAGE_FILE_NAME,
        ),);
        expect(second,).toBe(first,);
        expect(await readFile(first, 'utf8',),).toBe(WHOLE_BODY,);
        expect(source.requests(),).toBe(1,);
      },
    },),
  ],
},);

await rm(
  home,
  {
    force: true,
    recursive: true,
  },
);
