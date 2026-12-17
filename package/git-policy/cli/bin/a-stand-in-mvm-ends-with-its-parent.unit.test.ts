/**
 Holds that a stand-in `mvm` of the folder machine ends when its parent driver is killed while it pushes.

 What:  the case starts a driver of its own that asks `runRequiredStepCommand` for an `mvm push` against the folder
        stand-in, with a delay in the stand-in's `push` so the kill lands in the middle of that work. Once the stand-in's
        process is listed below the driver, the case kills the driver by the number its own `spawn` gave back, and reads
        that the stand-in's process is gone inside a window shorter than its delay.
 Why:   a stand-in that outlived its test held its folder open and appeared in later listings (issue 7012). A driver's
        step command gives its child a standard-input pipe whose writing end the driver holds open, and the stand-in exits
        when that pipe reports its end; this case kills the driver rather than signalling the stand-in, which no command of
        the case started, and the delay leaves the stand-in alive in the middle of `push` so the reading can tell a
        stand-in that ends with its parent from one that only outlives it by finishing its work.
 */
import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import {
  existsSync,
  readFileSync,
} from 'node:fs';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { createGateScratchDirectory, } from './stand-in-gate-programs-for-tests.ts';
import {
  createMvmFolderMachineStandIn,
  standInMvmPushDelayVariable,
} from './stand-in-mvm-that-runs-in-a-folder-for-tests.ts';
import { until, } from './until-a-test-condition-holds.ts';

/**
 The machine name this case's stand-in answers `hostname` with, which is no machine anywhere.
 */
const MACHINE = 'zh-r1';

/**
 Milliseconds the stand-in's `push` waits before it copies, so killing the driver lands in the middle of that work.
 */
const PUSH_DELAY_MILLISECONDS = 3_000;

/**
 Milliseconds the stand-in is given to disappear after the driver is killed, which is less than its delay.
 */
const PUSH_GONE_WINDOW_MILLISECONDS = 1_500;

/**
 Milliseconds the case waits for the stand-in to end by itself when it did not end with its parent, so the case leaves
 no process behind while it reports the failure.
 */
const PUSH_NATURAL_END_WINDOW_MILLISECONDS = 10_000;

/**
 Milliseconds the case gives the driver to start its stand-in `mvm push`.
 */
const PUSH_START_WINDOW_MILLISECONDS = 10_000;

/**
 The program the case starts as the driver: one required step pushes a file into the folder machine's shared folder.

 It names the step module by URL and reads its arguments from the case's variables, so it never depends on the folder it
 started in.
 */
const DRIVER_PROGRAM = `
const { runRequiredStepCommand } = await import(process.env.STEP_MODULE_URL)
await runRequiredStepCommand({
  logDirectory: process.env.LOG_DIR,
  program: 'mvm',
  argumentWords: ['--backend', 'libvirt', 'push', 'zh-r1', process.env.FROM_FILE, '/shared/from'],
  log: 'push.log',
  timeoutMilliseconds: 60_000,
})
`;

/**
 The process numbers directly below a process, as its own task folder lists them.

 @param pid - the parent process number

 @returns the children's process numbers, empty when the process cannot be read
 */
function childrenOf({ pid, }: { readonly pid: number; },): readonly number[] {
  try {
    return readFileSync(
      `/proc/${String(pid,)}/task/${String(pid,)}/children`,
      'utf8',
    )
      .trim()
      .split(/\s+/u,)
      .filter(function isANumber(word: string,): boolean {
        return word !== '';
      },)
      .map(Number,);
  }
  catch {
    return [];
  }
}

/**
 The command line of one process, joined with spaces.

 @param pid - the process number

 @returns the command line, empty when the process cannot be read
 */
function commandLineOf({ pid, }: { readonly pid: number; },): string {
  try {
    return readFileSync(
      `/proc/${String(pid,)}/cmdline`,
      'utf8',
    )
      .split('\0',)
      .join(' ',);
  }
  catch {
    return '';
  }
}

/**
 Every process below a process, breadth first.

 @param pid - the process whose descendants are read

 @returns the descendants' process numbers
 */
function descendantsOf({ pid, }: { readonly pid: number; },): readonly number[] {
  const found: number[] = [];
  const queue: number[] = [...childrenOf({ pid, },),];
  while (queue.length > 0) {
    const next = queue.shift();
    if (next === undefined)
      break;
    found.push(next,);
    for (const child of childrenOf({ pid: next, },))
      queue.push(child,);
  }
  return found;
}

/**
 Whether a process is still in the process table.

 @param pid - the process number

 @returns whether `/proc` still holds that process
 */
function isAlive({ pid, }: { readonly pid: number; },): boolean {
  return existsSync(`/proc/${String(pid,)}`,);
}

await describe({
  name: 'a stand-in mvm that runs in a folder',
  children: [
    it({
      name: 'ends when its parent is killed in the middle of its push',
      fn: async () => {
        await using scratch = await createGateScratchDirectory({ prefix: 'stand-in-mvm-ends-with-parent-', },);
        await using machine = await createMvmFolderMachineStandIn({
          machineName: MACHINE,
          sharedFolder: join(
            scratch.path,
            'machine-shared',
          ),
        },);
        /**
         The folder the driver keeps the push's log in.
         */
        const logDir = join(
          scratch.path,
          'logs',
        );
        await mkdir(
          logDir,
          { recursive: true, },
        );
        /**
         The file the driver asks the stand-in `mvm push` to push.
         */
        const fromFile = join(
          scratch.path,
          'from.txt',
        );
        await writeFile(
          fromFile,
          'the file this stand-in pushes\n',
        );
        /**
         The driver, started in a process group of its own so killing its number reaches it alone.
         */
        const driver: ChildProcess = spawn(
          process.execPath,
          [
            '--input-type=module-typescript',
            '--eval',
            DRIVER_PROGRAM,
          ],
          {
            cwd: machine.directory,
            detached: true,
            stdio: 'ignore',
            env: {
              ...machine.environment,
              STEP_MODULE_URL: `file://${join(
                import.meta.dirname,
                'mvm-guest-step-command.ts',
              )}`,
              LOG_DIR: logDir,
              FROM_FILE: fromFile,
              [standInMvmPushDelayVariable]: String(PUSH_DELAY_MILLISECONDS,),
            } as NodeJS.ProcessEnv,
          },
        );
        /**
         The driver's process number, which the case's own `spawn` answered and which is the only process this case sends
         a signal to.
         */
        const { pid: driverPid, } = driver;
        if (driverPid === undefined)
          throw new Error('the driver started without a process number',);
        try {
          /**
           The stand-in `mvm push` process the driver started, found below it while it waits in the middle of its push.
           */
          let pushPid: number | undefined;
          await until({
            condition() {
              pushPid = descendantsOf({ pid: driverPid, },)
                .find(function isThePush(pid: number,): boolean {
                  const commandLine = commandLineOf({ pid, },);
                  return commandLine.includes(join(
                    machine.directory,
                    'path',
                    'mvm',
                  ),)
                    && commandLine.includes(' push ',);
                },);
              return pushPid !== undefined;
            },
            description: 'the driver to start the stand-in mvm push',
            windowMilliseconds: PUSH_START_WINDOW_MILLISECONDS,
          },);
          if (pushPid === undefined)
            throw new Error('the driver started no stand-in mvm push',);
          /**
           The stand-in's process number, held as a non-optional value so the closures below read it without a check.
           */
          const pushProcessPid: number = pushPid;
          /**
           The driver's own end, taken before the signal so its exit is never missed.
           */
          const ended = new Promise<void>(function waitForDriverEnd(resolve, reject) {
            driver.once('exit', function exited() {
              resolve();
            },);
            driver.once('error', function refused(error: unknown) {
              reject(error instanceof Error ? error : new Error(String(error,)));
            },);
          },);
          process.kill(driverPid, 'SIGKILL',);
          await ended;
          /**
           What the first window read before any cleanup wait, kept to fail the case with its own sentence.
           */
          let failure: unknown;
          try {
            await until({
              condition() {
                return !isAlive({ pid: pushProcessPid, },);
              },
              description: 'the stand-in mvm push to end after its parent was killed',
              windowMilliseconds: PUSH_GONE_WINDOW_MILLISECONDS,
            },);
          }
          catch (error) {
            failure = error;
          }
          if (failure !== undefined) {
            // Let a stand-in that did not end with its parent finish its own delay, so this failing case leaves no
            // process behind while the failure is reported.
            await until({
              condition() {
                return !isAlive({ pid: pushProcessPid, },);
              },
              description: 'the stand-in mvm push to end by itself after its delay',
              windowMilliseconds: PUSH_NATURAL_END_WINDOW_MILLISECONDS,
            },);
            throw failure;
          }
          expect(isAlive({ pid: pushProcessPid, },),).toBe(false,);
        }
        finally {
          // The driver is the process this case started, and killing it twice is harmless.
          if (isAlive({ pid: driverPid, },))
            process.kill(driverPid, 'SIGKILL',);
        }
      },
      timeout: 30_000,
    },),
  ],
},);
