/**
 Controls for the Google Cloud stored dev-tools image: which stored image a
 create uses at fresh, exactly 24 hours, older and no-image times; two images at
 once; an unreadable listing and a refused image falling back to the plain
 family; `--image ubuntu-plain`, an arm64 create and a named image keeping what
 they do; expired images removed when a listing meets them; and what a
 create starts beside itself.

 Every case runs the built `mvm` against `fixture.gcloud-cli-stand-in.ts` in a
 sandbox with a disposable home. No provider is asked anything and no cloud
 machine exists anywhere; the stand-in's records are hand-written stand-ins for
 Google Cloud's answers.

 @module
 */

import { spawn as startProcess, } from 'node:child_process';
import {
  access,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, resolve as resolvePath, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  bakeGcloudDevToolsImage,
  gcloudBootImageOf,
  GCLOUD_BAKE_UNIT,
  GCLOUD_PLAIN_IMAGE_NAME,
  GCLOUD_STORED_IMAGE_DIGEST_LABEL,
  GCLOUD_STORED_IMAGE_MADE_AT_LABEL,
  storedImageLabels,
  STORED_IMAGE_LIFETIME_MS,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  CLI_PATH,
  installFakeSystemdRun,
  runCli,
  systemdRunCalls,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  CLAIM_DELAY_ENV,
  type SystemdRunOutcome,
} from '../../fixture.fake-systemd-run.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  readGcloudWorld,
  type WorldImage,
} from './fixture.gcloud-world.ts';

//region Fixtures

/**
 The stand-in host public key line; material made up for the stand-in, not a key.
 */
const STAND_IN_PUBLIC_KEY = 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey mvm-stand-in';

/**
 Recipe digest the stored images in the cases carry, hexadecimal so it can stand
 in a label value.
 */
const DIGEST = '0123456789abcdef0123456789abcdef';

/**
 Repository root holding the lock file the dev-tools recipe reads, from this
 package folder.
 */
const REPOSITORY_ROOT = resolvePath(
  process.cwd(),
  '../../..',
);

/**
 Machine types the stand-in worlds offer, a small E2 type first that the bake
 machine asks for.
 */
const MACHINE_TYPES = [
  {
    guestCpus: 2,
    memoryMb: 4_096,
    name: 'e2-medium',
    zone: 'northamerica-northeast1-a',
  },
  {
    guestCpus: 4,
    memoryMb: 8_192,
    name: 'n4-highcpu-4',
    zone: 'northamerica-northeast1-a',
  },
  {
    guestCpus: 4,
    memoryMb: 8_192,
    name: 'n4-highcpu-4',
    zone: 'us-central1-a',
  },
] as const;

/**
 Zones the stand-in worlds offer.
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
 Milliseconds the cases wait for the stand-in `systemd-run` to record its call.
 */
const BAKE_START_WAIT_MS = 5_000;

/**
 Milliseconds between two polls of the stand-in's call log.
 */
const POLL_MS = 20;

/**
 A stored dev-tools image record made an age before a fixed time.

 @param ageMs - milliseconds before the current time the image was made

 @param name - image name

 @param nowMs - current time in milliseconds since the Unix epoch

 @returns the image record the stand-in world holds

 @example
 ```ts
 const image = devToolsImageOfAge({ ageMs: 3_600_000, name: 'mvm-devtools-fresh', nowMs: Date.now() });
 ```
 */
function devToolsImageOfAge({
  ageMs,
  name,
  nowMs,
}: {
  readonly ageMs: number;
  readonly name: string;
  readonly nowMs: number;
},): WorldImage {
  return {
    diskSizeGb: 50,
    labels: Object.fromEntries(storedImageLabels({
      digest: DIGEST,
      madeAtMs: nowMs - ageMs,
    },)
      .split(',',)
      .map(function pair(text,) {
        /**
         Key of the label pair.
         */
        const at = text.indexOf('=',);
        return [text.slice(
          0,
          at,
        ), text.slice(at + 1,),];
      },)),
    name,
  };
}

/**
 Writes a host keypair into a sandbox's data folder and answers the variable
 naming that folder, so `ssh-keygen` need not exist.

 @param sandbox - sandbox whose state directory holds the keypair

 @returns the `MVM_GCLOUD_DATA_DIR` environment variable

 @example
 ```ts
 const env = await hostKeyEnv({ sandbox });
 ```
 */
async function hostKeyEnv({ sandbox, }: { readonly sandbox: Sandbox; },): Promise<Readonly<Record<string, string>>> {
  /**
   Directory the backend keeps its host keypair and bake lock in.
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
    `${STAND_IN_PUBLIC_KEY}\n`,
  );
  return { MVM_GCLOUD_DATA_DIR: dir, };
}

/**
 Runs one command of the built `mvm` on the gcloud backend against the stand-in.

 @param args - words after the backend words

 @param env - variables naming the stand-in and its state

 @param sandbox - sandbox whose home and PATH the child gets

 @returns the exit status and both streams

 @example
 ```ts
 const result = await runGcloudCli({ args: ['create', 'dev'], env, sandbox });
 ```
 */
async function runGcloudCli({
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
    backendWords: ['--backend', 'gcloud',],
    env,
    sandbox,
  },);
}

/**
 Polls the stand-in `systemd-run` log until a bake unit start is recorded, or
 the wait runs out.

 @param sandbox - sandbox whose stand-in records its calls

 @returns the recorded call's arguments, or empty when none arrived

 @example
 ```ts
 const args = await bakeUnitCall({ sandbox });
 ```
 */
async function bakeUnitCall({ sandbox, }: { readonly sandbox: Sandbox; },): Promise<readonly string[]> {
  /**
   When this wait gives up unless the start arrived first.
   */
  const deadline = Date.now() + BAKE_START_WAIT_MS;
  while (Date.now() < deadline) {
    /**
     Recorded stand-in calls so far.
     */
    // oxlint-disable-next-line no-await-in-loop -- one short poll until the stand-in records the awaited call
    const calls = await systemdRunCalls(sandbox,);
    /**
     The call that starts the bake unit, when one was recorded.
     */
    const found = calls.find(function isBakeUnit(call,) {
      return call.args.some(function namesUnit(argument,) {
        return argument === `--unit=${GCLOUD_BAKE_UNIT}`;
      },);
    },);
    if (found !== undefined)
      return found.args;
    // oxlint-disable-next-line no-await-in-loop -- one short poll interval until the detached start arrives
    await wait(POLL_MS,);
  }
  return [];
}

/**
 Installs a stand-in `systemd-run` whose starts answer quickly and leave the
 marker the fake virsh would read, so a create's bake start is recorded without
 waiting a second.

 @param sandbox - sandbox receiving the executable

 @param outcomes - answers the stand-in gives its starts, in order

 @example
 ```ts
 await installFakeSystemdRunForBake({ sandbox });
 ```
 */
async function installFakeSystemdRunForBake({
  outcomes = [],
  sandbox,
}: {
  readonly outcomes?: readonly SystemdRunOutcome[];
  readonly sandbox: Sandbox;
},): Promise<void> {
  await installFakeSystemdRun({
    outcomes,
    sandbox,
  },);
}

/**
 Starts one built `mvm` command in the background and answers its process so a
 case can signal the process its own command started.

 @param args - words after the backend words

 @param env - variables naming the stand-in and its state

 @param sandbox - sandbox whose home and PATH the child gets

 @returns the child process and the promise that resolves when it exits

 @example
 ```ts
 const child = runCliInBackground({ args: ['bake-stored-image'], env, sandbox });
 ```
 */
function runCliInBackground({
  args,
  env,
  sandbox,
}: {
  readonly args: readonly string[];
  readonly env: Readonly<Record<string, string>>;
  readonly sandbox: Sandbox;
},): {
  readonly exited: Promise<void>;
  readonly kill: (signal: NodeJS.Signals,) => boolean;
} {
  /**
   Child process running the built mvm command.
   */
  const child = startProcess(
    process.execPath,
    [
      CLI_PATH,
      '--backend',
      'gcloud',
      ...args,
    ],
    {
      env: {
        HOME: sandbox.home,
        MVM_QEMU_IMG_COMMAND: '',
        MVM_VIRSH_COMMAND: '',
        PATH: sandbox.bin,
        XDG_RUNTIME_DIR: sandbox.home,
        ...env,
      },
      stdio: 'ignore',
    },
  );
  return {
    exited: new Promise<void>(function whenExited(resolve,) {
      child.once(
        'exit',
        function onExit(): void {
          resolve();
        },
      );
    },),
    kill(signal: NodeJS.Signals,): boolean {
      return child.kill(signal,);
    },
  };
}

/**
 Sets one environment variable for the duration of a `using` scope, restoring it
 after.

 @param name - variable to set

 @param value - value to set, or nothing to remove it

 @returns a disposable that restores the variable

 @example
 ```ts
 using _env = withEnv({ name: 'MVM_GCLOUD_NETWORK', value: 'external-ip' });
 ```
 */
function withEnv({
  name,
  value,
}: {
  readonly name: string;
  readonly value?: string;
},): Disposable {
  /**
   Value the variable held before this scope.
   */
  const prior = process.env[name];
  if (value === undefined) {
    Reflect.deleteProperty(process.env, name,);
  }
  else {
    process.env[name] = value;
  }
  return {
    [Symbol.dispose](): void {
      if (prior === undefined) {
        Reflect.deleteProperty(process.env, name,);
      }
      else {
        process.env[name] = prior;
      }
    },
  };
}

/**
 Sets every process variable a direct bake call needs to reach the stand-in and
 restores them when the scope ends.

 @param sandbox - sandbox holding the disposable data folder

 @param state - stand-in state directory

 @returns a disposable restoring every variable it set

 @example
 ```ts
 using _env = await withBakeEnvironment({ sandbox, state });
 ```
 */
async function withBakeEnvironment({
  sandbox,
  state,
}: {
  readonly sandbox: Sandbox;
  readonly state: string;
},): Promise<Disposable> {
  /**
   Variables to set, from the sandbox and the stand-in.
   */
  const values: Record<string, string> = {
    ...gcloudEnv({ state, }),
    ...await hostKeyEnv({ sandbox, }),
    MVM_GCLOUD_NETWORK: 'external-ip',
    MVM_GCLOUD_PROJECT: 'blue-example-project',
  };
  /**
   Disposables restoring each variable.
   */
  const disposables = Object.entries(values,)
    .map(function setOne([name, value,],) {
      return withEnv({
        name,
        value,
      },);
    },);
  return {
    [Symbol.dispose](): void {
      for (const disposable of disposables.toReversed())
        disposable[Symbol.dispose]();
    },
  };
}

/**
 A logger that writes nothing, for direct bake calls.
 */
const QUIET_LOG = {
  debug() {},
  info() {},
};

/**
 Whether one path exists.

 @param path - path to check

 @returns whether it can be reached

 @example
 ```ts
 await fileExists('/some/path');
 ```
 */
async function fileExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    if (!(Error.isError(error,)))
      throw error;
    return false;
  }
}

//endregion Fixtures

await describe({
  name: 'Google Cloud stored dev-tools image through create',
  concurrency: 1,
  children: [
    it({
      name: 'boots the stored image when it is fresh, naming it and its age, with no bake started',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Image made an hour ago.
         */
        const fresh = devToolsImageOfAge({
          ageMs: 3_600_000,
          name: 'mvm-devtools-fresh',
          nowMs: Date.now(),
        },);
        /**
         State directory holding the fresh stored image.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [fresh,],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('booting the stored Google Cloud dev-tools image mvm-devtools-fresh',);
        expect(result.stdout,).toContain('1 hour old',);
        expect(result.stdout,).not.toContain('starting a dev-tools image bake',);
        /**
         Recorded create calls.
         */
        const calls = await gcloudCalls({ state, },);
        /**
         The instances create call.
         */
        const createCall = calls.find(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(createCall,).toContain('--image=mvm-devtools-fresh',);
        expect(createCall,).toContain('--image-project=blue-example-project',);
        expect(createCall,).not.toContain('--image-family=ubuntu-2404-lts-amd64',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'boots the plain family and starts a bake when the stored image is exactly 24 hours old',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRunForBake({ sandbox, },);
        /**
         Time this case measures the image against.
         */
        const nowMs = Date.now();
        /**
         Image made exactly one lifetime before that time.
         */
        const atLimit = devToolsImageOfAge({
          ageMs: STORED_IMAGE_LIFETIME_MS,
          name: 'mvm-devtools-at-limit',
          nowMs,
        },);
        /**
         State directory holding the image at the limit.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [atLimit,],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
            MVM_FAKE_VIRSH_DIR: sandbox.state,
            [CLAIM_DELAY_ENV]: '10',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('every stored dev-tools image is 24 hours old or older',);
        expect(result.stdout,).toContain('starts a dev-tools image bake beside itself',);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        /**
         The instances create call.
         */
        const createCall = calls.find(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(createCall,).toContain('--image-family=ubuntu-2404-lts-amd64',);
        expect(createCall,).not.toContain('--image=mvm-devtools-at-limit',);
        expect(calls.some(function isImageDelete(call,) {
          return (call[0] === 'compute') && (call[1] === 'images') && (call[2] === 'delete') && call.includes('mvm-devtools-at-limit');
        },),).toBe(true,);
        /**
         Args of the bake unit start the create made.
         */
        const unitArgs = await bakeUnitCall({ sandbox, },);
        expect(unitArgs,).toContain(`--unit=${GCLOUD_BAKE_UNIT}`,);
        expect(unitArgs,).toContain('--user',);
        expect(unitArgs,).toContain('--collect',);
        expect(unitArgs,).toContain('--expand-environment=no',);
        expect(unitArgs,).toContain('bake-stored-image',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'boots the plain family and starts a bake when the only stored image is older than 24 hours',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRunForBake({ sandbox, },);
        /**
         Image older than the lifetime.
         */
        const older = devToolsImageOfAge({
          ageMs: STORED_IMAGE_LIFETIME_MS + 3_600_000,
          name: 'mvm-devtools-older',
          nowMs: Date.now(),
        },);
        /**
         State directory holding the older image.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [older,],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
            MVM_FAKE_VIRSH_DIR: sandbox.state,
            [CLAIM_DELAY_ENV]: '10',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('every stored dev-tools image is 24 hours old or older',);
        expect(result.stdout,).toContain('removed the expired dev-tools image mvm-devtools-older',);
        expect(await bakeUnitCall({ sandbox, },),).toContain('bake-stored-image',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'boots the plain family and starts a bake when no stored image exists',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRunForBake({ sandbox, },);
        /**
         State directory holding no image.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
            MVM_FAKE_VIRSH_DIR: sandbox.state,
            [CLAIM_DELAY_ENV]: '10',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('no dev-tools image is stored',);
        expect(result.stdout,).toContain('starts a dev-tools image bake beside itself',);
        expect(await bakeUnitCall({ sandbox, },),).toContain('bake-stored-image',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'starts the bake in the zone the machine was made in, not in the first zone of the list',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRunForBake({ sandbox, },);
        /**
         State directory of a world whose first zone offers no machine large enough for the create.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [],
            machineTypes: MACHINE_TYPES.filter(function fitsTheCreateOnlyInTheLastZone(machineType,) {
              return (machineType.name === 'e2-medium') || (machineType.zone === 'us-central1-a');
            },),
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'northamerica-northeast1-a,us-central1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
            MVM_FAKE_VIRSH_DIR: sandbox.state,
            [CLAIM_DELAY_ENV]: '10',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         World after the create.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances
          ?.at(0,)
          ?.zone,).toBe('us-central1-a',);
        expect(await bakeUnitCall({ sandbox, },),).toContain('--setenv=MVM_GCLOUD_BAKE_ZONE=us-central1-a',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'boots the newest of two fresh stored images',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         The fixed time both images are aged against.
         */
        const nowMs = Date.now();
        /**
         Older of the two fresh images.
         */
        const older = devToolsImageOfAge({
          ageMs: 7_200_000,
          name: 'mvm-devtools-older',
          nowMs,
        },);
        /**
         Newest of the two fresh images.
         */
        const newest = devToolsImageOfAge({
          ageMs: 60_000,
          name: 'mvm-devtools-newest',
          nowMs,
        },);
        /**
         State directory holding both images.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [older, newest,],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('booting the stored Google Cloud dev-tools image mvm-devtools-newest',);
        expect(result.stdout,).not.toContain('mvm-devtools-older,',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'falls back to the plain family with a line saying why when the image listing cannot be read',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRunForBake({ sandbox, },);
        /**
         State directory whose image listing fails.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            imagesFails: 'PERMISSION_DENIED for images.list',
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
            MVM_FAKE_VIRSH_DIR: sandbox.state,
            [CLAIM_DELAY_ENV]: '10',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('the Google Cloud image listing could not be read',);
        expect(result.stdout,).toContain('PERMISSION_DENIED',);
        expect(result.stdout,).toContain('boots the plain Ubuntu family',);
        expect((await readGcloudWorld({ state, },)).instances,).toHaveLength(1,);
        expect(await bakeUnitCall({ sandbox, },),).toContain('bake-stored-image',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'retries the plain family with a line saying why when the stored image is refused',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRunForBake({ sandbox, },);
        /**
         Fresh stored image the create will boot first.
         */
        const fresh = devToolsImageOfAge({
          ageMs: 3_600_000,
          name: 'mvm-devtools-refused',
          nowMs: Date.now(),
        },);
        /**
         State directory refusing that image once.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [fresh,],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            refuseImages: ['mvm-devtools-refused',],
            zones: ZONES,
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
            MVM_FAKE_VIRSH_DIR: sandbox.state,
            [CLAIM_DELAY_ENV]: '10',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('the stored dev-tools image mvm-devtools-refused was refused',);
        expect(result.stdout,).toContain('starting the plain Ubuntu family image instead',);
        /**
         Create calls the stand-in recorded.
         */
        const createCalls = (await gcloudCalls({ state, },)).filter(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(createCalls,).toHaveLength(2,);
        expect(createCalls[0],).toContain('--image=mvm-devtools-refused',);
        expect(createCalls[1],).toContain('--image-family=ubuntu-2404-lts-amd64',);
        expect((await readGcloudWorld({ state, },)).instances,).toHaveLength(1,);
        expect(await bakeUnitCall({ sandbox, },),).toContain('bake-stored-image',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'boots the plain family and starts no bake for --image ubuntu-plain',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRunForBake({ sandbox, },);
        /**
         Fresh stored image a default create would use.
         */
        const fresh = devToolsImageOfAge({
          ageMs: 3_600_000,
          name: 'mvm-devtools-fresh',
          nowMs: Date.now(),
        },);
        /**
         State directory holding the fresh image.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [fresh,],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--image', GCLOUD_PLAIN_IMAGE_NAME, '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        expect(calls.some(function isImageList(call,) {
          return (call[0] === 'compute') && (call[1] === 'images') && (call[2] === 'list');
        },),).toBe(false,);
        /**
         The instances create call.
         */
        const createCall = calls.find(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(createCall,).toContain('--image-family=ubuntu-2404-lts-amd64',);
        expect(createCall,).not.toContain('--image=mvm-devtools-fresh',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'keeps the plain family and starts no bake for an arm64 create',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRunForBake({ sandbox, },);
        /**
         Fresh x86 stored image.
         */
        const fresh = devToolsImageOfAge({
          ageMs: 3_600_000,
          name: 'mvm-devtools-fresh',
          nowMs: Date.now(),
        },);
        /**
         State directory offering an arm64 machine type.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [fresh,],
            machineTypes: [
              ...MACHINE_TYPES,
              {
                architecture: 'ARM64',
                guestCpus: 4,
                memoryMb: 8_192,
                name: 'c4a-highcpu-4',
                zone: 'northamerica-northeast1-a',
              },
            ],
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--image', 'ubuntu-2404-lts-arm64', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         The instances create call.
         */
        const createCall = (await gcloudCalls({ state, },)).find(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(createCall,).toContain('--image=ubuntu-2404-lts-arm64',);
        expect(createCall,).toContain('--machine-type=c4a-highcpu-4',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'falls back to the plain family when the stored image needs a larger disk than the create asks for',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRunForBake({ sandbox, },);
        /**
         Fresh stored image needing a disk larger than a create asks for.
         */
        const huge = {
          ...devToolsImageOfAge({
            ageMs: 3_600_000,
            name: 'mvm-devtools-huge',
            nowMs: Date.now(),
          },),
          diskSizeGb: 500,
        };
        /**
         State directory holding the huge image.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [huge,],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('needs a 500 GiB disk',);
        expect(result.stdout,).toContain('boots the plain Ubuntu family and starts no bake',);
        /**
         The instances create call.
         */
        const createCall = (await gcloudCalls({ state, },)).find(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(createCall,).toContain('--image-family=ubuntu-2404-lts-amd64',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'never names an unlabelled image as a stored dev-tools image',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRunForBake({ sandbox, },);
        /**
         State directory holding only an image without mvm's label.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [
              {
                diskSizeGb: 50,
                labels: {
                  [GCLOUD_STORED_IMAGE_MADE_AT_LABEL]: String(Date.now(),),
                  [GCLOUD_STORED_IMAGE_DIGEST_LABEL]: DIGEST,
                },
                name: 'someone-elses-image',
              },
            ],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What this create printed.
         */
        const result = await runGcloudCli({
          args: ['create', 'dev', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
            MVM_FAKE_VIRSH_DIR: sandbox.state,
            [CLAIM_DELAY_ENV]: '10',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('no dev-tools image is stored',);
        expect((await readGcloudWorld({ state, },)).images,).toHaveLength(1,);
        expect((await gcloudCalls({ state, },)).some(function isDelete(call,) {
          return (call[0] === 'compute') && (call[1] === 'images') && (call[2] === 'delete');
        },),).toBe(false,);
      },
      timeout: 30_000,
    },),
  ],
},);

await describe({
  name: 'Google Cloud stored dev-tools image listing and removal',
  concurrency: 1,
  children: [
    it({
      name: 'leftovers names each stored image with its age and the remove-image command, and removes none',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Image made two hours before this run.
         */
        const fresh = devToolsImageOfAge({
          ageMs: 7_200_000,
          name: 'mvm-devtools-fresh',
          nowMs: Date.now(),
        },);
        /**
         Image past its day, which only a create or an update removes.
         */
        const expired = devToolsImageOfAge({
          ageMs: STORED_IMAGE_LIFETIME_MS + 3_600_000,
          name: 'mvm-devtools-expired',
          nowMs: Date.now(),
        },);
        /**
         State directory holding both stored images.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [fresh, expired,],
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What this listing printed.
         */
        const result = await runGcloudCli({
          args: ['leftovers',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('mvm-devtools-fresh',);
        expect(result.stdout,).toContain('hours old',);
        expect(result.stdout,).toContain('mvm --backend gcloud remove-image mvm-devtools-fresh',);
        /**
         Printed lines that call an image expired.
         */
        const expiredLines = result.stdout
          .split('\n',)
          .filter(function saysExpired(line,) {
            return line.includes('expired: the next create or `mvm update` removes it',);
          },);
        expect(expiredLines,).toHaveLength(1,);
        expect(expiredLines.join('\n',),).toContain('mvm-devtools-expired',);
        expect(result.stdout,).not
          .toContain('removed the expired',);
        expect((await readGcloudWorld({ state, },)).images?.map(function nameOf(image,) {
          return image.name;
        },),).toEqual(['mvm-devtools-fresh', 'mvm-devtools-expired',],);
      },
    },),
    it({
      name: 'remove-image removes a labelled stored image and refuses an unlabelled one',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Labelled image to remove.
         */
        const labelled = devToolsImageOfAge({
          ageMs: 3_600_000,
          name: 'mvm-devtools-labelled',
          nowMs: Date.now(),
        },);
        /**
         State directory holding one labelled and one unlabelled image.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [
              labelled,
              {
                diskSizeGb: 50,
                labels: {},
                name: 'someone-elses-image',
              },
            ],
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         Removal of the labelled image.
         */
        const removed = await runGcloudCli({
          args: ['remove-image', 'mvm-devtools-labelled',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(removed.exitCode,).toBe(0,);
        expect(removed.stdout,).toContain('removed the Google Cloud dev-tools image mvm-devtools-labelled',);
        /**
         Removal of an image without mvm's label.
         */
        const refused = await runGcloudCli({
          args: ['remove-image', 'someone-elses-image',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(refused.exitCode,).not.toBe(0,);
        expect(refused.stderr,).toContain('never removed',);
        /**
         Images left in the world.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.images?.map(function nameOf(image,) {
          return image.name;
        },),).toEqual(['someone-elses-image',],);
      },
    },),
    it({
      name: 'update removes expired stored images and keeps fresh ones',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Time the update ages images at.
         */
        const nowMs = Date.now();
        /**
         Fresh image the update keeps.
         */
        const fresh = devToolsImageOfAge({
          ageMs: 3_600_000,
          name: 'mvm-devtools-fresh',
          nowMs,
        },);
        /**
         Expired image the update removes.
         */
        const expired = devToolsImageOfAge({
          ageMs: STORED_IMAGE_LIFETIME_MS + 3_600_000,
          name: 'mvm-devtools-expired',
          nowMs,
        },);
        /**
         State directory holding both images.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [fresh, expired,],
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What this update printed.
         */
        const result = await runGcloudCli({
          args: ['update',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('removed the expired dev-tools image mvm-devtools-expired',);
        expect((await readGcloudWorld({ state, },)).images?.map(function nameOf(image,) {
          return image.name;
        },),).toEqual(['mvm-devtools-fresh',],);
      },
    },),
    it({
      name: 'update ends with an error that names an expired image it could not remove, after its other work',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Expired image the update is not allowed to delete.
         */
        const expired = devToolsImageOfAge({
          ageMs: STORED_IMAGE_LIFETIME_MS + 3_600_000,
          name: 'mvm-devtools-expired',
          nowMs: Date.now(),
        },);
        /**
         State directory of a world that refuses every image delete.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            imageDeleteFails: 'PERMISSION_DENIED for images.delete',
            images: [expired,],
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What this update printed.
         */
        const result = await runGcloudCli({
          args: ['update',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).not
          .toBe(0,);
        expect(result.stderr,).toContain('expired dev-tools images could not be removed: mvm-devtools-expired',);
        expect(result.stdout,).toContain('every create line names',);
      },
    },),
    it({
      name: 'update ends with an error when the stored images could not be listed, after its other work',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory of a world whose image listing fails.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            imagesFails: 'PERMISSION_DENIED for images.list',
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What this update printed.
         */
        const result = await runGcloudCli({
          args: ['update',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(result.exitCode,).not
          .toBe(0,);
        expect(result.stderr,).toContain('an expired one may still stand',);
        expect(result.stdout,).toContain('every create line names',);
      },
    },),
    it({
      name: 'keeps the plain family and starts no bake for an arm64 machine even when the listing is unreadable',
      fn: async () => {
        /**
         Choice for an arm64 create with an unreadable listing.
         */
        const choice = gcloudBootImageOf({
          architecture: 'ARM64',
          listing: {
            ok: false,
            reason: 'listing unreadable',
          },
          nowMs: Date.now(),
          project: {
            id: 'blue-example-project',
            projectArgs: [],
            shortForm: 'bl...',
          },
        },);
        expect(choice.bootImage,).toBeUndefined();
        expect(choice.startBake,).toBe(false,);
        expect(choice.notes,).toEqual([],);
      },
    },),
  ],
},);

await describe({
  name: 'Google Cloud dev-tools image bake through the stand-in',
  concurrency: 1,
  children: [
    it({
      name: 'bakes an image from the plain family with mvm\'s label, time and digest and destroys the machine',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory the bake runs against.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What the bake command printed.
         */
        const result = await runGcloudCli({
          args: ['bake-stored-image',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
            MVM_GCLOUD_BAKE_ROOT: REPOSITORY_ROOT,
            MVM_GCLOUD_BAKE_ZONE: 'northamerica-northeast1-a',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         World after the bake.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.disks ?? [],).toEqual([],);
        expect(world.images,).toHaveLength(1,);
        /**
         The image the bake made.
         */
        const image = world.images?.at(0,);
        expect(image?.name,).toContain('mvm-devtools-',);
        expect(image?.labels?.mvm,).toBe('true',);
        /**
         Digest label value the bake wrote.
         */
        const digestLabel = image?.labels?.[GCLOUD_STORED_IMAGE_DIGEST_LABEL] ?? '';
        expect(digestLabel.length,).toBeGreaterThan(0,);
        expect(digestLabel.split('',)
          .every(function isHex(c,) {
            return ((c >= '0') && (c <= '9')) || ((c >= 'a') && (c <= 'f'));
          },),).toBe(true,);
        expect(Number(image?.labels?.[GCLOUD_STORED_IMAGE_MADE_AT_LABEL],),).toBeGreaterThan(0,);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        expect(calls.some(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },),).toBe(true,);
        /**
         The instances create call.
         */
        const createCall = calls.find(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },);
        expect(createCall,).toContain('--machine-type=e2-medium',);
        expect(createCall,).toContain('--provisioning-model=SPOT',);
        expect(createCall,).toContain('--instance-termination-action=DELETE',);
        expect(createCall,).toContain('--image-family=ubuntu-2404-lts-amd64',);
        expect(calls.some(function isStop(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'stop');
        },),).toBe(true,);
        expect(calls.some(function isImageCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'images') && (call[2] === 'create');
        },),).toBe(true,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'makes no bake machine in a named zone whose region has no way to the internet and can get none',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory of a world whose one allowed router stands in another region.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            routerQuotaLimit: 1,
            routers: [{
              name: 'mvm-iap-router-us-central1',
              nats: [{
                name: 'mvm-iap-nat-us-central1',
                natIpAllocateOption: 'AUTO_ONLY',
                sourceSubnetworkIpRangesToNat: 'ALL_SUBNETWORKS_ALL_IP_RANGES',
                type: 'PUBLIC',
              },],
              network: 'default',
              region: 'us-central1',
            },],
            zones: ZONES,
          },
        },);
        /**
         What the bake command printed.
         */
        const result = await runGcloudCli({
          args: ['bake-stored-image',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
            MVM_GCLOUD_BAKE_ROOT: REPOSITORY_ROOT,
            MVM_GCLOUD_BAKE_ZONE: 'northamerica-northeast1-a',
          },
          sandbox,
        },);
        expect(result.exitCode,).not
          .toBe(0,);
        expect(result.stderr,).toContain('no Google Cloud zone could hold the dev-tools image bake',);
        expect((await gcloudCalls({ state, },)).some(function isCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },),).toBe(false,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'removes the machine and disk when clearing the machine fails, and leaves no image',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose guest clearing script exits nonzero.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            sshCommandFails: 'mvm machine reset',
            zones: ZONES,
          },
        },);
        /**
         What the bake command printed.
         */
        const result = await runGcloudCli({
          args: ['bake-stored-image',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
            MVM_GCLOUD_BAKE_ROOT: REPOSITORY_ROOT,
            MVM_GCLOUD_BAKE_ZONE: 'northamerica-northeast1-a',
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        /**
         World after the failed bake.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.disks ?? [],).toEqual([],);
        expect(world.images ?? [],).toEqual([],);
      },
      timeout: 30_000,
    },),
    it({
      name: 'removes the machine and disk when stopping the bake machine fails',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose stop is refused.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            stopFails: 'permission denied',
            zones: ZONES,
          },
        },);
        /**
         What the bake command printed.
         */
        const result = await runGcloudCli({
          args: ['bake-stored-image',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
            MVM_GCLOUD_BAKE_ROOT: REPOSITORY_ROOT,
            MVM_GCLOUD_BAKE_ZONE: 'northamerica-northeast1-a',
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        /**
         World after the failed bake.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.disks ?? [],).toEqual([],);
        expect(world.images ?? [],).toEqual([],);
      },
      timeout: 30_000,
    },),
    it({
      name: 'removes a half-made image, the machine and the disk when making the image fails',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose image create is refused and leaves no image.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            imageCreateFails: 'QUOTA_EXCEEDED for images',
            images: [],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What the bake command printed.
         */
        const result = await runGcloudCli({
          args: ['bake-stored-image',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
            MVM_GCLOUD_BAKE_ROOT: REPOSITORY_ROOT,
            MVM_GCLOUD_BAKE_ZONE: 'northamerica-northeast1-a',
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        /**
         World after the failed bake.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.disks ?? [],).toEqual([],);
        expect(world.images ?? [],).toEqual([],);
      },
      timeout: 30_000,
    },),
    it({
      name: 'removes the machine and disk when destroying it after the image fails',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose first instance delete is refused, then accepted.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            deleteFails: 'permission denied',
            deleteFailsTimes: 1,
            images: [],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         What the bake command printed.
         */
        const result = await runGcloudCli({
          args: ['bake-stored-image',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
            MVM_GCLOUD_BAKE_ROOT: REPOSITORY_ROOT,
            MVM_GCLOUD_BAKE_ZONE: 'northamerica-northeast1-a',
          },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        /**
         World after the failed bake.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.disks ?? [],).toEqual([],);
        expect(world.images ?? [],).toEqual([],);
      },
      timeout: 30_000,
    },),
    it({
      name: 'removes what an interrupted bake made and releases the lock',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose guest holds the bake long enough to interrupt.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            sshCommandDelayContains: 'mvm machine reset',
            sshCommandDelayMs: 2_000,
            zones: ZONES,
          },
        },);
        /**
         Directory keeping the backend's keypair and bake lock.
         */
        const hostEnv = await hostKeyEnv({ sandbox, },);
        /**
         The running bake command.
         */
        const child = runCliInBackground({
          args: ['bake-stored-image',],
          env: {
            ...gcloudEnv({ state, }),
            ...hostEnv,
            MVM_GCLOUD_BAKE_ROOT: REPOSITORY_ROOT,
            MVM_GCLOUD_BAKE_ZONE: 'northamerica-northeast1-a',
          },
          sandbox,
        },);
        // Wait until the stand-in holds the clearing script, so the signal interrupts a running step.
        /**
         When this wait gives up unless the clearing step started first.
         */
        const deadline = Date.now() + 20_000;
        /**
         Whether the clearing script's ssh call was recorded.
         */
        let sawClearing = false;
        while (Date.now() < deadline) {
          /**
           Calls recorded so far.
           */
          // oxlint-disable-next-line no-await-in-loop -- short poll until the guest command begins
          const calls = await gcloudCalls({ state, },);
          if (calls.some(function isClearingSsh(call,) {
            return (call[0] === 'compute') && (call[1] === 'ssh')
              && call.some(function isClearingCommand(argument,) {
                return argument.startsWith('--command=',)
                  && argument.includes('mvm machine reset',);
              },);
          },)) {
            sawClearing = true;
            break;
          }
          // oxlint-disable-next-line no-await-in-loop -- short poll interval between listing reads
          await wait(POLL_MS,);
        }
        expect(sawClearing,).toBe(true,);
        child.kill('SIGINT',);
        await child.exited;
        /**
         World after the interrupted bake.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.disks ?? [],).toEqual([],);
        expect(world.images ?? [],).toEqual([],);
      },
      timeout: 40_000,
    },),
  ],
},);

await describe({
  name: 'Google Cloud dev-tools image bake steps and one-bake lock',
  concurrency: 1,
  children: [
    it({
      name: 'answers already-running when two bakes start at once and lets the first finish alone',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose guest recipe holds long enough for the second bake to arrive.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            sshCommandDelayContains: 'direct-recipe-marker',
            sshCommandDelayMs: 500,
            zones: ZONES,
          },
        },);
        using _env = await withBakeEnvironment({ sandbox, state, },);
        /**
         Recipe the first bake runs.
         */
        const recipe = {
          digest: DIGEST,
          script: 'echo direct-recipe-marker',
        };
        /**
         First bake while it runs.
         */
        const first = bakeGcloudDevToolsImage({
          nowMs: Date.now(),
          publicKey: STAND_IN_PUBLIC_KEY,
          recipe,
          rl: QUIET_LOG,
          zone: 'northamerica-northeast1-a',
        },);
        // Wait until the first bake's machine stands, so its lock is certainly held.
        /**
         When this wait gives up unless the machine appeared first.
         */
        const deadline = Date.now() + 20_000;
        while (Date.now() < deadline) {
          /**
           World read now.
           */
          // oxlint-disable-next-line no-await-in-loop -- short poll until the first bake creates its machine
          const worldNow = await readGcloudWorld({ state, },);
          if ((worldNow.instances ?? []).length > 0)
            break;
          // oxlint-disable-next-line no-await-in-loop -- short poll interval between world reads
          await wait(POLL_MS,);
        }
        /**
         Second bake started while the first holds the lock.
         */
        const second = await bakeGcloudDevToolsImage({
          nowMs: Date.now(),
          publicKey: STAND_IN_PUBLIC_KEY,
          recipe,
          rl: QUIET_LOG,
          zone: 'northamerica-northeast1-a',
        },);
        expect(second.state,).toBe('already-running',);
        /**
         Outcome of the first bake.
         */
        const outcome = await first;
        expect(outcome.state,).toBe('baked',);
        /**
         World after the first bake.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.images,).toHaveLength(1,);
        /**
         Path of the bake lock that must be released.
         */
        const lockPath = join(
          sandbox.state,
          'gcloud-host',
          'stored-image-bake-gcloud.lock',
        );
        expect(await fileExists(lockPath,),).toBe(false,);
      },
      timeout: 40_000,
    },),
    ...([
      {
        expected: 'starting the bake machine failed',
        name: 'create fails and leaves a machine behind',
        world: {
          createFails: 'quota exceeded',
          createLeavesInstanceOnFailure: true,
        },
      },
      {
        expected: 'refused the SSH readiness probe',
        name: 'SSH readiness fails',
        world: {
          sshFails: 'permission denied',
        },
      },
      {
        expected: 'the dev-tools recipe failed',
        name: 'the recipe exits nonzero',
        world: {
          sshCommandFails: 'direct-recipe-marker',
        },
      },
      {
        expected: 'clearing machine-specific state',
        name: 'clearing the machine fails',
        world: {
          sshCommandFails: 'mvm machine reset',
        },
      },
      {
        expected: 'stopping the bake machine failed',
        name: 'stopping the machine fails',
        world: {
          stopFails: 'permission denied',
        },
      },
      {
        expected: 'making the dev-tools image failed',
        name: 'making the image fails',
        world: {
          imageCreateFails: 'quota exceeded',
        },
      },
      {
        expected: 'deleting the bake machine',
        name: 'destroying the machine fails once',
        world: {
          deleteFails: 'permission denied',
          deleteFailsTimes: 1,
        },
      },
    ] as const).map(function oneFailureCase(testCase,) {
      return it({
        name: `removes everything the bake made when ${testCase.name}`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          /**
           State directory with this failure planted.
           */
          const state = await prepareGcloudWorld({
            sandbox,
            world: {
              images: [],
              machineTypes: MACHINE_TYPES,
              project: 'blue-example-project',
              zones: ZONES,
              ...testCase.world,
            },
          },);
          using _env = await withBakeEnvironment({ sandbox, state, },);
          /**
           What the bake threw.
           */
          let caught: unknown;
          try {
            await bakeGcloudDevToolsImage({
              nowMs: Date.now(),
              publicKey: STAND_IN_PUBLIC_KEY,
              recipe: {
                digest: DIGEST,
                script: 'echo direct-recipe-marker',
              },
              rl: QUIET_LOG,
              zone: 'northamerica-northeast1-a',
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(String(caught,),).toContain(testCase.expected,);
          /**
           World after the failed bake.
           */
          const world = await readGcloudWorld({ state, },);
          expect(world.instances ?? [],).toEqual([],);
          expect(world.disks ?? [],).toEqual([],);
          expect(world.images ?? [],).toEqual([],);
          /**
           Path of the bake lock that must be released.
           */
          const lockPath = join(
            sandbox.state,
            'gcloud-host',
            'stored-image-bake-gcloud.lock',
          );
          expect(await fileExists(lockPath,),).toBe(false,);
        },
        timeout: 30_000,
      },);
    },),
  ],
},);
