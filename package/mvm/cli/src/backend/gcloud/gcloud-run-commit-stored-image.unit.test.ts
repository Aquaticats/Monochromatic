/**
 Controls for the stored dev-tools image a Google Cloud `run-commit` boots its
 fresh worktree template disk from: the image a create would choose, the plain
 family and one bake when none stands, the fallback when the image is refused,
 the kept disk that wins over any image in its own zone and in no other, and an
 image too large for the disk.

 Every case runs the built `mvm` against the `gcloud` stand-in, in a disposable
 home. No machine, disk or image is made at any provider, and no claim about
 what Google Cloud answers rests on the stand-in.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';

import {
  devToolsRecipeOf,
  GCLOUD_DEFAULT_IMAGE_FAMILY,
  withVirtualizationTools,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  installFakeSystemdRun,
  runCli,
  systemdRunCalls,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  CLAIM_DELAY_ENV,
} from '../../fixture.fake-systemd-run.ts';
import {
  waitForSystemdRunCalls,
} from '../../fixture.wait-for-systemd-run-calls.ts';
import {
  ENDED_RUN_NAME,
  endedRunOffers,
  prepareEndedRun,
  type EndedRunCase,
} from './fixture.gcloud-ended-run.ts';
import {
  gcloudCalls,
  readGcloudWorld,
  type GcloudWorld,
  type WorldImage,
} from './fixture.gcloud-world.ts';
import { it, } from '../../fixture.test-limits.ts';

//region Fixtures

/**
 Recipe digest the stored images in the cases carry, hexadecimal so it can stand
 in a label value.
 */
const DIGEST = '0123456789abcdef0123456789abcdef';

/**
 Repository root holding the lock file the dev-tools recipe reads, found from
 wherever the test runner started the file.
 */
const REPOSITORY_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 Digest of the Ubuntu recipe this checkout makes, with the virtualization tools
 the Google Cloud bake adds.
 */
const CURRENT_DIGEST = withVirtualizationTools({
  recipe: await devToolsRecipeOf({ root: REPOSITORY_ROOT, }),
  system: 'ubuntu',
},).digest;

/**
 A fresh stored dev-tools image record.

 @param diskSizeGb - disk size the image needs

 @param name - image name

 @returns the image record the stand-in world holds

 @example
 ```ts
 const image = devToolsImage({ diskSizeGb: 50, name: 'mvm-devtools-fresh' });
 ```
 */
function devToolsImage({
  ageMs = 3_600_000,
  digest = CURRENT_DIGEST,
  diskSizeGb = 50,
  name,
}: {
  readonly ageMs?: number;
  readonly digest?: string;
  readonly diskSizeGb?: number;
  readonly name: string;
},): WorldImage {
  return {
    diskSizeGb,
    labels: {
      mvm: 'true',
      'mvm-image-base': GCLOUD_DEFAULT_IMAGE_FAMILY,
      'mvm-image-made-at': String(Date.now() - ageMs,),
      'mvm-image-digest': digest,
    },
    name,
  };
}

/**
 Prepares the checkout of one case.

 @param sandbox - sandbox of the case, which the case disposes of, because the stand-in socket in it keeps the test process alive

 @param world - world the stand-in answers, without machine types and zones

 @returns the prepared checkout
 */
async function prepareCase({
  sandbox,
  world,
}: {
  readonly sandbox: Sandbox;
  readonly world: GcloudWorld;
},): Promise<EndedRunCase> {
  const prepared = await prepareEndedRun({
    sandbox,
    world: {
      ...endedRunOffers([ENDED_RUN_ZONE,]),
      ...world,
    },
  },);
  await writeFile(
    join(sandbox.home, 'chromapm.lock.json',),
    await readFile(join(REPOSITORY_ROOT, 'chromapm.lock.json',), 'utf8',),
  );
  return prepared;
}

/**
 The one zone the cases offer.
 */
const ENDED_RUN_ZONE = 'northamerica-northeast1-a';

/**
 Runs one `mvm --backend gcloud run-commit` in the prepared checkout.

 @param args - words after the backend words

 @param env - variables beside the prepared ones

 @param prepared - prepared checkout

 @param sandbox - sandbox of the case

 @returns the exit status and both streams
 */
async function runCommit({
  args = ['run-commit', '--name', ENDED_RUN_NAME, '--', 'true',],
  env = {},
  prepared,
  sandbox,
}: {
  readonly args?: readonly string[];
  readonly env?: Readonly<Record<string, string>>;
  readonly prepared: EndedRunCase;
  readonly sandbox: Sandbox;
},) {
  return await runCli({
    args,
    backendWords: ['--backend', 'gcloud',],
    cwd: prepared.work,
    env: {
      ...prepared.env,
      ...env,
    },
    sandbox,
  },);
}

/**
 Installs the stand-in `systemd-run` and answers the environment it needs.

 @param sandbox - sandbox of the case

 @returns variables the bake start needs
 */
async function bakeUnitEnv(sandbox: Sandbox,): Promise<Readonly<Record<string, string>>> {
  await installFakeSystemdRun({ sandbox, },);
  return {
    [CLAIM_DELAY_ENV]: '10',
    MVM_FAKE_VIRSH_DIR: sandbox.state,
  };
}

/**
 Disk create calls the stand-in recorded, each as one line.

 @param state - state directory of the stand-in

 @returns each call as one line
 */
async function diskCreates(state: string,): Promise<readonly string[]> {
  return (await gcloudCalls({ state, },))
    .map(function lineOf(call,) {
      return call.join(' ',);
    },)
    .filter(function isCreate(line,) {
      return line.startsWith('compute disks create',);
    },);
}

//endregion Fixtures

await describe({
  name: 'a Google Cloud run-commit booting the stored dev-tools image',
  children: [
    it({
      name: 'makes its fresh template disk from the stored image create would choose, with the run labels only, and starts no bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const prepared = await prepareCase({
          sandbox,
          world: {
            images: [devToolsImage({ name: 'mvm-devtools-fresh', }),],
            project: 'blue-example-project',
          },
        },);
        const result = await runCommit({ prepared, sandbox, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('booting the stored Google Cloud dev-tools image mvm-devtools-fresh',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
        const creates = await diskCreates(prepared.state,);
        expect(creates,).toHaveLength(1,);
        expect(creates[0],).toContain('--image=mvm-devtools-fresh',);
        expect(creates[0],).toContain('--image-project=blue-example-project',);
        expect(creates[0],).not.toContain('--image-family=ubuntu-2604-lts-amd64',);
        expect(creates[0],).toContain('--size=50GB',);
        const world = await readGcloudWorld({ state: prepared.state, },);
        const disk = world.disks?.[0];
        expect(disk?.labels,).toEqual({
          'mvm': 'true',
          'mvm-run-commit': ENDED_RUN_NAME,
          'mvm-run-host': disk?.labels?.['mvm-run-host'],
          'mvm-template': ENDED_RUN_NAME,
        },);
        expect(disk?.labels?.['mvm-image-made-at'],).toBeUndefined();
        expect(disk?.labels?.['mvm-image-digest'],).toBeUndefined();
      },
    },),
    it({
      name: 'takes the image of this recipe before a newer one of another recipe and starts no bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await bakeUnitEnv(sandbox,);
        const prepared = await prepareCase({
          sandbox,
          world: {
            images: [
              devToolsImage({
                ageMs: 1_800_000,
                digest: DIGEST,
                name: 'mvm-devtools-newer-other',
              },),
              devToolsImage({
                ageMs: 3_600_000,
                name: 'mvm-devtools-current',
              },),
            ],
            project: 'blue-example-project',
          },
        },);
        const result = await runCommit({ prepared, sandbox, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('booting the stored Google Cloud dev-tools image mvm-devtools-current',);
        expect(result.stderr,).not.toContain('booting the stored Google Cloud dev-tools image mvm-devtools-newer-other',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
        const creates = await diskCreates(prepared.state,);
        expect(creates[0],).toContain('--image=mvm-devtools-current',);
      },
    },),
    it({
      name: 'boots an image of another recipe, says why and starts one bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const prepared = await prepareCase({
          sandbox,
          world: {
            images: [devToolsImage({
              digest: DIGEST,
              name: 'mvm-devtools-other-recipe',
            },),],
            project: 'blue-example-project',
          },
        },);
        const env = await bakeUnitEnv(sandbox,);
        const result = await runCommit({ env, prepared, sandbox, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('booting the stored Google Cloud dev-tools image mvm-devtools-other-recipe',);
        expect(result.stderr,).toContain('made from another recipe',);
        expect(result.stderr,).toContain('the missing dev tools are installed on this machine',);
        expect(result.stderr,).toContain('starts a dev-tools image bake beside itself',);
        const creates = await diskCreates(prepared.state,);
        expect(creates[0],).toContain('--image=mvm-devtools-other-recipe',);
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: 'mvm-gcloud-stored-image-bake',
        },),).toContain('bake-stored-image',);
      },
    },),
    it({
      name: 'boots the plain family and starts one bake when no stored image stands',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const prepared = await prepareCase({
          sandbox,
          world: {
            images: [],
            project: 'blue-example-project',
          },
        },);
        const env = await bakeUnitEnv(sandbox,);
        const result = await runCommit({ env, prepared, sandbox, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('no dev-tools image is stored',);
        expect(result.stderr,).toContain('starts a dev-tools image bake beside itself',);
        const creates = await diskCreates(prepared.state,);
        expect(creates,).toHaveLength(1,);
        expect(creates[0],).toContain('--image-family=ubuntu-2604-lts-amd64',);
        expect(creates[0],).toContain('--size=20GB',);
        const unitArgs = await waitForSystemdRunCalls({
          sandbox,
          unitName: 'mvm-gcloud-stored-image-bake',
        },);
        expect(unitArgs,).toContain('--unit=mvm-gcloud-stored-image-bake',);
        expect(unitArgs,).toContain('bake-stored-image',);
      },
    },),
    it({
      name: 'falls back to the plain family with one line and starts a bake when the stored image is refused',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const prepared = await prepareCase({
          sandbox,
          world: {
            images: [devToolsImage({ name: 'mvm-devtools-refused', }),],
            project: 'blue-example-project',
            refuseImages: ['mvm-devtools-refused',],
          },
        },);
        const env = await bakeUnitEnv(sandbox,);
        const result = await runCommit({ env, prepared, sandbox, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('the stored dev-tools image mvm-devtools-refused was refused',);
        expect(result.stderr,).toContain('creating the boot disk from the plain Ubuntu family instead',);
        const creates = await diskCreates(prepared.state,);
        expect(creates,).toHaveLength(2,);
        expect(creates[0],).toContain('--image=mvm-devtools-refused',);
        expect(creates[1],).toContain('--image-family=ubuntu-2604-lts-amd64',);
        expect(creates[1],).toContain('--size=20GB',);
        await waitForSystemdRunCalls({
          sandbox,
          unitName: 'mvm-gcloud-stored-image-bake',
        },);
      },
    },),
    it({
      name: 'keeps the kept template disk ahead of a fresh stored image',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const prepared = await prepareCase({
          sandbox,
          world: {
            disks: [{
              creationTimestamp: new Date()
                .toISOString(),
              labels: {
                mvm: 'true',
                'mvm-run-commit': ENDED_RUN_NAME,
                'mvm-run-host': '0123456789abcdef',
                'mvm-template': ENDED_RUN_NAME,
              },
              name: `mvm-${ENDED_RUN_NAME}`,
              zone: ENDED_RUN_ZONE,
            },],
            images: [devToolsImage({ name: 'mvm-devtools-fresh', }),],
            project: 'blue-example-project',
          },
        },);
        const result = await runCommit({ prepared, sandbox, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain(`trying the kept template disk mvm-${ENDED_RUN_NAME}`,);
        expect(result.stderr,).not.toContain('booting the stored Google Cloud dev-tools image');
        expect(await diskCreates(prepared.state,),).toEqual([],);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
        const instanceCreate = (await gcloudCalls({ state: prepared.state, },))
          .map(function lineOf(call,) {
            return call.join(' ',);
          },)
          .find(function isCreate(line,) {
            return line.startsWith('compute instances create',);
          },);
        expect(instanceCreate,).toContain(`--disk=name=mvm-${ENDED_RUN_NAME},boot=yes,auto-delete=no`,);
      },
    },),
    it({
      name: 'uses a kept template disk at least as large as --disk-gib',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const prepared = await prepareCase({
          sandbox,
          world: {
            disks: [{
              creationTimestamp: new Date()
                .toISOString(),
              labels: {
                mvm: 'true',
                'mvm-run-commit': ENDED_RUN_NAME,
                'mvm-run-host': '0123456789abcdef',
                'mvm-template': ENDED_RUN_NAME,
              },
              name: `mvm-${ENDED_RUN_NAME}`,
              sizeGb: 150,
              zone: ENDED_RUN_ZONE,
            },],
            images: [],
            project: 'blue-example-project',
          },
        },);
        const result = await runCommit({
          args: ['run-commit', '--name', ENDED_RUN_NAME, '--disk-gib', '100', '--', 'true',],
          prepared,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain(`trying the kept template disk mvm-${ENDED_RUN_NAME}`,);
        expect(await diskCreates(prepared.state,),).toEqual([],);
      },
    },),
    it({
      name: 'makes a larger disk when the kept template disk is smaller than --disk-gib',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const prepared = await prepareCase({
          sandbox,
          world: {
            disks: [{
              creationTimestamp: new Date()
                .toISOString(),
              labels: {
                mvm: 'true',
                'mvm-run-commit': ENDED_RUN_NAME,
                'mvm-run-host': '0123456789abcdef',
                'mvm-template': ENDED_RUN_NAME,
              },
              name: `mvm-${ENDED_RUN_NAME}`,
              sizeGb: 20,
              zone: ENDED_RUN_ZONE,
            },],
            images: [devToolsImage({ name: 'mvm-devtools-fresh', }),],
            project: 'blue-example-project',
          },
        },);
        const result = await runCommit({
          args: ['run-commit', '--name', ENDED_RUN_NAME, '--disk-gib', '100', '--', 'true',],
          prepared,
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('smaller than the 100 GiB asked for',);
        const creates = await diskCreates(prepared.state,);
        expect(creates,).toHaveLength(1,);
        expect(creates[0],).toContain('--size=100GB',);
      },
    },),
    it({
      name: 'boots a fresh disk from the stored image in another zone when the zone of the kept disk has no capacity',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Zone that has room, dearer to reach than the kept disk's own.
         */
        const otherZone = 'us-central1-a';
        const prepared = await prepareCase({
          sandbox,
          world: {
            ...endedRunOffers([ENDED_RUN_ZONE, otherZone,]),
            disks: [{
              creationTimestamp: new Date()
                .toISOString(),
              labels: {
                mvm: 'true',
                'mvm-run-commit': ENDED_RUN_NAME,
                'mvm-run-host': '0123456789abcdef',
                'mvm-template': ENDED_RUN_NAME,
              },
              name: `mvm-${ENDED_RUN_NAME}`,
              zone: ENDED_RUN_ZONE,
            },],
            images: [devToolsImage({ name: 'mvm-devtools-fresh', }),],
            project: 'blue-example-project',
            spotCapacityZones: [ENDED_RUN_ZONE,],
            standardCapacityZones: [ENDED_RUN_ZONE,],
          },
        },);
        const result = await runCommit({ prepared, sandbox, },);
        expect((result.exitCode === 0) ? '' : result.stderr,).toBe('',);
        expect(result.stderr,).toContain('a machine in another zone starts from the stored dev-tools image mvm-devtools-fresh',);
        const creates = await diskCreates(prepared.state,);
        expect(creates,).toHaveLength(1,);
        expect(creates[0],).toContain(`--zone=${otherZone}`,);
        expect(creates[0],).toContain('--image=mvm-devtools-fresh',);
        expect(creates[0],).not.toContain('--image-family=ubuntu-2604-lts-amd64',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'boots the plain family with no bake when the stored image needs a disk larger than the run-commit disk allows',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const prepared = await prepareCase({
          sandbox,
          world: {
            images: [devToolsImage({ diskSizeGb: 500, name: 'mvm-devtools-huge', }),],
            project: 'blue-example-project',
          },
        },);
        const result = await runCommit({ prepared, sandbox, },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('needs a 500 GiB disk and this create asks for 50 GiB',);
        expect(result.stderr,).toContain('boots the plain Ubuntu family and starts no bake');
        const creates = await diskCreates(prepared.state,);
        expect(creates,).toHaveLength(1,);
        expect(creates[0],).toContain('--image-family=ubuntu-2604-lts-amd64',);
        expect(creates[0],).toContain('--size=20GB',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
  ],
},);
