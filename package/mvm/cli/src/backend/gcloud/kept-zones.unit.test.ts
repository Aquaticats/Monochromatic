/**
 The zone list kept on disk for `sizes`: when it is used, when it is asked
 anew, and what is written.

 Google Cloud's answer is handed in, and so is the clock: no command runs and
 nothing waits.

 @module
 */

import {
  mkdtemp,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { basename, join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  GcloudAnswerNotWholeError,
  KEPT_MACHINE_TYPES_MAX_AGE_MS,
  keptGcloudZones,
} from '../../../dist/final/node/index.mjs';

//region Helpers

/**
 Project of every case; its id must never reach the file or its name.
 */
const PROJECT = {
  id: 'blue-example-project',
  projectArgs: [],
  shortForm: 'bl...',
} as const;

/**
 Zones of every case, as a listing reads them.
 */
const ZONES = [
  {
    name: 'northamerica-northeast1-a',
    region: 'northamerica-northeast1',
    status: 'UP',
  },
  {
    name: 'us-central1-a',
    region: 'us-central1',
    status: 'UP',
  },
] as const;

/**
 The moment of the first read.
 */
const FIRST = new Date('2026-12-24T12:00:00Z',);

/**
 One case's folder and a stand-in for the zone question.

 @returns the folder, the answer state and the read function
 */
async function keptCase(): Promise<{
  readonly dir: string;
  readonly asked: number[];
  readonly state: { answer: 'half' | 'refused' | 'whole'; };
  readonly read: (now?: Date,) => Promise<readonly string[]>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   Folder of the kept zone list.
   */
  const dir = await mkdtemp(join(
    scratchRoot(),
    'mvm-kept-zones-',
  ),);
  /**
   Questions asked so far.
   */
  const asked: number[] = [];
  /**
   What the next question answers.
   */
  const state: { answer: 'half' | 'refused' | 'whole'; } = { answer: 'whole', };
  return {
    asked,
    dir,
    read: async function read(now: Date = FIRST,) {
      /**
       What the question answered.
       */
      const zones = await keptGcloudZones({
        ask: async function ask() {
          asked.push(1,);
          if (state.answer === 'half')
            throw new GcloudAnswerNotWholeError('the gcloud command for zones list printed JSON that is cut off or damaged',);
          if (state.answer === 'refused')
            throw new Error('the gcloud command for zones list exited 1: PERMISSION_DENIED',);
          return ZONES;
        },
        dir,
        now,
        project: PROJECT,
      },);
      return zones;
    },
    state,
    [Symbol.asyncDispose]: async function dispose() {
      await rm(
        dir,
        { force: true, recursive: true, },
      );
    },
  };
}

/**
 The one file a case's folder holds.

 @param dir - folder of the case

 @returns its path
 */
async function onlyFile(dir: string,): Promise<string> {
  /**
   Everything in the folder.
   */
  const names = await readdir(dir,);
  expect(names,).toHaveLength(1,);
  return join(
    dir,
    names[0] ?? '',
  );
}

//endregion Helpers

await describe({
  name: '',
  children: [
    describe({
      name: keptGcloudZones.name,
      children: [
        it({
          name: 'asks once, keeps one file whose name and content hold no project id, and uses it up to a day later',
          fn: async () => {
            await using made = await keptCase();
            expect(await made.read(),).toEqual(ZONES.map(function nameOf(zone,) {
              return zone.name;
            },),);
            /**
             The kept zone list.
             */
            const path = await onlyFile(made.dir,);
            expect(path,).not.toContain(PROJECT.id,);
            /**
             File name of the kept zone list.
             */
            const name = basename(path,);
            expect(name.startsWith('zones-',),).toBe(true,);
            expect(name.endsWith('.shape-1.json',),).toBe(true,);
            /**
             Its content as written.
             */
            const content = await readFile(
              path,
              'utf8',
            );
            expect(content,).not.toContain(PROJECT.id,);
            expect(JSON.parse(content,),).toEqual({
              readAt: FIRST.toISOString(),
              zones: ZONES,
            },);
            /**
             The last moment the answer is young enough.
             */
            const lastMoment = new Date((FIRST.getTime() + KEPT_MACHINE_TYPES_MAX_AGE_MS) - 1,);
            expect(await made.read(lastMoment,),).toEqual(ZONES.map(function nameOf(zone,) {
              return zone.name;
            },),);
            expect(made.asked,).toHaveLength(1,);
          },
        },),
        it({
          name: 'asks anew once the zone list is a day old, or was read after now',
          fn: async () => {
            await using made = await keptCase();
            await made.read();
            await made.read(new Date(FIRST.getTime() + KEPT_MACHINE_TYPES_MAX_AGE_MS,),);
            await made.read(new Date(FIRST.getTime() - 1,),);
            expect(made.asked,).toHaveLength(3,);
          },
        },),
        it({
          name: 'asks anew for a damaged file or one of another shape',
          fn: async () => {
            await using made = await keptCase();
            await made.read();
            /**
             The kept zone list.
             */
            const path = await onlyFile(made.dir,);
            /**
             Its whole content.
             */
            const whole = await readFile(
              path,
              'utf8',
            );
            await writeFile(
              path,
              whole.slice(
                0,
                -9,
              ),
            );
            await made.read();
            await writeFile(
              path,
              JSON.stringify({
                readAt: FIRST.toISOString(),
                zones: [{ name: 'us-central1-a', region: 'us-central1', },],
              },),
            );
            await made.read();
            await writeFile(
              path,
              JSON.stringify({
                readAt: FIRST.toISOString(),
                zones: {},
              },),
            );
            await made.read();
            expect(made.asked,).toHaveLength(4,);
          },
        },),
        it({
          name: 'keeps no zone list from a refused or half answer, and keeps one once a whole answer comes',
          fn: async () => {
            await using made = await keptCase();
            made.state.answer = 'half';
            /**
             What the half answer threw.
             */
            let caught: unknown;
            try {
              await made.read();
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(GcloudAnswerNotWholeError,);
            expect(await readdir(made.dir,),).toEqual([],);
            made.state.answer = 'refused';
            caught = undefined;
            try {
              await made.read();
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect(await readdir(made.dir,),).toEqual([],);
            made.state.answer = 'whole';
            expect(await made.read(),).toEqual(ZONES.map(function nameOf(zone,) {
              return zone.name;
            },),);
            expect(made.asked,).toHaveLength(3,);
            expect(await onlyFile(made.dir,),).not.toBe('',);
          },
        },),
      ],
    },),
  ],
},);
