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
 The word that says the driver has not yet started a stand-in `mvm push` the case could find.
 */
const NO_PUSH_STARTED: unique symbol = Symbol('no stand-in mvm push process was found under the DRIVER',);

/**
 The word that says no failure was caught while the stand-in was given its window to end.
 */
const NO_FAILURE: unique symbol = Symbol('no failure was caught while waiting for PUSH_GONE',);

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
      .split(' ',)
      .filter(function isANumber(word: string,): boolean {
        return word !== '';
      },)
      .map(Number,);
  }
  catch (error) {
    return Error.isError(error) ? [] : [];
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
  catch (error) {
    return Error.isError(error) ? '' : '';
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
        /**
         The driver's own end, owned however the case ends, so a failed assertion leaves no driver of this case running.
         */
        using _driverOwned: Disposable = {
          [Symbol.dispose](): void {
            if (isAlive({ pid: driverPid, },))
              process.kill(driverPid, 'SIGKILL',);
          },
        };
        /**
         The stand-in `mvm push` process the driver started, found below it while it waits in the middle of its push.
         */
        let pushPid: number | typeof NO_PUSH_STARTED = NO_PUSH_STARTED;
        await until({
          condition() {
            const found = descendantsOf({ pid: driverPid, },)
              .find(function isThePush(pid: number,): boolean {
                const commandLine = commandLineOf({ pid, },);
                return commandLine.includes(join(
                  machine.directory,
                  'path',
                  'mvm',
                ),)
                  && commandLine.includes(' push ',);
              },);
            if (found !== undefined)
              pushPid = found;
            return pushPid !== NO_PUSH_STARTED;
          },
          description: 'the driver to start the stand-in mvm push',
          windowMilliseconds: PUSH_START_WINDOW_MILLISECONDS,
        },);
        if ((typeof pushPid) === 'symbol')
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
            reject(Error.isError(error) ? error : new Error(String(error,)));
          },);
        },);
        process.kill(driverPid, 'SIGKILL',);
        await ended;
        /**
         What the first window read before any cleanup wait, kept to fail the case with its own sentence.
         */
        let failure: Error | typeof NO_FAILURE = NO_FAILURE;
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
          failure = Error.isError(error) ? error : new Error(String(error,));
        }
        if (failure !== NO_FAILURE) {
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
      },
      timeout: 30_000,
    },),
  ],
},);
