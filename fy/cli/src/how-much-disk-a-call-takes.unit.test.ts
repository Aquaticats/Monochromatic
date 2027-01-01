/**
 What one plain call of cli-fy does to the drive and what it starts.

 A person types the command and waits for one exported function of one module to run and print its result.
 A fast drive hides the disk work of a call, so the work is counted and never timed:
 each file the call needs may be opened once and read whole once,
 nothing under the package or the work folder may be written or changed,
 and no program may be started besides the Node that runs the command.

 Node's own looks at files and package folders follow the layout of `node_modules`, not this command's work,
 so looks are not bounded;
 a `package.json` looked for beside a folder that has none may fail to open once.
 The shared logger's own log destination, in the disposable home, is left out of the count:
 what it does there belongs to every program that logs, and not to this call.

 Linux and `strace` only.

 @module
 */

import {
  mkdir,
  realpath,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  fileURLToPath,
} from 'node:url';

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

/**
 Folder of the package, whose built files and manifest the call reads.
 */
const PACKAGE_FOLDER = fileURLToPath(new URL('../', import.meta.url,),);

/**
 Built command a person runs from the packed manifest's `bin` entry, which bundles the CLI and its own chunks.
 */
const COMMAND_PATH = fileURLToPath(
  new URL('../dist/final/node/index.published.mjs', import.meta.url,),
);

/**
 Name of the invented module the call loads from the work folder.
 */
const MODULE_FILE = 'basket.mjs';

/**
 One exported call the invented module answers, in TS source written to the work folder.
 */
const MODULE_TEXT = [
  'export function order(item, count) {',
  "  return String(count) + ' x ' + item;",
  '}',
  '',
].join('\n',);

/**
 Item the call asks for.
 */
const ITEM = 'notebook';

/**
 Count of the item, as a string the CLI coerces.
 */
const COUNT = '3';

/**
 Line the call prints for its result, built from the same arguments the test hands the command.
 */
const EXPECTED_RESULT = `${COUNT} x ${ITEM}`;

/**
 For a kind of look this test does not bound, which writes and starts nothing.
 */
const ANY_NUMBER = Number.POSITIVE_INFINITY;

/**
 What one call may do to one path: read it whole once, and look at it as often as Node's module search does;
 a `package.json` looked for beside a folder where none is may fail to open once.

 @param path - path the call touched

 @returns the most allowed

 @example
 ```ts
 await allowed('/repository/package/fy/cli/package.json',);
 ```
 */
async function allowed(path: string,): Promise<WorkAllowed> {
  /**
   What reading the path once allows.
   */
  const once = await readingEachFileOnce(path,);
  if (path.endsWith('/package.json',) && (once.opens === undefined)) {
    return {
      failedOpens: 1,
      stats: ANY_NUMBER,
    };
  }
  return {
    ...once,
    stats: ANY_NUMBER,
  };
}

await describe({
  name: 'how much disk a call of cli-fy takes',
  concurrency: 1,
  children: [
    it({
      name: 'reads each file once, changes nothing and starts no program besides Node',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'disk-work-of-a-call-', },);
        /**
         Disposable root under its kernel name, holding the home and the work folder apart.
         */
        const root = await realpath(folder.path,);
        /**
         Disposable home of the call, whose shared logger's own log destination is outside the count.
         */
        const home = join(
          root,
          'home',
        );
        /**
         Folder the call starts in, holding the one module it loads.
         */
        const work = join(
          root,
          'work',
        );
        await Promise.all([
          mkdir(
            home,
            { recursive: true, },
          ),
          mkdir(
            work,
            { recursive: true, },
          ),
        ],);
        /**
         The invented module the one call loads.
         */
        const fixture = join(
          work,
          MODULE_FILE,
        );
        await writeFile(
          fixture,
          MODULE_TEXT,
        );
        /**
         The counted call: the built command started by Node, one module loaded, one function called.
         */
        const run = await expectDiskWorkOfRunWithin({
          what: 'one call of cli-fy',
          command: process.execPath,
          args: [
            COMMAND_PATH,
            `./${MODULE_FILE}`,
            'order',
            ITEM,
            COUNT,
          ],
          env: {
            HOME: home,
            TMPDIR: home,
            PATH: '/usr/bin:/bin',
          },
          cwd: work,
          folders: [
            await realpath(PACKAGE_FOLDER,),
            work,
          ],
          allowed,
          mustOpen: [
            await realpath(COMMAND_PATH,),
            await realpath(fixture,),
          ],
          programs: [],
        },);
        // A call that resolved or printed nothing would read too little to prove the job ran.
        expect(run.outputText,).toContain(EXPECTED_RESULT,);
      },
      timeout: 300_000,
    },),
  ],
},);
