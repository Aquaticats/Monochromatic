/**
 Runs `testing-posting-program.ts` with a bus of the test's own.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { mkdtempDisposable, } from 'node:fs/promises';
import { tmpdir, } from 'node:os';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import type {
  PostingJob,
  PostingReport,
} from './testing-posting-program.ts';

/**
 The program's source, which Node runs as it is.
 */
const PROGRAM = join(
  import.meta.dirname,
  'testing-posting-program.ts',
);

/**
 Runs one job in a process of its own and waits for the process to end.

 @param job - what the program is to do

 @param address - bus the program posts on, never the session's

 @returns how the process ended, what it reported and what it wrote to standard error

 @example
 ```ts
 await runPostingProgram({ job: { step: 'post', notifications: [], }, address: NO_BUS, },);
 ```
 */
export async function runPostingProgram({
  job,
  address,
}: {
  readonly job: PostingJob;
  readonly address: string;
},): Promise<{
  readonly exitCode: number | null;
  readonly signal: NodeJS.Signals | null;
  readonly report: PostingReport;
  readonly errorOutput: string;
}> {
  /**
   An empty runtime folder, so that nothing here leads to the session bus even without the address.
   */
  await using runtimeFolder = await mkdtempDisposable(join(
    tmpdir(),
    'desktop-notification-test-',
  ),);
  /**
   The running program.
   */
  const child = spawn(
    process.execPath,
    [
      PROGRAM,
      JSON.stringify(job,),
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      env: {
        PATH: process.env['PATH'],
        HOME: process.env['HOME'],
        XDG_RUNTIME_DIR: runtimeFolder.path,
        DBUS_SESSION_BUS_ADDRESS: address,
      },
    },
  );
  /**
   What the program printed and complained of, and its end.
   */
  const [
    output,
    errorOutput,
  ] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  /**
   The last line, which is the report.
   */
  const reportLine = output.trimEnd().split('\n',).at(-1,) ?? '';
  return {
    exitCode: child.exitCode,
    signal: child.signalCode,
    report: reportLine.startsWith('{',) ? JSON.parse(reportLine,) as PostingReport : {},
    errorOutput,
  };
}
