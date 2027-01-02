/**
 A list of machine types that does not arrive whole, against the stand-in
 `gcloud`: the answer says how the command ended, the list is asked for once
 more, and no message quotes more of it than a person reads.

 The half a stand-in writes is made up; the lists that arrived cut off on
 2026-12-24 were 11 to 18 megabytes and stopped inside an entry (issue 7302).

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  GcloudAnswerNotWholeError,
  gcloudFailureText,
  gcloudZoneFailuresOf,
  listGcloudMachineTypes,
  MACHINE_TYPES_LIST_TIMEOUT_MS,
  maskGcloudText,
  parseGcloudJson,
  QUOTED_END_CHARACTERS,
  runGcloud,
  type GcloudAnswer,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
} from '../../fixture.cli-harness.ts';
import {
  boundLongEnough,
  HANG_LIMIT_MS,
  it,
} from '../../fixture.test-limits.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  type GcloudWorld,
} from './fixture.gcloud-world.ts';

//region Helpers

/**
 Machine type records of the listing measured on 2026-12-25.
 */
const REAL_LIST_TYPES = 38_633;

/**
 Bytes of that listing with every field, as `gcloud` 596.0.1 printed it.
 */
const REAL_LIST_BYTES = 22_479_386;

/**
 Characters of description that bring the stand-in's records to the size of a
 real one.
 */
const DESCRIPTION_CHARACTERS = Math.ceil(REAL_LIST_BYTES / REAL_LIST_TYPES,);

/**
 The one zone of these cases.
 */
const ZONE = 'us-central1-a';

/**
 The words that ask the stand-in for every type of the zone.
 */
const LIST_WORDS = [
  'compute',
  'machine-types',
  'list',
  `--zones=${ZONE}`,
] as const;

/**
 The project of the cases that call the built functions.
 */
const PROJECT = {
  id: 'blue-example-project',
  projectArgs: [],
  shortForm: 'bl...',
} as const;

/**
 Machine types for one case.

 @param count - how many

 @returns that many types of the zone
 */
function madeTypes(count: number,) {
  return Array.from(
    { length: count, },
    function oneType(
      _,
      index,
    ) {
      return {
        guestCpus: 4,
        memoryMb: 8_192,
        name: `n4-made-${String(index,)}`,
        zone: ZONE,
      };
    },
  );
}

/**
 Types of a list whose half is many times what a message quotes.
 */
const TYPES = madeTypes(1_000,);

/**
 One case's stand-in and sandbox. It names the stand-in in this process's own
 environment too, for the cases that call the built functions, so the suites
 that do run one case at a time.

 @param world - scenario beside the zone and its types

 @returns how to run `mvm sizes`, and the type questions asked
 */
async function standIn(world: GcloudWorld,) {
  /**
   Sandbox of this case.
   */
  const sandbox = await createSandbox({},);
  /**
   State directory of the stand-in.
   */
  const state = await prepareGcloudWorld({
    sandbox,
    world: {
      machineTypes: TYPES,
      zones: [{
        name: ZONE,
        region: 'us-central1',
      },],
      ...world,
    },
  },);
  return {
    nameInThisProcess: function nameInThisProcess(): void {
      Object.assign(
        process.env,
        gcloudEnv({ state, }),
      );
    },
    sizes: async function sizes() {
      return await runCli({
        args: ['sizes',],
        backendWords: [
          '--backend',
          'gcloud',
        ],
        env: gcloudEnv({ state, }),
        sandbox,
      },);
    },
    typeQuestions: async function typeQuestions() {
      return (await gcloudCalls({ state, },)).filter(function isTypes(call,) {
        return call[1] === 'machine-types';
      },);
    },
    [Symbol.asyncDispose]: async function dispose() {
      await sandbox[Symbol.asyncDispose]();
    },
  };
}

/**
 What reading a listing's answer threw.

 @param answer - answer to read

 @returns the message

 @throws Error when the answer was read after all
 */
function refusalOf(answer: GcloudAnswer,): string {
  try {
    parseGcloudJson({
      answer,
      what: 'machine-types list',
    },);
  }
  catch (error: unknown) {
    expect(error,).toBeInstanceOf(GcloudAnswerNotWholeError,);
    return String(error,);
  }
  throw new Error('a list that did not arrive whole was read',);
}

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: runGcloud.name,
      children: [
        it({
          name: 'reads a list of the real one\'s size, written a piece at a time, to its end',
          fn: async () => {
            await using made = await standIn({
              machineTypeDescriptionCharacters: DESCRIPTION_CHARACTERS,
              machineTypes: madeTypes(REAL_LIST_TYPES,),
              machineTypesArrivals: ['pieces',],
            },);
            made.nameInThisProcess();
            /**
             What the command answered.
             */
            const answer = await runGcloud({
              args: LIST_WORDS,
              deadlineMs: HANG_LIMIT_MS,
            },);
            expect(answer.status,).toBe(0,);
            expect(answer.signalName,).toBeUndefined();
            expect(answer.timedOut,).toBe(false,);
            expect(answer.stdout.length,).toBeGreaterThan(REAL_LIST_BYTES,);
            expect(parseGcloudJson({
              answer,
              what: 'machine-types list',
            },),).toHaveLength(REAL_LIST_TYPES,);
          },
        },),
        it({
          name: 'answers the signal that ended a command in the middle of its list, which is named',
          fn: async () => {
            await using made = await standIn({ machineTypesArrivals: ['killed',], },);
            made.nameInThisProcess();
            /**
             What the command answered.
             */
            const answer = await runGcloud({
              args: LIST_WORDS,
              deadlineMs: HANG_LIMIT_MS,
            },);
            expect(answer.status,).toBeUndefined();
            expect(answer.signalName,).toBe('SIGKILL',);
            expect(answer.timedOut,).toBe(false,);
            /**
             What the message says.
             */
            const said = refusalOf(answer,);
            expect(said,).toContain('was ended by SIGKILL before it finished; what had arrived: ',);
            expect(said,).toContain(`${String(answer.stdout.length,)} bytes of its JSON answer`,);
            expect(said,).not.toContain('guestCpus',);
          },
        },),
        it({
          name: 'says its deadline ended a command that was still writing its list',
          fn: async () => {
            await boundLongEnough({
              firstBoundMs: 2_000,
              reached: async function reached(deadlineMs,) {
                await using made = await standIn({ machineTypesArrivals: ['hangs',], },);
                made.nameInThisProcess();
                /**
                 What the command answered.
                 */
                const answer = await runGcloud({
                  args: LIST_WORDS,
                  deadlineMs,
                },);
                // A bound too short for the stand-in to start ends it with nothing written.
                if (answer.stdout === '')
                  return false;
                expect(answer.status,).toBeUndefined();
                expect(answer.signalName,).toBe('SIGKILL',);
                expect(answer.timedOut,).toBe(true,);
                expect(refusalOf(answer,),).toContain('did not finish before its deadline and was ended',);
                return true;
              },
            },);
          },
        },),
        it({
          name: 'leaves a list a command cut off by itself to be read as cut off',
          fn: async () => {
            await using made = await standIn({ machineTypesArrivals: ['cut',], },);
            made.nameInThisProcess();
            /**
             What the command answered.
             */
            const answer = await runGcloud({
              args: LIST_WORDS,
              deadlineMs: HANG_LIMIT_MS,
            },);
            expect(answer.status,).toBe(0,);
            expect(refusalOf(answer,),).toContain('printed JSON that is cut off or damaged',);
          },
        },),
      ],
    },),
    describe({
      name: listGcloudMachineTypes.name,
      children: [
        it({
          name: 'gives the listing its own bound, longer than another listing\'s',
          fn: async ctx => {
            await using made = await standIn({},);
            made.nameInThisProcess();
            /**
             Watches the bounds commands are given.
             */
            const bound = ctx.sinon.spy(
              AbortSignal,
              'timeout',
            );
            await listGcloudMachineTypes({
              project: PROJECT,
              zones: [ZONE,],
            },);
            expect(bound,).toHaveBeenCalledExactlyOnceWith(MACHINE_TYPES_LIST_TIMEOUT_MS,);
          },
        },),
        it({
          name: 'asks once more when its deadline ended the first list, and answers from the second',
          fn: async () => {
            await boundLongEnough({
              firstBoundMs: 2_000,
              reached: async function reached(deadlineMs,) {
                await using made = await standIn({
                  machineTypes: TYPES.slice(
                    0,
                    2,
                  ),
                  machineTypesArrivals: ['hangs',],
                },);
                made.nameInThisProcess();
                try {
                  /**
                   The types the second question brought.
                   */
                  const types = await listGcloudMachineTypes({
                    deadlineMs,
                    project: PROJECT,
                    zones: [ZONE,],
                  },);
                  expect(types,).toHaveLength(2,);
                }
                catch (error: unknown) {
                  // A bound too short for a stand-in to start ends the answering question too.
                  if (error instanceof GcloudAnswerNotWholeError)
                    return false;
                  throw error;
                }
                return (await made.typeQuestions()).length === 2;
              },
            },);
          },
        },),
      ],
    },),
    describe({
      name: 'gcloud sizes over a list that arrives cut off',
      children: [
        it({
          name: 'asks for the fields mvm reads and no others',
          fn: async () => {
            await using made = await standIn({},);
            /**
             The listing.
             */
            const listed = await made.sizes();
            expect(listed.stdout,).toContain(`${String(TYPES.length,)} machine types fit`,);
            /**
             The type questions asked.
             */
            const questions = await made.typeQuestions();
            expect(questions,).toHaveLength(1,);
            expect(questions[0],).toContain('--format=json(name,zone,guestCpus,memoryMb,architecture,accelerators)',);
          },
        },),
        ...([
          [
            'killed',
            'was ended by SIGKILL before it finished',
          ],
          [
            'cut',
            'printed JSON that is cut off or damaged',
          ],
        ] as const).map(function onceMore([
          arrival,
          words,
        ],) {
          return it({
            name: `asks once more for a list that arrived ${arrival}, and answers from the second`,
            fn: async () => {
              await using made = await standIn({ machineTypesArrivals: [arrival,], },);
              /**
               The listing.
               */
              const listed = await made.sizes();
              expect(listed.exitCode,).toBe(0,);
              expect(listed.stdout,).toContain(`${String(TYPES.length,)} machine types fit`,);
              expect(listed.stderr,).toContain(words,);
              expect(listed.stderr,).toContain('asking for the machine types once more',);
              expect(await made.typeQuestions(),).toHaveLength(2,);
            },
          },);
        },),
        it({
          name: 'gives up after two lists that were ended, saying how much had arrived and none of it',
          fn: async () => {
            await using made = await standIn({ machineTypesArrivals: [
              'killed',
              'killed',
              'killed',
            ], },);
            /**
             The listing.
             */
            const listed = await made.sizes();
            expect(listed.exitCode,).not.toBe(0,);
            expect(listed.stderr,).toContain('was ended by SIGKILL before it finished; what had arrived: ',);
            expect(listed.stderr,).toContain('bytes of its JSON answer',);
            expect(listed.stderr,).not.toContain('guestCpus',);
            expect(listed.stderr,).not.toContain('printed no JSON',);
            // The warning and the refusal quote two ends each; the rest of the output is far shorter than that again.
            expect(listed.stderr.length,).toBeLessThan(QUOTED_END_CHARACTERS * 8,);
            expect(await made.typeQuestions(),).toHaveLength(2,);
          },
        },),
        it({
          name: 'asks once when gcloud refuses',
          fn: async () => {
            await using made = await standIn({ machineTypesFails: 'the stand-in refuses', },);
            /**
             The listing.
             */
            const listed = await made.sizes();
            expect(listed.stderr,).toContain('exited 1',);
            expect(await made.typeQuestions(),).toHaveLength(1,);
          },
        },),
      ],
    },),
    describe({
      name: maskGcloudText.name,
      children: [
        it({
          name: 'quotes whole a text its two ends cover, and says how much of how much it left out of a longer one',
          fn: async () => {
            /**
             The longest text quoted whole.
             */
            const covered = 'a '.repeat(QUOTED_END_CHARACTERS,);
            expect(maskGcloudText({ text: covered, },),).toBe(covered,);
            expect(maskGcloudText({ text: `${covered}b`, },),).toContain(
              `[... 1 of ${String(covered.length + 1,)} bytes left out ...]`,
            );
          },
        },),
        it({
          name: 'bounds the joined words of many zones that did not answer',
          fn: async () => {
            /**
             Warning naming more failed requests than a message quotes.
             */
            const stderr = `WARNING: Some requests did not succeed.\n${' - a zone did not answer\n'.repeat(500,)}`;
            /**
             The one failure read from it.
             */
            const [failure,] = gcloudZoneFailuresOf({
              answer: {
                status: 0,
                stderr,
                stdout: '[]',
                timedOut: false,
              },
              what: 'machine-types list',
            },);
            expect(failure?.message,).toContain('bytes left out',);
          },
        },),
      ],
    },),
    describe({
      name: gcloudFailureText.name,
      children: [
        it({
          name: 'says how a command was ended before the words it wrote',
          fn: async () => {
            expect(gcloudFailureText({ answer: {
              signalName: 'SIGKILL',
              stderr: 'half a sentence',
              stdout: '',
              timedOut: true,
            }, },),).toBe('the command was stopped at its deadline before it finished; it wrote: half a sentence',);
            expect(gcloudFailureText({ answer: {
              signalName: 'SIGTERM',
              stderr: 'half a sentence',
              stdout: '',
              timedOut: false,
            }, },),).toBe('the command was ended by SIGTERM before it finished; it wrote: half a sentence',);
            expect(gcloudFailureText({ answer: {
              signalName: 'SIGTERM',
              stderr: '',
              stdout: '',
              timedOut: false,
            }, },),).toBe('the command was ended by SIGTERM and wrote nothing',);
          },
        },),
      ],
    },),
  ],
},);
