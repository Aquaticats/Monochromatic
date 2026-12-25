/**
 How long a program takes from its start to what a caller waits for, for tests that time one against another.

 Node-only, so it is not re-exported from `index.ts`; import it by its own subpath,
 `@monochromatic-dev/test-harness-core/time-a-program-run` (built) or
 `@monochromatic-dev/test-harness-core/ts/time-a-program-run.ts` (source).

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { readFile, } from 'node:fs/promises';

/**
 Longest one run may take before it is killed, so a program that hangs fails its test.

 Far above any turn of a program these tests time: the slowest one measured was 3.6 s,
 the `mvm` MCP server starting on 2026-12-24 with the computer at a load of 90 on 30 threads.
 */
const HANG_BOUND_MS = 60_000;

/**
 Logger for what a timed run tolerates.
 */
const loggerForTimedRuns = tagged({ tag: 'timed-program-run', },);

/**
 Processor clock ticks in a second, the unit `/proc/<pid>/stat` counts a process's user and system time in.
 Linux calls it USER_HZ, which `getconf CLK_TCK` answers as 100 on this machine.
 */
const CLOCK_TICKS_PER_SECOND = 100;

/**
 Milliseconds in a second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Thrown when a timed run ends with a failure, hangs, or ends without what the caller waited for,
 which would make its time mean nothing.
 */
export class TimedProgramRunError extends Error {
  /**
   Builds the error naming the command, what went wrong and what the program said.

   @param command - command that ran

   @param args - arguments it was given

   @param reason - what went wrong

   @param errorText - what the program wrote to standard error
   */
  constructor(
    {
      command,
      args,
      reason,
      errorText,
    }: {
      readonly command: string;
      readonly args: readonly string[];
      readonly reason: string;
      readonly errorText: string;
    },
  ) {
    super(`timed run of ${command} ${JSON.stringify(args,)} ${reason}; standard error: ${JSON.stringify(errorText,)}`,);
    this.name = 'TimedProgramRunError';
  }
}

/**
 What one timed run is told.
 */
export type TimedProgramRunRequest = {
  /**
   Program to start, by its own path, so its `#!` line starts it as it would a person or a host.
   */
  readonly command: string;

  /**
   Arguments of the program.
   */
  readonly args?: readonly string[];

  /**
   Text written to standard input.
   */
  readonly input?: string;

  /**
   Lines of standard output the caller waits for: the clock stops when the last of them has arrived,
   and only then is standard input closed.
   Without it the clock stops when the process has ended and its output is read,
   and standard input is closed at once.
   */
  readonly answerLines?: number;

  /**
   Whole environment of the process, so none of this process's credentials reach it.
   */
  readonly env: Readonly<NodeJS.ProcessEnv>;

  /**
   Folder the process works in.
   */
  readonly cwd: string;

  /**
   Longest the run may take before it is killed.
   */
  readonly deadlineMs?: number;
};

/**
 What one timed run came to.
 */
export type TimedProgramRun = {
  /**
   Milliseconds from the start of the process to the last awaited line, or to the end of the process.
   */
  readonly elapsedMs: number;

  /**
   Milliseconds of processor time the process had used when the last awaited line had arrived,
   counting every thread it ever had, including one that has ended.
   Present only for a run that waits for lines, on a system with `/proc/<pid>/stat`, as Linux.
   Other work on the computer stretches this far less than it stretches the time on the clock,
   and it holds no time the process spent waiting.
   */
  readonly processorMs?: number;

  /**
   Everything on standard output.
   */
  readonly outputText: string;

  /**
   Everything on standard error.
   */
  readonly errorText: string;
};

/**
 Lines a text holds, counting each line ending.

 @param text - text to count in

 @returns count of line endings

 @example
 ```ts
 lineEndingsIn('a\nb\n',); // 2
 ```
 */
function lineEndingsIn(text: string,): number {
  /**
   Line endings seen so far.
   */
  const seen = { count: 0, };
  for (const character of text) {
    if (character === '\n')
      seen.count += 1;
  }
  return seen.count;
}

/**
 Arms the kill of a process group, and disarms it when the scope ends.

 @param pid - process that leads the group

 @param deadlineMs - longest the group may live

 @returns the disposable bound, whose `hasKilled` says whether it struck

 @example
 ```ts
 using bound = killGroupAtDeadline({ pid, deadlineMs: 1000, });
 ```
 */
function killGroupAtDeadline(
  {
    pid,
    deadlineMs,
  }: {
    readonly pid: number;
    readonly deadlineMs: number;
  },
): Disposable & { readonly hasKilled: () => boolean; } {
  /**
   Whether the deadline passed.
   */
  const struck = { yes: false, };
  /**
   Kills the group at the deadline.
   */
  const timer = setTimeout(
    function killHungRun(): void {
      struck.yes = true;
      process.kill(
        -pid,
        'SIGKILL',
      );
    },
    deadlineMs,
  );
  return {
    hasKilled: function hasKilled(): boolean {
      return struck.yes;
    },
    [Symbol.dispose]: function disarm(): void {
      clearTimeout(timer,);
    },
  };
}

/**
 What a running program has written so far, and when the awaited lines arrived.
 */
type Heard = {
  outputText: string;
  errorText: string;
  answeredAfterMs?: number;
};

/**
 Reads what a process has used of the processor, from the whole process's own counts.

 `/proc/<pid>/stat` counts user and system time across every thread the process ever had, including one that ended,
 which is the scope of `process.cpuUsage()`; summing the live threads' `schedstat` would miss a thread that ended.

 @param pid - process that is still running

 @returns the process's processor time, or nothing where the system keeps no such count

 @example
 ```ts
 const { processorMs, } = await processorTimeOf(child.pid,);
 ```
 */
async function processorTimeOf(pid: number,): Promise<{ readonly processorMs?: number; }> {
  try {
    /**
     One line of fields, whose process name in parentheses may hold spaces.
     */
    const stat = await readFile(`/proc/${String(pid,)}/stat`, 'utf8',);
    /**
     Fields after the closing parenthesis of the process name, starting at the state field.
     */
    const fields = stat.slice(stat.lastIndexOf(')',) + 2,).split(' ',);
    /**
     Ticks of user time, field 14, and system time, field 15, at indexes 11 and 12 after the state field.
     */
    const ticks = Number(fields[11],) + Number(fields[12],);
    return { processorMs: ticks * MILLISECONDS_PER_SECOND / CLOCK_TICKS_PER_SECOND, };
  }
  catch (error: unknown) {
    // A system without this count still times a run by the clock; a caller that needs the count refuses.
    loggerForTimedRuns.debug(`no processor time for process ${String(pid,)}: ${String(error,)}`,);
    return {};
  }
}

/**
 Starts a program, gives it its input and times it.

 @param command - program to start

 @param args - its arguments

 @param input - text written to standard input

 @param answerLines - lines of standard output that stop the clock

 @param env - whole environment of the process

 @param cwd - folder it works in

 @param deadlineMs - longest the run may take before it is killed

 @returns time, processor time for a run that waits for lines, and both output streams

 @throws {@link TimedProgramRunError} when the program fails to start, ends with a failure status or by a signal,
 hangs, or ends before the awaited lines arrived

 @example
 ```ts
 const run = await timeAProgramRun({ command: '/usr/bin/true', env: {}, cwd: '/', });
 ```
 */
export async function timeAProgramRun(
  {
    command,
    args = [],
    input = '',
    answerLines,
    env,
    cwd,
    deadlineMs = HANG_BOUND_MS,
  }: TimedProgramRunRequest,
): Promise<TimedProgramRun> {
  /**
   When the process started.
   */
  const startedAt = performance.now();
  /**
   The process under time, leading a group of its own so a hang ends with everything it started.
   */
  const child = spawn(
    command,
    [...args,],
    {
      cwd,
      env: { ...env, },
      detached: true,
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Its output so far and when the awaited lines arrived.
   */
  const heard: Heard = {
    outputText: '',
    errorText: '',
  };
  /**
   Resolves when the awaited lines have arrived.
   */
  const answered = Promise.withResolvers<boolean>();
  child.stdout
    .setEncoding('utf8',);
  child.stdout
    .on(
    'data',
    function hearOutput(chunk: string,): void {
      heard.outputText += chunk;
      if ((answerLines !== undefined)
        && (heard.answeredAfterMs === undefined)
        && (lineEndingsIn(heard.outputText,) >= answerLines)) {
        heard.answeredAfterMs = performance.now() - startedAt;
        answered.resolve(true,);
      }
    },
    );
  child.stderr
    .setEncoding('utf8',);
  child.stderr
    .on(
    'data',
    function hearErrors(chunk: string,): void {
      heard.errorText += chunk;
    },
    );
  // A program may end without reading its input, which breaks the pipe while it is still being written.
  child.stdin
    .on(
    'error',
    function noteClosedInput(error: Readonly<Error>,): void {
      heard.errorText += `standard input closed early: ${error.message}\n`;
    },
    );
  /**
   The failure of this run.

   @param reason - what went wrong

   @returns the error

   @example
   ```ts
   throw failure('did not start',);
   ```
   */
  function failure(reason: string,): TimedProgramRunError {
    return new TimedProgramRunError({
      command,
      args,
      reason,
      errorText: heard.errorText,
    },);
  }
  if (child.pid === undefined) {
    /**
     What `error` carried: why the process did not start.
     */
    const errorArguments: readonly unknown[] = await once(
      child,
      'error',
    );
    /**
     The error of the start.
     */
    const [error,] = errorArguments;
    throw failure(`did not start: ${String(error,)}`,);
  }
  /**
   Ends the group of a process that hangs, until this function is left.
   */
  using bound = killGroupAtDeadline({
    pid: child.pid,
    deadlineMs,
  },);
  /**
   The close of the process, listened for before its input is written.
   */
  const closed = once(
    child,
    'close',
  );
  child.stdin
    .write(input,);
  /**
   The process under time, known to have started.
   */
  const { pid, } = child;

  /**
   Processor time at the answer, read while the process still runs.

   @returns the reading, or nothing when the program ended without the awaited lines

   @example
   ```ts
   const usage = await usageAtTheAnswer();
   ```
   */
  async function usageAtTheAnswer(): Promise<{ readonly processorMs?: number; }> {
    await Promise.race([
      answered.promise,
      closed,
    ],);
    return (heard.answeredAfterMs === undefined) ? {} : await processorTimeOf(pid,);
  }
  /**
   What the process had used of the processor, for a run that waits for lines.
   */
  const usage = (answerLines === undefined) ? {} : await usageAtTheAnswer();
  child.stdin
    .end();
  /**
   What `close` carried: the exit status, or `null` with a signal's name.
   */
  const closeArguments: readonly unknown[] = await closed;
  /**
   Time of the whole run.
   */
  const endedAfterMs = performance.now() - startedAt;
  /**
   Exit status and signal.
   */
  const [code, signal,] = closeArguments;
  if (bound.hasKilled())
    throw failure(`was killed after ${String(deadlineMs,)} ms without ending`,);
  if (code !== 0)
    throw failure(`ended with status ${String(code,)} and signal ${String(signal,)}`,);
  if ((answerLines !== undefined) && (heard.answeredAfterMs === undefined))
    throw failure(`ended before it had written ${String(answerLines,)} lines`,);
  return {
    elapsedMs: heard.answeredAfterMs ?? endedAfterMs,
    outputText: heard.outputText,
    errorText: heard.errorText,
    ...usage,
  };
}
