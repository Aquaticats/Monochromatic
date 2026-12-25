/**
 Timing one run of a program: what stops the clock, and which runs have a time that means nothing.

 @module
 */

import { describe, expect as verify, it, } from '@monochromatic-dev/test-harness-core';
import {
  timeAProgramRun,
  TimedProgramRunError,
  type TimedProgramRunRequest,
} from '../dist/final/node/time-a-program-run.mjs';

/**
 Time a fixture program waits before it does a thing, long beside a process start.
 */
const PAUSE_MS = 300;

/**
 Numbers a fixture sorts, enough that sorting them takes far more processor time than starting Node.
 */
const SORTED_NUMBERS = 2_000_000;

/**
 Deadline of the run that hangs.
 */
const SHORT_DEADLINE_MS = 500;

/**
 Lines the answering fixture writes before it waits.
 */
const ANSWER_LINES = 2;

/**
 A run of this runtime with one script given on the command line.

 @param script - source of the program

 @param extra - what a case adds to the request

 @returns the request

 @example
 ```ts
 await timeAProgramRun(nodeRunning({ script: 'process.exit(0)', },),);
 ```
 */
function nodeRunning(
  {
    script,
    extra = {},
  }: {
    readonly script: string;
    readonly extra?: {
      readonly input?: string;
      readonly answerLines?: number;
      readonly answerStream?: 'stdout' | 'stderr';
      readonly stopSignalAfterAnswer?: NodeJS.Signals;
      readonly acceptedStatuses?: readonly number[];
      readonly deadlineMs?: number;
    };
  },
): TimedProgramRunRequest {
  return {
    command: process.execPath,
    args: [
      '--eval',
      script,
    ],
    env: {},
    cwd: import.meta.dirname,
    ...extra,
  };
}

/**
 Processor time of a program that answers one line after it did something.

 @param beforeAnswering - source run before the answer is written

 @returns milliseconds of processor time at the answer

 @example
 ```ts
 await processorTimeOfAnswering('1 + 1;',);
 ```
 */
async function processorTimeOfAnswering(beforeAnswering: string,): Promise<number> {
  /**
   The request of this run.
   */
  const request = nodeRunning({
    script: `process.stdin.on('data', () => { ${beforeAnswering} process.stdout.write('done\\n'); });`,
    extra: { input: 'ask\n', answerLines: 1, },
  },);
  /**
   The finished run.
   */
  const run = await timeAProgramRun(request,);
  return run.processorMs ?? Number.NaN;
}

/**
 The error a run rejects with.

 @param run - run that must reject

 @returns what it rejected with

 @example
 ```ts
 const caught = await rejectionOf(timeAProgramRun(request,),);
 ```
 */
async function rejectionOf(run: Promise<unknown>,): Promise<unknown> {
  try {
    await run;
  }
  catch (error: unknown) {
    return error;
  }
  throw new Error('the run did not reject',);
}

await describe({
  name: timeAProgramRun.name,
  concurrency: 1,
  children: [
    it({
      name: 'times a whole run and hands over the input it wrote and both streams',
      fn: async () => {
        const run = await timeAProgramRun(nodeRunning({
          script: `let text = ''; process.stdin.on('data', (chunk) => { text += chunk; });
            process.stdin.on('end', () => { setTimeout(() => { process.stdout.write('got ' + text); process.stderr.write('noted'); }, ${
            String(PAUSE_MS,)
          }); });`,
          extra: { input: 'the input', },
        },),);
        verify(run.outputText,).toBe('got the input',);
        verify(run.errorText,).toBe('noted',);
        verify(run.elapsedMs >= PAUSE_MS,).toBe(true,);
      },
    },),
    it({
      name: 'reports the processor time of a run that waits for lines, which work counts in and waiting does not',
      skip: process.platform !== 'linux',
      fn: async () => {
        /**
         Processor time of a program that sorted a long list before answering.
         */
        const computing = await processorTimeOfAnswering(`const until = performance.now() + ${String(PAUSE_MS,)}; while (performance.now() < until) {}`,);
        /**
         Processor time of a program that spent PAUSE_MS waiting.
         */
        const waiting = await processorTimeOfAnswering(`Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ${String(PAUSE_MS,)});`,);
        verify(computing > (2 * waiting),).toBe(true,);
      },
    },),
    it({
      name: 'accepts an exit status the caller names and reports it in the run',
      fn: async () => {
        const run = await timeAProgramRun(nodeRunning({
          script: 'process.exit(7);',
          extra: { acceptedStatuses: [7,], },
        },),);
        verify(run.exitCode,).toBe(7,);
      },
    },),
    it({
      name: 'stops the clock on the answer stream the caller names',
      fn: async () => {
        const run = await timeAProgramRun(nodeRunning({
          script: `process.stdin.on('data', () => { process.stderr.write('refused\\n'); });`,
          extra: { answerLines: 1, answerStream: 'stderr', input: 'ask\\n', },
        },),);
        verify(run.errorText,).toContain('refused',);
        verify(run.exitCode,).toBe(0,);
      },
    },),
    it({
      name: 'sends the stop signal to a program that keeps running after its answer',
      fn: async () => {
        const run = await timeAProgramRun(nodeRunning({
          script: `process.on('SIGTERM', () => { process.exit(0); }); process.stdout.write('done\\n'); setInterval(() => {}, 1000);`,
          extra: { answerLines: 1, deadlineMs: 5_000, stopSignalAfterAnswer: 'SIGTERM', },
        },),);
        verify(run.outputText,).toBe('done\\n',);
        verify(run.exitCode,).toBe(0,);
      },
    },),
    it({
      name: 'stops the clock at the last awaited line and then ends the input, as a client of a server does',
      fn: async () => {
        const run = await timeAProgramRun(nodeRunning({
          script: `process.stdin.on('data', () => { process.stdout.write('one\\ntwo\\n'); });
            process.stdin.on('end', () => { setTimeout(() => { process.exit(0); }, ${String(PAUSE_MS,)}); });`,
          extra: { input: 'ask\n', answerLines: ANSWER_LINES, },
        },),);
        verify(run.outputText,).toBe('one\ntwo\n',);
        // The server took PAUSE_MS to end after its input closed; a clock stopped at the answer leaves that out.
        verify(run.elapsedMs < PAUSE_MS,).toBe(true,);
      },
    },),
    ...[
      { name: 'ends with a failure status', script: `process.stderr.write('broke'); process.exit(3);`, extra: {}, says: 'status 3', },
      { name: 'ends by a signal', script: `process.kill(process.pid, 'SIGKILL');`, extra: {}, says: 'signal SIGKILL', },
      { name: 'ends before it wrote the awaited lines', script: `process.stdout.write('one\\n');`, extra: { answerLines: ANSWER_LINES, }, says: 'before it had written 2 lines', },
      { name: 'hangs', script: `setInterval(() => {}, 1000);`, extra: { deadlineMs: SHORT_DEADLINE_MS, }, says: 'was killed after 500 ms', },
    ].map(function failing(failure,) {
      return it({
        name: `refuses to give a time for a program that ${failure.name}`,
        fn: async () => {
          /**
           The run the case expects to be refused.
           */
          const request = nodeRunning({
            script: failure.script,
            extra: failure.extra,
          },);
          const caught = await rejectionOf(timeAProgramRun(request,),);
          verify(caught,).toBeInstanceOf(TimedProgramRunError,);
          verify((caught as Error).message,).toContain(failure.says,);
        },
      },);
    },),
    it({
      name: 'refuses to give a time for a program that is not there',
      fn: async () => {
        const caught = await rejectionOf(timeAProgramRun({
          command: '/nonexistent/program-that-is-not-there',
          env: {},
          cwd: import.meta.dirname,
        },),);
        verify(caught,).toBeInstanceOf(TimedProgramRunError,);
        verify((caught as Error).message,).toContain('did not start',);
      },
    },),
  ],
},);
