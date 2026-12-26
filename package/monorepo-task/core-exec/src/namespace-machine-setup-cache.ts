/**
 The cache half of `.github/actions/namespace-machine-setup`: it checks the Namespace cache volume's room, binds its kept
 folders into the runner's home folder, keeps the Cargo build cache of one Rust toolchain, and writes Cargo's
 configuration above the checkout.

 Imports only `node:` modules and sibling files that do, because the action runs right after checkout with the runner's
 Node and no installed dependencies.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  failWith,
  jsonAt,
  readJsonFile,
  readTextIfPresent,
  runProgram,
  runProgramOrEnd,
  say,
} from './github-actions-step-support.ts';
import {
  clearCacheWithoutList,
  keepOneToolchainGeneration,
  WORKSPACE_CACHE_FOLDERS,
} from './namespace-machine-setup-cache-folders.ts';
import { syncCheckoutFileTimes, } from './namespace-machine-setup-checkout-file-times.ts';
import { FILE_TIMES_FILE_PATH, } from './namespace-machine-setup-file-times-list.ts';
import {
  LOCK_PATH,
  RUST_TOOLCHAIN_KEYS,
} from './namespace-machine-setup-inputs.ts';

//region What the cache volume holds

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
 What makes a folder of the cache volume, whose root belongs to the machine's administrator.
 */
const MAKE_FOLDER: readonly string[] = [
  'mkdir',
  '--parents',
];

/**
 Free space below which the cache volume is not used: a Rust build cache of the crates this action prepares holds several
 GiB, and a job that asks for a 50 GB volume has one when the cache starts empty; under 1 GB free a build would fill the
 volume while linking. The trial run on a Namespace machine on 2026-12-26 measured 51665903616 bytes free on its 50 GB
 cache volume.
 */
const MINIMUM_FREE_CACHE_BYTES = 1_000_000_000;

//endregion

//region Looking at the cache volume

/**
 What the action found at the cache volume.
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
   action prints, not `df`'s.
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
  if (!Number.isFinite(freeBytes,)) return { usable: false, };
  if (freeBytes < 0) return { usable: false, };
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
 A folder the cache volume keeps and the place the job's programs use for it.
 */
type KeptFolder = {
  /**
   Path below `/cache` that Namespace keeps between jobs.
   */
  readonly kept: string;
  /**
   Path the job's programs use.
   */
  readonly place: string;
};

/**
 Binds one folder or file of the cache volume over the place the job's programs use, giving it to the runner first.

 @param kept - Path below `/cache` that Namespace keeps between jobs

 @param place - Path the job's programs use, which exists already

 @param make - Program and options that make `kept` when the volume does not hold it

 @param owner - The runner's numeric user and group, as `chown` takes them

 @param cwd - The checkout the step runs in

 @throws {@link StepExitError} With the status of a failed command

 @example
 ```ts
 await bindKept({ kept: '/cache/.cargo/git', place: '/home/runner/.cargo/git', make: MAKE_FOLDER, owner, cwd, });
 ```
 */
async function bindKept({
  kept,
  place,
  make,
  owner,
  cwd,
}: {
  readonly kept: string;
  readonly place: string;
  readonly make: readonly string[];
  readonly owner: string;
  readonly cwd: string;
},): Promise<void> {
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      ...make,
      kept,
    ],
    cwd,
  },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'chown',
      owner,
      kept,
    ],
    cwd,
  },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'mount',
      '--bind',
      kept,
      place,
    ],
    cwd,
  },);
}

/**
 Binds what the cache volume keeps into the job: the cache folders and the file-time list below the runner's home
 folder, and the target folders inside the checkout.

 @param home - The runner's home folder

 @param owner - The runner's numeric user and group, as `chown` takes them

 @param cwd - The checkout the step runs in

 @throws {@link StepExitError} With the status of a failed `mkdir`, `touch`, `chown` or `mount`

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
  /**
   Every kept folder with the place it is bound to.
   */
  const folders: readonly KeptFolder[] = [
    ...CACHE_FOLDERS.map(function belowHome(folder: string,) {
      return {
        kept: join(
          CACHE_ROOT,
          folder,
        ),
        place: join(
          home,
          folder,
        ),
      };
    },),
    ...WORKSPACE_CACHE_FOLDERS.map(function insideCheckout(folder: string,) {
      return {
        kept: join(
          CACHE_ROOT,
          'workspace',
          folder,
        ),
        place: join(
          cwd,
          folder,
        ),
      };
    },),
  ];
  await Promise.all(folders.map(async function bindFolder({
    kept,
    place,
  }: KeptFolder,): Promise<void> {
    await mkdir(
      place,
      { recursive: true, },
    );
    await bindKept({
      kept,
      place,
      make: MAKE_FOLDER,
      owner,
      cwd,
    },);
  },),);
  /**
   The file-time list's path below the runner's home folder, whose folder holds the folders bound before it.
   */
  const list = join(
    home,
    FILE_TIMES_FILE_PATH,
  );
  await writeFile(
    list,
    '',
    { flag: 'a', },
  );
  await bindKept({
    kept: join(
      CACHE_ROOT,
      FILE_TIMES_FILE_PATH,
    ),
    place: list,
    make: ['touch',],
    owner,
    cwd,
  },);
}

/**
 Writes Cargo's configuration one folder above the checkout, where every Pants task's Cargo reads it: the build folder
 below the runner's home folder and the checksum freshness setting that the checkout's new file times make necessary.

 @param home - The runner's home folder

 @param runnerWorkspace - The folder above the checkout

 @example
 ```ts
 await writeCargoConfig({ home, runnerWorkspace, },);
 ```
 */
export async function writeCargoConfig({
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
    `[build]\nbuild-dir = ${JSON.stringify(buildDir,)}\nfingerprint = "content"\n[unstable]\nchecksum-freshness = true\n`,
    'utf8',
  );
  say(`namespace-machine-setup: wrote ${configPath} so Cargo below this checkout builds in ${join(
    home,
    '.cargo',
    'build',
  )}`,);
}

//endregion

/**
 Prepares the cache folders and the build cache of the Namespace machine, reading the locked toolchain from the checkout
 when the volume is usable.

 @param home - The runner's home folder

 @param owner - The runner's numeric user and group, as `chown` takes them

 @param cwd - The checkout the step runs in

 @throws {@link StepExitError} With the failed program's own status, or with a message naming the lock row it cannot read

 @example
 ```ts
 await prepareCache({ home, owner: '1001:1001', cwd: process.cwd(), },);
 ```
 */
export async function prepareCache({
  home,
  owner,
  cwd,
}: {
  readonly home: string;
  readonly owner: string;
  readonly cwd: string;
},): Promise<void> {
  /**
   What the step found at the cache volume.
   */
  const volume = await cacheVolumeOf();
  if (!volume.usable) {
    sayWhyNoCache(volume,);
    return;
  }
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
    cwd,
  },);
  await clearCacheWithoutList({
    home,
    cwd,
  },);
  await syncCheckoutFileTimes({
    cwd,
    home,
  },);
  say(`namespace-machine-setup: ${CACHE_ROOT} has ${String(volume.freeBytes,)} bytes free and now keeps this job's caches`,);
}
