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
import { once, } from 'node:events';
import {
  access,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  BAKE_HELPER_MAX_RUN_SECONDS,
  bakeGcloudDevToolsImage,
  clearBakeMachine,
  DELETE_TIMEOUT_MS,
  devToolsRecipeOf,
  GCLOUD_CREATE_TIMEOUT_MS,
  GCLOUD_EXEC_TIMEOUT_MS,
  GCLOUD_MILLISECONDS_PER_SECOND,
  GCLOUD_SSH_READY_TIMEOUT_MS,
  LIST_TIMEOUT_MS,
  MACHINE_CLEARING_SCRIPT,
  READY_PROBE_TIMEOUT_MS,
  gcloudBootImageOf,
  type GcloudTarget,
  GCLOUD_BAKE_UNIT,
  GCLOUD_DEFAULT_IMAGE_FAMILY,
  GCLOUD_PLAIN_IMAGE_NAME,
  GCLOUD_STORED_IMAGE_DIGEST_LABEL,
  GCLOUD_STORED_IMAGE_MADE_AT_LABEL,
  storedImageLabels,
  STORED_IMAGE_LIFETIME_MS,
  waitForBakeMachineHalt,
  withVirtualizationTools,
} from '../../../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  createSandbox,
  installFakeSystemdRun,
  MVM_UNDER_TEST,
  runCli,
  systemdRunCalls,
  writeExecutable,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import {
  CLAIM_DELAY_ENV,
  type SystemdRunOutcome,
} from '../../fixture.fake-systemd-run.ts';
import {
  WAIT_LAST_RESORT_MS,
  waitForSystemdRunCalls,
} from '../../fixture.wait-for-systemd-run-calls.ts';
import {
  gcloudCalls,
  gcloudEnv,
  prepareGcloudWorld,
  readGcloudWorld,
  updateGcloudWorld,
  type WorldImage,
} from './fixture.gcloud-world.ts';
import { it, } from '../../fixture.test-limits.ts';
import { releaseStandIns, } from '../../fixture.stand-in-hold.ts';
import { endAtTheLastResort, } from '../../fixture.wait-with-an-end.ts';

//region Fixtures

/**
 Lock file the dev-tools recipe reads.
 */
const LOCK_FILE = 'chromapm.lock.json';

/**
 Rust release the lock on the fixture's main branch names, invented.
 */
const RUST_ON_MAIN = 'nightly-2000-01-02';

/**
 Rust release the lock in the fixture's working folder names, invented.
 */
const RUST_IN_WORKING_FOLDER = 'nightly-2000-01-01';

/**
 Writes the repository's lock into a folder with another Rust release.

 @param folder - folder to write the lock into

 @param rust - Rust release the written lock names

 @example
 ```ts
 await writeLockNamingRust({ folder, rust: RUST_ON_MAIN });
 ```
 */
async function writeLockNamingRust({
  folder,
  rust,
}: {
  readonly folder: string;
  readonly rust: string;
},): Promise<void> {
  /**
   The repository's lock, whose Rust release is replaced.
   */
  const lock = JSON.parse(await readFile(join(REPOSITORY_ROOT, LOCK_FILE,), 'utf8',),) as {
    tools: { rust: { version: string; }; };
  };
  lock.tools
    .rust
    .version = rust;
  await mkdir(folder, { recursive: true, },);
  await writeFile(join(folder, LOCK_FILE,), JSON.stringify(lock,),);
}

/**
 Runs one Git command in a fixture repository.

 @param args - Git words

 @param cwd - fixture repository

 @throws Error when Git ends nonzero

 @example
 ```ts
 await gitInFixture({ args: ['init', '--quiet'], cwd });
 ```
 */
async function gitInFixture({
  args,
  cwd,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<void> {
  /**
   Git process, its words printed to nowhere.
   */
  const child = startProcess(
    standingGitProgram,
    ['-C', cwd, ...args,],
    {
      cwd,
      env: fixtureGitEnvironment(),
      stdio: 'ignore',
    },
  );
  /**
   Exit status of that process.
   */
  const closed: readonly unknown[] = await once(child, 'close',);
  if (closed[0] !== 0)
    throw new Error(`git ${args.join(' ',)} ended ${String(closed[0],)} in ${cwd}`,);
}

/**
 Makes a repository whose main branch's lock names one Rust release and whose
 working folder, on another branch, names an earlier one.

 @param folder - folder the repository is made in

 @example
 ```ts
 await repositoryBehindItsMain(folder);
 ```
 */
async function repositoryBehindItsMain(folder: string,): Promise<void> {
  await writeLockNamingRust({ folder, rust: RUST_ON_MAIN, },);
  for (const args of [
    ['init', '--quiet', '--initial-branch=main',],
    ['config', 'user.email', 'control@example.invalid',],
    ['config', 'user.name', 'a control',],
    ['add', '--', LOCK_FILE,],
    ['commit', '--quiet', '--message', 'the lock on main', '--', LOCK_FILE,],
    ['switch', '--quiet', '--create', 'behind',],
  ]) {
    // oxlint-disable-next-line no-await-in-loop -- each Git command needs the one before it
    await gitInFixture({ args, cwd: folder, },);
  }
  await writeLockNamingRust({ folder, rust: RUST_IN_WORKING_FOLDER, },);
}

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
  base = GCLOUD_DEFAULT_IMAGE_FAMILY,
  digest = CURRENT_DIGEST,
  name,
  nowMs,
}: {
  readonly ageMs: number;
  readonly base?: string;
  readonly digest?: string;
  readonly name: string;
  readonly nowMs: number;
},): WorldImage {
  return {
    diskSizeGb: 50,
    labels: Object.fromEntries(storedImageLabels({
      base,
      digest,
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
  await writeFile(
    join(sandbox.home, 'chromapm.lock.json',),
    await readFile(join(REPOSITORY_ROOT, 'chromapm.lock.json',), 'utf8',),
  );
  return await runCli({
    args,
    backendWords: ['--backend', 'gcloud',],
    env: {
      MVM_DEV_TOOLS_LOCK_ROOT: REPOSITORY_ROOT,
      PATH: `${sandbox.bin}:/usr/bin:/bin`,
      ...env,
    },
    sandbox,
  },);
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
  readonly exited: Promise<number>;
  readonly hasExited: () => boolean;
  readonly kill: (signal: NodeJS.Signals,) => boolean;
  readonly said: () => string;
} {
  /**
   Child process running the built mvm command.
   */
  const child = startProcess(
    MVM_UNDER_TEST.program,
    [
      ...MVM_UNDER_TEST.words,
      '--backend',
      'gcloud',
      ...args,
    ],
    {
      env: checkedSandboxEnvironment({
        env: {
          MVM_QEMU_IMG_COMMAND: '',
          MVM_VIRSH_COMMAND: '',
          PATH: sandbox.bin,
          ...env,
        },
        home: sandbox.home,
      },),
    },
  );
  // Ends the child should it never close.
  endAtTheLastResort({ child, },);
  /**
   Output the child wrote so far.
   */
  const output: Buffer[] = [];
  child.stdout?.on('data', (chunk: Buffer,) => {
    output.push(chunk,);
  },);
  child.stderr?.on('data', (chunk: Buffer,) => {
    output.push(chunk,);
  },);
  /**
   When the child closed.
   */
  const closed = once(child, 'close',);
  const exited = (async function waitForClose(): Promise<number> {
    const result: readonly unknown[] = await closed;
    return ((typeof result[0]) === 'number') ? result[0] : 1;
  })();
  return {
    exited,
    hasExited(): boolean {
      return (child.exitCode !== null) || (child.signalCode !== null);
    },
    kill(signal: NodeJS.Signals,): boolean {
      return child.kill(signal,);
    },
    said(): string {
      return Buffer.concat(output,).toString('utf8',);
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
 Whether one recorded call made an image.

 @param call - words of the call

 @returns whether it is `compute images create`
 */
function isImageCreateCall(call: readonly string[],): boolean {
  return (call[0] === 'compute') && (call[1] === 'images') && (call[2] === 'create');
}

/**
 Whether one recorded call read a serial console.

 @param call - words of the call

 @returns whether it is `compute instances get-serial-port-output`
 */
function isConsoleReadCall(call: readonly string[],): boolean {
  return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'get-serial-port-output');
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
        expect(createCall,).not.toContain('--image-family=ubuntu-2604-lts-amd64',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'boots the plain family and starts a bake when the only stored image was baked from the old Ubuntu family',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRunForBake({ sandbox, },);
        /**
         Image baked from the Ubuntu 24.04 family, an hour ago.
         */
        const oldFamily = devToolsImageOfAge({
          ageMs: 3_600_000,
          base: 'ubuntu-2404-lts-amd64',
          name: 'mvm-devtools-old-family',
          nowMs: Date.now(),
        },);
        /**
         State directory holding the old-family stored image.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [oldFamily,],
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
        expect(result.stdout,).not.toContain('booting the stored Google Cloud dev-tools image mvm-devtools-old-family',);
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
        expect(createCall,).toContain('--image-family=ubuntu-2604-lts-amd64',);
        expect(createCall,).not.toContain('--image=mvm-devtools-old-family',);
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
        expect(createCall,).toContain('--image-family=ubuntu-2604-lts-amd64',);
        expect(createCall,).not.toContain('--image=mvm-devtools-at-limit',);
        expect(calls.some(function isImageDelete(call,) {
          return (call[0] === 'compute') && (call[1] === 'images') && (call[2] === 'delete') && call.includes('mvm-devtools-at-limit');
        },),).toBe(true,);
        /**
         Args of the bake unit start the create made.
         */
        const unitArgs = await waitForSystemdRunCalls({
          sandbox,
          unitName: GCLOUD_BAKE_UNIT,
        },);
        expect(unitArgs,).toContain(`--unit=${GCLOUD_BAKE_UNIT}`,);
        expect(unitArgs,).toContain('--user',);
        expect(unitArgs,).toContain('--collect',);
        expect(unitArgs,).toContain('--expand-environment=no',);
        expect(unitArgs,).toContain('bake-stored-image',);
      },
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
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: GCLOUD_BAKE_UNIT,
        },),).toContain('bake-stored-image',);
      },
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
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: GCLOUD_BAKE_UNIT,
        },),).toContain('bake-stored-image',);
      },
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
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: GCLOUD_BAKE_UNIT,
        },),).toContain('--setenv=MVM_GCLOUD_BAKE_ZONE=us-central1-a',);
      },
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
      name: 'takes the image of this recipe before a newer one of another recipe and starts no bake',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRunForBake({ sandbox, },);
        /**
         Fixed time both images are aged against.
         */
        const nowMs = Date.now();
        /**
         Newer image made from another recipe.
         */
        const other = devToolsImageOfAge({
          ageMs: 3_600_000,
          digest: DIGEST,
          name: 'mvm-devtools-newer-other',
          nowMs,
        },);
        /**
         Older image of this checkout's recipe.
         */
        const current = devToolsImageOfAge({
          ageMs: 7_200_000,
          name: 'mvm-devtools-current',
          nowMs,
        },);
        /**
         State directory holding both images.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [other, current,],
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
        expect(result.stdout,).toContain('booting the stored Google Cloud dev-tools image mvm-devtools-current',);
        expect(result.stdout,).not.toContain('booting the stored Google Cloud dev-tools image mvm-devtools-newer-other',);
        const createCall = (await gcloudCalls({ state, },))
          .find(function isCreate(call,) {
            return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
          },);
        expect(createCall,).toContain('--image=mvm-devtools-current',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'boots an image of another recipe, says why, starts a bake, and removes no fresh image of another recipe',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRunForBake({ sandbox, },);
        /**
         Fresh image made from another recipe.
         */
        const other = devToolsImageOfAge({
          ageMs: 3_600_000,
          digest: DIGEST,
          name: 'mvm-devtools-other-recipe',
          nowMs: Date.now(),
        },);
        /**
         State directory holding only that image.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [other,],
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
        expect(result.stdout,).toContain('booting the stored Google Cloud dev-tools image mvm-devtools-other-recipe',);
        expect(result.stdout,).toContain('made from another recipe',);
        expect(result.stdout,).toContain('starts a dev-tools image bake beside itself',);
        const createCall = (await gcloudCalls({ state, },))
          .find(function isCreate(call,) {
            return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
          },);
        expect(createCall,).toContain('--image=mvm-devtools-other-recipe',);
        const unitArgs = await waitForSystemdRunCalls({
          sandbox,
          unitName: GCLOUD_BAKE_UNIT,
        },);
        expect(unitArgs,).toContain('bake-stored-image',);
        expect((await readGcloudWorld({ state, },)).images
          ?.map(function nameOf(image,) {
            return image.name;
          },),).toEqual(['mvm-devtools-other-recipe',],);
      },
    },),
    it({
      name: 'boots the machine and says no bake started when there is no systemd user manager',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Text a systemd-run without a user manager prints.
         */
        const noManager = 'Failed to connect to user scope bus via local transport: $DBUS_SESSION_BUS_ADDRESS and $XDG_RUNTIME_DIR not defined';
        await writeExecutable({
          body: [
            `process.stderr.write(${JSON.stringify(`${noManager}\n`,)});`,
            'process.exitCode = 1;',
          ].join('\n',),
          name: 'systemd-run',
          sandbox,
        },);
        /**
         State directory holding no stored image.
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
        expect(result.stdout,).toContain('the Google Cloud dev-tools image bake could not start: the user service manager did not start its unit',);
        expect((await readGcloudWorld({ state, },)).instances,).toHaveLength(1,);
      },
    },),
    it({
      name: 'two checkouts with different recipes that take turns start one bake each and no more',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await installFakeSystemdRunForBake({
          outcomes: ['accepted', 'accepted',],
          sandbox,
        },);
        /**
         Folder holding the first checkout's recipe lock.
         */
        const folderA = join(sandbox.state, 'checkout-a',);
        /**
         Folder holding the second checkout's recipe lock.
         */
        const folderB = join(sandbox.state, 'checkout-b',);
        await writeLockNamingRust({ folder: folderA, rust: RUST_IN_WORKING_FOLDER, },);
        await writeLockNamingRust({ folder: folderB, rust: RUST_ON_MAIN, },);
        /**
         Recipe digest of the first checkout.
         */
        const digestA = withVirtualizationTools({
          recipe: await devToolsRecipeOf({ root: folderA, }),
          system: 'ubuntu',
        },).digest;
        /**
         Recipe digest of the second checkout.
         */
        const digestB = withVirtualizationTools({
          recipe: await devToolsRecipeOf({ root: folderB, }),
          system: 'ubuntu',
        },).digest;
        /**
         State directory shared by both checkouts.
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
         Runs one create from a checkout's lock folder.

         @param name - machine name of this turn

         @param folder - checkout lock folder

         @returns what the create printed
         */
        async function turn({ folder, name, }: {
          readonly folder: string;
          readonly name: string;
        },) {
          return await runGcloudCli({
            args: ['create', name, '--location', 'northamerica-northeast1-a',],
            env: {
              ...gcloudEnv({ state, }),
              ...await hostKeyEnv({ sandbox, }),
              MVM_DEV_TOOLS_LOCK_ROOT: folder,
              MVM_FAKE_VIRSH_DIR: sandbox.state,
              [CLAIM_DELAY_ENV]: '10',
            },
            sandbox,
          },);
        }
        /**
         Plants one finished bake's image in the shared world.

         @param digest - recipe digest of the image

         @param name - image name

         @param ageMs - milliseconds since the image was made
         */
        async function plantImage({ ageMs, digest, name, }: {
          readonly ageMs: number;
          readonly digest: string;
          readonly name: string;
        },): Promise<void> {
          const image = devToolsImageOfAge({
            ageMs,
            digest,
            name,
            nowMs: Date.now(),
          },);
          await updateGcloudWorld({
            state,
            change: function addImage(current,) {
              return {
                ...current,
                images: [...(current.images ?? []), image,],
              };
            },
          },);
        }
        /**
         Last instances create call recorded so far.
         */
        async function lastCreateCall() {
          const calls = (await gcloudCalls({ state, },))
            .filter(function isCreate(call,) {
              return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
            },);
          return calls.at(-1,) ?? [];
        }

        // Turn one: no image stands, so the first checkout starts one bake.
        const first = await turn({ folder: folderA, name: 'dev-a1', },);
        expect(first.exitCode,).toBe(0,);
        expect(first.stdout,).toContain('starts a dev-tools image bake beside itself',);
        await plantImage({
          ageMs: 3_600_000,
          digest: digestA,
          name: 'mvm-devtools-from-a',
        },);

        // Turn two: the second checkout boots the first's image and starts its own bake.
        const second = await turn({ folder: folderB, name: 'dev-b1', },);
        expect(second.exitCode,).toBe(0,);
        expect(second.stdout,).toContain('booting the stored Google Cloud dev-tools image mvm-devtools-from-a',);
        expect(second.stdout,).toContain('made from another recipe',);
        expect(await lastCreateCall(),).toContain('--image=mvm-devtools-from-a',);
        await plantImage({
          ageMs: 1_800_000,
          digest: digestB,
          name: 'mvm-devtools-from-b',
        },);

        // Turn three: the first checkout takes its own older image and starts no bake.
        const third = await turn({ folder: folderA, name: 'dev-a2', },);
        expect(third.exitCode,).toBe(0,);
        expect(third.stdout,).toContain('booting the stored Google Cloud dev-tools image mvm-devtools-from-a',);
        expect(third.stdout,).not.toContain('made from another recipe',);
        expect(await lastCreateCall(),).toContain('--image=mvm-devtools-from-a',);

        // Turn four: the second checkout takes its own image and starts no bake.
        const fourth = await turn({ folder: folderB, name: 'dev-b2', },);
        expect(fourth.exitCode,).toBe(0,);
        expect(fourth.stdout,).toContain('booting the stored Google Cloud dev-tools image mvm-devtools-from-b',);
        expect(fourth.stdout,).not.toContain('made from another recipe',);
        expect(await lastCreateCall(),).toContain('--image=mvm-devtools-from-b',);

        expect(await systemdRunCalls(sandbox,),).toHaveLength(2,);
        expect((await readGcloudWorld({ state, },)).images
          ?.map(function nameOf(image,) {
            return image.name;
          },),).toEqual(['mvm-devtools-from-a', 'mvm-devtools-from-b',],);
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
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: GCLOUD_BAKE_UNIT,
        },),).toContain('bake-stored-image',);
      },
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
        expect(createCalls[1],).toContain('--image-family=ubuntu-2604-lts-amd64',);
        expect((await readGcloudWorld({ state, },)).instances,).toHaveLength(1,);
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: GCLOUD_BAKE_UNIT,
        },),).toContain('bake-stored-image',);
      },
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
        expect(createCall,).toContain('--image-family=ubuntu-2604-lts-amd64',);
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
        expect(createCall,).toContain('--image-family=ubuntu-2604-lts-amd64',);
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
        expect(await waitForSystemdRunCalls({
          sandbox,
          unitName: GCLOUD_BAKE_UNIT,
        },),).toContain('bake-stored-image',);
      },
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
      name: 'bakes an image from the plain family with mvm\'s label, time and digest, destroys the machine, and the next create recognizes that digest with no bake',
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
        if (result.exitCode !== 0) {
          throw new Error(`the bake command ended ${String(result.exitCode,)}: ${result.stdout}${result.stderr}`,);
        }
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
        expect(image?.labels?.['mvm-image-base'],).toBe(GCLOUD_DEFAULT_IMAGE_FAMILY,);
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
        expect(createCall,).toContain('--image-family=ubuntu-2604-lts-amd64',);
        // Google Cloud deletes a machine the bake left, and its disk, at this end.
        expect(createCall,).toContain(`--max-run-duration=${String(BAKE_HELPER_MAX_RUN_SECONDS,)}s`,);
        // A stop would clear that end, so the guest is halted and the machine left running.
        expect(calls.some(function isStop(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'stop');
        },),).toBe(false,);
        expect(calls.find(isImageCreateCall,),).toContain('--force',);
        await installFakeSystemdRunForBake({ sandbox, },);
        /**
         What the create after the bake printed.
         */
        const after = await runGcloudCli({
          args: ['create', 'dev-after', '--location', 'northamerica-northeast1-a',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
          },
          sandbox,
        },);
        expect(after.exitCode,).toBe(0,);
        expect(after.stdout,).toContain(`booting the stored Google Cloud dev-tools image ${image?.name ?? ''}`,);
        expect(after.stdout,).not.toContain('starts a dev-tools image bake beside itself',);
        expect(await systemdRunCalls(sandbox,),).toEqual([],);
      },
    },),
    it({
      name: 'ends at once with one line and bakes nothing when the newest stored image is already from this bake\'s recipe',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Folder holding a repository whose main lock names the Rust release the bake reads.
         */
        const root = join(sandbox.state, 'repository',);
        await repositoryBehindItsMain(root,);
        /**
         Folder holding only the lock on main names.
         */
        const expected = join(sandbox.state, 'expected-lock',);
        await writeLockNamingRust({ folder: expected, rust: RUST_ON_MAIN, },);
        /**
         Digest of the recipe this bake makes from that lock.
         */
        const { digest, } = withVirtualizationTools({
          recipe: await devToolsRecipeOf({ root: expected, },),
          system: 'ubuntu',
        },);
        /**
         Time both the image and the bake are aged against.
         */
        const nowMs = Date.now();
        /**
         State directory holding one fresh image of this bake's recipe.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [devToolsImageOfAge({
              ageMs: 3_600_000,
              digest,
              name: 'mvm-devtools-already-current',
              nowMs,
            },),],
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
            MVM_GCLOUD_BAKE_ROOT: root,
            MVM_GCLOUD_BAKE_ZONE: 'northamerica-northeast1-a',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         Lines of the bake's output saying no bake was needed.
         */
        const neededLines = `${result.stdout}${result.stderr}`.split('\n',)
          .filter(function saysNoBake(line,) {
            return line.includes('no bake is needed',);
          },);
        expect(neededLines,).toHaveLength(1,);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        expect(calls.some(function isInstanceCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },),).toBe(false,);
        expect(calls.some(isImageCreateCall,),).toBe(false,);
        expect((await readGcloudWorld({ state, },)).images
          ?.map(function nameOf(image,) {
            return image.name;
          },),).toEqual(['mvm-devtools-already-current',],);
      },
    },),
    it({
      name: 'bakes as today when the newest stored image is of another recipe',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory holding one fresh image of another recipe.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [devToolsImageOfAge({
              ageMs: 3_600_000,
              digest: DIGEST,
              name: 'mvm-devtools-other-recipe',
              nowMs: Date.now(),
            },),],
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
        expect((await gcloudCalls({ state, },)).some(function isInstanceCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },),).toBe(true,);
        expect((await readGcloudWorld({ state, },)).images,).toHaveLength(2,);
      },
    },),
    it({
      name: 'bakes as today when the newest stored image of this recipe is 24 hours old',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Folder holding a repository whose main lock names the Rust release the bake reads.
         */
        const root = join(sandbox.state, 'repository',);
        await repositoryBehindItsMain(root,);
        /**
         Folder holding only the lock on main names.
         */
        const expected = join(sandbox.state, 'expected-lock',);
        await writeLockNamingRust({ folder: expected, rust: RUST_ON_MAIN, },);
        /**
         Digest of the recipe this bake makes from that lock.
         */
        const { digest, } = withVirtualizationTools({
          recipe: await devToolsRecipeOf({ root: expected, },),
          system: 'ubuntu',
        },);
        /**
         State directory holding one image of this bake's recipe that is exactly 24 hours old.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [devToolsImageOfAge({
              ageMs: STORED_IMAGE_LIFETIME_MS,
              digest,
              name: 'mvm-devtools-expired',
              nowMs: Date.now(),
            },),],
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
            MVM_GCLOUD_BAKE_ROOT: root,
            MVM_GCLOUD_BAKE_ZONE: 'northamerica-northeast1-a',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        /**
         Calls the stand-in recorded.
         */
        const calls = await gcloudCalls({ state, },);
        expect(calls.some(function isInstanceCreate(call,) {
          return (call[0] === 'compute') && (call[1] === 'instances') && (call[2] === 'create');
        },),).toBe(true,);
        expect(calls.some(isImageCreateCall,),).toBe(true,);
        expect((await readGcloudWorld({ state, },)).images
          ?.some(function isNewImage(image,) {
            return image.name !== 'mvm-devtools-expired';
          },),).toBe(true,);
      },
    },),
    it({
      name: 'gives the bake machine an end that is the sum of the bounds of the steps it has to outlive',
      fn: async () => {
        /**
         Bound of each step between the create and the removal, in the order the bake runs them.
         */
        const bounds = [
          GCLOUD_CREATE_TIMEOUT_MS,
          // The two listings that find the machine.
          LIST_TIMEOUT_MS,
          LIST_TIMEOUT_MS,
          GCLOUD_SSH_READY_TIMEOUT_MS,
          READY_PROBE_TIMEOUT_MS,
          // The recipe, then the clearing script.
          GCLOUD_EXEC_TIMEOUT_MS,
          GCLOUD_EXEC_TIMEOUT_MS,
          // The wait for the guest to halt, then its last console read.
          DELETE_TIMEOUT_MS,
          LIST_TIMEOUT_MS,
          // Making the image.
          GCLOUD_CREATE_TIMEOUT_MS,
        ];
        expect(BAKE_HELPER_MAX_RUN_SECONDS * GCLOUD_MILLISECONDS_PER_SECOND,).toBe(bounds.reduce(
          function add(total, bound,) {
            return total + bound;
          },
          0,
        ),);
      },
    },),
    it({
      name: 'halts the guest as the last step of a clearing script that stops at its first failure',
      fn: async () => {
        /**
         Commands of the clearing script, comments and empty lines left out.
         */
        const commands = MACHINE_CLEARING_SCRIPT.split('\n',)
          .filter(function isCommand(line,) {
            return (line !== '') && (!line.startsWith('#',));
          },);
        expect(commands.at(0,),).toBe('set -eu',);
        expect(commands.slice(-2,),).toEqual(['sync', 'systemctl halt',],);
      },
    },),
    it({
      name: 'makes the image only after the console says the guest halted',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose console says halted on the third read.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            images: [],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            serialReadsBeforeHalted: 2,
            zones: ZONES,
          },
        },);
        using _env = await withBakeEnvironment({ sandbox, state, },);
        using _poll = withEnv({ name: 'MVM_GCLOUD_SSH_READY_POLL_MS', value: '1', },);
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
        /**
         Console reads and the image create, in the order they were made.
         */
        const order = (await gcloudCalls({ state, },))
          .filter(function readsOrImages(call,) {
            return isConsoleReadCall(call,) || isImageCreateCall(call,);
          },)
          .map(function kindOf(call,) {
            return isImageCreateCall(call,) ? 'image' : 'console';
          },);
        expect(order,).toEqual(['console', 'console', 'console', 'image',],);
      },
    },),
    ...([255, 143,] as const).map(function haltStatusCase(status,) {
      return it({
        name: `bakes when the shutdown ends the clearing command with status ${String(status,)}`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          /**
           State directory whose guest halts and ends the command with this status.
           */
          const state = await prepareGcloudWorld({
            sandbox,
            world: {
              haltSshExitCode: status,
              images: [],
              machineTypes: MACHINE_TYPES,
              project: 'blue-example-project',
              zones: ZONES,
            },
          },);
          using _env = await withBakeEnvironment({ sandbox, state, },);
          /**
           How the bake ended.
           */
          const outcome = await bakeGcloudDevToolsImage({
            nowMs: Date.now(),
            publicKey: STAND_IN_PUBLIC_KEY,
            recipe: {
              digest: DIGEST,
              script: 'echo direct-recipe-marker',
            },
            rl: QUIET_LOG,
            zone: 'northamerica-northeast1-a',
          },);
          expect(outcome.state,).toBe('baked',);
        },
      },);
    },),
    it({
      name: 'stops at once when the clearing connection never reached the guest',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose clearing connection fails before the script runs.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            clearingConnectionFails: 'Connection timed out during banner exchange',
            images: [],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        using _env = await withBakeEnvironment({ sandbox, state, },);
        /**
         Machine the clearing command was meant to reach.
         */
        const target: GcloudTarget = {
          machine: {
            acceleratorTypes: [],
            attachedDiskNames: [],
            fullName: 'mvm-bake-clearing',
            labels: {},
            machineType: 'e2-medium',
            region: 'northamerica-northeast1',
            status: 'RUNNING',
            zone: 'northamerica-northeast1-a',
          },
          project: {
            id: 'blue-example-project',
            projectArgs: [],
            shortForm: 'bl...',
          },
          route: 'external-ip',
          zones: ['northamerica-northeast1-a',],
        };
        /**
         What clearing the machine threw.
         */
        let caught: unknown;
        try {
          await clearBakeMachine({
            rl: QUIET_LOG,
            target,
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(String(caught,),).toContain('before the clearing script reached the guest',);
      },
    },),
    ...([
      {
        expected: 'the console was read and did not say so',
        name: 'the guest never says it halted',
        world: {},
      },
      {
        expected: 'reading the console failed: ',
        name: 'the console cannot be read',
        world: { serialPortFails: 'permission denied', },
      },
    ] as const).map(function haltWaitCase(testCase,) {
      return it({
        name: `gives up the wait for the halt at its deadline when ${testCase.name}`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          /**
           State directory holding one machine whose guest has not halted.
           */
          const state = await prepareGcloudWorld({
            sandbox,
            world: {
              instances: [{
                name: 'mvm-bake-halt',
                zone: 'northamerica-northeast1-a',
              },],
              project: 'blue-example-project',
              zones: ZONES,
              ...testCase.world,
            },
          },);
          using _env = await withBakeEnvironment({ sandbox, state, },);
          /**
           What the wait threw.
           */
          let caught: unknown;
          try {
            await waitForBakeMachineHalt({
              fullName: 'mvm-bake-halt',
              pollMs: 1,
              project: {
                id: 'blue-example-project',
                projectArgs: [],
                shortForm: 'bl...',
              },
              rl: QUIET_LOG,
              timeoutMs: 1,
              zone: 'northamerica-northeast1-a',
            },);
          }
          catch (error: unknown) {
            caught = error;
          }
          expect(String(caught,),).toContain('did not report on its serial console that it had halted',);
          expect(String(caught,),).toContain(testCase.expected,);
        },
      },);
    },),
    it({
      name: 'removes the machine and disk, and makes no image, when interrupted while the guest is halting',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         State directory whose guest never halts.
         */
        const state = await prepareGcloudWorld({
          sandbox,
          world: {
            guestNeverHalts: true,
            images: [],
            machineTypes: MACHINE_TYPES,
            project: 'blue-example-project',
            zones: ZONES,
          },
        },);
        /**
         The running bake command.
         */
        const child = runCliInBackground({
          args: ['bake-stored-image',],
          env: {
            ...gcloudEnv({ state, }),
            ...await hostKeyEnv({ sandbox, }),
            MVM_GCLOUD_BAKE_ROOT: REPOSITORY_ROOT,
            MVM_GCLOUD_BAKE_ZONE: 'northamerica-northeast1-a',
          },
          sandbox,
        },);
        /**
         When this wait gives up unless the console was read first.
         */
        const deadline = Date.now() + WAIT_LAST_RESORT_MS;
        /**
         Whether a serial console read was recorded before the wait ended.
         */
        let sawConsoleRead = false;
        while (Date.now() < deadline) {
          // oxlint-disable-next-line no-await-in-loop -- short poll until the wait for the halt begins
          if ((await gcloudCalls({ state, },)).some(isConsoleReadCall,)) {
            sawConsoleRead = true;
            break;
          }
          if (child.hasExited())
            break;
          // oxlint-disable-next-line no-await-in-loop -- short poll interval between listing reads
          await wait(POLL_MS,);
        }
        if (!sawConsoleRead) {
          if (child.hasExited()) {
            const status = await child.exited;
            throw new Error(`the bake ended with status ${String(status,)} before reading its serial console; it said: ${child.said()}`,);
          }
          child.kill('SIGINT',);
          await child.exited;
          throw new Error(`no serial console read was recorded within ${String(WAIT_LAST_RESORT_MS,)} ms; the bake said: ${child.said()}`,);
        }
        child.kill('SIGINT',);
        await child.exited;
        /**
         World after the interrupted bake.
         */
        const world = await readGcloudWorld({ state, },);
        expect(world.instances ?? [],).toEqual([],);
        expect(world.disks ?? [],).toEqual([],);
        expect((await gcloudCalls({ state, },)).some(isImageCreateCall,),).toBe(false,);
      },
    },),
    it({
      name: 'on the route through Cloud NAT makes no bake machine in a named zone whose region can get no NAT',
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
            MVM_GCLOUD_NETWORK: 'iap-nat',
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
            sshCommandHeldContains: 'mvm machine reset',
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
        const deadline = Date.now() + WAIT_LAST_RESORT_MS;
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
          if (child.hasExited())
            break;
          // oxlint-disable-next-line no-await-in-loop -- short poll interval between listing reads
          await wait(POLL_MS,);
        }
        if (!sawClearing) {
          if (child.hasExited()) {
            const status = await child.exited;
            throw new Error(`the bake ended with status ${String(status,)} before running the clearing script; it said: ${child.said()}`,);
          }
          child.kill('SIGINT',);
          await child.exited;
          throw new Error(`the clearing script did not start within ${String(WAIT_LAST_RESORT_MS,)} ms; the bake said: ${child.said()}`,);
        }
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
    },),
  ],
},);

await describe({
  name: 'Google Cloud dev-tools image bake steps and one-bake lock',
  concurrency: 1,
  children: [
    ...([
      {
        lockRust: RUST_ON_MAIN,
        name: 'bakes what the lock on main names when the checkout it was started in is behind',
        prepare: repositoryBehindItsMain,
      },
      {
        lockRust: RUST_IN_WORKING_FOLDER,
        name: 'bakes what the folder\'s own lock names when the folder is no Git checkout',
        prepare: async function plainFolder(folder: string,): Promise<void> {
          await writeLockNamingRust({ folder, rust: RUST_IN_WORKING_FOLDER, },);
        },
      },
    ] as const).map(function lockSourceCase(testCase,) {
      return it({
        name: testCase.name,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          /**
           State directory of one bake.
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
           Folder the bake is told the repository is in.
           */
          const root = join(state, 'repository',);
          await testCase.prepare(root,);
          /**
           Folder holding only the lock the image should be made from.
           */
          const expected = join(state, 'expected-lock',);
          await writeLockNamingRust({ folder: expected, rust: testCase.lockRust, },);
          using _env = await withBakeEnvironment({ sandbox, state, },);
          /**
           How the bake ended.
           */
          const outcome = await bakeGcloudDevToolsImage({
            nowMs: Date.now(),
            publicKey: STAND_IN_PUBLIC_KEY,
            rl: QUIET_LOG,
            root,
            zone: 'northamerica-northeast1-a',
          },);
          expect(outcome,).toMatchObject({
            digest: withVirtualizationTools({
              recipe: await devToolsRecipeOf({ root: expected, },),
              system: 'ubuntu',
            },).digest,
            state: 'baked',
          },);
        },
      },);
    },),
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
            sshCommandHeldContains: 'direct-recipe-marker',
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
        const deadline = Date.now() + WAIT_LAST_RESORT_MS;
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
        await releaseStandIns(state,);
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
      },);
    },),
  ],
},);
