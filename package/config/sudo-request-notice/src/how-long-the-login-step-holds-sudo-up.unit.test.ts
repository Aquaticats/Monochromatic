/**
 How long the line of `config/pam-auth-line.txt` holds sudo up: it starts the notice in the background, so sudo asks
 its question without waiting for Node, for the notification library or for the desktop.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { startRecordingService, } from '@monochromatic-dev/desktop-notification-core/ts/recording-service-fixture.ts';
import { buildRecordingService, } from '@monochromatic-dev/desktop-notification-core/ts/rust-programs-fixture.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { expectWithinTimesOfControl, } from '@monochromatic-dev/test-harness-core/ts/time-against-control-with-report.ts';

import {
  environmentOfTheNotice,
  installedNotice,
} from './an-installed-notice-fixture.ts';

/**
 Why the test is passed over elsewhere.
 */
const LINUX_ONLY = process.platform === 'linux' ? false : 'the login step is PAM, which is Linux here';

/**
 Delay of a desktop that does not answer while the test runs: ten minutes.
 */
const NEVER_MILLISECONDS = 600_000;

/**
 Most of a start of Node that the login step may take.

 The step is one start of a shell and one of `setsid`. Were it to wait for the notice, it would take a whole start of
 Node and the wait for the desktop on top. Measured on 2026-12-25, middle of 15 turns: 2.4 ms against 19.7 ms.
 */
const MOST_OF_A_NODE_START = 0.5;

/**
 Folder the line names, where an install puts the program.
 */
const INSTALL_FOLDER = '/usr/local/lib/sudo-request-notice';

/**
 Reads what the login step runs out of its line, with the program of a test in place of the installed one.

 @param program - the program of the test

 @returns the words of the command

 @throws when the line has no command in brackets
 */
async function loginStep(program: string,): Promise<readonly string[]> {
  /**
   The line, as the README has a person add it.
   */
  const line = await readFile(
    join(
      import.meta.dirname,
      '..',
      'config',
      'pam-auth-line.txt',
    ),
    'utf8',
  );
  /**
   PAM reads what stands in brackets as one word.
   */
  const [before = '', script = '',] = line.slice(line.indexOf('/',),)
    .trimEnd()
    .slice(
    0,
    -1,
    )
    .split(' [',);
  if (!script.includes(INSTALL_FOLDER,))
    throw new Error(`the line names no installed program: ${line}`,);
  return [
    ...before.split(' ',),
    script.replace(
      `${INSTALL_FOLDER}/show-sudo-request.mjs`,
      program,
    ),
  ];
}

/**
 Runs a command to its end.

 @param words - the command

 @param env - its environment

 @returns milliseconds it took
 */
async function timed({
  words: [command = '', ...args],
  env,
}: {
  readonly words: readonly string[];
  readonly env: Record<string, string>;
},): Promise<number> {
  /**
   When it was started.
   */
  const began = performance.now();
  /**
   The running command.
   */
  const child = spawn(
    command,
    args,
    {
      env,
      stdio: 'ignore',
    },
  );
  /**
   How it ended.
   */
  const ending: readonly unknown[] = await once(
    child,
    'exit',
  );
    /**
     The code alone.
     */
  const [status,] = ending;
  expect(status,).toBe(0,);
  return performance.now() - began;
}

await describe({
  name: 'how long the login step holds sudo up',
  children: [
    it({
      name: 'ends long before Node could have started, also while the desktop does not answer',
      skip: LINUX_ONLY,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'sudo-login-step-', },);
        await using service = await startRecordingService({
          program: await buildRecordingService(),
          args: [
            '--delay-milliseconds',
            String(NEVER_MILLISECONDS,),
          ],
        },);
        /**
         Variables of both commands.
         */
        const env = await environmentOfTheNotice({
          folder: folder.path,
          address: service.address,
        },);
        /**
         What sudo waits for.
         */
        const step = await loginStep(await installedNotice(folder.path,),);
        await expectWithinTimesOfControl({
          what: 'the login step sudo waits for',
          mostTimes: MOST_OF_A_NODE_START,
          subject: async function takeTheStep(): Promise<number> {
            return await timed({
              words: step,
              env,
            },);
          },
          control: async function startNode(): Promise<number> {
            return await timed({
              words: [
                process.execPath,
                '--eval',
                '0',
              ],
              env,
            },);
          },
        },);
      },
      timeout: 120_000,
    },),
  ],
},);
