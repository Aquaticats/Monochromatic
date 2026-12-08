/**
 What a caller prints of a log page, and how the wait that follows a running action ends.

 `mvm exec` answers with everything its command printed once that command ended, so an action's output reaches a caller
 through pages this follower asks for (`native-rented-machine-log-follow.ts`). Two things can go wrong in that reading
 and both are this file's subject: a line printed twice or in halves, which a page joined to the one before it would
 show, and a page ending on this package's own status line, which must end the wait rather than be printed as the
 action's output.
 */
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { join, } from 'node:path';

import { GUEST_BACKENDS, } from './mvm-guest-backend.ts';
import { PAGE_END_MARKER, } from './native-rented-machine-command.ts';
import {
  followGuestLog,
  logPageOf,
} from './native-rented-machine-log-follow.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';
import {
  createMvmStandIn,
  runAStandInDriver,
  standInCalls,
} from './stand-in-mvm-for-tests.ts';

//region Fixtures

/**
 A machine the follower is asked about, whose log a control reads out of its own pages instead of out of a machine.
 */
const FIXTURE_MACHINE = {
  name: 'rented-machine-fixture',
  logDir: '/nonexistent/rented-machine-fixture',
} as const;

/**
 The backend every case hands the follower, which no case reaches a machine through: each answers its own pages, so the
 record only has to be a backend's own.
 */
const FIXTURE_BACKEND = GUEST_BACKENDS.libvirt;

/**
 The name of the log every case reads, which a refusal names.

 The follower takes the name its caller gives, and a call's own name is the shape below (`bin/native-rented-machine.ts`,
 `actionLogOf`), so a case states it as one rather than as the machine's one name for every action, which issue 6863 took
 away.
 */
const FIXTURE_LOG = 'rented-action-clippy-9f2c1d0e5b7a4c3f.log';

/**
 Milliseconds the wait is given in a case where a page always ends it, which the first ask meets.
 */
const ENDING_BOUND_MS = 60_000;

/**
 The status a case's own script line names, which is a shell's answer for a failing command.
 */
const FIXTURE_STATUS = 2;

/**
 Milliseconds the bound gives the follower in the case where no page ever ends it.

The follower asks for a page, prints it, waits `FOLLOW_INTERVAL_MS` and asks the clock again at the top of the next look
(`native-rented-machine-log-follow.ts`, `followed`), so a bound this short is met by the first look and passed by the
second, and the case costs one interval rather than the bound.
 */
const ONE_LOOK_BOUND_MS = 250;

/**
 The words this file's children name the machine's backend with, which the notice repeats in the line it prints.
 */
const FIXTURE_BACKEND_WORDS: readonly string[] = [
  '--backend',
  'ovh',
];

/**
 The module URL of one file of this folder, so a child a case starts never depends on the directory it started in.

 @param file - the file beside this test

 @returns the URL a child imports it by

 @example
 ```ts
 moduleUrlOf({ file: 'native-rented-machine-log-follow.ts' });
 ```
 */
function moduleUrlOf({ file, }: { readonly file: string; },): string {
  return `file://${join(import.meta.dirname, file)}`;
}

/**
 The program a case runs to let the tool's own bound end a call although the notice watch is armed.

 It is the whole call path of one look: the notice is installed exactly as `native-rented-machine.ts`'s `main` installs
 it, and the follower is given the package's own `readPage` seam (`followGuestLog`'s `readPage`) with a reader that never
 ends the log, so nothing but the call's own bound can end it. The child is where this runs, and not the test process,
 because installing a signal watch changes a fact of the whole process (`doc/how-to-write-this-packages-code-and-tests.md`,
 "Nothing a test changes may be process-wide").

 The refusal is printed on standard error with the notice's own words beside it, so the case reads both from one stream.
 */
const boundedCallDriverProgram = `
const { followGuestLog } = await import(process.env.FOLLOW_MODULE_URL)
const { announceTheMachineOnInterrupt } = await import(process.env.NOTICE_MODULE_URL)
const { guestBackend } = await import(process.env.BACKEND_MODULE_URL)
const chosen = { name: process.env.CALL_NAME, logDir: process.env.LOG_DIR }
const watch = announceTheMachineOnInterrupt({ name: chosen.name, removeWords: ['--backend', 'ovh'] })
/**
 A page reader that never ends the log: every page is one whole line of the action's own output and no status line, so
 the wait keeps asking until the call's own bound passes.
 */
async function readPage() {
  return 'the action is still compiling' + String.fromCharCode(10)
}
try {
  const status = await followGuestLog({
    chosen,
    log: process.env.CALL_LOG,
    finishTimeoutMilliseconds: Number(process.env.CALL_BOUND_MS),
    write: function printed(text) { process.stdout.write(text) },
    backend: guestBackend(),
    readPage,
  })
  process.stderr.write('answered ' + String(status) + String.fromCharCode(10))
} catch (error) {
  process.stderr.write('refusal ' + String(error.name) + ': ' + String(error.message) + String.fromCharCode(10))
  process.exitCode = 1
} finally {
  watch[Symbol.dispose]()
}
`;

/**
 The program that proves the notice watch these cases read for is armed: it installs the watch and then the call receives
 a `SIGTERM`, so the notice's line is printed and the call ends by the signal.

 The sender here is the child's own process, which is the one case where that is the point: the notice cannot tell one
 sender from another, it prints the signal it received and re-raises it (`native-rented-machine-interrupt-notice.ts`,
 `announced`). What a signalled call prints is therefore the same line whatever sent the signal, which is why a single
 outside sender can be read off the five logs at all.
 */
const signalledCallDriverProgram = `
const { announceTheMachineOnInterrupt } = await import(process.env.NOTICE_MODULE_URL)
const watch = announceTheMachineOnInterrupt({ name: process.env.CALL_NAME, removeWords: ['--backend', 'ovh'] })
process.stderr.write('the watch is armed' + String.fromCharCode(10))
process.kill(process.pid, 'SIGTERM')
// A handled signal arrives on a later turn of the event loop than the one that sends it, so the child stays alive for it:
// a child that ended here would take the watch away before the handler ran, and the notice would never print.
await new Promise(function waitToBeEnded(resolve) { setTimeout(resolve, Number(process.env.CALL_PATIENCE_MS)) })
process.stderr.write('the signal did not end this call' + String.fromCharCode(10))
watch[Symbol.dispose]()
process.exitCode = 0
`;

//endregion Fixtures

await describe({
  name: '',
  children: [
    //region One page of a log

    describe({
      name: logPageOf.name,
      children: [
        it({
          name: 'holds back a line the machine has not finished writing',
          fn: async () => {
            expect(logPageOf({ chunk: 'compiling the crate', },),).toEqual({
              text: '',
              lines: 0,
              ended: { found: false, },
            },);
          },
        },),
        it({
          name: 'prints every whole line and holds the rest back',
          fn: async () => {
            expect(logPageOf({ chunk: 'one\ntwo\nthree', },),).toEqual({
              text: 'one\ntwo\n',
              lines: 2,
              ended: { found: false, },
            },);
          },
        },),
        it({
          name: 'prints nothing for an empty page',
          fn: async () => {
            expect(logPageOf({ chunk: '', },),).toEqual({
              text: '',
              lines: 0,
              ended: { found: false, },
            },);
          },
        },),
        it({
          name: 'ends the wait on the status line and keeps it out of the output',
          fn: async () => {
            expect(logPageOf({ chunk: `build ok\nDONE=${String(FIXTURE_STATUS,)}\n`, },),).toEqual({
              text: 'build ok\n',
              lines: 2,
              ended: {
                found: true,
                status: String(FIXTURE_STATUS,),
              },
            },);
          },
        },),
        it({
          name: 'ends the wait on a status line that is the page\'s only line',
          fn: async () => {
            expect(logPageOf({ chunk: 'DONE=0\n', },),).toEqual({
              text: '',
              lines: 1,
              ended: {
                found: true,
                status: '0',
              },
            },);
          },
        },),
        it({
          name: 'keeps waiting past a line that only looks like the status line',
          fn: async () => {
            expect(logPageOf({ chunk: 'DONE=not-a-status\n', },),).toEqual({
              text: 'DONE=not-a-status\n',
              lines: 1,
              ended: { found: false, },
            },);
          },
        },),
        it({
          name: 'keeps a status line the machine has not finished writing',
          fn: async () => {
            expect(logPageOf({ chunk: 'one\nDONE=1', },),).toEqual({
              text: 'one\n',
              lines: 1,
              ended: { found: false, },
            },);
          },
        },),
        it({
          name: 'prints nothing of the marker a page ends with',
          fn: async () => {
            expect(logPageOf({ chunk: `one\n${PAGE_END_MARKER}`, },),).toEqual({
              text: 'one\n',
              lines: 1,
              ended: { found: false, },
            },);
          },
        },),
        it({
          name: 'holds a page of marker alone back entirely',
          fn: async () => {
            expect(logPageOf({ chunk: PAGE_END_MARKER, },),).toEqual({
              text: '',
              lines: 0,
              ended: { found: false, },
            },);
          },
        },),
        it({
          name: 'ends the wait on a status line the marker follows',
          fn: async () => {
            expect(logPageOf({ chunk: `one\nDONE=0\n${PAGE_END_MARKER}`, },),).toEqual({
              text: 'one\n',
              lines: 2,
              ended: {
                found: true,
                status: '0',
              },
            },);
          },
        },),
        it({
          name: 'ends the wait on the status line and drops what a straggler wrote after it',
          fn: async () => {
            expect(logPageOf({ chunk: 'one\nDONE=1\nlate line\nanother late line\n', },),).toEqual({
              text: 'one\n',
              lines: 2,
              ended: {
                found: true,
                status: '1',
              },
            },);
          },
        },),
      ],
    },),

    //endregion One page of a log

    //region Following a log to its end

    describe({
      name: followGuestLog.name,
      children: [
        it({
          name: 'prints each line once, from the line it has not printed',
          fn: async () => {
            /**
             The pages the machine answers, in the order it answers them: each one is everything the log holds from the
             line that was asked for, so the second and third asks both start at line two and the second of them answers
             the line the first only half held.
             */
            const pages = [
              'compiling one\r\n',
              'compiling two',
              'compiling two\r\nwarning: a line\r\n',
              'DONE=0\n',
            ];
            /**
             The first line each ask started from, in the order the asks were made.
             */
            const asked: number[] = [];
            /**
             Everything the follower printed, in the pieces it printed them in.
             */
            const printed: string[] = [];

            /**
             The reader that answers this run's pages and records where each ask started.

             @param page - the first line the follower has not printed

             @returns the next page the machine would answer
             */
            async function readPage({ fromLine, }: { readonly fromLine: number; },): Promise<string> {
              asked.push(fromLine,);
              return pages.shift() ?? '';
            }

            /**
             The status the wait answered.
             */
            const status = await followGuestLog({
              chosen: FIXTURE_MACHINE,
              log: FIXTURE_LOG,
              finishTimeoutMilliseconds: ENDING_BOUND_MS,
              write(text: string,): void {
                printed.push(text,);
              },
              backend: FIXTURE_BACKEND,
              readPage,
            },);
            expect(status,).toBe(0,);
            expect(asked,).toEqual([
              1,
              2,
              2,
              4,
            ],);
            expect(printed.join('',),).toBe('compiling one\r\ncompiling two\r\nwarning: a line\r\n',);
          },
          timeout: 30_000,
        },),
        it({
          name: 'answers the status the action ended with',
          fn: async () => {
            /**
             The reader that answers one failing action's log.

             @param page - the first line the follower has not printed

             @returns the log's failing text and its status line for the first ask, and nothing after it
             */
            async function readPage({ fromLine, }: { readonly fromLine: number; },): Promise<string> {
              return (fromLine === 1) ? 'error: a finding\nDONE=1\n' : '';
            }

            expect(await followGuestLog({
              chosen: FIXTURE_MACHINE,
              log: FIXTURE_LOG,
              finishTimeoutMilliseconds: ENDING_BOUND_MS,
              write: function discarded(): void {
                // This case asserts the status and not the text.
              },
              backend: FIXTURE_BACKEND,
              readPage,
            },),).toBe(1,);
          },
          timeout: 30_000,
        },),
        it({
          name: 'refuses when the action wrote no status line inside the bound',
          fn: async () => {
            /**
             The refusal this case reads, absent when the wait answered instead.
             */
            let caught: unknown;
            try {
              await followGuestLog({
                chosen: FIXTURE_MACHINE,
                log: FIXTURE_LOG,
                finishTimeoutMilliseconds: 0,
                write: function nothing(): void {
                  // Nothing is printed: the bound has passed before the first ask.
                },
                backend: FIXTURE_BACKEND,
                async readPage(): Promise<string> {
                  return '';
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(RentedMachineError,);
            expect((caught as Error).message,).toContain(FIXTURE_LOG,);
            expect((caught as Error).message,).toContain('delete the machine',);
          },
        },),
      ],
    },),

    //endregion Following a log to its end

    //region The bound that ends a call, and the notice a signal prints

    describe({
      name: 'a call ended by its own bound',
      children: [
        it({
          name: 'ends with the tool\'s own bound sentence, and prints no interrupt notice',
          fn: async () => {
            await using standIn = await createMvmStandIn({},);
            /**
             The call the child makes, with the watch armed and a reader that never ends the log.
             */
            const run = await runAStandInDriver({
              program: boundedCallDriverProgram,
              standIn,
              variables: {
                FOLLOW_MODULE_URL: moduleUrlOf({ file: 'native-rented-machine-log-follow.ts', },),
                NOTICE_MODULE_URL: moduleUrlOf({ file: 'native-rented-machine-interrupt-notice.ts', },),
                BACKEND_MODULE_URL: moduleUrlOf({ file: 'mvm-guest-backend.ts', },),
                CALL_NAME: FIXTURE_MACHINE.name,
                LOG_DIR: FIXTURE_MACHINE.logDir,
                CALL_LOG: FIXTURE_LOG,
                CALL_BOUND_MS: String(ONE_LOOK_BOUND_MS,),
              },
            },);
            // The refusal is the child's own path, so the call ended by its bound and by no signal: a signal the notice
            // handled re-raises, and the child would then have ended by it, with no status of its own.
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain('refusal RentedMachineError: ',);
            expect(run.stderr,).toContain(`${FIXTURE_LOG}: the action wrote no status line inside the bound this call gave it`,);
            expect(run.stderr,).toContain('delete the machine',);
            // The notice's line is the one line a call prints when a signal ends it, and this call printed none.
            expect(run.stderr,).not.toContain('ended this call',);
            // The seam answered, so the case is about the follower's own clock and not about anything a machine answered.
            expect(run.stdout,).toContain('the action is still compiling',);
            expect(await standInCalls({ path: standIn.callsPath, },),).toEqual([],);
          },
          timeout: 30_000,
        },),
        it({
          name: 'prints the interrupt notice, and ends by the signal, when the same watch meets a signal',
          fn: async () => {
            await using standIn = await createMvmStandIn({},);
            /**
             The call a signal ends, which is the positive control of the case above: it shows the line that case
             requires to be absent is a line the watch prints when there is a signal to print.
             */
            const run = await runAStandInDriver({
              program: signalledCallDriverProgram,
              standIn,
              variables: {
                NOTICE_MODULE_URL: moduleUrlOf({ file: 'native-rented-machine-interrupt-notice.ts', },),
                CALL_NAME: FIXTURE_MACHINE.name,
                // Longer than any turn the signal needs and shorter than the runner's own bound, so a watch that was
                // never armed fails here by name rather than by the child being stopped.
                CALL_PATIENCE_MS: '5000',
              },
            },);
            // The watch was installed before the signal arrived, so an absent notice line below is the watch's silence
            // rather than a child that never armed it.
            expect(run.stderr,).toContain('the watch is armed',);
            expect(run.stderr,).toContain(`git-policy rented machine: SIGTERM ended this call, so '${FIXTURE_MACHINE.name}' stands; delete it with: mvm ${FIXTURE_BACKEND_WORDS.join(' ',)} destroy ${FIXTURE_MACHINE.name}`,);
            // A signal ended this call: `runStartedCommand`'s own report of a status is minus one for that.
            expect(run.status,).toBe(-1,);
            expect(run.stderr,).not.toContain('the signal did not end this call',);
          },
          timeout: 30_000,
        },),
      ],
    },),

    //endregion The bound that ends a call, and the notice a signal prints
  ],
},);
