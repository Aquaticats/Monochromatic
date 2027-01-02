/**
 Runs one command of the daily update with a time bound: its output goes to the journal, its tail is kept, and the whole
 process group is stopped when the bound passes.

 @module
 */

import {
  type ChildProcess,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';

import type { CommandOutcome, } from './daily-update-run.ts';
import type { UpdateCommand, } from './daily-update-plan.ts';

/**
 How much of a command's output is kept for the notification, in characters.
 A notification shows a few lines; the journal has the full output.
 */
export const OUTPUT_TAIL_CHARACTERS = 1_500;

/**
 Keeps the last lines of output for a report, leaving out a line longer than the whole tail, such as a progress bar.

 @param text - output the command printed

 @returns the bounded tail

 @example
 ```ts
 reportTailOf('reason\nshort\n');
 ```
 */
export function reportTailOf(text: string,): string {
  /**
   Lines that can be shown whole within the tail bound.
   */
  const lines = text.replaceAll(
    '\r',
    '\n',
  )
    .split('\n',)
    .filter(function fitsInTail(line,) {
      return line.length <= OUTPUT_TAIL_CHARACTERS;
    },);
  return lines.join('\n',)
    .slice(-OUTPUT_TAIL_CHARACTERS,);
}

/**
 How much of a command's output is kept for reading it, in characters.

 A package manager's refusal of a resolution is a block of a few dozen lines that ends before the last lines of the
 command's own failure, so the tail a notification shows can lose the block's beginning; this buffer is sized for the
 block, and nothing reads it but the reader that looks for one.
 */
export const OUTPUT_SCAN_CHARACTERS = 64_000;

/**
 Milliseconds a stopped command gets to leave after the first signal before its process group is killed.
 A hung package manager answers a termination signal within seconds when it answers at all.
 */
export const KILL_GRACE_MS = 10_000;

/**
 Exit status reported for a command that could not be started, the shell convention for "command not found".
 */
export const START_FAILURE_EXIT_CODE = 127;

/**
 Exit status reported for a command that ended on a signal without an exit status of its own.
 */
export const SIGNAL_EXIT_CODE = 128;

/**
 Longest level word Pants logs between its brackets.
 */
const PANTS_LOG_LEVEL_CHARACTERS = 8;

/**
 One parsed Pants log line.
 */
type PantsLogLine = {
  /**
   Log level word between the brackets.
   */
  readonly level: string;
  /**
   Message text after the prefix.
   */
  readonly text: string;
};

/**
 Answer of {@link parsePantsLogLine} for a continuation line that carries no prefix.
 */
const NOT_A_PANTS_LOG_LINE: unique symbol = Symbol('the line has no Pants log prefix',);

/**
 Parses one line Pants logged with its clock and level prefix, when the line has one.

 @param line - one line of standard error

 @returns the level and text, or {@link NOT_A_PANTS_LOG_LINE} for a continuation line

 @example
 ```ts
 parsePantsLogLine('10:57:07.39 [INFO] held      node  reason',); // { level: 'INFO', text: 'held      node  reason' }
 ```
 */
function parsePantsLogLine(line: string,): PantsLogLine | typeof NOT_A_PANTS_LOG_LINE {
  /**
   Position of the next unread character.
   */
  const cursor = { index: 0, };
  /**
   Reads a run of digits, answering whether it found one.

   @returns whether at least one digit was read
   */
  function readDigits(): boolean {
    /**
     Position where the digits start.
     */
    const start = cursor.index;
    while ((cursor.index < line.length)
      && (line.charAt(cursor.index,) >= '0')
      && (line.charAt(cursor.index,) <= '9'))
      cursor.index += 1;
    return cursor.index > start;
  }
  if (!readDigits()) return NOT_A_PANTS_LOG_LINE;
  if (line.charAt(cursor.index,) !== ':') return NOT_A_PANTS_LOG_LINE;
  cursor.index += 1;
  if (!readDigits()) return NOT_A_PANTS_LOG_LINE;
  if (line.charAt(cursor.index,) !== ':') return NOT_A_PANTS_LOG_LINE;
  cursor.index += 1;
  if (!readDigits()) return NOT_A_PANTS_LOG_LINE;
  if (line.charAt(cursor.index,) !== '.') return NOT_A_PANTS_LOG_LINE;
  cursor.index += 1;
  if (!readDigits()) return NOT_A_PANTS_LOG_LINE;
  if (line.charAt(cursor.index,) !== ' ') return NOT_A_PANTS_LOG_LINE;
  cursor.index += 1;
  if (line.charAt(cursor.index,) !== '[') return NOT_A_PANTS_LOG_LINE;
  cursor.index += 1;
  /**
   Position where the level word starts.
   */
  const levelStart = cursor.index;
  while ((cursor.index < line.length) && (line.charAt(cursor.index,) !== ']'))
    cursor.index += 1;
  if ((cursor.index === levelStart) || (line.charAt(cursor.index,) !== ']')
    || ((cursor.index - levelStart) > PANTS_LOG_LEVEL_CHARACTERS))
    return NOT_A_PANTS_LOG_LINE;
  /**
   Level word between brackets.
   */
  const level = line.slice(
    levelStart,
    cursor.index,
  );
  cursor.index += 1;
  if (line.charAt(cursor.index,) !== ' ') return NOT_A_PANTS_LOG_LINE;
  return {
    level,
    text: line.slice(cursor.index + 1,),
  };
}

/**
 Whether a Pants log message is Pants's own lifecycle line rather than a target's output.

 @param text - message text after Pants's prefix

 @returns true for a lifecycle line

 @example
 ```ts
 isPantsLifecycleLine('Starting: Running the adhoc_tool',); // true
 ```
 */
function isPantsLifecycleLine(text: string,): boolean {
  return text.startsWith('Starting: ',)
    || text.startsWith('Completed: ',)
    || text.startsWith('Writing generated files ',);
}

/**
 The standard output Pants logged for a target, recovered from its stderr log: every INFO chunk that is not one of
 Pants's own lifecycle lines, with its prefix removed and its continuation lines kept.

 @param logText - Pants's standard error

 @returns the target's standard output text

 @example
 ```ts
 pantsLoggedStandardOutputOf('10:57:07.39 [INFO] held      node  reason\n');
 // 'held      node  reason'
 ```
 */
export function pantsLoggedStandardOutputOf(logText: string,): string {
  /**
   Standard output lines recovered so far.
   */
  const kept: string[] = [];
  /**
   Whether the current log chunk belongs to target standard output.
   */
  const state = { keep: false, };
  for (const line of logText.split('\n',)) {
    /**
     Parsed Pants prefix, absent for a continuation line.
     */
    const parsed = parsePantsLogLine(line,);
    if (parsed !== NOT_A_PANTS_LOG_LINE) {
      state.keep = (parsed.level === 'INFO') && (!isPantsLifecycleLine(parsed.text,));
      if (state.keep)
        kept.push(parsed.text,);
      continue;
    }
    if (state.keep)
      kept.push(line,);
  }
  return kept.join('\n',);
}

/**
 A pending stop of a process group, cancelled when the scope ends.
 */
export type GroupStopper = {
  /**
   Whether the stop fired before the scope ended.
   */
  readonly fired: () => boolean;
  /**
   Cancels the pending stop.
   */
  readonly [Symbol.dispose]: () => void;
};

/**
 Schedules the stop of a process group: a termination signal at the time bound, a kill after the grace period.

 @param pid - process id of the group leader, which is also the group id because the command was started detached

 @param timeoutMs - time bound in milliseconds

 @returns the pending stop, to be held with `using`

 @example
 ```ts
 using stopper = stopGroupAfter({ pid: child.pid, timeoutMs: 1000, },);
 ```
 */
export function stopGroupAfter({
  pid,
  timeoutMs,
}: {
  readonly pid: number;
  readonly timeoutMs: number;
},): GroupStopper {
  /**
   Whether the time bound passed.
   */
  const state = { fired: false, };
  // A process that never started has no group to stop; signalling group 0 would reach this process's own group.
  /**
   Process id to signal, zero when the process never started.
   */
  const startedPid = Math.max(
    pid,
    0,
  );
  /**
   The kill that follows the termination signal, absent until the bound passes.
   */
  const pending: NodeJS.Timeout[] = [];
  /**
   The termination signal at the time bound.
   */
  const stop = startedPid === 0 ? setTimeout(
    function nothingToStop() { /* no process */ },
    0,
  ) : setTimeout(
    function terminateGroup() {
      state.fired = true;
      process.kill(
        -startedPid,
        'SIGTERM',
      );
      pending.push(setTimeout(
        function killGroup() {
          try {
            process.kill(
              -startedPid,
              'SIGKILL',
            );
          }
          catch (error) {
        // The group left after the termination signal, which is what the signal was for.
            process.stderr
              .write(`daily-update: the group ${pid} was already gone: ${String(error,)}\n`,);
          }
        },
        KILL_GRACE_MS,
      ),);
    },
    timeoutMs,
  );
  return {
    fired: function wasFired(): boolean {
      return state.fired;
    },
    [Symbol.dispose]: function cancel(): void {
      clearTimeout(stop,);
      for (const timer of pending) {
        clearTimeout(timer,);
      }
    },
  };
}

/**
 How a child process ended.
 */
export type ChildEnd = {
  /**
   Exit status, or `127` when the process could not be started, or `128` when a signal ended it without a status.
   */
  readonly exitCode: number;
};

/**
 Bridges a child process's events to one promise that settles once, when the child closes or fails to start.

 @param child - the child process

 @returns how it ended

 @example
 ```ts
 const end = await endOf(spawn('node', ['--version',],),);
 ```
 */
export async function endOf(child: ChildProcess,): Promise<ChildEnd> {
  try {
    // `once` rejects when the child emits `error` (it could not be started) before it closes.
    await once(
      child,
      'close',
    );
  }
  catch (error) {
    process.stderr
      .write(`daily-update: the command could not be started: ${String(error,)}\n`,);
    return { exitCode: START_FAILURE_EXIT_CODE, };
  }
  return { exitCode: child.exitCode ?? SIGNAL_EXIT_CODE, };
}

/**
 Copies a child's output to the journal while keeping the tail of it and the longer part a reader scans.

The two streams arrive as one in `scan`, which is what a reader of a package manager's refusal reads, and standard output
arrives on its own in `standardOutputScan`, which is what a reader of a command's report reads: a task runner writes its
lines about the task to standard error, so a report read from both streams together is read beside them.

 @param child - the child process, started with piped output

 @param tail - where the bounded tail is kept

 @param scan - where the longer part of both streams kept for reading is kept

 @param standardOutputScan - where the longer part of standard output alone is kept

 @example
 ```ts
 copyOutput({ child, tail: { text: '', }, scan: { text: '', }, standardOutputScan: { text: '', }, },);
 ```
 */
export function copyOutput({
  child,
  tail,
  scan,
  standardOutputScan,
  standardErrorScan,
}: {
  readonly child: ChildProcess;
  readonly tail: { text: string; };
  readonly scan: { text: string; };
  readonly standardOutputScan: { text: string; };
  readonly standardErrorScan?: { text: string; };
},): void {
  /**
   Keeps one chunk of the child's output: the journal always, the two buffers a reader scans.

   @param chunk - the bytes the child wrote

   @param ofStandardOutput - whether they came on standard output
   */
  function keep({
    chunk,
    ofStandardOutput,
  }: {
    readonly chunk: Buffer;
    readonly ofStandardOutput: boolean;
  },): void {
    process.stderr
      .write(chunk,);
    /**
     Some of the chunk as text.
     */
    const text = chunk.toString('utf8',);
    tail.text = `${tail.text}${text}`.slice(-OUTPUT_TAIL_CHARACTERS,);
    scan.text = `${scan.text}${text}`.slice(-OUTPUT_SCAN_CHARACTERS,);
    if (ofStandardOutput)
      standardOutputScan.text = `${standardOutputScan.text}${text}`.slice(-OUTPUT_SCAN_CHARACTERS,);
    else if (standardErrorScan !== undefined)
      standardErrorScan.text = `${standardErrorScan.text}${text}`.slice(-OUTPUT_SCAN_CHARACTERS,);
  }
  child.stdout
    ?.on(
    'data',
    function keepStandardOutput(chunk: Buffer,) {
      keep({
        chunk,
        ofStandardOutput: true,
      },);
    },
    );
  child.stderr
    ?.on(
    'data',
    function keepStandardError(chunk: Buffer,) {
      keep({
        chunk,
        ofStandardOutput: false,
      },);
    },
    );
}

/**
 Runs one command in the repository, bounded in time.

 @param repository - absolute repository path, the working directory

 @param command - the command

 @returns the outcome

 @example
 ```ts
 const outcome = await runCommandBounded({ repository: '/r', command, },);
 ```
 */
export async function runCommandBounded({
  repository,
  command,
}: {
  readonly repository: string;
  readonly command: UpdateCommand;
},): Promise<CommandOutcome> {
  /**
   Program and arguments of the command.
   */
  const [program = '', ...args] = command.argv;
  /**
   The command in its own process group, so one signal reaches everything it started.
   */
  const child = spawn(
    program,
    args,
    {
      cwd: repository,
      detached: true,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Output kept for the notification, bounded.
   */
  const tail = { text: '', };
  /**
   Output kept for reading a package manager's diagnostic block, bounded wider.
   */
  const scan = { text: '', };
  /**
   The part of the command's standard output kept for reading a report it prints, bounded as wide as the scan.
   */
  const standardOutputScan = { text: '', };
  /**
   The part of the command's standard error kept to recover the standard output Pants logged for a target.
   */
  const standardErrorScan = { text: '', };
  copyOutput({
    child,
    tail,
    scan,
    standardOutputScan,
    standardErrorScan,
  },);
  /**
   The pending stop of the command's process group, cancelled when this function ends.
   */
  using stopper = stopGroupAfter({
    pid: child.pid ?? 0,
    timeoutMs: command.timeoutMs,
  },);
  /**
   How the command ended.
   */
  const end = await endOf(child,);
  /**
   Command words of the child process.
   */
  const argv: readonly string[] = command.argv;
  /**
   Whether this command ran a Pants target, whose standard output Pants logs to its standard error.
   */
  const runsPantsTarget = argv.includes('pants',);
  return {
    exitCode: end.exitCode,
    timedOut: stopper.fired(),
    outputTail: reportTailOf(scan.text,),
    outputScan: scan.text,
    outputScanStandardOutput: runsPantsTarget
      ? pantsLoggedStandardOutputOf(standardErrorScan.text,)
      : standardOutputScan.text,
  };
}
