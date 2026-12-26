/**
 Runs `posting-program-fixture.ts` with a bus of the test's own.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import type {
  PostingJob,
  PostingReport,
} from './what-the-posting-program-is-asked-and-prints-fixture.ts';

/**
 The program's source, which Node runs as it is.
 */
const PROGRAM = join(
  import.meta.dirname,
  'posting-program-fixture.ts',
);

/**
 Checks the last line the program printed.

 @param value - the parsed line

 @returns whether it is a report
 */
function isReport(value: unknown,): value is PostingReport {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Runs one job in a process of its own and waits for the process to end.

 @param job - what the program is to do

 @param address - bus the program posts on, never the session's

 @param personFolder - folder that holds the home, data and config folders the program is given, for a test that
 reads what was written there; a folder of the run's own when left out

 @returns how the process ended, as `exit 0` or the name of a signal, what it reported and what it wrote
 to standard error

 @example
 ```ts
 await runPostingProgram({ job: { step: 'post', notifications: [], }, address: NO_BUS, },);
 ```
 */
export async function runPostingProgram({
  job,
  address,
  personFolder,
}: {
  readonly job: PostingJob;
  readonly address: string;
  readonly personFolder?: string;
},): Promise<{
  readonly ending: string;
  readonly report: PostingReport;
  readonly errorOutput: string;
}> {
  /**
   An empty runtime folder, so that nothing here leads to the session bus even without the address.
   */
  await using runtimeFolder = await usingTempDirectory({ prefix: 'desktop-notification-test-', },);
  /**
   Home, data and config folders of the program's own: a notification on a channel writes there, never into the
   person's folders.
   */
  const person = personFolder ?? runtimeFolder.path;
  /**
   This process's environment.
   */
  const { env, } = process;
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
        PATH: env.PATH,
        HOME: join(
          person,
          'home',
        ),
        XDG_DATA_HOME: join(
          person,
          'data',
        ),
        XDG_CONFIG_HOME: join(
          person,
          'config',
        ),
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
  const reportLine = output
    .trimEnd()
    .split('\n',)
    .at(-1,)
    ?? '';
  /**
   The report, empty when the program ended before printing one.
   */
  const report: unknown = reportLine.startsWith('{',) ? JSON.parse(reportLine,) : {};
  if (!isReport(report,))
    throw new Error(`the posting program printed no report: ${output}`,);
  return {
    ending: child.signalCode ?? `exit ${String(child.exitCode,)}`,
    report,
    errorOutput,
  };
}
