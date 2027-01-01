/**
 Every question about the machine types zones offer, against the stand-in
 `gcloud`: none while the kept answer is young, one when it is not.

 `run-commit`'s cases stand beside its others in
 `../../run-commit.unit.test.ts`.

 @module
 */

import {
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import spawn from 'nano-spawn';


import {
  checkedSandboxEnvironment,
  createSandbox,
  NODE_PROCESSES_OF_MVM_ITSELF,
  runCli,
  STARTED_PROCESS_FILE_ENV,
} from '../../fixture.cli-harness.ts';
import {
  ageKeptTypes,
  ageKeptZones,
  keptTypesFiles,
  keptZoneFiles,
} from './fixture.gcloud-kept-types.ts';
import {
  GCLOUD_STAND_IN_PATH,
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  readGcloudWorld,
  updateGcloudWorld,
  type GcloudWorld,
} from './fixture.gcloud-world.ts';
import { it, } from '../../fixture.test-limits.ts';
import { finishedInTime, } from '../../fixture.wait-with-an-end.ts';

//region Helpers

/**
 Words that open the line saying types came from the kept answer.
 */
const KEPT_WORDS = 'machine types as read from Google Cloud at ';

/**
 Preload that records each Node process started under the environment.
 */
const PROCESS_RECORDER = new URL('../../fixture.count-started-node-processes.ts', import.meta.url,).href;

/**
 Project id the stand-in world and its kept answers use.
 */
const PROJECT_ID = 'stand-in-project';

/**
 Two zones in two regions.
 */
const ZONES = [
  {
    name: 'northamerica-northeast1-a',
    region: 'northamerica-northeast1',
  },
  {
    name: 'us-central1-a',
    region: 'us-central1',
  },
] as const;

/**
 One type of each zone.
 */
const TYPES = [
  {
    guestCpus: 4,
    memoryMb: 8_192,
    name: 'n4-highcpu-4',
    zone: 'northamerica-northeast1-a',
  },
  {
    guestCpus: 16,
    memoryMb: 65_536,
    name: 'n4-standard-16',
    zone: 'us-central1-a',
  },
] as const;

/**
 One machine of a type its zone offers.
 */
const MACHINE = {
  machineType: 'n4-standard-16',
  name: 'mvm-far',
  zone: 'us-central1-a',
} as const;

/**
 One case's stand-in and sandbox.

 @param world - scenario beside the two zones and their types

 @returns how to run `mvm`, how to read the type questions asked, and the sandbox

 @example
 ```ts
 await using made = await standIn({ instances: [] });
 ```
 */
async function standIn(world: GcloudWorld = {},) {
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
      zones: ZONES,
      ...world,
    },
  },);
  /**
   Type questions asked before the last reading of them.
   */
  const seen = { count: 0, };
  return {
    sandbox,
    state,
    run: async function run(args: readonly string[],) {
      return await runCli({
        args,
        backendWords: [
          '--backend',
          'gcloud',
        ],
        env: gcloudEnv({ state, }),
        sandbox,
      },);
    },
    /**
     The type questions asked since this was last called.
     */
    asked: async function asked() {
      /**
       Every type question so far.
       */
      const calls = (await gcloudCalls({ state, },)).filter(function isTypes(call,) {
        return call[1] === 'machine-types';
      },);
      /**
       Those not yet answered for.
       */
      const added = calls.slice(seen.count,);
      seen.count = calls.length;
      return added;
    },
    [Symbol.asyncDispose]: async function dispose() {
      await sandbox[Symbol.asyncDispose]();
    },
  };
}

/**
 Writes a stand-in host keypair, so no `ssh-keygen` runs.

 @param under - folder of the case to write it in

 @returns the folder holding the pair

 @example
 ```ts
 const keys = await hostKeys(made.sandbox.state,);
 ```
 */
async function hostKeys(under: string,): Promise<string> {
  /**
   Folder of the pair.
   */
  const keys = join(
    under,
    'gcloud-host',
  );
  await mkdir(
    keys,
    { recursive: true, },
  );
  await writeFile(
    join(
      keys,
      'id_ed25519',
    ),
    'stand-in private key; no ssh reads it in this case\n',
    { mode: 0o600, },
  );
  await writeFile(
    join(
      keys,
      'id_ed25519.pub',
    ),
    'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey mvm-stand-in\n',
  );
  return keys;
}

//endregion Helpers

await describe({
  name: '',
  children: [
    describe({
      name: 'gcloud sizes',
      children: [
        it({
          name: 'asks Google nothing and starts no gcloud while the kept machine types, zone list and price list are young',
          fn: async () => {
            await using made = await standIn({ instances: [], },);
            /**
             The listing that fills both kept answers.
             */
            const first = await made.run(['sizes',],);
            expect(first.exitCode,).toBe(0,);
            /**
             What the first listing asked.
             */
            const callsAfterFirst = await gcloudCalls({ state: made.state, },);
            expect(callsAfterFirst.some(function isZones(call,) {
              return call[1] === 'zones';
            },),).toBe(true,);
            expect(callsAfterFirst.some(function isTypes(call,) {
              return call[1] === 'machine-types';
            },),).toBe(true,);
            /**
             File every Node process of the second listing appends one line to.
             */
            const startedFile = join(
              made.sandbox.home,
              'started-node-processes.txt',
            );
            // A program that starts no Node process writes nothing, and the file is read afterwards all the same.
            await writeFile(
              startedFile,
              '',
            );
            /**
             The listing that finds both kept answers and the price list young.
             */
            const second = await runCli({
              args: ['sizes',],
              backendWords: [
                '--backend',
                'gcloud',
              ],
              env: {
                ...gcloudEnv({ state: made.state, },),
                MVM_GCLOUD_PROJECT: PROJECT_ID,
                MVM_GCLOUD_COMMAND: JSON.stringify([
                  process.execPath,
                  GCLOUD_STAND_IN_PATH,
                ],),
                [STARTED_PROCESS_FILE_ENV]: startedFile,
                NODE_OPTIONS: `--import=${PROCESS_RECORDER}`,
              },
              sandbox: made.sandbox,
            },);
            expect(second.exitCode,).toBe(0,);
            expect(await gcloudCalls({ state: made.state, },),).toHaveLength(callsAfterFirst.length,);
            /**
             Lines the started Node processes wrote.
             */
            const started = (await readFile(
              startedFile,
              'utf8',
            ))
              .split('\n',)
              .filter(function isLine(line,) {
                return line !== '';
              },);
            expect(started,).toHaveLength(NODE_PROCESSES_OF_MVM_ITSELF,);
          },
        },),
        it({
          name: 'keeps the zone list beside the machine types, reads a damaged or other-shaped one as missing, and asks it again a day later',
          fn: async () => {
            await using made = await standIn();
            await made.run(['sizes',],);
            /**
             The kept zone list of this case.
             */
            const [zonePath = '',] = await keptZoneFiles({ sandbox: made.sandbox, },);
            expect(zonePath,).not.toBe('',);
            expect(zonePath,).not.toContain(PROJECT_ID,);
            /**
             Its content as written.
             */
            const content = await readFile(
              zonePath,
              'utf8',
            );
            expect(content,).not.toContain(PROJECT_ID,);
            /**
             Parsed zone list.
             */
            const parsed: unknown = JSON.parse(content,);
            expect(parsed,).toHaveProperty('readAt',);
            expect(parsed,).toHaveProperty('zones',);
            /**
             Calls made before this one listing.
             */
            const freshBefore = (await gcloudCalls({ state: made.state, },)).length;
            await made.run(['sizes',],);
            /**
             Google calls made by one listing after a moment.
             */
            async function callsSince(before: number,) {
              return (await gcloudCalls({ state: made.state, },)).slice(before);
            }
            /**
             Calls the young listing made.
             */
            const freshCalls = await callsSince(freshBefore,);
            expect(freshCalls.filter(function isZones(call,) {
              return call[1] === 'zones';
            },),).toEqual([],);
            await writeFile(
              zonePath,
              '{',
            );
            /**
             Calls made with a damaged zone file.
             */
            const damagedBefore = (await gcloudCalls({ state: made.state, },)).length;
            await made.run(['sizes',],);
            expect((await callsSince(damagedBefore,)).filter(function isZones(call,) {
              return call[1] === 'zones';
            },),).toHaveLength(1,);
            await writeFile(
              zonePath,
              JSON.stringify({
                readAt: '2026-12-24T12:00:00.000Z',
                zones: [{ name: 'us-central1-a', },],
              },),
            );
            /**
             Calls made with a zone file of another shape.
             */
            const otherShapeBefore = (await gcloudCalls({ state: made.state, },)).length;
            await made.run(['sizes',],);
            expect((await callsSince(otherShapeBefore,)).filter(function isZones(call,) {
              return call[1] === 'zones';
            },),).toHaveLength(1,);
            await ageKeptZones({ sandbox: made.sandbox, },);
            /**
             Calls made with a zone file a day old.
             */
            const oldBefore = (await gcloudCalls({ state: made.state, },)).length;
            await made.run(['sizes',],);
            /**
             Calls the day-old listing made.
             */
            const oldCalls = await callsSince(oldBefore,);
            expect(oldCalls.filter(function isZones(call,) {
              return call[1] === 'zones';
            },),).toHaveLength(1,);
            expect(oldCalls.filter(function isTypes(call,) {
              return call[1] === 'machine-types';
            },),).toEqual([],);
          },
        },),
        it({
          name: 'keeps no zone list from a refused answer, and keeps one once an answer comes',
          fn: async () => {
            await using made = await standIn({ zonesFails: 'PERMISSION_DENIED', },);
            /**
             The listing whose zone question was refused.
             */
            const refused = await made.run(['sizes',],);
            expect(refused.exitCode,).not.toBe(0,);
            expect(await keptZoneFiles({ sandbox: made.sandbox, },),).toEqual([],);
            await updateGcloudWorld({
              state: made.state,
              change: function withoutRefusal(current,) {
                /**
                 World fields beside the refusal.
                 */
                const { zonesFails: _zonesFails, ...rest } = current;
                return rest;
              },
            },);
            /**
             The listing whose zone answer came.
             */
            const answered = await made.run(['sizes',],);
            expect(answered.exitCode,).toBe(0,);
            expect(await keptZoneFiles({ sandbox: made.sandbox, },),).toHaveLength(1,);
          },
        },),
        it({
          name: 'leaves one whole zone file when two listings write at once',
          fn: async () => {
            await using made = await standIn();
            /**
             Both listings' results.
             */
            const results = await Promise.all([
              made.run(['sizes',],),
              made.run(['sizes',],),
            ],);
            for (const result of results)
              expect(result.exitCode,).toBe(0,);
            /**
             Everything in the kept answers folder.
             */
            const names = await readdir(join(
              made.sandbox.home,
              '.cache',
              'mvm',
              'gcloud-machine-types',
            ),);
            expect(names.filter(function isPart(name,) {
              return name.startsWith('.',);
            },),).toEqual([],);
            /**
             The kept zone list.
             */
            const [zonePath = '',] = await keptZoneFiles({ sandbox: made.sandbox, },);
            expect(zonePath,).not.toBe('',);
            /**
             Its parsed content.
             */
            const parsed: unknown = JSON.parse(await readFile(
              zonePath,
              'utf8',
            ),);
            expect(parsed,).toHaveProperty('zones',);
          },
        },),
        it({
          name: 'asks nothing while the answer is young, saying when it was read, and once when it is not',
          fn: async () => {
            await using made = await standIn();
            /**
             The listing that reads and keeps.
             */
            const first = await made.run(['sizes',],);
            expect(await made.asked(),).toHaveLength(1,);
            expect(first.stdout,).not.toContain(KEPT_WORDS,);
            /**
             The listing from the kept answer.
             */
            const second = await made.run(['sizes',],);
            expect(await made.asked(),).toEqual([],);
            /**
             The kept file's text, which holds the time the line names.
             */
            const kept = await readFile(
              (await keptTypesFiles({ sandbox: made.sandbox, },))[0] ?? '',
              'utf8',
            );
            /**
             What follows the line's opening words.
             */
            const [, after = '',] = second.stdout.split(KEPT_WORDS,);
            /**
             The time the line names.
             */
            const [readAt = '',] = after.split(' ',);
            expect(kept,).toContain(`"readAt":"${readAt}"`,);
            expect(second.stdout,).toContain(join(made.sandbox.home, '.cache', 'mvm', 'gcloud-machine-types',),);
            await ageKeptTypes({ sandbox: made.sandbox, },);
            /**
             The listing of a day later.
             */
            const third = await made.run(['sizes',],);
            expect(await made.asked(),).toHaveLength(1,);
            expect(third.stdout,).not.toContain(KEPT_WORDS,);
          },
        },),
        it({
          name: 'takes a named type from the young answer, and asks for it by name once it is old',
          fn: async () => {
            await using made = await standIn();
            await made.run(['sizes',],);
            await made.asked();
            /**
             The named listing from the kept answer.
             */
            const young = await made.run(['sizes', '--server-type', 'n4-standard-16',],);
            expect(await made.asked(),).toEqual([],);
            expect(young.stdout,).toContain('* n4-standard-16 in us-central1',);
            expect(young.stdout,).toContain(KEPT_WORDS,);
            await ageKeptTypes({ sandbox: made.sandbox, },);
            /**
             The named listing of a day later.
             */
            const old = await made.run(['sizes', '--server-type', 'n4-standard-16',],);
            /**
             What it asked.
             */
            const calls = await made.asked();
            expect(calls,).toHaveLength(1,);
            expect(calls[0],).toContain('--filter=name=(n4-standard-16)',);
            expect(old.stdout,).not.toContain(KEPT_WORDS,);
          },
        },),
        it({
          name: 'asks only the zone that is old, and every zone for a named type while one is old',
          fn: async () => {
            await using made = await standIn();
            await made.run(['sizes',],);
            await made.asked();
            await ageKeptTypes({
              sandbox: made.sandbox,
              zone: 'northamerica-northeast1-a',
            },);
            /**
             A type the young zone holds, named while the other zone is old.
             */
            const named = await made.run(['sizes', '--server-type', 'n4-standard-16',],);
            expect(await made.asked(),).toHaveLength(1,);
            expect(named.stdout,).not.toContain(KEPT_WORDS,);
            /**
             The listing by floors, part from the kept answer.
             */
            const floors = await made.run(['sizes',],);
            /**
             What it asked.
             */
            const calls = await made.asked();
            expect(calls,).toHaveLength(1,);
            expect(calls[0],).toContain('--zones=northamerica-northeast1-a',);
            expect(floors.stdout,).toContain(KEPT_WORDS,);
          },
        },),
        it({
          name: 'says the answer was kept when nothing in it meets the floors',
          fn: async () => {
            await using made = await standIn();
            await made.run(['sizes',],);
            /**
             The refusal, whose words stand on the error stream.
             */
            const refused = await made.run(['sizes', '--vcpus', '64',],);
            expect(refused.exitCode,).not.toBe(0,);
            expect(refused.stderr,).toContain(KEPT_WORDS,);
          },
        },),
        it({
          name: 'names a zone that did not answer once, and asks that zone alone the next time',
          fn: async () => {
            await using made = await standIn({
              zoneFailures: { 'us-central1-a': 'Invalid value for field \'zone\': \'us-central1-a\'. Unknown zone.', },
            },);
            /**
             The listing that lost a zone.
             */
            const first = await made.run(['sizes',],);
            expect(first.stderr.split('Unknown zone',),).toHaveLength(2,);
            await made.asked();
            await made.run(['sizes',],);
            /**
             What the second listing asked.
             */
            const calls = await made.asked();
            expect(calls,).toHaveLength(1,);
            expect(calls[0],).toContain('--zones=us-central1-a',);
          },
        },),
      ],
    },),
    describe({
      name: 'gcloud list',
      children: [
        it({
          name: 'asks nothing while the answer is young, and once when it is not, keeping none of it',
          fn: async () => {
            await using made = await standIn({ instances: [MACHINE,], },);
            await made.run(['sizes',],);
            await made.asked();
            /**
             The listing sized from the kept answer.
             */
            const young = await made.run(['list',],);
            expect(await made.asked(),).toEqual([],);
            expect(young.stdout,).toContain('16 vCPUs, 64 GiB',);
            await ageKeptTypes({ sandbox: made.sandbox, },);
            /**
             The listing of a day later.
             */
            const old = await made.run(['list',],);
            expect(await made.asked(),).toHaveLength(1,);
            expect(old.stdout,).toContain('16 vCPUs, 64 GiB',);
            await made.run(['list',],);
            expect(await made.asked(),).toHaveLength(1,);
          },
        },),
        it({
          name: 'asks by name when the young answer lacks a machine\'s type in its zone',
          fn: async () => {
            await using made = await standIn({
              // One machine's type stands in the other zone's kept answer only, and both zones are listed.
              instances: [
                {
                  ...MACHINE,
                  machineType: 'n4-highcpu-4',
                },
                {
                  machineType: 'n4-highcpu-4',
                  name: 'mvm-near',
                  zone: 'northamerica-northeast1-a',
                },
              ],
            },);
            await made.run(['sizes',],);
            await made.asked();
            await made.run(['list',],);
            /**
             What the listing asked.
             */
            const calls = await made.asked();
            expect(calls,).toHaveLength(1,);
            expect(calls[0],).toContain('--filter=name=(n4-highcpu-4)',);
          },
        },),
      ],
    },),
    describe({
      name: 'gcloud run-commit',
      children: [
        it({
          name: 'does not report full places when Google Cloud knows none of the types, and leaves no disk',
          fn: async () => {
            await using made = await standIn({
              instances: [],
              unknownTypes: TYPES.map(function nameOf(type,) {
                return type.name;
              },),
            },);
            /**
             The create, in a child whose folders are the sandbox's.
             */
            const { stdout, } = await finishedInTime({
              running: spawn(
                process.execPath,
                [join(
                  import.meta.dirname,
                  'fixture.gcloud-run-commit-refusal-kind.ts',
                ),],
                {
                  env: {
                    ...checkedSandboxEnvironment({
                      env: {
                        ...gcloudEnv({ state: made.state, }),
                        MVM_GCLOUD_DATA_DIR: await hostKeys(made.sandbox.state,),
                      },
                      home: made.sandbox.home,
                    },),
                    PATH: made.sandbox.bin,
                  },
                },
              ),
            },);
            expect(stdout,).toContain('failure kind: outage',);
            expect((await readGcloudWorld({ state: made.state, },)).disks ?? [],).toEqual([],);
            expect(await keptTypesFiles({ sandbox: made.sandbox, },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'gcloud create and its offers',
      children: [
        it({
          name: 'ask nothing while the answer is young, and once when it is not',
          fn: async () => {
            await using made = await standIn({ instances: [], },);
            /**
             Directory holding a stand-in host keypair.
             */
            const keys = await hostKeys(made.sandbox.state,);
            /**
             Reads the offers and creates from the first one, as the virtual provider does.
             */
            async function createFromOffer(): Promise<void> {
              await finishedInTime({
                running: spawn(
                  process.execPath,
                  [join(
                    import.meta.dirname,
                    'fixture.gcloud-create-from-offer.ts',
                  ),],
                  {
                    env: {
                      ...checkedSandboxEnvironment({
                        env: {
                          ...gcloudEnv({ state: made.state, }),
                          MVM_GCLOUD_DATA_DIR: keys,
                        },
                        home: made.sandbox.home,
                      },),
                      PATH: made.sandbox.bin,
                    },
                  },
                ),
              },);
            }
            await made.run(['sizes',],);
            await made.asked();
            await createFromOffer();
            expect(await made.asked(),).toEqual([],);
            await made.run(['destroy', 'probe',],);
            await ageKeptTypes({ sandbox: made.sandbox, },);
            await createFromOffer();
            expect(await made.asked(),).toHaveLength(1,);
          },
        },),
      ],
    },),
  ],
},);
