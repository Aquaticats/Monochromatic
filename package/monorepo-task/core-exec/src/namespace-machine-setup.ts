#!/usr/bin/env node

/**
 The step of `.github/actions/namespace-machine-setup`: gives a GitHub Actions job on a Namespace machine what a GitHub
 machine has and what the Namespace cache volume keeps, and does nothing on any other machine.

 On a machine whose `RUNNER_NAME` starts with `nsc-`, it binds the cache folders below `/cache` into the runner's home
 folder, sets Cargo's build folder one folder above the checkout so every Pants task finds it, keeps only the build cache
 of the Rust toolchain `chromapm.lock.json` records, gives the job a runtime folder, installs the Ubuntu packages a GitHub
 machine has, and when the job says it needs containers makes `/dev/net/tun` ready and names the feature label a machine
 without it lacks. On any other machine it prints what it is and does nothing.

 Imports only `node:` modules and sibling files that do, because the action runs right after checkout with the runner's
 Node and no installed dependencies.

 @example
 ```bash
 RUNNER_NAME=nsc-ubuntu CACHES=true CONTAINERS=true node package/monorepo-task/core-exec/src/namespace-machine-setup.ts
 ```
 */

import {
  mkdir,
  readdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { userInfo, } from 'node:os';
import { join, } from 'node:path';

import {
  appendToRunnerFile,
  failWith,
  jsonAt,
  readJsonFile,
  readTextIfPresent,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
} from './github-actions-step-support.ts';

//region What the Namespace machine has and what the step asks of it

/**
 Prefix of the runner names GitHub gives a Namespace machine; any other name means this step does nothing.
 */
const NAMESPACE_RUNNER_PREFIX = 'nsc-';

/**
 File that records the Rust toolchain these jobs build with, at the repository root.
 */
const LOCK_PATH = 'chromapm.lock.json';

/**
 Keys of the lock row that names the locked Rust toolchain.
 */
const RUST_TOOLCHAIN_KEYS = [
  'tools',
  'rust',
  'version',
] as const;

/**
 The cache volume Namespace mounts on a machine whose label names `-with-cache`.
 */
const CACHE_ROOT = '/cache';

/**
 Folders below the runner's home folder whose contents the Namespace cache volume keeps between jobs.
 */
const CACHE_FOLDERS: readonly string[] = [
  '.cargo/registry',
  '.cargo/git',
  '.cargo/build',
  '.local/share/pnpm',
];

/**
 The cache folder whose contents are one toolchain generation's Cargo build artifacts.
 */
const BUILD_FOLDER = '.cargo/build';

/**
 File inside the build folder that records the Rust toolchain its contents were built with.
 */
const TOOLCHAIN_MARKER = '.namespace-toolchain';

/**
 Free space below which the cache volume is not used: a Rust build cache of the crates this action prepares holds several
 GiB, and a job that asks for a 50 GB volume has one when the cache starts empty; under 1 GB free a build would fill the
 volume while linking. The report of this branch's trial names the free space its run measured.
 */
const MINIMUM_FREE_CACHE_BYTES = 1_000_000_000;

/**
 Ubuntu packages a GitHub machine has and this Namespace image lacks for the jobs this action prepares.
 */
const BASE_APT_PACKAGES: readonly string[] = ['strace',];

/**
 Ubuntu packages the container features need: Podman, its runtime and filesystem layers, its user namespace helper and
 its network helper.
 */
const CONTAINER_APT_PACKAGES: readonly string[] = [
  'podman',
  'crun',
  'fuse-overlayfs',
  'uidmap',
  'passt',
];

/**
 Environment variable the action's `caches` input reaches this step through.
 */
const CACHES_VARIABLE = 'CACHES';

/**
 Environment variable the action's `containers` input reaches this step through.
 */
const CONTAINERS_VARIABLE = 'CONTAINERS';

/**
 Device number of the universal TUN/TAP device, as the kernel's device table gives it (`Documentation/admin-guide/devices.txt`).
 */
const TUN_MAJOR = '10';
const TUN_MINOR = '200';

/**
 Mode the TUN device gets so every account in the job's container can open it.
 */
const TUN_MODE = '0666';

/**
 The Namespace feature label that lets a container create a TUN device and start bubblewrap or a container build.
 */
const PRIVILEGED_CONTAINER_LABEL = 'namespace-features:container.privileged=true';

//endregion

//region Reading the action's inputs

/**
 Reads a true/false action input: an empty or absent value takes the fallback, and any other word ends the step naming
 the accepted values.

 @param name - Environment variable holding the input

 @param fallback - Value an absent input takes

 @returns Whether the job asked for this

 @throws {@link StepExitError} With status 1 when the input is neither `true` nor `false`

 @example
 ```ts
 const containers = booleanInputOf({ name: CONTAINERS_VARIABLE, fallback: false, },);
 ```
 */
function booleanInputOf({
  name,
  fallback,
}: {
  readonly name: string;
  readonly fallback: boolean;
},): boolean {
  /**
   The input's trimmed value.
   */
  const value = (process.env[name] ?? '').trim();
  if (value === '') return fallback;
  if (value === 'true') return true;
  if (value === 'false') return false;
  failWith({
    message: `::error::namespace-machine-setup: ${name} must be true or false, not ${JSON.stringify(value)}; the action's inputs take those two words.`,
    status: 1,
  },);
}

//endregion

//region Looking at the cache volume

/**
 What the step found at the cache volume.
 */
type CacheVolume = {
  /**
   Whether the volume is there and has enough free room to keep the job's caches.
   */
  readonly usable: boolean;
  /**
   Bytes free on it, absent when no volume answered.
   */
  readonly freeBytes?: number;
};

/**
 Asks `df` about `/cache`: a mount point that answers gives its available bytes, and no volume or too little free room
 is reported for the job without stopping it.

 @returns Whether the volume is usable and how many bytes it has free

 @example
 ```ts
 const volume = await cacheVolumeOf();
 if (!volume.usable) say('...');
 ```
 */
async function cacheVolumeOf(): Promise<CacheVolume> {
  /**
   `df`'s answer for the volume, with its own error captured rather than printed: a missing volume is the one line this
   step prints, not `df`'s.
   */
  const answer = await runProgram({
    file: 'df',
    args: [
      '--block-size=1',
      '--output=avail',
      CACHE_ROOT,
    ],
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
  },);
  if (answer.status !== 0) return { usable: false, };
  /**
   The lines `df` printed, trimmed, with the header dropped by taking the last non-empty line.
   */
  const lines = answer.stdout
    .split('\n',)
    .map(function trim(line: string,): string {
      return line.trim();
    },)
    .filter(function nonEmpty(line: string,): boolean {
      return line !== '';
    },);
  /**
   The available byte count, on the last line after `df`'s `Avail` header.
   */
  const last = lines.at(-1,);
  /**
   What that line reads as.
   */
  const freeBytes = last === undefined ? Number.NaN : Number(last,);
  if (!Number.isFinite(freeBytes,) || (freeBytes < 0)) return { usable: false, };
  if (freeBytes < MINIMUM_FREE_CACHE_BYTES) return {
    usable: false,
    freeBytes,
  };
  return {
    usable: true,
    freeBytes,
  };
}

/**
 Prints the one line that says why this job runs without the cache volume, naming what is missing and the label or size
 that gives it.

 @param volume - What the check found

 @example
 ```ts
 sayWhyNoCache({ usable: false, });
 ```
 */
function sayWhyNoCache(volume: CacheVolume,): void {
  if (volume.freeBytes === undefined) {
    say(`::warning::namespace-machine-setup: no cache volume is mounted at ${CACHE_ROOT}, so this job runs without the kept cargo registry, cargo git folder, pnpm store and Cargo build folder; give the job a machine label with -with-cache and nscloud-cache-size-* to use one.`,);
    return;
  }
  say(`::warning::namespace-machine-setup: ${CACHE_ROOT} has ${String(volume.freeBytes,)} bytes free, less than the ${String(MINIMUM_FREE_CACHE_BYTES,)} bytes this build cache needs, so this job runs without the kept cache; give the job a larger nscloud-cache-size-* label or free the cache volume.`,);
}

//endregion

//region Keeping what the cache volume holds

/**
 Binds each cache folder below `/cache` into the runner's home folder, making both folders first and giving the cache
 folder to the runner.

 @param home - The runner's home folder

 @param owner - The runner's numeric user and group, as `chown` takes them

 @param cwd - The checkout the step runs in

 @throws {@link StepExitError} With the status of a failed `mkdir`, `chown` or `mount`

 @example
 ```ts
 await bindCacheFolders({ home, owner: '1001:1001', cwd: process.cwd(), },);
 ```
 */
async function bindCacheFolders({
  home,
  owner,
  cwd,
}: {
  readonly home: string;
  readonly owner: string;
  readonly cwd: string;
},): Promise<void> {
  await Promise.all(CACHE_FOLDERS.map(async function bindOne(folder: string,) {
    /**
     Folder below `/cache` kept between jobs.
     */
    const cacheFolder = join(
      CACHE_ROOT,
      folder,
    );
    /**
     Where the checkout's programs look for that cache, below the runner's home folder.
     */
    const homeFolder = join(
      home,
      folder,
    );
    await mkdir(
      homeFolder,
      { recursive: true, },
    );
    await runProgramOrEnd({
      file: 'sudo',
      args: [
        'mkdir',
        '--parents',
        cacheFolder,
      ],
      cwd,
    },);
    await runProgramOrEnd({
      file: 'sudo',
      args: [
        'chown',
        owner,
        cacheFolder,
      ],
      cwd,
    },);
    await runProgramOrEnd({
      file: 'sudo',
      args: [
        'mount',
        '--bind',
        cacheFolder,
        homeFolder,
      ],
      cwd,
    },);
  },),);
}

/**
 Keeps only the Cargo build cache of the locked Rust toolchain: when the marker in the build folder names another
 toolchain, every entry of the build folder is removed before the marker is written. The toolchain moves nearly every
 day, so older generations would only fill the volume.

 @param home - The runner's home folder

 @param toolchain - The Rust toolchain `chromapm.lock.json` records

 @example
 ```ts
 await keepOneToolchainGeneration({ home, toolchain: 'nightly-2026-12-26', },);
 ```
 */
async function keepOneToolchainGeneration({
  home,
  toolchain,
}: {
  readonly home: string;
  readonly toolchain: string;
},): Promise<void> {
  /**
   The build folder root that the bind mount keeps between jobs.
   */
  const buildRoot = join(
    home,
    BUILD_FOLDER,
  );
  await mkdir(
    buildRoot,
    { recursive: true, },
  );
  /**
   File that records which toolchain the build cache belongs to.
   */
  const markerPath = join(
    buildRoot,
    TOOLCHAIN_MARKER,
  );
  /**
   What the marker holds, or the empty string when it is absent.
   */
  const recorded = (await readTextIfPresent(markerPath,)).trim();
  if (recorded === toolchain) {
    say(`namespace-machine-setup: kept the Cargo build cache of the locked toolchain ${toolchain}`,);
    return;
  }
  /**
   Everything currently in the build folder, old hash folders and the old marker included.
   */
  const entries = await readdir(buildRoot,);
  await Promise.all(entries.map(async function remove(entry: string,) {
    await rm(
      join(
        buildRoot,
        entry,
      ),
      {
        recursive: true,
        force: true,
      },
    );
  },),);
  await writeFile(
    markerPath,
    `${toolchain}\n`,
    'utf8',
  );
  say(`namespace-machine-setup: removed the Cargo build cache of ${recorded === '' ? 'an unknown toolchain' : `toolchain ${recorded}`} and will keep only ${toolchain}`,);
}

/**
 Writes Cargo's configuration one folder above the checkout, where every Pants task's Cargo reads it: the build folder
 below the runner's home folder and the checksum freshness setting that the checkout's new file times make necessary.

 @param home - The runner's home folder

 @param runnerWorkspace - The folder above the checkout

 @throws {@link StepExitError} When `RUNNER_WORKSPACE` is unset

 @example
 ```ts
 await writeCargoConfig({ home, runnerWorkspace, },);
 ```
 */
async function writeCargoConfig({
  home,
  runnerWorkspace,
}: {
  readonly home: string;
  readonly runnerWorkspace: string;
},): Promise<void> {
  /**
   Folder that holds the Cargo configuration above the checkout.
   */
  const configFolder = join(
    runnerWorkspace,
    '.cargo',
  );
  await mkdir(
    configFolder,
    { recursive: true, },
  );
  /**
   The build folder template, under the runner's home folder so the bind mount keeps it.
   */
  const buildDir = `${join(
    home,
    '.cargo',
    'build',
  )}/{workspace-path-hash}`;
  /**
   The configuration file, with Cargo's own template variable left for Cargo to expand.
   */
  const configPath = join(
    configFolder,
    'config.toml',
  );
  await writeFile(
    configPath,
    `[build]\nbuild-dir = ${JSON.stringify(buildDir,)}\n[unstable]\nchecksum-freshness = true\n`,
    'utf8',
  );
  say(`namespace-machine-setup: wrote ${configPath} so Cargo below this checkout builds in ${join(
    home,
    '.cargo',
    'build',
  )}`,);
}

//endregion

//region What else a GitHub machine has

/**
 Gives the job a runtime folder when `XDG_RUNTIME_DIR` is unset, as GitHub's machines do and Namespace's does not, and
 publishes the variable to the later steps through `GITHUB_ENV`.

 @param identity - The runner's account and group identifiers

 @param cwd - The checkout the step runs in

 @throws {@link StepExitError} With the status of the failed `install` or when `GITHUB_ENV` is unset

 @example
 ```ts
 await giveRuntimeFolder({ identity: userInfo(), cwd: process.cwd(), },);
 ```
 */
async function giveRuntimeFolder({
  identity,
  cwd,
}: {
  readonly identity: { readonly uid: number; readonly gid: number };
  readonly cwd: string;
},): Promise<void> {
  if ((process.env.XDG_RUNTIME_DIR ?? '') !== '') return;
  /**
   The runtime folder of the job's account.
   */
  const runtime = `/run/user/${String(identity.uid,)}`;
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'install',
      '--directory',
      `--owner=${String(identity.uid,)}`,
      `--group=${String(identity.gid,)}`,
      '--mode=0700',
      runtime,
    ],
    cwd,
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_ENV',
    text: `XDG_RUNTIME_DIR=${runtime}\n`,
  },);
  say(`namespace-machine-setup: set XDG_RUNTIME_DIR=${runtime} for the later steps of this job`,);
}

/**
 Installs the Ubuntu packages the Namespace image lacks: the base ones every prepared job gets, and the container ones
 when the job asks for containers.

 @param containers - Whether the job builds or runs containers

 @param cwd - The checkout the step runs in

 @throws {@link StepExitError} With `apt-get`'s own status when the update or install fails

 @example
 ```ts
 await installUbuntuPackages({ containers: true, cwd: process.cwd(), },);
 ```
 */
async function installUbuntuPackages({
  containers,
  cwd,
}: {
  readonly containers: boolean;
  readonly cwd: string;
},): Promise<void> {
  /**
   Every package this job asked the step to install.
   */
  const packages = [
    ...BASE_APT_PACKAGES,
    ...(containers ? CONTAINER_APT_PACKAGES : []),
  ];
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'apt-get',
      'update',
    ],
    cwd,
  },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'apt-get',
      'install',
      '--yes',
      '--no-install-recommends',
      ...packages,
    ],
    cwd,
  },);
  say(`namespace-machine-setup: installed Ubuntu packages ${packages.join(' ',)}`,);
}

/**
 Makes `/dev/net/tun` ready for the job's containers: the device is created character-device major 10 minor 200 and made
 writable by every account. When the machine lacks the feature label, the one line names that label and the two programs
 that will not work.

 @param cwd - The checkout the step runs in

 @example
 ```ts
 await makeTunDevice({ cwd: process.cwd(), },);
 ```
 */
async function makeTunDevice({ cwd }: { readonly cwd: string; },): Promise<void> {
  /**
   Whether every command that prepares the device succeeded.
   */
  let ready = true;
  /**
   Whether creating the folder failed.
   */
  const folder = await runProgram({
    file: 'sudo',
    args: [
      'mkdir',
      '--parents',
      '/dev/net',
    ],
    cwd,
  },);
  if (folder.status !== 0) ready = false;
  if (ready) {
    /**
     Whether the device is already a character device.
     */
    const present = await runProgram({
      file: 'sudo',
      args: [
        'test',
        '-c',
        '/dev/net/tun',
      ],
      captureStdout: true,
      captureStderr: true,
      cwd,
    },);
    if (present.status !== 0) {
      /**
       Whether creating the device failed.
       */
      const created = await runProgram({
        file: 'sudo',
        args: [
          'mknod',
          `--mode=${TUN_MODE}`,
          '/dev/net/tun',
          'c',
          TUN_MAJOR,
          TUN_MINOR,
        ],
        cwd,
      },);
      if (created.status !== 0) ready = false;
    }
  }
  if (ready) {
    /**
     Whether making the device world-writable failed.
     */
    const writable = await runProgram({
      file: 'sudo',
      args: [
        'chmod',
        TUN_MODE,
        '/dev/net/tun',
      ],
      cwd,
    },);
    if (writable.status !== 0) ready = false;
  }
  if (!ready) {
    say(`::warning::namespace-machine-setup: this job asks for containers, but /dev/net/tun could not be created or made writable, so bwrap and podman build cannot work; give the job the label ${PRIVILEGED_CONTAINER_LABEL}`,);
    return;
  }
  say('namespace-machine-setup: /dev/net/tun is ready for containers',);
}

//endregion

//region The whole step

/**
 Prepares a Namespace machine for the job that called it, and on any other machine prints why it does nothing.

 @throws {@link StepExitError} With the failed program's own status, or with a message naming an input or the lock row
 it cannot read

 @example
 ```ts
 await prepareNamespaceMachine();
 ```
 */
async function prepareNamespaceMachine(): Promise<void> {
  /**
   The runner's name, which starts with `nsc-` on a Namespace machine.
   */
  const runnerName = requiredEnvironment('RUNNER_NAME',);
  if (!runnerName.startsWith(NAMESPACE_RUNNER_PREFIX,)) {
    say(`namespace-machine-setup: ${runnerName} is not a Namespace machine (its name does not start with ${NAMESPACE_RUNNER_PREFIX}), so this step does nothing.`,);
    return;
  }
  /**
   Whether the job asked for the cache volume's kept folders.
   */
  const caches = booleanInputOf({
    name: CACHES_VARIABLE,
    fallback: true,
  },);
  /**
   Whether the job builds or runs containers.
   */
  const containers = booleanInputOf({
    name: CONTAINERS_VARIABLE,
    fallback: false,
  },);
  /**
   The folder the step runs in, which is the checkout.
   */
  const cwd = process.cwd();
  /**
   The runner's home folder, whose folders the cache binds sit in.
   */
  const home = requiredEnvironment('HOME',);
  /**
   The runner's account and group, which own the cache folders and the runtime folder.
   */
  const identity = userInfo();
  /**
   The runner's user and group as `chown` takes them.
   */
  const owner = `${String(identity.uid,)}:${String(identity.gid,)}`;
  if (caches) {
    /**
     What the step found at the cache volume.
     */
    const volume = await cacheVolumeOf();
    if (!volume.usable) sayWhyNoCache(volume,);
    else {
      /**
       The parsed lock, read from the checkout the step runs in.
       */
      const lock = await readJsonFile(LOCK_PATH,);
      /**
       The Rust toolchain the lock records, of any JSON type.
       */
      const recorded: unknown = jsonAt({
        value: lock,
        keys: RUST_TOOLCHAIN_KEYS,
      },);
      if (((typeof recorded) !== 'string') || (recorded === '')) {
        failWith({
          message: `::error::namespace-machine-setup: ${LOCK_PATH} records ${JSON.stringify(recorded,) ?? 'nothing'} at .tools.rust.version, which names no toolchain to keep the build cache for; run a checkout that holds the lock, or fix the lock row.`,
          status: 1,
        },);
      }
      await bindCacheFolders({
        home,
        owner,
        cwd,
      },);
      await keepOneToolchainGeneration({
        home,
        toolchain: recorded,
      },);
      say(`namespace-machine-setup: ${CACHE_ROOT} has ${String(volume.freeBytes,)} bytes free and now keeps this job's caches`,);
    }
  }
  /**
   Folder one above the checkout, where Cargo reads the configuration the step writes.
   */
  const runnerWorkspace = requiredEnvironment('RUNNER_WORKSPACE',);
  await writeCargoConfig({
    home,
    runnerWorkspace,
  },);
  await giveRuntimeFolder({
    identity,
    cwd,
  },);
  await installUbuntuPackages({
    containers,
    cwd,
  },);
  if (containers) await makeTunDevice({ cwd, },);
}

//endregion

await runStep(prepareNamespaceMachine,);
