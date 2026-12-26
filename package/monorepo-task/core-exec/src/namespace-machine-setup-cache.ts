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
  readdir,
  rm,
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
  clearFileTimes,
  FILE_TIMES_FOLDER,
  readFileTimes,
  syncCheckoutFileTimes,
} from './namespace-machine-setup-file-times.ts';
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
  FILE_TIMES_FOLDER,
  '.local/share/pnpm',
];

/**
 Checkout-relative folders the cache volume keeps between jobs: the package target folder of the IDE, whose runtime task
 writes the language runtime beside its Cargo build folder and whose test and window commands therefore keep
 `CARGO_BUILD_BUILD_DIR` there instead of in the cached Cargo build folder.
 */
const WORKSPACE_CACHE_FOLDERS: readonly string[] = [
  'package/ide/app/target',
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
  await Promise.all(WORKSPACE_CACHE_FOLDERS.map(async function bindWorkspaceOne(folder: string,) {
    /**
     Folder below `/cache` kept between jobs.
     */
    const cacheFolder = join(
      CACHE_ROOT,
      'workspace',
      folder,
    );
    /**
     Folder inside the checkout that holds the task's target files.
     */
    const workspaceFolder = join(
      cwd,
      folder,
    );
    await mkdir(
      workspaceFolder,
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
        workspaceFolder,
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
  cwd,
}: {
  readonly home: string;
  readonly toolchain: string;
  readonly cwd: string;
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
  await Promise.all(WORKSPACE_CACHE_FOLDERS.map(async function removeWorkspaceEntry(folder: string,) {
    /**
     Folder inside the checkout whose task target files belong to the old toolchain too.
     */
    const workspaceFolder = join(
      cwd,
      folder,
    );
    /**
     Entries of that folder, or none when it does not exist yet.
     */
    const workspaceEntries = await readdir(workspaceFolder,).catch(function missing(): readonly string[] {
      return [];
    },);
    await Promise.all(workspaceEntries.map(async function removeWorkspaceEntryOne(entry: string,) {
      await rm(
        join(
          workspaceFolder,
          entry,
        ),
        {
          recursive: true,
          force: true,
        },
      );
    },),);
  },),);
  await clearFileTimes({ home, },);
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
 Whether the build folder holds anything beside its toolchain marker.

 @param home - The runner's home folder

 @returns Whether a build generation is present

 @example
 ```ts
 await buildFolderHasBuilds({ home: '/home/runner', });
 ```
 */
async function buildFolderHasBuilds({ home, }: { readonly home: string; },): Promise<boolean> {
  /**
   The build folder root that the bind mount keeps between jobs.
   */
  const buildRoot = join(
    home,
    BUILD_FOLDER,
  );
  /**
   Its entries, or none when the folder does not exist yet.
   */
  const entries = await readdir(buildRoot,).catch(function missing(): readonly string[] {
    return [];
  },);
  return entries.some(function isBuild(entry: string,): boolean {
    return entry !== TOOLCHAIN_MARKER;
  },);
}

/**
 Empties the checkout-relative target folders the cache volume keeps.

 @param cwd - The checkout the step runs in

 @example
 ```ts
 await clearWorkspaceCacheFolders(process.cwd());
 ```
 */
async function clearWorkspaceCacheFolders({ cwd, }: { readonly cwd: string; },): Promise<void> {
  await Promise.all(WORKSPACE_CACHE_FOLDERS.map(async function removeWorkspaceEntry(folder: string,) {
    /**
     Folder inside the checkout whose task target files belong to the cleared builds.
     */
    const workspaceFolder = join(
      cwd,
      folder,
    );
    /**
     Entries of that folder, or none when it does not exist yet.
     */
    const workspaceEntries = await readdir(workspaceFolder,).catch(function missing(): readonly string[] {
      return [];
    },);
    await Promise.all(workspaceEntries.map(async function removeWorkspaceEntryOne(entry: string,) {
      await rm(
        join(
          workspaceFolder,
          entry,
        ),
        {
          recursive: true,
          force: true,
        },
      );
    },),);
  },),);
}

/**
 Empties the Cargo build folder while keeping its toolchain marker.

 @param home - The runner's home folder

 @example
 ```ts
 await clearBuildFolder({ home: '/home/runner', });
 ```
 */
async function clearBuildFolder({ home, }: { readonly home: string; },): Promise<void> {
  /**
   The build folder root that the bind mount keeps between jobs.
   */
  const buildRoot = join(
    home,
    BUILD_FOLDER,
  );
  /**
   Its entries, or none when the folder does not exist yet.
   */
  const entries = await readdir(buildRoot,).catch(function missing(): readonly string[] {
    return [];
  },);
  await Promise.all(entries.map(async function remove(entry: string,) {
    if (entry === TOOLCHAIN_MARKER) return;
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
}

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
  /**
   The file-time list after the toolchain generation check, if one is usable.
   */
  const times = await readFileTimes({ home, },);
  if ((times.kind !== 'ok') && (await buildFolderHasBuilds({ home, }))) {
    await clearBuildFolder({ home, },);
    await clearWorkspaceCacheFolders({ cwd, },);
    await clearFileTimes({ home, },);
    say(`namespace-machine-setup: the cache volume held builds with a ${times.kind === 'missing' ? 'missing' : 'broken'} file-time list, so it removed them and counts the cache as empty`,);
  }
  await syncCheckoutFileTimes({
    cwd,
    home,
  },);
  say(`namespace-machine-setup: ${CACHE_ROOT} has ${String(volume.freeBytes,)} bytes free and now keeps this job's caches`,);
}
