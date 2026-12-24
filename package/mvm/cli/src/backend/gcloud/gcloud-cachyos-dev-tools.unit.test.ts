/**
 Controls for `create --image cachyos` on Google Cloud: which stored image a
 create boots, what it starts beside itself, and how the CachyOS dev-tools image
 is baked from the plain one.

 Every case runs the built `mvm` against `fixture.gcloud-cli-stand-in.ts` and a
 stand-in `systemd-run`. No provider is asked anything, no cloud machine exists
 anywhere and no guest script runs: the cases read the words the bake sends.

 @module
 */

import { access, } from 'node:fs/promises';
import {
  join,
  resolve as resolvePath,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BAKE_HELPER_MAX_RUN_SECONDS,
  CACHYOS_DEV_TOOLS_BAKE_LOCK_NAME,
  CACHYOS_DEV_TOOLS_IMAGE_LABEL_VALUE,
  CACHYOS_DEV_TOOLS_IMAGE_NAME_PREFIX,
  CACHYOS_DISK_SIZE_GB,
  CACHYOS_IMAGE_LABEL_VALUE,
  CACHYOS_MACHINE_CLEARING_SCRIPT,
  cachyosDevToolsImageLabels,
  claimStoredImageBake,
  devToolsRecipeOf,
  GCLOUD_BAKE_ROOT_ENV,
  GCLOUD_BAKE_UNIT,
  GCLOUD_BAKE_ZONE_ENV,
  GCLOUD_CACHYOS_BAKE_UNIT,
  MACHINE_CLEARING_SCRIPT,
  STORED_IMAGE_LIFETIME_MS,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  installFakeSystemdRun,
  systemdRunCalls,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { CLAIM_DELAY_ENV, } from '../../fixture.fake-systemd-run.ts';
import {
  WAIT_CASE_TIMEOUT_MS,
  waitForSystemdRunCalls,
} from '../../fixture.wait-for-systemd-run-calls.ts';
import {
  cachyosImageOfAge,
  callsOf,
  devToolsImageOfAge,
  HOUR_MS,
  labelsOfList,
  mvm,
  prepared,
  STAND_IN_PUBLIC_KEY,
  worldWith,
  ZONE,
} from './fixture.gcloud-cachyos.ts';
import {
  gcloudCalls,
  readGcloudWorld,
  type GcloudWorld,
  type WorldImage,
} from './fixture.gcloud-world.ts';

//region Fixtures

/**
 Repository root holding the lock file the recipe reads, from this package
 folder.
 */
const REPOSITORY_ROOT = resolvePath(
  process.cwd(),
  '../../..',
);

/**
 Digest of the CachyOS recipe this checkout makes.
 */
const { digest: CURRENT_DIGEST, } = await devToolsRecipeOf({
  root: REPOSITORY_ROOT,
  system: 'cachyos',
},);

/**
 A digest of another recipe, made up.
 */
const OTHER_DIGEST = 'fedcba9876543210fedcba9876543210';

/**
 A stored CachyOS dev-tools image of one age.

 @param ageMs - milliseconds since the image was made

 @param digest - recipe digest in its label

 @param name - image name

 @returns the record
 */
function bakedImage({
  ageMs,
  digest = CURRENT_DIGEST,
  name,
}: {
  readonly ageMs: number;
  readonly digest?: string;
  readonly name: string;
},): WorldImage {
  return {
    diskSizeGb: CACHYOS_DISK_SIZE_GB,
    labels: labelsOfList(cachyosDevToolsImageLabels({
      digest,
      madeAtMs: Date.now() - ageMs,
    },),),
    name,
  };
}

/**
 A sandbox's world with a stand-in `systemd-run`, and the recipe's lock named.

 @param sandbox - sandbox of the case

 @param world - records of the case

 @param lockRoot - folder the lock is looked for from

 @returns the state directory, the backend's data folder and the variables
 */
async function preparedForBake({
  lockRoot = REPOSITORY_ROOT,
  sandbox,
  world,
}: {
  readonly lockRoot?: string;
  readonly sandbox: Sandbox;
  readonly world: GcloudWorld;
},) {
  await installFakeSystemdRun({
    outcomes: [],
    sandbox,
  },);
  const made = await prepared({
    sandbox,
    world: worldWith(world,),
  },);
  return {
    ...made,
    env: {
      ...made.env,
      MVM_DEV_TOOLS_LOCK_ROOT: lockRoot,
      // Without its state folder the stand-in records nothing, and a case that expects no start would prove nothing.
      MVM_FAKE_VIRSH_DIR: sandbox.state,
      [CLAIM_DELAY_ENV]: '10',
    },
  };
}

/**
 Runs one create of the machine `dev` and answers its result and the creates it
 made.

 @param env - variables of the case

 @param image - image the create names, or empty text for none

 @param sandbox - sandbox of the case

 @param state - state directory of the stand-in

 @returns the exit status, both streams, the instance creates and the image creates
 */
async function create({
  env,
  image = 'cachyos',
  sandbox,
  state,
}: {
  readonly env: Readonly<Record<string, string>>;
  readonly image?: string;
  readonly sandbox: Sandbox;
  readonly state: string;
},) {
  const result = await mvm({
    args: [
      'create',
      'dev',
      ...((image === '') ? [] : ['--image', image,]),
      '--location',
      ZONE,
    ],
    env,
    sandbox,
  },);
  const calls = await gcloudCalls({ state, },);
  return {
    imageCreates: callsOf({
      calls,
      words: ['compute', 'images', 'create',],
    },),
    instanceCreates: callsOf({
      calls,
      words: ['compute', 'instances', 'create',],
    },),
    output: `${result.stdout}${result.stderr}`,
    result,
  };
}

/**
 Text of the one unit start the case's create made.

 @param sandbox - sandbox of the case

 @returns the words, joined by spaces
 */
async function oneUnitStart(sandbox: Sandbox,): Promise<string> {
  const [start, ...more] = await waitForSystemdRunCalls({
    atLeast: 1,
    sandbox,
  },);
  expect(more,).toHaveLength(0,);
  return (start?.args ?? []).join(' ',);
}

/**
 Runs `bake-stored-image` for the CachyOS image, as its unit does.

 @param env - variables of the case

 @param sandbox - sandbox of the case

 @returns the exit status and both streams
 */
async function bake({
  env,
  sandbox,
}: {
  readonly env: Readonly<Record<string, string>>;
  readonly sandbox: Sandbox;
},) {
  return await mvm({
    args: ['bake-stored-image',],
    env: {
      ...env,
      [GCLOUD_BAKE_ROOT_ENV]: REPOSITORY_ROOT,
      [GCLOUD_BAKE_ZONE_ENV]: ZONE,
      MVM_DEV_TOOLS_SYSTEM: 'cachyos',
    },
    sandbox,
  },);
}

/**
 Whether a file exists.

 @param path - file to look for

 @returns whether it can be reached
 */
async function exists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return false;
  }
}

//endregion Fixtures

await describe({
  name: 'Google Cloud create of a CachyOS machine with the dev tools',
  concurrency: 1,
  children: [
    it({
      name: 'boots the fresh stored image of this recipe as cachyos and bakes nothing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await preparedForBake({
          sandbox,
          world: {
            images: [
              bakedImage({
                ageMs: HOUR_MS,
                name: 'mvm-cachyos-devtools-fresh',
              },),
            ],
          },
        },);
        const { instanceCreates, output, result, } = await create({
          env,
          sandbox,
          state,
        },);
        expect({ code: result.exitCode, output: (result.exitCode === 0) ? '' : output, },).toEqual({ code: 0, output: '', },);
        expect(output,).toContain('booting the stored CachyOS dev-tools image mvm-cachyos-devtools-fresh (1 hour old)',);
        expect(instanceCreates,).toHaveLength(1,);
        const [machine = [],] = instanceCreates;
        expect(machine,).toContain('--image=mvm-cachyos-devtools-fresh',);
        expect(machine,).toContain('--image-project=blue-example-project',);
        expect(machine,).toContain('--labels=mvm=true,mvm-guest-account=cachyos',);
        expect(machine.join(' ',),).toContain(`ssh-keys=cachyos:${STAND_IN_PUBLIC_KEY}`,);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
      timeout: WAIT_CASE_TIMEOUT_MS,
    },),
    it({
      name: 'takes the image of this recipe before a newer one of another',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await preparedForBake({
          sandbox,
          world: {
            images: [
              bakedImage({
                ageMs: HOUR_MS,
                digest: OTHER_DIGEST,
                name: 'mvm-cachyos-devtools-newer',
              },),
              bakedImage({
                ageMs: HOUR_MS + HOUR_MS,
                name: 'mvm-cachyos-devtools-current',
              },),
            ],
          },
        },);
        const { instanceCreates, } = await create({
          env,
          sandbox,
          state,
        },);
        expect(instanceCreates[0],).toContain('--image=mvm-cachyos-devtools-current',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
      timeout: WAIT_CASE_TIMEOUT_MS,
    },),
    it({
      name: 'boots an image of another recipe, says so and starts a CachyOS bake in its own unit',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await preparedForBake({
          sandbox,
          world: {
            images: [
              bakedImage({
                ageMs: HOUR_MS,
                digest: OTHER_DIGEST,
                name: 'mvm-cachyos-devtools-old-recipe',
              },),
            ],
          },
        },);
        const { instanceCreates, output, } = await create({
          env,
          sandbox,
          state,
        },);
        expect(instanceCreates[0],).toContain('--image=mvm-cachyos-devtools-old-recipe',);
        expect(output,).toContain('made from another recipe',);
        const start = await oneUnitStart(sandbox,);
        expect(start,).toContain(`--unit=${GCLOUD_CACHYOS_BAKE_UNIT}`,);
        expect(start,).toContain('--setenv=MVM_DEV_TOOLS_SYSTEM=cachyos',);
      },
      timeout: WAIT_CASE_TIMEOUT_MS,
    },),
    it({
      name: 'makes the plain image when nothing is stored, boots it at once and starts the bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await preparedForBake({
          sandbox,
          world: { images: [], },
        },);
        const { imageCreates, instanceCreates, output, result, } = await create({
          env,
          sandbox,
          state,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(output,).toContain('no CachyOS dev-tools image is stored, so this create boots plain CachyOS without the dev tools',);
        // The plain image's small machine and the caller's machine; the bake runs in its unit.
        expect(instanceCreates,).toHaveLength(2,);
        expect(imageCreates,).toHaveLength(1,);
        const plainName = imageCreates[0]?.[3] ?? '';
        expect(instanceCreates[1],).toContain(`--image=${plainName}`,);
        const start = await oneUnitStart(sandbox,);
        expect(start,).toContain(`--unit=${GCLOUD_CACHYOS_BAKE_UNIT}`,);
        expect(start,).toContain('--backend gcloud bake-stored-image',);
        expect(start,).toContain(`--setenv=${GCLOUD_BAKE_ZONE_ENV}=${ZONE}`,);
      },
      timeout: WAIT_CASE_TIMEOUT_MS,
    },),
    it({
      name: 'removes a stored image 24 hours old, boots the plain one and starts the bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await preparedForBake({
          sandbox,
          world: {
            images: [
              bakedImage({
                ageMs: STORED_IMAGE_LIFETIME_MS,
                name: 'mvm-cachyos-devtools-expired',
              },),
              cachyosImageOfAge({
                ageMs: HOUR_MS,
                name: 'mvm-cachyos-plain-fresh',
              },),
            ],
          },
        },);
        const { instanceCreates, output, } = await create({
          env,
          sandbox,
          state,
        },);
        expect(output,).toContain('every stored CachyOS dev-tools image is 24 hours old or older',);
        expect(instanceCreates,).toHaveLength(1,);
        expect(instanceCreates[0],).toContain('--image=mvm-cachyos-plain-fresh',);
        const world = await readGcloudWorld({ state, },);
        expect((world.images ?? []).map(function nameOf(image,) {
          return image.name;
        },),).toEqual(['mvm-cachyos-plain-fresh',],);
        expect(await oneUnitStart(sandbox,),).toContain(`--unit=${GCLOUD_CACHYOS_BAKE_UNIT}`,);
      },
      timeout: WAIT_CASE_TIMEOUT_MS,
    },),
    it({
      name: 'boots plain CachyOS and starts no bake where no lock file is found',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await preparedForBake({
          lockRoot: sandbox.home,
          sandbox,
          world: {
            images: [
              cachyosImageOfAge({
                ageMs: HOUR_MS,
                name: 'mvm-cachyos-plain-fresh',
              },),
            ],
          },
        },);
        const { instanceCreates, output, result, } = await create({
          env,
          sandbox,
          state,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(output,).toContain('no chromapm.lock.json was found',);
        expect(instanceCreates[0],).toContain('--image=mvm-cachyos-plain-fresh',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
      timeout: WAIT_CASE_TIMEOUT_MS,
    },),
    ...([
      {
        expected: 'mvm-devtools-older',
        image: '',
        name: 'the default Ubuntu create',
      },
      {
        expected: 'mvm-cachyos-plain-older',
        image: 'cachyos-plain',
        name: 'a plain CachyOS create',
      },
    ] as const).map(function neverTaken(testCase,) {
      return it({
        name: `is never taken by ${testCase.name}, newer as it is`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          const { env, state, } = await preparedForBake({
            sandbox,
            world: {
              images: [
                devToolsImageOfAge({
                  ageMs: HOUR_MS + HOUR_MS,
                  name: 'mvm-devtools-older',
                },),
                cachyosImageOfAge({
                  ageMs: HOUR_MS + HOUR_MS,
                  name: 'mvm-cachyos-plain-older',
                },),
                bakedImage({
                  ageMs: HOUR_MS,
                  name: 'mvm-cachyos-devtools-newer',
                },),
              ],
            },
          },);
          const { instanceCreates, } = await create({
            env,
            image: testCase.image,
            sandbox,
            state,
          },);
          expect(instanceCreates[0],).toContain(`--image=${testCase.expected}`,);
        },
        timeout: WAIT_CASE_TIMEOUT_MS,
      },);
    },),
    it({
      name: 'is listed by a filter that names it, shown in leftovers and removed by name',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await preparedForBake({
          sandbox,
          world: {
            images: [
              bakedImage({
                ageMs: HOUR_MS,
                name: 'mvm-cachyos-devtools-fresh',
              },),
            ],
          },
        },);
        const leftovers = await mvm({
          args: ['leftovers',],
          env,
          sandbox,
        },);
        expect(leftovers.stdout,).toContain('stored CachyOS dev-tools image mvm-cachyos-devtools-fresh',);
        const removed = await mvm({
          args: ['remove-image', 'mvm-cachyos-devtools-fresh',],
          env,
          sandbox,
        },);
        expect(removed.exitCode,).toBe(0,);
        expect(removed.stdout,).toContain('removed the Google Cloud CachyOS dev-tools image',);
        expect((await readGcloudWorld({ state, },)).images,).toEqual([],);
        const [list = [],] = callsOf({
          calls: await gcloudCalls({ state, },),
          words: ['compute', 'images', 'list',],
        },);
        expect(list.join(' ',),).toContain(`labels.mvm=${CACHYOS_DEV_TOOLS_IMAGE_LABEL_VALUE}`,);
      },
      timeout: WAIT_CASE_TIMEOUT_MS,
    },),
  ],
},);

await describe({
  name: 'Google Cloud bake of the CachyOS dev-tools image',
  concurrency: 1,
  children: [
    it({
      name: 'bakes from the plain image, which it makes first, on a disk of that size, logged in as cachyos',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { data, env, state, } = await preparedForBake({
          sandbox,
          world: { images: [], },
        },);
        const result = await bake({
          env,
          sandbox,
        },);
        expect({ code: result.exitCode, output: (result.exitCode === 0) ? '' : `${result.stdout}${result.stderr}`, },).toEqual({ code: 0, output: '', },);
        const calls = await gcloudCalls({ state, },);
        const [plainHelper = [], machine = [], ...more] = callsOf({
          calls,
          words: ['compute', 'instances', 'create',],
        },);
        expect(more,).toHaveLength(0,);
        expect(plainHelper,).toContain('--image-family=ubuntu-2404-lts-amd64',);
        const [plain = [], baked = [],] = callsOf({
          calls,
          words: ['compute', 'images', 'create',],
        },);
        const machineName = machine[3] ?? '';
        expect(machineName.startsWith('mvm-cachyos-bake-',),).toBe(true,);
        expect(machine,).toContain(`--image=${plain[3] ?? ''}`,);
        expect(machine,).toContain('--image-project=blue-example-project',);
        expect(machine,).toContain(`--boot-disk-size=${String(CACHYOS_DISK_SIZE_GB,)}GB`,);
        expect(machine,).toContain('--labels=mvm=true,mvm-guest-account=cachyos',);
        expect(machine.join(' ',),).toContain(`ssh-keys=cachyos:${STAND_IN_PUBLIC_KEY}`,);
        // The machine has its end at Google, and is halted rather than stopped, which would take that end away.
        expect(machine,).toContain(`--max-run-duration=${String(BAKE_HELPER_MAX_RUN_SECONDS,)}s`,);
        expect(machine,).toContain('--instance-termination-action=DELETE',);
        expect(callsOf({
          calls,
          words: ['compute', 'instances', 'stop',],
        },),).toHaveLength(0,);

        // Every login on the bake machine is the account its image has.
        const logins = callsOf({
          calls,
          words: ['compute', 'ssh',],
        },)
          .map(function loginOf(call,) {
            return call[2] ?? '';
          },)
          .filter(function ofMachine(login,) {
            return login.endsWith(`@${machineName}`,);
          },);
        // The readiness probe, the recipe and the clearing.
        expect(logins.length,).toBeGreaterThan(0,);
        expect([...new Set(logins,),],).toEqual([`cachyos@${machineName}`,],);

        const sent = calls.map(function joined(call,) {
          return call.join(' ',);
        },)
          .join('\n',);
        expect(sent,).toContain('pacman --disable-sandbox --sync',);
        expect(sent,).toContain('rm --recursive --force /etc/pacman.d/gnupg',);
        expect(sent,).not.toContain('/var/lib/google-guest-agent',);

        const bakedName = baked[3] ?? '';
        expect(bakedName.startsWith(CACHYOS_DEV_TOOLS_IMAGE_NAME_PREFIX,),).toBe(true,);
        expect(baked,).toContain(`--source-disk=${machineName}`,);
        expect(baked,).toContain('--guest-os-features=UEFI_COMPATIBLE,GVNIC',);
        expect(baked,).toContain('--architecture=X86_64',);
        expect(baked.join(' ',),).toContain(`--labels=mvm=${CACHYOS_DEV_TOOLS_IMAGE_LABEL_VALUE},`,);
        expect(baked.join(' ',),).toContain(`mvm-image-digest=${CURRENT_DIGEST}`,);
        expect(plain.join(' ',),).toContain(`--labels=mvm=${CACHYOS_IMAGE_LABEL_VALUE},`,);
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        /**
         Lock the bake held.
         */
        const lockPath = join(
          data,
          `stored-image-bake-${CACHYOS_DEV_TOOLS_BAKE_LOCK_NAME}.lock`,
        );
        expect(await exists(lockPath,),).toBe(false,);
      },
      timeout: WAIT_CASE_TIMEOUT_MS,
    },),
    it({
      name: 'starts from the stored plain image when a fresh one stands, and leaves nothing of a failed clearing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { env, state, } = await preparedForBake({
          sandbox,
          world: {
            images: [
              cachyosImageOfAge({
                ageMs: HOUR_MS,
                name: 'mvm-cachyos-plain-fresh',
              },),
            ],
            sshCommandFails: 'cachyos-pacman-init',
          },
        },);
        const result = await bake({
          env,
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(`${result.stdout}${result.stderr}`,).toContain('clearing machine-specific state',);
        const creates = callsOf({
          calls: await gcloudCalls({ state, },),
          words: ['compute', 'instances', 'create',],
        },);
        expect(creates,).toHaveLength(1,);
        expect(creates[0],).toContain('--image=mvm-cachyos-plain-fresh',);
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect((world.images ?? []).map(function nameOf(image,) {
          return image.name;
        },),).toEqual(['mvm-cachyos-plain-fresh',],);
      },
      timeout: WAIT_CASE_TIMEOUT_MS,
    },),
    it({
      name: 'holds a lock of its own: the Ubuntu bake\'s does not stop it, and its own does',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const { data, env, state, } = await preparedForBake({
          sandbox,
          world: {
            images: [
              cachyosImageOfAge({
                ageMs: HOUR_MS,
                name: 'mvm-cachyos-plain-fresh',
              },),
            ],
          },
        },);
        /**
         Lock an Ubuntu bake of this computer holds, held here by the test.
         */
        const ubuntu = await claimStoredImageBake({
          backend: 'gcloud',
          directory: data,
          nowMs: Date.now(),
        },);
        expect(ubuntu.claimed,).toBe(true,);
        expect((await bake({
          env,
          sandbox,
        },)).exitCode,).toBe(0,);
        /**
         Instance creates of the bake beside the Ubuntu one.
         */
        const beside = callsOf({
          calls: await gcloudCalls({ state, },),
          words: ['compute', 'instances', 'create',],
        },);
        expect(beside,).toHaveLength(1,);
        /**
         Lock another CachyOS bake holds.
         */
        const own = await claimStoredImageBake({
          backend: CACHYOS_DEV_TOOLS_BAKE_LOCK_NAME,
          directory: data,
          nowMs: Date.now(),
        },);
        expect(own.claimed,).toBe(true,);
        expect((await bake({
          env,
          sandbox,
        },)).exitCode,).toBe(0,);
        expect(callsOf({
          calls: await gcloudCalls({ state, },),
          words: ['compute', 'instances', 'create',],
        },),).toHaveLength(1,);
      },
      timeout: WAIT_CASE_TIMEOUT_MS,
    },),
    it({
      name: 'clears what each system has, halting last, and checks the keyring service before removing the keyring',
      fn: async () => {
        const lines = CACHYOS_MACHINE_CLEARING_SCRIPT.split('\n',);
        const check = lines.indexOf('systemctl is-enabled --quiet cachyos-pacman-init.service',);
        const removal = lines.indexOf('rm --recursive --force /etc/pacman.d/gnupg',);
        expect(check,).toBeGreaterThan(lines.indexOf('set -eu',),);
        expect(removal,).toBeGreaterThan(check,);
        expect(lines.indexOf('systemctl halt',),).toBeGreaterThan(removal,);
        // The one trace removal of a system with pacman, not lines of this bake's own.
        expect(CACHYOS_MACHINE_CLEARING_SCRIPT,).toContain('mvm-pacman-keyring.conf',);
        // The recipe's trace removal covers every account's keys, the cachyos one with it.
        expect(lines,).toContain('rm --recursive --force /root/.ssh /home/*/.ssh',);
        expect(MACHINE_CLEARING_SCRIPT,).not.toContain('pacman',);
        expect(MACHINE_CLEARING_SCRIPT,).toContain('/home/ubuntu/.ssh/authorized_keys',);
        expect(GCLOUD_CACHYOS_BAKE_UNIT,).not.toBe(GCLOUD_BAKE_UNIT,);
      },
    },),
  ],
},);
