/**
 Controls for what a Google Cloud machine that is gone leaves on this computer:
 the next listing or create removes the folder under the vms directory that no
 Google Cloud listing carries, as a destroy does, and leaves a folder holding a
 local machine's records where it stands.

 @module
 */

import {
  mkdir,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  gcloudEnv,
  prepareGcloudWorld,
} from './fixture.gcloud-world.ts';
import { it, } from '../../fixture.test-limits.ts';

//region Fixtures

/**
 The backend words every Google Cloud CLI case names.
 */
const GCLOUD_WORDS: readonly string[] = [
  '--backend',
  'gcloud',
];

/**
 The zones the stand-in worlds offer.

 @returns the zone records
 */
function standardZones() {
  return [
    { name: 'northamerica-northeast1-a', region: 'northamerica-northeast1', status: 'UP', },
  ] as const;
}

/**
 The machine types the stand-in worlds offer.

 @returns the machine type records
 */
function standardMachineTypes() {
  return [
    { guestCpus: 4, memoryMb: 8_192, name: 'n4-highcpu-4', zone: 'northamerica-northeast1-a', },
  ] as const;
}

/**
 Writes a disposable host keypair into a sandbox's state directory so no
 `ssh-keygen` runs.

 @param sandbox - sandbox whose state directory holds the keypair

 @returns the `MVM_GCLOUD_DATA_DIR` environment variable
 */
async function hostKeyEnv({ sandbox, }: { readonly sandbox: Sandbox; },): Promise<Readonly<Record<string, string>>> {
  /**
   Directory the backend keeps its host keypair in.
   */
  const dir = join(
    sandbox.state,
    'gcloud-host',
  );
  await mkdir(
    dir,
    { recursive: true, },
  );
  await writeFile(
    join(dir, 'id_ed25519',),
    'stand-in private key; no ssh reads it in this case\n',
    { mode: 0o600, },
  );
  await writeFile(
    join(dir, 'id_ed25519.pub',),
    'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey mvm-stand-in\n',
  );
  return { MVM_GCLOUD_DATA_DIR: dir, };
}

/**
 Runs one built `mvm` command on the Google Cloud backend.

 @param args - words after the backend words

 @param env - variables naming the stand-in and its state

 @param sandbox - sandbox whose home and PATH the child gets

 @returns the exit status and both streams
 */
async function runGcloud({
  args,
  env,
  sandbox,
}: {
  readonly args: readonly string[];
  readonly env: Readonly<Record<string, string>>;
  readonly sandbox: Sandbox;
},) {
  return await runCli({
    args,
    backendWords: GCLOUD_WORDS,
    env,
    sandbox,
  },);
}

/**
 Writes one leftover folder under the sandbox's vms directory.

 @param sandbox - sandbox whose vms directory receives the folder

 @param name - folder name

 @param fileName - file inside it
 */
async function writeLeftoverFolder({
  fileName,
  name,
  sandbox,
}: {
  readonly fileName: string;
  readonly name: string;
  readonly sandbox: Sandbox;
},): Promise<void> {
  /**
   Folder for the machine name.
   */
  const folder = join(
    sandbox.vms,
    name,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    join(
      folder,
      fileName,
    ),
    'stand-in file\n',
  );
}

//endregion Fixtures

await describe({
  name: 'folders a gone Google Cloud machine leaves',
  concurrency: 1,
  children: [
    it({
      name: 'a listing removes the folder of a machine Google Cloud no longer lists and keeps a local machine folder',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose listing holds no machine.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            zones: standardZones(),
          },
        },);
        await writeLeftoverFolder({
          fileName: 'note.txt',
          name: 'gone-01',
          sandbox,
        },);
        await writeLeftoverFolder({
          fileName: 'meta.json',
          name: 'local-01',
          sandbox,
        },);
        /**
         What the listing printed.
         */
        const result = await runGcloud({
          args: ['list',],
          env: {
            ...gcloudEnv({ state, }),
            MVM_GCLOUD_ZONES: 'northamerica-northeast1-a',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         Names still standing under the vms directory.
         */
        const remaining = await readdir(sandbox.vms,);
        expect(remaining,).not.toContain('gone-01',);
        expect(remaining,).toContain('local-01',);
      },
    },),
    it({
      name: 'a create removes the folder of a machine Google Cloud no longer lists',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding zones and machine types.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            machineTypes: standardMachineTypes(),
            zones: standardZones(),
          },
        },);
        await writeLeftoverFolder({
          fileName: 'note.txt',
          name: 'gone-01',
          sandbox,
        },);
        /**
         What this create printed.
         */
        const result = await runGcloud({
          args: ['create', 'dev', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(await readdir(sandbox.vms,),).not.toContain('gone-01',);
      },
    },),
  ],
},);
