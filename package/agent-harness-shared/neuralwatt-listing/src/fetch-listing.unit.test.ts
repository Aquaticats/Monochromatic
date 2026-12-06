import {
  execFile,
} from 'node:child_process';
import { join, } from 'node:path';
import { stderr, } from 'node:process';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  fetchNeuralWattListing,
  isRecord,
  NeuralWattListingError,
  NEURALWATT_LISTING_URL,
} from '../dist/final/node/index.mjs';

//region The fixture this file spawns

/**
 The fixture that reads the listing with nothing else holding its process open, which is the one
 shape in which the read's own bound decides how its process ends.
 */
const FIXTURE = join(
  import.meta.dirname,
  'a-bounded-read-with-nothing-else-pending.fixture.ts',
);

/**
 Milliseconds the fixture's process may take before this file ends it: far above the 5 ms bound
 and the few milliseconds a node start costs on a loaded host, so a slow start reads as a slow
 start and never as a signal a read waits on forever.
 */
const FIXTURE_DEADLINE_MS = 30_000;

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 The generic `promisify(execFile)` form trips `strict-void-return`
 (`doc/troubleshooting/oxlint-promisify-void-return.md`).
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs the fixture without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 One arm the fixture plays: a read that ends at its bound, or one that answers.
 */
type FixtureArm = 'bound' | 'answers';

/**
 What one fixture run ended with, and what it wrote on each stream.
 */
type FixtureOutcome = {
  /**
   Status the process ended with, absent when it was ended before it exited.
   */
  readonly status?: number;
  /**
   What the run wrote on standard output, which holds the listing a read answered with.
   */
  readonly stdout: string;
  /**
   What the run wrote on standard error, which holds the failure a read threw.
   */
  readonly stderr: string;
};

/**
 Runs one arm of the fixture in a process of its own, ended at the deadline when it overruns it.

 @param arm - the arm to play

 @returns the status the run ended with, and what it wrote on each stream
 */
async function theFixtureIn({ arm, }: { readonly arm: FixtureArm },): Promise<FixtureOutcome> {
  try {
    const done = await execFileAsync(process.execPath, [FIXTURE, arm,], {
      encoding: 'utf8',
      timeout: FIXTURE_DEADLINE_MS,
      killSignal: 'SIGKILL',
    },);
    return { status: 0, stdout: done.stdout, stderr: done.stderr, };
  }
  catch (error) {
    if (!isRecord(error,))
      return { stdout: '', stderr: String(error,), };
    /**
     The failure's own fields: the status the child ended with, and what it wrote.
     */
    const { code, stdout: standardOutput, stderr: standardError, } = error;
    return {
      ...((typeof code) === 'number' ? { status: code, } : {}),
      stdout: ((typeof standardOutput) === 'string') ? standardOutput : '',
      stderr: ((typeof standardError) === 'string') ? standardError : '',
    };
  }
}

/**
 Writes the fixture's own words into this run's log, so a red names the status the child ended
 with, Node's own warning and every line the child wrote, instead of an assertion's summary of
 them.

 @param arm - the arm the fixture played

 @param outcome - what the child ended with and wrote
 */
function recordTheChild({ arm, outcome, }: {
  readonly arm: FixtureArm;
  readonly outcome: FixtureOutcome;
},): void {
  stderr.write(`[the ${arm} arm of the bounded-read fixture] exit ${String(outcome.status,)}\n`,);
  stderr.write(`[its standard output]\n${outcome.stdout}`,);
  stderr.write(`[its standard error]\n${outcome.stderr}`,);
}

//endregion The fixture this file spawns

await describe({
  name: fetchNeuralWattListing.name,
  children: [
    //region Success

    it({
      name: 'returns the listing entries the endpoint sent, dropping non-record members',
      fn: async () => {
        const listing = await fetchNeuralWattListing({
          fetcher: async ({ url, }) => {
            expect(url,).toBe(NEURALWATT_LISTING_URL,);
            return {
              ok: true,
              status: 200,
              json: async () => ({ data: [{ id: 'a', }, 5, null, 'x',], }),
            };
          },
        },);
        expect(listing,).toHaveLength(1,);
        expect(listing[0]?.id,).toBe('a',);
      },
    },),

    it({
      name: 'reads the listing endpoint through the default fetcher',
      fn: async ctx => {
        const fake = ctx.sinon.stub(globalThis, 'fetch',).callsFake(
          async () => new Response('{"data": []}', { status: 200, },),
        );
        const listing = await fetchNeuralWattListing({ timeoutMs: 2_000, },);
        expect(fake,).toHaveBeenCalledTimes(1,);
        expect(fake.firstCall?.args[0],).toBe(NEURALWATT_LISTING_URL,);
        expect(fake.firstCall?.args[1]?.signal,).toBeInstanceOf(AbortSignal,);
        expect(listing,).toEqual([],);
      },
    },),

    //endregion Success

    //region Failures

    it({
      name: 'throws a listing error naming the HTTP status when the endpoint answers non-OK',
      fn: async () => {
        let caught: unknown;
        try {
          await fetchNeuralWattListing({
            fetcher: async () => ({
              ok: false,
              status: 503,
              json: async () => ({}),
            }),
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(NeuralWattListingError,);
        expect((caught as Error).message,)
          .toBe(`NeuralWatt listing GET ${NEURALWATT_LISTING_URL} failed: HTTP 503`,);
      },
    },),

    it({
      name: 'throws a listing error when the body is not a record',
      fn: async () => {
        let caught: unknown;
        try {
          await fetchNeuralWattListing({
            fetcher: async () => ({
              ok: true,
              status: 200,
              json: async () => 5,
            }),
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(NeuralWattListingError,);
        expect((caught as Error).message,)
          .toBe(`NeuralWatt listing GET ${NEURALWATT_LISTING_URL} failed: response carries no model list`,);
      },
    },),

    it({
      name: 'throws a listing error when the body carries no model list',
      fn: async () => {
        let caught: unknown;
        try {
          await fetchNeuralWattListing({
            fetcher: async () => ({
              ok: true,
              status: 200,
              json: async () => ({ data: 'not a list', }),
            }),
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(NeuralWattListingError,);
        expect((caught as Error).message,)
          .toBe(`NeuralWatt listing GET ${NEURALWATT_LISTING_URL} failed: response carries no model list`,);
      },
    },),

    it({
      name: 'wraps a transport rejection with its cause',
      fn: async () => {
        const transportFailure = new Error('connection refused',);
        let caught: unknown;
        try {
          await fetchNeuralWattListing({
            fetcher: async () => {
              throw transportFailure;
            },
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(NeuralWattListingError,);
        expect((caught as Error).cause,).toBe(transportFailure,);
        expect((caught as Error).message,)
          .toBe(`NeuralWatt listing GET ${NEURALWATT_LISTING_URL} failed at the transport step`,);
      },
    },),

    it({
      name: 'wraps a body parse rejection with its cause',
      fn: async () => {
        const parseFailure = new Error('invalid json',);
        let caught: unknown;
        try {
          await fetchNeuralWattListing({
            fetcher: async () => ({
              ok: true,
              status: 200,
              json: async () => {
                throw parseFailure;
              },
            }),
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(NeuralWattListingError,);
        expect((caught as Error).cause,).toBe(parseFailure,);
      },
    },),

    it({
      name: 'aborts and wraps the fetch when the bound expires',
      fn: async () => {
        let caught: unknown;
        let aborted = false;
        try {
          await fetchNeuralWattListing({
            timeoutMs: 5,
            fetcher: ({ signal, }) => new Promise((_resolve, reject) => {
              signal.addEventListener('abort', () => {
                aborted = true;
                reject(new Error('aborted by timeout',),);
              },);
            }),
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(aborted,).toBe(true,);
        expect(caught,).toBeInstanceOf(NeuralWattListingError,);
        expect((caught as Error).message,)
          .toBe(`NeuralWatt listing GET ${NEURALWATT_LISTING_URL} failed at the transport step`,);
      },
    },),

    //endregion Failures

    //region The bound a process waits on

    it({
      name: 'ends its process at the bound, and not on an await nothing settles',
      fn: async () => {
        const outcome = await theFixtureIn({ arm: 'bound', },);
        recordTheChild({ arm: 'bound', outcome, },);
        expect(outcome.status,).toBe(0,);
        expect(outcome.stdout,).toBe('',);
        expect(outcome.stderr,).toContain('the read threw NeuralWattListingError:',);
        expect(outcome.stderr,).toContain('its cause is named: TimeoutError',);
        expect(outcome.stderr,).toContain('timers keeping this process alive once the read settled: 0',);
        expect(outcome.stderr,).not.toContain('Detected unsettled top-level await',);
      },
    },),

    it({
      name: 'answers its process with the listing and leaves no timer behind',
      fn: async () => {
        const outcome = await theFixtureIn({ arm: 'answers', },);
        recordTheChild({ arm: 'answers', outcome, },);
        expect(outcome.status,).toBe(0,);
        expect(outcome.stdout,).toBe('the read answered, and its entries are: answered-model\n',);
        expect(outcome.stderr,).toBe('timers keeping this process alive once the read settled: 0\n',);
      },
    },),

    //endregion The bound a process waits on
  ],
},);
