/**
 Controls that no CachyOS image at Beam older than a day is used, through the
 built `mvm`, the stand-in `beam` command and a clock each case sets.

 No provider is asked anything: what the stand-in answers rests on no claim
 about what Beam really answers.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { currentBeamImageAsk, } from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
} from '../../fixture.cli-harness.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
} from '../beam/fixture.beam-world.ts';

//region Constants

/**
 Longest one case may take.
 */
const CASE_TIMEOUT_MS = 120_000;

/**
 Milliseconds in one minute.
 */
const MINUTE_MS = 60_000;

/**
 Milliseconds in one hour.
 */
const HOUR_MS: number = 60 * MINUTE_MS;

/**
 Milliseconds in the day an image may be used.
 */
const DAY_MS: number = 24 * HOUR_MS;

/**
 Time the first create of a case runs at: an hour before a midnight, so a case
 reading ages from midnight would tell.
 */
const FIRST_MS: number = Date.parse('2026-12-23T23:00:00Z',);

/**
 Module a child loads first, which stops its clock at the time the case names.
 */
const CLOCK_MODULE: string = [
  'const at = Number(process.env.MVM_TEST_CLOCK_MS);',
  'Date.now = function clockOfTheCase() {',
  '  return at;',
  '};',
  '',
].join('\n',);

//endregion Constants

//region Helpers

/**
 One create of a case.
 */
type Step = {
  /**
   Time the create runs at.
   */
  readonly atMs: number;
  /**
   Words the stand-in's build fails with, when it is to fail.
   */
  readonly buildFails?: string;
  /**
   Text written over the newest record before this create.
   */
  readonly recordBefore?: string;
};

/**
 Runs `create --image cachyos-plain` once for each step, against one home and one
 stand-in world.

 @param steps - creates in order

 @returns each create's result, the Containerfile text of each build asked for,
 and the image each container was started from

 @example
 ```ts
 const ran = await createAt([{ atMs: FIRST_MS }]);
 ```
 */
async function createAt(steps: readonly Step[],) {
  await using sandbox = await createSandbox({},);
  /**
   State directory of this case's stand-in.
   */
  const state = await prepareBeamWorld({
    machines: {},
    sandbox,
  },);
  /**
   Module that sets the clock.
   */
  const clockModule = join(
    sandbox.home,
    'clock-of-the-case.ts',
  );
  await writeFile(
    clockModule,
    CLOCK_MODULE,
  );
  /**
   Folder mvm keeps the numbered folders in.
   */
  const askFolder = join(
    sandbox.home,
    '.cache',
    'mvm',
    'beam-container-cachyos-plain-images',
  );
  /**
   Each create's result in order.
   */
  const results: Awaited<ReturnType<typeof runCli>>[] = [];
  for (const [index, step,] of steps.entries()) {
    /**
     World as the create before left it, without its failure.
     */
    // oxlint-disable-next-line no-await-in-loop -- a later create reads what an earlier one left
    const { imageBuildFails: _earlier, ...world } = await readBeamWorld({ state, },);
    // oxlint-disable-next-line no-await-in-loop -- as the read before it
    await writeFile(
      join(
        state,
        'world.json',
      ),
      JSON.stringify({
        ...world,
        ...((step.buildFails === undefined) ? {} : { imageBuildFails: step.buildFails, }),
      },),
    );
    if (step.recordBefore !== undefined) {
      /**
       Numbers taken so far.
       */
      // oxlint-disable-next-line no-await-in-loop -- as the writes before it
      const numbers = (await readdir(askFolder,)).map(Number,);
      // oxlint-disable-next-line no-await-in-loop -- as the listing before it
      await writeFile(
        join(
          askFolder,
          String(Math.max(...numbers,),),
          'ask.json',
        ),
        step.recordBefore,
      );
    }
    // oxlint-disable-next-line no-await-in-loop -- one create at a time
    results.push(await runCli({
      args: [
        '--backend',
        'beam-container',
        'create',
        '--image',
        'cachyos-plain',
        `dev-0${String(index,)}`,
      ],
      backendWords: [],
      env: {
        ...beamEnv({ state, }),
        MVM_TEST_CLOCK_MS: String(step.atMs,),
        NODE_OPTIONS: `--import=${clockModule}`,
      },
      sandbox,
    },),);
  }
  /**
   Builds the stand-in was asked for.
   */
  const builds = (await readBeamWorld({ state, },))
    .imageBuilds
    ?? [];
  return {
    built: builds.map(function textOf(build,) {
      return build.text;
    },),
    results,
    started: (await beamCalls({ state, },)).flatMap(function imageOf(call,) {
      return call.includes('--image-id',) ? [call[call.indexOf('--image-id',) + 1],] : [];
    },),
    records: await Promise.all(
      (await readdir(askFolder,)).map(async function recordOf(number,) {
        return await readFile(
          join(
            askFolder,
            number,
            'ask.json',
          ),
          'utf8',
        );
      },),
    ),
  };
}

/**
 Runs two creates a time apart and says whether the second asked for a new image.

 @param laterMs - time of the second create

 @param recordBefore - text written over the record before the second create

 @returns what {@link createAt} returns

 @example
 ```ts
 const ran = await twoCreates({ laterMs: FIRST_MS + HOUR_MS });
 ```
 */
async function twoCreates({
  laterMs,
  recordBefore,
}: {
  readonly laterMs: number;
  readonly recordBefore?: string;
},) {
  return await createAt([
    { atMs: FIRST_MS, },
    {
      atMs: laterMs,
      ...((recordBefore === undefined) ? {} : { recordBefore, }),
    },
  ],);
}

/**
 Asserts that two creates both worked and each had an image of its own.

 @param ran - what {@link createAt} returned

 @example
 ```ts
 expectNewImage(await twoCreates({ laterMs: FIRST_MS + DAY_MS }));
 ```
 */
function expectNewImage(ran: Awaited<ReturnType<typeof createAt>>,): void {
  /**
   Exit code of each create.
   */
  const codes = ran.results
    .map(function codeOf(result,) {
      return result.exitCode;
    },);
  expect(codes,).toEqual([
    0,
    0,
  ],);
  expect(ran.built[1],).not.toBe(ran.built[0],);
  expect(ran.started[1],).not.toBe(ran.started[0],);
  expect(ran.results[1]?.stdout,).toContain('Beam is asked to build a new one',);
}

//endregion Helpers

await describe({
  name: 'how old a CachyOS image at Beam may be',
  children: [
    it({
      name: 'uses the image for the rest of its day, over midnight, and says how old it is',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        const ran = await twoCreates({ laterMs: (FIRST_MS + DAY_MS) - MINUTE_MS, },);
        expect(ran.built[1],).toBe(ran.built[0],);
        expect(ran.started[1],).toBe(ran.started[0],);
        expect(ran.results[0]?.stdout,).toContain('Beam is asked to build a new one',);
        expect(ran.results[0]?.stdout,).toContain('44 seconds',);
        expect(ran.results[1]?.stdout,).toContain('which is 23 hours old',);
        expect(ran.results[1]?.stdout,).not.toContain('build a new one',);
      },
    },),
    it({
      name: 'has a new image built once the last one is a day old, in a RUN line of its own',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        const ran = await twoCreates({ laterMs: FIRST_MS + DAY_MS, },);
        expectNewImage(ran,);
        // A difference outside the RUN line would let a builder reuse the layer of old packages.
        const [first, second,] = ran.built.map(function runLine(text,) {
          return text.split('\n',)
            .find(function isRun(line,) {
              return line.startsWith('RUN ',);
            },);
        },);
        expect(second,).not.toBe(first,);
        expect(ran.records,).toHaveLength(2,);
      },
    },),
    it({
      name: 'has a new image built when the clock was set back to before the image was asked for',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        expectNewImage(await twoCreates({ laterMs: FIRST_MS - HOUR_MS, },),);
      },
    },),
    it({
      name: 'has a new image built when the record says the image was asked for later than now',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        // As a clock set back during a build leaves it: asked later than it was last seen.
        expectNewImage(await twoCreates({
          laterMs: FIRST_MS + HOUR_MS,
          recordBefore: JSON.stringify({
            askedAtMs: FIRST_MS + (2 * DAY_MS),
            imageId: 'image-standin-earlier',
            seenAtMs: FIRST_MS,
          },),
        },),);
      },
    },),
    it({
      name: 'has a new image built when the clock was set back to before the image was last used',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        const ran = await createAt([
          { atMs: FIRST_MS, },
          { atMs: FIRST_MS + (10 * HOUR_MS), },
          { atMs: FIRST_MS + (5 * HOUR_MS), },
        ],);
        expect(ran.started[1],).toBe(ran.started[0],);
        expect(ran.started[2],).not.toBe(ran.started[1],);
      },
    },),
    ...[
      '{"askedAtMs":',
      '{}',
    ].map(function unreadable(recordBefore,) {
      return it({
        name: `has a new image built when the record holds ${recordBefore}`,
        timeout: CASE_TIMEOUT_MS,
        fn: async () => {
          expectNewImage(await twoCreates({
            laterMs: FIRST_MS + HOUR_MS,
            recordBefore,
          },),);
        },
      },);
    },),
    it({
      name: 'does not take an image whose build failed for one that stands, and has it built by the next create',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        const ran = await createAt([
          {
            atMs: FIRST_MS,
            buildFails: 'error: failed to synchronize all databases',
          },
          { atMs: FIRST_MS + HOUR_MS, },
        ],);
        expect(ran.results[0]?.exitCode,).not.toBe(0,);
        expect(ran.results[1]?.exitCode,).toBe(0,);
        expect(ran.results[1]?.stdout,).toContain('Beam is asked to build a new one',);
        expect(ran.built,).toHaveLength(2,);
        expect(ran.started,).toHaveLength(1,);
      },
    },),
    ...[
      {
        standing: 'none',
        seed: false,
      },
      {
        standing: 'one a day old',
        seed: true,
      },
    ].map(function atOnce({
      seed,
      standing,
    },) {
      return it({
        name: `gives creates that look at the same moment one image to ask for, with ${standing} standing`,
        fn: async ctx => {
          // A clock that moves at every look, so two asks of their own would never carry the same time.
          let clockMs = Date.now();
          ctx.sinon.stub(Date, 'now',).callsFake(function laterAtEveryLook() {
            clockMs += 1;
            return clockMs;
          },);
          await using sandbox = await createSandbox({},);
          const askFolder = join(
            sandbox.home,
            'asks',
          );
          if (seed) {
            const old = await currentBeamImageAsk({ askFolder, },);
            await writeFile(
              join(
                old.folder,
                'ask.json',
              ),
              JSON.stringify({
                askedAtMs: Date.now() - DAY_MS,
                imageId: 'old',
                seenAtMs: Date.now() - DAY_MS,
              },),
            );
          }
          const asks = await Promise.all(
            [
              1,
              2,
              3,
              4,
            ].map(async function look() {
              return await currentBeamImageAsk({ askFolder, },);
            },),
          );
          /**
           Time each ask would write into its Containerfile.
           */
          const times = asks.map(function timeOf(ask,) {
            return ask.askedAtMs;
          },);
          expect(new Set(times,).size,).toBe(1,);
          expect((await readdir(askFolder,)).toSorted(),).toEqual(seed ? ['1', '2',] : ['1',],);
        },
      },);
    },),
  ],
},);
