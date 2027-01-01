/**
 Runs a command under `strace` and counts what it did to the files under named folders, and the programs it started.

 A fast drive hides disk work, so a test counts it instead of timing it.
 Every thread and every program the command starts is followed.
 A run that cannot be counted is an error and never an empty count.

 What the count cannot see: the reads of a file that is mapped into memory (the mapping is counted),
 among them the program's own file and its libraries, which the kernel pages in without any call;
 the work of a program the command only asks another, already running program to do;
 and work sent through an `io_uring` ring other than the ones refused here.
 A path given relative to a folder the program changed to is placed under the folder the command started in.

 Node-only and for tests, so the package entry does not export it;
 import it by its own subpath, `@monochromatic-dev/test-harness-core/ts/count-disk-work-of-a-run.ts`.

 @module
 */

import type {
  DiskWork,
  WorkOnAPath,
} from '@monochromatic-dev/test-harness-core-expect/ts';
import {
  type ChildProcess,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  readdir,
  readFile,
  realpath,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  addThread,
  CannotCountDiskWorkError,
  type Tally,
} from './count-disk-work-in-a-trace.ts';
import { FOLLOWED_CALLS, } from './disk-work-of-system-calls.data.ts';
import { usingTempDirectory, } from './scratch-root.ts';

// The line reader and the folding of one thread's trace are exported so that tests of the built files reach them.
export {
  addThread,
  CannotCountDiskWorkError,
  type Tally,
} from './count-disk-work-in-a-trace.ts';
export {
  NOT_A_CALL,
  NO_PATH,
  pathOfDescriptor,
  textOfEscaped,
  textOfQuoted,
  tracedCallOfLine,
  UnreadableTraceLineError,
} from './read-one-line-of-strace.ts';

/**
 What `indexOf` answers for a program that did not start.
 */
const NOT_STARTED = -1;

/**
 Longest one counted run may take before it is killed, so that a program that hangs fails its test.
 */
const HANG_BOUND_MS = 300_000;

//region Running

/**
 Waits for `strace` to end, killing its group when it outlasts its time.

 @param child - the started `strace`, leader of a group of its own

 @param heard - standard error so far, read when it did not start

 @param deadlineMs - longest the run may take before it is killed

 @returns its exit status, `null` when a signal ended it

 @throws {@link CannotCountDiskWorkError} when `strace` could not be started

 @example
 ```ts
 await statusOfTracer({ child, heard, deadlineMs, });
 ```
 */
async function statusOfTracer(
  {
    child,
    heard,
    deadlineMs,
  }: {
    readonly child: Readonly<ChildProcess>;
    readonly heard: { readonly errorText: string; };
    readonly deadlineMs: number;
  },
): Promise<unknown> {
  /**
   Ends the group of a run that hangs, and is disarmed however this function is left.
   */
  using _hangTimer = setTimeout(
    function killHungRun(): void {
      if (child.pid !== undefined) {
        process.kill(
          -child.pid,
          'SIGKILL',
        );
      }
    },
    deadlineMs,
  );
  try {
    /**
     What `close` carried: the exit status, then the signal.
     */
    const ending: readonly unknown[] = await once(
      child,
      'close',
    );
    return ending[0];
  }
  catch (error) {
    throw new CannotCountDiskWorkError({
      reason: `strace could not be started: ${String(error,)}`,
      errorText: heard.errorText,
    },);
  }
}

/**
 What one counted run is told.
 */
export type CountedRunRequest = {
  /**
   Program to start, by its absolute path, so that its own start is told apart from the programs it starts.
   */
  readonly command: string;

  /**
   Arguments of the program.
   */
  readonly args?: readonly string[];

  /**
   Text written to standard input, which is then closed.
   */
  readonly input?: string;

  /**
   Whole environment of the program; `strace` is looked for on its `PATH`.
   */
  readonly env: Readonly<NodeJS.ProcessEnv>;

  /**
   Folder the program starts in.
   */
  readonly cwd: string;

  /**
   Folders whose files are counted.
   */
  readonly folders: readonly string[];

  /**
   Exit status the program ends with when it did its job.
   */
  readonly expectedStatus?: number;

  /**
   Longest the run may take before it is killed.
   */
  readonly deadlineMs?: number;
};

/**
 A counted run: what it did and what it wrote.
 */
export type CountedRun = DiskWork & {
  readonly outputText: string;
  readonly errorText: string;
};

/**
 Runs a command under `strace` and counts its work on the files under the folders, and the programs it started.

 @param command - program to start, by its absolute path

 @param args - its arguments

 @param input - its standard input

 @param env - its whole environment

 @param cwd - folder it starts in

 @param folders - folders whose files are counted

 @param expectedStatus - status it ends with when it did its job

 @param deadlineMs - longest the run may take before it is killed

 @returns the counts, the programs it started besides itself, and both its output streams

 @throws {@link CannotCountDiskWorkError} when `strace` is missing or refused, the run hangs or ends otherwise,
 its own start is not in the trace, or it used a ring that hides work

 @throws UnreadableTraceLineError when a line of the trace cannot be read

 @example
 ```ts
 const run = await countDiskWork({ command: '/usr/bin/cat', args: [file,], env, cwd, folders: [folder,], });
 ```
 */
export async function countDiskWork(
  {
    command,
    args = [],
    input = '',
    env,
    cwd,
    folders,
    expectedStatus = 0,
    deadlineMs = HANG_BOUND_MS,
  }: CountedRunRequest,
): Promise<CountedRun> {
  /**
   The named folders as the kernel names them.
   */
  const real = await Promise.all(folders.map(async function asTheKernelNames(folder: string,): Promise<string> {
    return await realpath(folder,);
  },),);
  /**
   Folder of the trace files, one for each thread.
   */
  await using traces = await usingTempDirectory({ prefix: 'disk-work-trace-', },);
  /**
   Start of each trace file's name, which `strace` follows with the thread's number.
   */
  const tracePrefix = join(
    traces.path,
    'thread',
  );
  /**
   `strace` running the command, leading a group of its own so a hang ends with everything it started.
   */
  const child = spawn(
    'strace',
    [
      '--follow-forks',
      '--output-separately',
      '--decode-fds=path',
      '--quiet=all',
      '--string-limit=0',
      `--trace=${FOLLOWED_CALLS}`,
      `--output=${tracePrefix}`,
      command,
      ...args,
    ],
    {
      cwd,
      env: {
        ...env,
        UV_USE_IO_URING: '0',
      },
      detached: true,
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Both output streams as they grow.
   */
  const heard = {
    outputText: '',
    errorText: '',
  };
  /**
   The three streams of the started `strace`.
   */
  const {
    stdin,
    stdout,
    stderr,
  } = child;
  stdout.setEncoding('utf8',);
  stdout.on(
    'data',
    function hearOutput(chunk: string,): void {
      heard.outputText += chunk;
    },
  );
  stderr.setEncoding('utf8',);
  stderr.on(
    'data',
    function hearErrors(chunk: string,): void {
      heard.errorText += chunk;
    },
  );
  stdin.on(
    'error',
    function noteClosedInput(error: Readonly<Error>,): void {
      heard.errorText += `standard input closed early: ${error.message}\n`;
    },
  );
  stdin.end(input,);
  /**
   Exit status of the run.
   */
  const status = await statusOfTracer({
    child,
    heard,
    deadlineMs,
  },);
  if (status !== expectedStatus) {
    throw new CannotCountDiskWorkError({
      reason: `strace running ${command} ended with status ${String(status,)}, not ${String(expectedStatus,)}`,
      errorText: heard.errorText,
    },);
  }
  /**
   Counts of the run.
   */
  const tally: Tally = {
    paths: new Map(),
    programs: [],
  };
  for (const name of await readdir(traces.path,)) {
    addThread({
      // oxlint-disable-next-line no-await-in-loop -- one thread's trace at a time keeps one of them in memory
      text: await readFile(
        join(
          traces.path,
          name,
        ),
        'utf8',
      ),
      tally,
      placing: {
        folders: real,
        startFolder: cwd,
      },
      errorText: heard.errorText,
    },);
  }
  /**
   Where the command's own start stands among the programs.
   */
  const own = tally.programs
    .indexOf(command,);
  if (own === NOT_STARTED) {
    throw new CannotCountDiskWorkError({
      reason: `the trace does not show ${command} starting, so it saw nothing of the run`,
      errorText: heard.errorText,
    },);
  }
  /**
   What was counted.
   */
  const {
    paths,
    programs,
  } = tally;
  return {
    paths: paths as ReadonlyMap<string, WorkOnAPath>,
    programs: programs.toSpliced(
      own,
      1,
    ),
    outputText: heard.outputText,
    errorText: heard.errorText,
  };
}

//endregion Running
