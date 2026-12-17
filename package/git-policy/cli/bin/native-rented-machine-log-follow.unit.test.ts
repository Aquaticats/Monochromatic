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

import { GUEST_BACKENDS, } from './mvm-guest-backend.ts';
import { PAGE_END_MARKER, } from './native-rented-machine-command.ts';
import {
  followGuestLog,
  logPageOf,
} from './native-rented-machine-log-follow.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';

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
          name: 'names each control a run reported as not run after the run\'s own last line',
          fn: async () => {
            /**
             The lines the machine wrote: a passing test line, two controls that did nothing, and the status line.
             */
            const pages = [
              '        PASS [   0.004s] (1/2) suite a_test\n',
              '    ZFS CONTROL NOT RUN: a_module::tests::a_control (fixture root is on btrfs)\n',
              '    BTRFS CONTROL NOT RUN: b_module::tests::b_control (fixture root is on tmpfs)\n',
              '        PASS [   0.005s] (2/2) suite b_test\n',
              '     Summary [   0.005s] 2 tests run: 2 passed\n',
              'DONE=0\n',
            ];
            /**
             Everything the follower printed, in the pieces it printed them in.
             */
            const printed: string[] = [];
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
              summarizeNotRunControls: true,
              async readPage({ fromLine, }: { readonly fromLine: number; },): Promise<string> {
                return pages.slice(fromLine - 1,)
                  .slice(0, 1,)
                  .join('',);
              },
            },);
            /**
             What the follower prints: every line of the run, then the summary at its end.
             */
            const expectedOutput = [
              '        PASS [   0.004s] (1/2) suite a_test\n',
              '    ZFS CONTROL NOT RUN: a_module::tests::a_control (fixture root is on btrfs)\n',
              '    BTRFS CONTROL NOT RUN: b_module::tests::b_control (fixture root is on tmpfs)\n',
              '        PASS [   0.005s] (2/2) suite b_test\n',
              '     Summary [   0.005s] 2 tests run: 2 passed\n',
              'not run: ZFS CONTROL NOT RUN: a_module::tests::a_control\n',
              'not run: BTRFS CONTROL NOT RUN: b_module::tests::b_control\n',
              'not run: 2 controls this run\'s log names as not run, none of them counted as passed\n',
            ].join('',);
            expect(status,).toBe(0,);
            expect(printed.join('',),).toBe(expectedOutput,);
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
  ],
},);
