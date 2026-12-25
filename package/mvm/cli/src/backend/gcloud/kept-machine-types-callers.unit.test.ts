/**
 Every question about the machine types zones offer, against the stand-in
 `gcloud`: none while the kept answer is young, one when it is not.

 `run-commit`'s cases stand beside its others in
 `../../run-commit.unit.test.ts`.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import spawn from 'nano-spawn';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  checkedSandboxEnvironment,
  createSandbox,
  runCli,
} from '../../fixture.cli-harness.ts';
import {
  ageKeptTypes,
  keptTypesFiles,
} from './fixture.gcloud-kept-types.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  readGcloudWorld,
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
