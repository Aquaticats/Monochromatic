/**
 What the built server does to the drive from its start to the answer that lists its tools, and what it starts.

 A client starts its servers when a session starts, and the session waits for their tools.
 A fast drive hides the disk work of a start, so the work is counted and never timed:
 each source file may be opened once and read whole once, and nothing may be written or started.

 Manifests are left out of that bound: how often Node reads a `package.json` follows how many packages reach it
 by their own link, which is the layout of `node_modules` and not this server's work.
 So are looks at files, which are Node's own search for each import.

 Linux and `strace` only.

 @module
 */

import { TOOL_LIST_REQUEST_LINES, } from '@monochromatic-dev/mcp-stdio/ts/time-a-started-server.ts';
import {
  describe,
  expect,
  it,
  type WorkAllowed,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectDiskWorkOfRunWithin,
  readingEachFileOnce,
} from '@monochromatic-dev/test-harness-core/ts/expect-disk-work-of-a-run.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { realpath, } from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

/**
 Built command a client's setting names, which starts the server from its sources.
 */
const SERVER_PATH = fileURLToPath(new URL('../dist/final/node/index.mjs', import.meta.url,),);

/**
 Source the command starts, without which no server answers.
 */
const SOURCE_PATH = fileURLToPath(new URL('index.ts', import.meta.url,),);

/**
 Folder of the repository, whose files the start reads.
 */
const REPOSITORY = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 For a kind of work this test does not bound.
 */
const ANY_NUMBER = Number.POSITIVE_INFINITY;

/**
 What the start may do to one path: read it whole once, and look at it as often as Node does;
 of a manifest, whatever Node does with it.

 @param path - path the start touched

 @returns the most allowed

 @example
 ```ts
 await allowed('/repository/package/a/src/index.ts',);
 ```
 */
async function allowed(path: string,): Promise<WorkAllowed> {
  if (path.endsWith('/package.json',)) {
    return {
      opens: ANY_NUMBER,
      // A `package.json` is looked for beside each source folder, where none is.
      failedOpens: 1,
      stats: ANY_NUMBER,
      reads: ANY_NUMBER,
      bytesRead: ANY_NUMBER,
    };
  }
  return {
    ...await readingEachFileOnce(path,),
    stats: ANY_NUMBER,
  };
}

await describe({
  name: 'how much disk the mvm server takes to start',
  concurrency: 1,
  children: [
    it({
      name: 'reads each source file once to list its tools, writes nothing and starts no program',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'disk-work-of-the-mvm-server-', },);
        const home = await realpath(folder.path,);
        const run = await expectDiskWorkOfRunWithin({
          what: 'the start of the mvm server',
          command: process.execPath,
          args: [SERVER_PATH,],
          input: TOOL_LIST_REQUEST_LINES,
          env: {
            HOME: home,
            TMPDIR: home,
            PATH: '/usr/bin:/bin',
          },
          cwd: home,
          folders: [
            REPOSITORY,
            home,
          ],
          allowed,
          mustOpen: [
            await realpath(SERVER_PATH,),
            await realpath(SOURCE_PATH,),
          ],
        },);
        // A server that answered with an error would have loaded too little to prove anything.
        expect(run.outputText,).toContain('"tools"',);
      },
      timeout: 300_000,
    },),
  ],
},);
