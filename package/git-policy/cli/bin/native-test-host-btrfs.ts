#!/usr/bin/env node
/**
 Run the native tests on a btrfs fixture root, print what they print, and end with a summary of every control that
 reported it did not run.

 `native:test:host:btrfs` runs every target on a btrfs fixture root with `--success-output=final`, so a control that
 cannot do its work here prints its own `CONTROL NOT RUN` line among thousands of passing tests' output. Without a
 summary at the end a reader sees only nextest's passing count and cannot tell how many controls did nothing. This tool
 runs the same command the task did, prints its output as it arrives, and writes the distinct controls and their count
 after the command's own last line, in the same shape a rented gate's verdict prints them.

 Unapproved and non-final: the owner declares completion.
 */
import {
  type ChildProcess,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  CONTROL_NOT_RUN_MARK,
  notRunControlLinesFromLinesOf,
} from './native-rented-gate-summary.ts';

/**
 One stream's complete lines that name a control which did not run, kept in the order the stream wrote them.

 @param stream - the child's stream to read

 @param target - this process's stream of the same kind, so the output stays visible while it lasts

 @param keep - receives every whole line that holds the marker
 */
async function teeAndKeepNotRunLines({
  stream,
  target,
  keep,
}: {
  readonly stream: NodeJS.ReadableStream;
  readonly target: NodeJS.WritableStream;
  readonly keep: (line: string) => void;
},): Promise<void> {
  /**
   The part of a line whose newline has not arrived yet.
   */
  const buffer = { pending: '', };
  for await (const chunk of stream) {
    target.write(chunk,);
    /**
     The chunk as text, which is what the line scan reads.
     */
    const text = (typeof chunk) === 'string' ? chunk : String(chunk as Buffer,);
    buffer.pending += text;
    /**
     Where the next complete line ends.
     */
    let newlineAt = buffer
      .pending
      .indexOf('\n',);
    while (newlineAt !== (-1)) {
      /**
       One whole line without its own newline.
       */
      const line = buffer
        .pending
        .slice(
        0,
        newlineAt,
        );
      buffer.pending = buffer
        .pending
        .slice(newlineAt + 1,);
      if (line.includes(CONTROL_NOT_RUN_MARK,))
        keep(line,);
      newlineAt = buffer
        .pending
        .indexOf('\n',);
    }
  }
  if (buffer
    .pending
    .includes(CONTROL_NOT_RUN_MARK,))
    keep(buffer.pending,);
}

/**
 Run one command and answer its status, printing its output and a summary of controls that reported they did not run.

 @param program - the program to start

 @param args - the words it is given

 @returns the program's exit status, or one when a signal ended it
 */
async function runAndSummarize({
  program,
  args,
}: {
  readonly program: string;
  readonly args: readonly string[];
},): Promise<number> {
  /**
   Every line either stream wrote that names a control which did not run.
   */
  const notRunLines: string[] = [];
  /**
   The program under test, whose status is this tool's own.
   */
  const child: ChildProcess = spawn(
    program,
    [...args,],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   The child's own standard output, which the spawn has piped.
   */
  const childStdout = child.stdout;
  if (childStdout === null)
    throw new Error('the child program started without a standard output pipe');
  /**
   The child's own standard error, which the spawn has piped.
   */
  const childStderr = child.stderr;
  if (childStderr === null)
    throw new Error('the child program started without a standard error pipe');
  /**
   The promise that resolves once the program closed, rejecting on a start error.
   */
  const closed = once(
    child,
    'close',
  );
  await Promise.all([
    teeAndKeepNotRunLines({
      stream: childStdout,
      target: process.stdout,
      keep(line: string,): void {
        notRunLines.push(line,);
      },
    },),
    teeAndKeepNotRunLines({
      stream: childStderr,
      target: process.stderr,
      keep(line: string,): void {
        notRunLines.push(line,);
      },
    },),
    closed,
  ],);
  /**
   The status the program exited with, absent when a signal ended it.
   */
  const { exitCode, } = child;
  /**
   What the run's own controls reported as not run, in the order the streams named them.
   */
  const summary: readonly string[] = notRunControlLinesFromLinesOf({ lines: notRunLines, },);
  if (summary.length > 0) {
    process
      .stderr
      .write(`${summary.join('\n',)}\n`,);
  }
  if (exitCode !== null)
    return exitCode;
  return 1;
}

/**
 The main entry point of the task.

 @returns the status the command exited with
 */
async function main(): Promise<number> {
  try {
    /**
     The words after the script's path: the program, then every word the task line gave it and every forwarded filter.
     */
    const words = process
      .argv
      .slice(2,);
    /**
     The program to run, which the task line names as `cargo`.
     */
    const [program, ...args] = words;
    if ((program === undefined) || (program.length === 0))
      throw new Error('usage: native-test-host-btrfs.ts <program> [words...]');
    return await runAndSummarize({
      program,
      args,
    },);
  }
  catch (caught) {
    console.error(caughtValueText(caught,),);
    return 1;
  }
}

if (import.meta.main)
  process.exitCode = await main();
