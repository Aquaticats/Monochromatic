/**
 The machine types kept on disk for a create: when they are used, when they are
 asked anew, and what is written.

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
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  forgetGcloudMachineTypes,
  GcloudZoneFailureError,
  KEPT_MACHINE_TYPES_MAX_AGE_MS,
  keptGcloudMachineTypes,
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
 Zones of every case.
 */
const ZONES = [
  'us-central1-a',
  'us-east1-b',
] as const;

/**
 The moment of the first read.
 */
const FIRST = new Date('2026-12-24T12:00:00Z',);

/**
 One type in one zone.

 @param zone - zone offering it

 @returns the type as a listing reads it
 */
function typeIn(zone: string,) {
  return {
    accelerators: [],
    memoryGiB: 8,
    name: 'n4-highcpu-4',
    region: zone.slice(
      0,
      -2,
    ),
    vcpus: 4,
    zone,
  };
}

/**
 A case's folder and a stand-in for the question, recording which zones each
 call asked.

 @param failing - zone failures each answer carries, the zones they name answering nothing

 @returns the folder, the question and its record
 */
async function keptCase(): Promise<{
  readonly dir: string;
  readonly asked: (readonly string[])[];
  readonly failed: { said: string[]; };
  readonly read: (now?: Date,) => Promise<readonly string[]>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   Folder of the kept answers.
   */
  const dir = await mkdtemp(join(
    scratchRoot(),
    'mvm-kept-types-',
  ),);
  /**
   Zones each question asked.
   */
  const asked: (readonly string[])[] = [];
  /**
   Words of the failures the next answers carry.
   */
  const failed: { said: string[]; } = { said: [], };
  return {
    asked,
    dir,
    failed,
    read: async function read(now: Date = FIRST,) {
      /**
       Types answered or kept.
       */
      const types = await keptGcloudMachineTypes({
        ask: async function ask({ zones, },) {
          asked.push(zones,);
          return {
            failures: (failed.said.length === 0)
              ? []
              : [new GcloudZoneFailureError({
                message: failed.said.join('; ',),
                said: failed.said,
              },),],
            types: zones.filter(function answering(zone,) {
              return !failed.said
                .some(function names(line,) {
                  return line.includes(zone,);
                },);
            },)
              .map(typeIn,),
          };
        },
        dir,
        now,
        project: PROJECT,
        zones: ZONES,
      },);
      return types.map(function zoneOf(type,) {
        return type.zone;
      },);
    },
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
   Everything in the folder, part files included.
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
  name: keptGcloudMachineTypes.name,
  children: [
    it({
      name: 'asks once, and not again up to a day later',
      fn: async () => {
        await using made = await keptCase();
        expect(await made.read(),).toEqual([...ZONES,],);
        /**
         The last moment the answer is young enough.
         */
        const lastMoment = new Date((FIRST.getTime() + KEPT_MACHINE_TYPES_MAX_AGE_MS) - 1,);
        expect(await made.read(lastMoment,),).toEqual([...ZONES,],);
        expect(made.asked,).toEqual([[...ZONES,],],);
      },
    },),
    it({
      name: 'asks anew once the answer is a day old, or was read after now',
      fn: async () => {
        await using made = await keptCase();
        await made.read();
        await made.read(new Date(FIRST.getTime() + KEPT_MACHINE_TYPES_MAX_AGE_MS,),);
        await made.read(new Date(FIRST.getTime() - 1,),);
        expect(made.asked,).toHaveLength(3,);
      },
    },),
    it({
      name: 'asks anew for a damaged file',
      fn: async () => {
        await using made = await keptCase();
        await made.read();
        /**
         The kept file.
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
          whole.replace(
            '"vcpus":4',
            '"vcpus":"four"',
          ),
        );
        await made.read();
        expect(made.asked,).toHaveLength(3,);
      },
    },),
    it({
      name: 'uses the file a build of mvm with another package version wrote, so every worktree shares one answer',
      fn: async () => {
        await using made = await keptCase();
        await made.read();
        /**
         The kept file.
         */
        const path = await onlyFile(made.dir,);
        /**
         Its content, as a build of another version would leave it.
         */
        const content: unknown = JSON.parse(await readFile(
          path,
          'utf8',
        ),);
        await writeFile(
          path,
          JSON.stringify({
            ...content as object,
            mvmVersion: '0.0.0-another',
          },),
        );
        expect(await made.read(),).toEqual([...ZONES,],);
        expect(made.asked,).toHaveLength(1,);
      },
    },),
    it({
      name: 'keeps the other zones of a failed read and asks the failed one again',
      fn: async () => {
        await using made = await keptCase();
        made.failed.said = ['Invalid value for field \'zone\': \'us-east1-b\'. Unknown zone.',];
        expect(await made.read(),).toEqual(['us-central1-a',],);
        made.failed.said = [];
        expect(await made.read(),).toEqual([...ZONES,],);
        expect(made.asked,).toEqual([
          [...ZONES,],
          ['us-east1-b',],
        ],);
      },
    },),
    it({
      name: 'keeps no zone when a failure names none, so none can pass for offering nothing',
      fn: async () => {
        await using made = await keptCase();
        made.failed.said = ['Rate Limit Exceeded',];
        await made.read();
        made.failed.said = [];
        await made.read();
        expect(made.asked,).toEqual([
          [...ZONES,],
          [...ZONES,],
        ],);
      },
    },),
    it({
      name: 'leaves one whole file when two reads write at once, naming the project in neither name nor content',
      fn: async () => {
        await using made = await keptCase();
        await Promise.all([
          made.read(),
          made.read(),
        ],);
        /**
         The kept file.
         */
        const path = await onlyFile(made.dir,);
        /**
         Its content.
         */
        const content = await readFile(
          path,
          'utf8',
        );
        expect(path,).not.toContain(PROJECT.id,);
        expect(content,).not.toContain(PROJECT.id,);
        expect(JSON.parse(content,),).toHaveProperty('zones',);
      },
    },),
    it({
      name: 'reads anew after the answer is thrown away',
      fn: async () => {
        await using made = await keptCase();
        await made.read();
        await forgetGcloudMachineTypes({
          dir: made.dir,
          project: PROJECT,
        },);
        await made.read();
        expect(made.asked,).toHaveLength(2,);
      },
    },),
  ],
},);
