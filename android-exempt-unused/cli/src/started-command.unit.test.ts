/**
 Starts the built `android-exempt-unused` command as a user does, with a stand-in `adb` on its `PATH` that lists
 no device, so no real `adb` server or device is reached.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  environmentACheckChildIsGiven,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  writeStandInNodePrograms,
} from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';
import spawn, { type SubprocessError, } from 'nano-spawn';

//region Constants

/**
 Built command a user starts.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/index.mjs', import.meta.url,),);

/**
 What `adb devices` prints with no device: the header, then the empty list and its newline, as AOSP
 `packages/modules/adb`, `client/commandline.cpp` writes them (`printf("List of devices attached\n")`, then
 `printf("%s\n", result.c_str())` in `adb_query_command`).
 */
const NO_DEVICE_LISTING = 'List of devices attached\n\n';

/**
 Bound of the command run, so a command that waits for a person fails its case.
 */
const COMMAND_DEADLINE_MS = 60_000;

//endregion Constants

//region Helpers

/**
 Stand-in `adb` that records what it was asked and lists no device.

 @param askedPath - file receiving one JSON line of arguments per start

 @returns program body

 @example
 ```ts
 standInAdb('/a/disposable/asked.jsonl');
 ```
 */
function standInAdb(askedPath: string,): string {
  return `const { appendFileSync } = require('node:fs')
appendFileSync(${JSON.stringify(askedPath,)}, \`\${JSON.stringify(process.argv.slice(2))}\\n\`)
process.stdout.write(${JSON.stringify(NO_DEVICE_LISTING,)})
`;
}

//endregion Helpers

await describe({
  name: 'the started android-exempt-unused command',
  children: [
    it({
      name: 'asks adb for its devices once, then fails naming that no authorized device was found',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'android-exempt-unused-started-', },);
        /**
         Folder holding the stand-in `adb`, the only program on the child's `PATH`.
         */
        const programs = join(folder.path, 'programs',);
        /**
         Record of the stand-in's starts.
         */
        const askedPath = join(folder.path, 'adb-was-asked.jsonl',);
        await writeStandInNodePrograms({
          folder: programs,
          programs: { adb: standInAdb(askedPath,), },
        },);
        /**
         How the run ended; only an exit status other than 0 rejects it.
         */
        const [ending,] = await Promise.allSettled([
          spawn(process.execPath, [COMMAND_PATH,], {
            cwd: folder.path,
            env: {
              ...environmentACheckChildIsGiven({
                folder: folder.path,
                home: folder.path,
                runtime: folder.path,
                temporary: folder.path,
              },),
              PATH: programs,
            },
            stdin: 'ignore',
            timeout: COMMAND_DEADLINE_MS,
          },),
        ],);
        expect(ending.status,).toBe('rejected',);
        /**
         Failed run with what it printed.
         */
        const failure = (ending as PromiseRejectedResult).reason as SubprocessError;
        expect(failure.exitCode,).toBe(1,);
        expect(failure.stderr,).toContain('NoDevicesError: No authorized adb devices found.',);
        expect(await readFile(askedPath, 'utf8',),).toBe(`${JSON.stringify(['devices',],)}\n`,);
      },
      timeout: COMMAND_DEADLINE_MS,
    },),
  ],
},);
