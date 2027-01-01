/**
 What the Google Cloud backend asks to list its machines and to make one: how
 many questions, which stand open at once, and what a failing zone among good
 ones leads to.

 Every case runs against `fixture.gcloud-cli-stand-in.ts`, a stand-in written by
 hand: no provider is asked anything. The one shape in it that rests on a capture
 is the warning `gcloud` writes when some zones fail.

 @module
 */

import {
  mkdir,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import spawn from 'nano-spawn';


import {
  GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,
  PROVIDER_RECORDS_DIR_ENV,
} from '../../../dist/final/node/index.mjs';

import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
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
 Two zones in two regions, the second sorting after the first.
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
 A zone failure's words, as `gcloud` printed them for a zone that does not exist
 on 2026-12-24, naming this case's zone.
 */
const ZONE_FAILURE = 'Invalid value for field \'zone\': \'us-central1-a\'. Unknown zone.';

/**
 Types of both zones, listed in an order unlike the order the machines come in,
 the same name holding another size in the other zone.
 */
const TYPES = [
  {
    guestCpus: 16,
    memoryMb: 65_536,
    name: 'n4-standard-16',
    zone: 'us-central1-a',
  },
  {
    guestCpus: 8,
    memoryMb: 32_768,
    name: 'n4-highcpu-4',
    zone: 'us-central1-a',
  },
  {
    guestCpus: 4,
    memoryMb: 8_192,
    name: 'n4-highcpu-4',
    zone: 'northamerica-northeast1-a',
  },
  {
    guestCpus: 2,
    memoryMb: 4_096,
    name: 'e2-medium',
    zone: 'northamerica-northeast1-a',
  },
] as const;

/**
 One machine in each zone.
 */
const MACHINES = [
  {
    machineType: 'n4-standard-16',
    name: 'mvm-far',
    zone: 'us-central1-a',
  },
  {
    machineType: 'n4-highcpu-4',
    name: 'mvm-near',
    zone: 'northamerica-northeast1-a',
  },
] as const;

/**
 A case's sandbox, state directory and the way to run its `mvm`.

 @param world - scenario of the case

 @returns the case's parts, disposing its sandbox

 @example
 ```ts
 await using made = await standInCase({ instances: [] });
 ```
 */
async function standInCase(world: GcloudWorld,): Promise<{
  readonly sandbox: Sandbox;
  readonly state: string;
  readonly run: (args: readonly string[],) => ReturnType<typeof runCli>;
  readonly asked: () => Promise<readonly string[]>;
  readonly env: Readonly<Record<string, string>>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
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
      zones: ZONES,
      ...world,
    },
  },);
  /**
   Folder holding provider records, whose fresh sweep stamp keeps the detached
   once-in-ten-minutes sweep out of this case's call count.
   */
  const records = join(
    sandbox.home,
    'provider-records',
  );
  await mkdir(
    records,
    { recursive: true, },
  );
  await writeFile(
    join(
      records,
      GCLOUD_GONE_RUN_SWEEP_STAMP_FILE,
    ),
    '',
  );
  /**
   Directory holding a stand-in host keypair, so no `ssh-keygen` runs.
   */
  const keys = join(
    sandbox.state,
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
  /**
   Variables a child needs to reach this case's stand-in and keypair.
   */
  const env = {
    ...gcloudEnv({ state, }),
    [PROVIDER_RECORDS_DIR_ENV]: records,
    MVM_GCLOUD_DATA_DIR: keys,
  };
  return {
    env,
    sandbox,
    state,
    run: async function run(args: readonly string[],) {
      return await runCli({
        args,
        backendWords: [
          '--backend',
          'gcloud',
        ],
        env,
        sandbox,
      },);
    },
    /**
     Each call's command words without its flags, in the order asked.
     */
    asked: async function asked() {
      return (await gcloudCalls({ state, },)).map(function words(call,) {
        return call.filter(function isWord(word,) {
          return !word.startsWith('--',);
        },)
          .slice(
          0,
          3,
          )
          .join(' ',);
      },);
    },
    [Symbol.asyncDispose]: async function dispose() {
      await sandbox[Symbol.asyncDispose]();
    },
  };
}

/**
 Makes a folder under this case's vms directory, holding a local machine's
 record or nothing.

 @param sandbox - sandbox of the case

 @param name - folder name

 @param local - whether it holds a local machine's `meta.json`

 @returns the folder
 */
async function vmFolder({
  sandbox,
  name,
  local = false,
}: {
  readonly sandbox: Sandbox;
  readonly name: string;
  readonly local?: boolean;
},): Promise<string> {
  /**
   Folder under the sandbox home's vms directory.
   */
  const folder = join(
    sandbox.home,
    '.local',
    'share',
    'mvm',
    'vms',
    name,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  if (local) {
    await writeFile(
      join(
        folder,
        'meta.json',
      ),
      '{}',
    );
  }
  return folder;
}

/**
 Whether anything stands at a path.

 @param path - path to look at

 @returns whether it stands
 */
async function stands(path: string,): Promise<boolean> {
  try {
    await stat(path,);
    return true;
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

//endregion Helpers

await describe({
  name: '',
  children: [
    describe({
      name: 'what gcloud list asks',
      children: [
        it({
          name: 'asks for no machine type when there is no machine',
          fn: async () => {
            await using made = await standInCase({ instances: [], },);
            /**
             What the listing printed.
             */
            const result = await made.run(['list',],);
            expect(result.exitCode,).toBe(0,);
            expect(result.stderr,).toContain('no VMs found',);
            expect((await made.asked()).toSorted(),).toEqual([
              'compute instances list',
              'compute zones list',
              'config get-value project',
            ],);
          },
        },),
        it({
          name: 'asks once for the types of the machines it shows, in their zones, and gives each machine its own size',
          fn: async () => {
            await using made = await standInCase({
              instances: MACHINES,
              machineTypes: TYPES,
            },);
            /**
             What the listing printed.
             */
            const result = await made.run(['list',],);
            expect(result.exitCode,).toBe(0,);
            expect(result.stdout,).toContain('16 vCPUs, 64 GiB',);
            expect(result.stdout,).toContain('4 vCPUs, 8 GiB',);
            expect(result.stdout,).not.toContain('8 vCPUs, 32 GiB',);
            /**
             Calls for machine types.
             */
            const typeCalls = (await gcloudCalls({ state: made.state, },)).filter(function isTypes(call,) {
              return call[1] === 'machine-types';
            },);
            expect(typeCalls,).toHaveLength(1,);
            expect(typeCalls.at(0,),).toContain('--zones=us-central1-a,northamerica-northeast1-a',);
            expect(typeCalls.at(0,),).toContain('--filter=name=(n4-standard-16 n4-highcpu-4)',);
          },
        },),
        it({
          name: 'asks for the zones while the project is still being read, and reads answers that come back the other way round',
          fn: async () => {
            await using made = await standInCase({
              configGetProjectAwaits: 'compute zones list',
              instances: MACHINES,
              machineTypes: TYPES,
              project: 'blue-example-project',
            },);
            /**
             What the listing printed.
             */
            const result = await made.run(['list',],);
            expect(result.exitCode,).toBe(0,);
            expect(result.stdout,).toContain('near',);
            expect(result.stdout,).toContain('far',);
            expect(result.stdout,).not.toContain('blue-example-project',);
          },
        },),
      ],
    },),

    describe({
      name: 'gcloud list with a zone that fails',
      children: [
        it({
          name: 'shows the machines of the good zones, names the failed one and ends nonzero',
          fn: async () => {
            await using made = await standInCase({
              instances: MACHINES,
              machineTypes: TYPES,
              project: 'blue-example-project',
              zoneFailures: { 'us-central1-a': ZONE_FAILURE, },
            },);
            /**
             Folder of the machine the failed zone holds.
             */
            const folder = await vmFolder({
              name: 'far',
              sandbox: made.sandbox,
            },);
            /**
             What the listing printed.
             */
            const result = await made.run(['list',],);
            expect(result.exitCode,).not.toBe(0,);
            expect(result.stdout,).toContain('near',);
            expect(result.stderr,).toContain(ZONE_FAILURE,);
            expect(result.stderr,).not.toContain('blue-example-project',);
            expect(await stands(folder,),).toBe(true,);
          },
        },),
        it({
          name: 'never reads as an empty list when no good zone holds a machine',
          fn: async () => {
            await using made = await standInCase({
              instances: [],
              zoneFailures: { 'us-central1-a': ZONE_FAILURE, },
            },);
            /**
             What the listing printed.
             */
            const result = await made.run(['list',],);
            expect(result.exitCode,).not.toBe(0,);
            expect(result.stderr,).not.toContain('no VMs found',);
            expect(result.stderr,).toContain(ZONE_FAILURE,);
          },
        },),
        it({
          name: 'lists the machines and says their sizes could not be read when the type question fails',
          fn: async () => {
            await using made = await standInCase({
              instances: MACHINES,
              machineTypesFails: 'PERMISSION_DENIED on machine types',
            },);
            /**
             What the listing printed.
             */
            const result = await made.run(['list',],);
            expect(result.exitCode,).toBe(0,);
            expect(result.stdout,).toContain('near',);
            expect(result.stderr,).toContain('PERMISSION_DENIED on machine types',);
          },
        },),
      ],
    },),

    describe({
      name: 'gcloud destroy with a zone that fails',
      children: [
        it({
          name: 'ends a machine a good zone holds',
          fn: async () => {
            await using made = await standInCase({
              instances: MACHINES,
              zoneFailures: { 'us-central1-a': ZONE_FAILURE, },
            },);
            /**
             What the destroy printed.
             */
            const result = await made.run([
              'destroy',
              'near',
            ],);
            expect(result.exitCode,).toBe(0,);
            expect((await readGcloudWorld({ state: made.state, })).instances
              ?.map(function nameOf(instance,) {
                return instance.name;
              },),).toEqual(['mvm-far',],);
          },
        },),
        it({
          name: 'does not call a machine gone, or remove its folder, when the zone that may hold it fails',
          fn: async () => {
            await using made = await standInCase({
              instances: MACHINES,
              zoneFailures: { 'us-central1-a': ZONE_FAILURE, },
            },);
            /**
             Folder of the machine the failed zone holds.
             */
            const folder = await vmFolder({
              name: 'far',
              sandbox: made.sandbox,
            },);
            /**
             What the destroy printed.
             */
            const result = await made.run([
              'destroy',
              'far',
            ],);
            expect(result.exitCode,).not.toBe(0,);
            expect(result.stderr,).toContain(ZONE_FAILURE,);
            expect(await stands(folder,),).toBe(true,);
          },
        },),
        it({
          name: 'ends what it sees on destroy --all and still says a zone went unread',
          fn: async () => {
            await using made = await standInCase({
              instances: MACHINES,
              zoneFailures: { 'us-central1-a': ZONE_FAILURE, },
            },);
            /**
             Folder of the machine the failed zone holds.
             */
            const folder = await vmFolder({
              name: 'far',
              sandbox: made.sandbox,
            },);
            /**
             What the destroy printed.
             */
            const result = await made.run([
              'destroy',
              '--all',
              '--no-enforce-one-round',
            ],);
            expect(result.exitCode,).not.toBe(0,);
            expect(await stands(folder,),).toBe(true,);
            expect(result.stderr,).toContain(ZONE_FAILURE,);
            expect((await readGcloudWorld({ state: made.state, })).instances
              ?.map(function nameOf(instance,) {
                return instance.name;
              },),).toEqual(['mvm-far',],);
          },
        },),
      ],
    },),

    describe({
      name: 'what gcloud create asks',
      children: [
        it({
          name: 'asks for the zone\'s types once when the virtual provider\'s offers already read them',
          fn: async () => {
            await using made = await standInCase({
              instances: [],
              machineTypes: TYPES,
            },);
            // A child that ends nonzero rejects, carrying what it printed.
            await finishedInTime({
              running: spawn(
                process.execPath,
                [join(
                  import.meta.dirname,
                  'fixture.gcloud-create-from-offer.ts',
                ),],
                {
                  env: {
                    ...made.env,
                    HOME: made.sandbox.home,
                    PATH: made.sandbox.bin,
                    XDG_CACHE_HOME: join(
                      made.sandbox.home,
                      '.cache',
                    ),
                    XDG_DATA_HOME: join(
                      made.sandbox.home,
                      '.local',
                      'share',
                    ),
                    XDG_STATE_HOME: join(
                      made.sandbox.home,
                      '.local',
                      'state',
                    ),
                  },
                },
              ),
            },);
            /**
             Calls for machine types.
             */
            const typeCalls = (await gcloudCalls({ state: made.state, },)).filter(function isTypes(call,) {
              return call[1] === 'machine-types';
            },);
            expect(typeCalls,).toHaveLength(1,);
          },
        },),
        it({
          name: 'removes the machine a failed create left while another zone fails',
          fn: async () => {
            await using made = await standInCase({
              createFails: 'the stand-in refuses this create',
              createLeavesInstanceOnFailure: true,
              instances: [],
              machineTypes: TYPES,
              zoneFailures: { 'us-central1-a': ZONE_FAILURE, },
            },);
            /**
             What the create printed.
             */
            const result = await made.run([
              'create',
              'probe',
            ],);
            expect(result.exitCode,).not.toBe(0,);
            expect((await readGcloudWorld({ state: made.state, })).instances,).toEqual([],);
          },
        },),
        it({
          name: 'lists no machine when every folder on this host is a local machine\'s',
          fn: async () => {
            await using made = await standInCase({
              instances: [],
              machineTypes: TYPES,
            },);
            await vmFolder({
              local: true,
              name: 'local-one',
              sandbox: made.sandbox,
            },);
            /**
             What the create printed.
             */
            const result = await made.run([
              'create',
              'probe',
            ],);
            expect(result.exitCode,).toBe(0,);
            expect((await made.asked()).filter(function isInstanceList(words,) {
              return words === 'compute instances list';
            },),).toEqual([],);
          },
        },),
        it({
          name: 'on the route through Cloud NAT lists the machines, for a folder none accounts for, and the routers while the types are still being read',
          fn: async () => {
            await using made = await standInCase({
              instances: [],
              machineTypes: TYPES,
              machineTypesAwaits: 'compute routers list',
            },);
            /**
             Folder of a machine that is gone.
             */
            const folder = await vmFolder({
              name: 'gone',
              sandbox: made.sandbox,
            },);
            /**
             What the create printed.
             */
            const result = await runCli({
              args: [
                'create',
                'probe',
              ],
              backendWords: [
                '--backend',
                'gcloud',
              ],
              env: {
                ...made.env,
                MVM_GCLOUD_NETWORK: 'iap-nat',
              },
              sandbox: made.sandbox,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(await stands(folder,),).toBe(false,);
          },
        },),
        it({
          name: 'asks no types question the second time, also for a named type the kept answer holds',
          fn: async () => {
            await using made = await standInCase({
              instances: [],
              machineTypes: TYPES,
            },);
            for (const args of [
              [
                'create',
                'first',
              ],
              [
                'create',
                'second',
              ],
              [
                'create',
                'third',
                '--server-type',
                'n4-highcpu-4',
              ],
            ]) {
              // oxlint-disable-next-line no-await-in-loop -- each create reads what the one before kept
              expect((await made.run(args,)).exitCode,).toBe(0,);
            }
            expect((await made.asked()).filter(function isTypes(words,) {
              return words === 'compute machine-types list';
            },),).toHaveLength(1,);
          },
        },),
        it({
          name: 'tries the next option when Google Cloud does not know a type, and reads the types anew after',
          fn: async () => {
            await using made = await standInCase({
              instances: [],
              machineTypes: TYPES,
              unknownTypes: ['n4-highcpu-4',],
            },);
            /**
             A create whose first choices are the unknown type.
             */
            const result = await made.run([
              'create',
              'first',
            ],);
            expect(result.exitCode,).toBe(0,);
            expect(`${result.stdout}${result.stderr}`,).toContain('does not know n4-highcpu-4',);
            expect((await made.run([
              'create',
              'second',
            ],)).exitCode,).toBe(0,);
            expect((await made.asked()).filter(function isTypes(words,) {
              return words === 'compute machine-types list';
            },),).toHaveLength(2,);
          },
        },),
        it({
          name: 'updates while a zone does not answer, and says it',
          fn: async () => {
            await using made = await standInCase({
              instances: MACHINES,
              zoneFailures: { 'us-central1-a': ZONE_FAILURE, },
            },);
            /**
             What the update printed.
             */
            const result = await made.run(['update',],);
            expect(`${result.stdout}${result.stderr}`,).toContain('1 mvm-owned machines listed',);
            expect(result.stderr,).toContain(ZONE_FAILURE,);
            expect(result.stderr,).not.toContain('an update needs',);
          },
        },),
        it({
          name: 'clones a machine it finds while another zone does not answer',
          fn: async () => {
            await using made = await standInCase({
              disks: [{
                name: 'mvm-near',
                zone: 'northamerica-northeast1-a',
              },],
              instances: MACHINES,
              zoneFailures: { 'us-central1-a': ZONE_FAILURE, },
            },);
            expect((await made.run([
              'create',
              'copy',
              '--from',
              'near',
            ],)).exitCode,).toBe(0,);
          },
        },),
        it({
          name: 'asks only for the type the caller named',
          fn: async () => {
            await using made = await standInCase({
              instances: [],
              machineTypes: TYPES,
            },);
            /**
             What the create printed.
             */
            const result = await made.run([
              'create',
              'probe',
              '--server-type',
              'e2-medium',
            ],);
            expect(result.exitCode,).toBe(0,);
            /**
             Calls for machine types.
             */
            const typeCalls = (await gcloudCalls({ state: made.state, },)).filter(function isTypes(call,) {
              return call[1] === 'machine-types';
            },);
            expect(typeCalls,).toHaveLength(1,);
            expect(typeCalls.at(0,),).toContain('--filter=name=(e2-medium)',);
          },
        },),
      ],
    },),
  ],
},);
