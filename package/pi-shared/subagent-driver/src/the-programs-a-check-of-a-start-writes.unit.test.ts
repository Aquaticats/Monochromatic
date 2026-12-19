/**
 The stand-in `systemd-run` the check after a merge to this package's source writes: it runs the unit's command in a private user and
 mount namespace exactly when the launcher's unit command carries a path property, and in this process's namespace when it carries
 none.

 @module
 */

import {
  mkdtemp,
  readlink,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  runCommandWithChildProcess,
  writeSystemdRun,
} from '../dist/final/node/index.mjs';

/**
 Milliseconds the generated stand-in may take before this test calls it a unit that never answered.
 */
const ANSWER_BOUND_MILLISECONDS = 30_000;

/**
 The program that names the mount namespace a process runs in.
 */
const READLINK = '/usr/bin/readlink';

/**
 The path of the mount namespace of the process reading it.
 */
const MOUNT_NAMESPACE_PATH = '/proc/self/ns/mnt';

/**
 A folder of this test, removed when the test ends.
 */
type AThrowawayFolder = {
  /**
   The folder's path.
   */
  readonly path: string;

  /**
   Removes the folder and everything under it.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes one folder under the test harness's scratch root.

 @returns the folder, and how to remove it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<AThrowawayFolder> {
  /**
   The folder this test writes the stand-in program in.
   */
  const path = await mkdtemp(join(scratchRoot(), 'a-check-stand-in-systemd-run-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the stand-in `systemd-run` with one arm's property words and answers the mount namespace its unit saw.

 @param folder - the folder holding the generated stand-in

 @param properties - the property words the launcher's unit carries

 @returns the mount namespace link its unit read

 @example
 ```ts
 const namespace = await namespaceTheUnitSaw({ folder: bin, properties: ['--property=ReadOnlyPaths=/repo',], });
 ```
 */
async function namespaceTheUnitSaw({
  folder,
  properties,
}: {
  readonly folder: string;
  readonly properties: readonly string[];
},): Promise<string> {
  /**
   What the generated stand-in answered.
   */
  const answered = await runCommandWithChildProcess({
    command: join(folder, 'systemd-run',),
    words: [
      '--user',
      '--wait',
      '--collect',
      '--quiet',
      '--setenv=PATH=/usr/bin:/bin',
      '--setenv=HOME=/fixture/check-homedir',
      ...properties,
      READLINK,
      MOUNT_NAMESPACE_PATH,
    ],
    timeoutMilliseconds: ANSWER_BOUND_MILLISECONDS,
  },);
  if (answered.status !== 0) {
    throw new Error(`the stand-in systemd-run answered ${String(answered.status,)}: ${answered.stdout}${answered.stderr}${answered.problem ?? ''}`,);
  }
  return answered.stdout.trim();
}

await describe({
  name: writeSystemdRun.name,
  children: [
    it({
      name: 'runs the unit in a private mount namespace when the launcher\'s words carry ReadOnlyPaths',
      fn: async () => {
        await using folder = await makeFolder();
        await writeSystemdRun(folder.path,);

        /**
         The mount namespace the enclosed unit read.
         */
        const inside = await namespaceTheUnitSaw({
          folder: folder.path,
          properties: ['--property=ReadOnlyPaths=/fixture/check-homedir',],
        },);

        expect(inside,).not.toBe(await readlink(MOUNT_NAMESPACE_PATH,),);
      },
    },),
    it({
      name: 'runs the unit in this process\'s mount namespace when the launcher\'s words carry no path property',
      fn: async () => {
        await using folder = await makeFolder();
        await writeSystemdRun(folder.path,);

        /**
         The mount namespace the open unit read.
         */
        const outside = await namespaceTheUnitSaw({
          folder: folder.path,
          properties: ['--property=MemoryMax=1G',],
        },);

        expect(outside,).toBe(await readlink(MOUNT_NAMESPACE_PATH,),);
      },
    },),
    it({
      name: 'runs the unit in a private mount namespace when the launcher\'s words carry ReadWritePaths as well',
      fn: async () => {
        await using folder = await makeFolder();
        await writeSystemdRun(folder.path,);

        /**
         The mount namespace the writable-path unit read.
         */
        const inside = await namespaceTheUnitSaw({
          folder: folder.path,
          properties: ['--property=ReadWritePaths=/fixture/check-homedir',],
        },);

        expect(inside,).not.toBe(await readlink(MOUNT_NAMESPACE_PATH,),);
      },
    },),
  ],
},);
