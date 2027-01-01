/**
 What the Google Cloud CachyOS test files share: the world a case starts from,
 stored image records of one age, a prepared sandbox and the built `mvm` run
 against `fixture.gcloud-cli-stand-in.ts`. Every record here is made up.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  CACHYOS_DISK_SIZE_GB,
  cachyosImageLabels,
  GCLOUD_DEFAULT_IMAGE_FAMILY,
  GCLOUD_IMAGE_WAIT_POLL_ENV,
  storedImageLabels,
} from '../../../dist/final/node/index.mjs';
import {
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  gcloudEnv,
  prepareGcloudWorld,
  type GcloudWorld,
  type WorldImage,
} from './fixture.gcloud-world.ts';

//region Fixtures

/**
 Time between two looks at the stand-in's state.
 */
export const POLL_MS = 20;

/**
 The stand-in host public key line; material made up for the stand-in, not a key.
 */
export const STAND_IN_PUBLIC_KEY = 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey mvm-stand-in';

/**
 A digest made up for stored images.
 */
export const DIGEST = '0123456789abcdef0123456789abcdef';

/**
 Zone every case creates in.
 */
export const ZONE = 'northamerica-northeast1-a';

/**
 One hour in milliseconds.
 */
export const HOUR_MS = 3_600_000;

/**
 World every create case starts from.

 @param extra - records and scenario of the case

 @returns the world

 @example
 ```ts
 const world = worldWith({ images: [] });
 ```
 */
export function worldWith(extra: GcloudWorld,): GcloudWorld {
  return {
    machineTypes: [
      {
        guestCpus: 2,
        memoryMb: 4_096,
        name: 'e2-medium',
        zone: ZONE,
      },
      {
        guestCpus: 4,
        memoryMb: 8_192,
        name: 'n4-highcpu-4',
        zone: ZONE,
      },
    ],
    project: 'blue-example-project',
    zones: [
      {
        name: ZONE,
        region: 'northamerica-northeast1',
        status: 'UP',
      },
    ],
    ...extra,
  };
}

/**
 Label list of an image as the stand-in's record holds it.

 @param list - comma-separated `key=value` pairs

 @returns the labels

 @example
 ```ts
 labelsOfList('mvm=true'); // { mvm: 'true' }
 ```
 */
export function labelsOfList(list: string,): Record<string, string> {
  return Object.fromEntries(list.split(',',)
    .map(function pair(text,) {
      /**
       Where the key ends.
       */
      const at = text.indexOf('=',);
      return [
        text.slice(
          0,
          at,
        ),
        text.slice(at + 1,),
      ];
    },),);
}

/**
 A stored plain CachyOS image of one age.

 @param ageMs - milliseconds since the image was made

 @param name - image name

 @returns the record

 @example
 ```ts
 const image = cachyosImageOfAge({ ageMs: HOUR_MS, name: 'mvm-cachyos-plain-fresh' });
 ```
 */
export function cachyosImageOfAge({
  ageMs,
  name,
}: {
  readonly ageMs: number;
  readonly name: string;
},): WorldImage {
  return {
    diskSizeGb: CACHYOS_DISK_SIZE_GB,
    labels: labelsOfList(cachyosImageLabels({
      digest: DIGEST,
      madeAtMs: Date.now() - ageMs,
    },),),
    name,
  };
}

/**
 A stored dev-tools image of one age.

 @param ageMs - milliseconds since the image was made

 @param name - image name

 @returns the record

 @example
 ```ts
 const image = devToolsImageOfAge({ ageMs: HOUR_MS, name: 'mvm-devtools-fresh' });
 ```
 */
export function devToolsImageOfAge({
  ageMs,
  name,
}: {
  readonly ageMs: number;
  readonly name: string;
},): WorldImage {
  return {
    diskSizeGb: 50,
    labels: labelsOfList(storedImageLabels({
      base: GCLOUD_DEFAULT_IMAGE_FAMILY,
      digest: DIGEST,
      madeAtMs: Date.now() - ageMs,
    },),),
    name,
  };
}

/**
 Writes a world and a host keypair, and answers the variables a command needs.

 @param sandbox - sandbox of the case

 @param world - world of the case

 @returns the state directory, the backend's data folder and the variables

 @example
 ```ts
 const { env, state } = await prepared({ sandbox, world: worldWith({}) });
 ```
 */
export async function prepared({
  sandbox,
  world,
}: {
  readonly sandbox: Sandbox;
  readonly world: GcloudWorld;
},): Promise<{
  readonly state: string;
  readonly data: string;
  readonly env: Readonly<Record<string, string>>;
}> {
  /**
   State directory of the stand-in.
   */
  const state = await prepareGcloudWorld({
    sandbox,
    world,
  },);
  /**
   Folder holding the keypair and the bake lock.
   */
  const data = join(
    sandbox.state,
    'gcloud-host',
  );
  await mkdir(
    data,
    { recursive: true, },
  );
  await writeFile(
    join(
      data,
      'id_ed25519',
    ),
    'stand-in private key; no ssh reads it in this case\n',
    { mode: 0o600, },
  );
  await writeFile(
    join(
      data,
      'id_ed25519.pub',
    ),
    `${STAND_IN_PUBLIC_KEY}\n`,
  );
  return {
    data,
    env: {
      ...gcloudEnv({ state, }),
      MVM_GCLOUD_DATA_DIR: data,
      MVM_GCLOUD_NETWORK: 'external-ip',
      [GCLOUD_IMAGE_WAIT_POLL_ENV]: String(POLL_MS,),
    },
    state,
  };
}

/**
 Runs the built `mvm` on the gcloud backend.

 @param args - words after the backend words

 @param env - variables of the case

 @param sandbox - sandbox of the case

 @returns the exit status and both streams

 @example
 ```ts
 const result = await mvm({ args: ['create', 'dev'], env, sandbox });
 ```
 */
export async function mvm({
  args,
  env,
  sandbox,
}: {
  readonly args: readonly string[];
  readonly env: Readonly<Record<string, string>>;
  readonly sandbox: Sandbox;
},): Promise<Awaited<ReturnType<typeof runCli>>> {
  return await runCli({
    args,
    backendWords: [
      '--backend',
      'gcloud',
    ],
    env,
    sandbox,
  },);
}

/**
 Calls of the stand-in that start with some words.

 @param calls - recorded calls

 @param words - leading words

 @returns the matching calls

 @example
 ```ts
 const creates = callsOf({ calls, words: ['compute', 'instances', 'create'] });
 ```
 */
export function callsOf({
  calls,
  words,
}: {
  readonly calls: readonly (readonly string[])[];
  readonly words: readonly string[];
},): readonly (readonly string[])[] {
  return calls.filter(function starts(call,) {
    return words.every(function same(
      word,
      index,
    ) {
      return call[index] === word;
    },);
  },);
}

//endregion Fixtures
