/**
 Runs the child programs one forbidden-strings CI scan needs: Git over the checkout, the scanner, and the `gh` that lists
 this workflow's past runs.

 No command line goes through a shell, so a repository path holding a space, a comma, a quote or a line break reaches its
 program as one argument, and a path beginning with a dash reaches it as an argument rather than as an option.

 This module sits beside `github-actions-step-support.ts` rather than extending it because a scan needs two things that
 runner does not offer: whole output as bytes, for `git diff --raw -z` records and a link's stored target text whose bytes
 must reach the scanner unchanged, and a quiet standard error, for the probes whose failure is an ordinary answer rather
 than a finding. Printing and exiting stay in that runner, which the entry uses.

 @module
 */

import {
  type ChildProcess,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import { constants, } from 'node:os';

/**
 Exit status of a program the runner cannot find, which `bash` reports as 127.
 */
export const COMMAND_NOT_FOUND_STATUS = 127;

/**
 Added to a signal number to make the status a shell reports for a program a signal ended.
 */
const SIGNAL_STATUS_BASE = 128;

/**
 The scanner's program name, found on `PATH` because the workflow's download step puts it there before the scan.
 */
const SCANNER_PROGRAM = 'forbidden-strings';

/**
 What happens to one of a child's output streams: `capture` keeps it and hands it back, `pass-through` shares it with the
 step's own output as an inherited stream does, and `silence` drops it as a redirection to `/dev/null` does.
 */
export type StreamChoice = 'capture' | 'pass-through' | 'silence';

/**
 One program to run, with no shell between the step and it.
 */
export type ChildRequest = {
  /**
   Program name, found on `PATH`, or a path.
   */
  readonly file: string;
  /**
   Arguments, each one arriving as a single argument whatever bytes it holds.
   */
  readonly args: readonly string[];
  /**
   Directory to run in.
   */
  readonly cwd: string;
  /**
   What happens to standard output.
   */
  readonly stdout: StreamChoice;
  /**
   What happens to standard error.
   */
  readonly stderr: StreamChoice;
};

/**
 What a child program left behind.
 */
export type ChildOutcome = {
  /**
   Exit status; 127 when the program could not be started, 128 plus the signal number when a signal ended it.
   */
  readonly status: number;
  /**
   Standard output as bytes, empty unless it was captured.
   */
  readonly stdout: Buffer;
  /**
   Standard error, empty unless it was captured.
   */
  readonly stderr: string;
};

/**
 Runs the scanner with both streams reaching the step's own output, so its findings land in the run's log.

 @param args - The arguments, each arriving as one argument whatever bytes it holds

 @param cwd - The checkout the scan reads

 @returns The scanner's exit status: 0 for a clean scan, 1 for findings, 2 when it could not run

 @example
 ```ts
 const status = await runScanner({ args: ['--builtin-rules', '--rules', rules, '--all',], cwd, });
 ```
 */
export async function runScanner(
  {
    args,
    cwd,
  }: {
    readonly args: readonly string[];
    readonly cwd: string;
  },
): Promise<number> {
  /**
   What the scan left behind; its output is the step's own, so neither stream is captured.
   */
  const outcome = await runChild({
    file: SCANNER_PROGRAM,
    args,
    cwd,
    stdout: 'pass-through',
    stderr: 'pass-through',
  },);
  return outcome.status;
}

/**
 Turns a stream choice into the `stdio` entry that gives it.

 @param choice - What should happen to the stream

 @returns `pipe`, `inherit` or `ignore`

 @example
 ```ts
 const stdio = stdioFor({ choice: 'silence', }); // 'ignore'
 ```
 */
function stdioFor({ choice, }: { readonly choice: StreamChoice; },): 'pipe' | 'inherit' | 'ignore' {
  if (choice === 'capture')
    return 'pipe';
  if (choice === 'pass-through')
    return 'inherit';
  return 'ignore';
}

/**
 Reads a finished child's status, the way a shell reports it.

 @param child - The child, after its `close` event

 @returns Its exit status, or 128 plus its signal number when a signal ended it

 @example
 ```ts
 const status = statusOf({ child, });
 ```
 */
function statusOf({ child, }: { readonly child: ChildProcess; },): number {
  if (child.exitCode !== null)
    return child.exitCode;
  return SIGNAL_STATUS_BASE + (constants.signals[child.signalCode ?? 'SIGTERM'] ?? 0);
}

/**
 Runs one program and waits for it.

 @param file - Program name, found on `PATH`, or a path

 @param args - The arguments, each arriving as one argument

 @param cwd - Directory to run in

 @param stdout - What happens to standard output

 @param stderr - What happens to standard error

 @returns The status, and the streams it captured

 @example
 ```ts
 const outcome = await runChild({ file: 'git', args: ['status',], cwd: process.cwd(), stdout: 'capture', stderr: 'silence', },);
 ```
 */
export async function runChild({
  file,
  args,
  cwd,
  stdout,
  stderr,
}: ChildRequest,): Promise<ChildOutcome> {
  /**
   The running child, whose started streams are readable only when they were piped.
   */
  const child = spawn(
    file,
    [...args,],
    {
      cwd,
      stdio: [
        'ignore',
        stdioFor({ choice: stdout, },),
        stdioFor({ choice: stderr, },),
      ],
    },
  );
  /**
   Pieces of captured standard output, in the order the child wrote them.
   */
  const pieces: Buffer[] = [];
  child.stdout
    ?.on(
    'data',
    function collect(chunk: Buffer,) {
      pieces.push(chunk,);
    },
    );
  /**
   Pieces of captured standard error, decoded as the child writes them.
   */
  const complaint: string[] = [];
  child.stderr
    ?.setEncoding('utf8',)
    .on(
    'data',
    function collectComplaint(chunk: string,) {
      complaint.push(chunk,);
    },
    );
  try {
    await once(
      child,
      'close',
    );
  }
  catch (error) {
    // `once` rejects when the program could not be started at all, which a shell reports as "command not found".
    process.stderr
      .write(`::error::The program ${file} could not be started (${String(error,)}). Put it on PATH before this step; the step ends with status ${String(COMMAND_NOT_FOUND_STATUS,)}, as a shell does for a missing command.\n`,);
    return {
      status: COMMAND_NOT_FOUND_STATUS,
      stdout: Buffer.alloc(0,),
      stderr: '',
    };
  }
  return {
    status: statusOf({ child, },),
    stdout: Buffer.concat(pieces,),
    stderr: complaint.join('',),
  };
}
