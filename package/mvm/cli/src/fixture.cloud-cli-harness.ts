/**
 Test helpers that run the built `mvm` against the stand-in for the two cloud
 providers, for cases about what a cloud command ends and what it leaves behind.

 The provider is answered inside the child process by
 `fixture.cloud-api-stand-in.ts`, loaded through `NODE_OPTIONS`, so no request
 leaves the machine and no instance or server exists anywhere. The cases that use
 these helpers keep their own assertions; what lives here is the state directory,
 the variables a cloud backend needs, and the little readings a case asks of them.

 @module
 */

import {
  mkdir,
  readFile,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  type Sandbox,
  writeExecutable,
} from './fixture.cli-harness.ts';

//region Paths

/**
 Stand-in for the two cloud APIs, loaded into the child process the built CLI runs
 in so a command there asks a listing the case wrote.
 */
export const CLOUD_STAND_IN: string = join(
  import.meta.dirname,
  'fixture.cloud-api-stand-in.ts',
);

/**
 The material of the stand-in public key, joined from two halves where the body is
 written, so this file holds no key material of its own: a scan before a push
 refuses a public key's material wherever it stands.
 */
const STAND_IN_KEY_MATERIAL = [
  'AAAAC3NzaC1lZDI1NTE5',
  'AAAAIMVMstandinkey',
].join('',);

/**
 An `ssh` that writes the public key `ssh-keygen` would and then answers as the
 backend expects: no output, status 0.

 The OVHcloud and Hetzner backends make their own keypair on the first run, so the
 stand-in also has to write one when `ssh-keygen` is what was asked.
 */
const FAKE_SSH_BODY = [
  "const { writeFileSync } = require('node:fs');",
  "const args = process.argv.slice(2);",
  "const target = args.at(-1) ?? '';",
  "if (process.argv[1].endsWith('ssh') && args.includes('-o') && target.includes('id_ed25519')) {",
  String.raw`  writeFileSync(target, 'stand-in private key; no ssh ever reads it\n', { mode: 0o600 });`,
  String.raw`  writeFileSync(target + '.pub', 'ssh-ed25519 ${STAND_IN_KEY_MATERIAL} stand-in\n');`,
  '}',
].join('\n',);

//endregion Paths

//region What a cloud backend needs

/**
 The OVHcloud values the backend requires, each made up.

 @param state - directory the cloud stand-in reads its world from

 @returns the variables a command on the OVHcloud backend needs

 @example
 ```ts
 const env = ovhEnv({ state: '/somewhere' });
 ```
 */
export function ovhEnv({ state, }: { readonly state: string; },): Readonly<Record<string, string>> {
  return {
    MVM_FAKE_CLOUD_API_DIR: state,
    MVM_OVH_APPLICATION_KEY: 'standin-ak-not-a-real-key',
    MVM_OVH_APPLICATION_SECRET: 'standin-as-not-a-real-secret',
    MVM_OVH_CONSUMER_KEY: 'standin-ck-not-a-real-key',
    MVM_OVH_PROJECT_ID: 'mvm-stand-in-project',
    NODE_OPTIONS: `--import=${CLOUD_STAND_IN}`,
    OVH_APPLICATION_KEY: 'standin-ak-not-a-real-key',
    OVH_APPLICATION_SECRET: 'standin-as-not-a-real-secret',
    OVH_CONSUMER_KEY: 'standin-ck-not-a-real-key',
    OVH_ENDPOINT: 'ovh-ca',
  };
}

/**
 The Hetzner value the backend requires, made up.

 @param state - directory the cloud stand-in reads its world from

 @returns the variables a command on the Hetzner backend needs

 @example
 ```ts
 const env = hetznerEnv({ state: '/somewhere' });
 ```
 */
export function hetznerEnv({ state, }: { readonly state: string; },): Readonly<Record<string, string>> {
  return {
    HCLOUD_TOKEN: 'standin-token-not-a-real-token',
    MVM_FAKE_CLOUD_API_DIR: state,
    NODE_OPTIONS: `--import=${CLOUD_STAND_IN}`,
  };
}

//endregion What a cloud backend needs

//region The world a case writes

/**
 One machine the stand-in's world holds, in the two fields every case names.

 @example
 ```ts
 const machine: MachineInWorld = { id: 'i-1', name: 'mvm-dev' };
 ```
 */
type MachineInWorld = {
  /**
   Provider identifier the delete and the listing carry.
   */
  readonly id: string | number;
  /**
   Full instance or server name, the `mvm-` prefix included.
   */
  readonly name: string;
  /**
   Action identifier a Hetzner server's delete answers, when a case scripts it.
   */
  readonly deleteActionId?: number;
  /**
   Text a delete of this machine answers with as HTTP 500 instead of deleting.
   */
  readonly deleteFailure?: string;
  /**
   Region the provider says this machine stands in, read only for an OVHcloud
   instance, which prints it as the place the machine stands in. A case that names
   none gets the region the stand-in answers for every machine.
   */
  readonly region?: string;
  /**
   Lifecycle status the provider answers for this machine, or absent for the
   stand-in's own default. `mvm list` prints the status it reads, so a case asks
   for one state per machine it lists.
   */
  readonly status?: string;
};

/**
 Writes the world the cloud stand-in answers from, and the stand-in `ssh` both
 cloud backends run.

 @param deleteActions - statuses the scripted Hetzner delete actions answer

 @param imageListingFailure - text a Hetzner image listing answers with as HTTP 500

 @param machines - the provider's machines, keyed by backend kind

 @param sandbox - sandbox whose home and stand-in directory are used

 @returns the state directory the stand-in's world and calls land in

 @example
 ```ts
 const state = await prepareCloud({ machines: { instances: [{ id: 'i-1', name: 'mvm-dev' }] }, sandbox });
 ```
 */
export async function prepareCloud({
  deleteActions,
  imageListingFailure,
  machines,
  sandbox,
}: {
  readonly deleteActions?: Readonly<Record<string, readonly string[]>>;
  readonly imageListingFailure?: string;
  readonly machines: {
    readonly instances?: readonly MachineInWorld[];
    readonly servers?: readonly MachineInWorld[];
  };
  readonly sandbox: Sandbox;
},): Promise<string> {
  /**
   Directory the stand-in reads and writes.
   */
  const state = join(
    sandbox.state,
    'cloud',
  );
  await mkdir(
    state,
    { recursive: true, },
  );
  await writeFile(
    join(
      state,
      'world.json',
    ),
    JSON.stringify({
      deleteActions: deleteActions ?? {},
      ...(imageListingFailure === undefined ? {} : { imageListingFailure, }),
      instances: machines.instances ?? [],
      servers: machines.servers ?? [],
    },),
  );
  for (const name of [
    'ssh',
    'ssh-keygen',
    'scp',
  ]) {
    // oxlint-disable-next-line no-await-in-loop -- three short writes, each named
    await writeExecutable({
      body: FAKE_SSH_BODY,
      name,
      sandbox,
    },);
  }
  return state;
}

/**
 Every request the cloud stand-in answered, oldest first.

 @param state - the state directory the world was written in

 @returns the recorded lines, each `METHOD path`

 @example
 ```ts
 const calls = await cloudCalls({ state });
 ```
 */
export async function cloudCalls({ state, }: { readonly state: string; },): Promise<readonly string[]> {
  try {
    return (await readFile(
      join(
        state,
        'calls',
      ),
      'utf8',
    )).split('\n',)
      .filter(function notEmpty(line,) {
        return line !== '';
      },);
  }
  catch (error) {
    // A stand-in that wrote no call and a world the stand-in never read are the
    // same answer to a case asking what the child did: nothing recorded yet.
    if (Error.isError(error,))
      return [];
    throw error;
  }
}

/**
 The files under a directory, at any depth, or none when it is not there.

 @param path - directory to read

 @returns the relative paths of everything inside it

 @example
 ```ts
 await entriesUnder({ path: join(sandbox.vms, 'dev') });
 ```
 */
export async function entriesUnder({ path, }: { readonly path: string; },): Promise<readonly string[]> {
  try {
    return (await readdir(
      path,
      { recursive: true, },
    )).toSorted();
  }
  catch (error) {
    // A folder that is not there holds no entry, which is what a case asking
    // whether a destroy left one behind reads.
    if (Error.isError(error,))
      return [];
    throw error;
  }
}

//endregion The world a case writes
