/**
 The origin wait of `.github/workflows/site-publish.yml` as built, against a server on this machine: the wait itself,
 with short times so a test can make it wait and time it, and the step program that runs it with the publish's times.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { once, } from 'node:events';
import {
  createServer,
  type ServerResponse,
} from 'node:http';
import type { AddressInfo, } from 'node:net';

import {
  OriginBehindError,
  waitForOriginBuild,
} from '../dist/final/node/testing-release-step-programs.mjs';
import { createStepFixture, } from './github-actions-step-fixture.ts';
import { runStepProgram, } from './recording-stand-in-programs-fixture.ts';

/**
 The build waited for.
 */
const BUILD = '2026.01.02.030405-0123456789ab';

/**
 The build the origin serves before it takes the release.
 */
const OLD_BUILD = '2025.01.02.030405-ba9876543210';

/**
 A poll interval a test can sit through and still tell from none.
 */
const POLL_INTERVAL_MILLISECONDS = 300;

/**
 An interval no test sits through, for the cases that must end without waiting it out.
 */
const LONG_INTERVAL_MILLISECONDS = 60_000;

/**
 A deadline far enough away for a few short polls.
 */
const DEADLINE_MILLISECONDS = 10_000;

/**
 A deadline a test waits for.
 */
const SHORT_DEADLINE_MILLISECONDS = 700;

/**
 How long one request may take.
 */
const REQUEST_TIMEOUT_MILLISECONDS = 5_000;

/**
 How early a Node timer may fire by the wall clock.
 */
const TIMER_TOLERANCE_MILLISECONDS = 5;

/**
 What the server answers one request with; nothing at all when `hangs` is set.
 */
type Answer = {
  readonly status?: number;
  readonly body?: string;
  readonly hangs?: boolean;
};

/**
 The answer of an origin that serves a build.

 @param build - Build its manifest names

 @returns The answer
 */
function serving(build: string,): Answer {
  return { body: JSON.stringify({ build, },), };
}

/**
 Starts an origin that gives one answer per request, the last one again and again.

 @param answers - Answers in order

 @returns Its manifest address, how many requests it got, and its disposal
 */
async function originAnswering(answers: readonly Answer[],) {
  /**
   Requests received so far.
   */
  const received = { requests: 0, };
  /**
   The server.
   */
  const server = createServer(function answer(
    _request,
    response: ServerResponse,
  ) {
    /**
     The answer of this request.
     */
    const next = answers[Math.min(
      received.requests,
      answers.length - 1,
    )] ?? {};
    received.requests += 1;
    if (next.hangs === true)
      return;
    response.writeHead(next.status ?? 200,);
    response.end(next.body ?? '',);
  },);
  server.listen(
    0,
    '127.0.0.1',
  );
  await once(
    server,
    'listening',
  );
  /**
   The port the system chose.
   */
  const { port, } = server.address() as AddressInfo;
  return {
    url: `http://127.0.0.1:${port}/site-build.json`,
    received,
    async [Symbol.asyncDispose](): Promise<void> {
      server.closeAllConnections();
      server.close();
      await once(
        server,
        'close',
      );
    },
  };
}

/**
 What a call refused with.

 @param call - Work that may refuse

 @returns What it threw, or nothing when it did not
 */
async function refusalOf(call: () => Promise<void>,): Promise<unknown> {
  try {
    await call();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

/**
 Waits for {@link BUILD} from an origin with the given times.

 @param answers - What the origin answers, in order

 @param pollIntervalMilliseconds - Time between answers and requests

 @param deadlineMilliseconds - How long the wait may last

 @param requestTimeoutMilliseconds - How long one request may take

 @returns How the wait ended, what it reported, how long it took and how often the origin was asked
 */
async function wait(
  {
    answers,
    pollIntervalMilliseconds = POLL_INTERVAL_MILLISECONDS,
    deadlineMilliseconds = DEADLINE_MILLISECONDS,
    requestTimeoutMilliseconds = REQUEST_TIMEOUT_MILLISECONDS,
  }: {
    readonly answers: readonly Answer[];
    readonly pollIntervalMilliseconds?: number;
    readonly deadlineMilliseconds?: number;
    readonly requestTimeoutMilliseconds?: number;
  },
) {
  await using origin = await originAnswering(answers,);
  /**
   Lines the wait said.
   */
  const lines: string[] = [];
  /**
   When the wait started.
   */
  const started = Date.now();
  /**
   What the wait refused with, when it did.
   */
  const refusal = await refusalOf(async function waitForBuild(): Promise<void> {
    await waitForOriginBuild({
      url: origin.url,
      build: BUILD,
      pollIntervalMilliseconds,
      deadlineMilliseconds,
      requestTimeoutMilliseconds,
      report: function keep(line: string,): void {
        lines.push(line,);
      },
    },);
  },);
  return {
    refusal,
    lines,
    deadlineMilliseconds,
    milliseconds: Date.now() - started,
    requests: origin.received.requests,
    url: origin.url,
  };
}

/**
 Waits for a build the origin never serves, under one deadline after another.

 @returns how the wait under each deadline went

 @example
 ```ts
 for await (const waited of refusalsUnderGrowingDeadlines()) console.log(waited.requests);
 ```
 */
async function* refusalsUnderGrowingDeadlines(): AsyncGenerator<Awaited<ReturnType<typeof wait>>> {
  for (const deadlineMilliseconds of [
    SHORT_DEADLINE_MILLISECONDS,
    DEADLINE_MILLISECONDS,
    LONG_INTERVAL_MILLISECONDS,
  ]) {
    yield wait({
      answers: [serving(OLD_BUILD,),],
      deadlineMilliseconds,
    },);
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: waitForOriginBuild.name,
      children: [
        it({
          name: 'ends at the first answer that is the build, without waiting an interval',
          fn: async () => {
            /**
             How the wait went.
             */
            const waited = await wait({
              answers: [serving(BUILD,),],
              pollIntervalMilliseconds: LONG_INTERVAL_MILLISECONDS,
              deadlineMilliseconds: LONG_INTERVAL_MILLISECONDS,
            },);
            expect(waited.refusal,).toBeUndefined();
            expect(waited.requests,).toBe(1,);
            expect(waited.lines,).toEqual([`${waited.url} answers build ${BUILD}, so the origin serves this publish.`,],);
            expect(waited.milliseconds,).toBeLessThan(DEADLINE_MILLISECONDS,);
          },
        },),
        it({
          name: 'waits an interval and asks again while the origin serves the old build',
          fn: async () => {
            /**
             How the wait went.
             */
            const waited = await wait({ answers: [serving(OLD_BUILD,), serving(BUILD,),], },);
            expect(waited.refusal,).toBeUndefined();
            expect(waited.requests,).toBe(2,);
            expect(waited.milliseconds,).toBeGreaterThanOrEqual(POLL_INTERVAL_MILLISECONDS - TIMER_TOLERANCE_MILLISECONDS,);
            expect(waited.lines.at(0,),).toBe(`${waited.url} answers build ${OLD_BUILD}, not ${BUILD}`,);
          },
        },),
        it({
          name: 'takes an error status, a body that is not JSON and one without a build as not yet',
          fn: async () => {
            /**
             How the wait went.
             */
            const waited = await wait({
              answers: [
                { status: 503, body: 'restarting', },
                { body: 'not json', },
                { body: 'null', },
                serving(BUILD,),
              ],
            },);
            expect(waited.refusal,).toBeUndefined();
            expect(waited.requests,).toBe(4,);
            expect(waited.lines.at(0,),).toBe(`HTTP 503 for ${waited.url}`,);
            expect(waited.lines.at(1,),).toContain(`${waited.url} could not be read: SyntaxError`,);
            expect(waited.lines.at(2,),).toBe(`${waited.url} answered without a build field`,);
          },
        },),
        it({
          name: 'refuses at the deadline with the last answer',
          fn: async () => {
            for await (const waited of refusalsUnderGrowingDeadlines()) {
              expect(waited.refusal,).toBeInstanceOf(OriginBehindError,);
              expect((waited.refusal as Error).message,).toContain(
                `The last answer read was: ${waited.url} answers build ${OLD_BUILD}, not ${BUILD}.`,
              );
              expect(waited.milliseconds,).toBeGreaterThanOrEqual(waited.deadlineMilliseconds - TIMER_TOLERANCE_MILLISECONDS,);
              // A busy machine can spend a short deadline on the first request, so the next deadline is longer.
              if (waited.requests > 1) return;
            }
            throw new Error('the wait asked only once under every deadline',);
          },
        },),
        it({
          name: 'cuts its last wait to what is left of the deadline',
          fn: async () => {
            /**
             How the wait went with an interval far past its deadline.
             */
            const waited = await wait({
              answers: [serving(OLD_BUILD,),],
              pollIntervalMilliseconds: LONG_INTERVAL_MILLISECONDS,
              deadlineMilliseconds: SHORT_DEADLINE_MILLISECONDS,
            },);
            expect(waited.refusal,).toBeInstanceOf(OriginBehindError,);
            expect(waited.requests,).toBe(1,);
            expect(waited.milliseconds,).toBeGreaterThanOrEqual(SHORT_DEADLINE_MILLISECONDS - TIMER_TOLERANCE_MILLISECONDS,);
            expect(waited.milliseconds,).toBeLessThan(DEADLINE_MILLISECONDS,);
          },
        },),
        it({
          name: 'gives up on a request that gets no answer and goes on',
          fn: async () => {
            /**
             How the wait went when the first request hangs.
             */
            const waited = await wait({
              answers: [{ hangs: true, }, serving(BUILD,),],
              requestTimeoutMilliseconds: SHORT_DEADLINE_MILLISECONDS,
            },);
            expect(waited.refusal,).toBeUndefined();
            expect(waited.requests,).toBe(2,);
            expect(waited.lines.at(0,),).toContain(`${waited.url} could not be read: TimeoutError`,);
          },
        },),
      ],
    },),
    describe({
      name: 'the origin wait step',
      children: [
        it({
          name: 'asks the address it is given for the build of this run and ends when it is served',
          fn: async () => {
            await using fixture = await createStepFixture();
            await using origin = await originAnswering([serving(BUILD,),],);
            /**
             What the step left.
             */
            const run = await runStepProgram({
              fixture,
              program: 'site-publish-wait-for-origin.ts',
              env: {
                BUILD,
                ORIGIN_BUILD_URL: origin.url,
              },
            },);
            expect(run.stderr,).toBe('',);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toBe(`${origin.url} answers build ${BUILD}, so the origin serves this publish.\n`,);
          },
        },),
      ],
    },),
  ],
},);
