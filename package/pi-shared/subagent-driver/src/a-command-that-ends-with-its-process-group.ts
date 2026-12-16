/**
 Runs one command in a process group of its own and ends that whole group when the command runs past its bound.

 A wait that ends at its deadline must leave no process behind, and a command such as `git fetch` can start children of its own:
 ending only the process it started leaves those children running. So the command leads a new process group, and its bound kills
 that group.

 @module
 */

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import { errorCodeOf, } from './error-code-of.ts';
import {
  COMMAND_OUTPUT_BYTES,
  type CommandOutput,
} from './run-command.ts';

/**
 Ends a command's whole process group.

 @param child - the command, which is the leader of its own process group

 @example
 ```ts
 endItsProcessGroup({ child, });
 ```
 */
function endItsProcessGroup({ child, }: { readonly child: ChildProcess },): void {
  if (child.pid === undefined) {
    return;
  }
  try {
    process.kill(
      -child.pid,
      'SIGKILL',
    );
  }
  catch (_error: unknown) {
    // The group is gone already, which is the state a bound that ran twice or a command that ended first leaves.
  }
}

/**
 Collects one stream of a command into its buffer, counting every byte toward the output bound and ending the command's process
 group when the command prints more than this runner keeps.

 @param stream - the stream whose bytes are collected

 @param target - where the bytes are kept

 @param observed - the readings that keep the output bound

 @param child - the command, whose group is ended when the output bound is passed

 @example
 ```ts
 collectStream({ stream: child.stdout, target: printed.stdout, observed, child });
 ```
 */
function collectStream({
  stream,
  target,
  observed,
  child,
}: {
  readonly stream: NodeJS.ReadableStream;
  readonly target: Buffer[];
  readonly observed: {
    printedBytes: number;
    tooMuchOutput: boolean;
    timedOut: boolean;
  };
  readonly child: ChildProcess;
},): void {
  stream?.on(
    'data',
    function keep(chunk: Buffer,) {
      observed.printedBytes += chunk.length;
      if (observed.printedBytes > COMMAND_OUTPUT_BYTES) {
        observed.tooMuchOutput = true;
        endItsProcessGroup({ child, });
        return;
      }
      target.push(chunk,);
    },
  );
}

/**
 Runs a command in a process group of its own, bounded by a timeout, and ends the whole group at that bound.

 @param command - the program, found on `PATH`

 @param words - its arguments, each kept whole

 @param timeoutMilliseconds - how long it may take before its whole process group is killed

 @param folder - the folder it runs in, which is this process's own when it names none

 @param environment - variables to add to the environment it inherits

 @returns what it printed and how it ended

 @example
 ```ts
 const answered = await runCommandEndingWithItsProcessGroup({ command: 'git', words: ['fetch', 'origin',], timeoutMilliseconds: 500, },);
 ```
 */
export async function runCommandEndingWithItsProcessGroup({
  command,
  words,
  timeoutMilliseconds,
  folder,
  environment,
}: {
  readonly command: string;
  readonly words: readonly string[];
  readonly timeoutMilliseconds: number;
  readonly folder?: string;
  readonly environment?: Readonly<Record<string, string>>;
},): Promise<CommandOutput> {
  /**
   The command, leading its own process group.
   */
  const child = spawn(
    command,
    [...words,],
    {
      detached: true,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      ...((folder === undefined) ? {} : { cwd: folder, }),
      ...((environment === undefined) ? {} : { env: {
        ...process.env,
        ...environment,
      }, }),
    },
  );
  /**
   What each stream printed, in the order it came.
   */
  const printed = {
    stdout: [] as Buffer[],
    stderr: [] as Buffer[],
  };
  /**
   The readings this runner keeps of the command: how many bytes both streams printed, whether that was more than it keeps, and
   whether the bound is what ended the command.
   */
  const observed = {
    printedBytes: 0,
    tooMuchOutput: false,
    timedOut: false,
  };
  /**
   The command's standard output stream, which this runner always asks for.
   */
  const stdoutStream = child.stdout;
  if (stdoutStream !== null) {
    collectStream({
      stream: stdoutStream,
      target: printed.stdout,
      observed,
      child,
    },);
  }
  /**
   The command's standard error stream, which this runner always asks for.
   */
  const stderrStream = child.stderr;
  if (stderrStream !== null) {
    collectStream({
      stream: stderrStream,
      target: printed.stderr,
      observed,
      child,
    },);
  }
  /**
   The timer that ends the command's group at its bound.
   */
  const timer = setTimeout(
    function endAtBound() {
      observed.timedOut = true;
      endItsProcessGroup({ child, });
    },
    timeoutMilliseconds,
  );
  try {
    /**
     What the command reported when it closed, which is its status or the signal that ended it.
     */
    const closed: readonly unknown[] = await once(
      child,
      'close',
    );
    clearTimeout(timer,);
    /**
     What the command printed.
     */
    const stdout = Buffer.concat(printed.stdout,)
      .toString('utf8',);
    /**
     What it complained about.
     */
    const stderr = Buffer.concat(printed.stderr,)
      .toString('utf8',);
    if (observed.timedOut) {
      return {
        status: -1,
        stdout,
        stderr,
        problem: `the command ran past its bound of ${String(timeoutMilliseconds,)} ms, so its process group was killed`,
        killedByItsOwnBound: true,
        signal: 'SIGKILL',
      };
    }
    if (observed.tooMuchOutput) {
      return {
        status: -1,
        stdout,
        stderr,
        problem: `the command printed more than ${String(COMMAND_OUTPUT_BYTES,)} bytes, so it was killed`,
      };
    }
    /**
     The status the command exited with, or nothing when a signal ended it.
     */
    const [status,] = closed;
    if (status === 0) {
      return {
        status: 0,
        stdout,
        stderr,
      };
    }
    if ((typeof status) === 'number') {
      return {
        status,
        stdout,
        stderr,
      };
    }
    /**
     The signal that ended the command.
     */
    const [, signal,] = closed;
    return {
      status: -1,
      stdout,
      stderr,
      problem: `the command ended with signal ${String(signal,)}, and nothing in it had failed`,
      ...(((typeof signal) === 'string') ? { signal, } : {}),
    };
  }
  catch (error) {
    clearTimeout(timer,);
    endItsProcessGroup({ child, });
    /**
     The code the caught value carries.
     */
    const code = errorCodeOf(error,);
    return {
      status: -1,
      stdout: '',
      stderr: '',
      problem: `the command could not be started${(code === '') ? '' : ` (${code})`}: ${String(error,)}`,
    };
  }
}
