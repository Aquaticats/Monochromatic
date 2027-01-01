/**
 What one plain start of wg-allowedips does to the drive for one small set of addresses: the files it opens and
 reads, what it changes, and the programs it starts.

 A person waits for the command and its work is arithmetic, so a start that touches any file beyond its own program
 reads more than it needs. A fast drive hides that work, so it is counted and never timed:
 the built command and both input files are each read whole once, nothing is written or changed,
 and no program besides Node is started.

 The shared logger's file sink is off in the counted start, as the launcher's tests set it:
 the sink's probe, retention sweep and log file belong to logger-core, not to this start.

 Linux and `strace` only.

 @module
 */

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
import {
  realpath,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Built command a person runs from the packed manifest's `bin` entry, which bundles the CLI and its core.
 */
const COMMAND_PATH = fileURLToPath(
  new URL('../dist/final/node/index.published.mjs', import.meta.url,),
);

/**
 Folder of what the build wrote, whose files the command reads to start.
 */
const BUILD_FOLDER = fileURLToPath(new URL('../dist/final/node/', import.meta.url,),);

/**
 Name of the small allowed input file.
 */
const ALLOWED_NAME = 'allowed.txt';

/**
 Name of the small disallowed input file.
 */
const DISALLOWED_NAME = 'disallowed.txt';

/**
 Text of the allowed input: one IPv4 block and one IPv6 block.
 */
const ALLOWED_TEXT = '10.0.0.0/8\n2001:db8::/126\n';

/**
 Text of the disallowed input: a subtraction from each allowed block and the complete loopback space.
 */
const DISALLOWED_TEXT = '10.0.0.0/9\n127.0.0.0/8\n::1/128\n2001:db8::/127\n';

/**
 Value the command prints for that allowed and disallowed pair.
 */
const EXPECTED_OUTPUT = '10.128.0.0/9, 2001:db8::2/127\n';

/**
 For a kind of work this test does not bound.
 */
const ANY_NUMBER = Number.POSITIVE_INFINITY;

await describe({
  name: 'how much disk a generation of AllowedIPs takes',
  concurrency: 1,
  children: [
    it({
      name: 'reads the built command and both inputs once, changes nothing and starts no other program',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'disk-work-of-a-generation-', },);
        /**
         Home of the run, under the one name the kernel gives it.
         */
        const home = await realpath(scratch.path,);
        /**
         The small allowed input file.
         */
        const allowedPath = join(
          home,
          ALLOWED_NAME,
        );
        /**
         The small disallowed input file.
         */
        const disallowedPath = join(
          home,
          DISALLOWED_NAME,
        );
        await Promise.all([
          writeFile(
            allowedPath,
            ALLOWED_TEXT,
          ),
          writeFile(
            disallowedPath,
            DISALLOWED_TEXT,
          ),
        ],);
        /**
         Built command under the name the kernel gives it.
         */
        const command = await realpath(COMMAND_PATH,);

        /**
         What one generation may do to one path.

         @param path - path the command touched

         @returns the most allowed

         @example
         ```ts
         await allowed(allowedPath,);
         ```
         */
        async function allowed(path: string,): Promise<WorkAllowed> {
          // The built command and both input files are read whole once, and Node looks at each as often as its calls do.
          if ((path === command) || (path === allowedPath) || (path === disallowedPath)) {
            return {
              ...await readingEachFileOnce(path,),
              stats: ANY_NUMBER,
            };
          }
          // Every other look costs no bytes and belongs to Node's search for the command.
          return { stats: ANY_NUMBER, };
        }

        const run = await expectDiskWorkOfRunWithin({
          what: 'one generation of AllowedIPs from one small set of addresses',
          command: process.execPath,
          args: [
            command,
            '--allowed',
            allowedPath,
            '--disallowed',
            disallowedPath,
          ],
          env: {
            HOME: home,
            TMPDIR: home,
            PATH: '/usr/bin:/bin',
            MONOCHROMATIC_LOG_FILE: 'off',
          },
          cwd: home,
          folders: [
            home,
            BUILD_FOLDER,
          ],
          allowed,
          mustOpen: [
            command,
            allowedPath,
            disallowedPath,
          ],
          programs: [],
        },);
        // A command that did not generate the value would read too little to prove the job ran.
        expect(run.outputText,).toBe(EXPECTED_OUTPUT,);
        // The complete loopback space is disallowed, so the command says nothing on standard error.
        expect(run.errorText,).toBe('',);
      },
      timeout: 300_000,
    },),
  ],
},);
